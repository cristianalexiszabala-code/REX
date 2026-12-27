//! La imagen de la tarjeta, sacada del propio juego: la pantalla de título de cada motor y el
//! ícono y el fondo que traen los juegos de PSP y PS3. La página las achica y se guardan una vez.
//! Firmado: CAZU
use crate::arte_titulo::{extension, titulo};
use crate::juegos;
use crate::play::{abrir_uri, aparte};
use crate::play_disco as disco;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tauri::{AppHandle, Manager};

/// La pantalla de título tal como viene; la página la achica.
#[tauri::command]
pub async fn juego_titulo(app: AppHandle, id: String) -> Result<tauri::ipc::Response, String> {
    let j = juegos::leer_meta(&juegos::dir_juegos(&app)?, &id)?;
    aparte(move || titulo(Path::new(&j.carpeta), Path::new(&j.web), &j.motor).map(tauri::ipc::Response::new).ok_or_else(|| "sin pantalla de título".into())).await
}

/// Guarda (o quita, con null) el fondo de la tarjeta.
#[tauri::command]
pub fn juego_fondo(app: AppHandle, id: String, datos: Option<String>) -> Result<(), String> {
    let dir = juegos::dir_juegos(&app)?;
    let mut j = juegos::leer_meta(&dir, &id)?;
    if datos.as_deref().is_some_and(|d| !juegos::imagen_ok(d)) {
        return Err("Esa imagen no sirve de fondo".into());
    }
    j.fondo = datos;
    juegos::escribir_meta(&dir, &j)
}

/* ---------------- la copia grande, para la ficha ---------------- */

// La portada y el fondo que van en las listas son chicos. La copia nítida va aparte, en
// app_data/grandes/<sha256 de la clave>, y solo se lee al abrir la ficha.
const TOPE_GRANDES: u64 = 60 << 20;
const LETRAS_GRANDE: usize = 1_200_000;
static GRANDES: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn dir_grandes(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("grandes"))
}

fn ruta_grande(dir: &Path, clave: &str) -> Result<PathBuf, String> {
    if clave.is_empty() || clave.len() > 2000 {
        return Err("Clave no válida".into());
    }
    Ok(dir.join(Sha256::digest(clave).iter().map(|b| format!("{b:02x}")).collect::<String>()))
}

fn leer_grande(dir: &Path, clave: &str) -> Result<Vec<u8>, String> {
    let p = ruta_grande(dir, clave)?;
    let b = fs::read(&p).map_err(|_| "sin copia grande".to_string())?;
    // Recién usada: es la última que se borra al llenarse la carpeta.
    let _ = fs::File::options().write(true).open(&p).and_then(|f| f.set_modified(SystemTime::now()));
    Ok(b)
}

/// Guarda (o borra, con None) y deja la carpeta por debajo de `tope` quitando las usadas hace más.
fn guardar_grande(dir: &Path, clave: &str, datos: Option<&str>, tope: u64) -> Result<(), String> {
    let p = ruta_grande(dir, clave)?;
    let _uno = GRANDES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(d) = datos else {
        return match fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    };
    let b = juegos::imagen_hasta(d, LETRAS_GRANDE)
        .then(|| d.split_once(',').and_then(|x| base64::engine::general_purpose::STANDARD.decode(x.1).ok()))
        .flatten()
        .filter(|b| !b.is_empty())
        .ok_or("Esa imagen no sirve")?;
    rex_ps1::partidas::escribir(&p, &b)?;
    let mut v: Vec<(SystemTime, u64, PathBuf)> = fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let m = e.metadata().ok()?;
        Some((m.modified().ok()?, m.len(), e.path()))
    }).collect();
    v.sort();
    let mut total: u64 = v.iter().map(|x| x.1).sum();
    for (_, t, vieja) in v {
        if total <= tope { break }
        if vieja != p && fs::remove_file(vieja).is_ok() { total -= t }
    }
    Ok(())
}

#[tauri::command]
pub async fn grande_leer(app: AppHandle, clave: String) -> Result<tauri::ipc::Response, String> {
    let dir = dir_grandes(&app)?;
    aparte(move || leer_grande(&dir, &clave).map(tauri::ipc::Response::new)).await
}

