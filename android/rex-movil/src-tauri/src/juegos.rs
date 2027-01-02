//! Juegos dentro del teléfono: importar un .zip, saber qué motor es, abrirlo
//! con el protocolo propio "rexjuego" y guardar las partidas igual que en el PC.
//!
//! Pensado para gastar poca RAM y espacio:
//! - El .zip se descomprime archivo por archivo (nunca entero en memoria).
//! - Se saltan los archivos de NW.js de Windows (.exe, .dll, .pak, locales/…):
//!   en Android no sirven y pesan ~100 MB por juego.
//! - Al servir el juego solo se guarda en memoria el índice de nombres del juego abierto.
//!
//! Firmado: CAZU

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::http::{header, Request, Response, StatusCode};
use tauri::{AppHandle, Emitter, Manager, Runtime};

const SHIM: &str = include_str!("../recursos/rex-shim.js");
const FIN: &str = include_str!("../recursos/rex-fin.js");
/// RPG Maker MV/MZ sin tirones en mapas grandes.
const FLUIDO: &str = include_str!("../recursos/rex-fluido.js");
/// El mismo menú del PC (antes había aquí una copia vieja sin sus arreglos).
const MENU: &str = include_str!("../../../../src-tauri/recursos/REX_Menu.js");
/// Lo que cambia en el teléfono: no hay tecla Insert (se abre con el botón ⚡) ni programas de Windows.
const MENU_MOVIL: [(&str, &str); 5] = [
    ("  function cerrar() {", "  window.REXMenu = function () { if (st.abierto) cerrar(); else abrir(); };\n  function cerrar() {"),
    (", [\"tecnologias\", \"Tecnologías\"]]", "]"),
    ("<small>' + esc(NOMBRE_TECLA) + ' para cerrar</small>", ""),
    ("REX: pulsa <b", "REX: toca <b"),
    (">' + esc(TECLA.n) + '</b> o <b style=\"background:#fff;color:#2a1f6b;border-radius:5px;padding:1px 7px;margin:0 3px\">F7</b> para", ">⚡</b> para"),
];
fn menu_movil() -> String {
    MENU_MOVIL.iter().fold(MENU.to_string(), |m, (a, b)| m.replacen(a, b, 1))
}
const PARTIDAS: &str = include_str!("../recursos/rex-partidas.js");
const ENTRAR: &str = include_str!("../recursos/entrar.html");
/// Botones táctiles configurables (hechos por el hilo de diseño).
const MANDO: &str = include_str!("../recursos/rex-mando.js");

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct JuegoLocal {
    pub id: String,
    pub nombre: String,
    /// rpgmaker-mz | rpgmaker-mv | tyrano | html
    pub motor: String,
    /// Carpeta del juego (la que se pasa al traductor).
    pub carpeta: String,
    /// Carpeta donde está index.html (en MV es carpeta/www).
    pub web: String,
    pub bytes: u64,
    pub agregado: u64,
    #[serde(default)]
    pub ultima_vez: Option<u64>,
    /// Nombre que trajo el juego, si el jugador le puso otro (para «Volver al nombre original»).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nombre_original: Option<String>,
    /// Portada elegida por el jugador: imagen pequeña "data:image/jpeg;base64,…" (la achica la página).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portada: Option<String>,
    /// Pantalla de título del propio juego, achicada por la página: llena la tarjeta (arte.rs).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fondo: Option<String>,
    /// El mismo juego en la biblioteca del PC (para pasar partidas): ver enlace.rs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pc: Option<crate::enlace::Enlace>,
    /// La persona lo separó del PC o apagó «Al día solas»: REX no lo vuelve a unir por su cuenta.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_unir: bool,
    /// Solo Unity de Windows: lo que hace falta para abrirlo en GameNative.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unity: Option<crate::unity::Datos>,
}

pub(crate) fn ahora() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub(crate) fn dir_juegos<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?.join("juegos");
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

fn meta(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{id}.json"))
}

pub(crate) fn leer_meta(dir: &Path, id: &str) -> Result<JuegoLocal, String> {
    if !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("Juego no válido".into());
    }
    let b = fs::read(meta(dir, id)).map_err(|_| "Ese juego ya no está en el teléfono".to_string())?;
    serde_json::from_slice(&b).map_err(|e| e.to_string())
}

pub(crate) fn escribir_meta(dir: &Path, j: &JuegoLocal) -> Result<(), String> {
    let p = meta(dir, &j.id);
    let tmp = p.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(j).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    fs::rename(tmp, p).map_err(|e| e.to_string())
}

/* ------------------------------------------------------------------ */
/* Detectar el motor                                                  */
/* ------------------------------------------------------------------ */

/// Qué motor es y dónde está index.html. Err = motor que no corre aquí (con consejo).
pub fn detectar(raiz: &Path) -> Result<(String, PathBuf), String> {
    let hay = |p: &str| raiz.join(p).exists();
    // Nombres de arriba en minúsculas (en Android las mayúsculas importan).
    let arriba: Vec<String> = fs::read_dir(raiz).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect()).unwrap_or_default();
    let hay_ci = |n: &str| arriba.iter().any(|x| x == n);
    if hay("js/rmmz_core.js") {
        return Ok(("rpgmaker-mz".into(), raiz.to_path_buf()));
    }
    if hay("www/js/rpg_core.js") {
        return Ok(("rpgmaker-mv".into(), raiz.join("www")));
    }
    if hay("js/rpg_core.js") {
        return Ok(("rpgmaker-mv".into(), raiz.to_path_buf()));
    }
    // Kirikiri (KAG) sin empaquetar también trae data/system/Config.tjs: Tyrano además tiene index.html.
    if hay("tyrano") || (hay("data/system/Config.tjs") && hay_ci("index.html")) {
        return Ok(("tyrano".into(), raiz.to_path_buf()));
    }
    if hay_ci("rpg_rt.ldb") || hay_ci("rpg_rt.lmt") {
        // Corre con EasyRPG Player (versión web, GPL-3) dentro del mismo visor.
        return Ok(("rpgmaker-2k".into(), raiz.to_path_buf()));
    }
    let rgss = fs::read_dir(raiz).ok().is_some_and(|d| {
        d.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n.ends_with(".rgssad") || n.ends_with(".rgss2a") || n.ends_with(".rgss3a")
        })
    });
    if rgss || hay("Data/Scripts.rvdata2") || hay("Data/Scripts.rxdata") || hay("Data/Scripts.rvdata") {
        // Corre con mkxp-z (módulo aparte que se baja una vez).
        let m = crate::rgss::motor(raiz).unwrap_or("rpgmaker-xp");
        return Ok((m.into(), raiz.to_path_buf()));
    }
    if crate::renpy::es_renpy(raiz) {
        // Corre con Ren'Py Web (módulo aparte que se baja una vez).
        return Ok(("renpy".into(), raiz.to_path_buf()));
    }
    if crate::alicesoft::ini(raiz).is_some() {
        // Corre con xsystem4 (módulo aparte que se baja una vez).
        if let Some(m) = crate::alicesoft::no_corre(raiz) {
            return Err(m);
        }
        return Ok((crate::alicesoft::MOTOR.into(), raiz.to_path_buf()));
    }
    if crate::kirikiri::inicio(raiz).is_some() {
        // Corre con Kirikiri SDL2 (módulo aparte que se baja una vez).
        if crate::kirikiri::cifrado(raiz) {
            return Err(crate::kirikiri::CIFRADO.into());
        }
        return Ok((crate::kirikiri::MOTOR.into(), raiz.to_path_buf()));
    }
    if hay("index.html") {
        return Ok(("html".into(), raiz.to_path_buf()));
    }
    if hay("www/index.html") {
        return Ok(("html".into(), raiz.join("www")));
    }
    Err("No reconocí el juego. REX en el teléfono abre RPG Maker 2000/2003, XP, VX, VX Ace, MV y MZ, TyranoBuilder, Ren'Py, Kirikiri, AliceSoft y juegos HTML.".into())
}

pub(crate) fn nombre_de(raiz: &Path, web: &Path, respaldo: &str) -> String {
    for p in [web.join("data/System.json"), raiz.join("data/System.json")] {
        if let Ok(t) = fs::read_to_string(&p) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(t.trim_start_matches('\u{feff}')) {
                if let Some(n) = v["gameTitle"].as_str().filter(|n| !n.trim().is_empty()) {
                    return n.trim().to_string();
                }
            }
        }
    }
    if let Ok(t) = fs::read_to_string(raiz.join("package.json")) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&t) {
            if let Some(n) = v["window"]["title"].as_str().filter(|n| !n.trim().is_empty()) {
                return n.trim().to_string();
            }
        }
    }
    respaldo.to_string()
}

pub(crate) fn tam_carpeta(p: &Path) -> u64 {
    let mut t = 0;
    if let Ok(d) = fs::read_dir(p) {
        for e in d.flatten() {
            match e.file_type() {
                Ok(ft) if ft.is_dir() => t += tam_carpeta(&e.path()),
                Ok(_) => t += e.metadata().map(|m| m.len()).unwrap_or(0),
                Err(_) => {}
            }
        }
    }
    t
}

/* ------------------------------------------------------------------ */
/* Importar un .zip                                                   */
/* ------------------------------------------------------------------ */

use crate::intercambio::sobra;

#[derive(Serialize, Clone)]
struct Avance {
    /// Bytes ya sacados.
    hechos: u64,
    total: u64,
    /// copiando, descomprimiendo, revisando o listo.
    fase: &'static str,
    archivo: String,
}

