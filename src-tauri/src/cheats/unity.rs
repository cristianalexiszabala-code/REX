//! Guardados de juegos Unity (editor genérico, autor CAZU).
//! Dónde guarda Unity: archivos en %USERPROFILE%\AppData\LocalLow\<empresa>\<juego>
//! (o una carpeta Saves junto al .exe) y PlayerPrefs en el registro, HKCU\Software\<empresa>\<juego>.
//! Edita números y casillas sí/no de: JSON (también Easy Save 3 sin cifrar, con gzip o base64),
//! XML sencillo (<Oro>100</Oro>) y PlayerPrefs (números y textos con JSON dentro).
//! Lo cifrado o binario no se toca y se explica por qué. Siempre copia .bak antes de escribir.
//! v0.39: el mismo editor sirve a otros motores (otros.rs): Godot, GameMaker, TyranoScript…
//! y entiende también .ini / ConfigFile (key=valor), JSON por líneas y el escape() de Tyrano.

use super::perfiles::{Campo, Ficha, Seccion};
use super::binario::{Dato, MAX_DATOS};
use super::{fecha_de, godot_var, gvas, nrbf, rpgmaker, Guardado};
use base64::Engine;
use regex::Regex;
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

/// Nombre que usa la interfaz para los PlayerPrefs del registro.
pub const PREFS: &str = "@PlayerPrefs";
const MAX_ARCHIVO: u64 = 50 << 20;
const MAX_CAMPOS: usize = 3000;
/// Separa la ruta de un texto con JSON dentro de la ruta dentro de ese JSON.
const DENTRO: char = '\u{1f}';

pub struct Juego {
    pub empresa: String,
    pub producto: String,
    /// ("ll", LocalLow\empresa\juego) y, si existe, ("jg", carpeta de partidas junto al juego).
    pub raices: Vec<(&'static str, PathBuf)>,
    /// Nombre del motor para la interfaz ("Unity", "Godot"…) y su familia (paquetes.rs).
    pub motor: String,
    pub familia: &'static str,
    /// Solo archivos con esta extensión y sin bajar a subcarpetas (Tyrano guarda junto al .exe).
    pub solo_ext: Option<&'static str>,
}

impl Juego {
    pub fn clave_registro(&self) -> String {
        format!(r"Software\{}\{}", self.empresa, self.producto)
    }
    fn locallow(&self) -> Option<&Path> {
        self.raices.iter().find(|r| r.0 == "ll").map(|r| r.1.as_path())
    }
    /// Dónde dejar las copias de los PlayerPrefs.
    fn dir_copias_prefs(&self) -> Option<PathBuf> {
        self.locallow().map(Path::to_path_buf).or_else(|| self.raices.first().map(|r| r.1.clone()))
    }
    pub fn donde(&self) -> String {
        let mut v: Vec<String> = self.raices.iter().map(|r| r.1.display().to_string()).collect();
        if !self.empresa.is_empty() {
            v.push(format!(r"HKCU\{}", self.clave_registro()));
        }
        v.join(" · ")
    }
}

/// ¿Es un juego Unity? (carpeta <juego>_Data con los archivos de Unity). Lee empresa y nombre de app.info.
pub fn detectar(carpeta: &Path) -> Option<Juego> {
    let nombre = carpeta.file_name()?.to_string_lossy().to_string();
    let raiz = if nombre.ends_with("_Data") { carpeta.parent()? } else { carpeta };
    let data = fs::read_dir(raiz).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.is_dir()
            && p.file_name().is_some_and(|n| n.to_string_lossy().ends_with("_Data"))
            && ["globalgamemanagers", "data.unity3d", "app.info", "il2cpp_data", "Managed"]
                .iter()
                .any(|f| p.join(f).exists())
    })?;
    let exe = data.file_name()?.to_string_lossy().trim_end_matches("_Data").to_string();
    let info = fs::read_to_string(data.join("app.info")).unwrap_or_default();
    let mut l = info.lines().map(|s| s.trim().to_string());
    let empresa = l.next().unwrap_or_default();
    let producto = l.next().filter(|s| !s.is_empty()).unwrap_or(exe);
    let mut raices = Vec::new();
    if let Some(casa) = std::env::var_os("USERPROFILE").map(PathBuf::from) {
        let ll = casa.join("AppData").join("LocalLow");
        let dir = if empresa.is_empty() {
            // Sin app.info: busca LocalLow\*\<juego>
            fs::read_dir(&ll).ok().and_then(|d| {
                d.flatten().map(|e| e.path().join(&producto)).find(|p| p.is_dir())
            })
        } else {
            Some(ll.join(&empresa).join(&producto))
        };
        if let Some(d) = dir {
            raices.push(("ll", d));
        }
    }
    if let Some(s) = fs::read_dir(raiz).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.is_dir()
            && p.file_name().is_some_and(|n| {
                matches!(n.to_string_lossy().to_lowercase().as_str(), "save" | "saves" | "savedata" | "savegames" | "saved")
            })
    }) {
        raices.push(("jg", s));
    }
    Some(Juego { empresa, producto, raices, motor: "Unity".into(), familia: "unity", solo_ext: None })
}

fn saltar_dir(n: &str) -> bool {
    let n = n.to_lowercase();
    n.starts_with('.') || matches!(n.as_str(), "rex_copias" | "unity" | "analytics" | "crashes" | "logs" | "cache" | "shadercache")
}

fn saltar_archivo(n: &str) -> bool {
    let n = n.to_lowercase();
    let ext = n.rsplit_once('.').map(|x| x.1).unwrap_or("");
    matches!(
        ext,
        "log" | "lock" | "tmp" | "rextmp" | "bak" | "png" | "jpg" | "jpeg" | "wav" | "ogg" | "mp3" | "mp4" | "dll" | "exe" | "bundle" | "assets" | "ttf" | "meta" | "pdb"
    ) || n == "output_log.txt"
}

fn caminar(base: &Path, dir: &Path, prof: usize, solo: Option<&str>, out: &mut Vec<PathBuf>) {
    let Ok(d) = fs::read_dir(dir) else { return };
    for e in d.flatten() {
        if out.len() >= 300 {
            return;
        }
        let p = e.path();
        let n = e.file_name().to_string_lossy().to_string();
        if p.is_dir() {
            if solo.is_none() && prof < 3 && !saltar_dir(&n) {
                caminar(base, &p, prof + 1, solo, out);
            }
        } else if solo.is_some_and(|x| !n.to_lowercase().ends_with(x)) {
            continue;
        } else if !saltar_archivo(&n) && e.metadata().is_ok_and(|m| m.len() > 0 && m.len() <= MAX_ARCHIVO) {
            out.push(p);
        }
    }
}

/// Cuándo se guardó la última partida, por el nombre del archivo (sin leerlos: puede haber miles).
pub fn ultima_partida(j: &Juego) -> Option<u64> {
    const PISTAS: &[&str] = &["save", "slot", "partida", "guardad", "progress", ".es3"];
    const NO: &[&str] = &["setting", "config", "option", ".log", ".bak"];
    let mut v = Vec::new();
    for (_, raiz) in &j.raices {
        caminar(raiz, raiz, 0, j.solo_ext, &mut v);
    }
    v.iter()
        .filter(|p| {
            let n = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            PISTAS.iter().any(|x| n.contains(x)) && !NO.iter().any(|x| n.contains(x))
        })
        .filter_map(|p| Some(super::fecha_de(&p.metadata().ok()?)))
        .max()
}

