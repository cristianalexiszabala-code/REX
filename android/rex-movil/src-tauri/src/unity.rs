//! Juegos Unity de Windows en el teléfono. REX no los ejecuta: los deja completos (con .exe y .dll)
//! en Descargas/REX, donde los puede leer GameNative (Wine + Box64, app aparte y libre), y lo abre.
//! Firmado: CAZU
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Juego Unity de Windows encontrado en un .zip.
#[derive(Debug, PartialEq)]
pub struct EnZip {
    /// Carpeta del .exe dentro del zip.
    pub base: PathBuf,
    /// Nombre del .exe sin extensión (el mismo de su carpeta «Nombre_Data»).
    pub nombre: String,
}

/// Unity para Windows = «Nombre.exe» junto a «Nombre_Data/» con globalgamemanagers, mainData o data.unity3d.
pub fn en_zip(rutas: &[PathBuf]) -> Option<EnZip> {
    let bajo = |p: &Path| p.to_string_lossy().to_lowercase();
    let exes: std::collections::HashSet<String> = rutas.iter().map(|p| bajo(p)).filter(|n| n.ends_with(".exe")).collect();
    rutas
        .iter()
        .filter_map(|p| {
            let n = bajo(Path::new(p.file_name()?));
            if !matches!(n.as_str(), "globalgamemanagers" | "maindata" | "data.unity3d") {
                return None;
            }
            let datos = p.parent()?;
            let carpeta = datos.file_name()?.to_string_lossy();
            let corte = carpeta.len().checked_sub(5)?;
            if !carpeta.get(corte..)?.eq_ignore_ascii_case("_data") {
                return None;
            }
            let nombre = carpeta[..corte].to_string();
            let base = datos.parent()?.to_path_buf();
            exes.contains(&bajo(&base.join(format!("{nombre}.exe")))).then_some(EnZip { base, nombre })
        })
        .min_by_key(|u| u.base.components().count())
}

/// Carpeta que otras apps pueden leer. Desde Android 11 una app puede crear ahí sin permisos.
pub fn carpeta_publica() -> Option<PathBuf> {
    cfg!(target_os = "android").then(|| PathBuf::from("/storage/emulated/0/Download/REX"))
}

/// Crea una carpeta nueva para el juego (nunca reutiliza una que ya exista).
pub fn crear_destino(publica: &Path, nombre: &str) -> Result<PathBuf, String> {
    let limpio: String = nombre.chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).take(60).collect();
    let limpio = limpio.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let limpio = if limpio.is_empty() { "Juego" } else { limpio };
    let fallo = |e: std::io::Error| format!("No pude crear la carpeta en Descargas/REX (hace falta Android 11 o más nuevo): {e}");
    std::fs::create_dir_all(publica).map_err(fallo)?;
    for i in 1..100 {
        let d = publica.join(if i == 1 { limpio.to_string() } else { format!("{limpio} {i}") });
        match std::fs::create_dir(&d) {
            Ok(()) => return Ok(d),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(fallo(e)),
        }
    }
    Err("Ya hay muchas copias de ese juego en Descargas/REX. Borra alguna.".into())
}

#[derive(Serialize)]
pub struct Telefono {
    ram_mb: u64,
    arm64: bool,
}

/// RAM que ve Android, en MB (0 = no se pudo leer).
pub fn ram_mb() -> u64 {
    std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("MemTotal:")?.split_whitespace().next()?.parse::<u64>().ok()))
        .unwrap_or(0)
        / 1024
}

/// Datos para decir si el teléfono aguanta juegos de Windows (la GPU la mira la página con WebGL).
#[tauri::command]
pub fn unity_telefono() -> Telefono {
    Telefono { ram_mb: ram_mb(), arm64: std::env::consts::ARCH == "aarch64" }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn rutas(v: &[&str]) -> Vec<PathBuf> {
        v.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn reconoce_unity_de_windows() {
        let u = en_zip(&rutas(&["X/Mi Juego.exe", "X/UnityPlayer.dll", "X/Mi Juego_Data/globalgamemanagers"])).unwrap();
        assert_eq!((u.base, u.nombre.as_str()), (PathBuf::from("X"), "Mi Juego"));
        // En la raíz del zip y con otras mayúsculas.
        assert_eq!(en_zip(&rutas(&["game.EXE", "Game_Data/data.unity3d"])).unwrap().base, PathBuf::new());
        // Unity de Linux/Mac, web, o sin el .exe: no.
        assert!(en_zip(&rutas(&["G.x86_64", "G_Data/globalgamemanagers"])).is_none());
        assert!(en_zip(&rutas(&["index.html", "Build/a.data"])).is_none());
        assert!(en_zip(&rutas(&["ñ/mainData", "a.exe"])).is_none());
    }

    #[test]
    fn destino_nuevo_y_limpio() {
        let p = std::env::temp_dir().join(format!("rex_unity_dest_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        assert_eq!(crear_destino(&p, "A: B?").unwrap(), p.join("A_ B_"));
        assert_eq!(crear_destino(&p, "A: B?").unwrap(), p.join("A_ B_ 2"));
        assert_eq!(crear_destino(&p, "..").unwrap(), p.join("Juego"));
        let _ = std::fs::remove_dir_all(&p);
    }
}
