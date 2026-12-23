//! Modo japonés: abre juegos japoneses viejos (32 bits) como si Windows estuviera en japonés,
//! sin cambiar nada del sistema. Usa Locale Emulator (LGPL-3.0), que se baja una vez de su
//! autor y se comprueba con su huella. En Linux basta con LANG=ja_JP.UTF-8 para Wine.

use serde::Serialize;
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::AppHandle;

pub const MARCA: &str = "japones";
const URL: &str = "https://github.com/xupefei/Locale-Emulator/releases/download/v2.5.0.1/Locale.Emulator.2.5.0.1.zip";
const HUELLA: &str = "808ff584426d52cc775ad6406da00622f454be95bd4c8fbca42eef4b7235ad5c";

#[derive(Serialize)]
pub struct Estado {
    sirve: bool,
    texto: String,
    listo: bool,
}

fn carpeta(app: &AppHandle) -> Result<PathBuf, String> {
    super::datos(app, "herramientas/locale-emulator")
}

#[tauri::command(async)]
pub fn japones_estado(app: AppHandle, exe: String) -> Estado {
    let bits = super::diagnostico::pe(Path::new(&exe)).map(|p| p.bits);
    let (sirve, texto) = match bits {
        Some(32) => (true, "Este juego es de 32 bits: el modo japonés funciona con él."),
        Some(_) => (false, "Este juego es de 64 bits. El modo japonés es para los viejos, de 32 bits; los de 64 casi nunca lo necesitan."),
        None => (false, "Solo funciona con juegos .exe de Windows."),
    };
    let listo = cfg!(target_os = "linux") || carpeta(&app).is_ok_and(|d| d.join("LEProc.exe").is_file());
    Estado { sirve, texto: texto.into(), listo }
}

/// Baja Locale Emulator si falta. No instala nada en Windows: queda en la carpeta de datos de REX.
#[tauri::command]
pub async fn japones_preparar(app: AppHandle) -> Result<(), String> {
    if cfg!(target_os = "linux") {
        return Ok(());
    }
    let dir = carpeta(&app)?;
    if dir.join("LEProc.exe").is_file() {
        return Ok(());
    }
    let (zip, huella) = crate::descargas::a_archivo("locale-emulator", "Locale Emulator (modo japonés)", URL, &dir.join("le.zip")).await?;
    if huella != HUELLA {
        let _ = std::fs::remove_file(&zip);
        return Err("Locale Emulator no coincide con la huella conocida (dañado o cambiado). No lo dejé.".into());
    }
    let r = tauri::async_runtime::spawn_blocking(move || {
        let r = descomprimir(&zip, &dir);
        let _ = std::fs::remove_file(&zip);
        r
    });
    r.await.map_err(|e| e.to_string())?
}

fn descomprimir(zip: &Path, dir: &Path) -> Result<(), String> {
    let mut z = zip::ZipArchive::new(std::fs::File::open(zip).map_err(|e| e.to_string())?).map_err(|e| format!("Descarga dañada: {e}"))?;
    // LEProc.exe va el último: si algo se corta, la próxima vez se vuelve a bajar.
    let mut orden: Vec<usize> = (0..z.len()).collect();
    orden.sort_by_key(|&i| z.by_index(i).is_ok_and(|f| f.name().ends_with("LEProc.exe")));
    for i in orden {
        let mut f = z.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = f.enclosed_name() else { continue };
        let destino = dir.join(rel);
        if f.is_dir() {
            std::fs::create_dir_all(&destino).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(p) = destino.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut s = std::fs::File::create(&destino).map_err(|e| e.to_string())?;
        std::io::copy(&mut f, &mut s).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Cambia cómo se abre el juego. Devuelve lo que va al diario, o el error si no se puede.
pub fn vestir(app: &AppHandle, exe: &str, cmd: &mut Command) -> Result<&'static str, String> {
    if cfg!(target_os = "linux") {
        cmd.env("LANG", "ja_JP.UTF-8").env("LC_ALL", "ja_JP.UTF-8");
        return Ok("Modo japonés: el juego cree que el sistema está en japonés");
    }
    let le = carpeta(app)?.join("LEProc.exe");
    if !le.is_file() {
        return Err("Falta el programa del modo japonés. Ábrelo desde la pestaña Herramientas del juego para bajarlo.".into());
    }
    let mut c = Command::new(le);
    // Sin perfiles guardados, «-run» usa el que trae de fábrica: japonés de Japón.
    c.arg("-run").arg(exe);
    *cmd = c;
    Ok("Modo japonés: el juego cree que Windows está en japonés")
}
