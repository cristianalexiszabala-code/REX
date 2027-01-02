// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Traducir lo que sale en pantalla: con 3 atajos, REX lee el texto del juego que está delante
//! y pone la traducción encima. Las piezas de Windows (captura, lector, carteles) están en rex-pantalla.
//! Un solo hilo de trabajo recibe las órdenes: nunca hay dos lecturas a la vez.

use crate::traduccion::memoria::Memoria;
use crate::traduccion::proveedores::{self, Config, Fallo as FalloTr};
use rex_pantalla::{self as rp, Cartel, Fallo, Linea, Rect, Ventana};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Deserialize, Clone, PartialEq)]
pub struct Atajo {
    pub(crate) ctrl: bool,
    pub(crate) alt: bool,
    pub(crate) shift: bool,
    /// Tecla virtual de Windows.
    pub(crate) c: u32,
    /// Nombre para mostrar («Alt+T»).
    pub(crate) n: String,
}

/// Sin Ctrl ni Alt, una letra se le quitaría al juego (salvo las teclas F).
pub(crate) fn revisar_atajo(x: &Atajo) -> Result<(), String> {
    if x.c == 0 || !(x.ctrl || x.alt || (0x70..=0x87).contains(&x.c)) {
        return Err(format!("El atajo {} necesita Ctrl o Alt, o ser una tecla F.", x.n));
    }
    Ok(())
}

#[derive(Deserialize, Clone, PartialEq)]
pub struct Atajos {
    ahora: Atajo,
    auto: Atajo,
    zona: Atajo,
}

/// La clave del traductor vive solo aquí, en memoria.
#[derive(Deserialize, Clone)]
pub struct Cfg {
    proveedor: Config,
    origen: String,
    destino: String,
    atajos: Atajos,
}

enum Orden {
    Ahora(Option<Ventana>),
    Auto(Option<Ventana>),
    Zona(Option<Ventana>),
    /// Cambió la configuración: lo leído antes ya no vale.
    Nueva,
    Salir,
}

struct Sesion {
    cfg: Arc<Mutex<Cfg>>,
    tx: Sender<(u64, Orden)>,
    teclas: Option<rp::Teclas>,
}

static SESION: Mutex<Option<Sesion>> = Mutex::new(None);

/// Traducir en pantalla está encendido.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn en_uso() -> bool {
    SESION.try_lock().map_or(true, |s| s.is_some())
}

/// Está encendido y traduce con el traductor de este PC (para no quitárselo).
pub(crate) fn usa_local() -> bool {
    SESION.try_lock().map_or(true, |s| s.as_ref().is_some_and(|s| s.cfg.lock().map_or(true, |c| c.proveedor.tipo == "local")))
}

/// Sube con cada orden: un resultado de una orden vieja no se muestra.
static TURNO: AtomicU64 = AtomicU64::new(0);
static AUTO: AtomicBool = AtomicBool::new(false);
/// Para que «mirar el turno y mostrar» no se cruce con apagar.
static VISTA: Mutex<()> = Mutex::new(());
static CLIENTE: LazyLock<reqwest::Client> = LazyLock::new(|| reqwest::Client::builder().timeout(Duration::from_secs(30)).build().unwrap_or_default());

const TOPE: Duration = Duration::from_secs(20);
const CADA: Duration = Duration::from_millis(400);

// ─────────────── comandos ───────────────

#[derive(Serialize)]
pub struct EstadoPantalla {
    disponible: bool,
    encendido: bool,
    auto: bool,
    lectores: Vec<&'static str>,
}

#[tauri::command(async)]
pub fn pantalla_estado() -> EstadoPantalla {
    let instalados = rp::instalados();
    EstadoPantalla {
        disponible: cfg!(windows),
        encendido: SESION.lock().map(|s| s.is_some()).unwrap_or(false),
        auto: AUTO.load(Ordering::SeqCst),
        lectores: rp::IDIOMAS.iter().filter(|(c, _)| rp::elegir_lector(&instalados, c).is_some()).map(|(c, _)| *c).collect(),
    }
}