/// Partidas: archivos de las raíces + PlayerPrefs si hay algo útil en el registro.
pub fn listar(j: &Juego) -> Vec<Guardado> {
    let mut v = Vec::new();
    for (etq, raiz) in &j.raices {
        let mut archivos = Vec::new();
        caminar(raiz, raiz, 0, j.solo_ext, &mut archivos);
        for p in archivos {
            let Ok(rel) = p.strip_prefix(raiz) else { continue };
            let rel = rel.to_string_lossy().replace('\\', "/");
            let Ok(m) = p.metadata() else { continue };
            let tipo = fs::read(&p).map(|b| clasificar(&b, &rel).0).unwrap_or("ilegible");
            let editable = matches!(tipo, "JSON" | "JSON comprimido" | "JSON en base64" | "Easy Save 3" | "XML" | "INI" | "JSON por líneas" | "Tyrano" | GVAS | GODOT | NRBF);
            let sin_ext = rel.rsplit_once('.').map(|x| x.0.to_string()).unwrap_or(rel.clone());
            v.push(Guardado {
                titulo: format!("{} · {}{}", sin_ext.replace('_', " "), tipo, if editable { "" } else { " (no editable)" }),
                copias: p.parent().zip(p.file_name()).is_some_and(|(d, n)| rpgmaker::ultima_copia(d, &n.to_string_lossy()).is_some()),
                fecha: fecha_de(&m),
                tam: m.len(),
                archivo: format!("{etq}/{rel}"),
            });
        }
    }
    let prefs = prefs_utiles(j);
    if !prefs.is_empty() {
        v.push(Guardado {
            titulo: format!("PlayerPrefs (registro de Windows) · {} valores", prefs.len()),
            copias: j.dir_copias_prefs().is_some_and(|d| rpgmaker::ultima_copia(&d, PREFS).is_some()),
            fecha: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            tam: prefs.iter().map(|p| p.2.len() as u64).sum(),
            archivo: PREFS.into(),
        });
    }
    v.sort_by(|a, b| b.fecha.cmp(&a.fecha));
    v
}

/// Ruta real de un archivo ("ll/carpeta/x.json"), sin dejar salir de su raíz.
pub fn ruta(j: &Juego, archivo: &str) -> Result<PathBuf, String> {
    let (etq, rel) = archivo.split_once('/').ok_or("Nombre de guardado no válido")?;
    let raiz = j.raices.iter().find(|r| r.0 == etq).map(|r| &r.1).ok_or("Nombre de guardado no válido")?;
    if rel.is_empty() || rel.contains("..") || rel.contains(':') || rel.starts_with(['/', '\\']) {
        return Err("Nombre de guardado no válido".into());
    }
    let p = raiz.join(rel);
    let (Ok(a), Ok(b)) = (p.canonicalize(), raiz.canonicalize()) else {
        return Err("No encuentro ese guardado; vuelve a abrir la lista".into());
    };
    if !a.starts_with(&b) {
        return Err("Nombre de guardado no válido".into());
    }
    Ok(p)
}

// ───────── formatos ─────────

#[derive(Clone, Copy, PartialEq, Debug)]
enum Enc {
    Utf8,
    Utf8Bom,
    Utf16,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Capa {
    Gzip,
    Base64(Enc),
    /// escape() de JavaScript (partidas .sav de TyranoScript).
    Url,
}

#[derive(Debug)]
enum Doc {
    /// lineas: un JSON por línea (Godot: store_line(JSON.stringify(...))); v es entonces una lista.
    Json { v: Value, bonito: bool, lineas: bool },
    Xml(String),
    /// .ini de GameMaker o ConfigFile de Godot: líneas clave=número.
    Ini(String),
    /// Partida binaria: cada número se cambia en su sitio (mismo largo).
    Bin { formato: &'static str, bytes: Vec<u8>, datos: Vec<Dato> },
}

const GVAS: &str = "Unreal (GVAS)";
const GODOT: &str = "Godot binario";
const NRBF: &str = ".NET BinaryFormatter";

fn binario(b: &[u8]) -> Option<Doc> {
    let (formato, datos) = if b.starts_with(b"GVAS") {
        (GVAS, gvas::leer(b)?)
    } else if b.starts_with(nrbf::CABECERA) {
        (NRBF, nrbf::leer(b)?)
    } else {
        (GODOT, godot_var::leer(b)?)
    };
    Some(Doc::Bin { formato, bytes: b.to_vec(), datos })
}

#[derive(Debug)]
struct Abierto {
    capas: Vec<Capa>,
    enc: Enc,
    doc: Doc,
}

fn texto_de(b: &[u8]) -> Option<(String, Enc)> {
    if let Some(r) = b.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8(r.to_vec()).ok().map(|s| (s, Enc::Utf8Bom));
    }
    if let Some(r) = b.strip_prefix(&[0xFF, 0xFE]) {
        if r.len() % 2 != 0 {
            return None;
        }
        let u: Vec<u16> = r.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16(&u).ok().map(|s| (s, Enc::Utf16));
    }
    let s = String::from_utf8(b.to_vec()).ok()?;
    // Texto de verdad: casi sin caracteres de control.
    let raros = s.chars().filter(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')).count();
    (raros * 50 <= s.chars().count()).then_some((s, Enc::Utf8))
}

fn bytes_de(s: &str, e: Enc) -> Vec<u8> {
    match e {
        Enc::Utf8 => s.as_bytes().to_vec(),
        Enc::Utf8Bom => [&[0xEF, 0xBB, 0xBF][..], s.as_bytes()].concat(),
        Enc::Utf16 => {
            let mut v = vec![0xFF, 0xFE];
            s.encode_utf16().for_each(|u| v.extend_from_slice(&u.to_le_bytes()));
            v
        }
    }
}

fn es_base64(t: &str) -> bool {
    t.len() >= 16
        && t.len() % 4 == 0
        && t.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'='))
}

fn gunzip(b: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(b).take(MAX_ARCHIVO * 4).read_to_end(&mut out).ok()?;
    Some(out)
}

static XML_HOJA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"<([A-Za-z_][\w.:-]*)(?:\s[^<>]*)?>\s*(-?\d+(?:\.\d+)?(?:[eE][-+]?\d+)?|true|false)\s*</([A-Za-z_][\w.:-]*)>").unwrap()
});

/// Quita capas (gzip, base64) hasta llegar a JSON o XML. Err = qué es, para explicarlo.
fn abrir(bytes: &[u8]) -> Result<Abierto, &'static str> {
    let mut capas = Vec::new();
    let mut b = bytes.to_vec();
    for _ in 0..4 {
        if b.starts_with(&[0x1f, 0x8b]) {
            b = gunzip(&b).ok_or("comprimido dañado")?;
            capas.push(Capa::Gzip);
            continue;
        }
        if let Some(doc) = binario(&b) {
            return Ok(Abierto { capas, enc: Enc::Utf8, doc });
        }
        let Some((texto, enc)) = texto_de(&b) else {
            return Err(if entropia(&b) > 7.2 { "cifrado" } else { "binario" });
        };
        let t = texto.trim();
        if t.starts_with('{') || t.starts_with('[') {
            if let Ok(v) = serde_json::from_str::<Value>(t) {
                return Ok(Abierto { capas, enc, doc: Doc::Json { v, bonito: t.contains('\n'), lineas: false } });
            }
            let lineas: Result<Vec<Value>, _> = t.lines().filter(|l| !l.trim().is_empty()).map(serde_json::from_str::<Value>).collect();
            match lineas {
                Ok(l) if l.len() > 1 => return Ok(Abierto { capas, enc, doc: Doc::Json { v: Value::Array(l), bonito: false, lineas: true } }),
                // Un .ini empieza con [sección]: se mira abajo.
                _ if !t.starts_with('[') || !INI_LINEA.is_match(t) => return Err("texto"),
                _ => {}
            }
        }
        if t.len() > 3 && (t[..3].eq_ignore_ascii_case("%7B") || t[..3].eq_ignore_ascii_case("%5B")) {
            b = js_unescape(t).ok_or("texto")?.into_bytes();
            capas.push(Capa::Url);
            continue;
        }
        if t.starts_with('<') && XML_HOJA.is_match(t) {
            return Ok(Abierto { capas, enc, doc: Doc::Xml(texto) });
        }
        if !t.starts_with('<') && INI_LINEA.is_match(t) {
            return Ok(Abierto { capas, enc, doc: Doc::Ini(texto) });
        }
        if es_base64(t) {
            match base64::engine::general_purpose::STANDARD.decode(t) {
                Ok(d) => {
                    b = d;
                    capas.push(Capa::Base64(enc));
                    continue;
                }
                Err(_) => return Err("texto"),
            }
        }
        return Err("texto");
    }
    Err("binario")
}

