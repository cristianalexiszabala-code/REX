//! Buscar versión nueva de REX desde Rust (no desde la página).
//! En algunos teléfonos el fetch de la página a api.github.com se quedaba sin respuesta
//! («time out»). Aquí: la API con más tiempo y, si falla (red lenta o límite de 60
//! consultas por hora de GitHub), github.com/…/releases/latest, que no tiene límite.
//! Devuelve la misma forma que la API de Releases (tag_name, html_url, body, assets).
//! Firmado: CAZU
use serde_json::{json, Value};
use std::time::Duration;

const REPO: &str = "cristianalexiszabala-code/REX";

fn cliente(redirigir: bool) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(concat!("REX-movil/", env!("CARGO_PKG_VERSION"))) // GitHub rechaza sin User-Agent
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(20))
        .redirect(if redirigir { reqwest::redirect::Policy::limited(5) } else { reqwest::redirect::Policy::none() })
        .build()
        .map_err(|e| e.to_string())
}

async fn por_api() -> Result<Value, String> {
    let r = cliente(true)?
        .get(format!("https://api.github.com/repos/{REPO}/releases?per_page=5"))
        .header("Accept", "application/vnd.github+json")
        .send().await.map_err(|e| e.to_string())?;
    if !r.status().is_success() { return Err(format!("GitHub respondió {}", r.status().as_u16())); }
    r.json().await.map_err(|e| e.to_string())
}

/// Plan B: la página «latest» redirige a …/tag/vX.Y.Z; los archivos se prueban con HEAD.
async fn por_pagina() -> Result<Value, String> {
    let c = cliente(false)?;
    let r = c.get(format!("https://github.com/{REPO}/releases/latest")).send().await.map_err(|e| e.to_string())?;
    let lugar = r.headers().get("location").and_then(|v| v.to_str().ok()).unwrap_or_default().to_string();
    let tag = lugar.rsplit("/tag/").next().filter(|t| !t.is_empty() && lugar.contains("/tag/")).ok_or("GitHub no dijo cuál es la última versión")?;
    let mut assets = vec![];
    for nombre in ["REX-android.apk", "REX-iphone-sinfirma.ipa"] {
        let url = format!("https://github.com/{REPO}/releases/download/{tag}/{nombre}");
        if c.head(&url).send().await.map(|r| r.status().is_redirection() || r.status().is_success()).unwrap_or(false) {
            assets.push(json!({ "name": nombre, "browser_download_url": url }));
        }
    }
    Ok(json!([{ "tag_name": tag, "html_url": lugar, "body": "", "draft": false, "prerelease": false, "assets": assets }]))
}

#[tauri::command]
pub async fn actualizacion_releases() -> Result<Value, String> {
    match por_api().await {
        Ok(v) => Ok(v),
        Err(e1) => por_pagina().await.map_err(|e2| format!("{e1}; {e2}")),
    }
}

/// ¿Es un APK de prueba (no salió de una etiqueta)? Entonces la versión final con su mismo número también es «nueva».
#[tauri::command]
pub fn es_demo() -> bool { option_env!("REX_DEMO").is_some_and(|v| !v.is_empty()) }
