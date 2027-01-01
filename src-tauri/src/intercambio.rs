//! Pasar juegos y partidas entre el PC y el celular (v0.39). Este archivo lo usan los DOS:
//! REX del PC (intercambio_pc.rs) y la app del celular (android/rex-movil, enlace.rs, con #[path]).
//! Aquí solo hay reglas y archivos: qué se copia, dónde guarda cada motor y cómo se escribe una
//! partida sin perder la anterior. Nada de red.
//! Firmado: CAZU

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Archivo {
    /// Ruta relativa con «/».
    pub r: String,
    pub b: u64,
    /// Última modificación (ms desde 1970).
    pub m: u64,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Partida {
    pub r: String,
    pub b: u64,
    pub m: u64,
    /// Firma del contenido (crc32 y tamaño): dice si cambió, no es de seguridad.
    pub h: String,
}

pub fn ms(m: &fs::Metadata) -> u64 {
    m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub fn poner_fecha(p: &Path, m: u64) {
    if m > 0 {
        if let Ok(f) = fs::OpenOptions::new().write(true).open(p) {
            let _ = f.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_millis(m));
        }
    }
}

pub fn firma(b: &[u8]) -> String {
    let mut c = flate2::Crc::new();
    c.update(b);
    format!("{:08x}-{}", c.sum(), b.len())
}

/// Ruta relativa segura en Windows y en Android: sin «..», unidades, nombres reservados ni flujos.
pub fn ruta_ok(r: &str) -> bool {
    !r.is_empty()
        && r.len() < 1000
        && r.split('/').all(|p| {
            let base = p.split('.').next().unwrap_or("").trim_end().to_ascii_lowercase();
            let reservado = matches!(base.as_str(), "con" | "prn" | "aux" | "nul")
                || (base.len() == 4 && (base.starts_with("com") || base.starts_with("lpt")) && base.ends_with(|c: char| c.is_ascii_digit()));
            !p.is_empty()
                && p != "."
                && p != ".."
                && !p.ends_with(['.', ' '])
                && !p.contains(|c: char| c.is_control() || matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
                && !reservado
        })
}

/// Archivos de NW.js/Python para Windows que no sirven en Android (solo junto al .exe).
pub fn sobra(relativa: &Path) -> bool {
    let partes: Vec<String> = relativa.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect();
    match partes.as_slice() {
        // Ren'Py: lib/ trae Python para Windows/Linux/Mac (cientos de MB); en el teléfono va el de Ren'Py Web.
        [primera, segunda, ..] if primera == "lib" && ["py2-", "py3-", "python", "windows-", "linux-", "darwin-", "mac-"].iter().any(|x| segunda.starts_with(x)) => true,
        [primera, ..] if partes.len() > 1 => matches!(primera.as_str(), "locales" | "swiftshader"),
        // EasyRPG lee RPG_RT.exe para saber si es 2000 o 2003 (y su fuente): se queda.
        [archivo] if archivo == "rpg_rt.exe" => false,
        [archivo] => {
            let ext = archivo.rsplit('.').next().unwrap_or("");
            matches!(ext, "exe" | "dll" | "pak" | "bin" | "nexe")
                || archivo == "icudtl.dat"
                || archivo == "credits.html"
        }
        _ => false,
    }
}

/// Programas de Windows: el PC nunca los recibe del celular (la única excepción es RPG_RT.exe,
/// que ES el juego en RPG Maker 2000/2003, y se avisa en la pregunta).
pub fn es_programa(r: &str) -> bool {
    let baja = r.to_ascii_lowercase();
    if baja == "rpg_rt.exe" {
        return false;
    }
    matches!(
        baja.rsplit('.').next().unwrap_or(""),
        "exe" | "dll" | "com" | "scr" | "msi" | "msix" | "bat" | "cmd" | "ps1" | "psm1" | "vbs" | "vbe" | "jse" | "wsf" | "wsh" | "hta" | "lnk" | "url" | "reg" | "cpl" | "sys" | "node" | "pif" | "jar" | "scf" | "inf" | "ocx"
    )
}

/// Cosas de REX o del celular que no son parte del juego.
fn de_rex(r: &str) -> bool {
    let b = r.to_ascii_lowercase();
    b.split('/').any(|p| p == "rex_copias" || p == ".rex_renpy" || p.starts_with(".rex")) || b.ends_with(".rextmp") || b.ends_with(".parte") || b.ends_with("save.bak")
}

/// Las texturas mejoradas: sus imágenes y los guiones que no sirven sin ellas. (REX_Texturas.js de
/// MV/MZ viaja siempre: plugins.js lo nombra y sin él el juego no abre.)
fn de_texturas(r: &str) -> bool {
    let b = r.to_ascii_lowercase();
    b.split('/').any(|p| p == "rex_hd" || p.starts_with("zzz_rex_texturas.")) || b.ends_with("data/others/rex_texturas_tyrano.js")
}

/// Motor (con los mismos nombres que usa el celular) y la carpeta web dentro del juego ("" o "www").
pub fn motor(raiz: &Path) -> Option<(&'static str, &'static str)> {
    let hay = |p: &str| raiz.join(p).exists();
    let lista = |d: PathBuf| -> Vec<String> { fs::read_dir(d).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect()).unwrap_or_default() };
    let arriba = lista(raiz.to_path_buf());
    let datos = lista(raiz.join("Data"));
    let ext = |e: &str| arriba.iter().chain(&datos).any(|n| n.ends_with(e));
    if hay("js/rmmz_core.js") {
        return Some(("rpgmaker-mz", ""));
    }
    if hay("www/js/rpg_core.js") {
        return Some(("rpgmaker-mv", "www"));
    }
    if hay("js/rpg_core.js") {
        return Some(("rpgmaker-mv", ""));
    }
    if hay("tyrano") && hay("index.html") {
        return Some(("tyrano", ""));
    }
    if arriba.iter().any(|n| n == "rpg_rt.ldb") {
        return Some(("rpgmaker-2k", ""));
    }
    if ext(".rgss3a") || ext(".rvdata2") {
        return Some(("rpgmaker-vxace", ""));
    }
    if ext(".rgss2a") || ext(".rvdata") {
        return Some(("rpgmaker-vx", ""));
    }
    if ext(".rgssad") || ext(".rxdata") {
        return Some(("rpgmaker-xp", ""));
    }
    if hay("game") && (hay("renpy") || lista(raiz.join("game")).iter().any(|n| n.ends_with(".rpa") || n.ends_with(".rpyc"))) {
        return Some(("renpy", ""));
    }
    if arriba.iter().any(|n| n == "system40.ini" || n == "alicestart.ini") {
        return Some(("alicesoft", ""));
    }
    if ext(".xp3") || arriba.iter().any(|n| n == "startup.tjs") || hay("data/startup.tjs") {
        return Some(("kirikiri", ""));
    }
    if hay("index.html") {
        return Some(("html", ""));
    }
    hay("www/index.html").then_some(("html", "www"))
}

fn recorrer(base: &Path, d: &Path, f: &mut dyn FnMut(String, &Path, &fs::Metadata)) {
    let Ok(rd) = fs::read_dir(d) else { return };
    let mut v: Vec<_> = rd.flatten().collect();
    v.sort_by_key(|e| e.file_name());
    for e in v {
        // Sin seguir enlaces: no se sale de la carpeta del juego.
        let Ok(t) = e.file_type() else { continue };
        let p = e.path();
        if t.is_dir() {
            recorrer(base, &p, f);
        } else if t.is_file() {
            if let (Ok(r), Ok(m)) = (p.strip_prefix(base), e.metadata()) {
                f(r.to_string_lossy().replace('\\', "/"), &p, &m);
            }
        }
    }
}

/// ¿Este archivo del juego viaja al otro equipo? (las partidas van aparte, con su propia lógica)
pub fn viaja(motor: &str, web: &str, r: &str) -> bool {
    viaja_con(motor, web, r, false)
}

/// Igual, llevando o no las texturas mejoradas de REX (el jugador lo elige al enviar).
pub fn viaja_con(motor: &str, web: &str, r: &str, texturas: bool) -> bool {
    // Un .rpyc lo compiló el Ren'Py del PC: allá se vuelve a compilar.
    if de_texturas(r) && (!texturas || r.to_ascii_lowercase().ends_with(".rpyc")) {
        return false;
    }
    let en_web = if web.is_empty() { Some(r) } else { r.strip_prefix(web).and_then(|x| x.strip_prefix('/')) };
    ruta_ok(r) && !sobra(Path::new(r)) && !es_programa(r) && !de_rex(r) && !en_web.is_some_and(|x| es_partida(motor, x) || es_global(x) || es_config(x))
}

/// Archivos del juego que se copian al otro equipo.
pub fn listar_juego(raiz: &Path, motor: &str, web: &str) -> Vec<Archivo> {
    listar_juego_con(raiz, motor, web, false)
}

pub fn listar_juego_con(raiz: &Path, motor: &str, web: &str, texturas: bool) -> Vec<Archivo> {
    let mut v = vec![];
    recorrer(raiz, raiz, &mut |r, _, m| {
        if viaja_con(motor, web, &r, texturas) {
            v.push(Archivo { r, b: m.len(), m: ms(m) });
        }
    });
    v
}

/// Todos los archivos de una carpeta.
#[allow(dead_code)]
pub fn listar_todo(raiz: &Path) -> Vec<Archivo> {
    let mut v = vec![];
    recorrer(raiz, raiz, &mut |r, _, m| v.push(Archivo { r, b: m.len(), m: ms(m) }));
    v
}

/* ---------- partidas ---------- */

fn es_config(r: &str) -> bool {
    matches!(r.to_ascii_lowercase().as_str(), "save/config.rpgsave" | "save/config.rmmzsave")
}

/// Índice de partidas de MV/MZ: se mezcla casilla por casilla, nunca se pisa entero.
pub fn es_global(r: &str) -> bool {
    matches!(r, "save/global.rpgsave" | "save/global.rmmzsave")
}

/// ¿Es una partida de este motor? `r` es relativa a la carpeta web del juego.
pub fn es_partida(motor: &str, r: &str) -> bool {
    if !ruta_ok(r) {
        return false;
    }
    let baja = r.to_ascii_lowercase();
    let arriba = !r.contains('/');
    match motor {
        "rpgmaker-mv" | "rpgmaker-mz" => {
            let ext = if motor.ends_with("mv") { ".rpgsave" } else { ".rmmzsave" };
            r.strip_prefix("save/").is_some_and(|n| !n.contains('/') && !n.starts_with('.') && n.ends_with(ext)) && !es_global(r) && !es_config(r)
        }
        "rpgmaker-2k" => arriba && baja.len() == 10 && baja.starts_with("save") && baja.ends_with(".lsd") && baja[4..6].bytes().all(|c| c.is_ascii_digit()),
        "rpgmaker-xp" | "rpgmaker-vx" | "rpgmaker-vxace" => {
            let ext = match motor {
                "rpgmaker-xp" => ".rxdata",
                "rpgmaker-vx" => ".rvdata",
                _ => ".rvdata2",
            };
            arriba && baja.starts_with("save") && baja.ends_with(ext)
        }
        "renpy" => r.strip_prefix("game/saves/").is_some_and(|n| !n.contains('/') && n.ends_with(".save")),
        "tyrano" => arriba && baja.ends_with(".sav"),
        // KAG: savedata/data1.kdt, datasc.ksd… (cada juego pone sus nombres).
        "kirikiri" => r.strip_prefix("savedata/").is_some_and(|n| !n.contains('/') && !n.starts_with('.') && !n.ends_with(".log")) && !es_programa(r),
        // AliceSoft: SaveData/ entera (cada juego pone sus nombres, algunos con subcarpetas).
        "alicesoft" => baja.starts_with("savedata/") && !baja.contains("rex_copias/") && !baja.ends_with(".log") && !baja.ends_with('/') && !es_programa(r),
        _ => false,
    }
}

/// Carpeta (relativa a la web) donde ese motor deja sus partidas.
pub fn carpeta_partidas(motor: &str) -> Option<&'static str> {
    match motor {
        "rpgmaker-mv" | "rpgmaker-mz" => Some("save/"),
        "renpy" => Some("game/saves/"),
        "kirikiri" => Some("savedata/"),
        "alicesoft" => Some("SaveData/"),
        "rpgmaker-2k" | "rpgmaker-xp" | "rpgmaker-vx" | "rpgmaker-vxace" | "tyrano" => Some(""),
        _ => None,
    }
}