#[tauri::command]
pub async fn grande_guardar(app: AppHandle, clave: String, datos: Option<String>) -> Result<(), String> {
    let dir = dir_grandes(&app)?;
    aparte(move || guardar_grande(&dir, &clave, datos.as_deref(), TOPE_GRANDES)).await
}

/* ---------------- PSP y PS3 ---------------- */

#[derive(Serialize, Deserialize, Default)]
pub struct Arte {
    icono: String,
    fondo: String,
}

/// Ícono y fondo que trae el disco («» = no trae).
#[tauri::command]
pub async fn play_arte(uri: String, nombre: String) -> Result<Arte, String> {
    aparte(move || {
        let mut f = abrir_uri(&uri)?;
        let (icono, fondo) = match extension(&nombre).as_str() {
            "pbp" => disco::arte_pbp(&mut f),
            "cso" => disco::arte(&mut disco::Cso::abrir(f)?),
            _ => disco::arte(&mut f),
        };
        let url = |b: Vec<u8>| if b.is_empty() { String::new() } else { format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)) };
        Ok(Arte { icono: url(icono), fondo: url(fondo) })
    })
    .await
}

static GUARDA: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn archivo_arte(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("play_arte.json"))
}

fn todo_el_arte(p: &Path) -> BTreeMap<String, Arte> {
    fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

#[tauri::command]
pub async fn play_arte_lista(app: AppHandle) -> Result<BTreeMap<String, Arte>, String> {
    let p = archivo_arte(&app)?;
    aparte(move || Ok(todo_el_arte(&p))).await
}

#[tauri::command]
pub async fn play_arte_guardar(app: AppHandle, clave: String, icono: String, fondo: String) -> Result<(), String> {
    if clave.is_empty() || clave.len() > 2000 || [&icono, &fondo].iter().any(|d| !d.is_empty() && !juegos::imagen_ok(d)) {
        return Err("Esa imagen no sirve".into());
    }
    let p = archivo_arte(&app)?;
    aparte(move || {
        let _uno = GUARDA.lock().unwrap_or_else(|e| e.into_inner());
        let mut m = todo_el_arte(&p);
        m.insert(clave, Arte { icono, fondo });
        if let Some(d) = p.parent() {
            fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        rex_ps1::partidas::escribir(&p, &serde_json::to_vec(&m).map_err(|e| e.to_string())?)
    })
    .await
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn grande_guarda_lee_borra_y_respeta_el_tope() {
        let d = std::env::temp_dir().join(format!("rex_grandes_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let url = |b: &[u8]| format!("data:image/webp;base64,{}", base64::engine::general_purpose::STANDARD.encode(b));
        assert!(leer_grande(&d, "j:a:f").is_err());
        guardar_grande(&d, "j:a:f", Some(&url(&[1; 100])), 1000).unwrap();
        assert_eq!(leer_grande(&d, "j:a:f").unwrap(), [1; 100]);
        guardar_grande(&d, "j:a:f", None, 1000).unwrap();
        guardar_grande(&d, "j:a:f", None, 1000).unwrap();
        assert!(leer_grande(&d, "j:a:f").is_err());
        let enorme = format!("data:image/png;base64,{}", "A".repeat(LETRAS_GRANDE));
        for malo in ["data:text/html;base64,AAAA", "data:image/png;base64,<svg>", "data:image/png;base64,", enorme.as_str()] {
            assert!(guardar_grande(&d, "j:a:f", Some(malo), 1000).is_err());
        }
        assert!(guardar_grande(&d, "", Some(&url(&[1])), 1000).is_err());
        // Caben dos: al entrar la tercera se va la usada hace más (la «b», porque la «a» se leyó después).
        let antes = |clave: &str, s: u64| fs::File::options().write(true).open(ruta_grande(&d, clave).unwrap()).unwrap().set_modified(SystemTime::now() - std::time::Duration::from_secs(s)).unwrap();
        guardar_grande(&d, "a", Some(&url(&[2; 400])), 1000).unwrap();
        guardar_grande(&d, "b", Some(&url(&[3; 400])), 1000).unwrap();
        antes("a", 200);
        antes("b", 100);
        leer_grande(&d, "a").unwrap();
        guardar_grande(&d, "c", Some(&url(&[4; 400])), 1000).unwrap();
        assert!(leer_grande(&d, "a").is_ok() && leer_grande(&d, "c").is_ok() && leer_grande(&d, "b").is_err());
        let _ = fs::remove_dir_all(&d);
    }
}