/// Copia avisando cada trozo: un video de 1 GB también tiene que mover la barra.
pub(crate) fn copiar(de: &mut (impl std::io::Read + ?Sized), a: &mut impl std::io::Write, mut van: impl FnMut(u64)) -> std::io::Result<()> {
    let mut b = vec![0u8; 256 << 10];
    loop {
        match de.read(&mut b) {
            Ok(0) => return Ok(()),
            Ok(n) => { a.write_all(&b[..n])?; van(n as u64) }
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
}

/// Deja pasar un aviso cada 200 ms.
pub(crate) fn cada_rato() -> impl FnMut() -> bool {
    let mut ultimo: Option<std::time::Instant> = None;
    move || {
        let si = ultimo.is_none_or(|u| u.elapsed().as_millis() > 200);
        if si { ultimo = Some(std::time::Instant::now()); }
        si
    }
}

pub(crate) fn abrir_origen<R: Runtime>(app: &AppHandle<R>, ruta: &str) -> Result<fs::File, String> {
    // En Android el selector de archivos da direcciones "content://": las abre el plugin fs.
    if ruta.starts_with("content://") || ruta.starts_with("file://") {
        use tauri_plugin_fs::{FsExt, OpenOptions};
        let mut op = OpenOptions::new();
        op.read(true);
        let fp: tauri_plugin_fs::FilePath = ruta.parse().map_err(|_| "Ruta no válida".to_string())?;
        return app.fs().open(fp, op).map_err(|e| format!("No pude abrir el archivo: {e}"));
    }
    fs::File::open(ruta).map_err(|e| format!("No pude abrir el archivo: {e}"))
}

fn importar_zip<R: Runtime>(app: &AppHandle<R>, ruta: &str, unity: bool, clave: Option<&str>) -> Result<JuegoLocal, String> {
    let dir = dir_juegos(app)?;
    let mut origen = abrir_origen(app, ruta)?;
    // Con el selector de Android la ruta es «content://…/msf%3A18»: el nombre de verdad hay que pedirlo.
    let datos = if ruta.starts_with("content://") {
        crate::play::orden(serde_json::json!({ "que": "info", "uri": ruta })).unwrap_or_default()
    } else {
        serde_json::Value::Null
    };
    // Algunos proveedores de archivos no dejan saltar dentro del archivo: en ese caso se copia primero.
    let temporal = dir.join("importando.zip");
    let archivo = if origen.stream_position().is_ok() && origen.seek(std::io::SeekFrom::End(0)).is_ok() {
        origen.rewind().map_err(|e| e.to_string())?;
        origen
    } else {
        let mut f = fs::File::create(&temporal).map_err(|e| e.to_string())?;
        let (total, mut hechos, mut toca) = (datos["bytes"].as_u64().unwrap_or(0), 0, cada_rato());
        copiar(&mut origen, &mut f, |n| {
            hechos += n;
            if toca() { let _ = app.emit("importar-avance", Avance { hechos, total, fase: "copiando", archivo: String::new() }); }
        }).map_err(|e| e.to_string())?;
        fs::File::open(&temporal).map_err(|e| e.to_string())?
    };
    let nombre = if ruta.starts_with("content://") {
        datos["nombre"].as_str().filter(|n| !n.trim().is_empty()).unwrap_or("Juego").to_string()
    } else {
        ruta.to_string()
    };
    // Un .rar partido: con las partes que se marcaron o las que están en la carpeta de juegos.
    let a = if crate::rar::parte(&nombre).is_some() { crate::play_abrir::con_partes(archivo, ruta, |_, n| n == nombre)? } else { archivo.into() };
    let (mut archivo, partes) = (a.f, a.partes);
    let nombre = crate::rar::sin_parte(&nombre);
    // Un juego de PlayStation sigue por «Abrir un juego» (play_abrir.rs).
    if crate::play_abrir::es_play(&mut archivo, &partes, clave) {
        let _ = fs::remove_file(&temporal);
        return Err("ES_PLAY".into());
    }
    let ruta = nombre.as_str();
    if let Some(r) = crate::descargado::importar(app, &dir, &mut archivo, partes, ruta, unity, clave) {
        let _ = fs::remove_file(&temporal);
        return r;
    }
    let r = descomprimir_en(&dir, crate::unity::carpeta_publica().as_deref(), unity, archivo, ruta, clave, |a| {
        let _ = app.emit("importar-avance", a);
    });
    let _ = fs::remove_file(&temporal);
    r
}

/// Mensaje claro cuando el archivo no trae un zip adentro (mira solo la cabecera y la cola).
fn por_que_no_abre(f: Option<&mut fs::File>) -> String {
    let general = "Ese archivo no trae un juego que REX pueda abrir. Usa un .zip con la carpeta del juego, o el .exe de un juego RPG Maker MV/MZ.".to_string();
    let Some(f) = f else { return general };
    let mut ini = vec![0u8; 1 << 20];
    let _ = f.rewind();
    let n = f.read(&mut ini).unwrap_or(0);
    ini.truncate(n);
    let tiene = |b: &[u8], aguja: &[u8]| b.windows(aguja.len()).any(|w| w == aguja);
    if !ini.starts_with(b"MZ") {
        return general;
    }
    if tiene(&ini, b".enigma1") || tiene(&ini, b".enigma2") {
        return "Este .exe está empaquetado con Enigma Virtual Box. REX todavía no lo puede abrir: si tienes la versión sin empaquetar del juego, comprímela en .zip y agrégala.".into();
    }
    if tiene(&ini, b"Inno Setup") {
        return "Este .exe es un instalador (Inno Setup). Instálalo en el PC y comprime en .zip la carpeta del juego.".into();
    }
    if tiene(&ini, b"Rar!\x1a\x07") || tiene(&ini, b"7z\xbc\xaf\x27\x1c") || tiene(&ini, b"WinRAR") || tiene(&ini, b"7-Zip") {
        return "Este .exe es un autoextraíble RAR/7z. Ábrelo en el PC y comprime en .zip la carpeta que sale.".into();
    }
    "Este .exe es solo el lanzador del juego: no trae los datos. Comprime en .zip toda la carpeta del juego (donde está el .exe) y agrégala.".into()
}

const RENPY: &str = "Parece un juego Ren'Py, pero falta su carpeta «game». Comprime en .zip la carpeta COMPLETA del juego (donde está el .exe) y agrégala.";

/// El .zip no trae ninguna señal de un juego que corra aquí: dice qué motor es, si se nota.
fn sin_juego<R: std::io::Read + std::io::Seek>(zip: &mut zip::ZipArchive<R>) -> String {
    let nombres: Vec<String> = (0..zip.len())
        .filter_map(|i| zip.by_index_raw(i).ok().and_then(|e| ruta_segura(&e)))
        .map(|p| p.to_string_lossy().replace('\\', "/").to_lowercase())
        .collect();
    let hay = |f: &dyn Fn(&str) -> bool| nombres.iter().any(|n| f(n));
    let fin = |n: &str, ext: &str| n.ends_with(ext);
    if hay(&|n| n.starts_with("renpy/") || n.contains("/renpy/") || fin(n, ".rpa") || fin(n, ".rpyc") || fin(n, ".rpy")) {
        return RENPY.into();
    }
    let otro = if hay(&|n| fin(n, ".wolf") || fin(n, "/data.wolf")) {
        Some("Wolf RPG Editor")
    } else if hay(&|n| fin(n, "unityplayer.dll") || fin(n, "globalgamemanagers")) {
        Some("Unity")
    } else if hay(&|n| fin(n, ".pck")) {
        Some("Godot")
    } else if hay(&|n| fin(n, "data.win")) {
        Some("GameMaker")
    } else {
        None
    };
    match otro {
        Some(m) => format!("Es un juego de {m}: ese motor no corre dentro de REX en el teléfono. Juégalo desde tu PC con Moonlight (pestaña Jugar)."),
        None => "No encontré un juego dentro del .zip: falta index.html (MV, MZ, HTML), RPG_RT.ldb (2000/2003) o la carpeta Data con Game.ini (XP, VX, VX Ace). Comprime la carpeta COMPLETA del juego, no solo una parte.".into(),
    }
}

/// Ruta de un archivo dentro del zip, sin salirse de la carpeta (nada de "..", "C:" ni "/").
/// Los zips hechos en Windows japonés/chino guardan los nombres en Shift-JIS/GBK sin marcarlo;
/// el lector los leería como CP437 y EasyRPG no encontraría "ChipSet\…". Se prueba en orden:
/// UTF-8, Shift-JIS, GBK, y si nada encaja, lo que da el lector de zip (CP437).
fn ruta_segura<R: std::io::Read>(e: &zip::read::ZipFile<'_, R>) -> Option<PathBuf> {
    let texto = crate::play_comprimido::nombre_zip(e.name_raw()).unwrap_or_else(|| e.name().to_string());
    let mut p = PathBuf::new();
    for parte in texto.split(['/', '\\']) {
        match parte {
            "" | "." => {}
            ".." => return None,
            x if x.contains(':') || x.contains('\0') => return None,
            x => p.push(x),
        }
    }
    (!p.as_os_str().is_empty()).then_some(p)
}

/// Errores del zip en palabras claras.
/// Abre una entrada del .zip con la clave que escribió la persona, si la hay.
fn entrada<'a, R: std::io::Read + std::io::Seek>(zip: &'a mut zip::ZipArchive<R>, i: usize, clave: Option<&str>) -> zip::result::ZipResult<zip::read::ZipFile<'a, R>> {
    match clave { Some(c) => zip.by_index_decrypt(i, c.as_bytes()), None => zip.by_index(i) }
}

fn error_zip(e: zip::result::ZipError) -> String {
    let t = e.to_string();
    let l = t.to_lowercase();
    if l.contains("password is incorrect") {
        crate::rar::CLAVE_MALA.into()
    } else if l.contains("password") || l.contains("encrypt") {
        crate::rar::PIDE_CLAVE.into()
    } else if l.contains("compression method") || l.contains("unsupported") {
        format!("Ese .zip usa una compresión que REX no conoce ({t}). Vuelve a comprimir la carpeta en .zip normal (Deflate).")
    } else if l.contains("no space") || l.contains("enospc") || l.contains("os error 28") {
        "No hay espacio en el teléfono para este juego. Libera espacio y prueba otra vez.".into()
    } else if l == "i/o error" || l.contains("invalid") || l.contains("corrupt") || l.contains("checksum") {
        "No pude leer un archivo del .zip (está dañado o usa una compresión rara). Vuelve a comprimir la carpeta en .zip normal (Deflate).".into()
    } else {
        t
    }
}

#[cfg(test)]
fn descomprimir(dir: &Path, archivo: fs::File, ruta: &str, emitir: impl Fn(Avance)) -> Result<JuegoLocal, String> {
    descomprimir_en(dir, None, false, archivo, ruta, None, emitir)
}