pub fn partidas(web: &Path, motor: &str) -> Vec<Partida> {
    partidas_con(web, motor, &mut |p, _| fs::read(p).ok().map(|b| (firma(&b), b.len() as u64)))
}

/// Como `partidas`, pero quien llama dice la firma y el tamaño de cada una (el celular recuerda las que no cambiaron).
pub fn partidas_con(web: &Path, motor: &str, firma_de: &mut dyn FnMut(&Path, &fs::Metadata) -> Option<(String, u64)>) -> Vec<Partida> {
    let Some(c) = carpeta_partidas(motor) else { return vec![] };
    let mut v = vec![];
    let mut una = |r: String, p: &Path, m: &fs::Metadata| {
        if es_partida(motor, &r) {
            if let Some((h, b)) = firma_de(p, m) {
                v.push(Partida { r, b, m: ms(m), h });
            }
        }
    };
    if motor == "alicesoft" {
        // Algunos juegos guardan en subcarpetas de SaveData/: sin esto ni viajaban ni se avisaba.
        recorrer(web, &web.join(c), &mut una);
    } else {
        for e in fs::read_dir(web.join(c)).into_iter().flatten().flatten() {
            if let (true, Ok(m)) = (e.file_type().is_ok_and(|t| t.is_file()), e.metadata()) {
                una(format!("{c}{}", e.file_name().to_string_lossy()), &e.path(), &m);
            }
        }
    }
    v.sort_by(|a: &Partida, b| a.r.cmp(&b.r));
    v
}