/// Encender otra vez cambia la configuración.
#[tauri::command(async)]
pub fn pantalla_encender(app: AppHandle, cfg: Cfg) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("Traducir la pantalla solo funciona en Windows.".into());
    }
    if cfg.origen == cfg.destino {
        return Err("El idioma del juego y el de destino son el mismo".into());
    }
    revisar_atajos(&cfg.atajos)?;
    let mut s = SESION.lock().map_err(|e| e.to_string())?;
    TURNO.fetch_add(1, Ordering::SeqCst);
    if let Some(sesion) = s.as_mut() {
        let antes = sesion.cfg.lock().map_err(|e| e.to_string())?.atajos.clone();
        if antes != cfg.atajos || sesion.teclas.is_none() {
            sesion.teclas = None; // si no, las teclas propias saldrían como ocupadas
            match escuchar(&cfg.atajos, sesion.tx.clone()) {
                Ok(t) => sesion.teclas = Some(t),
                Err(e) => {
                    sesion.teclas = escuchar(&antes, sesion.tx.clone()).ok();
                    return Err(e);
                }
            }
        }
        *sesion.cfg.lock().map_err(|e| e.to_string())? = cfg;
        let _ = sesion.tx.send((TURNO.load(Ordering::SeqCst), Orden::Nueva));
        return Ok(());
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let teclas = escuchar(&cfg.atajos, tx.clone())?;
    let cfg = Arc::new(Mutex::new(cfg));
    let obrero = Obrero::new(app, cfg.clone());
    std::thread::Builder::new().name("rex-pantalla".into()).spawn(move || obrero.trabajar(rx)).map_err(|e| e.to_string())?;
    *s = Some(Sesion { cfg, tx, teclas: Some(teclas) });
    Ok(())
}

#[tauri::command(async)]
pub fn pantalla_apagar(app: AppHandle) {
    let Some(sesion) = SESION.lock().ok().and_then(|mut s| s.take()) else { return };
    AUTO.store(false, Ordering::SeqCst);
    TURNO.fetch_add(1, Ordering::SeqCst);
    let _ = sesion.tx.send((0, Orden::Salir));
    let local = sesion.cfg.lock().map(|c| c.proveedor.tipo == "local").unwrap_or(false);
    drop(sesion);
    ocultar();
    if local && !app.state::<crate::traduccion::Control>().corriendo.load(Ordering::SeqCst) && !crate::voces::usa_local() {
        proveedores::soltar_local();
    }
}

#[tauri::command]
pub async fn pantalla_instalar_idioma(idioma: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || rp::instalar_idioma(&idioma)).await.map_err(|e| e.to_string())?
}

fn revisar_atajos(a: &Atajos) -> Result<(), String> {
    let l = [&a.ahora, &a.auto, &a.zona];
    for (i, x) in l.iter().enumerate() {
        revisar_atajo(x)?;
        if l[..i].iter().any(|y| (y.ctrl, y.alt, y.shift, y.c) == (x.ctrl, x.alt, x.shift, x.c)) {
            return Err(format!("El atajo {} está repetido.", x.n));
        }
    }
    Ok(())
}

fn escuchar(a: &Atajos, tx: Sender<(u64, Orden)>) -> Result<rp::Teclas, String> {
    let l = [&a.ahora, &a.auto, &a.zona];
    let teclas = l.iter().map(|x| (x.ctrl, x.alt, x.shift, x.c)).collect();
    // En el hilo de las teclas solo se anota qué ventana estaba delante; el trabajo va en otro.
    let tx = Mutex::new(tx);
    rp::Teclas::escuchar(teclas, move |i| {
        let v = rp::ventana_delante();
        let orden = match i {
            0 => Orden::Ahora(v),
            1 => Orden::Auto(v),
            _ => Orden::Zona(v),
        };
        if let Ok(tx) = tx.lock() {
            let _ = tx.send((TURNO.fetch_add(1, Ordering::SeqCst) + 1, orden));
        }
    })
    .map_err(|malos| {
        let n: Vec<&str> = malos.iter().filter_map(|i| l.get(*i)).map(|x| x.n.as_str()).collect();
        format!("Otro programa ya usa este atajo: {}. Cámbialo y vuelve a encender.", n.join(", "))
    })
}

// ─────────────── mostrar ───────────────

fn mostrar(turno: u64, dentro: Rect, carteles: Vec<Cartel>) -> bool {
    let _v = VISTA.lock().unwrap_or_else(|e| e.into_inner());
    if TURNO.load(Ordering::SeqCst) != turno {
        return false;
    }
    rp::mostrar(dentro, carteles);
    true
}

fn ocultar() {
    let _v = VISTA.lock().unwrap_or_else(|e| e.into_inner());
    if rp::viendo() {
        rp::ocultar();
    }
}

