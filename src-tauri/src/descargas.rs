// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! CAZU v0.37 (revisión v10 #4): una sola forma de bajar archivos grandes (emuladores,
//! núcleos, BepInEx). Escribe a disco por trozos (no guarda todo en RAM), avisa del avance con
//! el evento «descarga» ({id, nombre, hechos, total, fase}), se puede cancelar, mira antes si
//! hay espacio libre y no deja bajar dos veces lo mismo a la vez.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, OnceLock};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

static APP: OnceLock<AppHandle> = OnceLock::new();
/// Descargas en curso (por id).
static EN_CURSO: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);
/// Descargas que el usuario pidió cancelar.
static CANCELAR: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);

/// Se llama una vez al abrir REX (lib.rs setup) para poder mandar el avance a la ventana.
pub fn usar_app(app: &AppHandle) {
    let _ = APP.set(app.clone());
}

#[derive(Serialize, Clone)]
struct Avance<'a> {
    id: &'a str,
    nombre: &'a str,
    hechos: u64,
    total: Option<u64>,
    /// bajando | lista | error | cancelada
    fase: &'a str,
}

fn avisar(id: &str, nombre: &str, hechos: u64, total: Option<u64>, fase: &str) {
    if let Some(a) = APP.get() {
        let _ = a.emit("descarga", Avance { id, nombre, hechos, total, fase });
    }
}

/// Candado: mientras viva, nadie más puede bajar el mismo `id`.
struct Turno(String);
impl Turno {
    fn tomar(id: &str) -> Result<Turno, String> {
        let mut e = EN_CURSO.lock().map_err(|e| e.to_string())?;
        if !e.insert(id.to_string()) {
            return Err("Eso ya se está descargando; espera a que termine".into());
        }
        if let Ok(mut c) = CANCELAR.lock() {
            c.remove(id);
        }
        Ok(Turno(id.to_string()))
    }
}
impl Drop for Turno {
    fn drop(&mut self) {
        if let Ok(mut e) = EN_CURSO.lock() {
            e.remove(&self.0);
        }
    }
}

fn cancelada(id: &str) -> bool {
    CANCELAR.lock().is_ok_and(|c| c.contains(id))
}

pub fn en_curso(id: &str) -> bool {
    EN_CURSO.lock().is_ok_and(|e| e.contains(id))
}

/// Espacio libre en el disco de `ruta` (None si no se sabe).
pub fn libre(ruta: &Path) -> Option<u64> {
    let ruta = ruta.canonicalize().ok()?;
    // En Windows canonicalize da «\\?\C:\…» y los discos son «C:\»: sin quitarlo nunca coincide.
    #[cfg(windows)]
    let ruta = match ruta.to_string_lossy().strip_prefix(r"\\?\") {
        Some(s) => std::path::PathBuf::from(s),
        None => ruta.clone(),
    };
    let discos = sysinfo::Disks::new_with_refreshed_list().ok()?;
    discos
        .iter()
        .filter(|d| ruta.starts_with(d.mount_point()))
        .max_by_key(|d| d.mount_point().as_os_str().len())
        .map(|d| d.available_space())
}

/// Va pasando los trozos a `cada`; devuelve los bytes bajados.
async fn bajar_con(id: &str, nombre: &str, url: &str, carpeta: Option<&Path>, mut cada: impl FnMut(&[u8]) -> Result<(), String>) -> Result<u64, String> {
    let c = reqwest::Client::builder()
        .user_agent("REX")
        .connect_timeout(std::time::Duration::from_secs(30))
        .read_timeout(std::time::Duration::from_secs(60)) // si deja de llegar nada en 1 min, se corta
        .build().map_err(|e| e.to_string())?;
    let mut r = c
        .get(url)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("No pude descargar {nombre}: {e}"))?;
    let total = r.content_length();
    if let (Some(t), Some(d)) = (total, carpeta) {
        // Hace falta el archivo y luego descomprimirlo: pide el doble, con 50 MB de margen.
        if libre(d).is_some_and(|l| l < t * 2 + (50 << 20)) {
            return Err(format!("No hay espacio libre suficiente para {nombre} (hacen falta unos {} MB)", (t * 2) >> 20));
        }
    }
    avisar(id, nombre, 0, total, "bajando");
    let (mut hechos, mut ultimo) = (0u64, 0u64);
    loop {
        if cancelada(id) {
            avisar(id, nombre, hechos, total, "cancelada");
            return Err("Descarga cancelada".into());
        }
        let Some(trozo) = r.chunk().await.map_err(|e| format!("La descarga de {nombre} se cortó: {e}"))? else { break };
        cada(&trozo)?;
        hechos += trozo.len() as u64;
        // Un aviso cada ~1 % (o cada 1 MB si no se sabe el tamaño).
        let paso = total.map_or(1 << 20, |t| (t / 100).max(256 << 10));
        if hechos - ultimo >= paso {
            ultimo = hechos;
            avisar(id, nombre, hechos, total, "bajando");
        }
    }
    if total.is_some_and(|t| t != hechos) {
        return Err(format!("La descarga de {nombre} quedó incompleta; inténtalo de nuevo"));
    }
    Ok(hechos)
}