/// Tope de una partida (las de Ren'Py con capturas pesan 1-5 MB).
pub const PARTIDA_MAX: usize = 64 << 20;

/// Escribe una partida: copia de la anterior en rex_copias/, archivo temporal y cambio de nombre.
/// Devuelve la firma de lo que quedó escrito.
pub fn poner_partida(web: &Path, motor: &str, r: &str, datos: &[u8], fecha: u64) -> Result<String, String> {
    if !es_partida(motor, r) && !(es_global(r) && motor.starts_with("rpgmaker-m")) {
        return Err("Ese archivo no es una partida de este juego".into());
    }
    if datos.is_empty() || datos.len() > PARTIDA_MAX {
        return Err("La partida llegó vacía o es demasiado grande".into());
    }
    // Windows no distingue mayúsculas y Android sí: si ya está «save01.lsd», se escribe sobre esa.
    let mut p = web.join(r);
    let dir = p.parent().ok_or("Ruta no válida")?.to_path_buf();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    if !p.exists() {
        let nombre = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        if let Some(e) = fs::read_dir(&dir).ok().and_then(|d| d.flatten().find(|e| e.file_name().to_string_lossy().to_lowercase() == nombre)) {
            p = e.path();
        }
    }
    let anterior = fs::read(&p).ok();
    let propio;
    let datos = if motor == "tyrano" {
        propio = con_llave_tyrano(datos, anterior.as_deref());
        &propio[..]
    } else {
        datos
    };
    if let Some(a) = &anterior {
        if a == datos {
            return Ok(firma(datos));
        }
        copia(&dir, &p, a)?;
    }
    let tmp = p.with_extension("rextmp");
    fs::write(&tmp, datos).map_err(|e| format!("No pude escribir la partida: {e}"))?;
    poner_fecha(&tmp, fecha);
    if let Err(e) = fs::rename(&tmp, &p) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("No pude escribir la partida (¿el juego está abierto?): {e}"));
    }
    Ok(firma(datos))
}