/// Un cartel arriba y al centro del juego, para decir algo corto.
fn letrero(dentro: Rect, texto: &str) -> Cartel {
    let w = (dentro.w * 2 / 3).max(200).min(dentro.w);
    Cartel { rect: Rect { x: dentro.x + (dentro.w - w) / 2, y: dentro.y + 16, w, h: 64 }, texto: texto.into(), letra: 20 }
}

fn nombre_idioma(c: &str) -> &str {
    match c {
        "ja" => "japonés",
        "en" => "inglés",
        "zh" => "chino",
        "ko" => "coreano",
        "ru" => "ruso",
        "es" => "español",
        "fr" => "francés",
        "de" => "alemán",
        "it" => "italiano",
        "pt" => "portugués",
        otro => otro,
    }
}

// ─────────────── el texto ───────────────

#[derive(Debug, PartialEq)]
struct Parrafo {
    texto: String,
    rect: Rect,
    letra: i32,
}

fn union(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Rect { x, y, w: (a.x + a.w).max(b.x + b.w) - x, h: (a.y + a.h).max(b.y + b.h) - y }
}

/// Junta los renglones de un mismo diálogo sin juntar las opciones de un menú:
/// el de abajo se pega solo si el de arriba llegó «lleno» hasta el borde.
fn agrupar(lineas: &[Linea], idioma: &str) -> Vec<Parrafo> {
    let pegado = rp::sin_espacios(idioma);
    let minimo = if pegado { 10 } else { 20 };
    let mut orden: Vec<&Linea> = lineas.iter().filter(|l| !l.texto.trim().is_empty()).collect();
    orden.sort_by_key(|l| (l.rect.y, l.rect.x));
    // (texto, todo el párrafo, último renglón, sus letras, altos)
    let mut grupos: Vec<(String, Rect, Rect, usize, Vec<i32>)> = Vec::new();
    for l in orden {
        let (b, texto) = (l.rect, l.texto.trim());
        let letras = texto.chars().filter(|c| c.is_alphabetic()).count();
        let sigue = grupos
            .iter()
            .enumerate()
            .filter(|(_, (_, todo, a, largo, _))| {
                let hueco = b.y - (a.y + a.h);
                let pisan = (a.x + a.w).min(b.x + b.w) - a.x.max(b.x);
                let bloque = union(*todo, b);
                hueco * 10 < a.h * 9
                    && b.y * 2 > a.y * 2 + a.h
                    && a.h.max(b.h) * 2 <= a.h.min(b.h) * 3
                    && (pisan * 2 >= a.w.min(b.w) || (a.x - b.x).abs() <= a.h)
                    && *largo >= minimo
                    && (a.x + a.w - bloque.x) * 4 >= bloque.w * 3
            })
            .min_by_key(|(_, (_, _, a, _, _))| b.y - (a.y + a.h))
            .map(|(i, _)| i);
        match sigue {
            Some(i) => {
                let g = &mut grupos[i];
                let cortada = g.0.ends_with('-') && g.0.chars().rev().nth(1).is_some_and(char::is_alphabetic);
                if cortada {
                    g.0.pop();
                } else if !pegado {
                    g.0.push(' ');
                }
                g.0.push_str(texto);
                g.1 = union(g.1, b);
                g.2 = b;
                g.3 = letras;
                g.4.push(b.h);
            }
            None => grupos.push((texto.into(), b, b, letras, vec![b.h])),
        }
    }
    grupos
        .into_iter()
        .map(|(texto, rect, _, _, mut altos)| {
            altos.sort_unstable();
            Parrafo { texto, rect, letra: altos[altos.len() / 2] }
        })
        .collect()
}

/// Fuera la basura: números sueltos, adornos y, si el juego va en otro alfabeto, lo que no lo use.
fn sirve(texto: &str, origen: &str) -> bool {
    let han = |c: char| matches!(c, '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}');
    let alfabeto = |c: char| match origen.get(..2).unwrap_or(origen) {
        "ja" => han(c) || matches!(c, '\u{3041}'..='\u{30ff}' | '\u{ff66}'..='\u{ff9f}'),
        "zh" => han(c),
        "ko" => matches!(c, '\u{ac00}'..='\u{d7a3}' | '\u{1100}'..='\u{11ff}' | '\u{3130}'..='\u{318f}'),
        "ru" => matches!(c, '\u{0400}'..='\u{04ff}'),
        _ => true,
    };
    texto.chars().filter(|c| c.is_alphabetic()).count() >= 2 && texto.chars().any(|c| c.is_alphabetic() && alfabeto(c))
}

