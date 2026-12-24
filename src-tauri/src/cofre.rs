//! Cofre de partidas: copias muy comprimidas de las partidas de cada juego, en la carpeta de datos
//! de REX. Si alguien borra un juego sin querer, al volver a instalarlo REX se las devuelve.
//! - Solo funciona si el usuario dijo que sí (config.json); se apaga o se borra cuando quiera.
//! - Cada archivo distinto se guarda una sola vez (xz), así tener varias copias casi no ocupa.
//! - Nunca se guarda una copia vacía: si el juego o sus partidas ya no están, queda la última buena.
//!
//! Orden al guardar: primero los archivos, luego el índice y al final se borra lo que sobra. Si REX
//! se cierra a la mitad, el índice anterior sigue entero.
//! Firmado: CAZU

use crate::biblioteca;
use crate::cheats::{copia, juego_abierto, unity};
use crate::intercambio::{ms, poner_fecha};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

/// Las últimas copias, más la última de cada uno de los últimos días jugados, más las protegidas.
const RECIENTES: usize = 3;
const DIAS: usize = 5;
const PROTEGIDAS: usize = 5;
/// Más que esto en partidas de un solo juego no se guarda solo (se avisa en la lista).
const MAX_JUEGO: u64 = 300 << 20;
/// Nombre con el que viaja lo que Unity guarda en el registro de Windows.
const REGISTRO: &str = "registro";

/// Una sola acción a la vez sobre el cofre.
static CANDADO: Mutex<()> = Mutex::new(());

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Guardado {
    /// «juego/save/file1.rpgsave», «LOCALAPPDATA/…», «APPDATA/…», «USERPROFILE/…» o la ruta entera.
    sitio: String,
    huella: String,
    bytes: u64,
    fecha: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Copia {
    pub id: u64,
    /// true = las partidas del juego cambiaron de golpe después (reinstalado, borradas): no se bota.
    #[serde(default)]
    pub protegida: bool,
    archivos: Vec<Guardado>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
struct Indice {
    nombre: String,
    carpeta: String,
    #[serde(default)]
    exe: Option<String>,
    #[serde(default)]
    motor: Option<String>,
    /// Cuándo se creó la carpeta del juego: si cambia, es una instalación nueva.
    #[serde(default)]
    nacida: u64,
    #[serde(default)]
    aviso: Option<String>,
    /// De la más nueva a la más vieja.
    copias: Vec<Copia>,
}

/// Lo que hace falta saber del juego.
struct Juego<'a> {
    nombre: &'a str,
    carpeta: &'a str,
    exe: Option<&'a str>,
    motor: Option<&'a str>,
}

impl<'a> From<&'a biblioteca::Juego> for Juego<'a> {
    fn from(j: &'a biblioteca::Juego) -> Self {
        Juego { nombre: &j.nombre, carpeta: &j.carpeta, exe: j.exe.as_deref(), motor: j.motor.as_deref() }
    }
}

// ───────── archivos del cofre ─────────

fn huella(b: &[u8]) -> String {
    crate::actualizador::sha256_hex(b)
}

fn clave(carpeta: &str) -> String {
    huella(carpeta.trim_end_matches(['/', '\\']).to_lowercase().as_bytes())[..24].to_string()
}

/// La clave llega de la interfaz: solo letras y números, para no salir de la carpeta del cofre.
fn dir_de(raiz: &Path, clave: &str) -> Result<PathBuf, String> {
    if clave.len() != 24 || !clave.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Esa copia no existe".into());
    }
    Ok(raiz.join(clave))
}

/// None = no hay nada guardado. Un índice que no se puede leer es un error: nunca se pisa.
fn leer(dir: &Path) -> Result<Option<Indice>, String> {
    match fs::read(dir.join("indice.json")) {
        Ok(b) => serde_json::from_slice(&b).map(Some).map_err(|e| format!("La lista de copias está dañada: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("No pude leer las copias guardadas: {e}")),
    }
}

fn escribir_archivo(p: &Path, b: &[u8]) -> Result<(), String> {
    let mut tmp = p.as_os_str().to_owned();
    tmp.push(".rextmp");
    let tmp = PathBuf::from(tmp);
    let r = (|| {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(b)?;
        f.sync_all()?;
        drop(f);
        fs::rename(&tmp, p)
    })();
    r.map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("No pude escribir «{}»: {e}", p.display())
    })
}

