// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! «Mejorar texturas»: conecta el crate rex-texturas con la app. Baja el programa que redibuja,
//! trabaja en segundo plano (un juego a la vez), se aparta mientras juegas y avisa con "texturas".

use crate::historial::{self, Nueva, Reversa};
use rex_texturas::directx;
use rex_texturas::juego::{self, Juego, Motor};
use rex_texturas::motor::{self, Calidad};
use rex_texturas::tanda::{self, Avance};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

const DESCARGA_ID: &str = "texturas-programa";

/// El único trabajo de toda la app: su carpeta y el botón de parar.
static ACTUAL: Mutex<Option<(String, Arc<AtomicBool>)>> = Mutex::new(None);

fn clave(carpeta: &str) -> String {
    carpeta.trim_end_matches(['/', '\\']).replace('\\', "/").to_lowercase()
}

fn actual() -> std::sync::MutexGuard<'static, Option<(String, Arc<AtomicBool>)>> {
    ACTUAL.lock().unwrap_or_else(|p| p.into_inner())
}

/// Reserva el trabajo. Se libera al soltar lo que devuelve.
struct Turno(Arc<AtomicBool>);
impl Turno {
    fn tomar(carpeta: &str) -> Result<Turno, String> {
        if crate::imagenes::trabajando() { return Err("REX está traduciendo las imágenes de un juego. Espera a que termine o páralo.".into()); }
        let mut a = actual();
        if let Some((c, _)) = a.as_ref() {
            return Err(if *c == clave(carpeta) { "Ya estoy mejorando las texturas de este juego" } else { "Ya estoy mejorando las texturas de otro juego. Espera a que termine o páralo." }.into());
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

fn este(carpeta: &str) -> bool {
    actual().as_ref().is_some_and(|(c, _)| *c == clave(carpeta))
}

/// Al cerrar REX: para el trabajo y espera un momento a que cierre el programa que redibuja.
pub fn al_salir() {
    let Some(parar) = actual().as_ref().map(|(_, p)| p.clone()) else { return };
    parar.store(true, Ordering::SeqCst);
    let t = Instant::now();
    while trabajando() && t.elapsed() < Duration::from_secs(3) {
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn casa(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("texturas"))
}

pub(crate) fn nombre_motor(m: Motor) -> &'static str {
    match m {
        Motor::Renpy => "renpy",
        Motor::Mv => "mv",
        Motor::Mz => "mz",
        Motor::Directx => "directx",
        Motor::Tyrano => "tyrano",
        Motor::Godot => "godot",
    }
}

/// El juego, por el camino mejor que tenga: su propio motor o, en Windows, DirectX 11.
fn abrir(app: &AppHandle, carpeta: &str) -> Option<Juego> { abrir_con(app, carpeta, juego::abrir) }

/// `propio` = cómo se abren los motores que REX conoce (la traducción de imágenes usa otra lista).
pub(crate) fn abrir_con(app: &AppHandle, carpeta: &str, propio: fn(&Path) -> Option<Juego>) -> Option<Juego> {
    if let Some(j) = propio(Path::new(carpeta)) { return Some(j); }
    if !cfg!(windows) { return None; }
    // Buscar el .exe lee archivos grandes: una vez por juego mientras REX esté abierto.
    static VISTOS: Mutex<Vec<(String, directx::Sitio)>> = Mutex::new(vec![]);
    let vistos = || VISTOS.lock().unwrap_or_else(|p| p.into_inner());
    let ya = vistos().iter().find(|(c, s)| *c == clave(carpeta) && s.carpeta.join(&s.exe).is_file()).map(|(_, s)| s.clone());
    let sitio = match ya {
        Some(s) => s,
        None => {
            let s = directx::buscar(Path::new(carpeta))?;
            vistos().push((clave(carpeta), s.clone()));
            s
        }
    };
    let n = format!("rex-gancho{}{}.dll", if sitio.version == 9 { "9-" } else { "" }, if sitio.de_64 { "64" } else { "32" });
    let dll = [std::env::current_exe().ok().map(|e| e.with_file_name(&n)), app.path().resource_dir().ok().map(|d| d.join(&n))].into_iter().flatten().find(|p| p.is_file());
    Some(juego::abrir_directx(sitio, dll))
}

/// La .dll de REX dentro de un juego con anti-trampas puede costar la cuenta: ahí no se pone.
pub(crate) fn antitrampas(j: &Juego, carpeta: &str) -> Vec<String> {
    if j.motor == Motor::Directx { crate::seguridad::antitrampas_en(Some(Path::new(carpeta)), &[]) } else { vec![] }
}

/// ¿El sitio de la .dll de REX lo ocupa otro programa (ReShade, DXVK)?
pub(crate) fn ajena(j: &Juego) -> bool {
    let p = j.raiz.join(j.dll_directx());
    p.exists() && !directx::es_nuestra(&p)
}

fn pesa(d: &Path) -> u64 {
    fs::read_dir(d).map(|r| r.flatten().map(|e| match e.file_type() {
        Ok(t) if t.is_dir() => pesa(&e.path()),
        _ => e.metadata().map_or(0, |m| m.len()),
    }).sum()).unwrap_or(0)
}

#[derive(Serialize, Default)]
pub struct Vista {
    motor: &'static str,
    total: usize,
    hechas: usize,
    puntos: u64,
    alto_tipico: u32,
    puesto: bool,
    /// Solo DirectX: el archivo que REX pone en el juego.
    dll: &'static str,
    /// Solo Unity y Unreal: la marca para abrirlo con DirectX 11 si usa el 12.
    dx11: Option<&'static str>,
    /// Desde cuándo está puesto (segundos), para saber si ya se jugó con REX.
    puesto_desde: u64,
    /// Godot: sus imágenes no se ven hasta abrirlo una vez.
    por_leer: bool,
    espacio: u64,
    programa: bool,
    trabajando: bool,
    /// Solo DirectX: qué contó el gancho la última vez que se jugó (null = aún no se ha jugado con él).
    jugado: Option<Jugado>,
    /// Solo DirectX: por qué aquí no se puede («trampas: …» o «otra»).
    no: Option<String>,
}

#[derive(Serialize)]
struct Jugado { miradas: u64, puestas: u64, filtros: u64, error: Option<String> }

#[tauri::command]
pub async fn texturas_ver(app: AppHandle, carpeta: String) -> Result<Option<Vista>, String> {
    let programa = motor::programa(&casa(&app)?.join("programa")).is_file();
    tauri::async_runtime::spawn_blocking(move || {
        let trabajando = este(&carpeta);
        let Some(j) = abrir(&app, &carpeta) else {
            // Sin camino para este motor: la pantalla lo dice y ofrece el reescalado.
            return Ok(Path::new(&carpeta).is_dir().then(|| Vista { motor: "no", ..Default::default() }));
        };
        if !trabajando { j.al_dia(); }
        let c = tanda::contar(&j);
        let mut v = Vista { motor: nombre_motor(j.motor), total: c.total, hechas: c.hechas, puntos: c.puntos, alto_tipico: c.alto_tipico, puesto: j.puesto(), espacio: pesa(&j.carpeta_hd()), programa, trabajando, por_leer: j.motor == Motor::Godot && !rex_texturas::godot::leido(&j.raiz), ..Default::default() };
        if j.motor == Motor::Directx {
            v.dll = j.dll_directx();
            v.dx11 = j.sitio.as_ref().and_then(directx::marca_dx11);
            v.puesto_desde = fs::metadata(j.carpeta_hd().join("gancho.txt")).and_then(|m| m.modified()).ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
            v.jugado = directx::estado(&j.carpeta_hd()).map(|e| Jugado { miradas: e.miradas, puestas: e.puestas, filtros: e.filtros, error: e.error });
            let trampas = antitrampas(&j, &carpeta);
            v.no = if !trampas.is_empty() { Some(format!("trampas:{}", trampas.join(", "))) } else if ajena(&j) { Some("otra".into()) } else { None };
        } else if v.total == 0 && v.hechas == 0 && !v.por_leer { return Ok(None); }
        Ok(Some(v))
    }).await.map_err(|e| format!("Fallo interno: {e}"))?
}

#[derive(Serialize, Clone, Default)]
struct Evento {
    carpeta: String,
    fase: &'static str,
    hechas: usize,
    /// Hechas en esta vuelta (para calcular cuánto falta).
    nuevas: usize,
    saltadas: usize,
    total: usize,
    /// Segundos trabajando de verdad (sin contar las pausas por jugar).
    segundos: u64,
    mensaje: String,
}

/// ¿Es el guion que pone REX en el juego? Se mira por dentro: el nombre solo no basta.
pub fn es_guion_de_rex(nombre: &str, p: &Path) -> bool {
    const RPY: &str = include_str!("../recursos/zzz_rex_texturas.rpy");
    const JS: &str = include_str!("../recursos/REX_Texturas.js");
    const TYRANO: &str = include_str!("../recursos/REX_Texturas_tyrano.js");
    match nombre {
        "zzz_rex_texturas.rpy" => fs::read_to_string(p).is_ok_and(|t| t == RPY),
        "rex_texturas.gd" => fs::read_to_string(p).is_ok_and(|t| t == rex_texturas::godot::GUION3 || t == rex_texturas::godot::GUION4),
        "rex_texturas.js" | "rex_texturas_tyrano.js" => {
            let js = if nombre == "rex_texturas.js" { JS } else { TYRANO };
            let (Some(a), Some(b)) = (js.find("/*REX_LISTA*/"), js.find("/*FIN*/")) else { return false };
            // Entre las dos marcas solo va la lista de imágenes (un objeto JSON).
            fs::read_to_string(p).is_ok_and(|t| t.strip_prefix(&js[..a]).and_then(|t| t.strip_suffix(&js[b + "/*FIN*/".len()..]))
                .is_some_and(|l| serde_json::from_str::<serde_json::Map<String, serde_json::Value>>(l).is_ok()))
        }
        _ => false,
    }
}

/// Descomprime el programa solo si la huella es la esperada. Queda entero o no queda.
fn instalar_programa(zip: &Path, huella: &str, esperada: &str, destino: &Path) -> Result<(), String> {
    if !huella.eq_ignore_ascii_case(esperada) {
        let _ = fs::remove_file(zip);
        return Err("El programa de texturas que llegó no es el original, así que no lo abrí. Inténtalo de nuevo.".into());
    }
    let tmp = destino.with_extension("tmp");
    let _ = fs::remove_dir_all(&tmp);
    let r = (|| -> Result<(), String> {
        let mut z = zip::ZipArchive::new(fs::File::open(zip).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        for i in 0..z.len() {
            let mut f = z.by_index(i).map_err(|e| e.to_string())?;
            let Some(rel) = f.enclosed_name() else { return Err("El programa de texturas trae una ruta rara".into()) };
            let p = tmp.join(rel);
            if f.is_dir() {
                fs::create_dir_all(&p).map_err(|e| e.to_string())?;
                continue;
            }
            fs::create_dir_all(p.parent().ok_or("ruta")?).map_err(|e| e.to_string())?;
            std::io::copy(&mut f, &mut fs::File::create(&p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        }
        if !motor::programa(&tmp).is_file() {
            return Err("La descarga no trae el programa de texturas".into());
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(motor::programa(&tmp), fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
        }
        let _ = fs::remove_dir_all(destino);
        fs::rename(&tmp, destino).map_err(|e| e.to_string())
    })();
    let _ = fs::remove_file(zip);
    if r.is_err() {
        let _ = fs::remove_dir_all(&tmp);
    }
    r.map_err(|e| format!("No pude preparar el programa de texturas: {e}"))
}

async fn asegurar_programa(dir: &Path) -> Result<(), String> {
    let destino = dir.join("programa");
    if motor::programa(&destino).is_file() {
        return Ok(());
    }
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let (url, esperada) = motor::DESCARGA;
    let (zip, huella) = crate::descargas::a_archivo(DESCARGA_ID, "el programa de texturas", url, &dir.join("programa.zip")).await?;
    instalar_programa(&zip, &huella, esperada, &destino)
}

/// ¿Cabe? Lo mejorado pesa menos de 2 bytes por punto; se deja 1 GB de margen.
fn cabe(libre: Option<u64>, puntos: u64) -> Result<(), String> {
    let hace_falta = puntos * 2 + (1 << 30);
    match libre {
        Some(l) if l < hace_falta => Err(format!("No hay espacio suficiente en el disco del juego: hacen falta unos {:.1} GB libres.", hace_falta as f64 / (1u64 << 30) as f64)),
        _ => Ok(()),
    }
}

/// Mejora el juego y se aparta mientras haya uno abierto. Ok(true) = lo paró el jugador.
/// Pase lo que pase, deja puesto lo que se haya hecho.
#[allow(clippy::too_many_arguments)]
fn trabajar(j: &Juego, programa: &Path, trabajo: &Path, cal: Calidad, usuario: &AtomicBool, hay_juego: &(dyn Fn() -> bool + Sync), paso: Duration, avisar: &(dyn Fn(Avance, u64) + Sync)) -> Result<bool, String> {
    let mut activo = Duration::ZERO;
    let r = loop {
        while hay_juego() && !usuario.load(Ordering::SeqCst) {
            std::thread::sleep(paso);
        }
        if usuario.load(Ordering::SeqCst) {
            break Ok(true);
        }
        let _ = fs::remove_dir_all(trabajo);
        let (pausa, listo) = (AtomicBool::new(false), AtomicBool::new(false));
        let t = Instant::now();
        let r = std::thread::scope(|s| {
            s.spawn(|| {
                while !listo.load(Ordering::SeqCst) {
                    if usuario.load(Ordering::SeqCst) || hay_juego() {
                        pausa.store(true, Ordering::SeqCst);
                        break;
                    }
                    std::thread::sleep(paso);
                }
            });
            let r = tanda::mejorar(j, programa, trabajo, cal, &pausa, &|a| avisar(a, (activo + t.elapsed()).as_secs()));
            listo.store(true, Ordering::SeqCst);
            r
        });
        activo += t.elapsed();
        match r {
            Err(e) => break Err(e),
            Ok(_) if usuario.load(Ordering::SeqCst) => break Ok(true),
            Ok(_) if pausa.load(Ordering::SeqCst) => continue,
            Ok(_) => break Ok(false),
        }
    };
    if !j.hechas().is_empty() {
        let puesto = j.poner();
        if r.is_ok() {
            puesto?;
        }
    }
    r
}

/// El trabajo entero, ya con el turno tomado.
async fn hacer(app: AppHandle, carpeta: String, cal: Calidad, turno: Turno) {
    let parar = turno.0.clone();
    let ultimo = Arc::new(Mutex::new(Evento { carpeta: carpeta.clone(), ..Default::default() }));
    let r: Result<bool, String> = async {
        let dir = casa(&app)?;
        if !motor::programa(&dir.join("programa")).is_file() {
            let _ = app.emit("texturas", Evento { carpeta: carpeta.clone(), fase: "bajando", ..Default::default() });
            asegurar_programa(&dir).await?;
        }
        if parar.load(Ordering::SeqCst) {
            return Ok(true);
        }
        let (app2, c, parar2, ultimo2) = (app.clone(), carpeta.clone(), parar.clone(), ultimo.clone());
        tauri::async_runtime::spawn_blocking(move || {
            const NO: &str = "Este juego no es compatible con las texturas mejoradas";
            let mut j = abrir(&app2, &c).ok_or(NO)?;
            if j.motor == Motor::Godot {
                j.leer(&|| parar2.load(Ordering::SeqCst))?;
                if parar2.load(Ordering::SeqCst) { return Ok(true); }
                j = abrir(&app2, &c).ok_or(NO)?;
            }
            let cuenta = tanda::contar(&j);
            cabe(crate::descargas::libre(&j.raiz), cuenta.puntos)?;
            // Las que no entran en la cuenta (muy chicas o ya grandes) no son «saltadas» para el jugador.
            let fuera = j.texturas.len() - cuenta.total;
            let base = Evento { carpeta: c.clone(), fase: "trabajando", hechas: cuenta.hechas, total: cuenta.total, ..Default::default() };
            *ultimo2.lock().unwrap_or_else(|p| p.into_inner()) = base.clone();
            let _ = app2.emit("texturas", base.clone());
            let reloj = Mutex::new(Instant::now());
            let avisar = |a: Avance, segundos: u64| {
                let e = Evento { hechas: a.hechas, nuevas: a.hechas.saturating_sub(cuenta.hechas), saltadas: a.saltadas.saturating_sub(fuera), segundos, ..base.clone() };
                *ultimo2.lock().unwrap_or_else(|p| p.into_inner()) = e.clone();
                let mut r = reloj.lock().unwrap_or_else(|p| p.into_inner());
                // Como mucho 2 por segundo, y nada mientras se juega (la página duerme).
                if r.elapsed() >= Duration::from_millis(500) && !crate::acelerador::hay_juego_abierto() {
                    *r = Instant::now();
                    let _ = app2.emit("texturas", e);
                }
            };
            trabajar(&j, &casa(&app2)?.join("programa"), &casa(&app2)?.join("trabajo"), cal, &parar2, &crate::acelerador::hay_juego_abierto, Duration::from_millis(500), &avisar)
        }).await.map_err(|e| format!("Fallo interno: {e}"))?
    }.await;
    let mut e = ultimo.lock().unwrap_or_else(|p| p.into_inner()).clone();
    // Parar mientras bajaba el programa no es un error.
    (e.fase, e.mensaje) = match r {
        Ok(true) => ("parada", String::new()),
        Err(_) if parar.load(Ordering::SeqCst) => ("parada", String::new()),
        Ok(false) => ("lista", String::new()),
        Err(m) => ("error", m),
    };
    if e.nuevas > 0 {
        let que = if e.fase == "lista" { "Texturas mejoradas" } else { "Texturas mejoradas a medias" };
        historial::anotar(&app, Nueva { tipo: "texturas", carpeta: carpeta.clone(), resumen: format!("{que}: {} de {} imágenes", e.hechas, e.total), detalles: vec![], reversa: Reversa::Ninguna });
    }
    drop(turno); // antes de avisar: la página vuelve a preguntar al recibirlo
    if !crate::acelerador::hay_juego_abierto() {
        crate::webview_ram::despertar(&app);
    }
    let _ = app.emit("texturas", e);
}

/// Lo que pesan las mejoradas si se pueden llevar al celular (solo si el juego las tiene puestas).
#[tauri::command(async)]
pub fn texturas_para_celular(carpeta: String) -> Option<u64> {
    let j = juego::abrir(Path::new(&carpeta))?;
    let sirve = matches!(j.motor, Motor::Renpy | Motor::Mv | Motor::Mz | Motor::Tyrano);
    (sirve && j.puesto() && !j.hechas().is_empty()).then(|| pesa(&j.carpeta_hd()))
}

#[tauri::command]
pub fn texturas_mejorar(app: AppHandle, carpeta: String, maxima: bool) -> Result<(), String> {
    let turno = Turno::tomar(&carpeta)?;
    let cal = if maxima { Calidad::Maxima } else { Calidad::Normal };
    tauri::async_runtime::spawn(hacer(app, carpeta, cal, turno));
    Ok(())
}

#[tauri::command]
pub fn texturas_parar() {
    if let Some((_, p)) = actual().as_ref() {
        p.store(true, Ordering::SeqCst);
        crate::descargas::descarga_cancelar(DESCARGA_ID.into());
    }
}

/// Abre el juego para cambiarle algo: no se puede si está trabajando o abierto.
fn libre_para_tocar(carpeta: &str) -> Result<(), String> {
    if este(carpeta) {
        return Err("REX está mejorando este juego. Páralo primero.".into());
    }
    if crate::imagenes::este(carpeta) {
        return Err("REX está traduciendo las imágenes de este juego. Páralo primero.".into());
    }
    if crate::cheats::juego_abierto_en(carpeta.into()) {
        return Err("Cierra el juego primero.".into());
    }
    Ok(())
}

fn para_tocar(app: &AppHandle, carpeta: &str) -> Result<Juego, String> {
    libre_para_tocar(carpeta)?;
    abrir(app, carpeta).ok_or_else(|| "No encontré el juego en esa carpeta".into())
}

#[tauri::command(async)]
pub fn texturas_usar(app: AppHandle, carpeta: String, si: bool) -> Result<(), String> {
    let j = para_tocar(&app, &carpeta)?;
    if !si { return j.quitar(); }
    let trampas = antitrampas(&j, &carpeta);
    if !trampas.is_empty() { return Err(format!("Este juego usa anti-trampas ({}): REX no le pone nada para no arriesgar tu cuenta.", trampas.join(", "))); }
    j.poner()
}

#[derive(Serialize, Default)]
pub struct Rayos {
    nivel: u32,
    dll: &'static str,
    /// Por qué aquí no se puede («trampas:…» o «otra»).
    no: Option<String>,
    /// Lo que anotó el juego la última vez: funcionó, no usó DirectX así, o el motivo.
    jugado: Option<bool>,
    encima: bool,
    /// DirectX 9 con antialias: no deja saber las distancias.
    antialias: bool,
    error: Option<String>,
}

/// Solo juegos de DirectX 9 y 11 de Windows; None = esta tarjeta no aplica.
#[tauri::command]
pub async fn rayos_ver(app: AppHandle, carpeta: String) -> Result<Option<Rayos>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(j) = abrir(&app, &carpeta).filter(|j| j.motor == Motor::Directx) else { return Ok(None) };
        let trampas = antitrampas(&j, &carpeta);
        let (nivel, dll) = (j.rayos(), j.dll_directx());
        let no = if !trampas.is_empty() { Some(format!("trampas:{}", trampas.join(", "))) } else if ajena(&j) { Some("otra".into()) } else { None };
        let t = fs::read_to_string(j.carpeta_hd().join("rayos_estado.txt")).unwrap_or_default();
        let v = |k: &str| t.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix('=').map(str::to_string));
        Ok(Some(Rayos { nivel, dll, no, jugado: v("rayos").map(|r| r == "1"), encima: v("encima").as_deref() == Some("1"), antialias: v("antialias").as_deref() == Some("1"), error: v("error") }))
    }).await.map_err(|e| format!("Fallo interno: {e}"))?
}

#[tauri::command(async)]
pub fn rayos_poner(app: AppHandle, carpeta: String, nivel: u32) -> Result<(), String> {
    let j = para_tocar(&app, &carpeta)?;
    let trampas = antitrampas(&j, &carpeta);
    if nivel > 0 && !trampas.is_empty() { return Err(format!("Este juego usa anti-trampas ({}): REX no le pone nada para no arriesgar tu cuenta.", trampas.join(", "))); }
    j.poner_rayos(nivel)
}

#[tauri::command(async)]
pub fn texturas_borrar(app: AppHandle, carpeta: String) -> Result<(), String> {
    para_tocar(&app, &carpeta)?.borrar()?;
    historial::anotar(&app, Nueva { tipo: "texturas", carpeta, resumen: "Texturas mejoradas borradas".into(), detalles: vec![], reversa: Reversa::Ninguna });
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::atomic::AtomicUsize;

    fn carpeta(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_tex_app_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn un_solo_trabajo_a_la_vez() {
        let uno = Turno::tomar("C:\\Juegos\\Uno\\").unwrap();
        assert!(trabajando() && este("c:/juegos/uno"));
        assert!(Turno::tomar("c:/juegos/uno").is_err());
        assert!(Turno::tomar("c:/juegos/dos").is_err());
        texturas_parar();
        assert!(uno.0.load(Ordering::SeqCst));
        assert!(libre_para_tocar("c:/juegos/uno").is_err());
        drop(uno);
        assert!(!trabajando());
    }

    #[test]
    fn huella_mala_no_se_descomprime_y_la_buena_si() {
        let d = carpeta("zip");
        let hacer_zip = || {
            let mut z = zip::ZipWriter::new(fs::File::create(d.join("p.zip")).unwrap());
            let nombre = motor::programa(Path::new("")).to_string_lossy().into_owned();
            for n in [nombre.as_str(), "models/a.param"] {
                z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
                std::io::Write::write_all(&mut z, b"x").unwrap();
            }
            z.finish().unwrap();
        };
        hacer_zip();
        assert!(instalar_programa(&d.join("p.zip"), "mala", "buena", &d.join("programa")).is_err());
        assert!(!d.join("programa").exists() && !d.join("p.zip").exists());
        hacer_zip();
        instalar_programa(&d.join("p.zip"), "ABC", "abc", &d.join("programa")).unwrap();
        assert!(motor::programa(&d.join("programa")).is_file() && d.join("programa/models/a.param").is_file());
    }

    #[test]
    fn solo_reconoce_sus_guiones_si_no_los_tocaron() {
        let d = carpeta("guion");
        let js = include_str!("../recursos/REX_Texturas.js");
        let bueno = js.replace("/*REX_LISTA*/{}/*FIN*/", r#"{"img/a.png":"img/a.png.webp"}"#);
        for (t, si) in [(bueno.clone(), true), (bueno + "evil()", false)] {
            fs::write(d.join("REX_Texturas.js"), t).unwrap();
            assert_eq!(es_guion_de_rex("rex_texturas.js", &d.join("REX_Texturas.js")), si);
        }
    }

    #[test]
    fn sin_espacio_da_error_claro() {
        assert!(cabe(Some(1 << 30), 1000).unwrap_err().contains("GB"));
        assert!(cabe(Some(3 << 30), 1000).is_ok() && cabe(None, 1000).is_ok());
    }

    /// Programa de mentira: a cada imagen le entrega una lisa del doble, y tarda un poco.
    #[cfg(unix)]
    fn juego_y_programa(d: &Path) -> Juego {
        use std::os::unix::fs::PermissionsExt;
        let liso = |lado: u32, p: PathBuf| {
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            image::RgbImage::from_pixel(lado, lado, image::Rgb([90, 60, 30])).save(p).unwrap();
        };
        fs::create_dir_all(d.join("juego/renpy")).unwrap();
        // 12 imágenes de 1000×1000: dos tandas, así se puede parar entre una y otra.
        for i in 0..24 {
            liso(1000, d.join(format!("juego/game/images/{i:02}.png")));
        }
        liso(2000, d.join("programa/doble.png"));
        let p = motor::programa(&d.join("programa"));
        // La segunda tanda tarda: así «parar» la encuentra a medias.
        fs::write(&p, "#!/bin/sh\n[ -f visto ] && sleep 2\ntouch visto\nfor f in \"$2\"/*.png; do cp doble.png \"$4/$(basename \"$f\")\"; done\n").unwrap();
        fs::set_permissions(&p, fs::Permissions::from_mode(0o755)).unwrap();
        juego::abrir(&d.join("juego")).unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn parar_deja_puesto_lo_hecho_y_luego_sigue() {
        let d = carpeta("parar");
        let j = juego_y_programa(&d);
        let parar = AtomicBool::new(false);
        let (prog, trabajo, paso) = (d.join("programa"), d.join("trabajo"), Duration::from_millis(5));
        let nunca = || false;
        let paro = trabajar(&j, &prog, &trabajo, Calidad::Normal, &parar, &nunca, paso, &|a, _| if a.hechas > 0 { parar.store(true, Ordering::SeqCst) }).unwrap();
        let antes = j.hechas().len();
        assert!(paro && antes > 0 && antes < 24, "{antes}");
        assert!(j.puesto() && !trabajo.exists());
        parar.store(false, Ordering::SeqCst);
        assert!(!trabajar(&j, &prog, &trabajo, Calidad::Normal, &parar, &nunca, paso, &|_, _| {}).unwrap());
        assert_eq!(j.hechas().len(), 24);
    }

    #[cfg(unix)]
    #[test]
    fn espera_mientras_hay_un_juego_abierto() {
        let d = carpeta("juego");
        let j = juego_y_programa(&d);
        let (parar, vueltas) = (AtomicBool::new(false), AtomicUsize::new(0));
        // «Abierto» las primeras 20 preguntas.
        let hay = || vueltas.fetch_add(1, Ordering::SeqCst) < 20;
        let paro = trabajar(&j, &d.join("programa"), &d.join("trabajo"), Calidad::Normal, &parar, &hay, Duration::from_millis(2), &|_, _| assert!(vueltas.load(Ordering::SeqCst) >= 20)).unwrap();
        assert!(!paro && j.hechas().len() == 24);
    }
}
