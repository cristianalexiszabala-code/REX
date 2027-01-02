//! Actualizador de REX (v2).
//!
//! Mira la última versión publicada en GitHub Releases y, si es más nueva que la instalada,
//! baja su instalador (`REX_x.y.z_x64-setup.exe`), comprueba su huella SHA-256 con la que
//! publica GitHub y lo abre en modo pasivo (`/P /R /UPDATE`): se instala solo con una barrita
//! y vuelve a abrir REX.
//!
//! Está APAGADO mientras `ui/actualizar.json` tenga `"repo": ""`. El flujo de GitHub Actions
//! escribe ahí el repositorio al compilar, así que las versiones publicadas lo traen encendido
//! y las que compilas en tu PC no molestan.
//!
//! No usa claves. La URL de descarga nunca viene de la interfaz: se arma aquí con el repositorio.

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

const AGENTE: &str = concat!("REX-actualizador/", env!("CARGO_PKG_VERSION"));
const EVENTO: &str = "actualizacion-progreso";

static BAJANDO: AtomicBool = AtomicBool::new(false);
/// «Actualizar» se pulsó con un juego abierto o traduciendo: se instala al terminar.
static AL_TERMINAR: AtomicBool = AtomicBool::new(false);

#[cfg_attr(not(windows), allow(dead_code))]
pub fn bajando() -> bool {
    BAJANDO.load(Ordering::SeqCst)
}

fn ocupado(app: &AppHandle) -> bool {
    use tauri::Manager;
    crate::acelerador::hay_juego_abierto() || crate::texturas::trabajando() || app.state::<crate::traduccion::Control>().corriendo.load(Ordering::SeqCst)
}

/// Se llama al cerrar un juego o al terminar una traducción.
pub fn quizas_al_terminar(app: &AppHandle) {
    if AL_TERMINAR.load(Ordering::SeqCst) && !ocupado(app) && AL_TERMINAR.swap(false, Ordering::SeqCst) {
        let app = app.clone();
        tauri::async_runtime::spawn(async move {
            let _ = actualizacion_instalar(app).await;
        });
    }
}
/// (repositorio, lanzamiento) de la última versión nueva encontrada.
static ENCONTRADA: Mutex<Option<(String, Lanzamiento)>> = Mutex::new(None);

#[derive(Deserialize, Clone)]
struct Recurso {
    name: String,
    browser_download_url: String,
    size: u64,
    #[serde(default)]
    digest: Option<String>,
}

#[derive(Deserialize, Clone)]
struct Lanzamiento {
    tag_name: String,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    body: Option<String>,
    html_url: String,
    #[serde(default)]
    published_at: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Recurso>,
}

#[derive(Deserialize)]
struct Config {
    #[serde(default)]
    repo: String,
}

/// "dueño/repositorio" de `ui/actualizar.json` (va dentro del .exe), o None si está apagado.
pub(crate) fn repo(app: &AppHandle) -> Option<String> {
    let a = app.asset_resolver().get("actualizar.json".into())?;
    let c: Config = serde_json::from_slice(&a.bytes).ok()?;
    let r = c.repo.trim().to_string();
    valido(&r).then_some(r)
}

fn valido(r: &str) -> bool {
    let partes: Vec<&str> = r.split('/').collect();
    partes.len() == 2
        && partes.iter().all(|p| {
            !p.is_empty() && *p != "." && *p != ".." && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
        })
}

/// "v0.32.1" → [0, 32, 1]. Lo que va tras "-" o "+" (beta, rc…) no cuenta.
fn numeros(v: &str) -> Vec<u64> {
    v.trim()
        .trim_start_matches(['v', 'V'])
        .split(['-', '+'])
        .next()
        .unwrap_or("")
        .split('.')
        .map(|x| x.parse().unwrap_or(0))
        .collect()
}

fn es_mas_nueva(nueva: &str, actual: &str) -> bool {
    let (a, b) = (numeros(nueva), numeros(actual));
    for i in 0..a.len().max(b.len()) {
        let (x, y) = (a.get(i).copied().unwrap_or(0), b.get(i).copied().unwrap_or(0));
        if x != y {
            return x > y;
        }
    }
    false
}

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent(AGENTE)
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