fn escribir(dir: &Path, i: &Indice) -> Result<(), String> {
    escribir_archivo(&dir.join("indice.json"), &serde_json::to_vec(i).map_err(|e| e.to_string())?)
}

fn comprimir(b: &[u8]) -> Result<Vec<u8>, String> {
    let mut o = lzma_rust2::XzOptions::with_preset(9);
    // Un diccionario más grande que el archivo solo gastaría RAM.
    o.lzma_options.dict_size = (b.len() as u32).clamp(64 << 10, 16 << 20);
    let mut w = lzma_rust2::XzWriter::new(Vec::new(), o).map_err(|e| e.to_string())?;
    w.write_all(b).map_err(|e| e.to_string())?;
    w.finish().map_err(|e| e.to_string())
}

fn sacar(dir: &Path, g: &Guardado) -> Result<Vec<u8>, String> {
    let mal = || "Esta copia está dañada. No cambié nada.".to_string();
    let f = fs::File::open(dir.join(format!("{}.xz", g.huella))).map_err(|_| mal())?;
    let mut v = Vec::new();
    lzma_rust2::XzReader::new(std::io::BufReader::new(f), false).take(g.bytes + 1).read_to_end(&mut v).map_err(|_| mal())?;
    if huella(&v) != g.huella {
        return Err(mal());
    }
    Ok(v)
}

// ───────── dónde va cada partida ─────────

fn bases() -> Vec<(&'static str, PathBuf)> {
    ["LOCALAPPDATA", "APPDATA", "USERPROFILE", "HOME"]
        .iter()
        .filter_map(|n| Some((*n, PathBuf::from(std::env::var_os(n)?))))
        .filter(|(_, p)| p.is_absolute())
        .collect()
}

/// Ruta de una partida sin depender de dónde esté instalado el juego ni del usuario de Windows.
fn a_sitio(carpeta: &Path, p: &Path) -> String {
    let rel = |etq: &str, base: &Path| p.strip_prefix(base).ok().map(|r| format!("{etq}/{}", r.to_string_lossy().replace('\\', "/")));
    rel("juego", carpeta).or_else(|| bases().iter().find_map(|(n, b)| rel(n, b))).unwrap_or_else(|| p.display().to_string())
}

fn de_sitio(carpeta: &Path, sitio: &str) -> Result<PathBuf, String> {
    let bs = bases();
    let (etq, rel) = sitio.split_once('/').unwrap_or((sitio, ""));
    let base = if etq == "juego" { Some(carpeta) } else { bs.iter().find(|b| b.0 == etq).map(|b| b.1.as_path()) };
    let Some(base) = base else {
        let p = PathBuf::from(sitio);
        return if p.is_absolute() { Ok(p) } else { Err(format!("No sé dónde va «{sitio}» en este equipo")) };
    };
    if rel.is_empty() || !Path::new(rel).components().all(|c| matches!(c, Component::Normal(_))) {
        return Err(format!("No sé dónde va «{sitio}»"));
    }
    Ok(base.join(rel))
}

// ───────── guardar ─────────