/// Mismo sitio y nombre que las copias de los trucos (cheats/rpgmaker.rs): «Deshacer último» las encuentra.
fn copia(dir: &Path, p: &Path, datos: &[u8]) -> Result<(), String> {
    let d = dir.join("rex_copias");
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let nombre = p.file_name().unwrap_or_default().to_string_lossy().to_string();
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    fs::write(d.join(format!("{nombre}.{t:013}000.bak")), datos).map_err(|e| format!("No pude hacer la copia de seguridad: {e}"))?;
    // Las 30 más nuevas (el nombre lleva la hora).
    let pre = format!("{nombre}.");
    let mut v: Vec<PathBuf> = fs::read_dir(&d).map(|x| x.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&pre))).collect()).unwrap_or_default();
    v.sort();
    for viejo in v.iter().take(v.len().saturating_sub(30)) {
        let _ = fs::remove_file(viejo);
    }
    Ok(())
}

/// Tyrano en el PC mira que la partida lleve la llave de ESE equipo ("hash"); si no, avisa que está
/// alterada y no arranca. Se conserva la llave de la partida que ya había.
fn con_llave_tyrano(nuevo: &[u8], anterior: Option<&[u8]>) -> Vec<u8> {
    const M: &str = "%22hash%22%3A%22";
    let busca = |t: &str| {
        let i = t.rfind(M)? + M.len();
        let f = t[i..].find("%22")? + i;
        t[i..f].bytes().all(|c| c.is_ascii_alphanumeric()).then_some((i, f))
    };
    let (Ok(n), Some(Ok(a))) = (std::str::from_utf8(nuevo), anterior.map(std::str::from_utf8)) else { return nuevo.to_vec() };
    match (busca(n), busca(a)) {
        (Some((i, f)), Some((x, y))) => format!("{}{}{}", &n[..i], &a[x..y], &n[f..]).into_bytes(),
        _ => nuevo.to_vec(),
    }
}