/// El instalador NSIS de 64 bits o, si la versión no lo trae, el .exe portable
/// (`REX_vX.Y.Z.exe`). Solo si sale del propio repositorio.
fn instalador<'a>(repo: &str, rel: &'a Lanzamiento) -> Option<&'a Recurso> {
    let base = format!("https://github.com/{repo}/releases/download/").to_ascii_lowercase();
    let del_repo = |a: &&Recurso| a.browser_download_url.to_ascii_lowercase().starts_with(&base);
    rel.assets
        .iter()
        .filter(del_repo)
        .find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.ends_with("-setup.exe") && n.contains("x64")
        })
        .or_else(|| rel.assets.iter().filter(del_repo).find(|a| es_portable(&a.name)))
}

/// "REX_v0.33.0.exe" (el .exe suelto, sin instalador).
fn es_portable(nombre: &str) -> bool {
    let n = nombre.to_ascii_lowercase();
    n.strip_prefix("rex_v")
        .and_then(|r| r.strip_suffix(".exe"))
        .is_some_and(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.'))
}

/// Las notas sin la tabla «## Descargar» (sirve en la página de GitHub, no dentro de REX).
fn sin_descargas(notas: &str) -> String {
    let Some(i) = notas.find("## Descargar") else { return notas.to_string() };
    let fin = notas[i + 3..].find("\n## ").map_or(notas.len(), |j| i + 3 + j + 1);
    format!("{}{}", &notas[..i], &notas[fin..])
}

fn guardada() -> std::sync::MutexGuard<'static, Option<(String, Lanzamiento)>> {
    ENCONTRADA.lock().unwrap_or_else(|e| e.into_inner())
}

/// Busca una versión nueva. Estados: apagado | sin-versiones | al-dia | nueva.
#[tauri::command]
pub async fn actualizacion_buscar(app: AppHandle) -> Result<Value, String> {
    let actual = app.package_info().version.to_string();
    let Some(repo) = repo(&app) else {
        return Ok(json!({ "estado": "apagado", "actual": actual }));
    };
    let url = format!("https://api.github.com/repos/{repo}/releases/latest");
    let r = cliente()?
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| format!("No pude consultar GitHub: {e}"))?;
    if r.status() == reqwest::StatusCode::NOT_FOUND {
        // Sin versiones publicadas todavía (o el repositorio es privado).
        return Ok(json!({ "estado": "sin-versiones", "actual": actual }));
    }
    let rel: Lanzamiento = r
        .error_for_status()
        .map_err(|e| format!("GitHub respondió con un error: {e}"))?
        .json()
        .await
        .map_err(|e| format!("No entendí la respuesta de GitHub: {e}"))?;

    if rel.draft || rel.prerelease || !es_mas_nueva(&rel.tag_name, &actual) {
        *guardada() = None;
        return Ok(json!({ "estado": "al-dia", "actual": actual, "ultima": rel.tag_name }));
    }
    let inst = instalador(&repo, &rel);
    let respuesta = json!({
        "estado": "nueva",
        "actual": actual,
        "version": rel.tag_name.trim_start_matches(['v', 'V']),
        "titulo": rel.name.clone().unwrap_or_else(|| rel.tag_name.clone()),
        "notas": sin_descargas(rel.body.as_deref().unwrap_or_default()),
        "fecha": rel.published_at,
        "megas": inst.map(|a| (a.size as f64 / 1_048_576.0 * 10.0).round() / 10.0),
        "instalable": inst.is_some_and(|a| a.digest.as_deref().is_some_and(|d| d.starts_with("sha256:"))),
    });
    *guardada() = Some((repo, rel));
    Ok(respuesta)
}

