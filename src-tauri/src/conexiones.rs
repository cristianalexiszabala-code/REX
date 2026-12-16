//! Estado de Ollama (IA local). Nunca guarda ni registra claves.

use serde::Serialize;
use serde_json::Value;
use std::time::Duration;

const OLLAMA: &str = "http://127.0.0.1:11434";

#[derive(Serialize, Default)]
pub struct EstadoOllama {
    conectado: bool,
    version: Option<String>,
    /// Modelos instalados (ollama list).
    modelos: Vec<String>,
    /// Modelo cargado ahora en memoria y % que está en la GPU.
    cargado: Option<String>,
    gpu_pct: Option<u32>,
    error: Option<String>,
}

async fn pedir(cliente: &reqwest::Client, ruta: &str) -> Result<Value, reqwest::Error> {
    cliente
        .get(format!("{OLLAMA}{ruta}"))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

#[tauri::command]
pub async fn estado_ollama() -> EstadoOllama {
    let cliente = match reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return EstadoOllama {
                error: Some(e.to_string()),
                ..Default::default()
            }
        }
    };
    let version = match pedir(&cliente, "/api/version").await {
        Ok(v) => v["version"].as_str().map(String::from),
        Err(_) => {
            return EstadoOllama {
                error: Some("Ollama no responde. Ábrelo o ejecuta «ollama serve».".into()),
                ..Default::default()
            }
        }
    };
    let mut estado = EstadoOllama {
        conectado: true,
        version,
        ..Default::default()
    };
    if let Ok(v) = pedir(&cliente, "/api/tags").await {
        estado.modelos = v["models"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|m| m["name"].as_str().map(String::from))
            .collect();
    }
    if let Ok(v) = pedir(&cliente, "/api/ps").await {
        if let Some(m) = v["models"].as_array().and_then(|a| a.first()) {
            estado.cargado = m["name"].as_str().map(String::from);
            let total = m["size"].as_f64().unwrap_or(0.0);
            let vram = m["size_vram"].as_f64().unwrap_or(0.0);
            if total > 0.0 {
                estado.gpu_pct = Some((vram / total * 100.0).round() as u32);
            }
        }
    }
    estado
}
