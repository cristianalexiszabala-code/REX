//! Gestor de mods por juego (v0.40) — CAZU — GPL-3.0-or-later
//! - reglas.rs: dónde va cada archivo según el motor, qué cargador necesita.
//! - nucleo.rs: guardar, poner, quitar y volver atrás.
//! REX no trae ni descarga mods: el jugador elige el archivo que bajó y REX lo coloca. Con antitrampas
//! o juego en línea solo avisa; no apaga ni esquiva ninguna protección.
pub mod nucleo;
#[cfg(test)]
mod pruebas;
mod reglas;

use crate::historial::{self, nucleo::{Nueva, Reversa}};
use nucleo::Foto;
use reglas::Familia;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

/// Un cambio a la vez: dos a medias sobre el mismo juego se pisarían.
static TURNO: Mutex<()> = Mutex::new(());

#[derive(Serialize)]
struct FilaMod { id: String, nombre: String, activo: bool, bytes: u64, agregado: u64, archivos: usize, donde: String, ojo: Vec<String> }

#[derive(Serialize)]
pub struct Vista {
    motor: String,
    puestos: bool,
    mods: Vec<FilaMod>,
    choques: Vec<nucleo::Choque>,
    cargadores: Vec<reglas::Cargador>,
    /// Qué mods sabe poner y qué hace el orden.
    explica: &'static str,
    orden: &'static str,
    antitrampas: Vec<String>,
    /// Aviso de modo en línea (GTA Online, Red Dead Online). «id» es la página oficial que lo explica.
    en_linea: Option<EnLinea>,
    /// Archivos que una actualización del juego quitó o cambió.
    perdidos: usize,
    /// Mods que ya estaban, puestos a mano.
    ajenos: Vec<String>,
    /// Página para buscar mods (id de reglas::PAGINAS).
    buscar: &'static str,
}

#[derive(Serialize)]
struct EnLinea { juego: &'static str, texto: &'static str, paginas: Vec<(&'static str, &'static str)> }

fn en_linea(f: Familia) -> Option<EnLinea> {
    match f {
        Familia::GtaV => Some(EnLinea { juego: "GTA Online", texto: "Los mods son solo para el Modo Historia. Si entras a GTA Online con mods puestos, Rockstar puede bloquear tu cuenta. Antes de jugar en línea, apaga los mods aquí.",
            paginas: vec![("rockstar_mods", "Qué permite Rockstar"), ("rockstar_battleye", "BattlEye y el Modo Historia")] }),
        Familia::Rdr2 => Some(EnLinea { juego: "Red Dead Online", texto: "Los mods son solo para el modo historia. Si entras a Red Dead Online con mods puestos, Rockstar puede bloquear tu cuenta. Antes de jugar en línea, apaga los mods aquí.",
            paginas: vec![("rockstar_mods", "Qué permite Rockstar")] }),
        _ => None,
    }
}

fn casa(app: &AppHandle, carpeta: &str) -> Result<PathBuf, String> {
    let h = Sha256::digest(carpeta.trim_end_matches(['/', '\\']).to_lowercase().as_bytes());
    let n: String = h.iter().take(8).map(|b| format!("{b:02x}")).collect();
    Ok(app.path().app_local_data_dir().map_err(|e| e.to_string())?.join("mods").join(n))
}

/// (familia, motor, antitrampas que se ven en los archivos)
fn mirar(juego: &Path) -> Result<(Familia, String, Vec<String>), String> {
    let d = crate::motores::detectar(juego)?;
    let motor = d.resultados.first().map(|r| r.motor.clone()).unwrap_or_default();
    let mut a = d.antitrampas;
    for x in crate::seguridad::antitrampas_en(Some(juego), &[]) { if !a.contains(&x) { a.push(x); } }
    Ok((reglas::familia(&motor, juego), motor, a))
}

async fn en_hilo<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || { let _g = TURNO.lock().unwrap_or_else(|p| p.into_inner()); f() }).await.map_err(|e| format!("Fallo interno: {e}"))?
}

fn anotar(app: &AppHandle, carpeta: &str, resumen: String, detalles: Vec<String>, antes: Option<Foto>) {
    let reversa = antes.map_or(Reversa::Ninguna, |antes| Reversa::Mods { carpeta: carpeta.into(), antes });
    historial::anotar(app, Nueva { tipo: "mods", carpeta: carpeta.into(), resumen, detalles, reversa });
}