fn cerrar(a: &Abierto) -> Result<Vec<u8>, String> {
    let texto = match &a.doc {
        Doc::Json { v: Value::Array(l), lineas: true, .. } => {
            l.iter().map(|x| serde_json::to_string(x).map(|t| t + "\n")).collect::<Result<String, _>>().map_err(|e| e.to_string())?
        }
        Doc::Json { v, bonito: true, .. } => serde_json::to_string_pretty(v).map_err(|e| e.to_string())?,
        Doc::Json { v, .. } => serde_json::to_string(v).map_err(|e| e.to_string())?,
        Doc::Xml(s) | Doc::Ini(s) => s.clone(),
        Doc::Bin { .. } => String::new(),
    };
    let mut b = match &a.doc {
        Doc::Bin { bytes, .. } => bytes.clone(),
        _ => bytes_de(&texto, a.enc),
    };
    for c in a.capas.iter().rev() {
        b = match c {
            Capa::Base64(e) => bytes_de(&base64::engine::general_purpose::STANDARD.encode(&b), *e),
            Capa::Url => js_escape(&String::from_utf8(b).map_err(|e| e.to_string())?).into_bytes(),
            Capa::Gzip => {
                let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
                z.write_all(&b).map_err(|e| e.to_string())?;
                z.finish().map_err(|e| e.to_string())?
            }
        };
    }
    Ok(b)
}

fn entropia(b: &[u8]) -> f64 {
    if b.is_empty() {
        return 0.0;
    }
    let mut n = [0usize; 256];
    b.iter().for_each(|&x| n[x as usize] += 1);
    let t = b.len() as f64;
    n.iter().filter(|&&c| c > 0).map(|&c| { let p = c as f64 / t; -p * p.log2() }).sum()
}

/// Nombre corto del formato para la lista, y si se puede abrir.
fn clasificar(b: &[u8], nombre: &str) -> (&'static str, bool) {
    let es3 = nombre.to_lowercase().ends_with(".es3");
    match abrir(b) {
        Ok(a) => match a.doc {
            Doc::Xml(_) => ("XML", true),
            Doc::Ini(_) => ("INI", true),
            Doc::Bin { formato, .. } => (formato, true),
            Doc::Json { .. } if a.capas.contains(&Capa::Url) => ("Tyrano", true),
            Doc::Json { lineas: true, .. } => ("JSON por líneas", true),
            Doc::Json { .. } if es3 => ("Easy Save 3", true),
            Doc::Json { .. } if a.capas.contains(&Capa::Gzip) => ("JSON comprimido", true),
            Doc::Json { .. } if !a.capas.is_empty() => ("JSON en base64", true),
            Doc::Json { .. } => ("JSON", true),
        },
        Err("cifrado") if es3 => ("Easy Save 3 cifrado", false),
        Err("cifrado") => ("cifrado", false),
        Err("texto") => ("texto", false),
        Err(_) => ("binario", false),
    }
}

fn no_editable(archivo: &str, que: &str) -> String {
    let n = archivo.split_once('/').map(|x| x.1).unwrap_or(archivo);
    match que {
        "cifrado" if n.to_lowercase().ends_with(".es3") => format!("«{n}» es de Easy Save 3 y el juego lo cifra con su propia contraseña. REX no puede abrirlo sin ella, así que no lo toca."),
        "cifrado" => format!("«{n}» está cifrado por el juego. REX no puede abrirlo sin su clave, así que no lo toca."),
        "texto" => format!("«{n}» es texto, pero no es JSON ni XML que REX sepa editar. No se tocó."),
        _ => format!("«{n}» está en un formato binario que REX no sabe leer (propio del juego o de una versión nueva del motor), así que no lo toca."),
    }
}

// ───────── campos ─────────

struct Hoja {
    clave: String,
    partes: Vec<String>,
    valor: f64,
    entero: bool,
    si_no: bool,
}

fn escapar(s: &str) -> String {
    s.replace('~', "~0").replace('/', "~1")
}

/// ¿Un texto que es solo un número? ("500", "-2.5"). Los códigos como "007" no cuentan.
fn texto_numero(s: &str) -> Option<f64> {
    let t = s.strip_prefix('-').unwrap_or(s);
    let (ent, dec) = t.split_once('.').map_or((t, None), |(a, b)| (a, Some(b)));
    let cifras = |x: &str| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit());
    let vale = s.len() <= 15 && cifras(ent) && dec.is_none_or(cifras) && (ent == "0" || !ent.starts_with('0'));
    vale.then(|| s.parse().ok()).flatten()
}

/// El nombre de un elemento de una lista, por su campo hermano (name, id…).
fn nombre_de(x: &Value) -> Option<String> {
    let m = x.as_object()?;
    ["name", "nombre", "title", "key", "itemid", "id", "type"].iter().find_map(|quiero| {
        let (k, v) = m.iter().find(|(k, _)| k.eq_ignore_ascii_case(quiero))?;
        match v {
            Value::String(s) if !s.trim().is_empty() && s.chars().count() <= 40 => Some(s.trim().to_string()),
            Value::Number(n) if k.to_ascii_lowercase().ends_with("id") => Some(format!("id {n}")),
            _ => None,
        }
    })
}

fn hojas(v: &Value, ptr: &str, partes: &mut Vec<String>, out: &mut Vec<Hoja>) {
    if out.len() >= MAX_DATOS {
        return;
    }
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                if k == "__type" || k == "$type" {
                    continue;
                }
                partes.push(k.clone());
                hojas(x, &format!("{ptr}/{}", escapar(k)), partes, out);
                partes.pop();
            }
        }
        Value::Array(a) => {
            let mut usados: HashMap<String, usize> = HashMap::new();
            for (i, x) in a.iter().enumerate() {
                let nombre = match nombre_de(x) {
                    Some(n) => {
                        let veces = usados.entry(n.clone()).or_default();
                        *veces += 1;
                        if *veces > 1 {
                            format!("{n} #{veces}")
                        } else {
                            n
                        }
                    }
                    None => i.to_string(),
                };
                partes.push(nombre);
                hojas(x, &format!("{ptr}/{i}"), partes, out);
                partes.pop();
            }
        }
        Value::Number(n) => out.push(Hoja {
            clave: ptr.to_string(),
            partes: partes.clone(),
            valor: n.as_f64().unwrap_or(0.0),
            entero: n.is_i64() || n.is_u64(),
            si_no: false,
        }),
        Value::Bool(b) => out.push(Hoja { clave: ptr.to_string(), partes: partes.clone(), valor: *b as u8 as f64, entero: true, si_no: true }),
        Value::String(s) => {
            if let Some(x) = texto_numero(s) {
                out.push(Hoja { clave: ptr.to_string(), partes: partes.clone(), valor: x, entero: !s.contains('.'), si_no: false });
            } else if s.starts_with(['{', '[']) && !ptr.contains(DENTRO) {
                // Un JSON metido en un texto (solo un nivel).
                if let Ok(x) = serde_json::from_str::<Value>(s) {
                    hojas(&x, &format!("{ptr}{DENTRO}"), partes, out);
                }
            }
        }
        _ => {}
    }
}

/// Con miles de números, que no se quede fuera el dinero: los reconocidos + los primeros.
fn recortar<T>(v: Vec<T>, nombre: impl Fn(&T) -> &str) -> Vec<T> {
    v.into_iter()
        .enumerate()
        .filter(|(i, x)| *i < MAX_CAMPOS || crate::memoria::paquetes::categoria(nombre(x)).is_some())
        .map(|x| x.1)
        .collect()
}

/// El último nombre del camino ("value" no dice nada: se mira el de antes).
fn ultimo(partes: &[String]) -> &str {
    let mut it = partes.iter().rev();
    let u = it.next().map(String::as_str).unwrap_or("");
    if u == "value" {
        it.next().map(String::as_str).unwrap_or(u)
    } else {
        u
    }
}

fn a_campo(h: &Hoja, prefijo: &str, salta: usize) -> Campo {
    let mut todo: Vec<&str> = h.partes.iter().map(String::as_str).collect();
    // Easy Save 3 guarda {"oro":{"__type":"int","value":5}}: basta con «oro».
    if todo.len() > 1 && todo.last() == Some(&"value") {
        todo.pop();
    }
    let p = todo.get(salta..).unwrap_or(&[]);
    let nombre = if p.is_empty() { todo.join(" › ") } else { p.join(" › ") };
    let (min, max) = if h.si_no {
        (0.0, 1.0)
    } else {
        let tope = if h.entero { 2147483647.0 } else { 1e9 };
        let min = if h.valor < 0.0 { h.valor.min(-tope) } else { 0.0 };
        (min, (h.valor.abs() * 100.0).clamp(99999.0, tope).max(h.valor))
    };
    Campo {
        clave: format!("{prefijo}{}", h.clave),
        nombre: if h.si_no { format!("{nombre} (1 = sí, 0 = no)") } else { nombre },
        valor: h.valor,
        min,
        max,
        entero: h.entero,
    }
}