/// Copia en `destino` las casillas `cuales` del índice de MV/MZ de `origen`.
pub fn mezclar_global(destino: &mut Value, origen: &Value, cuales: &[usize]) {
    if !destino.is_array() {
        *destino = Value::Array(vec![]);
    }
    let d = destino.as_array_mut().unwrap();
    for &i in cuales {
        let Some(x) = origen.get(i).filter(|x| !x.is_null()) else { continue };
        if d.len() <= i {
            d.resize(i + 1, Value::Null);
        }
        d[i] = x.clone();
    }
}

/// Casilla de «save/file3.rpgsave» → 3.
pub fn casilla(r: &str) -> Option<usize> {
    r.strip_prefix("save/file")?.split('.').next()?.parse().ok().filter(|n| *n < 10_000)
}

/* ---------- ¿son la misma versión del juego? ---------- */

/// Lo que cambia entre versiones de un juego y NO cambia al traducirlo: cuántos mapas, variables,
/// objetos… hay. Con eso se avisa antes de pasar una partida entre copias bajadas por separado.
#[derive(Serialize, serde::Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Huella {
    /// Versión escrita por el autor, si el motor la guarda (Ren'Py).
    #[serde(default)]
    pub version: Option<String>,
    #[serde(default)]
    pub partes: std::collections::BTreeMap<String, u64>,
}