/// `publica` = carpeta que GameNative puede leer (None donde no se puede: iPhone, PC).
/// `con_unity` = el jugador ya aceptó preparar un juego Unity; si no, se avisa con ES_UNITY.
fn descomprimir_en(dir: &Path, publica: Option<&Path>, con_unity: bool, archivo: fs::File, ruta: &str, clave: Option<&str>, emitir: impl Fn(Avance)) -> Result<JuegoLocal, String> {
    // Con una clave mala, lo que sale no se entiende: eso no es «archivo dañado».
    let al_copiar = |x: std::io::Error| match error_zip(zip::result::ZipError::Io(x)) {
        e if clave.is_some() && !e.starts_with("No hay espacio") => crate::rar::CLAVE_MALA.to_string(),
        e => e,
    };
    // Sirve con .zip y con .exe que llevan el juego dentro como zip (NW.js "pegado" al
    // .exe, o autoextraíbles en zip): el lector de zip encuentra el comienzo solo.
    let mut copia = archivo.try_clone().ok();
    let mut zip = match zip::ZipArchive::new(archivo) {
        Ok(z) => z,
        Err(_) => return Err(por_que_no_abre(copia.as_mut())),
    };

    // Unity de Windows va primero: su .exe puede llamarse Game.exe, como los de RPG Maker.
    let rutas: Vec<(PathBuf, u64)> = (0..zip.len()).filter_map(|i| zip.by_index_raw(i).ok().and_then(|e| Some((ruta_segura(&e)?, e.size())))).collect();
    let unity = crate::unity::plan(&rutas);
    if let Some(u) = &unity {
        if publica.is_none() {
            return Err(sin_juego(&mut zip));
        }
        if !con_unity {
            return Err(crate::unity::aviso(u));
        }
    }

    // La carpeta del juego dentro del zip: la menos profunda que tenga una señal de juego
    // (las mismas que mira `detectar`, también XP/VX sin Game.exe y RPG Maker 2000 sin .ldb).
    let mut base: Option<PathBuf> = None;
    for i in 0..zip.len() {
        let Ok(e) = zip.by_index_raw(i) else { continue };
        let Some(p) = ruta_segura(&e) else { continue };
        let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        // Ren'Py: guiones o .rpa dentro de la carpeta game/ → el juego es la carpeta de arriba.
        let renpy_game = (n.ends_with(".rpa") || n.ends_with(".rpyc") || n.ends_with(".rpy")) && p.parent().and_then(Path::file_name).is_some_and(|f| f.eq_ignore_ascii_case("game"));
        let datos_rgss = n.starts_with("scripts.r") && p.parent().and_then(Path::file_name).is_some_and(|f| f.eq_ignore_ascii_case("data"));
        // Kirikiri: los .xp3 van junto al .exe; sin empaquetar, startup.tjs está en data/.
        let krkr_suelto = n == "startup.tjs" && p.parent().and_then(Path::file_name).is_some_and(|f| f.eq_ignore_ascii_case("data"));
        if matches!(n.as_str(), "index.html" | "game.exe" | "game.ini" | "package.json" | "rpg_rt.ldb" | "rpg_rt.lmt")
            || n.ends_with(".rgssad")
            || n.ends_with(".rgss2a")
            || n.ends_with(".rgss3a")
            || datos_rgss
            || renpy_game
            || n.ends_with(".xp3")
            || n == "startup.tjs"
            || n == "system40.ini"
            || n == "alicestart.ini"
        {
            let mut padre = p.parent().map(Path::to_path_buf).unwrap_or_default();
            if datos_rgss || renpy_game || krkr_suelto || padre.file_name().is_some_and(|f| f.eq_ignore_ascii_case("www")) {
                padre = padre.parent().map(Path::to_path_buf).unwrap_or_default();
            }
            if base.as_ref().is_none_or(|b| padre.components().count() < b.components().count()) {
                base = Some(padre);
            }
        }
    }
    let Some(base) = unity.as_ref().map(|u| u.zip.base.clone()).or(base) else {
        // NW.js: el juego puede venir dentro de «package.nw», que es otro zip.
        let nw = (0..zip.len()).find(|&i| {
            zip.by_index_raw(i).ok().and_then(|e| ruta_segura(&e)).is_some_and(|p| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("package.nw")))
        });
        if let Some(i) = nw {
            let tmp = dir.join(format!(".rex_package_{}.nw", std::process::id()));
            {
                let mut e = entrada(&mut zip, i, clave).map_err(error_zip)?;
                let mut f = fs::File::create(&tmp).map_err(|e| format!("No hay espacio o permiso: {e}"))?;
                std::io::copy(&mut e, &mut f).map_err(al_copiar)?;
            }
            let r = fs::File::open(&tmp).map_err(|e| e.to_string()).and_then(|f| descomprimir_en(dir, publica, con_unity, f, ruta, clave, emitir));
            let _ = fs::remove_file(&tmp);
            return r;
        }
        return Err(sin_juego(&mut zip));
    };

    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let id = format!("{:x}", nanos);
    let destino = match (&unity, publica) {
        (Some(u), Some(p)) => crate::unity::destino(p, u)?,
        _ => dir.join(&id),
    };
    fs::create_dir_all(&destino).map_err(|e| e.to_string())?;
    let total: u64 = rutas.iter().map(|x| x.1).sum();
    let (mut van, mut toca) = (0u64, cada_rato());
    let resultado = (|| -> Result<(), String> {
        for i in 0..zip.len() {
            let mut e = entrada(&mut zip, i, clave).map_err(error_zip)?;
            let Some(p) = ruta_segura(&e) else { continue };
            let (antes, largo) = (van, e.size());
            van += largo;
            let Ok(rel) = p.strip_prefix(&base) else { continue };
            // «Index.html» o «INDEX.HTML»: en Android las mayúsculas importan y el visor pide index.html.
            let rel = if rel.file_name().is_some_and(|n| n.eq_ignore_ascii_case("index.html")) { rel.with_file_name("index.html") } else { rel.to_path_buf() };
            let rel = rel.as_path();
            if rel.as_os_str().is_empty() || (unity.is_none() && sobra(rel)) {
                continue;
            }
            let fin = destino.join(rel);
            if e.is_dir() {
                fs::create_dir_all(&fin).map_err(|e| e.to_string())?;
            } else {
                if let Some(d) = fin.parent() {
                    fs::create_dir_all(d).map_err(|e| e.to_string())?;
                }
                let mut f = fs::File::create(&fin).map_err(|e| format!("No hay espacio o permiso: {e}"))?;
                let mut suyos = 0;
                copiar(&mut e, &mut f, |n| {
                    suyos += n;
                    if toca() {
                        emitir(Avance { hechos: antes + suyos.min(largo), total, fase: "descomprimiendo", archivo: rel.to_string_lossy().into() });
                    }
                }).map_err(al_copiar)?;
            }
        }
        Ok(())
    })();
    emitir(Avance { hechos: total, total, fase: "revisando", archivo: String::new() });
    let datos_unity = match resultado.and_then(|()| unity.as_ref().map(|u| crate::unity::terminar(&destino, u)).transpose()) {
        Ok(d) => d,
        Err(e) => {
            let _ = fs::remove_dir_all(&destino);
            return Err(e);
        }
    };
    let (motor, web) = match if unity.is_some() { Ok(("unity".into(), destino.clone())) } else { detectar(&destino) } {
        Ok(x) => x,
        Err(e) => {
            let _ = fs::remove_dir_all(&destino);
            return Err(e);
        }
    };
    let respaldo = Path::new(ruta)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.starts_with("content:") && !s.is_empty() && !s.chars().all(|c| c.is_ascii_digit()))
        .unwrap_or_else(|| "Juego".into());
    let respaldo = unity.map(|u| u.zip.nombre).unwrap_or(respaldo);
    if motor == "html" {
        crate::unity::abrir_web(&web)?;
    }
    let j = JuegoLocal {
        id,
        nombre: nombre_de(&destino, &web, &respaldo),
        motor,
        carpeta: destino.to_string_lossy().into(),
        web: web.to_string_lossy().into(),
        bytes: tam_carpeta(&destino),
        agregado: ahora(),
        ultima_vez: None,
        nombre_original: None,
        portada: None,
        fondo: None,
        pc: None,
        unity: datos_unity,
        no_unir: false,
    };
    escribir_meta(dir, &j)?;
    emitir(Avance { hechos: total, total, fase: "listo", archivo: String::new() });
    Ok(j)
}

/* ------------------------------------------------------------------ */
/* Comandos                                                           */
/* ------------------------------------------------------------------ */

#[tauri::command]
pub fn juegos_lista(app: AppHandle) -> Result<Vec<JuegoLocal>, String> {
    let dir = dir_juegos(&app)?;
    let mut v: Vec<JuegoLocal> = fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| fs::read(e.path()).ok().and_then(|b| serde_json::from_slice(&b).ok()))
        .collect();
    v.sort_by(|a: &JuegoLocal, b| b.ultima_vez.unwrap_or(b.agregado).cmp(&a.ultima_vez.unwrap_or(a.agregado)));
    Ok(v)
}

/// Cambia el nombre que se ve del juego. Vacío = vuelve al nombre original.
#[tauri::command]
pub fn juego_renombrar(app: AppHandle, id: String, nombre: String) -> Result<JuegoLocal, String> {
    let dir = dir_juegos(&app)?;
    let mut j = leer_meta(&dir, &id)?;
    renombrar(&mut j, &nombre)?;
    escribir_meta(&dir, &j)?;
    Ok(j)
}

fn renombrar(j: &mut JuegoLocal, nombre: &str) -> Result<(), String> {
    let n: String = nombre.trim().chars().filter(|c| !c.is_control()).take(80).collect();
    if n.is_empty() {
        if let Some(o) = j.nombre_original.take() {
            j.nombre = o;
        }
        return Ok(());
    }
    if j.nombre_original.is_none() && n != j.nombre {
        j.nombre_original = Some(std::mem::take(&mut j.nombre));
    }
    if j.nombre_original.as_deref() == Some(n.as_str()) {
        j.nombre_original = None;
    }
    j.nombre = n;
    Ok(())
}

/// Una imagen pequeña ya achicada por la página, sin nada raro dentro.
pub(crate) fn imagen_ok(d: &str) -> bool {
    imagen_hasta(d, 399_999)
}

/// Data URL de una imagen, de `max` letras como mucho.
pub(crate) fn imagen_hasta(d: &str, max: usize) -> bool {
    ["data:image/jpeg;base64,", "data:image/png;base64,", "data:image/webp;base64,"].iter().any(|x| d.starts_with(x))
        && d.len() <= max
        && d.bytes().skip(23).all(|b| b.is_ascii_alphanumeric() || b"+/=,;:".contains(&b))
}

/// Guarda (o quita, con None) la portada. Solo acepta imágenes pequeñas ya achicadas por la página.
#[tauri::command]
pub fn juego_portada(app: AppHandle, id: String, datos: Option<String>) -> Result<JuegoLocal, String> {
    let dir = dir_juegos(&app)?;
    let mut j = leer_meta(&dir, &id)?;
    if let Some(d) = &datos {
        if !imagen_ok(d) {
            return Err("Esa imagen no sirve como portada".into());
        }
    }
    j.portada = datos;
    escribir_meta(&dir, &j)?;
    Ok(j)
}

/// Lee una imagen que el jugador eligió en la galería (content://) y la pasa tal cual a la página.
#[tauri::command]
pub async fn imagen_leer(app: AppHandle, ruta: String) -> Result<tauri::ipc::Response, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut v = Vec::new();
        abrir_origen(&app, &ruta)?.take(25_000_000).read_to_end(&mut v).map_err(|e| e.to_string())?;
        Ok(tauri::ipc::Response::new(v))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// El ícono que trae el propio juego (para ponerlo de portada sin que el jugador haga nada).
#[tauri::command]
pub fn juego_icono(app: AppHandle, id: String) -> Result<tauri::ipc::Response, String> {
    let dir = dir_juegos(&app)?;
    let j = leer_meta(&dir, &id)?;
    let p = icono_de(Path::new(&j.carpeta), Path::new(&j.web)).ok_or("sin ícono")?;
    Ok(tauri::ipc::Response::new(fs::read(p).map_err(|e| e.to_string())?))
}

fn icono_de(raiz: &Path, web: &Path) -> Option<PathBuf> {
    let candidatos = [
        web.join("icon/icon.png"),
        raiz.join("icon/icon.png"),
        raiz.join("game/gui/window_icon.png"),
        raiz.join("game/gui/main_menu.png"),
        web.join("tyrano/images/system/icon.png"),
        raiz.join("icon.png"),
        web.join("icon.png"),
    ];
    candidatos.into_iter().find(|p| p.metadata().map(|m| m.is_file() && m.len() > 64 && m.len() < 8_000_000).unwrap_or(false))
}

#[tauri::command]
pub async fn juego_importar(app: AppHandle, ruta: String, unity: Option<bool>, clave: Option<String>, partes: Option<Vec<String>>) -> Result<JuegoLocal, String> {
    tauri::async_runtime::spawn_blocking(move || partes.map_or(Ok(()), crate::play_abrir::marcar).and_then(|_| importar_zip(&app, &ruta, unity.unwrap_or(false), clave.as_deref().filter(|c| !c.is_empty()))))
        .await
        .map_err(|e| e.to_string())?
}

/// Las partidas del juego (y su índice en MV/MZ), relativas a la carpeta web. None: REX no sabe dónde guarda.
fn sus_partidas(j: &JuegoLocal) -> Option<Vec<String>> {
    crate::intercambio::carpeta_partidas(&j.motor)?;
    let web = Path::new(&j.web);
    let mut v: Vec<String> = crate::intercambio::partidas(web, &j.motor).into_iter().map(|p| p.r).collect();
    if !v.is_empty() {
        v.extend(["save/global.rpgsave", "save/global.rmmzsave"].into_iter().filter(|r| web.join(r).is_file()).map(String::from));
    }
    Some(v)
}

