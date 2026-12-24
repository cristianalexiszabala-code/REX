// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Fondos de REX en el escritorio de Windows. REX solo deja escrito qué poner y abre `rex-fondo.exe`
//! (carpeta rex-fondo/), que sigue vivo sin REX. No se toca el fondo de Windows: al quitarlo vuelve a verse.

use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::Duration;
use tauri::{AppHandle, Manager};

fn carpeta(app: &AppHandle) -> Result<PathBuf, String> {
    // La misma ruta que calcula rex-fondo cuando lo abre Windows al encender.
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?.join("fondo-escritorio");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

#[cfg(windows)]
fn programa(app: &AppHandle, orden: Option<&str>) -> Result<std::process::Child, String> {
    const N: &str = "rex-fondo.exe";
    let exe = [std::env::current_exe().ok().map(|e| e.with_file_name(N)), app.path().resource_dir().ok().map(|d| d.join(N))]
        .into_iter().flatten().find(|p| p.exists()).ok_or("Falta rex-fondo.exe junto a REX")?;
    let d = carpeta(app)?;
    let mut c = std::process::Command::new(exe);
    c.args(orden).arg("--carpeta").arg(&d).current_dir(&d);
    c.spawn().map_err(|e| format!("No pude abrir el programa del fondo: {e}"))
}
#[cfg(not(windows))]
fn programa(_: &AppHandle, _: Option<&str>) -> Result<std::process::Child, String> {
    Err("Por ahora el fondo del escritorio solo funciona en Windows".into())
}

/// Espera a que termine una orden corta sin congelar la ventana.
async fn esperar(mut h: std::process::Child, ms: u64) -> Option<bool> {
    for _ in 0..ms / 50 {
        if let Ok(Some(s)) = h.try_wait() {
            return Some(s.success());
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    None
}

/// Pone el fondo. `foto` es la imagen en base64 si el fondo usa una.
#[tauri::command]
pub async fn fondo_escritorio_poner(app: AppHandle, mut config: Value, foto: Option<String>) -> Result<(), String> {
    use base64::Engine;
    let d = carpeta(&app)?;
    if let Ok(h) = programa(&app, Some("--parar")) {
        esperar(h, 5000).await;
    }
    for f in ["foto.bin", "quieto.bgra", "error.txt", "estado.json"] {
        let _ = std::fs::remove_file(d.join(f));
    }
    if let Some(f) = foto {
        let b = base64::engine::general_purpose::STANDARD.decode(f).map_err(|e| e.to_string())?;
        std::fs::write(d.join("foto.bin"), b).map_err(|e| e.to_string())?;
        config["foto"] = json!("foto.bin");
    }
    std::fs::write(d.join("config.json"), config.to_string()).map_err(|e| e.to_string())?;
    // Si falla (gráfica vieja, sin escritorio) se cierra enseguida y deja escrito por qué.
    if esperar(programa(&app, None)?, 3000).await == Some(false) {
        return Err(std::fs::read_to_string(d.join("error.txt")).unwrap_or_else(|_| "El programa del fondo se cerró al arrancar".into()));
    }
    Ok(())
}

#[tauri::command]
pub async fn fondo_escritorio_quitar(app: AppHandle) -> Result<(), String> {
    esperar(programa(&app, Some("--quitar"))?, 6000).await.map(|_| ()).ok_or("El fondo tarda en cerrarse; prueba otra vez".into())
}

/// Qué hay puesto y cuánto gasta ahora mismo (lo mide el propio rex-fondo). `null` si no hay nada.
#[tauri::command]
pub async fn fondo_escritorio_estado(app: AppHandle) -> Result<Value, String> {
    let d = carpeta(&app)?;
    let Some(mut c) = std::fs::read(d.join("config.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) else {
        return Ok(Value::Null);
    };
    let archivo = d.join("estado.json");
    let _ = std::fs::remove_file(&archivo);
    if esperar(programa(&app, Some("--estado"))?, 2000).await != Some(true) {
        return Ok(Value::Null);
    }
    for _ in 0..20 {
        if let Some(e) = std::fs::read(&archivo).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok()) {
            if let Some(o) = c.as_object_mut() { o.remove("glsl"); }
            return Ok(json!({ "config": c, "ahora": e }));
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Ok(Value::Null)
}
