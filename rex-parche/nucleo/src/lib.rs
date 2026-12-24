//! Parches de traducción para compartir — CAZU — GPL-3.0-or-later
//!
//! Un parche solo lleva lo que la traducción CAMBIÓ del juego (nunca el juego entero), con la huella
//! del archivo original y la del traducido. Así sirve para cualquier motor, y si el juego es de otra
//! versión se sabe antes de tocar nada.
//! - delta: diferencia entre dos archivos.
//! - contenedor: el archivo .rexparche (o lo mismo pegado al final del .exe genérico).
//! - crear / instalar: hacer el parche, y ponerlo o quitarlo de un juego.
//!
//! Lo usan REX y el programa genérico (rex-parche), para que los dos hagan exactamente lo mismo.
pub mod contenedor;
pub mod crear;
pub mod delta;
pub mod empaquetado;
pub mod enigma;
pub mod instalar;
pub mod plugin;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Carpeta que queda dentro del juego con los originales.
pub const CARPETA: &str = "REX_parche";
/// UberWolfCli 0.6.4 (MIT): lo único que un parche puede ejecutar, y solo si coincide con esta huella.
pub const UBERWOLF_SHA: &str = "0c9645733ae9544df11ee0c859a7f2cb51aa547d5d13f7935cb480bdab96fb3a";

/// Un error con su clave, para poder decirlo en español o en inglés.
#[derive(Debug, Clone, PartialEq)]
pub struct Fallo { pub clave: &'static str, pub dato: String }
pub type R<T> = Result<T, Fallo>;

pub fn fallo<T>(clave: &'static str, dato: impl ToString) -> R<T> { Err(Fallo { clave, dato: dato.to_string() }) }

impl Fallo {
    pub fn texto(&self, ingles: bool) -> String {
        let d = &self.dato;
        let (es, en) = match self.clave {
            "no_parche" => ("Ese archivo no es un parche de REX.", "That file is not a REX patch."),
            "danado" => ("El parche está dañado o incompleto. Vuelve a descargarlo.", "The patch is damaged or incomplete. Download it again."),
            "nuevo" => ("Este parche se hizo con un REX más nuevo. Descarga la última versión.", "This patch was made with a newer REX. Get the latest version."),
            "ruta" => ("El parche trae una ruta no permitida. No toqué nada:", "The patch contains a forbidden path. Nothing was changed:"),
            "carpeta" => ("No encuentro la carpeta del juego:", "Game folder not found:"),
            "no_es" => ("En esa carpeta no está el juego de este parche. Elige la carpeta donde está el .exe del juego.", "This patch's game is not in that folder. Choose the folder that contains the game's .exe."),
            "version" => ("El juego es de otra versión y el parche no encaja. No toqué nada.", "The game is a different version and the patch doesn't fit. Nothing was changed."),
            "en_uso" => ("Cierra el juego y vuelve a intentar. Está en uso:", "Close the game and try again. In use:"),
            "permiso" => ("Windows no deja escribir en la carpeta del juego. Ábrelo como administrador:", "Windows won't allow writing to the game folder. Run as administrator:"),
            "disco" => ("No queda espacio en el disco. El juego quedó como estaba.", "The disk is full. The game was left as it was."),
            "sin_parche" => ("Este juego no tiene puesto un parche de REX.", "This game has no REX patch installed."),
            "wolf_windows" => ("Este juego de Wolf RPG viene empacado y solo se puede abrir en Windows.", "This Wolf RPG game is packed and can only be opened on Windows."),
            "paquete" => ("No pude abrir el paquete de datos del juego. El juego quedó como estaba.", "Couldn't open the game's data package. The game was left as it was."),
            "wolf" => ("No pude desempacar los datos del juego (Wolf RPG). El juego quedó como estaba.", "Couldn't unpack the game data (Wolf RPG). The game was left as it was."),
            "vacio" => ("No hay ninguna diferencia entre el juego original y el traducido.", "There is no difference between the original and the translated game."),
            _ => ("No se pudo completar:", "Couldn't finish:"),
        };
        let t = if ingles { en } else { es };
        if d.is_empty() || !t.ends_with(':') { t.trim_end_matches(':').to_string() } else { format!("{t} {d}") }
    }
}
impl std::fmt::Display for Fallo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.texto(false)) }
}