/// Cuándo leer en el modo automático: al cambiar la imagen y quedarse quieta,
/// o tras 1,5 s si no para (fondos animados).
#[derive(Default)]
struct Ritmo {
    leida: Option<Vec<u8>>,
    anterior: Option<Vec<u8>>,
    inquieta: Option<Instant>,
}

impl Ritmo {
    fn toca_leer(&mut self, ahora: Instant, foto: Vec<u8>) -> bool {
        const IGUAL: f32 = 0.003;
        let quieta = self.anterior.as_ref().is_some_and(|a| rp::cambio(a, &foto) <= IGUAL);
        let distinta = self.leida.as_ref().is_none_or(|a| rp::cambio(a, &foto) > IGUAL);
        self.anterior = Some(foto.clone());
        if !distinta {
            self.inquieta = None;
            return false;
        }
        let desde = *self.inquieta.get_or_insert(ahora);
        if !quieta && ahora.duration_since(desde) < Duration::from_millis(1500) {
            return false;
        }
        self.leida = Some(foto);
        self.inquieta = None;
        true
    }
}

// ─────────────── zona por juego ───────────────

/// x, y, ancho y alto como parte de la ventana (0..1): sigue valiendo si cambia de tamaño.
type Zona = [f64; 4];

fn a_fraccion(z: Rect, v: Rect) -> Zona {
    let (w, h) = (v.w.max(1) as f64, v.h.max(1) as f64);
    let x0 = ((z.x - v.x) as f64 / w).clamp(0.0, 1.0);
    let y0 = ((z.y - v.y) as f64 / h).clamp(0.0, 1.0);
    let x1 = ((z.x + z.w - v.x) as f64 / w).clamp(0.0, 1.0);
    let y1 = ((z.y + z.h - v.y) as f64 / h).clamp(0.0, 1.0);
    [x0, y0, x1 - x0, y1 - y0]
}

fn de_fraccion(f: Zona, v: Rect) -> Rect {
    let (w, h) = (v.w as f64, v.h as f64);
    Rect { x: v.x + (f[0] * w).round() as i32, y: v.y + (f[1] * h).round() as i32, w: (f[2] * w).round() as i32, h: (f[3] * h).round() as i32 }
}

pub(crate) fn proceso(pid: u32) -> Option<String> {
    let mut s = sysinfo::System::new().ok()?;
    let p = sysinfo::Pid::from_u32(pid);
    s.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[p]), true);
    s.process(p).map(|p| p.name().to_string_lossy().to_lowercase())
}

fn clave_juego(v: &Ventana) -> String {
    proceso(v.pid).filter(|n| !n.is_empty()).unwrap_or_else(|| v.titulo.clone())
}

// ─────────────── el hilo de trabajo ───────────────

struct Obrero {
    app: AppHandle,
    cfg: Arc<Mutex<Cfg>>,
    memoria: Option<Memoria>,
    zonas: BTreeMap<String, Zona>,
    /// Juego que vigila el modo automático y su clave de zona.
    juego: Option<(Ventana, String)>,
    ritmo: Ritmo,
    /// Lo último mostrado por el automático, y dónde estaba la zona.
    ultimo: String,
    zona_vista: Rect,
    /// Texto que no se pudo traducir: no se reintenta solo.
    fallido: String,
    negras: u32,
    ya_tradujo: bool,
    /// Ventana sobre la que hay una traducción pedida a mano: al salir de ella se quita.
    a_mano: Option<isize>,
    /// Hay un letrero a la vista hasta esa hora.
    letrero_hasta: Option<Instant>,
}

impl Obrero {
    fn new(app: AppHandle, cfg: Arc<Mutex<Cfg>>) -> Self {
        let memoria = crate::traduccion::ruta_memoria(&app).ok().and_then(|r| Memoria::abrir(&r).ok());
        let zonas = ruta_zonas(&app).and_then(|r| std::fs::read(r).ok()).and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default();
        Obrero {
            app,
            cfg,
            memoria,
            zonas,
            juego: None,
            ritmo: Ritmo::default(),
            ultimo: String::new(),
            zona_vista: Rect::default(),
            fallido: String::new(),
            negras: 0,
            ya_tradujo: false,
            a_mano: None,
            letrero_hasta: None,
        }
    }

