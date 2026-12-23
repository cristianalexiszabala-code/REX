//! Plugin REX_Ajuste para RPG Maker MV/MZ (solo PC: usa modmenu para tocar plugins.js).
//! Separado de rpgmaker.rs porque ese archivo lo comparte el celular.
use std::fs;
use std::path::{Path, PathBuf};

pub(super) const AJUSTE: &str = "REX_Ajuste";
const AJUSTE_JS: &str = include_str!("../../recursos/REX_Ajuste.js");

/// Lo que se suma a plugins.js (también lo usa el parche para compartir).
pub(super) fn entrada() -> serde_json::Value {
    serde_json::json!({ "name": AJUSTE, "status": true, "description": "REX: el texto traducido cabe en el cuadro", "parameters": {} })
}

/// js/plugins.js del juego: está al lado de data/.
fn plugins_js(data: &Path) -> Option<PathBuf> {
    let p = data.parent()?.join("js").join("plugins.js");
    p.is_file().then_some(p)
}

/// Pone el plugin que mide el texto con la letra real del juego: parte los renglones largos
/// y, en las ventanas de ayuda (descripciones), achica la letra si aun así no cabe.
/// Devuelve `false` si el juego no tiene plugins.js (no pasa nada, ya se repartió al escribir).
pub fn poner_ajuste(data: &Path) -> Result<bool, String> {
    let Some(pj) = plugins_js(data) else { return Ok(false) };
    let original = fs::read(&pj).map_err(|e| e.to_string())?;
    let (antes, mut lista, despues) = crate::plugins_js::leer_plugins(&pj)?;
    let dir = pj.parent().unwrap().join("plugins");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join(format!("{AJUSTE}.js")), AJUSTE_JS).map_err(|e| e.to_string())?;
    lista.retain(|v| v["name"] != AJUSTE);
    lista.push(entrada());
    crate::plugins_js::escribir_plugins(&pj, &antes, &lista, &despues)?;
    // Si plugins.js no quedó legible el juego no arrancaría: se deja como estaba.
    if crate::plugins_js::leer_plugins(&pj).is_err() {
        fs::write(&pj, original).map_err(|e| e.to_string())?;
        let _ = fs::remove_file(dir.join(format!("{AJUSTE}.js")));
        return Ok(false);
    }
    Ok(true)
}

/// Quita el plugin de ajuste (al deshacer la traducción).
pub fn quitar_ajuste(data: &Path) {
    let Some(pj) = plugins_js(data) else { return };
    if let Ok((antes, mut lista, despues)) = crate::plugins_js::leer_plugins(&pj) {
        let n = lista.len();
        lista.retain(|v| v["name"] != AJUSTE);
        if lista.len() != n {
            let _ = crate::plugins_js::escribir_plugins(&pj, &antes, &lista, &despues);
        }
    }
    let _ = fs::remove_file(pj.parent().unwrap().join("plugins").join(format!("{AJUSTE}.js")));
}