/// Error de disco → qué debe hacer el jugador.
pub(crate) fn disco(que: &str) -> impl Fn(std::io::Error) -> Fallo + '_ {
    move |e| {
        let clave = match e.raw_os_error() {
            Some(32 | 33) if cfg!(windows) => "en_uso",
            Some(112 | 39) if cfg!(windows) => "disco",
            Some(28) if cfg!(unix) => "disco",
            _ if e.kind() == std::io::ErrorKind::PermissionDenied => "permiso",
            _ => "otro",
        };
        Fallo { clave, dato: if clave == "otro" { format!("{que}: {e}") } else { que.to_string() } }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Huella { pub tam: u64, pub sha: String }

/// Un archivo del parche.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Archivo {
    pub ruta: String,
    /// El archivo original que se reemplaza. None = la traducción lo añade.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub antes: Option<Huella>,
    pub despues: Huella,
    /// De qué archivo del juego se copian los trozos iguales (si no es él mismo).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<(String, Huella)>,
    /// Dónde está su diferencia dentro del parche.
    pub desde: u64,
    pub largo: u64,
}
impl Archivo {
    /// Archivo del juego que hace falta para reconstruirlo.
    pub fn fuente(&self) -> Option<(&str, &Huella)> {
        self.base.as_ref().map(|(r, h)| (r.as_str(), h)).or(self.antes.as_ref().map(|h| (self.ruta.as_str(), h)))
    }
}

/// Plugin que se suma a js/plugins.js (RPG Maker MV/MZ) sin pisar los demás.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Plugin {
    pub ruta: String,
    pub nombre: String,
    pub entrada: serde_json::Value,
    /// Textos de los demás plugins (menús, misiones…): se cambian uno a uno, sin llevar plugins.js entero.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub textos: Vec<TextoPlugin>,
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TextoPlugin { pub plugin: String, pub ruta: String, pub original: String, pub nuevo: String }

/// Wolf RPG empacado: hay que desempacarlo en el PC de quien pone el parche.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Wolf {
    pub paquetes: Vec<(String, Huella)>,
    /// Carpetas que crea UberWolf.
    pub creadas: Vec<String>,
    pub desde: u64,
    pub largo: u64,
}

/// Lo que ve la gente.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Datos {
    pub juego: String,
    pub version_juego: String,
    pub motor: String,
    pub origen: String,
    pub destino: String,
    /// Con qué se tradujo (Gemini, Ollama, sin IA…).
    pub herramienta: String,
    pub autor: String,
    pub version_parche: String,
    pub notas: String,
    pub contacto: String,
    pub textos: u64,
    /// Segundos desde 1970.
    pub fecha: u64,
    /// Versión de REX que lo creó.
    pub rex: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Ficha {
    pub formato: u32,
    #[serde(flatten)]
    pub datos: Datos,
    pub archivos: Vec<Archivo>,
    /// Archivos que reconocen al juego (su .exe).
    pub anclas: Vec<(String, Huella)>,
    /// Lo que el juego o el traductor crean solos y hay que borrar al quitar («x/» = carpeta).
    pub restos: Vec<String>,
    /// Los archivos no dependen unos de otros: se pueden poner solo los que encajan.
    pub parcial: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub plugin: Option<Plugin>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wolf: Option<Wolf>,
    /// El juego viene en un paquete (.rgss3a, package.nw, un solo .exe): el parche lo abre antes.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paquete: Option<(String, Huella)>,
}