/// Baja el instalador de la versión encontrada, lo verifica y lo abre. REX se cierra al final.
#[tauri::command]
pub async fn actualizacion_instalar(app: AppHandle) -> Result<(), String> {
    // CAZU (Linux): el instalador es de Windows. En Linux se abre la página de la
    // versión para bajar el AppImage o el .deb nuevo.
    #[cfg(target_os = "linux")]
    {
        actualizacion_pagina(app, None)?;
        return Err("En Linux abrí la página de la versión nueva: baja el AppImage o el .deb".into());
    }
    #[allow(unreachable_code)]
    // Instalar cierra REX: con un juego abierto o una traducción en marcha se deja para el final.
    if ocupado(&app) {
        AL_TERMINAR.store(true, Ordering::SeqCst);
        return Err("Estás jugando o traduciendo: REX se actualizará solo cuando termines.".into());
    }
    if BAJANDO.swap(true, Ordering::SeqCst) {
        return Err("La actualización ya se está descargando".into());
    }
    let r = bajar_e_instalar(&app).await;
    BAJANDO.store(false, Ordering::SeqCst);
    if let Err(e) = &r {
        let _ = app.emit(EVENTO, json!({ "fase": "error", "error": e }));
    }
    r
}

/// Huella sha256 en hexadecimal (la misma que publica GitHub en `digest`).
pub fn sha256_hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

async fn bajar_e_instalar(app: &AppHandle) -> Result<(), String> {
    let (repo, rel) = guardada().clone().ok_or("Primero busca si hay una versión nueva")?;
    let rec = instalador(&repo, &rel)
        .cloned()
        .ok_or("Esta versión no trae instalador para Windows. Ábrela en GitHub")?;
    let esperado = rec
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .map(|s| s.to_ascii_lowercase())
        .ok_or("GitHub no dio la huella del instalador. Descárgalo desde la página")?;

    let portable = es_portable(&rec.name);
    // Portable: el .exe nuevo va al lado del actual (el viejo se queda como copia).
    // Si esa carpeta no deja escribir, va a Descargas. Los datos del jugador viven en
    // %APPDATA% / %LOCALAPPDATA%\com.cazu.rex y no se tocan.
    let dir = if portable {
        let junto = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf()));
        match junto.filter(|d| se_puede_escribir(d)) {
            Some(d) => d,
            None => tauri::Manager::path(app).download_dir().map_err(|e| e.to_string())?,
        }
    } else {
        let d = std::env::temp_dir().join("REX-actualizacion");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).map_err(|e| format!("No pude preparar la carpeta temporal: {e}"))?;
        d
    };
    let nombre: String = rec
        .name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || "._-".contains(*c))
        .collect();
    let ruta = dir.join(if nombre.ends_with(".exe") { nombre } else { "REX-setup.exe".into() });
    // Se baja con otro nombre y solo se renombra si la huella coincide.
    let parcial = ruta.with_extension("exe.bajando");
    if portable && std::env::current_exe().ok().as_deref() == Some(ruta.as_path()) {
        return Err("Ya tienes esta versión abierta".into());
    }

    let mut resp = cliente()?
        .get(&rec.browser_download_url)
        .send()
        .await
        .map_err(|e| format!("No pude descargar la actualización: {e}"))?
        .error_for_status()
        .map_err(|e| e.to_string())?;
    let total = resp.content_length().unwrap_or(rec.size);
    let mut f = std::fs::File::create(&parcial).map_err(|e| e.to_string())?;
    let mut huella = Sha256::new();
    let (mut hechos, mut ultimo) = (0u64, Instant::now());
    let _ = app.emit(EVENTO, json!({ "fase": "bajando", "hechos": 0, "total": total }));
    while let Some(trozo) = resp.chunk().await.map_err(|e| format!("La descarga se cortó: {e}"))? {
        f.write_all(&trozo).map_err(|e| e.to_string())?;
        huella.update(&trozo);
        hechos += trozo.len() as u64;
        if ultimo.elapsed() >= Duration::from_millis(150) {
            ultimo = Instant::now();
            let _ = app.emit(EVENTO, json!({ "fase": "bajando", "hechos": hechos, "total": total }));
        }
    }
    f.flush().map_err(|e| e.to_string())?;
    drop(f);

    if hechos != rec.size {
        let _ = std::fs::remove_file(&parcial);
        return Err("La descarga quedó incompleta. Inténtalo de nuevo".into());
    }
    let calculado: String = huella.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if calculado != esperado {
        let _ = std::fs::remove_file(&parcial);
        return Err("El instalador descargado no coincide con el publicado. No lo abrí por seguridad".into());
    }
    std::fs::rename(&parcial, &ruta).map_err(|e| format!("No pude guardar la versión nueva: {e}"))?;

    let _ = app.emit(EVENTO, json!({ "fase": "instalando", "hechos": hechos, "total": total }));
    let mut cmd = std::process::Command::new(&ruta);
    if !portable {
        // /P = pasivo (solo barrita), /R = abrir REX al terminar, /UPDATE = modo actualización.
        cmd.args(["/P", "/R", "/UPDATE"]);
    } else {
        // El .exe nuevo espera a que este se cierre (ver lib.rs run, «un solo REX»).
        cmd.arg("--rex-actualizado");
    }
    cmd.spawn()
        .map_err(|e| format!("No pude abrir el instalador: {e}"))?;
    tokio::time::sleep(Duration::from_millis(800)).await;
    app.exit(0);
    Ok(())
}