fn cuantas(v: &[String]) -> usize {
    v.iter().filter(|r| !crate::intercambio::es_global(r)).count()
}

/// Donde esperan las partidas de un juego borrado: por motor y nombre, porque al agregarlo otra vez cambia su id.
/// Muchos se llaman «Juego» o «Game»: esos se distinguen además por su contenido.
fn apartadas(dir: &Path, j: &JuegoLocal) -> PathBuf {
    let n = crate::intercambio::nombre_simple(j.nombre_original.as_ref().unwrap_or(&j.nombre));
    let mut n: String = n.chars().take(60).collect();
    if matches!(n.as_str(), "" | "juego" | "game" | "www" | "index" | "rpgmaker") {
        let h = crate::intercambio::huella(Path::new(&j.carpeta), Path::new(&j.web), &j.motor);
        n += &format!("-{}", crate::intercambio::firma(&serde_json::to_vec(&h).unwrap_or_default()));
    }
    dir.with_file_name("partidas_borradas").join(format!("{}-{n}", j.motor))
}

/// Copia las partidas aparte antes de borrar el juego. Las que esperaban de antes solo se cambian si hay nuevas.
fn apartar(dir: &Path, j: &JuegoLocal) -> Result<usize, String> {
    let mal = |e: std::io::Error| format!("No pude guardar tus partidas, así que no borré nada: {e}");
    let v = sus_partidas(j).unwrap_or_default();
    if v.is_empty() {
        return Ok(0);
    }
    let fin = apartadas(dir, j);
    let tmp = fin.with_extension("nuevo");
    let _ = fs::remove_dir_all(&tmp);
    for r in &v {
        let (de, a) = (Path::new(&j.web).join(r), tmp.join("web").join(r));
        fs::create_dir_all(a.parent().unwrap_or(&tmp)).map_err(mal)?;
        fs::copy(&de, &a).map_err(mal)?;
        crate::intercambio::poner_fecha(&a, fs::metadata(&de).map(|m| crate::intercambio::ms(&m)).unwrap_or(0));
    }
    if fin.exists() {
        fs::remove_dir_all(&fin).map_err(mal)?;
    }
    fs::rename(&tmp, &fin).map_err(mal)?;
    Ok(cuantas(&v))
}

/// Devuelve a un juego recién agregado las partidas que se apartaron al borrarlo. Nunca pisa una que ya tenga.
fn devolver(dir: &Path, j: &JuegoLocal) -> Result<usize, String> {
    let de = apartadas(dir, j);
    if !de.is_dir() || !sus_partidas(j).is_some_and(|v| v.is_empty()) {
        return Ok(0);
    }
    let guardado = JuegoLocal { web: de.join("web").to_string_lossy().into(), ..j.clone() };
    let v = sus_partidas(&guardado).unwrap_or_default();
    for r in &v {
        let (de, a) = (Path::new(&guardado.web).join(r), Path::new(&j.web).join(r));
        if a.exists() {
            continue;
        }
        if let Some(d) = a.parent() {
            fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        fs::copy(&de, &a).map_err(|e| format!("No pude devolver tus partidas: {e}"))?;
        crate::intercambio::poner_fecha(&a, fs::metadata(&de).map(|m| crate::intercambio::ms(&m)).unwrap_or(0));
    }
    // Ya están en el juego; la copia aparte sobra.
    let _ = fs::remove_dir_all(&de);
    Ok(cuantas(&v))
}

/// Cuántas partidas tiene, para preguntar antes de borrar. `sabe`: false en los motores que guardan donde REX no ve.
#[tauri::command]
pub async fn juego_partidas(app: AppHandle, id: String) -> Result<serde_json::Value, String> {
    let j = leer_meta(&dir_juegos(&app)?, &id)?;
    let v = tauri::async_runtime::spawn_blocking(move || sus_partidas(&j)).await.map_err(|e| e.to_string())?;
    Ok(serde_json::json!({ "sabe": v.is_some(), "cuantas": cuantas(&v.unwrap_or_default()) }))
}

/// Partidas devueltas a un juego recién agregado (0 si no había).
#[tauri::command]
pub async fn juego_devolver(app: AppHandle, id: String) -> Result<usize, String> {
    let dir = dir_juegos(&app)?;
    let j = leer_meta(&dir, &id)?;
    tauri::async_runtime::spawn_blocking(move || devolver(&dir, &j)).await.map_err(|e| e.to_string())?
}

/// Borra el juego. Sus partidas quedan aparte, salvo con `partidas: true`. Devuelve cuántas se guardaron.
#[tauri::command]
pub async fn juego_borrar(app: AppHandle, estado: tauri::State<'_, Abierto>, id: String, partidas: Option<bool>) -> Result<usize, String> {
    let dir = dir_juegos(&app)?;
    let j = leer_meta(&dir, &id)?;
    *estado.0.lock().unwrap() = None;
    let (d, k) = (dir.clone(), j.clone());
    // Primero las partidas: si no se pueden guardar, el juego se queda.
    let quedan = tauri::async_runtime::spawn_blocking(move || {
        if partidas == Some(true) {
            let _ = fs::remove_dir_all(apartadas(&d, &k));
            return Ok(0);
        }
        apartar(&d, &k)
    })
    .await
    .map_err(|e| e.to_string())??;
    fs::remove_file(meta(&dir, &id)).map_err(|e| e.to_string())?;
    if let Ok(p) = crate::rgss::cache_juego(&app, &id) {
        let _ = fs::remove_file(p);
    }
    let c = PathBuf::from(j.carpeta);
    let r = tauri::async_runtime::spawn_blocking(move || fs::remove_dir_all(c)).await.map_err(|e| e.to_string())?;
    if j.motor == "unity" {
        // Android no deja borrar lo que GameNative haya creado ahí, ni una carpeta que ya no está.
        return match r {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err("Quité el juego de REX, pero quedaron archivos en Descargas/REX: bórralos con la app Archivos.".into()),
            _ => Ok(quedan),
        };
    }
    // Si la carpeta ya no estaba, el juego quedó borrado igual.
    r.or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e.to_string()) }).map(|_| quedan)
}

/// Datos guardados de un juego importado.
pub(crate) fn buscar_juego<R: Runtime>(app: &AppHandle<R>, id: &str) -> Result<JuegoLocal, String> {
    leer_meta(&dir_juegos(app)?, id)
}

/// Prepara el juego para jugar y devuelve la dirección que se abre en el visor.
#[tauri::command]
pub fn juego_abrir(app: AppHandle, estado: tauri::State<'_, Abierto>, id: String) -> Result<String, String> {
    let dir = dir_juegos(&app)?;
    let mut j = leer_meta(&dir, &id)?;
    j.ultima_vez = Some(ahora());
    escribir_meta(&dir, &j)?;
    if j.motor == "unity" {
        // No corre en el visor: la interfaz abre GameNative.
        return Err("ABRIR_UNITY".into());
    }
    let mut servido = JuegoServido::nuevo(&j);
    if j.motor == "rpgmaker-2k" {
        let m = crate::easyrpg::dir_modulo(&app)?;
        if !crate::easyrpg::listo(&m) {
            // La interfaz ofrece bajar el reproductor (una sola vez) y vuelve a abrir.
            return Err("FALTA_EASYRPG".into());
        }
        servido.modulo = Some(m);
    }
    if crate::rgss::es_rgss(&j.motor) {
        let m = crate::easyrpg::dir_de(&app, &crate::easyrpg::MKXPZ)?;
        if !crate::easyrpg::listo_de(&m, &crate::easyrpg::MKXPZ) {
            return Err("FALTA_MKXPZ".into());
        }
        let paquete = crate::rgss::cache_juego(&app, &j.id)?;
        if !paquete.is_file() {
            return Err("PREPARAR_XP".into());
        }
        let rtp = crate::rgss::rtp_del_juego(Path::new(&j.web));
        let archivo_rtp = rtp.as_ref().map(|n| crate::rgss::dir_rtp(&app).map(|d| d.join(format!("{n}.mkxpz")))).transpose()?.filter(|p| p.is_file());
        servido.modulo = Some(m);
        servido.xp = Some(Xp { paquete, rtp, archivo_rtp });
    }
    if j.motor == "renpy" {
        let m = crate::renpy::modulo_de(Path::new(&j.web));
        let dir_m = crate::easyrpg::dir_de(&app, m)?;
        if !crate::easyrpg::listo_de(&dir_m, m) {
            return Err(format!("FALTA_RENPY:{}", m.nombre));
        }
        // También cuando cambió algo del juego (traducirlo, editarlo): antes se seguía jugando la copia vieja.
        let web = Path::new(&j.web);
        if !crate::renpy::listo(web, &dir_m.join("motor")) || crate::renpy::juntar_cache(web).is_err() {
            return Err("PREPARAR_RENPY".into());
        }
        servido.rpa = crate::renpy::en_rpa(web).0;
        servido.modulo = Some(dir_m);
    }
    if j.motor == crate::kirikiri::MOTOR {
        let m = crate::easyrpg::dir_de(&app, &crate::easyrpg::KIRIKIRI)?;
        if !crate::easyrpg::listo_de(&m, &crate::easyrpg::KIRIKIRI) {
            return Err("FALTA_KIRIKIRI".into());
        }
        servido.modulo = Some(m);
    }
    if j.motor == crate::alicesoft::MOTOR {
        let m = crate::easyrpg::dir_de(&app, &crate::easyrpg::ALICESOFT)?;
        if !crate::easyrpg::listo_de(&m, &crate::easyrpg::ALICESOFT) {
            return Err("FALTA_ALICESOFT".into());
        }
        servido.modulo = Some(m);
    }
    if let Ok(d) = app.path().app_data_dir() { crate::fondo::juego(&d, true) }
    *estado.0.lock().unwrap() = Some(servido);
    // Los motores que guardan dentro del navegador pasan antes por entrar.html (pone al día las partidas).
    let pagina = if matches!(j.motor.as_str(), "rpgmaker-2k" | "renpy") { "__rex/entrar.html" } else { "index.html" };
    Ok(format!("{}/{}/{pagina}", base_url(), j.id))
}

/// Suelta el juego (libera su índice de memoria).
#[tauri::command]
pub fn juego_cerrar(app: AppHandle, estado: tauri::State<'_, Abierto>) {
    *estado.0.lock().unwrap() = None;
    if let Ok(d) = app.path().app_data_dir() { crate::fondo::juego(&d, false) }
}

