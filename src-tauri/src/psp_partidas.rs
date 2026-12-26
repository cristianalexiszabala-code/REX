//! Partidas de PSP que pide el celular, lado del PC: las de PPSSPP. Las reglas de seguridad están en
//! intercambio_psp.rs. Solo se ven y se tocan las carpetas de la serie pedida. Firmado: CAZU
use crate::intercambio_psp as psp;
use base64::Engine;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

fn t<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> { v[k].as_str().ok_or_else(|| format!("Falta «{k}»")) }

/// Las carpetas «PSP» que puede usar PPSSPP en este PC, de la más probable a la menos.
fn sitios(app: &AppHandle) -> Vec<PathBuf> {
    // Lo que se juega dentro de REX, primero.
    let mut r: Vec<_> = app.path().app_data_dir().map(|d| d.join("consolas/psp/nucleo/PSP")).into_iter().filter(|d| d.join("SAVEDATA").is_dir()).collect();
    r.extend(aparte(app));
    r
}
/// Las de PPSSPP, el programa aparte.
pub(crate) fn aparte(app: &AppHandle) -> Vec<PathBuf> {
    let mut r = Vec::new();
    // El que baja REX es portátil: guarda en «memstick» junto al programa.
    if let Some(d) = crate::emuladores::carpeta_programa(app, "ppsspp").filter(|d| !d.join("installed.txt").is_file()) {
        r.push(d.join("memstick/PSP"));
    }
    if let Ok(d) = app.path().document_dir() { r.push(d.join("PPSSPP/PSP")) }
    if cfg!(target_os = "linux") { if let Ok(d) = app.path().config_dir() { r.push(d.join("ppsspp/PSP")) } }
    r
}

fn carpetas(psp_dir: &Path, serie: &str) -> Vec<(String, PathBuf)> {
    let mut r: Vec<_> = std::fs::read_dir(psp_dir.join("SAVEDATA")).into_iter().flatten().flatten()
        .filter(|f| f.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|f| Some((f.file_name().into_string().ok()?, f.path())))
        .filter(|(n, _)| psp::de_la_serie(n, serie)).collect();
    r.sort();
    r
}

/// Donde está la partida más nueva de esa serie; si no hay ninguna, donde PPSSPP ya guarde otras.
fn elegir(sitios: &[PathBuf], serie: &str) -> Option<PathBuf> {
    let fecha = |d: &PathBuf| carpetas(d, serie).iter().filter_map(|c| psp::leer(&c.1).ok()).map(|x| x.1).max();
    sitios.iter().filter_map(|d| Some((fecha(d)?, d))).max_by_key(|x| x.0).map(|x| x.1.clone())
        .or_else(|| sitios.iter().find(|d| d.join("SAVEDATA").is_dir()).cloned())
        .or_else(|| sitios.iter().find(|d| d.is_dir()).cloned())
        .or_else(|| sitios.first().cloned())
}

/// La carpeta «PSP» donde van las partidas de esa serie.
pub(crate) fn de_la_serie(app: &AppHandle, serie: &str) -> Result<PathBuf, String> {
    elegir(&sitios(app), serie).ok_or_else(|| "No encuentro dónde guarda PPSSPP en este PC".into())
}

fn abierto() -> bool {
    if crate::emu_juego::jugando("psp") { return true }
    let Ok(mut s) = sysinfo::System::new() else { return false };
    s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    s.processes().values().any(|p| p.name().to_string_lossy().to_ascii_lowercase().starts_with("ppsspp"))
}

fn raiz(app: &AppHandle, v: &Value) -> Result<(PathBuf, String), String> {
    let serie = t(v, "serie")?.to_string();
    Ok((elegir(&sitios(app), &serie).ok_or("No encuentro dónde guarda PPSSPP en este PC")?, serie))
}

fn carpeta(v: &Value, serie: &str) -> Result<String, String> {
    let c = t(v, "carpeta")?;
    if !psp::de_la_serie(c, serie) { return Err("Ese nombre de partida no vale".into()) }
    Ok(c.to_string())
}

pub fn lista(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (d, serie) = raiz(app, v)?;
    let l: Vec<Value> = carpetas(&d, &serie).into_iter().filter_map(|(n, p)| {
        let (a, fecha) = psp::leer(&p).ok()?;
        (!a.is_empty()).then(|| json!({ "carpeta": n, "huella": psp::huella(&a), "fecha": fecha, "bytes": a.iter().map(|x| x.1.len()).sum::<usize>() }))
    }).collect();
    Ok(json!({ "abierto": abierto(), "partidas": l }))
}

pub fn leer(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (d, serie) = raiz(app, v)?;
    let (a, _) = psp::leer(&d.join("SAVEDATA").join(carpeta(v, &serie)?))?;
    Ok(json!({ "zip": base64::engine::general_purpose::STANDARD.encode(psp::empacar(&a)?) }))
}

/// `tmp` lo escribe puente.rs con lo que llegó del celular.
pub fn poner(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (d, serie) = raiz(app, v)?;
    let c = carpeta(v, &serie)?;
    let tmp = std::fs::File::open(t(v, "tmp")?).map_err(|e| e.to_string())?;
    let mut paquete = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(tmp, psp::TOPE + (1 << 20)), &mut paquete).map_err(|e| e.to_string())?;
    let a = psp::desempacar(&paquete)?;
    if abierto() { return Err("El juego o PPSSPP está abierto en el PC. Ciérralo y vuelve a pasar la partida.".into()) }
    // La temporal y las copias van fuera de SAVEDATA: PPSSPP no las confunde con partidas.
    psp::reemplazar(&d.join("SAVEDATA").join(&c), &d.join("rex.nueva"), &d.join("rex_copias").join(&c), &a)?;
    Ok(json!(psp::huella(&a)))
}