fn nacida(carpeta: &Path) -> u64 {
    fs::metadata(carpeta).and_then(|m| m.created()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}

/// Las partidas que hay ahora: (sitio, ruta, tamaño, fecha) y lo del registro.
type Ahora = (Vec<(String, PathBuf, u64, u64)>, Vec<u8>);

fn ahora(carpeta: &str) -> Ahora {
    let c = Path::new(carpeta);
    let (rutas, unity) = copia::buscar(carpeta);
    let mut v: Vec<_> = rutas
        .into_iter()
        .filter_map(|p| p.metadata().ok().map(|m| (a_sitio(c, &p), p, m.len(), ms(&m))))
        .collect();
    v.sort();
    let r = unity.as_ref().map(unity::sacar_prefs).unwrap_or_default();
    (v, if r.is_empty() { Vec::new() } else { serde_json::to_vec(&r).unwrap_or_default() })
}

/// Qué copias se quedan: las últimas, la última de cada día jugado y las protegidas.
fn podar(copias: &mut Vec<Copia>) {
    let (mut n, mut protegidas, mut dias) = (0, 0, Vec::new());
    copias.retain(|c| {
        n += 1;
        let dia = c.id / 86_400_000;
        let dia_nuevo = !dias.contains(&dia);
        if dia_nuevo {
            dias.push(dia);
        }
        protegidas += c.protegida as usize;
        n <= RECIENTES || (dia_nuevo && dias.len() <= DIAS) || (c.protegida && protegidas <= PROTEGIDAS)
    });
}

/// Borra los archivos que ya no usa ninguna copia.
fn barrer(dir: &Path, i: &Indice) {
    let usados: HashSet<String> = i.copias.iter().flat_map(|c| &c.archivos).map(|g| format!("{}.xz", g.huella)).collect();
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if n != "indice.json" && !usados.contains(&n) {
            let _ = fs::remove_file(e.path());
        }
    }
}

/// Guarda una copia si algo cambió desde la última. false = no había nada nuevo.
fn guardar(raiz: &Path, j: &Juego, proteger: bool, abierto: &dyn Fn(&Path) -> bool) -> Result<bool, String> {
    let carpeta = Path::new(j.carpeta);
    if !carpeta.is_dir() {
        return Ok(false);
    }
    let (partidas, registro) = ahora(j.carpeta);
    if partidas.is_empty() && registro.is_empty() {
        return Ok(false);
    }
    let dir = dir_de(raiz, &clave(j.carpeta))?;
    let mut i = leer(&dir)?.unwrap_or_default();
    let h_registro = huella(&registro);
    let igual = i.copias.first().is_some_and(|c| {
        c.archivos.len() == partidas.len() + !registro.is_empty() as usize
            && partidas.iter().all(|(s, _, b, f)| c.archivos.iter().any(|g| g.sitio == *s && g.bytes == *b && g.fecha == *f))
            && (registro.is_empty() || c.archivos.iter().any(|g| g.sitio == REGISTRO && g.huella == h_registro))
    });
    if igual {
        if proteger && !i.copias[0].protegida {
            i.copias[0].protegida = true;
            escribir(&dir, &i)?;
        }
        return Ok(false);
    }
    // Con el juego abierto una partida puede estar a medio escribir: se guarda cuando se cierre.
    if abierto(carpeta) {
        return Ok(false);
    }
    fs::create_dir_all(&dir).map_err(|e| format!("No pude crear el cofre: {e}"))?;
    i.nombre = j.nombre.into();
    i.carpeta = j.carpeta.into();
    i.exe = j.exe.map(Into::into);
    i.motor = j.motor.map(Into::into);
    let total: u64 = partidas.iter().map(|p| p.2).sum();
    if total > MAX_JUEGO {
        if proteger {
            return Err("Las partidas que tienes ahora son demasiado grandes para guardarlas antes. No cambié nada.".into());
        }
        i.aviso = Some(format!("Sus partidas pesan {} MB: son demasiado grandes para guardarlas aquí.", total >> 20));
        escribir(&dir, &i)?;
        return Ok(false);
    }
    i.aviso = None;
    let mut archivos = Vec::with_capacity(partidas.len() + 1);
    let mut meter = |sitio: String, datos: &[u8], fecha: u64| -> Result<(), String> {
        let g = Guardado { sitio, huella: huella(datos), bytes: datos.len() as u64, fecha };
        let p = dir.join(format!("{}.xz", g.huella));
        if !p.is_file() {
            escribir_archivo(&p, &comprimir(datos)?)?;
        }
        archivos.push(g);
        Ok(())
    };
    for (sitio, ruta, _, fecha) in partidas {
        let datos = fs::read(&ruta).map_err(|e| format!("No pude leer «{}»: {e}", ruta.display()))?;
        meter(sitio, &datos, fecha)?;
    }
    if !registro.is_empty() {
        meter(REGISTRO.into(), &registro, 0)?;
    }
    let nac = nacida(carpeta);
    if let Some(u) = i.copias.first_mut() {
        // Instalación nueva, o desapareció casi todo: la copia anterior puede ser el progreso bueno.
        let peso = |v: &[Guardado]| v.iter().map(|g| g.bytes).sum::<u64>();
        let faltan = u.archivos.iter().any(|v| !archivos.iter().any(|n| n.sitio == v.sitio));
        u.protegida |= (i.nacida != 0 && nac != i.nacida) || (faltan && peso(&archivos) * 2 < peso(&u.archivos));
    }
    i.nacida = nac;
    let id = i.copias.first().map_or(0, |c| c.id + 1).max(crate::herramientas::ahora_ms());
    i.copias.insert(0, Copia { id, protegida: proteger, archivos });
    podar(&mut i.copias);
    escribir(&dir, &i)?;
    barrer(&dir, &i);
    Ok(true)
}