/// Guarda una partida con el mismo nombre y formato que en el PC (para pasarlas de uno a otro).
#[tauri::command]
pub fn juego_guardar(app: AppHandle, id: String, archivo: String, datos: Option<String>) -> Result<(), String> {
    let j = leer_meta(&dir_juegos(&app)?, &id)?;
    if j.motor == "tyrano" {
        return match datos {
            Some(d) => crate::intercambio::poner_partida(Path::new(&j.web), "tyrano", &archivo, d.as_bytes(), 0).map(|_| ()),
            None => Ok(()),
        };
    }
    let valido = archivo.len() < 64
        && archivo.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.')
        && (archivo.ends_with(".rpgsave") || archivo.ends_with(".rmmzsave"))
        && !archivo.starts_with('.');
    if !valido {
        return Err("Nombre de partida no válido".into());
    }
    let carpeta = Path::new(&j.web).join("save");
    fs::create_dir_all(&carpeta).map_err(|e| e.to_string())?;
    let p = carpeta.join(&archivo);
    // Siempre una copia de la versión anterior (.bak).
    if p.is_file() {
        let _ = fs::copy(&p, p.with_extension(format!("{}.bak", p.extension().unwrap().to_string_lossy())));
    }
    match datos {
        Some(d) => {
            let tmp = p.with_extension("rextmp");
            fs::write(&tmp, d.as_bytes()).map_err(|e| e.to_string())?;
            fs::rename(tmp, &p).map_err(|e| e.to_string())
        }
        None => {
            let _ = fs::remove_file(&p);
            Ok(())
        }
    }
}

/* ------------------------------------------------------------------ */
/* Protocolo rexjuego://                                              */
/* ------------------------------------------------------------------ */

/// Dirección base del protocolo propio (en Android y Windows Tauri lo sirve como http).
pub fn base_url() -> &'static str {
    if cfg!(any(target_os = "android", target_os = "windows")) {
        "http://rexjuego.localhost"
    } else {
        "rexjuego://localhost"
    }
}

pub struct Xp {
    pub paquete: PathBuf,
    pub rtp: Option<String>,
    pub archivo_rtp: Option<PathBuf>,
}

pub struct JuegoServido {
    id: String,
    web: PathBuf,
    motor: String,
    /// Carpeta del reproductor que necesita el motor (EasyRPG para 2000/2003).
    modulo: Option<PathBuf>,
    /// RPG Maker XP/VX/VX Ace (mkxp-z): el juego empaquetado y su RTP.
    xp: Option<Xp>,
    /// Ren'Py: lo que está dentro de sus .rpa (se sirve sin sacarlo).
    rpa: std::collections::BTreeMap<String, crate::renpy::Fuente>,
    /// Partida que está llegando por trozos desde rex-partidas.js.
    llegando: Vec<u8>,
    /// nombre en minúsculas → ruta real (se llena la primera vez que un archivo no aparece).
    indice: Option<HashMap<String, PathBuf>>,
    /// Archivos que el juego pidió y no existen (para el informe de «el juego no carga»).
    faltan: Vec<String>,
}

impl JuegoServido {
    fn nuevo(j: &JuegoLocal) -> Self {
        Self { id: j.id.clone(), web: PathBuf::from(&j.web), motor: j.motor.clone(), modulo: None, xp: None, rpa: Default::default(), llegando: vec![], indice: None, faltan: vec![] }
    }

    /// Windows no distingue mayúsculas y Android sí: muchos juegos piden "Actor1.png" y el archivo es "actor1.png".
    fn buscar(&mut self, rel: &str) -> Option<PathBuf> {
        let directa = self.web.join(rel);
        if directa.is_file() {
            return Some(directa);
        }
        if self.indice.is_none() {
            let mut m = HashMap::new();
            fn recorrer(base: &Path, d: &Path, m: &mut HashMap<String, PathBuf>) {
                if let Ok(rd) = fs::read_dir(d) {
                    for e in rd.flatten() {
                        let p = e.path();
                        if p.is_dir() {
                            recorrer(base, &p, m);
                        } else if let Ok(r) = p.strip_prefix(base) {
                            m.insert(r.to_string_lossy().replace('\\', "/").to_lowercase(), p);
                        }
                    }
                }
            }
            recorrer(&self.web.clone(), &self.web.clone(), &mut m);
            self.indice = Some(m);
        }
        self.indice.as_ref()?.get(&rel.to_lowercase()).cloned()
    }

    fn partidas(&self) -> serde_json::Value {
        let mut m = serde_json::Map::new();
        if self.motor == "tyrano" {
            for p in crate::intercambio::partidas(&self.web, "tyrano") {
                if let Ok(t) = fs::read_to_string(self.web.join(&p.r)) {
                    m.insert(p.r, t.into());
                }
            }
            return m.into();
        }
        if let Ok(rd) = fs::read_dir(self.web.join("save")) {
            for e in rd.flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.ends_with(".rpgsave") || n.ends_with(".rmmzsave") {
                    if let Ok(t) = fs::read_to_string(e.path()) {
                        m.insert(n, t.into());
                    }
                }
            }
        }
        m.into()
    }
}

#[derive(Default)]
pub struct Abierto(pub Mutex<Option<JuegoServido>>);

impl Abierto {
    /// Para pruebas: deja abierto un juego ya importado.
    pub fn con(j: &JuegoLocal) -> Self {
        Self(Mutex::new(Some(JuegoServido::nuevo(j))))
    }

    /// Para pruebas: un juego 2000/2003 con el reproductor EasyRPG en `modulo`.
    pub fn con_modulo(j: &JuegoLocal, modulo: PathBuf) -> Self {
        let mut s = JuegoServido::nuevo(j);
        s.modulo = Some(modulo);
        if j.motor == "renpy" {
            s.rpa = crate::renpy::en_rpa(Path::new(&j.web)).0;
        }
        Self(Mutex::new(Some(s)))
    }

    /// Para pruebas: un juego XP/VX/VX Ace con mkxp-z en `modulo`.
    pub fn con_xp(j: &JuegoLocal, modulo: PathBuf, xp: Xp) -> Self {
        let mut s = JuegoServido::nuevo(j);
        s.modulo = Some(modulo);
        s.xp = Some(xp);
        Self(Mutex::new(Some(s)))
    }
}

fn tipo(ruta: &str) -> &'static str {
    // Unity Web: «x.wasm.br» se guarda ya abierto (unity.rs) y se sirve como lo que lleva dentro.
    let ruta = [".wasm", ".js", ".data", ".json"].iter().find_map(|x| ruta.strip_suffix(".br").or_else(|| ruta.strip_suffix(".gz")).filter(|r| r.ends_with(x))).unwrap_or(ruta);
    match ruta.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        // Guiones de Tyrano y textos: así no quedan en caché tras traducir en el teléfono.
        "ks" | "txt" | "csv" => "text/plain; charset=utf-8",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "ogg" | "oga" => "audio/ogg",
        "m4a" | "mp4a" => "audio/mp4",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "webm" => "video/webm",
        "mp4" => "video/mp4",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "wasm" => "application/wasm",
        _ => "application/octet-stream",
    }
}

fn respuesta(codigo: StatusCode, tipo: &str, cuerpo: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .status(codigo)
        .header(header::CONTENT_TYPE, tipo)
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(cuerpo)
        .unwrap()
}