pub fn huella(raiz: &Path, web: &Path, motor: &str) -> Huella {
    let mut h = Huella::default();
    let json = |r: &str| -> Option<serde_json::Value> {
        let b = fs::read(raiz.join(r)).or_else(|_| fs::read(web.join(r))).ok()?;
        serde_json::from_slice(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&b)).ok()
    };
    let contar = |d: &Path, ini: &str, fines: &[&str]| -> u64 {
        fs::read_dir(d).map_or(0, |l| {
            l.flatten()
                .filter(|e| {
                    let n = e.file_name().to_string_lossy().to_lowercase();
                    // «map001»: el número descarta mapinfos y copias.
                    n.strip_prefix(ini).is_some_and(|r| ini.is_empty() || r.starts_with(|c: char| c.is_ascii_digit())) && fines.iter().any(|f| n.ends_with(f))
                })
                .count() as u64
        })
    };
    let mut poner = |k: &str, n: u64| {
        if n > 0 {
            h.partes.insert(k.into(), n);
        }
    };
    match motor {
        "rpgmaker-mv" | "rpgmaker-mz" => {
            let largo = |v: &serde_json::Value| v.as_array().map_or(0, |a| a.len() as u64);
            if let Some(s) = json("data/System.json") {
                poner("variables", largo(&s["variables"]));
                poner("interruptores", largo(&s["switches"]));
            }
            for (k, r) in [("personajes", "Actors"), ("objetos", "Items"), ("armas", "Weapons"), ("armaduras", "Armors"), ("habilidades", "Skills")] {
                poner(k, json(&format!("data/{r}.json")).as_ref().map_or(0, largo));
            }
            poner("mapas", contar(&web.join("data"), "map", &[".json"]));
        }
        "rpgmaker-2k" => poner("mapas", contar(web, "map", &[".lmu"])),
        "rpgmaker-xp" | "rpgmaker-vx" | "rpgmaker-vxace" => {
            poner("mapas", contar(&web.join("Data"), "map", &[".rxdata", ".rvdata", ".rvdata2"]));
            // Empaquetado: solo se puede comparar el tamaño del paquete.
            for a in fs::read_dir(web).into_iter().flatten().flatten() {
                let n = a.file_name().to_string_lossy().to_lowercase();
                if n.ends_with(".rgssad") || n.ends_with(".rgss2a") || n.ends_with(".rgss3a") {
                    poner("tamaño de los datos", a.metadata().map_or(0, |m| m.len()));
                }
            }
        }
        "tyrano" => poner("escenas", contar(&web.join("data/scenario"), "", &[".ks"])),
        "renpy" => h.version = json("game/cache/build_info.json").and_then(|v| v["version"].as_str().map(|s| s.trim().to_string())).filter(|s| !s.is_empty()),
        _ => {}
    }
    h
}

/// En qué se diferencian (vacío = iguales, o no se puede saber). `aqui` = teléfono, `alla` = PC.
pub fn diferencias(aqui: &Huella, alla: &Huella) -> Vec<String> {
    let mut d = vec![];
    if let (Some(a), Some(b)) = (&aqui.version, &alla.version) {
        if a != b {
            d.push(format!("versión {a} en el teléfono y {b} en el PC"));
        }
    }
    for (k, a) in &aqui.partes {
        if let Some(b) = alla.partes.get(k).filter(|b| *b != a) {
            d.push(if k.starts_with("tama") { "los datos del juego no pesan lo mismo".into() } else { format!("{k}: {a} en el teléfono y {b} en el PC") });
        }
    }
    d
}

/* ---------- comparar los dos lados ---------- */

#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Estado {
    Igual,
    /// Está más avanzada en el PC.
    Traer,
    /// Está más avanzada en el celular.
    Llevar,
    /// Cambió en los dos desde la última vez.
    Choque,
}