// ───────── devolver ─────────

fn poner(dir: &Path, c: &Copia, carpeta: &str) -> Result<usize, String> {
    // Todo se saca y se comprueba en memoria antes de tocar el juego.
    let base = Path::new(carpeta);
    let mut listos = Vec::new();
    let mut registro = None;
    for g in &c.archivos {
        let datos = sacar(dir, g)?;
        if g.sitio == REGISTRO {
            registro = Some(serde_json::from_slice::<Vec<serde_json::Value>>(&datos).map_err(|e| e.to_string())?);
        } else {
            listos.push((de_sitio(base, &g.sitio)?, datos, g.fecha));
        }
    }
    for (p, datos, fecha) in &listos {
        if let Some(d) = p.parent() {
            fs::create_dir_all(d).map_err(|e| format!("No pude crear «{}»: {e}", d.display()))?;
        }
        escribir_archivo(p, datos)?;
        poner_fecha(p, *fecha); // muchos juegos ordenan las partidas por fecha
    }
    if let Some(r) = registro {
        let j = unity::detectar(base).ok_or("Puse los archivos, pero no reconozco el juego para poner lo que guarda en Windows")?;
        unity::poner_prefs(&j, &r)?;
    }
    Ok(listos.len())
}

fn devolver(raiz: &Path, clave_: &str, id: u64, j: &Juego) -> Result<usize, String> {
    let dir = dir_de(raiz, clave_)?;
    let c = leer(&dir)?.and_then(|i| i.copias.into_iter().find(|c| c.id == id)).ok_or("Esa copia ya no está")?;
    if !Path::new(j.carpeta).is_dir() {
        return Err("No encuentro la carpeta de ese juego. Instálalo y agrégalo a REX primero.".into());
    }
    // Lo que haya ahora se guarda y se protege, por si el usuario se arrepiente.
    guardar(raiz, j, true, &|_| false)?;
    let habia = ahora(j.carpeta);
    let aqui = dir_de(raiz, &clave(j.carpeta))?;
    let antes = if habia.0.is_empty() && habia.1.is_empty() { None } else { leer(&aqui)?.and_then(|i| i.copias.into_iter().next()) };
    poner(&dir, &c, j.carpeta).map_err(|e| match antes {
        Some(a) if poner(&aqui, &a, j.carpeta).is_ok() => format!("{e} Dejé tus partidas como estaban."),
        _ => e,
    })
}

// ───────── reconocer un juego que volvió ─────────