/// Lo usa el historial para deshacer: vuelve a los mods de esa foto y devuelve la de ahora.
pub async fn volver(app: &AppHandle, carpeta: String, foto: Foto) -> Result<(String, Foto), String> {
    let dir = casa(app, &carpeta)?;
    en_hilo(move || {
        let (antes, a) = nucleo::cambiar(&dir, Path::new(&carpeta), false, |e| { e.volver(&foto); Ok(()) })?;
        Ok((std::iter::once("Listo: los mods volvieron a como estaban.".to_string()).chain(a).collect::<Vec<_>>().join(" "), antes))
    }).await
}

#[tauri::command]
pub async fn mods_ver(app: AppHandle, carpeta: String) -> Result<Vista, String> {
    let dir = casa(&app, &carpeta)?;
    en_hilo(move || {
        let juego = Path::new(&carpeta);
        let (f, motor, antitrampas) = mirar(juego)?;
        let e = nucleo::leer(&dir, &carpeta)?;
        let on: Vec<String> = if e.puestos { e.mods.iter().filter(|m| m.activo).flat_map(|m| m.plan.archivos.iter().map(|x| x.1.to_lowercase())).collect() } else { vec![] };
        let (explica, orden) = reglas::explicar(f);
        let nuestro = |r: &str| e.archivos.keys().any(|k| k == r || k.starts_with(&format!("{r}/")));
        Ok(Vista {
            cargadores: reglas::cargadores(f, &motor, juego, &on),
            choques: if e.puestos { nucleo::choques(&e) } else { vec![] },
            perdidos: nucleo::perdidos(&dir, juego, &e),
            ajenos: reglas::ajenos(f, juego, &nuestro),
            en_linea: en_linea(f),
            buscar: match f { Familia::GtaV => "buscar_gta5", Familia::Rdr2 => "buscar_rdr2", _ => "buscar" },
            motor, puestos: e.puestos, explica, orden, antitrampas,
            mods: e.mods.iter().map(|m| FilaMod {
                id: m.id.clone(), nombre: m.nombre.clone(), activo: m.activo, bytes: m.bytes, agregado: m.agregado, archivos: m.plan.archivos.len(), ojo: m.plan.ojo.clone(),
                donde: m.plan.archivos.first().map(|x| match x.1.rsplit_once('/') { Some((d, _)) => d.replace("/{orden}_", "/"), None => "carpeta del juego".into() }).unwrap_or_default(),
            }).collect(),
        })
    }).await
}

#[derive(Serialize)]
pub struct Agregado {
    id: String,
    nombre: String,
    /// Cosas peligrosas que vio el escáner de seguridad (solo avisa).
    peligros: Vec<String>,
}

/// Guarda el mod en REX, apagado. `destino`: carpeta del juego que eligió el jugador (si REX no sabe dónde va).
#[tauri::command]
pub async fn mods_agregar(app: AppHandle, carpeta: String, origen: String, destino: Option<String>) -> Result<Agregado, String> {
    let dir = casa(&app, &carpeta)?;
    en_hilo(move || {
        let juego = Path::new(&carpeta);
        let destino = destino.map(|d| {
            let (j, d) = (std::fs::canonicalize(juego).map_err(|e| e.to_string())?, std::fs::canonicalize(d).map_err(|e| e.to_string())?);
            d.strip_prefix(&j).map(|r| r.to_string_lossy().replace('\\', "/")).map_err(|_| "Elige una carpeta que esté dentro del juego".to_string())
        }).transpose()?;
        let id = nucleo::agregar(&dir, juego, mirar(juego)?.0, Path::new(&origen), destino.as_deref(), crate::biblioteca::ahora())?;
        let nombre = nucleo::leer(&dir, &carpeta)?.mods.iter().find(|m| m.id == id).map(|m| m.nombre.clone()).unwrap_or_default();
        let mut peligros: Vec<String> = crate::seguridad::analizar(&dir.join(&id), |_| {}).hallazgos.into_iter().filter(|h| h.nivel == "rojo").map(|h| format!("{} ({})", h.que, h.ruta)).collect();
        peligros.truncate(5);
        Ok(Agregado { id, nombre, peligros })
    }).await
}