const EXPLICA: &str = "Números del guardado tal como los escribe el juego. REX no sabe qué significa cada uno: cambia solo los que reconozcas (dinero, nivel, vidas…). Usa «Buscar…» para encontrarlos.";

/// Secciones: una por cada grupo de arriba (jugador, inventario…), o una sola si hay demasiados.
fn secciones_json(v: &Value, prefijo: &str, titulo_base: &str) -> Vec<Seccion> {
    let mut hs = Vec::new();
    hojas(v, "", &mut Vec::new(), &mut hs);
    agrupar(&recortar(hs, |h| ultimo(&h.partes)), prefijo, titulo_base)
}

fn agrupar(hs: &[Hoja], prefijo: &str, titulo_base: &str) -> Vec<Seccion> {
    let mut grupos: Vec<(String, Vec<Campo>)> = Vec::new();
    for h in hs {
        let (g, salta) = if h.partes.len() > 1 { (h.partes[0].clone(), 1) } else { ("General".to_string(), 0) };
        let c = a_campo(h, prefijo, salta);
        match grupos.iter_mut().find(|x| x.0 == g) {
            Some(x) => x.1.push(c),
            None => grupos.push((g, vec![c])),
        }
    }
    if grupos.len() > 25 {
        let campos = hs.iter().map(|h| a_campo(h, prefijo, 0)).collect();
        return vec![Seccion { titulo: titulo_base.into(), explica: EXPLICA.into(), campos }];
    }
    grupos
        .into_iter()
        .map(|(g, campos)| Seccion { titulo: g, explica: EXPLICA.into(), campos })
        .collect()
}

/// Las partidas binarias: los límites de cada campo son los de su tipo.
fn secciones_bin(bytes: &[u8], datos: &[Dato]) -> Vec<Seccion> {
    let mut usados: HashMap<String, usize> = HashMap::new();
    let mut tipos = HashMap::new();
    let hs: Vec<Hoja> = datos
        .iter()
        .filter_map(|d| {
            let mut partes = d.nombre.clone();
            let veces = usados.entry(partes.join("/")).or_default();
            *veces += 1;
            if *veces > 1 {
                if let Some(u) = partes.last_mut() {
                    *u = format!("{u} #{veces}");
                }
            }
            let clave = format!("b:{}", d.pos);
            tipos.insert(clave.clone(), d.tipo);
            let si_no = matches!(d.tipo, super::binario::Tipo::Bool(_));
            Some(Hoja { clave, partes, valor: d.tipo.leer(bytes, d.pos)?, entero: d.tipo.entero(), si_no })
        })
        .collect();
    let mut secciones = agrupar(&recortar(hs, |h| ultimo(&h.partes)), "", "Valores");
    for c in secciones.iter_mut().flat_map(|s| &mut s.campos) {
        if let Some(t) = tipos.get(&c.clave) {
            let (min, max) = t.limites();
            c.min = c.min.max(min);
            c.max = c.max.min(max);
        }
    }
    secciones
}

fn aplicar_bin(bytes: &mut [u8], datos: &[Dato], cambios: &HashMap<String, f64>) -> Result<Vec<String>, String> {
    let mut hecho = Vec::new();
    for (k, n) in cambios {
        let d = k
            .strip_prefix("b:")
            .and_then(|x| x.parse::<usize>().ok())
            .and_then(|pos| datos.iter().find(|d| d.pos == pos))
            .ok_or("No encontré ese dato en la partida (¿el juego la cambió?)")?;
        let viejo = d.tipo.leer(bytes, d.pos).ok_or("Dato no válido")?;
        d.tipo.escribir(bytes, d.pos, *n).ok_or("Número no válido")?;
        let nuevo = d.tipo.leer(bytes, d.pos).ok_or("Dato no válido")?;
        if nuevo != viejo {
            hecho.push(format!("{}: {viejo} → {nuevo}", d.nombre.join(" › ")));
        }
    }
    Ok(hecho)
}

fn hojas_xml(s: &str) -> Vec<(usize, String, String)> {
    XML_HOJA
        .captures_iter(s)
        .filter(|c| c[1] == c[3])
        .enumerate()
        .map(|(i, c)| (i, c[1].to_string(), c[2].to_string()))
        .collect()
}

fn seccion_xml(s: &str) -> Vec<Seccion> {
    let mut vistos: HashMap<String, usize> = HashMap::new();
    let campos = recortar(hojas_xml(s), |x| &x.1)
        .into_iter()
        .map(|(i, tag, val)| {
            let n = vistos.entry(tag.clone()).or_default();
            *n += 1;
            let si_no = val == "true" || val == "false";
            let valor = if si_no { (val == "true") as u8 as f64 } else { val.parse().unwrap_or(0.0) };
            let h = Hoja {
                clave: format!("x:{i}"),
                partes: vec![if *n > 1 { format!("{tag} #{n}") } else { tag }],
                valor,
                entero: si_no || !val.contains(['.', 'e', 'E']),
                si_no,
            };
            a_campo(&h, "", 0)
        })
        .collect();
    vec![Seccion { titulo: "Valores".into(), explica: EXPLICA.into(), campos }]
}

fn num_json(actual: &Value, n: f64) -> Option<Value> {
    match actual {
        Value::Bool(_) => Some(Value::Bool(n != 0.0)),
        Value::Number(x) if x.is_i64() || x.is_u64() => Some(Value::from(n.round() as i64)),
        Value::Number(_) => serde_json::Number::from_f64(n).map(Value::Number),
        _ => None,
    }
}

fn fmt(v: &Value) -> String {
    v.to_string()
}

/// Cambia un número, también si está escrito como texto ("500" sigue siendo texto).
fn cambiar_hoja(x: &mut Value, n: f64) -> Option<(String, String)> {
    let viejo = fmt(x);
    let nuevo = match x {
        Value::String(s) => {
            texto_numero(s)?;
            Value::String(match s.split_once('.') {
                Some((_, dec)) => format!("{:.*}", dec.len(), n), // mismos decimales
                None if n.fract() == 0.0 => format!("{}", n as i64),
                None => n.to_string(),
            })
        }
        _ => num_json(x, n)?,
    };
    let despues = fmt(&nuevo);
    *x = nuevo;
    Some((viejo, despues))
}

fn aplicar_json(v: &mut Value, cambios: &[(&str, f64)]) -> Result<Vec<String>, String> {
    let mut hecho = Vec::new();
    for (clave, n) in cambios {
        let falta = || format!("No encontré {} en el guardado (¿el juego lo cambió?)", clave.replace(DENTRO, ""));
        let (antes, despues) = match clave.split_once(DENTRO) {
            Some((fuera, dentro)) => {
                let Some(Value::String(s)) = v.pointer_mut(fuera) else { return Err(falta()) };
                let mut interior: Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
                let r = cambiar_hoja(interior.pointer_mut(dentro).ok_or_else(falta)?, *n).ok_or_else(falta)?;
                *s = if s.contains('\n') { serde_json::to_string_pretty(&interior) } else { serde_json::to_string(&interior) }.map_err(|e| e.to_string())?;
                r
            }
            None => cambiar_hoja(v.pointer_mut(clave).ok_or_else(falta)?, *n).ok_or_else(falta)?,
        };
        if antes != despues {
            hecho.push(format!("{}: {antes} → {despues}", clave.replace(DENTRO, "").trim_start_matches('/').replace('/', " › ")));
        }
    }
    Ok(hecho)
}

fn aplicar_xml(s: &str, cambios: &HashMap<String, f64>) -> Result<(String, Vec<String>), String> {
    let mut quiero: HashMap<usize, f64> = HashMap::new();
    for (k, n) in cambios {
        let i = k.strip_prefix("x:").and_then(|x| x.parse().ok()).ok_or("Cambio no válido")?;
        quiero.insert(i, *n);
    }
    let mut hecho = Vec::new();
    let mut out = String::with_capacity(s.len());
    let mut ultimo = 0;
    let mut i = 0;
    for c in XML_HOJA.captures_iter(s) {
        if c[1] != c[3] {
            continue;
        }
        if let Some(n) = quiero.get(&i) {
            let m = c.get(2).unwrap();
            let viejo = m.as_str();
            let nuevo = if viejo == "true" || viejo == "false" {
                (*n != 0.0).to_string()
            } else if viejo.contains(['.', 'e', 'E']) {
                n.to_string()
            } else {
                (n.round() as i64).to_string()
            };
            if nuevo != viejo {
                hecho.push(format!("{}: {viejo} → {nuevo}", &c[1]));
            }
            out.push_str(&s[ultimo..m.start()]);
            out.push_str(&nuevo);
            ultimo = m.end();
        }
        i += 1;
    }
    out.push_str(&s[ultimo..]);
    Ok((out, hecho))
}