fn simple(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// «D:\juegos\Omori_v1.2» → «omori».
fn nombre_carpeta(c: &str) -> String {
    simple(&biblioteca::limpiar_nombre(c.trim_end_matches(['/', '\\']).rsplit(['/', '\\']).next().unwrap_or(c)))
}

fn exe_propio(e: Option<&str>) -> Option<String> {
    // Estos .exe los comparten miles de juegos: no dicen cuál es.
    const COMUNES: &[&str] = &["game", "nw", "rpgrt", "player", "start", "launcher", "play", "main", "tyrano", "electron", "krkr", "renpy"];
    let n = e?.rsplit(['/', '\\']).next()?;
    let n = simple(n.rsplit_once('.').map_or(n, |x| x.0));
    (n.chars().count() >= 3 && !COMUNES.contains(&n.as_str())).then_some(n)
}

fn es_el_mismo(i: &Indice, j: &Juego) -> bool {
    if clave(&i.carpeta) == clave(j.carpeta) {
        return true;
    }
    if i.motor.as_deref() != j.motor {
        return false;
    }
    let exe = exe_propio(i.exe.as_deref());
    if exe.is_some() && exe == exe_propio(j.exe) {
        return true;
    }
    let (a, b) = ([simple(&i.nombre), nombre_carpeta(&i.carpeta)], [simple(j.nombre), nombre_carpeta(j.carpeta)]);
    a.iter().any(|x| x.chars().count() >= 3 && b.contains(x))
}

fn todos(raiz: &Path) -> Vec<(String, Result<Indice, String>)> {
    fs::read_dir(raiz)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let k = e.file_name().to_string_lossy().into_owned();
            let i = leer(&dir_de(raiz, &k).ok()?).transpose()?;
            Some((k, i))
        })
        .collect()
}

/// Copia que se le puede ofrecer a un juego que está sin partidas: la más nueva que haya.
fn para(cofre: &[(String, Result<Indice, String>)], j: &Juego) -> Option<(String, Copia)> {
    let (k, c) = cofre
        .iter()
        .filter_map(|(k, i)| i.as_ref().ok().map(|i| (k, i)))
        .filter(|(_, i)| es_el_mismo(i, j))
        .filter_map(|(k, i)| Some((k, i.copias.first()?)))
        .max_by_key(|(_, c)| c.id)?;
    let (v, r) = Path::new(j.carpeta).is_dir().then(|| ahora(j.carpeta))?;
    (v.is_empty() && r.is_empty()).then(|| (k.clone(), c.clone()))
}

// ───────── lo que usa la interfaz ─────────

#[derive(Serialize, Deserialize, Default)]
struct Config {
    activo: bool,
}

#[derive(Serialize)]
pub struct VistaCopia {
    id: u64,
    protegida: bool,
    archivos: usize,
    bytes: u64,
}

#[derive(Serialize)]
pub struct VistaJuego {
    clave: String,
    nombre: String,
    carpeta: String,
    motor: Option<String>,
    /// La carpeta del juego ya no está.
    falta: bool,
    /// Lo que ocupa de verdad, comprimido.
    ocupa: u64,
    aviso: Option<String>,
    copias: Vec<VistaCopia>,
}

#[derive(Serialize)]
pub struct Vista {
    /// false = todavía no se le ha preguntado al usuario.
    preguntado: bool,
    activo: bool,
    ocupa: u64,
    juegos: Vec<VistaJuego>,
}

#[derive(Serialize)]
pub struct Oferta {
    clave: String,
    id: u64,
    archivos: usize,
    /// Id del juego en la biblioteca.
    juego: String,
    nombre: String,
}

fn raiz(app: &AppHandle) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?.join("cofre");
    fs::create_dir_all(&d).map_err(|e| format!("No pude crear el cofre: {e}"))?;
    Ok(d)
}

fn config(raiz: &Path) -> Option<Config> {
    serde_json::from_slice(&fs::read(raiz.join("config.json")).ok()?).ok()
}

fn activo(raiz: &Path) -> bool {
    config(raiz).is_some_and(|c| c.activo)
}

fn cerrado() -> std::sync::MutexGuard<'static, ()> {
    CANDADO.lock().unwrap_or_else(|e| e.into_inner())
}

fn biblioteca_de(app: &AppHandle) -> Result<Vec<biblioteca::Juego>, String> {
    let estado = app.state::<biblioteca::Estado>();
    let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
    biblioteca::leer(app)
}

/// Repasa la biblioteca y guarda lo que cambió. Devuelve (copias nuevas, juegos con problema).
fn repasar(app: &AppHandle, solo: Option<&str>) -> Result<(usize, Vec<String>), String> {
    let r = raiz(app)?;
    let (mut n, mut mal) = (0, Vec::new());
    for j in biblioteca_de(app)?.iter().filter(|j| solo.is_none_or(|id| id == j.id)) {
        // Juego por juego, para no hacer esperar a quien quiera apagarlo o borrarlo.
        let _c = cerrado();
        if !activo(&r) {
            break;
        }
        match guardar(&r, &j.into(), false, &juego_abierto) {
            Ok(nueva) => n += nueva as usize,
            Err(e) => {
                eprintln!("cofre: {}: {e}", j.nombre);
                mal.push(j.nombre.clone());
            }
        }
    }
    Ok((n, mal))
}

