//! Partidas al día solas (la vuelta completa). Firmado: CAZU
use serde_json::Value;
use std::path::Path;

pub async fn ronda(_datos: &Path, _solo: Option<&str>, _ocupado: &(dyn Fn() -> bool + Sync)) -> Result<Value, String> { Err("Falta".into()) }
