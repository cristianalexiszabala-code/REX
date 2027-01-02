//! Godot 3 y 4. El .pck no se toca: un override.cfg al lado carga nuestro guion (rex_hd/rex_texturas.gd).
//! Las imágenes van empaquetadas, así que para verlas se abre el juego sin ventana una vez y él
//! mismo las deja en rex_hd/originales/ con su lista.json.
use crate::imagen::Modo;
use crate::juego::{suelto, Textura};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub const GUION3: &str = include_str!("../../src-tauri/recursos/rex_texturas3.gd");
pub const GUION4: &str = include_str!("../../src-tauri/recursos/rex_texturas4.gd");
const GUION: &str = "rex_hd/rex_texturas.gd";
const OVERRIDE: &str = "override.cfg";
/// El override.cfg del juego tal como estaba antes de ponerle la línea.
const ANTES: &str = "rex_hd/override.antes";
pub const LINEA: &str = "REXTexturas=";

// ---- override.cfg, que también usa el traductor ----

/// El texto con la línea `nombre=` del autoload puesta.
pub fn con_linea(viejo: &str, linea: &str) -> String {
    let nombre = &linea[..linea.find('=').map_or(0, |i| i + 1)];
    let mut v: Vec<&str> = viejo.lines().filter(|l| !l.starts_with(nombre)).collect();
    match v.iter().position(|l| l.trim() == "[autoload]") {
        Some(i) => v.insert(i + 1, linea),
        None => v.extend(["[autoload]", linea]),
    }
    v.join("\n") + "\n"
}

/// El texto sin la línea `nombre`; None si ya no queda nada que guardar.
pub fn sin_linea(texto: &str, nombre: &str) -> Option<String> {
    let v: Vec<&str> = texto.lines().filter(|l| !l.starts_with(nombre)).collect();
    v.iter().any(|l| !matches!(l.trim(), "" | "[autoload]")).then(|| v.join("\n") + "\n")
}

// ---- detectar ----

fn version_en(f: &mut fs::File, ini: u64) -> Option<u32> {
    let mut b = [0u8; 12];
    f.seek(SeekFrom::Start(ini)).ok()?;
    f.read_exact(&mut b).ok()?;
    let n = u32::from_le_bytes(b[8..].try_into().ok()?);
    (&b[..4] == b"GDPC" && (3..=4).contains(&n)).then_some(n)
}

/// Un .pck, o un ejecutable con el .pck al final.
fn version_de(p: &Path) -> Option<u32> {
    let mut f = fs::File::open(p).ok()?;
    if let Some(v) = version_en(&mut f, 0) { return Some(v); }
    let fin = f.metadata().ok()?.len();
    let mut b = [0u8; 12];
    f.seek(SeekFrom::Start(fin.checked_sub(12)?)).ok()?;
    f.read_exact(&mut b).ok()?;
    if &b[8..] != b"GDPC" { return None; }
    let largo = u64::from_le_bytes(b[..8].try_into().ok()?);
    version_en(&mut f, (fin - 12).checked_sub(largo)?)
}

fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn se_abre(p: &Path) -> bool {
    if cfg!(windows) { return ext(p) == "exe"; }
    let mut b = [0u8; 4];
    fs::File::open(p).and_then(|mut f| f.read_exact(&mut b)).is_ok() && &b == b"\x7fELF"
}

/// (versión mayor, programa del juego si este sistema lo puede abrir).
pub(crate) fn detectar(carpeta: &Path) -> Option<(u32, Option<PathBuf>)> {
    let mut v: Vec<PathBuf> = fs::read_dir(carpeta).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    v.sort();
    let es_programa = |p: &Path| matches!(ext(p).as_str(), "exe" | "" | "x86_64" | "x86_32" | "x86" | "64");
    let (paquete, version) = v.iter().filter(|p| ext(p) == "pck")
        .chain(v.iter().filter(|p| es_programa(p)))
        .find_map(|p| version_de(p).map(|n| (p.clone(), n)))?;
    let programa = if ext(&paquete) == "pck" {
        let base = paquete.file_stem()?;
        v.iter().find(|p| es_programa(p) && p.file_stem() == Some(base) && se_abre(p)).cloned()
    } else {
        Some(paquete.clone()).filter(|p| se_abre(p))
    };
    Some((version, programa))
}

// ---- las imágenes ----

/// ¿Ya se abrió una vez para ver sus imágenes?
pub fn leido(raiz: &Path) -> bool {
    raiz.join("rex_hd/lista.json").is_file()
}