/// Mete los ayudantes de REX en index.html: el shim antes que todo y el menú al final.
fn inyectar(html: &str, id: &str, motor: &str) -> String {
    let es_rpg = motor.starts_with("rpgmaker");
    let cab = format!(r#"<script src="/{id}/__rex/shim.js"></script><script src="/{id}/__rex/mando.js" defer></script>"#);
    // Las partidas y el menú de trucos ya NO van al final de index.html: en RPG Maker MZ
    // el motor lo carga main.js después, y SceneManager todavía no existía (error en v0.33.0).
    // Ahora van dentro de shim.js y se activan solos cuando el motor termina de cargar.
    let _ = es_rpg;
    let mut cab = cab;
    if motor == "rpgmaker-2k" {
        // EasyRPG guarda las partidas en una carpeta según ?game=. Sin eso, TODOS los juegos
        // 2000/2003 compartían las mismas Save01.lsd. (Se cambia después de que shim.js leyó ?modo=.)
        cab.push_str(&format!(r#"<script>history.replaceState(history.state,"",location.pathname+"?game={id}")</script>"#));
    }
    let mut s = html.to_string();
    if motor == "renpy" {
        // Su service worker guardaría game.zip en caché entre juegos distintos: aquí no hace falta.
        s = s.replacen("if (navigator.serviceWorker)", "if (false)", 1);
    }
    // to_ascii_lowercase no cambia el largo (to_lowercase sí, con letras como «İ»).
    let baja = s.to_ascii_lowercase();
    let tras = |etiqueta: &str| {
        let mut desde = 0;
        while let Some(i) = baja[desde..].find(etiqueta).map(|i| i + desde) {
            let sig = baja.as_bytes().get(i + etiqueta.len()).copied();
            if matches!(sig, Some(b'>' | b' ' | b'\t' | b'\r' | b'\n')) {
                return baja[i..].find('>').map(|f| i + f + 1);
            }
            desde = i + 1;
        }
        None
    };
    // Dentro de <head …>; si no hay, después de <html …> o del <!DOCTYPE>. Nunca antes del
    // DOCTYPE: eso pone la página en "modo antiguo" y descuadra el juego.
    let i = tras("<head").or_else(|| tras("<html")).or_else(|| tras("<!doctype")).unwrap_or(0);
    s.insert_str(i, &cab);
    s
}

pub fn atender(estado: &Abierto, req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let aislar = estado.0.lock().unwrap().as_ref().is_some_and(|j| j.xp.is_some());
    let ruta = percent_decode(req.uri().path());
    let rel = ruta.trim_start_matches('/').split_once('/').map(|x| x.1).unwrap_or("");
    if let Some(r) = diagnostico(estado, rel, req.uri().query().unwrap_or("")) {
        return r;
    }
    let mut r = atender_sin_cabeceras(estado, req);
    if r.status() == StatusCode::NOT_FOUND && !rel.starts_with("__rex/") {
        if let Some(j) = estado.0.lock().unwrap().as_mut() {
            if j.faltan.len() < 100 && !j.faltan.iter().any(|f| f == rel) {
                j.faltan.push(rel.to_string());
            }
        }
    }
    if aislar {
        // mkxp-z usa memoria compartida (hilos): el navegador solo la da con la página "aislada".
        let h = r.headers_mut();
        h.insert("Cross-Origin-Opener-Policy", header::HeaderValue::from_static("same-origin"));
        h.insert("Cross-Origin-Embedder-Policy", header::HeaderValue::from_static("require-corp"));
        h.insert("Cross-Origin-Resource-Policy", header::HeaderValue::from_static("same-origin"));
    }
    r
}

/// Ayudas para juegos hechos para PC: «__rex/faltan.json» (archivos pedidos que no existen) y
/// «__rex/ls?d=carpeta» (fs.readdirSync del shim: nombres de una carpeta del juego).
fn diagnostico(estado: &Abierto, rel: &str, consulta: &str) -> Option<Response<Vec<u8>>> {
    // El contador de FPS del juego (rex-shim.js) pide la temperatura cada pocos segundos, y rex-fluido.js la RAM libre (MB); sin tocar el candado del juego.
    if rel == "__rex/celular.json" {
        let t = crate::capa::temperatura();
        return Some(respuesta(StatusCode::OK, tipo("x.json"), serde_json::json!({ "t": t, "libre": crate::play_comprimido::ram_libre() / 1_048_576 }).to_string().into_bytes()));
    }
    let g = estado.0.lock().unwrap();
    let j = g.as_ref()?;
    match rel {
        "__rex/faltan.json" => Some(respuesta(StatusCode::OK, tipo("x.json"), serde_json::to_vec(&j.faltan).unwrap_or_default())),
        "__rex/ls" => {
            let d = consulta.split('&').find_map(|p| p.strip_prefix("d=")).map(percent_decode).unwrap_or_default();
            let d = d.trim_matches('/');
            if d.split('/').any(|p| p == "..") {
                return Some(respuesta(StatusCode::FORBIDDEN, "text/plain", vec![]));
            }
            // Igual que buscar(): si la carpeta no está con esas mayúsculas, se busca sin distinguirlas.
            let mut dir = j.web.clone();
            for parte in d.split('/').filter(|p| !p.is_empty()) {
                let directa = dir.join(parte);
                dir = if directa.is_dir() {
                    directa
                } else {
                    fs::read_dir(&dir).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(parte))?.path()
                };
            }
            let lista: Vec<serde_json::Value> = fs::read_dir(&dir)
                .ok()?
                .flatten()
                .map(|e| serde_json::json!({"n": e.file_name().to_string_lossy(), "d": e.path().is_dir()}))
                .collect();
            Some(respuesta(StatusCode::OK, tipo("x.json"), serde_json::to_vec(&lista).unwrap_or_default()))
        }
        _ => None,
    }
}

fn atender_sin_cabeceras(estado: &Abierto, req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let ruta = percent_decode(req.uri().path());
    let mut partes = ruta.trim_start_matches('/').splitn(2, '/');
    let (id, rel) = (partes.next().unwrap_or(""), partes.next().unwrap_or("index.html"));
    // Seguridad: un juego no puede pedir «../» (ni %2e%2e) para leer archivos de REX fuera de su carpeta.
    if rel.contains('\\') || rel.contains(':') || rel.split('/').any(|c| c == "..") {
        return respuesta(StatusCode::FORBIDDEN, "text/plain", vec![]);
    }
    let mut g = estado.0.lock().unwrap();
    let Some(j) = g.as_mut().filter(|j| j.id == id) else {
        return respuesta(StatusCode::NOT_FOUND, "text/plain", b"juego no abierto".to_vec());
    };
    if rel.split('/').any(|p| p == "..") {
        return respuesta(StatusCode::FORBIDDEN, "text/plain", vec![]);
    }
    match rel {
        "__rex/shim.js" => {
            let extra = if matches!(j.motor.as_str(), "rpgmaker-mv" | "rpgmaker-mz") {
                // Igual que el menú Insert del PC, más una forma de abrirlo con el botón flotante.
                let m = menu_movil();
                // El menú no se carga dos veces si ya ve REX_MENU: aquí ese nombre es esta misma función.
                format!("window.REX_FIN=function(){{\n{FIN}\n}};\nwindow.REX_MENU=function(){{\nwindow.REX_MENU=null;\n{m}\n}};\nwindow.REX_FLUIDO=function(){{\n{FLUIDO}\n}};\n")
            } else if j.motor == "renpy" {
                format!("window.REX_PREPARADO={};\n{}\n", crate::renpy::datos(&j.web), crate::renpy::JS)
            } else {
                String::new()
            };
            let datos = format!("window.REX_JUEGO={};window.REX_PARTIDAS={};\n{extra}{SHIM}\n{PARTIDAS}\nREXPartidas.vigilar();", crate::partidas_web::datos(&j.id, &j.motor, &j.web), j.partidas());
            return respuesta(StatusCode::OK, tipo("x.js"), datos.into_bytes());
        }
        "__rex/entrar.html" => return respuesta(StatusCode::OK, tipo("x.html"), ENTRAR.as_bytes().to_vec()),
        "__rex/datos.js" => return respuesta(StatusCode::OK, tipo("x.js"), format!("window.REX_JUEGO={};", crate::partidas_web::datos(&j.id, &j.motor, &j.web)).into_bytes()),
        "__rex/partidas.js" => return respuesta(StatusCode::OK, tipo("x.js"), PARTIDAS.as_bytes().to_vec()),
        "__rex/partidas.json" => {
            let v = serde_json::to_vec(&crate::partidas_web::guardado(&j.web, &j.motor)).unwrap_or_default();
            return respuesta(StatusCode::OK, tipo("x.json"), v);
        }
        x if x.starts_with("__rex/partida/") => {
            let r = &x["__rex/partida/".len()..];
            return match crate::partidas_web::leer(&j.web, &j.motor, r) {
                Some(b) => respuesta(StatusCode::OK, tipo("x.bin"), b),
                None => respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]),
            };
        }
        x if x.starts_with("__rex/poner/") => {
            return match crate::partidas_web::poner(&x["__rex/poner/".len()..], &mut j.llegando, &j.web, &j.motor) {
                Ok(()) => respuesta(StatusCode::OK, "text/plain", vec![]),
                Err(e) => respuesta(StatusCode::BAD_REQUEST, "text/plain; charset=utf-8", e.into_bytes()),
            };
        }
        x if x.starts_with("__rex/cache/") && j.motor == "renpy" => {
            return match crate::renpy::guardar_cache(&x["__rex/cache/".len()..], &mut j.llegando, &j.web) {
                Ok(()) => respuesta(StatusCode::OK, "text/plain", vec![]),
                Err(e) => respuesta(StatusCode::BAD_REQUEST, "text/plain; charset=utf-8", e.into_bytes()),
            };
        }
        "__rex/mando.js" => return respuesta(StatusCode::OK, tipo("x.js"), MANDO.as_bytes().to_vec()),
        "__rex/fin.js" => return respuesta(StatusCode::OK, tipo("x.js"), FIN.as_bytes().to_vec()),
        "__rex/menu.js" => {
            // Igual que el menú Insert del PC, más una forma de abrirlo con el botón flotante.
            return respuesta(StatusCode::OK, tipo("x.js"), menu_movil().into_bytes());
        }
        _ => {}
    }
    let rel = if rel.is_empty() { "index.html" } else { rel };
    // Ren'Py: el motor web en la raíz, game.zip preparado y game/… a pedido (imágenes, música, voces).
    if let (Some(m), true) = (j.modulo.clone(), j.motor == "renpy") {
        let p = if rel == "game.zip" {
            crate::renpy::game_zip(&j.web)
        } else if rel.starts_with("game/") {
            match j.buscar(rel) {
                Some(p) => {
                    drop(g);
                    let largo = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
                    return servir_fuente(&crate::renpy::Fuente { archivo: p, desde: 0, largo, prefijo: vec![] }, rel, req, true);
                }
                None => {
                    let r = &rel["game/".len()..];
                    let f = j.rpa.get(r).or_else(|| j.rpa.iter().find(|(k, _)| k.eq_ignore_ascii_case(r)).map(|(_, f)| f)).cloned();
                    drop(g);
                    return match f {
                        Some(f) => servir_fuente(&f, rel, req, true),
                        None => respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]),
                    };
                }
            }
        } else {
            m.join(rel)
        };
        if !p.is_file() {
            return respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]);
        }
        if rel == "index.html" {
            let html = fs::read_to_string(&p).unwrap_or_default();
            return respuesta(StatusCode::OK, tipo(rel), inyectar(&html, &j.id, &j.motor).into_bytes());
        }
        drop(g);
        // game.zip por trozos (rex-renpy.js): entero no cabe en la memoria de Android con juegos grandes.
        if let Some(r) = req.uri().query().and_then(|q| q.strip_prefix("r=")).filter(|_| rel == "game.zip") {
            let (a, b) = r.split('&').next().and_then(|r| r.split_once('-')).unwrap_or_default();
            let f = crate::renpy::Fuente { desde: 0, largo: fs::metadata(&p).map(|m| m.len()).unwrap_or(0), archivo: p, prefijo: vec![] };
            return match (a.parse::<u64>(), b.parse::<u64>()) {
                (Ok(a), Ok(b)) if a <= b && b - a < 8 << 20 => f.leer(a, b - a + 1).map_or_else(|_| respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]), |v| respuesta(StatusCode::OK, "application/octet-stream", v)),
                _ => respuesta(StatusCode::RANGE_NOT_SATISFIABLE, "text/plain", vec![]),
            };
        }
        return servir_archivo(&p, rel, req);
    }
    // Kirikiri y AliceSoft: la página y la capa de REX van en la app, el motor en el módulo y el juego en juego/… por trozos.
    if let (Some(m), true) = (j.modulo.clone(), j.motor == crate::kirikiri::MOTOR || j.motor == crate::alicesoft::MOTOR) {
        let alice = j.motor == crate::alicesoft::MOTOR;
        if rel == "__rex/kirikiri.json" {
            return respuesta(StatusCode::OK, tipo("x.json"), crate::kirikiri::datos(&j.web).to_string().into_bytes());
        }
        if rel == "__rex/alicesoft.json" {
            return respuesta(StatusCode::OK, tipo("x.json"), crate::alicesoft::datos(&j.web).to_string().into_bytes());
        }
        if let Some(t) = if alice { crate::alicesoft::propio(rel) } else { crate::kirikiri::propio(rel) } {
            let t = if rel == "index.html" { inyectar(t, &j.id, &j.motor) } else { t.into() };
            return respuesta(StatusCode::OK, tipo(rel), t.into_bytes());
        }
        let p = match rel.strip_prefix("juego/") {
            Some(r) => j.buscar(r),
            None => Some(m.join(rel)).filter(|p| p.is_file()),
        };
        let Some(p) = p else { return respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]) };
        drop(g);
        return match req.uri().query().and_then(|q| q.strip_prefix("r=")) {
            Some(r) => match crate::kirikiri::trozo(&p, r) {
                Some(v) => respuesta(StatusCode::OK, "application/octet-stream", v),
                None => respuesta(StatusCode::RANGE_NOT_SATISFIABLE, "text/plain", vec![]),
            },
            None => servir_archivo(&p, rel, req),
        };
    }
    // RPG Maker 2000/2003: el reproductor EasyRPG en la raíz y el juego en games/default/.
    if let (Some(m), Some(x)) = (j.modulo.clone(), j.xp.as_ref()) {
        match rel {
            "juego.mkxpz" => {
                let p = x.paquete.clone();
                drop(g);
                return servir_archivo(&p, rel, req);
            }
            "rtp.mkxpz" => {
                let Some(p) = x.archivo_rtp.clone() else { return respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]) };
                drop(g);
                return servir_archivo(&p, rel, req);
            }
            "__rex/xp.json" => {
                let mb = fs::metadata(&x.paquete).map(|m| m.len() / 1_048_576).unwrap_or(0);
                let v = serde_json::json!({"id": j.id, "motor": j.motor, "rtp": x.rtp, "rtp_listo": x.archivo_rtp.is_some(), "mb": mb});
                return respuesta(StatusCode::OK, tipo("x.json"), v.to_string().into_bytes());
            }
            _ => {}
        }
        let p = m.join(rel);
        if !p.is_file() {
            return respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]);
        }
        if rel == "index.html" {
            // La página va dentro de REX (no la del módulo ya bajado): así se arregla sin bajar 45 MB otra vez.
            let html = include_str!("../../../modulos/mkxpz/index.html");
            return respuesta(StatusCode::OK, tipo(rel), inyectar(html, &j.id, &j.motor).into_bytes());
        }
        drop(g);
        return servir_archivo(&p, rel, req);
    }
    if let Some(m) = j.modulo.clone() {
        let propia = format!("games/{}/", j.id);
        if let Some(sub) = rel.strip_prefix("games/default/").or_else(|| rel.strip_prefix(propia.as_str())) {
            if sub == "index.json" {
                let v = crate::easyrpg::indice(&j.web);
                return respuesta(StatusCode::OK, tipo(sub), v.to_string().into_bytes());
            }
            let Some(p) = j.buscar(sub) else { return respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]) };
            drop(g);
            return servir_archivo(&p, sub, req);
        }
        let p = m.join(rel);
        if !p.is_file() {
            return respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]);
        }
        if rel == "index.html" {
            let html = fs::read_to_string(&p).unwrap_or_default();
            return respuesta(StatusCode::OK, tipo(rel), inyectar(&html, &j.id, &j.motor).into_bytes());
        }
        drop(g);
        return servir_archivo(&p, rel, req);
    }
    // RPG Maker MV en el teléfono pide .m4a (Utils.isMobileDevice) y muchos juegos de PC solo traen
    // .ogg: el juego se paraba al inicio con «Failed to load: audio/…m4a». Se sirve el otro formato.
    let otro = otro_audio(rel);
    let (p, rel) = match j.buscar(rel) {
        Some(p) => (p, rel),
        None => match otro.as_deref().and_then(|o| j.buscar(o).map(|p| (p, o))) {
            Some(x) => x,
            None => return respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]),
        },
    };
    if rel.eq_ignore_ascii_case("index.html") {
        let html = fs::read_to_string(&p).unwrap_or_default();
        return respuesta(StatusCode::OK, tipo(rel), inyectar(&html, &j.id, &j.motor).into_bytes());
    }
    drop(g);
    servir_archivo(&p, rel, req)
}