fn se_puede_escribir(d: &std::path::Path) -> bool {
    let prueba = d.join(".rex_prueba_escritura");
    let ok = std::fs::write(&prueba, b"").is_ok();
    let _ = std::fs::remove_file(&prueba);
    ok
}

/// Abre en el navegador la página de la versión nueva (o la de la última versión).
#[tauri::command]
pub fn actualizacion_pagina(app: AppHandle, version: Option<String>) -> Result<(), String> {
    let repo = repo(&app).ok_or("Las actualizaciones están apagadas")?;
    let base = format!("https://github.com/{repo}/releases/");
    // Una versión concreta de la pestaña «Actualizaciones»: solo números y puntos.
    let concreta = version.filter(|v| !v.is_empty() && v.len() < 20 && v.chars().all(|c| c.is_ascii_digit() || c == '.'));
    let url = if let Some(v) = concreta { format!("{base}tag/v{v}") } else { guardada()
        .as_ref()
        .map(|(_, r)| r.html_url.clone())
        .filter(|u| u.to_ascii_lowercase().starts_with(&base.to_ascii_lowercase()))
        .unwrap_or_else(|| format!("{base}latest")) };
    #[cfg(windows)]
    let r = std::process::Command::new("explorer").arg(&url).spawn();
    #[cfg(not(windows))]
    let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(|e| format!("No pude abrir el navegador: {e}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn notas_sin_la_tabla_de_descargas() {
        assert_eq!(sin_descargas("Hola\n\n## Descargar\n\n| a |\n\n## Novedades\n\n- x"), "Hola\n\n## Novedades\n\n- x");
        assert_eq!(sin_descargas("Hola\n\n## Descargar\n\n| a |"), "Hola\n\n");
        assert_eq!(sin_descargas("- x"), "- x");
    }

    #[test]
    fn compara_versiones() {
        assert!(es_mas_nueva("v0.32.0", "0.31.0"));
        assert!(es_mas_nueva("0.31.1", "0.31.0"));
        assert!(es_mas_nueva("v1.0", "0.99.9"));
        assert!(!es_mas_nueva("v0.31.0", "0.31.0"));
        assert!(!es_mas_nueva("v0.30.9", "0.31.0"));
        assert!(!es_mas_nueva("v0.31.0-beta", "0.31.0"));
        assert!(!es_mas_nueva("basura", "0.31.0"));
    }

    #[test]
    fn valida_repositorio() {
        assert!(valido("qol/rex"));
        assert!(valido("Qol-Dev/REX.app"));
        assert!(!valido(""));
        assert!(!valido("qol"));
        assert!(!valido("qol/rex/otra"));
        assert!(!valido("../rex"));
        assert!(!valido("qol/re x"));
    }

    #[test]
    fn elige_solo_el_instalador_del_repo() {
        let rec = |n: &str, u: &str| Recurso { name: n.into(), browser_download_url: u.into(), size: 1, digest: None };
        let rel = Lanzamiento {
            tag_name: "v0.32.0".into(), name: None, body: None, html_url: String::new(), published_at: None,
            draft: false, prerelease: false,
            assets: vec![
                rec("REX_0.32.0_x64-setup.exe", "https://evil.example/REX_0.32.0_x64-setup.exe"),
                rec("REX_0.32.0_x64-setup.exe.sig", "https://github.com/qol/rex/releases/download/v0.32.0/REX_0.32.0_x64-setup.exe.sig"),
                rec("REX_0.32.0_x64-setup.exe", "https://github.com/qol/rex/releases/download/v0.32.0/REX_0.32.0_x64-setup.exe"),
            ],
        };
        let a = instalador("qol/rex", &rel).unwrap();
        assert!(a.browser_download_url.starts_with("https://github.com/qol/rex/"));
    }

    #[test]
    fn sin_instalador_usa_el_exe_portable() {
        let rec = |n: &str, u: &str| Recurso { name: n.into(), browser_download_url: u.into(), size: 1, digest: None };
        let rel = Lanzamiento {
            tag_name: "v0.33.0".into(), name: None, body: None, html_url: String::new(), published_at: None,
            draft: false, prerelease: false,
            assets: vec![
                rec("REX_v0.33.0.exe", "https://evil.example/REX_v0.33.0.exe"),
                rec("REX-android.apk", "https://github.com/qol/rex/releases/download/v0.33.0/REX-android.apk"),
                rec("REX_v0.33.0.exe", "https://github.com/qol/rex/releases/download/v0.33.0/REX_v0.33.0.exe"),
            ],
        };
        let a = instalador("qol/rex", &rel).unwrap();
        assert_eq!(a.browser_download_url, "https://github.com/qol/rex/releases/download/v0.33.0/REX_v0.33.0.exe");
        assert!(es_portable("REX_v0.33.0.exe") && !es_portable("REX_v0.33.0.exe.sig") && !es_portable("REX_vx.exe"));
    }
}

/// Lista de versiones publicadas (las 15 más nuevas) con lo que trae cada una,
/// para la pestaña «Actualizaciones». No descarga nada.
#[tauri::command]
pub async fn actualizacion_lista(app: AppHandle) -> Result<Value, String> {
    let actual = app.package_info().version.to_string();
    let Some(repo) = repo(&app) else {
        return Ok(json!({ "estado": "apagado", "actual": actual, "versiones": [] }));
    };
    let url = format!("https://api.github.com/repos/{repo}/releases?per_page=15");
    let r = cliente()?
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .timeout(Duration::from_secs(20))
        .send()
        .await
        .map_err(|e| format!("No pude consultar GitHub: {e}"))?;
    let lista: Vec<Lanzamiento> = r
        .error_for_status()
        .map_err(|e| format!("GitHub respondió con un error: {e}"))?
        .json()
        .await
        .map_err(|e| format!("No entendí la respuesta de GitHub: {e}"))?;
    let base = format!("https://github.com/{repo}/releases/").to_ascii_lowercase();
    let versiones: Vec<Value> = lista
        .iter()
        .filter(|l| !l.draft && l.tag_name != "motores")
        .map(|l| {
            let v = l.tag_name.trim_start_matches(['v', 'V']).to_string();
            json!({
                "version": v,
                "titulo": l.name.clone().unwrap_or_else(|| l.tag_name.clone()),
                "notas": sin_descargas(l.body.as_deref().unwrap_or_default()).chars().take(4000).collect::<String>(),
                "fecha": l.published_at.clone().unwrap_or_default(),
                "prueba": l.prerelease,
                "url": if l.html_url.to_ascii_lowercase().starts_with(&base) { l.html_url.clone() } else { String::new() },
                "es_actual": v == actual,
                "mas_nueva": es_mas_nueva(&l.tag_name, &actual),
            })
        })
        .collect();
    Ok(json!({ "estado": "ok", "actual": actual, "versiones": versiones }))
}