pub(crate) fn texturas(raiz: &Path) -> Vec<Textura> {
    let Some(serde_json::Value::Object(l)) = fs::read(raiz.join("rex_hd/lista.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()) else { return vec![] };
    l.keys().filter_map(|k| {
        let clave = k.strip_prefix("res://")?;
        // La lista la escribe el juego: nada que se salga de su carpeta.
        if !Path::new(clave).components().all(|c| matches!(c, Component::Normal(_))) { return None; }
        let png = raiz.join("rex_hd/originales").join(format!("{clave}.png"));
        png.is_file().then(|| Textura { clave: clave.to_string(), modo: Modo::Entera, fuente: suelto(&png), tapada: false })
    }).collect()
}

// ---- poner y quitar ----

pub(crate) fn puesto(raiz: &Path) -> bool {
    fs::read_to_string(raiz.join(OVERRIDE)).is_ok_and(|t| t.lines().any(|l| l.starts_with(LINEA)))
}

fn linea(raiz: &Path) -> String {
    // Con la ruta completa funciona aunque el juego se abra desde otra carpeta.
    let r = std::path::absolute(raiz).unwrap_or_else(|_| raiz.to_path_buf());
    format!("{LINEA}\"*{}\"", r.join(GUION).to_string_lossy().replace('\\', "/"))
}

fn escribir(p: &Path, b: &[u8]) -> Result<(), String> {
    fs::write(p, b).map_err(|e| format!("No pude escribir en la carpeta del juego: {e}"))
}

pub(crate) fn poner(raiz: &Path) -> Result<(), String> {
    let (version, _) = detectar(raiz).ok_or("No encontré el juego en esa carpeta")?;
    escribir(&raiz.join(GUION), if version == 3 { GUION3 } else { GUION4 }.as_bytes())?;
    let cfg = raiz.join(OVERRIDE);
    let viejo = match fs::read_to_string(&cfg) {
        Ok(t) => Some(t),
        Err(_) if !cfg.exists() => None,
        Err(e) => return Err(format!("No pude leer {OVERRIDE}: {e}")),
    };
    if !puesto(raiz) {
        match &viejo {
            Some(t) => escribir(&raiz.join(ANTES), t.as_bytes())?,
            None => { let _ = fs::remove_file(raiz.join(ANTES)); }
        }
    }
    escribir(&cfg, con_linea(&viejo.unwrap_or_default(), &linea(raiz)).as_bytes())
}

pub(crate) fn quitar(raiz: &Path) -> Result<(), String> {
    if !puesto(raiz) { return Ok(()); }
    let cfg = raiz.join(OVERRIDE);
    let ahora = fs::read_to_string(&cfg).map_err(|e| e.to_string())?;
    let antes = fs::read_to_string(raiz.join(ANTES)).ok();
    // Si nadie más lo cambió, vuelve byte a byte; si no (el traductor), solo se va nuestra línea.
    let queda = if con_linea(antes.as_deref().unwrap_or(""), &linea(raiz)) == ahora { antes } else { sin_linea(&ahora, LINEA) };
    match queda {
        Some(t) => escribir(&cfg, t.as_bytes())?,
        None => fs::remove_file(&cfg).map_err(|e| format!("No pude quitar {OVERRIDE}: {e}. Cierra el juego e inténtalo de nuevo."))?,
    }
    let _ = fs::remove_file(raiz.join(ANTES));
    Ok(())
}

/// Abre el juego sin ventana para que deje sus imágenes y se cierre solo. rex_hd ya debe existir.
pub(crate) fn leer(raiz: &Path, espera: Duration, parar: &dyn Fn() -> bool) -> Result<(), String> {
    const NO: &str = "No pude abrir el juego para ver sus imágenes";
    let (version, programa) = detectar(raiz).ok_or("No encontré el juego en esa carpeta")?;
    let programa = programa.ok_or(NO)?;
    let estaba = puesto(raiz);
    // La lista anterior no sirve para saber si esta vez salió bien.
    let lista = raiz.join("rex_hd/lista.json");
    let vieja = fs::read(&lista).ok();
    let _ = fs::remove_file(&lista);
    let r = poner(raiz).and_then(|_| {
        let mut c = Command::new(&programa);
        c.current_dir(raiz).env("REX_TEXTURAS_LEER", "1").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        if version == 3 { c.args(["--no-window", "--audio-driver", "Dummy"]); } else { c.arg("--headless"); }
        let mut h = c.spawn().map_err(|e| format!("{NO}: {e}"))?;
        let inicio = Instant::now();
        while h.try_wait().map_err(|e| e.to_string())?.is_none() {
            if inicio.elapsed() > espera || parar() {
                let _ = h.kill();
                let _ = h.wait();
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        Ok(())
    });
    if !estaba { quitar(raiz)?; }
    if !lista.is_file() {
        if let Some(v) = vieja { let _ = fs::write(&lista, v); }
        r?;
        return Err(format!("{NO}."));
    }
    r
}