/// Baja `url` a `destino` pasando por `destino.part`; solo queda `destino` si llegó entero.
/// Devuelve la ruta y su huella sha256 en hexadecimal (calculada mientras se escribe).
pub async fn a_archivo(id: &str, nombre: &str, url: &str, destino: &Path) -> Result<(PathBuf, String), String> {
    use sha2::{Digest, Sha256};
    let _turno = Turno::tomar(id)?;
    let part = destino.with_extension(format!(
        "{}part",
        destino.extension().map(|e| format!("{}.", e.to_string_lossy())).unwrap_or_default()
    ));
    let r = async {
        let mut f = std::fs::File::create(&part).map_err(|e| e.to_string())?;
        let mut h = Sha256::new();
        let n = bajar_con(id, nombre, url, destino.parent(), |t| {
            h.update(t);
            f.write_all(t).map_err(|e| e.to_string())
        })
        .await?;
        f.flush().map_err(|e| e.to_string())?;
        drop(f);
        std::fs::rename(&part, destino).map_err(|e| e.to_string())?;
        let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
        Ok::<(u64, String), String>((n, hex))
    }
    .await;
    match r {
        Ok((n, hex)) => {
            avisar(id, nombre, n, Some(n), "lista");
            Ok((destino.to_path_buf(), hex))
        }
        Err(e) => {
            let _ = std::fs::remove_file(&part);
            if !cancelada(id) {
                avisar(id, nombre, 0, None, "error");
            }
            Err(e)
        }
    }
}

/// Para archivos pequeños que se usan en memoria (BepInEx, páginas): igual, con avance.
pub async fn a_memoria(id: &str, nombre: &str, url: &str) -> Result<Vec<u8>, String> {
    let _turno = Turno::tomar(id)?;
    let mut v = Vec::new();
    match bajar_con(id, nombre, url, None, |t| Ok(v.extend_from_slice(t))).await {
        Ok(n) => {
            avisar(id, nombre, n, Some(n), "lista");
            Ok(v)
        }
        Err(e) => {
            if !cancelada(id) {
                avisar(id, nombre, 0, None, "error");
            }
            Err(e)
        }
    }
}

/// Los motores viven en la Release fija «motores», para que la de cada versión solo traiga lo que se instala.
/// Si ahí todavía no está (404), se baja de la última versión, como antes.
pub(crate) async fn de_motores(url: &str) -> String {
    if url.contains("/releases/download/motores/") {
        if let Ok(r) = reqwest::Client::new().head(url).send().await {
            if r.status() == reqwest::StatusCode::NOT_FOUND { return url.replace("/releases/download/motores/", "/releases/latest/download/") }
        }
    }
    url.to_string()
}

/// Pide parar una descarga en curso (se nota en el siguiente trozo).
#[tauri::command]
pub fn descarga_cancelar(id: String) -> bool {
    if !en_curso(&id) {
        return false;
    }
    CANCELAR.lock().map(|mut c| c.insert(id)).unwrap_or(false)
}

/// Qué se está bajando ahora (para pintar bien los botones al volver a una página).
#[tauri::command]
pub fn descargas_en_curso() -> Vec<String> {
    EN_CURSO.lock().map(|e| e.iter().cloned().collect()).unwrap_or_default()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn turno_no_deja_dos_a_la_vez() {
        let a = Turno::tomar("prueba").unwrap();
        assert!(Turno::tomar("prueba").is_err());
        assert!(en_curso("prueba"));
        drop(a);
        assert!(!en_curso("prueba"));
        assert!(Turno::tomar("prueba").is_ok());
    }

    #[test]
    fn libre_da_algo_en_la_carpeta_actual() {
        assert!(libre(Path::new(".")).is_some());
    }
}
