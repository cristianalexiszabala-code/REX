//! REX · «¿Qué me falta?» · comando para la interfaz · Firmado: CAZU
//! Solo LEE: no cambia ni el juego ni la partida.

pub mod nucleo;

use crate::cheats::rpgmaker;
use std::path::Path;

/// Cofres, regalos y objetos escondidos que faltan en una partida de RPG Maker MV/MZ.
/// - `carpeta`: carpeta del juego (la misma que usa la pestaña Cheats).
/// - `archivo`: la partida, p. ej. "file3.rmmzsave".
/// - `mapa`: otro mapa para ver en detalle (None = donde está el jugador).
/// - `revelar`: mostrar qué dan los tesoros que aún no se pueden coger (spoilers).
#[tauri::command]
pub async fn que_falta(
    carpeta: String,
    archivo: String,
    mapa: Option<u64>,
    revelar: Option<bool>,
) -> Result<nucleo::Informe, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if archivo.contains(['/', '\\']) || archivo.contains("..") {
            return Err("Nombre de guardado no válido".to_string());
        }
        let (save, v) = rpgmaker::carpeta_save(Path::new(&carpeta))
            .ok_or("«¿Qué me falta?» por ahora funciona con RPG Maker MV y MZ. Juega y guarda al menos una vez.")?;
        let data = save
            .parent()
            .map(|p| p.join("data"))
            .ok_or("No encontré la carpeta data del juego")?;
        let bytes = std::fs::read(save.join(&archivo)).map_err(|e| format!("No pude leer la partida: {e}"))?;
        let g = rpgmaker::decodificar(&bytes, v)?;
        nucleo::analizar(&data, &g, mapa, revelar.unwrap_or(false))
    })
    .await
    .map_err(|e| format!("Fallo interno: {e}"))?
}
