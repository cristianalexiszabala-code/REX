//! Trucos en las partidas guardadas DENTRO del celular (RPG Maker MV/MZ), sin el PC.
//! El lector y las copias son los mismos del PC (cheats/rpgmaker.rs). Las respuestas tienen la misma
//! forma que las del PC: la pantalla «Partidas» de app.js sirve para los dos.
//! Firmado: CAZU

#[path = "../../../../src-tauri/src/cheats/rpgmaker.rs"]
#[allow(dead_code)]
pub mod rpgmaker;

use crate::juegos;
use rpgmaker::{Cambios, Version};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

fn save_de(app: &AppHandle, id: &str) -> Result<(PathBuf, Version), String> {
    let j = juegos::buscar_juego(app, id)?;
    if !matches!(j.motor.as_str(), "rpgmaker-mv" | "rpgmaker-mz") {
        return Err("En el teléfono REX edita partidas de RPG Maker MV y MZ por ahora.".into());
    }
    rpgmaker::carpeta_save(Path::new(&j.web)).ok_or_else(|| "Todavía no hay partidas. Juega y guarda una vez.".into())
}

fn ruta(save: &Path, archivo: &str) -> Result<PathBuf, String> {
    if archivo.contains(['/', '\\', ':']) || archivo.contains("..") {
        return Err("Nombre de guardado no válido".into());
    }
    Ok(save.join(archivo))
}

fn listar(save: &Path, v: Version) -> Vec<Value> {
    let ext = if v == Version::Mz { ".rmmzsave" } else { ".rpgsave" };
    let mut l: Vec<(u64, Value)> = fs::read_dir(save)
        .map(|d| {
            d.flatten()
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().to_string();
                    let num: u32 = n.strip_prefix("file")?.strip_suffix(ext)?.parse().ok()?;
                    let m = e.metadata().ok()?;
                    let f = crate::intercambio::ms(&m) / 1000;
                    Some((f, json!({ "archivo": n, "titulo": format!("Partida {num}"), "fecha": f, "tam": m.len(), "copias": rpgmaker::ultima_copia(save, &n).is_some() })))
                })
                .collect()
        })
        .unwrap_or_default();
    l.sort_by_key(|x| std::cmp::Reverse(x.0));
    l.into_iter().map(|x| x.1).collect()
}

#[tauri::command(async)]
pub fn trucos_listar(app: AppHandle, id: String) -> Result<Value, String> {
    let (s, v) = save_de(&app, &id)?;
    Ok(json!({ "tipo": "rpgmaker", "guardados": listar(&s, v) }))
}

#[tauri::command(async)]
pub fn trucos_leer(app: AppHandle, id: String, archivo: String) -> Result<rpgmaker::Estado, String> {
    let (s, v) = save_de(&app, &id)?;
    let g = rpgmaker::decodificar(&fs::read(ruta(&s, &archivo)?).map_err(|e| e.to_string())?, v)?;
    Ok(rpgmaker::leer_estado(&g, &rpgmaker::nombres(&s)))
}

fn guardar(s: &Path, v: Version, archivo: &str, c: &Cambios) -> Result<(Vec<String>, String), String> {
    let p = ruta(s, archivo)?;
    let mut g = rpgmaker::decodificar(&fs::read(&p).map_err(|e| e.to_string())?, v)?;
    let hecho = rpgmaker::aplicar(&mut g, c);
    if hecho.is_empty() {
        return Err("No hay cambios que guardar".into());
    }
    let b = rpgmaker::codificar(&g, v)?;
    if rpgmaker::decodificar(&b, v).ok().as_ref() != Some(&g) {
        return Err("La comprobación final falló; no se tocó la partida".into());
    }
    let copia = rpgmaker::copia(s, &p)?;
    let tmp = p.with_extension("rextmp");
    fs::write(&tmp, b).and_then(|_| fs::rename(&tmp, &p)).map_err(|e| e.to_string())?;
    Ok((hecho, copia.file_name().unwrap_or_default().to_string_lossy().into()))
}

#[tauri::command(async)]
pub fn trucos_guardar(app: AppHandle, id: String, archivo: String, cambios: Cambios) -> Result<Value, String> {
    let (s, v) = save_de(&app, &id)?;
    let (cambios, copia) = guardar(&s, v, &archivo, &cambios)?;
    Ok(json!({ "cambios": cambios, "copia": copia }))
}

#[tauri::command(async)]
pub fn trucos_deshacer(app: AppHandle, id: String, archivo: String) -> Result<String, String> {
    let (s, _) = save_de(&app, &id)?;
    let p = ruta(&s, &archivo)?;
    let c = rpgmaker::ultima_copia(&s, &archivo).ok_or("No hay copias de esta partida")?;
    fs::copy(&c, &p).map_err(|e| e.to_string())?;
    fs::remove_file(&c).map_err(|e| e.to_string())?;
    Ok("La partida volvió a como estaba antes.".into())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn edita_una_partida_y_deja_copia() {
        let d = std::env::temp_dir().join(format!("rex_trucos_{}", std::process::id()));
        let s = d.join("save");
        fs::create_dir_all(&s).unwrap();
        let g = json!({"party": {"@c": 1, "_gold": 5, "_items": {}, "_weapons": {}, "_armors": {}}, "actors": {"_data": []}, "variables": {"_data": []}, "switches": {"_data": []}});
        fs::write(s.join("file1.rpgsave"), rpgmaker::codificar(&g, Version::Mv).unwrap()).unwrap();
        assert_eq!(listar(&s, Version::Mv).len(), 1);
        let c: Cambios = serde_json::from_value(json!({"oro": 999, "objetos": [], "personajes": [], "variables": [], "interruptores": []})).unwrap();
        guardar(&s, Version::Mv, "file1.rpgsave", &c).unwrap();
        let n = rpgmaker::decodificar(&fs::read(s.join("file1.rpgsave")).unwrap(), Version::Mv).unwrap();
        assert_eq!(rpgmaker::leer_estado(&n, &rpgmaker::nombres(&s)).oro as i64, 999);
        assert!(rpgmaker::ultima_copia(&s, "file1.rpgsave").is_some());
        assert!(guardar(&s, Version::Mv, "../x", &c).is_err());
        let _ = fs::remove_dir_all(d);
    }
}