impl Ficha {
    /// Ninguna ruta puede salir de la carpeta del juego.
    pub fn revisar(&self) -> R<()> {
        let bases = self.archivos.iter().filter_map(|a| a.base.as_ref().map(|b| b.0.as_str()));
        let wolf = self.wolf.iter().flat_map(|w| w.paquetes.iter().map(|p| p.0.as_str()).chain(w.creadas.iter().map(String::as_str)));
        for r in self.archivos.iter().map(|a| a.ruta.as_str()).chain(bases).chain(self.anclas.iter().map(|a| a.0.as_str()))
            .chain(self.restos.iter().map(|r| r.trim_end_matches('/'))).chain(self.plugin.iter().map(|p| p.ruta.as_str())).chain(wolf).chain(self.paquete.iter().map(|p| p.0.as_str()))
        {
            if !segura(r) { return fallo("ruta", r); }
        }
        let mut vistos = std::collections::HashSet::new();
        for r in self.archivos.iter().map(|a| &a.ruta).chain(self.plugin.iter().map(|p| &p.ruta)) {
            if !vistos.insert(r.to_lowercase()) { return fallo("ruta", r); }
        }
        Ok(())
    }
    /// ¿Añade programas al juego? (.dll de BepInEx, etc.): se le dice a quien lo instala.
    pub fn trae_programas(&self) -> bool {
        self.archivos.iter().any(|a| {
            let r = a.ruta.to_lowercase();
            [".exe", ".dll", ".bat", ".cmd", ".ps1", ".vbs", ".com", ".scr", ".msi", ".so", ".sh"].iter().any(|e| r.ends_with(e))
        })
    }
}

/// Ruta relativa con «/» que no puede salirse ni confundir a Windows.
pub fn segura(r: &str) -> bool {
    !r.is_empty() && r.len() < 400 && r.split('/').enumerate().all(|(i, p)| {
        let base = p.split('.').next().unwrap_or("").trim_end().to_uppercase();
        let reservado = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (base.len() == 4 && (base.starts_with("COM") || base.starts_with("LPT")) && base.as_bytes()[3].is_ascii_digit());
        !p.is_empty() && !p.ends_with(['.', ' ']) && !reservado && !p.chars().any(|c| c.is_control() || "\\:*?\"<>|".contains(c))
            && !(i == 0 && p.eq_ignore_ascii_case(CARPETA))
    })
}

/// Sitio real en el juego: respeta las mayúsculas que haya y no sale por un enlace.
pub fn sitio(juego: &Path, rel: &str) -> R<PathBuf> {
    if !segura(rel) { return fallo("ruta", rel); }
    let raiz = fs::canonicalize(juego).map_err(|_| Fallo { clave: "carpeta", dato: juego.display().to_string() })?;
    let mut p = juego.to_path_buf();
    for parte in rel.split('/') {
        let directo = p.join(parte);
        p = if directo.exists() { directo } else {
            fs::read_dir(&p).into_iter().flatten().flatten().find(|e| e.file_name().to_string_lossy().to_lowercase() == parte.to_lowercase()).map_or(directo, |e| e.path())
        };
        if fs::canonicalize(&p).is_ok_and(|c| !c.starts_with(&raiz)) { return fallo("ruta", rel); }
    }
    Ok(p)
}

pub(crate) fn hex(b: impl AsRef<[u8]>) -> String { b.as_ref().iter().map(|x| format!("{x:02x}")).collect() }

pub fn huella(p: &Path) -> std::io::Result<Huella> {
    let mut f = fs::File::open(p)?;
    let (mut h, mut b, mut tam) = (Sha256::new(), vec![0u8; 1 << 17], 0u64);
    loop {
        let n = f.read(&mut b)?;
        if n == 0 { break; }
        h.update(&b[..n]);
        tam += n as u64;
    }
    Ok(Huella { tam, sha: hex(h.finalize()) })
}

/// Como `huella`, pero no lee el archivo si el tamaño ya no coincide.
pub(crate) fn coincide(p: &Path, h: &Huella) -> bool {
    fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() == h.tam) && huella(p).is_ok_and(|x| x == *h)
}
