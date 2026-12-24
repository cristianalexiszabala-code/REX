//! Herramientas de cada juego y del PC (v0.40): medidor antes y después, «¿por qué no abre?»,
//! límite de tiempo, cronómetro, modo japonés, espacio por juego, mover de disco y partidas con
//! nombre. Cada una en su archivo; aquí solo lo que comparten. Firmado: CAZU

pub mod crono;
pub mod diagnostico;
pub mod espacio;
pub mod japones;
pub mod limite;
pub mod mudanza;
pub mod ranuras;

use base64::Engine;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

/// Guarda una imagen PNG hecha en la interfaz (lista de los mejores, portadas) donde diga el usuario.
#[tauri::command(async)]
pub fn imagen_guardar(ruta: String, datos: String) -> Result<(), String> {
    let b64 = datos.strip_prefix("data:image/png;base64,").ok_or("Eso no es una imagen PNG")?;
    let bytes = base64::engine::general_purpose::STANDARD.decode(b64).map_err(|e| e.to_string())?;
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err("Eso no es una imagen PNG".into());
    }
    let mut p = PathBuf::from(ruta);
    if !p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) {
        p.as_mut_os_string().push(".png");
    }
    std::fs::write(&p, bytes).map_err(|e| format!("No pude guardar la imagen: {e}"))
}

/// Carpeta de datos de REX, creada si falta.
fn datos(app: &AppHandle, sub: &str) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?.join(sub);
    std::fs::create_dir_all(&d).map_err(|e| format!("No pude crear la carpeta de datos: {e}"))?;
    Ok(d)
}

pub(crate) fn ahora_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Todos los archivos de una carpeta (sin seguir enlaces), con su tamaño.
fn archivos(raiz: &Path) -> Vec<(PathBuf, u64)> {
    let (mut v, mut cola) = (Vec::new(), vec![raiz.to_path_buf()]);
    while let Some(d) = cola.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                cola.push(e.path());
            } else if t.is_file() {
                v.push((e.path(), e.metadata().map(|m| m.len()).unwrap_or(0)));
            }
        }
    }
    v
}

/// Una carpeta nueva y vacía para una prueba.
#[cfg(test)]
fn carpeta_prueba(n: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rex_herr_{n}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}