    fn trabajar(mut self, rx: Receiver<(u64, Orden)>) {
        loop {
            let mut espera = if AUTO.load(Ordering::SeqCst) || self.a_mano.is_some() { CADA } else { Duration::from_secs(3600) };
            if let Some(h) = self.letrero_hasta {
                espera = espera.min(h.saturating_duration_since(Instant::now()));
            }
            match rx.recv_timeout(espera) {
                Ok((_, Orden::Salir)) | Err(RecvTimeoutError::Disconnected) => break,
                Ok((turno, orden)) => self.orden(turno, orden),
                Err(RecvTimeoutError::Timeout) => self.tic(),
            }
        }
    }

    fn olvidar(&mut self) {
        self.ritmo = Ritmo::default();
        self.ultimo.clear();
    }

    fn orden(&mut self, turno: u64, orden: Orden) {
        let vigente = || TURNO.load(Ordering::SeqCst) == turno;
        match orden {
            Orden::Ahora(Some(v)) if vigente() => {
                // Segundo toque: quitar la traducción (un letrero no cuenta).
                if rp::viendo() && !AUTO.load(Ordering::SeqCst) && self.letrero_hasta.is_none() {
                    ocultar();
                } else {
                    self.letrero_hasta = None;
                    self.ahora(turno, &v);
                }
            }
            Orden::Auto(Some(v)) => {
                if AUTO.swap(false, Ordering::SeqCst) {
                    ocultar();
                    self.letrero(turno, v.rect, "Traducción automática apagada", 2);
                } else if !rp::se_esconde_de_capturas() {
                    self.error(turno, v.rect, "El modo automático necesita Windows 10 (2004) o más nuevo.");
                } else {
                    let clave = clave_juego(&v);
                    self.olvidar();
                    self.fallido.clear();
                    self.negras = 0;
                    let r = v.rect;
                    self.juego = Some((v, clave));
                    AUTO.store(true, Ordering::SeqCst);
                    self.letrero(turno, r, "Traducción automática encendida", 2);
                }
            }
            Orden::Zona(Some(v)) if vigente() => {
                ocultar();
                self.letrero_hasta = None;
                let Some(z) = rp::elegir_zona(v.rect, "Marca con el ratón dónde sale el texto. Esc para cancelar.") else {
                    self.olvidar();
                    return;
                };
                if !vigente() {
                    return;
                }
                let f = a_fraccion(z, v.rect);
                if f[2] * f[3] < 0.02 {
                    self.zonas.remove(&clave_juego(&v));
                } else {
                    self.zonas.insert(clave_juego(&v), f);
                }
                self.guardar_zonas();
                self.olvidar();
                self.ahora(turno, &v);
            }
            Orden::Nueva => {
                ocultar();
                self.letrero_hasta = None;
                self.olvidar();
                self.fallido.clear();
                self.negras = 0;
                self.ya_tradujo = false;
            }
            _ => {}
        }
    }

    fn tic(&mut self) {
        if let Some(h) = self.letrero_hasta {
            if Instant::now() < h {
                return;
            }
            self.letrero_hasta = None;
            ocultar();
            self.olvidar();
        }
        if AUTO.load(Ordering::SeqCst) {
            self.a_mano = None;
            self.automatico();
        } else if let Some(id) = self.a_mano {
            // Con Alt+Tab o al cerrar el juego, los carteles no se quedan flotando en el escritorio.
            if !rp::viendo() {
                self.a_mano = None;
            } else if rp::ventana_delante().is_none_or(|d| d.id != id) {
                self.a_mano = None;
                ocultar();
            }
        }
    }