/// Enciende o apaga un mod.
#[tauri::command]
pub async fn mods_activar(app: AppHandle, carpeta: String, id: String, si: bool) -> Result<Vec<String>, String> {
    let (dir, c) = (casa(&app, &carpeta)?, carpeta.clone());
    let (nombre, antes, avisos) = en_hilo(move || {
        let mut nombre = String::new();
        let (f, a) = nucleo::cambiar(&dir, Path::new(&c), false, |e| {
            let m = e.mods.iter_mut().find(|m| m.id == id).ok_or("Ese mod ya no está")?;
            m.activo = si; nombre = m.nombre.clone(); Ok(())
        })?;
        Ok((nombre, f, a))
    }).await?;
    anotar(&app, &carpeta, format!("Mod {}: {nombre}", if si { "puesto" } else { "quitado del juego" }), avisos.clone(), Some(antes));
    Ok(avisos)
}

/// Interruptor general: apaga todos sin perder cuáles estaban encendidos.
#[tauri::command]
pub async fn mods_todos(app: AppHandle, carpeta: String, si: bool) -> Result<Vec<String>, String> {
    let (dir, c) = (casa(&app, &carpeta)?, carpeta.clone());
    let (antes, avisos) = en_hilo(move || nucleo::cambiar(&dir, Path::new(&c), false, |e| { e.puestos = si; Ok(()) })).await?;
    anotar(&app, &carpeta, if si { "Mods puestos en el juego".into() } else { "Mods apagados: juego como el original".into() }, avisos.clone(), Some(antes));
    Ok(avisos)
}

/// Orden nuevo (ids de arriba abajo).
#[tauri::command]
pub async fn mods_ordenar(app: AppHandle, carpeta: String, orden: Vec<String>) -> Result<Vec<String>, String> {
    let (dir, c) = (casa(&app, &carpeta)?, carpeta.clone());
    let (antes, avisos) = en_hilo(move || nucleo::cambiar(&dir, Path::new(&c), false, |e| { e.mods.sort_by_key(|m| orden.iter().position(|x| *x == m.id).unwrap_or(usize::MAX)); Ok(()) })).await?;
    anotar(&app, &carpeta, "Orden de los mods cambiado".into(), avisos.clone(), Some(antes));
    Ok(avisos)
}

/// Vuelve a poner lo que una actualización del juego quitó.
#[tauri::command]
pub async fn mods_reponer(app: AppHandle, carpeta: String) -> Result<Vec<String>, String> {
    let (dir, c) = (casa(&app, &carpeta)?, carpeta.clone());
    let (_, avisos) = en_hilo(move || nucleo::cambiar(&dir, Path::new(&c), true, |_| Ok(()))).await?;
    anotar(&app, &carpeta, "Mods puestos otra vez tras una actualización".into(), avisos.clone(), None);
    Ok(avisos)
}

/// Quita el mod del juego y borra la copia que guarda REX.
#[tauri::command]
pub async fn mods_borrar(app: AppHandle, carpeta: String, id: String) -> Result<Vec<String>, String> {
    let (dir, c) = (casa(&app, &carpeta)?, carpeta.clone());
    let (nombre, avisos) = en_hilo(move || {
        let nombre = nucleo::leer(&dir, &c)?.mods.iter().find(|m| m.id == id).map(|m| m.nombre.clone()).ok_or("Ese mod ya no está")?;
        Ok((nombre, nucleo::borrar(&dir, Path::new(&c), &id)?))
    }).await?;
    anotar(&app, &carpeta, format!("Mod borrado: {nombre}"), avisos.clone(), None);
    Ok(avisos)
}

/// Abre una página oficial de la lista fija.
#[tauri::command]
pub fn mods_pagina(id: String) -> Result<(), String> {
    let url = reglas::PAGINAS.iter().find(|p| p.0 == id).ok_or("Página desconocida")?.1;
    let r = if cfg!(windows) { std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn() } else { std::process::Command::new(if cfg!(target_os = "macos") { "open" } else { "xdg-open" }).arg(url).spawn() };
    r.map(|_| ()).map_err(|e| format!("No pude abrir el navegador: {e}"))
}
