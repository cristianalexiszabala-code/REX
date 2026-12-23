//! js/plugins.js de RPG Maker MV/MZ: leerlo y volverlo a escribir (PC y teléfono). Autor: CAZU
use serde_json::Value;
use std::path::Path;

pub(crate) fn leer_plugins(p: &Path) -> Result<(String, Vec<Value>, String), String> {
    let t = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
    let (i, f) = (t.find('[').ok_or("plugins.js raro")?, t.rfind(']').ok_or("plugins.js raro")?);
    let lista: Vec<Value> = serde_json::from_str(&t[i..=f]).map_err(|e| format!("No entiendo plugins.js: {e}"))?;
    Ok((t[..i].to_string(), lista, t[f + 1..].to_string()))
}

pub(crate) fn escribir_plugins(p: &Path, antes: &str, lista: &[Value], despues: &str) -> Result<(), String> {
    let cuerpo = lista.iter().map(|v| serde_json::to_string(v).unwrap()).collect::<Vec<_>>().join(",\n");
    let tmp = p.with_extension("js.rextmp");
    let salto = if lista.is_empty() { "" } else { "\n" };
    std::fs::write(&tmp, format!("{antes}[\n{cuerpo}{salto}]{despues}")).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, p).map_err(|e| e.to_string())
}
