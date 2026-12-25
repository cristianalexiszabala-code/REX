//! «Pasar mis partidas al PC» (y traerlas), lado del celular: las de PSP guardadas dentro de REX contra
//! las de PPSSPP del PC emparejado. Antes de pisar, siempre una copia. Firmado: CAZU
use crate::enlace::{self, Pc};
use crate::intercambio_psp as psp;
use base64::Engine;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

type R<T> = Result<T, String>;

fn datos(app: &AppHandle) -> R<PathBuf> { app.path().app_data_dir().map_err(|e| e.to_string()) }
fn savedata(d: &Path) -> PathBuf { d.join("psp/nucleo/PSP/SAVEDATA") }
/// La huella de cada carpeta la última vez que quedó igual en los dos.
fn leer_base(d: &Path) -> Map<String, Value> {
    std::fs::read(d.join("psp_pc_base.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn anotar(d: &Path, carpeta: &str, huella: &str) {
    let mut b = leer_base(d);
    b.insert(carpeta.into(), json!(huella));
    let _ = rex_ps1::partidas::escribir(&d.join("psp_pc_base.json"), &serde_json::to_vec(&b).unwrap_or_default());
}
/// El juego sigue vivo aunque se vea REX: ahí no se escribe.
fn jugando() -> bool { crate::play::orden(json!({ "que": "jugando" })).is_ok_and(|v| v == true) }

#[tauri::command]
pub async fn psp_pc_comparar(app: AppHandle, pc: Pc, serie: String) -> R<Value> {
    let del_pc = enlace::pedir(&pc, "inter_psp_lista", json!({ "serie": serie })).await?;
    let d = datos(&app)?;
    let base = leer_base(&d);
    // carpeta → (celular, pc): (huella, fecha)
    let mut todas = std::collections::BTreeMap::<String, [Option<(String, u64)>; 2]>::new();
    let mut titulos = std::collections::HashMap::new();
    for f in std::fs::read_dir(savedata(&d)).into_iter().flatten().flatten() {
        let Ok(n) = f.file_name().into_string() else { continue };
        if !psp::de_la_serie(&n, &serie) { continue }
        let Ok((a, fecha)) = psp::leer(&f.path()) else { continue };
        if a.is_empty() { continue }
        if let Some((_, b)) = a.iter().find(|x| x.0 == "PARAM.SFO") {
            let campos = crate::play_disco::sfo(b);
            if let Some(t) = ["SAVEDATA_TITLE", "TITLE"].iter().find_map(|k| campos.iter().find(|c| c.0 == *k && !c.1.is_empty())) { titulos.insert(n.clone(), t.1.clone()); }
        }
        todas.entry(n).or_default()[0] = Some((psp::huella(&a), fecha));
    }
    for p in del_pc["partidas"].as_array().into_iter().flatten() {
        let (Some(n), Some(h)) = (p["carpeta"].as_str(), p["huella"].as_str()) else { continue };
        if !psp::de_la_serie(n, &serie) { continue }
        todas.entry(n.into()).or_default()[1] = Some((h.into(), p["fecha"].as_u64().unwrap_or(0)));
    }
    let filas: Vec<Value> = todas.into_iter().map(|(n, [cel, pc])| {
        let h = |x: &Option<(String, u64)>| x.as_ref().map(|y| y.0.clone());
        let estado = psp::que_hacer(h(&cel).as_deref(), h(&pc).as_deref(), base.get(&n).and_then(Value::as_str));
        if estado == "igual" { if let Some(h) = h(&cel) { anotar(&d, &n, &h) } }
        json!({ "carpeta": n, "titulo": titulos.get(&n).unwrap_or(&n), "estado": estado, "cel": cel.map(|x| x.1), "pc": pc.map(|x| x.1) })
    }).collect();
    Ok(json!({ "abierto": del_pc["abierto"], "filas": filas }))
}

/// `sentido`: «traer» (del PC al celular) o «llevar».
#[tauri::command]
pub async fn psp_pc_pasar(app: AppHandle, pc: Pc, serie: String, carpeta: String, sentido: String) -> R<()> {
    if !psp::de_la_serie(&carpeta, &serie) { return Err("Ese nombre de partida no vale".into()) }
    let d = datos(&app)?;
    let destino = savedata(&d).join(&carpeta);
    let huella = if sentido == "llevar" {
        let (a, _) = psp::leer(&destino)?;
        enlace::mandar(&pc, &["api", "psp", &carpeta], &[("serie", &serie)], psp::empacar(&a)?).await?;
        psp::huella(&a)
    } else {
        let r = enlace::pedir(&pc, "inter_psp_leer", json!({ "serie": serie, "carpeta": carpeta })).await?;
        let z = base64::engine::general_purpose::STANDARD.decode(r["zip"].as_str().unwrap_or("")).map_err(|_| "La partida llegó dañada. Pásala otra vez.")?;
        let a = psp::desempacar(&z)?;
        if jugando() { return Err("Tienes un juego abierto. Sal del juego y vuelve a traer la partida.".into()) }
        // La copia queda donde «Cambiar mi partida» ya busca las del juego.
        psp::reemplazar(&destino, &d.join("psp/rex.nueva"), &d.join("psp/partidas/copias").join(&carpeta), &a)?;
        psp::huella(&a)
    };
    anotar(&d, &carpeta, &huella);
    Ok(())
}