    fn automatico(&mut self) {
        let turno = TURNO.load(Ordering::SeqCst);
        let Some((v, clave)) = self.juego.clone() else { return };
        let ahora = rp::ventana(v.id);
        let delante = rp::ventana_delante();
        // Algunos juegos cambian de ventana (pantalla completa, lanzador): sirve la del mismo programa.
        let v = match (ahora, delante) {
            (Some(a), Some(d)) if a.id == d.id => a,
            (_, Some(d)) if d.pid == v.pid => d,
            (a, _) => {
                ocultar();
                self.olvidar();
                if a.is_none() && proceso(v.pid).is_none() {
                    AUTO.store(false, Ordering::SeqCst);
                    self.juego = None;
                }
                return;
            }
        };
        self.juego = Some((v.clone(), clave.clone()));
        let zona = match self.zonas.get(&clave) {
            Some(f) => de_fraccion(*f, v.rect),
            None => de_fraccion([0.0, 0.6, 1.0, 0.4], v.rect),
        };
        if zona != self.zona_vista {
            self.zona_vista = zona;
            ocultar();
            self.olvidar();
        }
        let foto = match rp::capturar(v.id, zona) {
            Ok(f) => f,
            Err(Fallo::Negra) => {
                self.negras += 1; // un fundido a negro es normal
                if self.negras == 5 {
                    self.fallo(turno, v.rect, Fallo::Negra);
                }
                return;
            }
            Err(Fallo::SinVentana) => return,
            Err(e) => {
                AUTO.store(false, Ordering::SeqCst);
                return self.fallo(turno, v.rect, e);
            }
        };
        self.negras = 0;
        if !self.ritmo.toca_leer(Instant::now(), rp::huella(&foto)) {
            return;
        }
        let origen = self.copia_cfg().origen;
        let lineas = match rp::leer(&foto, &origen) {
            Ok(l) => l,
            Err(e) => {
                AUTO.store(false, Ordering::SeqCst);
                return self.fallo(turno, v.rect, e);
            }
        };
        let parrafos: Vec<Parrafo> = agrupar(&lineas, &origen).into_iter().filter(|p| sirve(&p.texto, &origen)).collect();
        let leido: String = parrafos.iter().flat_map(|p| p.texto.split_whitespace()).collect();
        if leido.is_empty() {
            ocultar();
            self.ultimo.clear();
            return;
        }
        if leido == self.ultimo || leido == self.fallido {
            return;
        }
        let espera = !self.ya_tradujo;
        match self.traducir(turno, v.rect, &parrafos, espera) {
            Some(Ok(t)) => {
                if self.poner(turno, v.rect, zona, &parrafos, &t) {
                    self.ultimo = leido;
                } else {
                    self.ritmo = Ritmo::default();
                }
            }
            Some(Err(e)) => {
                self.fallido = leido;
                self.error(turno, v.rect, &e);
            }
            None => self.ritmo = Ritmo::default(), // llegó otra orden
        }
    }

    /// Traducir una vez: la zona guardada de este juego, o toda la ventana.
    fn ahora(&mut self, turno: u64, v: &Ventana) {
        let Some(v) = rp::ventana(v.id) else { return };
        let zona = self.zonas.get(&clave_juego(&v)).map_or(v.rect, |f| de_fraccion(*f, v.rect));
        if !rp::se_esconde_de_capturas() && rp::viendo() {
            ocultar();
            std::thread::sleep(Duration::from_millis(60));
        }
        let origen = self.copia_cfg().origen;
        let lineas = match rp::capturar(v.id, zona).and_then(|f| rp::leer(&f, &origen)) {
            Ok(l) => l,
            Err(e) => return self.fallo(turno, v.rect, e),
        };
        let parrafos: Vec<Parrafo> = agrupar(&lineas, &origen).into_iter().filter(|p| sirve(&p.texto, &origen)).collect();
        if parrafos.is_empty() {
            return self.error(turno, v.rect, &format!("No encontré texto en {}.", nombre_idioma(&origen)));
        }
        match self.traducir(turno, v.rect, &parrafos, true) {
            Some(Ok(t)) => {
                if self.poner(turno, v.rect, zona, &parrafos, &t) {
                    self.a_mano = Some(v.id);
                }
            }
            Some(Err(e)) => self.error(turno, v.rect, &e),
            None => {}
        }
    }

