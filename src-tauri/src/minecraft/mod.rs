//! Minecraft en REX: trucos en los mundos propios (y mods y texturas) — CAZU — GPL-3.0-or-later
//! - nbt.rs: el formato de los archivos del mundo.
//! - mundos.rs: buscar mundos, leerlos y cambiarlos con copia.
//! - objetos.rs: qué objetos y encantamientos existen en cada versión.
mod mundos;
mod nbt;
mod objetos;
#[cfg(test)]
mod pruebas;

use crate::historial::{self, Nueva, Reversa};
use std::sync::Mutex;
use tauri::AppHandle;

static TURNO: Mutex<()> = Mutex::new(());

async fn en_hilo<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || { let _g = TURNO.lock().unwrap_or_else(|p| p.into_inner()); f() }).await.map_err(|e| format!("Fallo interno: {e}"))?
}

/// ¿Hay un Minecraft en marcha? (Java, Bedrock)
fn en_marcha() -> (bool, bool) {
    let Ok(mut s) = sysinfo::System::new() else { return (false, false) };
    s.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing().with_cmd(sysinfo::UpdateKind::Always));
    let (mut java, mut bedrock) = (false, false);
    for p in s.processes().values() {
        let n = p.name().to_string_lossy().to_lowercase();
        if matches!(n.as_str(), "java" | "javaw" | "java.exe" | "javaw.exe") {
            java |= p.cmd().is_empty() || p.cmd().iter().any(|c| c.to_string_lossy().to_lowercase().contains("minecraft"));
        }
        bedrock |= n.starts_with("minecraft.windows");
    }
    (java, bedrock)
}

/// Mundos de Java y Bedrock de este equipo, el último jugado primero.
#[tauri::command]
pub async fn mc_mundos() -> Result<Vec<mundos::Mundo>, String> { en_hilo(|| Ok(mundos::listar(&mundos::carpetas()))).await }

#[derive(serde::Serialize)]
pub struct Vista { #[serde(flatten)] ficha: mundos::Ficha, abierto: bool }

#[tauri::command]
pub async fn mc_mundo_ver(ruta: String) -> Result<Vista, String> {
    en_hilo(move || {
        let d = mundos::valido(&ruta, &mundos::carpetas())?;
        let (j, b) = en_marcha();
        Ok(Vista { ficha: mundos::ver(&d)?, abierto: mundos::en_uso(&d, j, b) })
    }).await
}

/// Cambia el mundo (cerrado) y lo anota en Actividad, con «Deshacer».
#[tauri::command]
pub async fn mc_mundo_cambiar(app: AppHandle, ruta: String, cambios: mundos::Cambios) -> Result<Vec<String>, String> {
    let r = ruta.clone();
    let (nombre, hecho, copias) = en_hilo(move || {
        let d = mundos::valido(&r, &mundos::carpetas())?;
        let (j, b) = en_marcha();
        if mundos::en_uso(&d, j, b) { return Err("Este mundo está abierto en Minecraft. Sal al menú principal (si sigue igual, cierra el juego) y prueba otra vez.".into()); }
        let nombre = mundos::ver(&d)?.mundo.nombre;
        let (h, c) = mundos::aplicar(&d, &cambios)?;
        Ok((nombre, h, c))
    }).await?;
    if !copias.is_empty() {
        historial::anotar(&app, Nueva { tipo: "cheat", carpeta: ruta, resumen: format!("Minecraft, mundo «{nombre}»: {}", hecho.join(", ")), detalles: hecho.clone(), reversa: Reversa::Archivos { copias } });
    }
    Ok(hecho)
}