// ───────── .ini / ConfigFile ─────────

/// clave = número (GameMaker lo pone entre comillas: oro="120.000000").
static INI_LINEA: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?m)^[ \t]*([^=;#\[\]\r\n]+?)[ \t]*=[ \t]*"?(-?\d+(?:\.\d+)?|true|false)"?[ \t]*\r?$"#).unwrap());
static INI_SECCION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^[ \t]*\[([^\]\r\n]+)\][ \t]*\r?$").unwrap());

/// (índice, «sección › clave», valor) de cada línea con número o sí/no.
fn hojas_ini(s: &str) -> Vec<(usize, String, String)> {
    let secciones: Vec<(usize, String)> = INI_SECCION.captures_iter(s).map(|c| (c.get(0).unwrap().start(), c[1].trim().to_string())).collect();
    INI_LINEA
        .captures_iter(s)
        .enumerate()
        .map(|(i, c)| {
            let pos = c.get(0).unwrap().start();
            let sec = secciones.iter().rev().find(|x| x.0 < pos).map(|x| x.1.as_str());
            let k = c[1].trim().trim_matches('"');
            (i, sec.map_or(k.to_string(), |x| format!("{x} › {k}")), c[2].to_string())
        })
        .collect()
}

fn seccion_ini(s: &str) -> Vec<Seccion> {
    let campos = recortar(hojas_ini(s), |x| x.1.rsplit(" › ").next().unwrap_or(&x.1))
        .into_iter()
        .map(|(i, nombre, val)| {
            let si_no = val == "true" || val == "false";
            let valor = if si_no { (val == "true") as u8 as f64 } else { val.parse().unwrap_or(0.0) };
            // GameMaker guarda todo como decimal (120.000000) aunque sea entero.
            let entero = si_no || !val.contains('.') || val.trim_end_matches('0').ends_with('.');
            a_campo(&Hoja { clave: format!("i:{i}"), partes: vec![nombre], valor, entero, si_no }, "", 0)
        })
        .collect();
    vec![Seccion { titulo: "Valores".into(), explica: EXPLICA.into(), campos }]
}

fn aplicar_ini(s: &str, cambios: &HashMap<String, f64>) -> Result<(String, Vec<String>), String> {
    let mut quiero: HashMap<usize, f64> = HashMap::new();
    for (k, n) in cambios {
        quiero.insert(k.strip_prefix("i:").and_then(|x| x.parse().ok()).ok_or("Cambio no válido")?, *n);
    }
    let (mut out, mut ultimo, mut hecho) = (String::with_capacity(s.len()), 0, Vec::new());
    for (i, c) in INI_LINEA.captures_iter(s).enumerate() {
        let Some(n) = quiero.get(&i) else { continue };
        let m = c.get(2).unwrap();
        let viejo = m.as_str();
        let nuevo = if viejo == "true" || viejo == "false" {
            (*n != 0.0).to_string()
        } else if let Some((_, dec)) = viejo.split_once('.') {
            format!("{:.*}", dec.len(), n) // mismo número de decimales que tenía
        } else {
            (n.round() as i64).to_string()
        };
        if nuevo != viejo {
            hecho.push(format!("{}: {viejo} → {nuevo}", c[1].trim()));
        }
        out.push_str(&s[ultimo..m.start()]);
        out.push_str(&nuevo);
        ultimo = m.end();
    }
    out.push_str(&s[ultimo..]);
    Ok((out, hecho))
}

// ───────── escape() de JavaScript (Tyrano) ─────────

fn js_escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len() * 2);
    for u in s.encode_utf16() {
        match u {
            0x30..=0x39 | 0x41..=0x5A | 0x61..=0x7A => o.push(u as u8 as char),
            _ if b"@*_+-./".contains(&(u as u8)) && u < 0x80 => o.push(u as u8 as char),
            0..=0xFF => o.push_str(&format!("%{u:02X}")),
            _ => o.push_str(&format!("%u{u:04X}")),
        }
    }
    o
}

fn js_unescape(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let (mut i, mut u) = (0, Vec::with_capacity(s.len()));
    while i < b.len() {
        if b[i] == b'%' && b.get(i + 1) == Some(&b'u') {
            u.push(u16::from_str_radix(s.get(i + 2..i + 6)?, 16).ok()?);
            i += 6;
        } else if b[i] == b'%' {
            u.push(u16::from_str_radix(s.get(i + 1..i + 3)?, 16).ok()?);
            i += 3;
        } else {
            u.push(b[i] as u16);
            i += 1;
        }
    }
    String::from_utf16(&u).ok()
}

// ───────── PlayerPrefs (registro) ─────────

const REG_BINARY: u32 = 3;
const REG_DWORD: u32 = 4;

/// Unity añade "_h<número>" al nombre de cada clave.
fn nombre_pref(n: &str) -> &str {
    match n.rsplit_once("_h") {
        Some((a, b)) if !b.is_empty() && b.bytes().all(|c| c.is_ascii_digit()) => a,
        _ => n,
    }
}

fn pref_interna(n: &str) -> bool {
    let l = n.to_lowercase();
    l.starts_with("unity") || l.starts_with("screenmanager") || l.starts_with("unityselectmonitor")
}

fn texto_pref(d: &[u8]) -> Option<String> {
    String::from_utf8(d.strip_suffix(&[0]).unwrap_or(d).to_vec()).ok()
}

fn prefs_utiles(j: &Juego) -> Vec<(String, u32, Vec<u8>)> {
    if j.empresa.is_empty() {
        return Vec::new();
    }
    reg::leer(&j.clave_registro()).into_iter().filter(|(n, _, _)| !pref_interna(n)).collect()
}