/// Mientras REX esté abierto, repasa cada media hora (también lo jugado sin abrirlo desde REX).
pub fn iniciar(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(90)); // que REX abra tranquilo
        loop {
            if !crate::acelerador::hay_juego_abierto() {
                let _ = repasar(&app, None);
            }
            std::thread::sleep(Duration::from_secs(30 * 60));
        }
    });
}

/// Al cerrarse un juego abierto desde REX.
pub fn al_cerrar(app: &AppHandle, id: &str) {
    let (app, id) = (app.clone(), id.to_string());
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(5)); // algunos terminan de escribir al salir
        let _ = repasar(&app, Some(&id));
    });
}

#[tauri::command(async)]
pub fn cofre_ver(app: AppHandle) -> Result<Vista, String> {
    let r = raiz(&app)?;
    let _c = cerrado();
    let c = config(&r);
    let mut juegos: Vec<VistaJuego> = todos(&r)
        .into_iter()
        .map(|(clave, i)| {
            let ocupa = fs::read_dir(r.join(&clave)).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()).map(|m| m.len()).sum();
            let (i, aviso) = match i {
                Ok(i) => (i.clone(), i.aviso),
                Err(e) => (Indice { nombre: "Copia dañada".into(), ..Default::default() }, Some(e)),
            };
            VistaJuego {
                clave,
                falta: !Path::new(&i.carpeta).is_dir(),
                nombre: i.nombre,
                carpeta: i.carpeta,
                motor: i.motor,
                ocupa,
                aviso,
                copias: i
                    .copias
                    .iter()
                    .map(|c| VistaCopia { id: c.id, protegida: c.protegida, archivos: c.archivos.len(), bytes: c.archivos.iter().map(|g| g.bytes).sum() })
                    .collect(),
            }
        })
        .collect();
    juegos.sort_by_key(|j| (!j.falta, std::cmp::Reverse(j.copias.first().map_or(0, |c| c.id))));
    Ok(Vista { preguntado: c.is_some(), activo: c.is_some_and(|c| c.activo), ocupa: juegos.iter().map(|j| j.ocupa).sum(), juegos })
}

#[tauri::command(async)]
pub fn cofre_activar(app: AppHandle, si: bool) -> Result<(), String> {
    let r = raiz(&app)?;
    {
        let _c = cerrado();
        escribir_archivo(&r.join("config.json"), &serde_json::to_vec(&Config { activo: si }).map_err(|e| e.to_string())?)?;
    }
    if si {
        std::thread::spawn(move || repasar(&app, None));
    }
    Ok(())
}

#[tauri::command(async)]
pub fn cofre_guardar(app: AppHandle) -> Result<String, String> {
    let (n, mal) = repasar(&app, None)?;
    let hecho = match n {
        0 => "Todo estaba al día".to_string(),
        1 => "Guardé las partidas de 1 juego".into(),
        n => format!("Guardé las partidas de {n} juegos"),
    };
    Ok(if mal.is_empty() { hecho } else { format!("{hecho}. No pude con: {}", mal.join(", ")) })
}

/// Sin clave = borra todas las copias. No toca las partidas de los juegos ni si está activado.
#[tauri::command(async)]
pub fn cofre_borrar(app: AppHandle, clave: Option<String>) -> Result<(), String> {
    let r = raiz(&app)?;
    let _c = cerrado();
    let claves = match clave {
        Some(k) => vec![k],
        None => fs::read_dir(&r).map_err(|e| e.to_string())?.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|k| dir_de(&r, k).is_ok()).collect(),
    };
    for k in claves {
        fs::remove_dir_all(dir_de(&r, &k)?).map_err(|e| format!("No pude borrar una copia: {e}"))?;
    }
    Ok(())
}