/// El mismo audio en el otro formato de RPG Maker MV (m4a ↔ ogg, también cifrados).
fn otro_audio(rel: &str) -> Option<String> {
    let (base, ext) = rel.rsplit_once('.')?;
    let o = match ext.to_ascii_lowercase().as_str() {
        "m4a" => "ogg",
        "ogg" => "m4a",
        "rpgmvm" => "rpgmvo",
        "rpgmvo" => "rpgmvm",
        _ => return None,
    };
    Some(format!("{base}.{o}"))
}

/// Archivo con soporte de "Range" (los videos y algunos audios lo piden).
fn servir_archivo(p: &Path, rel: &str, req: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let Ok(m) = fs::metadata(p) else { return respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]) };
    servir_fuente(&crate::renpy::Fuente { archivo: p.to_path_buf(), desde: 0, largo: m.len(), prefijo: vec![] }, rel, req, false)
}

/// `sin_guardar`: el navegador no se queda copia (imágenes de Ren'Py: ya las guarda el motor).
fn servir_fuente(f: &crate::renpy::Fuente, rel: &str, req: &Request<Vec<u8>>, sin_guardar: bool) -> Response<Vec<u8>> {
    let largo = f.tam();
    let rango = req
        .headers()
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("bytes="))
        .and_then(|v| {
            let (a, b) = v.split_once('-')?;
            let ini: u64 = a.parse().ok()?;
            let fin: u64 = if b.is_empty() { (ini + 2 * 1024 * 1024).min(largo).checked_sub(1)? } else { b.parse::<u64>().ok()?.min(largo.checked_sub(1)?) };
            (ini <= fin && fin < largo).then_some((ini, fin))
        });
    let mut b = Response::builder()
        .header(header::CONTENT_TYPE, tipo(rel))
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CACHE_CONTROL, if sin_guardar { "no-store" } else if tipo(rel).starts_with("text/") || tipo(rel).starts_with("application/json") { "no-cache" } else { "max-age=3600" });
    let cuerpo = match rango {
        // «¿Está este archivo?» (existsSync del shim): sin leerlo, que puede ser un video entero.
        _ if req.method() == tauri::http::Method::HEAD => vec![],
        Some((ini, fin)) => {
            let Ok(v) = f.leer(ini, fin - ini + 1) else { return respuesta(StatusCode::RANGE_NOT_SATISFIABLE, "text/plain", vec![]) };
            b = b.status(StatusCode::PARTIAL_CONTENT).header(header::CONTENT_RANGE, format!("bytes {ini}-{fin}/{largo}"));
            v
        }
        None => {
            let Ok(v) = f.leer(0, largo) else { return respuesta(StatusCode::NOT_FOUND, "text/plain", vec![]) };
            v
        }
    };
    b.body(cuerpo).unwrap()
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Some(v) = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn borrar_guarda_las_partidas_y_agregar_las_devuelve() {
        let raiz = std::env::temp_dir().join(format!("rex_borrar_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        let dir = raiz.join("juegos");
        let juego = |id: &str, nombre: &str, titulo: &str| {
            let web = dir.join(id);
            fs::create_dir_all(web.join("data")).unwrap();
            fs::write(web.join("data/System.json"), format!(r#"{{"variables":[{}]}}"#, vec!["0"; titulo.len()].join(","))).unwrap();
            JuegoLocal { id: id.into(), nombre: nombre.into(), motor: "rpgmaker-mv".into(), carpeta: web.to_string_lossy().into(), web: web.to_string_lossy().into(), ..Default::default() }
        };
        let poner = |j: &JuegoLocal, r: &str, t: &str| {
            fs::create_dir_all(Path::new(&j.web).join("save")).unwrap();
            fs::write(Path::new(&j.web).join(r), t).unwrap();
        };
        let a = juego("a", "Mi Juego", "X");
        assert_eq!(apartar(&dir, &a), Ok(0));
        poner(&a, "save/file1.rpgsave", "uno");
        poner(&a, "save/global.rpgsave", "indice");
        assert_eq!(apartar(&dir, &a), Ok(1));
        // Otro juego no las recibe; el mismo, aunque lo hayan renombrado antes, sí.
        assert_eq!(devolver(&dir, &juego("b", "Otro", "Y")), Ok(0));
        // Uno que ya tiene partidas no se toca.
        let c = juego("c", "Mi Juego", "X");
        poner(&c, "save/file2.rpgsave", "mia");
        assert_eq!(devolver(&dir, &c), Ok(0));
        let d = juego("d", "Mi juego", "X");
        assert_eq!(devolver(&dir, &d), Ok(1));
        assert_eq!(fs::read_to_string(Path::new(&d.web).join("save/file1.rpgsave")).unwrap(), "uno");
        assert_eq!(fs::read_to_string(Path::new(&d.web).join("save/global.rpgsave")).unwrap(), "indice");
        assert!(!apartadas(&dir, &d).exists());
        // «Game»: solo si de verdad es el mismo juego.
        let g = juego("g", "Game", "Uno");
        poner(&g, "save/file1.rpgsave", "g");
        assert_eq!(apartar(&dir, &g), Ok(1));
        assert_eq!(devolver(&dir, &juego("h", "Game", "Cuatro")), Ok(0));
        let otro = juego("j", "Game", "Cuatro");
        poner(&otro, "save/file1.rpgsave", "otro");
        assert_eq!(apartar(&dir, &otro), Ok(1));
        let i = juego("i", "Game", "Uno");
        assert_eq!(devolver(&dir, &i), Ok(1));
        assert_eq!(fs::read_to_string(Path::new(&i.web).join("save/file1.rpgsave")).unwrap(), "g");
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn el_menu_del_pc_encaja_en_el_celular() {
        for (a, _) in MENU_MOVIL {
            assert_eq!(MENU.matches(a).count(), 1, "cambió en REX_Menu.js: {a}");
        }
        let m = menu_movil();
        assert!(m.contains("window.REXMenu = ") && !m.contains("F7</b>"));
        if let Some(p) = std::env::var_os("REX_MENU_SALIDA") {
            fs::write(p, m).unwrap(); // para probarlo en un navegador
        }
    }

    #[test]
    fn preguntar_si_esta_no_lee_el_archivo() {
        let p = std::env::temp_dir().join(format!("rex_head_{}.webm", std::process::id()));
        fs::write(&p, vec![7u8; 5000]).unwrap();
        let pedir = |m: &str| servir_archivo(&p, "movies/a.webm", &Request::builder().method(m).uri("http://x/a").body(vec![]).unwrap());
        let (h, g) = (pedir("HEAD"), pedir("GET"));
        let _ = fs::remove_file(&p);
        assert_eq!((h.status(), h.body().len(), g.body().len()), (StatusCode::OK, 0, 5000));
    }

    #[test]
    fn renombrar_y_volver() {
        let mut j = JuegoLocal { id: "a".into(), nombre: "Orig".into(), motor: "html".into(), carpeta: String::new(), web: String::new(), bytes: 0, agregado: 0, ultima_vez: None, nombre_original: None, portada: None, fondo: None, pc: None, unity: None, no_unir: false };
        renombrar(&mut j, "  Mi juego\n ").unwrap();
        assert_eq!((j.nombre.as_str(), j.nombre_original.as_deref()), ("Mi juego", Some("Orig")));
        renombrar(&mut j, "Otro").unwrap();
        assert_eq!(j.nombre_original.as_deref(), Some("Orig"));
        renombrar(&mut j, "").unwrap();
        assert_eq!((j.nombre.as_str(), j.nombre_original), ("Orig", None));
        // Un .json viejo (sin los campos nuevos) se sigue leyendo.
        let v: JuegoLocal = serde_json::from_str(r#"{"id":"b","nombre":"x","motor":"html","carpeta":"","web":"","bytes":0,"agregado":0}"#).unwrap();
        assert!(v.portada.is_none());
    }

    #[test]
    fn salta_archivos_de_windows() {
        assert!(sobra(Path::new("Game.exe")));
        assert!(sobra(Path::new("nw.dll")));
        assert!(sobra(Path::new("locales/es.pak")));
        assert!(sobra(Path::new("icudtl.dat")));
        assert!(!sobra(Path::new("www/data/System.json")));
        assert!(!sobra(Path::new("www/js/libs/pixi.js")));
        assert!(!sobra(Path::new("img/pictures/locales.png")));
    }

    #[test]
    fn inyecta_en_index() {
        let h = inyectar("<html><head><title>x</title></head><body><script src=\"js/main.js\"></script></body></html>", "abc", "rpgmaker-mz");
        let shim = h.find("shim.js").unwrap();
        let main = h.find("main.js").unwrap();
        assert!(shim < main);
        // Ya no se meten scripts después de main.js: van dentro de shim.js.
        assert!(!h.contains("fin.js") && !h.contains("menu.js"));
    }

    #[test]
    fn importa_un_zip_de_pc() {
        use std::io::Write;
        let raiz = std::env::temp_dir().join(format!("rex_importar_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(&raiz).unwrap();
        let zp = raiz.join("Mi Juego.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&zp).unwrap());
        let op = zip::write::SimpleFileOptions::default();
        for (n, d) in [
            ("Mi Juego/Game.exe", "MZ"),
            ("Mi Juego/nw.dll", "x"),
            ("Mi Juego/locales/es.pak", "x"),
            ("Mi Juego/package.json", r#"{"window":{"title":"Paquete"}}"#),
            ("Mi Juego/www/index.html", "<html><head></head><body></body></html>"),
            ("Mi Juego/www/js/rpg_core.js", "//"),
            ("Mi Juego/www/data/System.json", r#"{"gameTitle":"La Torre"}"#),
            ("Mi Juego/www/img/faces/Actor1.png", "png"),
            ("../malo.txt", "fuera"),
        ] {
            z.start_file(n, op).unwrap();
            z.write_all(d.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let dir = raiz.join("juegos");
        fs::create_dir_all(&dir).unwrap();
        let j = descomprimir(&dir, fs::File::open(&zp).unwrap(), zp.to_str().unwrap(), |_| {}).unwrap();
        assert_eq!(j.nombre, "La Torre");
        assert_eq!(j.motor, "rpgmaker-mv");
        let c = Path::new(&j.carpeta);
        assert!(c.join("www/index.html").is_file());
        assert!(!c.join("Game.exe").exists() && !c.join("nw.dll").exists() && !c.join("locales").exists());
        assert!(!raiz.join("malo.txt").exists());
        // El visor encuentra "actor1.png" aunque se pida con otras mayúsculas.
        let mut s = JuegoServido::nuevo(&j);
        assert!(s.buscar("img/faces/actor1.PNG").is_some());
        assert!(s.buscar("img/faces/nada.png").is_none());
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn unity_completo_en_la_carpeta_publica() {
        let raiz = std::env::temp_dir().join(format!("rex_unity_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        let (dir, publica, zp) = (raiz.join("juegos"), raiz.join("Download/REX"), raiz.join("123.zip"));
        fs::create_dir_all(&dir).unwrap();
        fs::write(&zp, zip_con(&[("P/Game.exe", b"MZ"), ("P/UnityPlayer.dll", b"x"), ("P/Game_Data/globalgamemanagers", b"x"), ("P/Game_Data/Managed/a.dll", b"x"), ("../malo.txt", b"x")])).unwrap();
        let probar = |p: Option<&Path>, si| descomprimir_en(&dir, p, si, fs::File::open(&zp).unwrap(), "123.zip", None, |_| {});
        assert!(probar(None, true).unwrap_err().contains("Unity"));
        assert!(probar(Some(&publica), false).unwrap_err().starts_with("ES_UNITY:{"));
        assert!(!publica.exists());
        let j = probar(Some(&publica), true).unwrap();
        assert_eq!((j.motor.as_str(), j.nombre.as_str()), ("unity", "Game"));
        let c = publica.join("Game");
        assert_eq!(Path::new(&j.carpeta), c);
        assert!(c.join("Game.exe").is_file() && c.join("UnityPlayer.dll").is_file() && c.join("Game_Data/Managed/a.dll").is_file());
        assert!(!raiz.join("Download/malo.txt").exists() && !publica.join("malo.txt").exists());
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn importa_un_exe_con_el_juego_pegado() {
        use std::io::Write;
        let raiz = std::env::temp_dir().join(format!("rex_exe_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(raiz.join("juegos")).unwrap();
        // Como NW.js: el .exe y luego el zip del juego (copy /b nw.exe+app.nw juego.exe).
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let op = zip::write::SimpleFileOptions::default();
        for (n, d) in [("index.html", "<html><body><script src=js/rpg_core.js></script></body></html>"), ("js/rpg_core.js", "//"), ("package.json", "{\"name\":\"Pegado\"}")] {
            z.start_file(n, op).unwrap();
            z.write_all(d.as_bytes()).unwrap();
        }
        let datos = z.finish().unwrap().into_inner();
        let ep = raiz.join("Pegado.exe");
        let mut f = fs::File::create(&ep).unwrap();
        f.write_all(b"MZ").unwrap();
        f.write_all(&vec![7u8; 50_000]).unwrap();
        f.write_all(&datos).unwrap();
        drop(f);
        let j = descomprimir(&raiz.join("juegos"), fs::File::open(&ep).unwrap(), ep.to_str().unwrap(), |_| {}).unwrap();
        assert!(Path::new(&j.carpeta).join("index.html").is_file());
        // Un .exe sin juego adentro da un mensaje claro.
        let solo = raiz.join("Game.exe");
        fs::write(&solo, b"MZ\x90\x00 nada").unwrap();
        let e = descomprimir(&raiz.join("juegos"), fs::File::open(&solo).unwrap(), solo.to_str().unwrap(), |_| {}).unwrap_err();
        assert!(e.contains("lanzador"), "{e}");
        let _ = fs::remove_dir_all(&raiz);
    }

    fn zip_con(archivos: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (n, d) in archivos {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(d).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    #[test]
    fn renpy_package_nw_e_index_con_mayusculas() {
        let raiz = std::env::temp_dir().join(format!("rex_v036_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(&raiz).unwrap();
        let abrir = |nombre: &str, bytes: Vec<u8>| {
            let zp = raiz.join(nombre);
            fs::write(&zp, bytes).unwrap();
            descomprimir(&raiz, fs::File::open(&zp).unwrap(), zp.to_str().unwrap(), |_| {})
        };
        // Ren'Py: ahora se importa (corre con Ren'Py Web); lib/ con Python de Windows no se copia.
        let j = abrir("vn.zip", zip_con(&[("VN/VN.exe", b"MZ"), ("VN/renpy/main.py", b"#"), ("VN/game/script.rpyc", b"x"), ("VN/lib/py3-windows-x86_64/python.exe", b"MZ")])).unwrap();
        assert_eq!(j.motor, "renpy");
        assert!(Path::new(&j.carpeta).join("game/script.rpyc").is_file());
        assert!(!Path::new(&j.carpeta).join("lib").exists());
        // Solo los .rpa (sin renpy/): también se reconoce.
        let j = abrir("vn2.zip", zip_con(&[("X/game/archive.rpa", b"RPA-3.0 ")])).unwrap();
        assert_eq!(j.motor, "renpy");
        let e = abrir("wolf.zip", zip_con(&[("W/Data.wolf", b"x")])).unwrap_err();
        assert!(e.contains("Wolf"), "{e}");
        // NW.js con el juego dentro de package.nw.
        let nw = zip_con(&[("index.html", b"<html><head></head><body></body></html>"), ("js/rmmz_core.js", b"//"), ("data/System.json", br#"{"gameTitle":"Dentro"}"#)]);
        let j = abrir("nw.zip", zip_con(&[("J/nw.exe", b"MZ"), ("J/package.nw", &nw)])).unwrap();
        assert_eq!((j.motor.as_str(), j.nombre.as_str()), ("rpgmaker-mz", "Dentro"));
        // «Index.html» con mayúscula se guarda como index.html.
        let j = abrir("h.zip", zip_con(&[("H/Index.html", b"<html></html>")])).unwrap();
        assert!(Path::new(&j.carpeta).join("index.html").is_file());
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn decodifica_rutas() {
        assert_eq!(percent_decode("/a/img%20b/%C3%B1.png"), "/a/img b/ñ.png");
        // Antes: panic al cortar «é» por la mitad.
        assert_eq!(percent_decode("/a/%é.png"), "/a/%é.png");
    }

    #[test]
    fn inyecta_sin_romper_doctype_ni_head_con_atributos() {
        let h = inyectar("<!DOCTYPE html><html lang=\"ja\"><head lang=\"ja\"><title>İİ</title></head><body></body></html>", "abc", "html");
        assert!(h.starts_with("<!DOCTYPE html><html lang=\"ja\"><head lang=\"ja\"><script src=\"/abc/__rex/shim.js\">"));
        let h = inyectar("<!doctype html><header></header>", "abc", "html");
        assert!(h.starts_with("<!doctype html><script"));
    }

    #[test]
    fn renpy_sirve_motor_game_zip_y_archivos_a_pedido() {
        let d = std::env::temp_dir().join(format!("rex_renpy_srv_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let (m, w) = (d.join("modulo"), d.join("juego"));
        fs::create_dir_all(&m).unwrap();
        fs::create_dir_all(w.join("game/images")).unwrap();
        fs::create_dir_all(w.join(crate::renpy::CARPETA)).unwrap();
        fs::write(m.join("index.html"), "<html><head></head><script>if (navigator.serviceWorker) {}</script></html>").unwrap();
        fs::write(m.join("renpy.wasm"), b"\0asm").unwrap();
        fs::write(crate::renpy::game_zip(&w), b"PK").unwrap();
        fs::write(w.join("game/images/Fondo 1.png"), b"png").unwrap();
        let j = JuegoLocal { id: "r".into(), nombre: "r".into(), motor: "renpy".into(), carpeta: w.to_string_lossy().into(), web: w.to_string_lossy().into(), bytes: 0, agregado: 0, ultima_vez: None, nombre_original: None, portada: None, fondo: None, pc: None, unity: None, no_unir: false };
        let a = Abierto::con_modulo(&j, m);
        let pedir = |u: &str| atender(&a, &Request::builder().uri(u).body(vec![]).unwrap());
        let h = String::from_utf8(pedir("http://rexjuego.localhost/r/index.html").into_body()).unwrap();
        assert!(h.contains("__rex/shim.js") && h.contains("if (false)"), "{h}");
        assert_eq!(pedir("http://rexjuego.localhost/r/renpy.wasm").into_body(), b"\0asm");
        assert_eq!(pedir("http://rexjuego.localhost/r/game.zip").into_body(), b"PK");
        assert_eq!(pedir("http://rexjuego.localhost/r/game/images/fondo%201.png").into_body(), b"png");
        assert_eq!(pedir("http://rexjuego.localhost/r/game/nada.png").status(), StatusCode::NOT_FOUND);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn easyrpg_partidas_por_juego() {
        let h = inyectar("<html><head></head></html>", "f00", "rpgmaker-2k");
        assert!(h.contains("?game=f00"));
        assert!(h.find("shim.js").unwrap() < h.find("?game=").unwrap());
        assert!(!inyectar("<html><head></head></html>", "f00", "rpgmaker-mv").contains("?game="));
    }

    #[test]
    fn kirikiri_no_es_tyrano() {
        let d = std::env::temp_dir().join(format!("rex_kag_{}", ahora()));
        fs::create_dir_all(d.join("data/system")).unwrap();
        fs::write(d.join("data/system/Config.tjs"), "").unwrap();
        assert!(detectar(&d).map(|r| r.0 != "tyrano").unwrap_or(true));
        fs::write(d.join("data/startup.tjs"), "").unwrap();
        assert_eq!(detectar(&d).unwrap().0, "kirikiri");
        fs::write(d.join("index.html"), "").unwrap();
        assert_eq!(detectar(&d).unwrap().0, "tyrano");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn mv_sin_m4a_usa_ogg() {
        // RPG Maker MV en el teléfono pide .m4a; el juego de PC solo trae .ogg (antes: «Failed to load»).
        let d = std::env::temp_dir().join(format!("rex_m4a_{}", ahora()));
        fs::create_dir_all(d.join("audio/bgm")).unwrap();
        fs::write(d.join("audio/bgm/Field1.ogg"), b"OggS").unwrap();
        let j = JuegoLocal { id: "m".into(), nombre: "m".into(), motor: "rpgmaker-mv".into(), carpeta: d.to_string_lossy().into(), web: d.to_string_lossy().into(), bytes: 0, agregado: 0, ultima_vez: None, nombre_original: None, portada: None, fondo: None, pc: None, unity: None, no_unir: false };
        let e = Abierto::con(&j);
        let pedir = |u: &str| atender(&e, &tauri::http::Request::builder().uri(u).body(Vec::new()).unwrap());
        let r = pedir("http://x/m/audio/bgm/Field1.m4a");
        assert_eq!((r.status(), r.body().as_slice()), (StatusCode::OK, b"OggS".as_slice()));
        assert_eq!(pedir("http://x/m/audio/bgm/Nada.m4a").status(), StatusCode::NOT_FOUND);
        let _ = fs::remove_dir_all(&d);
    }
}