fn ficha_prefs(j: &Juego) -> Result<Ficha, String> {
    let prefs = prefs_utiles(j);
    let mut numeros = Vec::new();
    let mut secciones = Vec::new();
    for (n, t, d) in &prefs {
        let corto = nombre_pref(n).to_string();
        match (t, d.len()) {
            (&REG_DWORD, 4) => numeros.push(Hoja {
                clave: format!("r:{n}"),
                partes: vec![corto],
                valor: i32::from_le_bytes(d[..4].try_into().unwrap()) as f64,
                entero: true,
                si_no: false,
            }),
            (&REG_DWORD, 8) => numeros.push(Hoja {
                clave: format!("r:{n}"),
                partes: vec![corto],
                valor: f64::from_le_bytes(d[..8].try_into().unwrap()),
                entero: false,
                si_no: false,
            }),
            (&REG_BINARY, _) => {
                // Muchos juegos guardan la partida entera como JSON dentro de un texto.
                let Some(s) = texto_pref(d) else { continue };
                let t = s.trim();
                if t.starts_with('{') || t.starts_with('[') {
                    if let Ok(v) = serde_json::from_str::<Value>(t) {
                        for mut sec in secciones_json(&v, &format!("r:{n}#"), &corto) {
                            sec.titulo = if sec.titulo == corto { corto.clone() } else { format!("{corto} · {}", sec.titulo) };
                            secciones.push(sec);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if !numeros.is_empty() {
        let campos = numeros.iter().map(|h| a_campo(h, "", 0)).collect();
        secciones.insert(0, Seccion {
            titulo: "PlayerPrefs".into(),
            explica: format!("Valores que el juego guarda en el registro de Windows (HKCU\\{}). {EXPLICA}", j.clave_registro()),
            campos,
        });
    }
    if secciones.is_empty() {
        return Err("En los PlayerPrefs de este juego no hay números que se puedan cambiar.".into());
    }
    Ok(Ficha { perfil: format!("Unity · {} (PlayerPrefs)", j.producto), secciones: con_comunes(secciones) })
}

fn ms() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0)
}

/// ¿Este juego guarda algo útil en el registro de Windows?
pub fn hay_prefs(j: &Juego) -> bool {
    j.dir_copias_prefs().is_some() && !prefs_utiles(j).is_empty()
}

/// Copia de todo lo del juego en el registro («Deshacer último» la vuelve a poner).
pub fn copiar_prefs(j: &Juego) -> Result<PathBuf, String> {
    copiar_prefs_de(j, &prefs_utiles(j))
}

fn copiar_prefs_de(j: &Juego, prefs: &[(String, u32, Vec<u8>)]) -> Result<PathBuf, String> {
    let dir = j.dir_copias_prefs().ok_or("No sé dónde dejar la copia de seguridad")?.join("rex_copias");
    fs::create_dir_all(&dir).map_err(|e| format!("No pude hacer la copia de seguridad: {e}"))?;
    let copia = dir.join(format!("{PREFS}.{:016}.bak", ms()));
    fs::write(&copia, serde_json::to_vec_pretty(&prefs_a_json(prefs)).unwrap_or_default())
        .map_err(|e| format!("No pude hacer la copia de seguridad: {e}"))?;
    rpgmaker::podar(&dir, PREFS, rpgmaker::COPIAS_MAX);
    Ok(copia)
}

fn guardar_prefs(j: &Juego, cambios: &HashMap<String, f64>) -> Result<(Vec<String>, PathBuf), String> {
    let prefs = prefs_utiles(j);
    // Copia de todo lo del juego en el registro, antes de tocar nada.
    let copia = copiar_prefs_de(j, &prefs)?;
    // Agrupa por valor del registro.
    let mut por_valor: HashMap<&str, Vec<(&str, f64)>> = HashMap::new();
    for (k, n) in cambios {
        let resto = k.strip_prefix("r:").ok_or("Cambio no válido")?;
        let (valor, ptr) = match resto.split_once("#/") {
            Some((v, p)) => (v, &p[..]),
            None => (resto, ""),
        };
        por_valor.entry(valor).or_default().push((ptr, *n));
    }
    let mut hecho = Vec::new();
    let mut escribir = Vec::new();
    for (valor, cs) in por_valor {
        let (n, t, d) = prefs.iter().find(|p| p.0 == valor).ok_or_else(|| format!("{valor} ya no está en el registro"))?;
        let corto = nombre_pref(n);
        match (*t, d.len(), cs[0].0) {
            (REG_DWORD, 4, "") => {
                let viejo = i32::from_le_bytes(d[..4].try_into().unwrap());
                let nuevo = cs[0].1.round().clamp(i32::MIN as f64, i32::MAX as f64) as i32;
                if nuevo != viejo {
                    hecho.push(format!("{corto}: {viejo} → {nuevo}"));
                    escribir.push((n.clone(), *t, nuevo.to_le_bytes().to_vec()));
                }
            }
            (REG_DWORD, 8, "") => {
                let viejo = f64::from_le_bytes(d[..8].try_into().unwrap());
                if cs[0].1 != viejo {
                    hecho.push(format!("{corto}: {viejo} → {}", cs[0].1));
                    escribir.push((n.clone(), *t, cs[0].1.to_le_bytes().to_vec()));
                }
            }
            (REG_BINARY, _, _) => {
                let s = texto_pref(d).ok_or("Texto del registro no válido")?;
                let mut v: Value = serde_json::from_str(s.trim()).map_err(|e| e.to_string())?;
                let ptrs: Vec<(String, f64)> = cs.iter().map(|(p, x)| (format!("/{p}"), *x)).collect();
                let refs: Vec<(&str, f64)> = ptrs.iter().map(|(p, x)| (p.as_str(), *x)).collect();
                let h = aplicar_json(&mut v, &refs)?;
                if !h.is_empty() {
                    hecho.extend(h.into_iter().map(|x| format!("{corto} › {x}")));
                    let mut b = serde_json::to_string(&v).map_err(|e| e.to_string())?.into_bytes();
                    if d.ends_with(&[0]) {
                        b.push(0);
                    }
                    escribir.push((n.clone(), *t, b));
                }
            }
            _ => return Err(format!("{corto}: tipo de valor que REX no sabe cambiar")),
        }
    }
    if hecho.is_empty() {
        let _ = fs::remove_file(&copia);
        return Err("No hay cambios que guardar".into());
    }
    let clave = j.clave_registro();
    for (n, t, b) in &escribir {
        reg::poner(&clave, n, *t, b)?;
    }
    Ok((hecho, copia))
}

fn prefs_a_json(prefs: &[(String, u32, Vec<u8>)]) -> Vec<Value> {
    prefs.iter().map(|(n, t, d)| serde_json::json!({"n": n, "t": t, "d": base64::engine::general_purpose::STANDARD.encode(d)})).collect()
}

/// Lo que el juego guarda en el registro, para las partidas con nombre.
pub fn sacar_prefs(j: &Juego) -> Vec<Value> {
    prefs_a_json(&prefs_utiles(j))
}

/// Vuelve a escribir en el registro lo que dio `sacar_prefs`.
pub fn poner_prefs(j: &Juego, lista: &[Value]) -> Result<(), String> {
    let clave = j.clave_registro();
    for x in lista {
        let (Some(n), Some(t), Some(d)) = (x["n"].as_str(), x["t"].as_u64(), x["d"].as_str()) else { continue };
        let d = base64::engine::general_purpose::STANDARD.decode(d).map_err(|e| e.to_string())?;
        reg::poner(&clave, n, t as u32, &d)?;
    }
    Ok(())
}

pub fn deshacer_prefs(j: &Juego) -> Result<String, String> {
    let dir = j.dir_copias_prefs().ok_or("No hay copias")?;
    let c = rpgmaker::ultima_copia(&dir, PREFS).ok_or("No hay copias de los PlayerPrefs")?;
    let lista: Vec<Value> = serde_json::from_slice(&fs::read(&c).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    poner_prefs(j, &lista)?;
    fs::remove_file(&c).map_err(|e| e.to_string())?;
    Ok("Los PlayerPrefs volvieron a como estaban antes del último cambio.".into())
}

/// Pone delante una pestaña «⭐ Lo más común» con dinero, vida, nivel… en palabras sencillas,
/// para no tener que buscar entre cientos de números. Son los mismos datos (misma clave).
pub(super) fn con_comunes(mut secciones: Vec<Seccion>) -> Vec<Seccion> {
    let mut comunes: Vec<(usize, Campo)> = secciones
        .iter()
        .flat_map(|s| &s.campos)
        // En RPG Maker (facil.rs), objetos, habilidades e interruptores ya tienen su sección.
        .filter(|c| !["obj:", "hab:", "int:"].iter().any(|k| c.clave.starts_with(k)))
        .filter_map(|c| {
            let ultimo = c.nombre.rsplit(" › ").next().unwrap_or(&c.nombre);
            let (icono, sencillo) = crate::memoria::paquetes::categoria(ultimo)?;
            Some((crate::memoria::paquetes::orden(icono), Campo { nombre: format!("{icono} {sencillo} · {}", c.nombre), ..c.clone() }))
        })
        .collect();
    comunes.sort_by_key(|c| c.0); // dinero y vida primero, aunque haya cientos de otros
    let comunes: Vec<Campo> = comunes.into_iter().take(80).map(|c| c.1).collect();
    if !comunes.is_empty() && secciones.iter().map(|s| s.campos.len()).sum::<usize>() > comunes.len() {
        secciones.insert(
            0,
            Seccion {
                titulo: "⭐ Lo más común".into(),
                explica: "Lo que REX reconoce por su nombre: dinero, vida, nivel, experiencia… Cambia el número y pulsa «Guardar cambios». REX guarda una copia antes y puedes volver atrás con «Deshacer».".into(),
                campos: comunes,
            },
        );
    }
    secciones
}

// ───────── lo que usa mod.rs ─────────

pub fn ficha(j: &Juego, archivo: &str) -> Result<Ficha, String> {
    if archivo == PREFS {
        return ficha_prefs(j);
    }
    let p = ruta(j, archivo)?;
    let a = abrir(&fs::read(&p).map_err(|e| e.to_string())?).map_err(|q| no_editable(archivo, q))?;
    let nombre = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let secciones = match &a.doc {
        Doc::Json { v, .. } => secciones_json(v, "", "Valores"),
        Doc::Xml(s) => seccion_xml(s),
        Doc::Ini(s) => seccion_ini(s),
        Doc::Bin { bytes, datos, .. } => secciones_bin(bytes, datos),
    };
    if secciones.iter().all(|s| s.campos.is_empty()) {
        return Err(format!("En «{nombre}» no hay números que se puedan cambiar."));
    }
    Ok(Ficha { perfil: format!("{} · {} ({nombre})", j.motor, j.producto), secciones: con_comunes(secciones) })
}

/// Guarda los cambios. Devuelve lo hecho, la copia y la ruta del archivo (None si es el registro).
pub fn guardar(j: &Juego, archivo: &str, cambios: &HashMap<String, f64>) -> Result<(Vec<String>, PathBuf, Option<PathBuf>), String> {
    if archivo == PREFS {
        return guardar_prefs(j, cambios).map(|(h, c)| (h, c, None));
    }
    let p = ruta(j, archivo)?;
    let mut a = abrir(&fs::read(&p).map_err(|e| e.to_string())?).map_err(|q| no_editable(archivo, q))?;
    let hecho = match &mut a.doc {
        Doc::Json { v, .. } => {
            let cs: Vec<(&str, f64)> = cambios.iter().map(|(k, n)| (k.as_str(), *n)).collect();
            aplicar_json(v, &cs)?
        }
        Doc::Xml(s) => {
            let (nuevo, h) = aplicar_xml(s, cambios)?;
            *s = nuevo;
            h
        }
        Doc::Ini(s) => {
            let (nuevo, h) = aplicar_ini(s, cambios)?;
            *s = nuevo;
            h
        }
        Doc::Bin { bytes, datos, .. } => aplicar_bin(bytes, datos, cambios)?,
    };
    if hecho.is_empty() {
        return Err("No hay cambios que guardar".into());
    }
    let bytes = cerrar(&a)?;
    // Comprobar que se vuelve a leer igual antes de tocar el guardado.
    let ok = match (abrir(&bytes), &a.doc) {
        (Ok(Abierto { doc: Doc::Json { v: b, .. }, .. }), Doc::Json { v, .. }) => &b == v,
        (Ok(Abierto { doc: Doc::Xml(b), .. }), Doc::Xml(s)) | (Ok(Abierto { doc: Doc::Ini(b), .. }), Doc::Ini(s)) => &b == s,
        (Ok(Abierto { doc: Doc::Bin { bytes: b, .. }, .. }), Doc::Bin { bytes, .. }) => &b == bytes,
        _ => false,
    };
    if !ok {
        return Err("La comprobación final falló; no se tocó el guardado".into());
    }
    let dir = p.parent().ok_or("Ruta no válida")?;
    let copia = rpgmaker::copia(dir, &p)?;
    let tmp = p.with_extension("rextmp");
    super::escribir_tmp(&tmp, &bytes)?;
    super::reemplazar(&tmp, &p)?;
    // Releer del disco: si no quedó lo escrito, vuelve la copia.
    if fs::read(&p).ok().as_deref() != Some(&bytes[..]) {
        super::volver_a_copia(&copia, &p)?;
        return Err("Lo escrito no quedó igual en el disco (¿el juego estaba guardando?). Dejé la partida como estaba.".into());
    }
    Ok((hecho, copia, Some(p)))
}

/// Si la partida lleva una firma o suma de control, el juego puede rechazar el cambio.
pub fn aviso_firma(j: &Juego, archivo: &str) -> Option<String> {
    let a = abrir(&fs::read(ruta(j, archivo).ok()?).ok()?).ok()?;
    let Doc::Json { v, .. } = a.doc else { return None };
    fn firma(v: &Value, nivel: u8) -> bool {
        v.as_object().is_some_and(|m| {
            m.iter().any(|(k, x)| {
                let k = k.to_ascii_lowercase();
                ["hash", "checksum", "md5", "sha", "signature", "crc"].iter().any(|f| {
                    k == *f || (k.ends_with(f) && f.len() > 3) || (k.starts_with(f) && f.len() > 3) || k.strip_prefix(f).is_some_and(|r| r.bytes().all(|c| c.is_ascii_digit()))
                }) || (nivel < 2 && firma(x, nivel + 1))
            })
        })
    }
    firma(&v, 1).then(|| "Ojo: esta partida lleva una firma o suma de control y el juego puede rechazarla. Si pasa, pulsa «Deshacer».".into())
}

// ───────── registro de Windows ─────────

#[cfg(windows)]
mod reg {
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegEnumValueW, RegOpenKeyExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE,
    };

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(Some(0)).collect()
    }

    pub fn leer(clave: &str) -> Vec<(String, u32, Vec<u8>)> {
        let mut out = Vec::new();
        unsafe {
            let mut k: HKEY = std::ptr::null_mut();
            if RegOpenKeyExW(HKEY_CURRENT_USER, w(clave).as_ptr(), 0, KEY_READ, &mut k) != 0 {
                return out;
            }
            let mut nombre = vec![0u16; 16384];
            let mut datos = vec![0u8; 4 << 20];
            let mut i = 0u32;
            while out.len() < 5000 {
                let mut nl = nombre.len() as u32;
                let mut dl = datos.len() as u32;
                let mut tipo = 0u32;
                let r = RegEnumValueW(k, i, nombre.as_mut_ptr(), &mut nl, std::ptr::null(), &mut tipo, datos.as_mut_ptr(), &mut dl);
                i += 1;
                match r {
                    0 => out.push((String::from_utf16_lossy(&nombre[..nl as usize]), tipo, datos[..dl as usize].to_vec())),
                    234 => continue, // ERROR_MORE_DATA: valor enorme, se salta
                    _ => break,
                }
            }
            RegCloseKey(k);
        }
        out
    }

    pub fn poner(clave: &str, nombre: &str, tipo: u32, datos: &[u8]) -> Result<(), String> {
        unsafe {
            let mut k: HKEY = std::ptr::null_mut();
            if RegOpenKeyExW(HKEY_CURRENT_USER, w(clave).as_ptr(), 0, KEY_SET_VALUE, &mut k) != 0 {
                return Err("No pude abrir los PlayerPrefs del juego en el registro".into());
            }
            let r = RegSetValueExW(k, w(nombre).as_ptr(), 0, tipo, datos.as_ptr(), datos.len() as u32);
            RegCloseKey(k);
            if r != 0 {
                return Err(format!("No pude escribir {nombre} en el registro (error {r})"));
            }
        }
        Ok(())
    }
}

#[cfg(not(windows))]
mod reg {
    pub fn leer(_clave: &str) -> Vec<(String, u32, Vec<u8>)> {
        Vec::new()
    }
    pub fn poner(_clave: &str, _nombre: &str, _tipo: u32, _datos: &[u8]) -> Result<(), String> {
        Err("Los PlayerPrefs del registro solo existen en Windows".into())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ini_tyrano_y_lineas() {
        // GameMaker: decimales con comillas, y se conservan
        let ini = "[jugador]\r\noro=\"120.000000\"\r\nnivel=3\r\nnombre=\"Ana\"\r\n";
        let a = abrir(ini.as_bytes()).unwrap();
        let Doc::Ini(s) = &a.doc else { panic!() };
        let c = &seccion_ini(s)[0].campos;
        assert_eq!(c.len(), 2);
        assert_eq!((c[0].nombre.as_str(), c[0].valor, c[0].entero), ("jugador › oro", 120.0, true));
        let (n, h) = aplicar_ini(s, &HashMap::from([("i:0".to_string(), 9999.0)])).unwrap();
        assert_eq!(n, ini.replace("120.000000", "9999.000000"));
        assert_eq!(h.len(), 1);
        // Tyrano: escape(JSON) con japonés
        let orig = r#"{"f":{"oro":5,"名前":"ユキ"}}"#;
        let sav = js_escape(orig);
        assert!(sav.starts_with("%7B%22f%22") && sav.contains("%u540D"));
        let mut a = abrir(sav.as_bytes()).unwrap();
        assert_eq!(a.capas, vec![Capa::Url]);
        let Doc::Json { v, .. } = &mut a.doc else { panic!() };
        aplicar_json(v, &[("/f/oro", 500.0)]).unwrap();
        let b = String::from_utf8(cerrar(&a).unwrap()).unwrap();
        assert_eq!(js_unescape(&b).unwrap(), orig.replace(":5", ":500"));
        // Godot: un JSON por línea
        let gd = "{\"oro\":10}\n{\"vida\":3.5}\n";
        let a = abrir(gd.as_bytes()).unwrap();
        assert!(matches!(a.doc, Doc::Json { lineas: true, .. }));
        assert_eq!(cerrar(&a).unwrap(), gd.as_bytes());
    }

    #[test]
    fn json_es3_gzip_base64_ida_y_vuelta() {
        let es3 = br#"{"oro":{"__type":"int","value":50},"vivo":{"__type":"bool","value":true},"vel":{"__type":"float","value":1.5}}"#;
        let a = abrir(es3).unwrap();
        let Doc::Json { v, .. } = &a.doc else { panic!() };
        let s = secciones_json(v, "", "Valores");
        let oro = s.iter().flat_map(|x| &x.campos).find(|c| c.clave == "/oro/value").unwrap();
        assert_eq!((oro.nombre.as_str(), oro.valor, oro.entero), ("oro", 50.0, true));
        // gzip + base64
        let mut z = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
        z.write_all(es3).unwrap();
        let b64 = base64::engine::general_purpose::STANDARD.encode(z.finish().unwrap());
        let mut a = abrir(b64.as_bytes()).unwrap();
        assert_eq!(a.capas, vec![Capa::Base64(Enc::Utf8), Capa::Gzip]);
        let Doc::Json { v, .. } = &mut a.doc else { panic!() };
        let h = aplicar_json(v, &[("/oro/value", 9999.0), ("/vivo/value", 0.0), ("/vel/value", 3.0)]).unwrap();
        assert_eq!(h.len(), 3);
        let b = cerrar(&a).unwrap();
        let Doc::Json { v: v2, .. } = abrir(&b).unwrap().doc else { panic!() };
        assert_eq!(v2["oro"]["value"], 9999);
        assert_eq!(v2["vivo"]["value"], false);
        assert_eq!(v2["vel"]["value"], 3.0);
    }

    #[test]
    fn xml_y_formatos_no_editables() {
        let x = "<?xml version=\"1.0\"?>\n<Save><Gold>100</Gold><Hp>12.5</Hp><Gold>7</Gold><Name>Ana</Name></Save>";
        let s = seccion_xml(x);
        assert_eq!(s[0].campos.len(), 3);
        assert_eq!(s[0].campos[2].nombre, "Gold #2");
        let (n, h) = aplicar_xml(x, &HashMap::from([("x:2".to_string(), 50.0)])).unwrap();
        assert!(n.contains("<Gold>100</Gold>") && n.contains("<Gold>50</Gold>"), "{n}");
        assert_eq!(h, vec!["Gold: 7 → 50"]);
        let ruido: Vec<u8> = (0..4096u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect();
        assert_eq!(clasificar(&ruido, "a.es3").0, "Easy Save 3 cifrado");
        assert_eq!(clasificar(b"\x00\x01\x00\x00\x00\xff\xff\xff\xff\x01\x00\x00\x00", "a.dat").0, "binario");
        assert!(no_editable("ll/a.es3", "cifrado").contains("Easy Save 3"));
    }

    #[test]
    fn nombres_y_rutas() {
        assert_eq!(nombre_pref("Coins_h2930112"), "Coins");
        assert_eq!(nombre_pref("my_hat"), "my_hat");
        let base = std::env::temp_dir().join(format!("rex_unity_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let data = base.join("Juego/Peach_Data");
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("app.info"), "Empresa\nPeach Hills").unwrap();
        fs::write(data.join("globalgamemanagers"), "x").unwrap();
        fs::create_dir_all(base.join("Juego/Saves/sub")).unwrap();
        fs::write(base.join("Juego/Saves/sub/slot1.json"), r#"{"p":{"oro":5}}"#).unwrap();
        let j = detectar(&base.join("Juego")).unwrap();
        assert_eq!((j.empresa.as_str(), j.producto.as_str()), ("Empresa", "Peach Hills"));
        let l = listar(&j);
        let g = l.iter().find(|g| g.archivo == "jg/sub/slot1.json").unwrap();
        assert!(g.titulo.ends_with("JSON"), "{}", g.titulo);
        assert!(ruta(&j, "jg/../../x").is_err());
        let (h, copia, _) = guardar(&j, "jg/sub/slot1.json", &HashMap::from([("/p/oro".to_string(), 99.0)])).unwrap();
        assert_eq!(h.len(), 1);
        assert!(copia.exists());
        assert!(fs::read_to_string(base.join("Juego/Saves/sub/slot1.json")).unwrap().contains("99"));
        super::super::volver_a_copia(&copia, &base.join("Juego/Saves/sub/slot1.json")).unwrap();
        assert!(!copia.exists());
        assert!(fs::read_to_string(base.join("Juego/Saves/sub/slot1.json")).unwrap().contains(":5"));
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn listas_con_nombre_textos_numero_y_json_dentro() {
        let t = r#"{"items":[{"name":"Poción","amount":3},{"name":"Poción","amount":4}],"vars":[{"key":"gold","value":5}],"money":"500","code":"007","blob":"{\"hp\":10}"}"#;
        let mut v: Value = serde_json::from_str(t).unwrap();
        let s = secciones_json(&v, "", "Valores");
        let c: Vec<(&str, &str)> = s.iter().flat_map(|x| &x.campos).map(|c| (c.clave.as_str(), c.nombre.as_str())).collect();
        assert_eq!(c.iter().map(|c| c.1).collect::<Vec<_>>(), ["Poción › amount", "Poción #2 › amount", "gold", "money", "hp"]);
        assert_eq!(c[0].0, "/items/0/amount");
        let blob = c[4].0.to_string();
        let h = aplicar_json(&mut v, &[("/money", 9999.0), (&blob, 77.0), ("/vars/0/value", 8.0)]).unwrap();
        assert_eq!(h, ["money: \"500\" → \"9999\"", "blob › hp: 10 → 77", "vars › 0 › value: 5 → 8"]);
        assert_eq!(v["money"], "9999");
        assert_eq!(v["blob"], "{\"hp\":77}");
    }

    #[test]
    fn el_dinero_no_queda_fuera_aunque_haya_miles() {
        let mut m = serde_json::Map::new();
        for i in 0..5000 {
            m.insert(format!("n{i}"), i.into());
        }
        m.insert("gold".into(), 1.into());
        let s = secciones_json(&Value::Object(m), "", "Valores");
        let c: Vec<_> = s.iter().flat_map(|x| &x.campos).collect();
        assert_eq!(c.len(), MAX_CAMPOS + 1);
        assert!(c.iter().any(|c| c.clave == "/gold"));
    }

    #[test]
    fn binarios_se_abren_cambian_y_cierran() {
        for (b, formato) in [
            (crate::cheats::gvas::pruebas::ejemplo(1), GVAS),
            (crate::cheats::godot_var::pruebas::ejemplo(), GODOT),
            (crate::cheats::nrbf::pruebas::ejemplo(), NRBF),
        ] {
            assert_eq!(clasificar(&b, "a.sav"), (formato, true));
            let mut a = abrir(&b).unwrap();
            assert_eq!(cerrar(&a).unwrap(), b);
            let Doc::Bin { bytes, datos, .. } = &mut a.doc else { panic!() };
            let s = secciones_bin(bytes, datos);
            let c = &s.iter().find(|s| s.titulo != "⭐ Lo más común").unwrap().campos[0];
            let h = aplicar_bin(bytes, datos, &HashMap::from([(c.clave.clone(), 123.0)])).unwrap();
            assert_eq!(h.len(), 1, "{formato}");
            assert_eq!(cerrar(&a).unwrap().len(), b.len());
        }
    }

    #[test]
    fn firma() {
        let base = std::env::temp_dir().join(format!("rex_firma_{}", std::process::id()));
        fs::create_dir_all(&base).unwrap();
        let j = Juego { empresa: String::new(), producto: "x".into(), raices: vec![("jg", base.clone())], motor: "Unity".into(), familia: "unity", solo_ext: None };
        for (t, si) in [(r#"{"gold":1,"checksum":"ab"}"#, true), (r#"{"d":{"saveHash":1}}"#, true), (r#"{"shadow":1,"shape":2}"#, false)] {
            fs::write(base.join("a.json"), t).unwrap();
            assert_eq!(aviso_firma(&j, "jg/a.json").is_some(), si, "{t}");
        }
        let _ = fs::remove_dir_all(&base);
    }
}