/// Pone una copia en un juego de la biblioteca (el mismo, o el que se volvió a instalar).
#[tauri::command(async)]
pub fn cofre_devolver(app: AppHandle, clave: String, id: u64, juego: String) -> Result<String, String> {
    let j = biblioteca_de(&app)?.into_iter().find(|j| j.id == juego).ok_or("Ese juego ya no está en la biblioteca")?;
    if crate::acelerador::hay_juego_abierto() || juego_abierto(Path::new(&j.carpeta)) {
        return Err("Cierra el juego primero: si no, puede pisar la partida al salir".into());
    }
    let r = raiz(&app)?;
    let _c = cerrado();
    devolver(&r, &clave, id, &(&j).into())?;
    Ok(format!("Listo: tus partidas volvieron a «{}»", j.nombre))
}

/// Juegos de la biblioteca que están sin partidas y tienen una copia guardada.
#[tauri::command(async)]
pub fn cofre_ofrecer(app: AppHandle) -> Result<Vec<Oferta>, String> {
    let r = raiz(&app)?;
    let _c = cerrado();
    let cofre = todos(&r);
    if cofre.is_empty() {
        return Ok(Vec::new());
    }
    Ok(biblioteca_de(&app)?
        .iter()
        .filter_map(|j| {
            let (clave, c) = para(&cofre, &j.into())?;
            Some(Oferta { clave, id: c.id, archivos: c.archivos.len(), juego: j.id.clone(), nombre: j.nombre.clone() })
        })
        .collect())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn prueba(n: &str) -> (PathBuf, PathBuf) {
        let d = std::env::temp_dir().join(format!("rex_cofre_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        (d.join("cofre"), d)
    }

    fn juego(carpeta: &str) -> Juego<'_> {
        Juego { nombre: "Mi Juego", carpeta, exe: None, motor: None }
    }

    fn instalar(d: &Path, partidas: &[(&str, &[u8])]) -> String {
        fs::create_dir_all(d.join("save")).unwrap();
        for (n, b) in partidas {
            fs::write(d.join("save").join(n), b).unwrap();
        }
        d.display().to_string()
    }

    const NO: &dyn Fn(&Path) -> bool = &|_| false;

    #[test]
    fn se_borra_el_juego_y_vuelven_las_partidas_en_otra_carpeta() {
        let (r, d) = prueba("vuelve");
        let grande = "{\"oro\":100,\"nivel\":7}".repeat(20_000);
        let c = instalar(&d.join("Mi Juego"), &[("a.sav", grande.as_bytes()), ("b.sav", b"dos")]);
        assert!(guardar(&r, &juego(&c), false, NO).unwrap());
        assert!(!guardar(&r, &juego(&c), false, NO).unwrap(), "sin cambios no hay copia nueva");
        let i = leer(&r.join(clave(&c))).unwrap().unwrap();
        let peso: u64 = fs::read_dir(r.join(clave(&c))).unwrap().flatten().map(|e| e.metadata().unwrap().len()).sum();
        assert!(peso < grande.len() as u64 / 50, "ocupa {peso}");

        fs::remove_dir_all(&c).unwrap();
        assert!(!guardar(&r, &juego(&c), false, NO).unwrap());
        // Reinstalado en otra carpeta, sin partidas: se reconoce y se ofrece.
        let c2 = instalar(&d.join("otra/MiJuego_v2"), &[]);
        assert!(!guardar(&r, &juego(&c2), false, NO).unwrap(), "nunca una copia vacía");
        let (k, copia) = para(&todos(&r), &juego(&c2)).unwrap();
        assert_eq!((k.as_str(), copia.id), (clave(&c).as_str(), i.copias[0].id));
        assert_eq!(devolver(&r, &k, copia.id, &juego(&c2)).unwrap(), 2);
        let p = Path::new(&c2).join("save/a.sav");
        assert_eq!(fs::read_to_string(&p).unwrap(), grande);
        assert_eq!(ms(&p.metadata().unwrap()), i.copias[0].archivos.iter().find(|g| g.sitio == "juego/save/a.sav").unwrap().fecha);
        assert!(para(&todos(&r), &juego(&c2)).is_none(), "ya tiene partidas");
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn empezar_de_cero_no_bota_el_progreso_viejo() {
        let (r, d) = prueba("cero");
        let c = instalar(&d.join("j"), &[("a.sav", &[7; 5000]), ("b.sav", &[8; 5000])]);
        guardar(&r, &juego(&c), false, NO).unwrap();
        let bueno = leer(&r.join(clave(&c))).unwrap().unwrap().copias[0].id;
        fs::remove_file(d.join("j/save/b.sav")).unwrap();
        for n in 0..12u8 {
            fs::write(d.join("j/save/a.sav"), vec![n; 10 + n as usize]).unwrap();
            assert!(guardar(&r, &juego(&c), false, NO).unwrap());
        }
        let i = leer(&r.join(clave(&c))).unwrap().unwrap();
        assert_eq!(i.copias.len(), RECIENTES + 1);
        assert!(i.copias.iter().any(|x| x.id == bueno && x.protegida));
        // Solo quedan los archivos que usan esas copias (3 nuevas + 2 viejos) y el índice.
        assert_eq!(fs::read_dir(r.join(clave(&c))).unwrap().count(), 3 + 2 + 1);
        // Volver al bueno guarda antes lo de ahora.
        devolver(&r, &clave(&c), bueno, &juego(&c)).unwrap();
        assert_eq!(fs::read(d.join("j/save/b.sav")).unwrap(), [8; 5000]);
        assert!(leer(&r.join(clave(&c))).unwrap().unwrap().copias[0].protegida);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn copia_danada_o_juego_abierto_no_tocan_nada() {
        let (r, d) = prueba("danada");
        let c = instalar(&d.join("j"), &[("a.sav", b"progreso")]);
        assert!(!guardar(&r, &juego(&c), false, &|_| true).unwrap());
        guardar(&r, &juego(&c), false, NO).unwrap();
        let dir = r.join(clave(&c));
        let copia = leer(&dir).unwrap().unwrap().copias.remove(0);
        fs::write(d.join("j/save/a.sav"), b"otra").unwrap();
        fs::write(dir.join(format!("{}.xz", copia.archivos[0].huella)), b"basura").unwrap();
        assert!(devolver(&r, &clave(&c), copia.id, &juego(&c)).is_err());
        assert_eq!(fs::read(d.join("j/save/a.sav")).unwrap(), b"otra");
        fs::write(dir.join("indice.json"), b"{").unwrap();
        assert!(guardar(&r, &juego(&c), false, NO).is_err(), "un índice dañado no se pisa");
        assert!(dir_de(&r, "../../otra").is_err());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn reconoce_el_mismo_juego() {
        let i = Indice { nombre: "Omori en español".into(), carpeta: r"D:\juegos\OMORI_1.0".into(), exe: Some(r"D:\juegos\OMORI_1.0\Game.exe".into()), motor: Some("RPG Maker MV".into()), ..Default::default() };
        let j = |nombre, carpeta, exe, motor| Juego { nombre, carpeta, exe: Some(exe), motor: Some(motor) };
        assert!(es_el_mismo(&i, &j("Omori", r"C:\nuevo\Omori-1.2", r"C:\nuevo\Omori-1.2\Game.exe", "RPG Maker MV")));
        assert!(!es_el_mismo(&i, &j("Lisa", r"C:\Lisa", r"C:\Lisa\Game.exe", "RPG Maker MV")), "Game.exe no dice nada");
        assert!(!es_el_mismo(&i, &j("Omori", r"C:\Omori", r"C:\Omori\Game.exe", "Unity")));
    }

    #[test]
    fn sitios_seguros() {
        let c = Path::new("/juegos/x");
        assert_eq!(a_sitio(c, Path::new("/juegos/x/www/save/f.rpgsave")), "juego/www/save/f.rpgsave");
        assert_eq!(de_sitio(c, "juego/www/save/f.rpgsave").unwrap(), c.join("www/save/f.rpgsave"));
        assert!(de_sitio(c, "juego/../fuera.sav").is_err());
        assert!(de_sitio(c, "RARO/x.sav").is_err());
    }
}
