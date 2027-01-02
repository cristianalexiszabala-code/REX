// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Traducir las imágenes de un juego: conecta el crate rex-imagenes con la app. Baja el lector,
//! lee y traduce en segundo plano (un juego a la vez, apartándose mientras juegas), avisa con
//! "imagenes", y pone o quita las traducidas.

use crate::historial::{self, Nueva, Reversa};
use crate::traduccion::memoria::Memoria;
use crate::traduccion::proveedores::{self, Config, Fallo};
use crate::traduccion::{calidad, ruta_memoria};
use base64::Engine;
use rex_imagenes::image::{self, imageops, RgbaImage};
use rex_imagenes::sitio::{Entrada, Sitio};
use rex_imagenes::{Bloque, Lector};
use rex_texturas::juego::{self, Juego, Motor};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

const DESCARGA_ID: &str = "imagenes-lector";
/// Textos distintos por envío al traductor.
const TANDA: usize = 40;
/// Imágenes leídas que esperan traducción como mucho (para guardar el avance seguido).
const ESPERA_MAX: usize = 25;

/// El único trabajo: su carpeta y el botón de parar.
static ACTUAL: Mutex<Option<(String, Arc<AtomicBool>)>> = Mutex::new(None);
/// textos.json se abre, cambia y guarda de uno en uno.
static CANDADO: Mutex<()> = Mutex::new(());

fn clave(carpeta: &str) -> String {
    carpeta.trim_end_matches(['/', '\\']).replace('\\', "/").to_lowercase()
}

fn actual() -> MutexGuard<'static, Option<(String, Arc<AtomicBool>)>> {
    ACTUAL.lock().unwrap_or_else(|p| p.into_inner())
}

fn candado() -> MutexGuard<'static, ()> {
    CANDADO.lock().unwrap_or_else(|p| p.into_inner())
}

struct Turno(Arc<AtomicBool>);
impl Turno {
    fn tomar(carpeta: &str) -> Result<Turno, String> {
        if crate::texturas::trabajando() {
            return Err("REX está mejorando las texturas de un juego. Espera a que termine o páralo.".into());
        }
        let mut a = actual();
        if let Some((c, _)) = a.as_ref() {
            return Err(if *c == clave(carpeta) { "Ya estoy con las imágenes de este juego" } else { "Ya estoy con las imágenes de otro juego. Espera a que termine o páralo." }.into());
        }
        let parar = Arc::new(AtomicBool::new(false));
        *a = Some((clave(carpeta), parar.clone()));
        Ok(Turno(parar))
    }
}
impl Drop for Turno {
    fn drop(&mut self) {
        *actual() = None;
    }
}

pub fn trabajando() -> bool {
    actual().is_some()
}

pub fn este(carpeta: &str) -> bool {
    actual().as_ref().is_some_and(|(c, _)| *c == clave(carpeta))
}