/// `base` = firmas (celular, PC) de la última vez que quedaron iguales.
pub fn comparar(cel: Option<&str>, pc: Option<&str>, base: Option<&(String, String)>) -> Estado {
    match (cel, pc) {
        (Some(c), Some(p)) if c == p => Estado::Igual,
        (Some(c), Some(p)) => match base {
            Some((bc, bp)) if bc == c && bp == p => Estado::Igual,
            Some((bc, _)) if bc == c => Estado::Traer,
            Some((_, bp)) if bp == p => Estado::Llevar,
            _ => Estado::Choque,
        },
        (None, Some(_)) => Estado::Traer,
        (Some(_), None) => Estado::Llevar,
        (None, None) => Estado::Igual,
    }
}

/// Para emparejar por nombre: «Price for Freedom!» = «price_for freedom».
#[allow(dead_code)]
pub fn nombre_simple(n: &str) -> String {
    n.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Lee hasta `max` bytes de un archivo.
#[allow(dead_code)]
pub fn leer_tope(p: &Path, max: usize) -> Result<Vec<u8>, String> {
    let mut v = vec![];
    fs::File::open(p).map_err(|e| e.to_string())?.take(max as u64).read_to_end(&mut v).map_err(|e| e.to_string())?;
    Ok(v)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_inter_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn pon(d: &Path, r: &str, b: &[u8]) {
        let p = d.join(r);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b).unwrap();
    }

    #[test]
    fn las_texturas_viajan_solo_si_se_piden() {
        let (mv, ty) = ("rpgmaker-mv", "tyrano");
        for (m, w, r) in [(mv, "www", "www/rex_hd/img/a.png.webp"), (mv, "www", "www/rex_hd/rex.json"), ("renpy", "", "game/zzz_rex_texturas.rpy"), (ty, "", "data/others/REX_Texturas_tyrano.js"), (ty, "", "rex_hd/data/bgimage/a.jpg.webp")] {
            assert!(!viaja(m, w, r) && viaja_con(m, w, r, true), "{r}");
        }
        assert!(!viaja_con("renpy", "", "game/zzz_rex_texturas.rpyc", true));
        assert!(viaja(mv, "www", "www/js/plugins/REX_Texturas.js"));
    }

    #[test]
    fn avisa_si_las_versiones_no_son_iguales() {
        let d = std::env::temp_dir().join(format!("rex_huella_{}", std::process::id()));
        let hacer = |n: &str, vars: usize, mapas: usize, titulo: &str| {
            let r = d.join(n);
            fs::create_dir_all(r.join("data")).unwrap();
            fs::write(r.join("data/System.json"), serde_json::json!({ "gameTitle": titulo, "variables": vec![""; vars] }).to_string()).unwrap();
            fs::write(r.join("data/MapInfos.json"), "[]").unwrap();
            for i in 1..=mapas {
                fs::write(r.join(format!("data/Map{i:03}.json")), titulo).unwrap();
            }
            huella(&r, &r, "rpgmaker-mz")
        };
        let (a, traducido, nueva) = (hacer("a", 20, 3, "Hero"), hacer("b", 20, 3, "Héroe"), hacer("c", 25, 4, "Hero"));
        assert!(diferencias(&a, &traducido).is_empty());
        assert_eq!(diferencias(&a, &nueva), ["mapas: 3 en el teléfono y 4 en el PC", "variables: 20 en el teléfono y 25 en el PC"]);
        assert!(diferencias(&a, &Huella::default()).is_empty());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn rutas_peligrosas() {
        for r in ["../x", "a/../b", "C:/x", "a\\b", "", "/a", "a//b", "con", "a/NUL.txt", "x.", "a:b", "com1.png"] {
            assert!(!ruta_ok(r), "{r}");
        }
        for r in ["www/data/Map001.json", "img/キャラ/ñ.png", "consola/x.png", "a.b/c"] {
            assert!(ruta_ok(r), "{r}");
        }
        assert!(es_programa("www/js/x.BAT") && es_programa("Game.exe") && !es_programa("RPG_RT.exe") && !es_programa("js/main.js"));
        assert!(es_programa("sub/rpg_rt.exe"));
    }

    #[test]
    fn lista_solo_el_juego() {
        let d = tmp("lista");
        for r in ["Game.exe", "nw.dll", "locales/es.pak", "package.json", "www/index.html", "www/js/rpg_core.js", "www/save/file1.rpgsave", "www/save/config.rpgsave", "www/save/rex_copias/x.bak", "www/data/Save.json"] {
            pon(&d, r, b"x");
        }
        assert_eq!(motor(&d), Some(("rpgmaker-mv", "www")));
        let l: Vec<String> = listar_juego(&d, "rpgmaker-mv", "www").into_iter().map(|a| a.r).collect();
        assert_eq!(l, ["package.json", "www/data/Save.json", "www/index.html", "www/js/rpg_core.js"]);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn reconoce_partidas() {
        assert!(es_partida("rpgmaker-mv", "save/file1.rpgsave") && !es_partida("rpgmaker-mv", "save/global.rpgsave") && !es_partida("rpgmaker-mv", "save/../x.rpgsave"));
        assert!(es_partida("rpgmaker-2k", "Save01.lsd") && !es_partida("rpgmaker-2k", "SaveAB.lsd") && !es_partida("rpgmaker-2k", "Savé1.lsd"));
        assert!(es_partida("rpgmaker-vxace", "Save01.rvdata2") && !es_partida("rpgmaker-vxace", "Data/Save.rvdata2"));
        assert!(es_partida("renpy", "game/saves/1-1-LT1.save") && !es_partida("renpy", "game/saves/persistent"));
        assert!(es_partida("kirikiri", "savedata/data1.kdt") && !es_partida("kirikiri", "savedata/x.exe") && !es_partida("kirikiri", "data.xp3"));
        assert!(es_partida("tyrano", "juego_tyrano_data.sav") && !es_partida("html", "x.sav"));
        assert_eq!(casilla("save/file12.rmmzsave"), Some(12));
    }

    #[test]
    fn escribe_con_copia_y_respeta_mayusculas() {
        let d = tmp("poner");
        pon(&d, "save01.lsd", b"vieja");
        poner_partida(&d, "rpgmaker-2k", "Save01.lsd", b"nueva", 1_700_000_000_000).unwrap();
        assert_eq!(fs::read(d.join("save01.lsd")).unwrap(), b"nueva");
        assert_eq!(fs::read_dir(d.join("rex_copias")).unwrap().count(), 1);
        assert_eq!(partidas(&d, "rpgmaker-2k")[0].m, 1_700_000_000_000);
        assert!(poner_partida(&d, "rpgmaker-2k", "../x.lsd", b"a", 0).is_err());
        assert!(poner_partida(&d, "rpgmaker-2k", "Save02.lsd", b"", 0).is_err());
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn tyrano_conserva_la_llave_del_equipo() {
        let n = con_llave_tyrano(b"%7B%22data%22%3A1%2C%22hash%22%3A%22CEL%22%7D", Some(b"%7B%22hash%22%3A%22PC1%22%7D"));
        assert_eq!(n, b"%7B%22data%22%3A1%2C%22hash%22%3A%22PC1%22%7D");
        assert_eq!(con_llave_tyrano(b"x", None), b"x");
    }

    #[test]
    fn compara_y_mezcla() {
        let b = ("a".to_string(), "a".to_string());
        assert_eq!(comparar(Some("a"), Some("b"), Some(&b)), Estado::Traer);
        assert_eq!(comparar(Some("b"), Some("a"), Some(&b)), Estado::Llevar);
        assert_eq!(comparar(Some("b"), Some("c"), Some(&b)), Estado::Choque);
        assert_eq!(comparar(Some("b"), Some("c"), None), Estado::Choque);
        assert_eq!(comparar(Some("a"), None, None), Estado::Llevar);
        let mut g = serde_json::json!([null, {"t": 1}]);
        mezclar_global(&mut g, &serde_json::json!([null, {"t": 9}, null, {"t": 3}]), &[3]);
        assert_eq!(g, serde_json::json!([null, {"t": 1}, null, {"t": 3}]));
    }
}