    fn copia_cfg(&self) -> Cfg {
        self.cfg.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// Primero la memoria; lo que falte va en un solo pedido. None = llegó otra orden.
    fn traducir(&mut self, turno: u64, dentro: Rect, parrafos: &[Parrafo], avisar_espera: bool) -> Option<Result<Vec<String>, String>> {
        let cfg = self.copia_cfg();
        let (o, d) = (cfg.origen.as_str(), cfg.destino.as_str());
        let mut salida: Vec<Option<String>> = parrafos.iter().map(|p| self.memoria.as_ref().and_then(|m| m.buscar(o, d, &p.texto))).collect();
        let faltan: BTreeMap<String, String> = salida.iter().enumerate().filter(|(_, t)| t.is_none()).map(|(i, _)| (i.to_string(), parrafos[i].texto.clone())).collect();
        if !faltan.is_empty() {
            let pedido = tauri::async_runtime::block_on(async {
                let f = proveedores::traducir(&CLIENTE, &cfg.proveedor, o, d, &faltan);
                tokio::pin!(f);
                let inicio = Instant::now();
                let mut avisado = false;
                loop {
                    if let Ok(r) = tokio::time::timeout(Duration::from_millis(100), &mut f).await {
                        return Some(r.map_err(|e| match e {
                            FalloTr::Grave(m) | FalloTr::Leve(m) | FalloTr::Rota(m) => format!("El traductor falló: {m}"),
                            FalloTr::Esperar(s) => format!("El traductor pide esperar {s} segundos."),
                        }));
                    }
                    if TURNO.load(Ordering::SeqCst) != turno {
                        return None;
                    }
                    if avisar_espera && !avisado && inicio.elapsed() > Duration::from_millis(700) {
                        avisado = mostrar(turno, dentro, vec![letrero(dentro, "Traduciendo…")]);
                    }
                    if inicio.elapsed() > TOPE {
                        return Some(Err("El traductor tardó demasiado. Si es la primera vez, aún se está descargando: prueba en un momento.".into()));
                    }
                }
            });
            let nuevas = match pedido? {
                Ok(n) => n,
                Err(e) => return Some(Err(e)),
            };
            for (k, t) in nuevas {
                let Ok(i) = k.parse::<usize>() else { continue };
                if i >= salida.len() || t.trim().is_empty() {
                    continue;
                }
                if let Some(m) = &self.memoria {
                    let _ = m.guardar(o, d, &parrafos[i].texto, &t, "pantalla");
                }
                salida[i] = Some(t);
            }
            self.ya_tradujo = true;
        }
        Some(Ok(salida.into_iter().zip(parrafos).map(|(t, p)| t.unwrap_or_else(|| p.texto.clone())).collect()))
    }

    /// Un cartel por párrafo; lo que queda igual que el original no se tapa.
    fn poner(&mut self, turno: u64, dentro: Rect, zona: Rect, parrafos: &[Parrafo], traducidos: &[String]) -> bool {
        let carteles: Vec<Cartel> = parrafos
            .iter()
            .zip(traducidos)
            .filter(|(p, t)| p.texto.trim() != t.trim())
            .map(|(p, t)| Cartel { rect: Rect { x: zona.x + p.rect.x, y: zona.y + p.rect.y, ..p.rect }, texto: t.clone(), letra: p.letra })
            .collect();
        self.letrero_hasta = None;
        if carteles.is_empty() {
            ocultar();
            return true;
        }
        mostrar(turno, dentro, carteles)
    }

    fn letrero(&mut self, turno: u64, dentro: Rect, texto: &str, segundos: u64) {
        if mostrar(turno, dentro, vec![letrero(dentro, texto)]) {
            self.letrero_hasta = Some(Instant::now() + Duration::from_secs(segundos));
        }
    }

    /// Se dice en el juego y en REX.
    fn error(&mut self, turno: u64, dentro: Rect, texto: &str) {
        let _ = self.app.emit("pantalla-aviso", texto);
        self.letrero(turno, dentro, texto, 5);
    }

    fn fallo(&mut self, turno: u64, dentro: Rect, f: Fallo) {
        let texto = match f {
            Fallo::Negra => "No puedo ver este juego. Ponlo en ventana o en pantalla completa sin bordes.".to_string(),
            Fallo::SinIdioma => format!("Falta el lector de {}. Instálalo en REX, en Traducir.", nombre_idioma(&self.copia_cfg().origen)),
            Fallo::SinVentana => return,
            Fallo::Otro(e) => format!("No pude leer la pantalla: {e}"),
        };
        self.error(turno, dentro, &texto);
    }

    fn guardar_zonas(&self) {
        let Some(ruta) = ruta_zonas(&self.app) else { return };
        let tmp = ruta.with_extension("json.tmp");
        if serde_json::to_vec_pretty(&self.zonas).ok().is_some_and(|t| std::fs::write(&tmp, t).is_ok()) {
            let _ = std::fs::rename(&tmp, &ruta);
        }
    }
}

fn ruta_zonas(app: &AppHandle) -> Option<std::path::PathBuf> {
    let d = app.path().app_data_dir().ok()?;
    std::fs::create_dir_all(&d).ok()?;
    Some(d.join("pantalla_zonas.json"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(texto: &str, x: i32, y: i32, w: i32) -> Linea {
        Linea { texto: texto.into(), rect: Rect { x, y, w, h: 20 } }
    }
    fn textos(l: &[Linea], idioma: &str) -> Vec<String> {
        agrupar(l, idioma).into_iter().map(|p| p.texto).collect()
    }

    #[test]
    fn un_dialogo_de_tres_renglones_queda_junto() {
        let d = [l("I never thought the old light-", 100, 400, 600), l("house would still be standing after", 100, 428, 590), l("all these years.", 100, 456, 250)];
        assert_eq!(textos(&d, "en"), ["I never thought the old lighthouse would still be standing after all these years."]);
        let p = &agrupar(&d, "en")[0];
        assert_eq!((p.rect, p.letra), (Rect { x: 100, y: 400, w: 600, h: 76 }, 20));
    }

    #[test]
    fn un_menu_no_se_junta() {
        let m = [l("New game", 100, 100, 120), l("Load", 100, 126, 60), l("Options", 100, 152, 100)];
        assert_eq!(textos(&m, "en"), ["New game", "Load", "Options"]);
    }

    #[test]
    fn el_japones_se_pega_sin_espacios() {
        let j = [l("あの灯台がまだ残っているとは", 50, 300, 420), l("思わなかった。", 50, 326, 200)];
        assert_eq!(textos(&j, "ja"), ["あの灯台がまだ残っているとは思わなかった。"]);
    }

    #[test]
    fn dos_columnas_no_se_mezclan() {
        let c = [
            l("The left side talks about swords", 0, 100, 300),
            l("The right side talks about magic", 500, 100, 300),
            l("and shields.", 0, 126, 120),
            l("and potions.", 500, 126, 120),
        ];
        assert_eq!(textos(&c, "en"), ["The left side talks about swords and shields.", "The right side talks about magic and potions."]);
    }

    #[test]
    fn el_filtro_quita_la_basura() {
        assert!(sirve("HP up", "en") && !sirve("12/40", "en") && !sirve("x 3", "en"));
        assert!(sirve("つづける", "ja") && !sirve("START", "ja") && sirve("开始游戏", "zh"));
        assert!(sirve("시작", "ko") && sirve("Начать", "ru") && !sirve("Menu", "ru"));
    }

    #[test]
    fn el_automatico_espera_a_que_se_quede_quieta() {
        let (mut r, t) = (Ritmo::default(), Instant::now());
        let en = |ms| t + Duration::from_millis(ms);
        let a = vec![10u8; 40];
        let b = vec![90u8; 40];
        assert!(!r.toca_leer(en(0), a.clone()));
        assert!(r.toca_leer(en(400), a.clone())); // dos iguales
        assert!(!r.toca_leer(en(800), a)); // ya leída
        assert!(!r.toca_leer(en(1200), b.clone())); // cambiando
        assert!(r.toca_leer(en(1600), b));
        // Fondo animado: nunca se queda quieta, se lee a los 1,5 s.
        let leidas: Vec<bool> = (0..6).map(|i| r.toca_leer(en(2000 + i * 400), vec![(i % 2) as u8 * 200; 40])).collect();
        assert_eq!(leidas, [false, false, false, false, true, false]);
    }

    #[test]
    fn la_zona_sigue_a_la_ventana() {
        let v = Rect { x: 100, y: 50, w: 800, h: 600 };
        let z = Rect { x: 180, y: 410, w: 640, h: 180 };
        let f = a_fraccion(z, v);
        assert!(f.iter().zip([0.1, 0.6, 0.8, 0.3]).all(|(a, b)| (a - b).abs() < 1e-9), "{f:?}");
        assert_eq!(de_fraccion(f, v), z);
        assert_eq!(de_fraccion(f, Rect { x: 0, y: 0, w: 1600, h: 1200 }), Rect { x: 160, y: 720, w: 1280, h: 360 });
        // Lo marcado fuera de la ventana se recorta.
        assert_eq!(a_fraccion(Rect { x: 0, y: 0, w: 2000, h: 2000 }, v), [0.0, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn atajos_repetidos_o_sin_modificador() {
        let a = |c: u32, alt: bool| Atajo { ctrl: false, alt, shift: false, c, n: "x".into() };
        let de = |x, y, z| Atajos { ahora: x, auto: y, zona: z };
        assert!(revisar_atajos(&de(a(84, true), a(89, true), a(120, false))).is_ok());
        assert!(revisar_atajos(&de(a(84, false), a(89, true), a(90, true))).is_err());
        assert!(revisar_atajos(&de(a(84, true), a(84, true), a(90, true))).is_err());
    }
}