/// Al cerrar REX: para el trabajo y espera un momento.
pub fn al_salir() {
    let Some(parar) = actual().as_ref().map(|(_, p)| p.clone()) else { return };
    parar.store(true, Ordering::SeqCst);
    let t = Instant::now();
    while trabajando() && t.elapsed() < Duration::from_secs(2) {
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn casa(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("imagenes"))
}

fn lector_listo(dir: &Path) -> bool {
    rex_imagenes::MODELOS.iter().all(|(_, n)| dir.join(n).is_file())
}

fn abrir(app: &AppHandle, carpeta: &str) -> Option<Juego> {
    crate::texturas::abrir_con(app, carpeta, juego::abrir_para_texto)
}

fn sitio(app: &AppHandle, carpeta: &str) -> Result<Sitio, String> {
    Sitio::abrir(abrir(app, carpeta).ok_or("No encontré el juego en esa carpeta")?)
}

#[derive(Serialize, Default)]
pub struct Vista {
    motor: &'static str,
    total: usize,
    /// Imágenes ya leídas y cuántas traen texto.
    leidas: usize,
    con_texto: usize,
    /// Las que quedarían traducidas al poner.
    traducibles: usize,
    puestas: usize,
    lector: bool,
    origen: String,
    destino: String,
    trabajando: bool,
    por_leer: bool,
    /// Solo DirectX: el cargador (.dll) aún no está en el juego.
    falta_dll: bool,
    /// Solo DirectX: el archivo que REX pone en el juego.
    dll: &'static str,
    /// Por qué aquí no se puede («trampas: …», «otra» u «motor»).
    no: Option<String>,
}

#[tauri::command]
pub async fn imagenes_ver(app: AppHandle, carpeta: String) -> Result<Vista, String> {
    let lector = lector_listo(&casa(&app)?.join("lector"));
    tauri::async_runtime::spawn_blocking(move || {
        let trabajando = este(&carpeta);
        let Some(j) = abrir(&app, &carpeta) else {
            return Ok(Vista { motor: "no", no: Some("motor".into()), ..Default::default() });
        };
        let _c = candado();
        let s = Sitio::abrir(j)?;
        let j = &s.juego;
        let e = &s.textos.imagenes;
        let mut v = Vista {
            motor: crate::texturas::nombre_motor(j.motor), total: j.texturas.len(), leidas: e.len(),
            con_texto: e.values().filter(|e| !e.bloques.is_empty()).count(), traducibles: s.por_poner(), puestas: s.puestas(),
            lector, origen: s.textos.origen.clone(), destino: s.textos.destino.clone(), trabajando,
            por_leer: j.motor == Motor::Godot && !rex_texturas::godot::leido(&j.raiz), ..Default::default()
        };
        if j.motor == Motor::Directx {
            v.falta_dll = !j.puesto();
            v.dll = j.dll_directx();
            let trampas = crate::texturas::antitrampas(j, &carpeta);
            v.no = if !trampas.is_empty() { Some(format!("trampas:{}", trampas.join(", "))) } else if v.falta_dll && crate::texturas::ajena(j) { Some("otra".into()) } else { None };
        }
        Ok(v)
    }).await.map_err(|e| format!("Fallo interno: {e}"))?
}

#[derive(Serialize, Clone, Default)]
struct Evento {
    carpeta: String,
    fase: &'static str,
    hechas: usize,
    total: usize,
    con_texto: usize,
    mensaje: String,
}

/// Saca del paquete solo los dos modelos. Quedan los dos o no queda ninguno.
fn instalar_lector(zip: &Path, huella: &str, esperada: &str, destino: &Path) -> Result<(), String> {
    if !huella.eq_ignore_ascii_case(esperada) {
        let _ = fs::remove_file(zip);
        return Err("El lector que llegó no es el original, así que no lo abrí. Inténtalo de nuevo.".into());
    }
    let tmp = destino.with_extension("tmp");
    let _ = fs::remove_dir_all(&tmp);
    let r = (|| -> Result<(), String> {
        fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        let mut z = zip::ZipArchive::new(fs::File::open(zip).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        for (dentro, nombre) in rex_imagenes::MODELOS {
            let mut f = z.by_name(dentro).map_err(|e| e.to_string())?;
            std::io::copy(&mut f, &mut fs::File::create(tmp.join(nombre)).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        }
        let _ = fs::remove_dir_all(destino);
        fs::rename(&tmp, destino).map_err(|e| e.to_string())
    })();
    let _ = fs::remove_file(zip);
    if r.is_err() {
        let _ = fs::remove_dir_all(&tmp);
    }
    r.map_err(|e| format!("No pude preparar el lector: {e}"))
}

async fn asegurar_lector(dir: &Path) -> Result<(), String> {
    let destino = dir.join("lector");
    if lector_listo(&destino) {
        return Ok(());
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let (url, esperada) = rex_imagenes::DESCARGA;
    let (zip, huella) = crate::descargas::a_archivo(DESCARGA_ID, "el lector de imágenes", url, &dir.join("lector.zip")).await?;
    instalar_lector(&zip, &huella, esperada, &destino)
}

/// Traduce textos distintos. Lo que salga mal no aparece en el resultado.
/// Err = el traductor no responde: lo leído no se anota y se sigue otro día.
fn traducir(memoria: Option<&Memoria>, cliente: &reqwest::Client, cfg: &Config, o: &str, d: &str, textos: &BTreeSet<String>, parar: &AtomicBool) -> Result<Option<HashMap<String, String>>, String> {
    let mut hechas: HashMap<String, String> = textos.iter().filter_map(|t| Some((t.clone(), memoria?.buscar(o, d, t)?))).collect();
    let faltan: Vec<&String> = textos.iter().filter(|t| !hechas.contains_key(*t)).collect();
    for tanda in faltan.chunks(cfg.lote.clamp(1, TANDA)) {
        let pedido: BTreeMap<String, String> = tanda.iter().enumerate().map(|(i, t)| (i.to_string(), (*t).clone())).collect();
        let mut intento = 0;
        loop {
            let r = tauri::async_runtime::block_on(async {
                let f = proveedores::traducir(cliente, cfg, o, d, &pedido);
                tokio::pin!(f);
                loop {
                    if let Ok(r) = tokio::time::timeout(Duration::from_millis(100), &mut f).await { return Some(r); }
                    if parar.load(Ordering::SeqCst) { return None; }
                }
            });
            let Some(r) = r else { return Ok(None) };
            let (espera, motivo) = match r {
                Ok(nuevas) => {
                    for (i, t) in nuevas {
                        let Some(original) = i.parse::<usize>().ok().and_then(|i| tanda.get(i)) else { continue };
                        if t.trim().is_empty() || calidad::revisar(original, &t, o, d).is_some() { continue; }
                        if let Some(m) = memoria { let _ = m.guardar(o, d, original, &t, &cfg.nombre()); }
                        hechas.insert((*original).clone(), t);
                    }
                    break;
                }
                Err(Fallo::Grave(m)) => return Err(format!("El traductor falló: {m}")),
                Err(Fallo::Esperar(s)) => (s.min(60), format!("El traductor pide esperar {s} segundos.")),
                Err(Fallo::Leve(m)) => (2, format!("El traductor falló: {m}")),
                // Respondió sin nada que sirva: si insiste, esos textos quedan como están.
                Err(Fallo::Rota(_)) => (1, String::new()),
            };
            intento += 1;
            if intento > 3 {
                if motivo.is_empty() { break; }
                return Err(motivo);
            }
            let t = Instant::now();
            while t.elapsed() < Duration::from_secs(espera) {
                if parar.load(Ordering::SeqCst) { return Ok(None); }
                std::thread::sleep(Duration::from_millis(100));
            }
        }
    }
    Ok(Some(hechas))
}

/// Solo letras y números, en minúsculas.
fn pelado(t: &str) -> String {
    t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// ¿El texto es el nombre del juego (o buena parte de él)? Es el logo: no se traduce.
/// Una palabra suelta no basta: «Save» en «Save the World» es un botón.
fn es_logo(texto: &str, nombre: &str) -> bool {
    let (t, n) = (pelado(texto), pelado(nombre));
    !t.is_empty() && (t == n || (t.chars().count() >= 4 && t.chars().count() * 5 >= n.chars().count() * 2 && n.contains(&t)))
}

/// Lee lo que falte y lo traduce por tandas, guardando sobre la marcha. Ok(true) = lo paró el jugador.
#[allow(clippy::too_many_arguments)]
fn trabajar(
    s: &mut Sitio,
    nombre: &str,
    leer: &dyn Fn(&RgbaImage) -> Vec<(Bloque, bool)>,
    traducir: &dyn Fn(&BTreeSet<String>) -> Result<Option<HashMap<String, String>>, String>,
    parar: &AtomicBool,
    hay_juego: &dyn Fn() -> bool,
    avisar: &dyn Fn(usize, usize, usize),
) -> Result<bool, String> {
    let todas: Vec<String> = s.juego.texturas.iter().map(|t| t.clave.clone()).collect();
    let total = todas.len();
    let faltan: Vec<&String> = todas.iter().filter(|c| !s.textos.imagenes.contains_key(*c)).collect();
    let mut hechas = total - faltan.len();
    let mut con_texto = s.textos.imagenes.values().filter(|e| !e.bloques.is_empty()).count();
    avisar(hechas, total, con_texto);
    let mut cola: Vec<(String, Vec<Bloque>, String, bool)> = vec![];
    let mut pendientes = BTreeSet::new();
    for (i, c) in faltan.iter().enumerate() {
        while hay_juego() && !parar.load(Ordering::SeqCst) {
            std::thread::sleep(Duration::from_millis(500));
        }
        if parar.load(Ordering::SeqCst) {
            return Ok(true);
        }
        let (leidos, huella) = match s.leer(c) {
            Some((im, h)) => (leer(&im), h),
            None => Default::default(),
        };
        let dudosa = leidos.iter().any(|(_, d)| *d);
        let bloques: Vec<Bloque> = leidos.into_iter().map(|(b, _)| b).collect();
        hechas += 1;
        if !bloques.is_empty() { con_texto += 1; }
        pendientes.extend(bloques.iter().filter(|b| !es_logo(&b.texto, nombre)).map(|b| b.texto.clone()));
        cola.push(((*c).clone(), bloques, huella, dudosa));
        if pendientes.len() >= TANDA || cola.len() >= ESPERA_MAX || i + 1 == faltan.len() {
            let Some(t) = traducir(&pendientes)? else { return Ok(true) };
            let _c = candado();
            for (c, mut bloques, h, dudosa) in cola.drain(..) {
                for b in &mut bloques {
                    b.traduccion = if es_logo(&b.texto, nombre) { String::new() } else { t.get(&b.texto).cloned().unwrap_or_default() };
                }
                s.anotar(&c, bloques, h, dudosa);
            }
            s.guardar()?;
            pendientes.clear();
        }
        avisar(hechas, total, con_texto);
    }
    Ok(false)
}

/// Los textos de otro idioma ya no valen.
fn cambiar_idiomas(s: &mut Sitio, origen: &str, destino: &str) -> Result<(), String> {
    if s.textos.origen == origen && s.textos.destino == destino {
        return Ok(());
    }
    if !s.textos.imagenes.is_empty() {
        if s.puestas() > 0 {
            return Err("Para cambiar de idioma, primero quita las imágenes del juego.".into());
        }
        s.textos.imagenes.clear();
    }
    s.textos.origen = origen.into();
    s.textos.destino = destino.into();
    s.guardar()
}

async fn hacer(app: AppHandle, carpeta: String, nombre: String, cfg: Config, origen: String, destino: String, turno: Turno) {
    let parar = turno.0.clone();
    let ultimo = Arc::new(Mutex::new(Evento { carpeta: carpeta.clone(), ..Default::default() }));
    let r: Result<bool, String> = async {
        let dir = casa(&app)?;
        if !lector_listo(&dir.join("lector")) {
            let _ = app.emit("imagenes", Evento { carpeta: carpeta.clone(), fase: "bajando", ..Default::default() });
            asegurar_lector(&dir).await?;
        }
        if parar.load(Ordering::SeqCst) {
            return Ok(true);
        }
        let (app2, c, parar2, ultimo2) = (app.clone(), carpeta.clone(), parar.clone(), ultimo.clone());
        tauri::async_runtime::spawn_blocking(move || {
            let mut j = abrir(&app2, &c).ok_or("No encontré el juego en esa carpeta")?;
            if j.motor == Motor::Godot && !rex_texturas::godot::leido(&j.raiz) {
                j.leer(&|| parar2.load(Ordering::SeqCst))?;
                if parar2.load(Ordering::SeqCst) { return Ok(true); }
                j = abrir(&app2, &c).ok_or("No encontré el juego en esa carpeta")?;
            }
            let mut s = {
                let _c = candado();
                let mut s = Sitio::abrir(j)?;
                cambiar_idiomas(&mut s, &origen, &destino)?;
                s
            };
            let lector = Lector::abrir(&casa(&app2)?.join("lector"))?;
            let memoria = ruta_memoria(&app2).ok().and_then(|r| Memoria::abrir(&r).ok());
            let cliente = reqwest::Client::builder().timeout(Duration::from_secs(180)).build().map_err(|e| e.to_string())?;
            let base = Evento { carpeta: c.clone(), fase: "trabajando", ..Default::default() };
            trabajar(
                &mut s,
                &nombre,
                // Una imagen rara no detiene las demás.
                &|im| lector.leer(im, &origen).unwrap_or_default().into_iter().map(|b| { let d = rex_imagenes::dudosa(im, &b); (b, d) }).collect(),
                &|textos| traducir(memoria.as_ref(), &cliente, &cfg, &origen, &destino, textos, &parar2),
                &parar2,
                &crate::acelerador::hay_juego_abierto,
                &|hechas, total, con_texto| {
                    let e = Evento { hechas, total, con_texto, ..base.clone() };
                    *ultimo2.lock().unwrap_or_else(|p| p.into_inner()) = e.clone();
                    if !crate::acelerador::hay_juego_abierto() {
                        let _ = app2.emit("imagenes", e);
                    }
                },
            )
        }).await.map_err(|e| format!("Fallo interno: {e}"))?
    }.await;
    let mut e = ultimo.lock().unwrap_or_else(|p| p.into_inner()).clone();
    (e.fase, e.mensaje) = match r {
        Ok(true) => ("parada", String::new()),
        Err(_) if parar.load(Ordering::SeqCst) => ("parada", String::new()),
        Ok(false) => ("lista", String::new()),
        Err(m) => ("error", m),
    };
    drop(turno); // antes de avisar: la página vuelve a preguntar al recibirlo
    if !crate::acelerador::hay_juego_abierto() {
        crate::webview_ram::despertar(&app);
    }
    let _ = app.emit("imagenes", e);
}

/// El lector conoce unos idiomas; las letras de REX, otros.
fn idiomas_validos(origen: &str, destino: &str) -> Result<(), String> {
    let nombre = |c: &str| match c { "ko" => "coreano", "ru" => "ruso", "ja" => "japonés", "zh" | "zh-Hans" | "zh-Hant" => "chino", "ar" => "árabe", "th" => "tailandés", "vi" => "vietnamita", o => o }.to_string();
    if !rex_imagenes::ORIGENES.contains(&origen) {
        return Err(format!("El lector todavía no sabe {}.", nombre(origen)));
    }
    if !rex_imagenes::DESTINOS.contains(&destino) {
        return Err(format!("REX todavía no tiene letras para escribir en {}.", nombre(destino)));
    }
    Ok(())
}

#[tauri::command]
pub fn imagenes_buscar(app: AppHandle, carpeta: String, nombre: String, cfg: Config, origen: String, destino: String) -> Result<(), String> {
    idiomas_validos(&origen, &destino)?;
    let turno = Turno::tomar(&carpeta)?;
    tauri::async_runtime::spawn(hacer(app, carpeta, nombre, cfg, origen, destino, turno));
    Ok(())
}

#[tauri::command]
pub fn imagenes_parar() {
    if let Some((_, p)) = actual().as_ref() {
        p.store(true, Ordering::SeqCst);
        crate::descargas::descarga_cancelar(DESCARGA_ID.into());
    }
}

#[derive(Serialize)]
pub struct Fila {
    clave: String,
    bloques: Vec<Bloque>,
    usar: bool,
    dudosa: bool,
    puesta: bool,
}

fn fila(clave: &str, e: &Entrada) -> Fila {
    Fila { clave: clave.into(), bloques: e.bloques.clone(), usar: e.usar, dudosa: e.dudosa, puesta: e.huella.is_some() }
}

#[derive(Serialize)]
pub struct Lista {
    total: usize,
    filas: Vec<Fila>,
}

/// Las imágenes con texto, de a poco.
#[tauri::command(async)]
pub fn imagenes_lista(app: AppHandle, carpeta: String, desde: usize, cuantas: usize) -> Result<Lista, String> {
    let _c = candado();
    let s = sitio(&app, &carpeta)?;
    let con = || s.textos.imagenes.iter().filter(|(_, e)| !e.bloques.is_empty());
    Ok(Lista { total: con().count(), filas: con().skip(desde).take(cuantas.min(60)).map(|(c, e)| fila(c, e)).collect() })
}

fn data_url(im: RgbaImage) -> Result<String, String> {
    let (w, h) = im.dimensions();
    let m = w.max(h);
    let im = if m > 900 { imageops::resize(&im, (w * 900 / m).max(1), (h * 900 / m).max(1), imageops::FilterType::Triangle) } else { im };
    let mut b = Cursor::new(vec![]);
    im.write_to(&mut b, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b.into_inner())))
}

#[tauri::command(async)]
pub fn imagenes_muestra(app: AppHandle, carpeta: String, clave: String, traducida: bool) -> Result<String, String> {
    let im = {
        let _c = candado();
        let s = sitio(&app, &carpeta)?;
        if traducida { s.pintada(&clave) } else { s.leer(&clave).map(|x| x.0) }
    };
    data_url(im.ok_or("No pude abrir esa imagen")?)
}

/// Abre para cambiar algo: no se puede si se está trabajando con el juego o está abierto.
fn libre(carpeta: &str) -> Result<(), String> {
    if este(carpeta) {
        return Err("Espera a que termine la búsqueda, o párala.".into());
    }
    if crate::texturas::trabajando() {
        return Err("REX está mejorando las texturas de un juego. Espera a que termine o páralo.".into());
    }
    if crate::cheats::juego_abierto_en(carpeta.into()) {
        return Err("Cierra el juego primero.".into());
    }
    Ok(())
}

#[tauri::command(async)]
pub fn imagenes_cambiar(app: AppHandle, carpeta: String, clave: String, usar: bool, traducciones: Vec<String>) -> Result<Fila, String> {
    if este(&carpeta) {
        return Err("Espera a que termine la búsqueda, o párala.".into());
    }
    let memoria = ruta_memoria(&app).ok().and_then(|r| Memoria::abrir(&r).ok());
    let _c = candado();
    let mut s = sitio(&app, &carpeta)?;
    // Si el juego ya tiene las traducidas, se vuelve a poner (también la que se reactiva).
    let reponer = s.puestas() > 0;
    if reponer { libre(&carpeta)?; }
    corregir(&mut s, memoria.as_ref(), &clave, usar, &traducciones)?;
    if reponer { s.poner_una(&clave)?; }
    s.textos.imagenes.get(&clave).map(|e| fila(&clave, e)).ok_or_else(|| "El juego cambió: busca el texto otra vez.".into())
}

/// Guarda la corrección, también en la memoria como hecha a mano.
fn corregir(s: &mut Sitio, memoria: Option<&Memoria>, clave: &str, usar: bool, traducciones: &[String]) -> Result<(), String> {
    let (o, d) = (s.textos.origen.clone(), s.textos.destino.clone());
    let e = s.textos.imagenes.get_mut(clave).ok_or("Esa imagen ya no está")?;
    if traducciones.len() != e.bloques.len() {
        return Err("Los textos de esa imagen cambiaron. Vuelve a abrirla.".into());
    }
    e.usar = usar;
    for (b, t) in e.bloques.iter_mut().zip(traducciones) {
        if b.traduccion == *t { continue; }
        b.traduccion = t.clone();
        if let Some(m) = memoria {
            if t.trim().is_empty() { let _ = m.olvidar_manual(&o, &d, &b.texto); } else { let _ = m.guardar(&o, &d, &b.texto, t, "manual"); }
        }
    }
    s.guardar()
}

fn anotar(app: &AppHandle, carpeta: String, resumen: String) {
    historial::anotar(app, Nueva { tipo: "imagenes", carpeta, resumen, detalles: vec![], reversa: Reversa::Ninguna });
}

#[tauri::command(async)]
pub fn imagenes_poner(app: AppHandle, carpeta: String) -> Result<usize, String> {
    libre(&carpeta)?;
    let n = {
        let _c = candado();
        let mut s = sitio(&app, &carpeta)?;
        let trampas = crate::texturas::antitrampas(&s.juego, &carpeta);
        if !trampas.is_empty() {
            return Err(format!("Este juego usa anti-trampas ({}): REX no le pone nada para no arriesgar tu cuenta.", trampas.join(", ")));
        }
        s.poner()?
    };
    if n > 0 { anotar(&app, carpeta, format!("Imágenes traducidas puestas: {n}")); }
    Ok(n)
}

#[tauri::command(async)]
pub fn imagenes_quitar(app: AppHandle, carpeta: String) -> Result<(), String> {
    libre(&carpeta)?;
    {
        let _c = candado();
        sitio(&app, &carpeta)?.quitar()?;
    }
    anotar(&app, carpeta, "Imágenes traducidas quitadas".into());
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use rex_imagenes::Caja;

    fn juego_de_prueba(n: &str, cuantas: usize) -> (PathBuf, Sitio) {
        let d = std::env::temp_dir().join(format!("rex_img_app_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("renpy")).unwrap();
        fs::create_dir_all(d.join("game/images")).unwrap();
        for i in 0..cuantas {
            image::RgbaImage::from_pixel(32, 32, image::Rgba([i as u8, 0, 0, 255])).save(d.join(format!("game/images/{i:03}.png"))).unwrap();
        }
        let s = Sitio::abrir(juego::abrir_para_texto(&d).unwrap()).unwrap();
        (d, s)
    }

    fn un_bloque(im: &RgbaImage) -> Vec<(Bloque, bool)> {
        let n = im.get_pixel(0, 0)[0];
        vec![(Bloque { texto: format!("Text {n}"), caja: Caja { x: 0, y: 0, w: 8, h: 8 }, ..Default::default() }, n == 1)]
    }

    #[test]
    fn parar_y_seguir_donde_iba() {
        let (d, mut s) = juego_de_prueba("seguir", 60);
        let parar = AtomicBool::new(false);
        let tandas = std::cell::Cell::new(0);
        let traducir = |t: &BTreeSet<String>| {
            tandas.set(tandas.get() + 1);
            Ok(Some(t.iter().map(|x| (x.clone(), format!("es {x}"))).collect()))
        };
        let paro = trabajar(&mut s, "Juego", &un_bloque, &traducir, &parar, &|| false, &|hechas, _, _| if hechas == 30 { parar.store(true, Ordering::SeqCst) }).unwrap();
        assert!(paro && s.textos.imagenes.len() == ESPERA_MAX, "{}", s.textos.imagenes.len());
        parar.store(false, Ordering::SeqCst);
        let mut s = Sitio::abrir(juego::abrir_para_texto(&d).unwrap()).unwrap();
        assert!(!trabajar(&mut s, "Juego", &un_bloque, &traducir, &parar, &|| false, &|_, _, _| {}).unwrap());
        assert_eq!(s.textos.imagenes.len(), 60);
        assert!(s.textos.imagenes.values().all(|e| e.bloques[0].traduccion.starts_with("es Text")));
        // Sobre un dibujo con detalle: entra apagada.
        assert!(s.textos.imagenes["images/001.png"].dudosa && !s.textos.imagenes["images/001.png"].usar);
        assert!(s.textos.imagenes["images/002.png"].usar);
        assert_eq!(tandas.get(), 3);
        // Corregir se recuerda; cambiar de idioma sin nada puesto empieza de cero.
        corregir(&mut s, None, "images/000.png", false, &["Hola".into()]).unwrap();
        assert!(corregir(&mut s, None, "images/000.png", true, &[]).is_err());
        let s2 = Sitio::abrir(juego::abrir_para_texto(&d).unwrap()).unwrap();
        assert!(!s2.textos.imagenes["images/000.png"].usar);
        cambiar_idiomas(&mut s, "ja", "es").unwrap();
        assert!(s.textos.imagenes.is_empty());
    }

    #[test]
    fn si_el_traductor_falla_no_se_anota() {
        let (_, mut s) = juego_de_prueba("falla", 3);
        let r = trabajar(&mut s, "Juego", &un_bloque, &|_| Err("sin clave".into()), &AtomicBool::new(false), &|| false, &|_, _, _| {});
        assert!(r.is_err() && s.textos.imagenes.is_empty());
    }

    #[test]
    fn huella_mala_no_instala_y_la_buena_saca_los_modelos() {
        let d = std::env::temp_dir().join(format!("rex_img_zip_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let hacer_zip = || {
            let mut z = zip::ZipWriter::new(fs::File::create(d.join("p.zip")).unwrap());
            for (n, _) in rex_imagenes::MODELOS {
                z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
                std::io::Write::write_all(&mut z, b"x").unwrap();
            }
            z.finish().unwrap();
        };
        hacer_zip();
        assert!(instalar_lector(&d.join("p.zip"), "mala", "buena", &d.join("lector")).is_err());
        assert!(!d.join("lector").exists() && !d.join("p.zip").exists());
        hacer_zip();
        instalar_lector(&d.join("p.zip"), "ABC", "abc", &d.join("lector")).unwrap();
        assert!(lector_listo(&d.join("lector")));
    }

    #[test]
    fn el_logo_no_se_traduce() {
        assert!(!es_logo("Save", "Save the World") && es_logo("STARDEW", "Stardew Valley"));
        for (t, si) in [("EVENICLE", true), ("Even-icle!", true), ("icle", true), ("Eve", false), ("Start", false), ("...", false)] {
            assert_eq!(es_logo(t, "Evenicle"), si, "{t}");
        }
    }

    #[test]
    fn idiomas_que_no_sabe() {
        assert!(idiomas_validos("ko", "es").unwrap_err().contains("coreano"));
        assert!(idiomas_validos("en", "ja").is_err() && idiomas_validos("ja", "es").is_ok());
    }
}
