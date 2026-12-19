//! Limpieza de REX (v0.38) — CAZU — GPL-3.0-or-later
//! Muestra cuánto ocupa cada cosa que REX guarda y borra solo lo que el usuario elija
//! (la interfaz siempre pregunta antes). Nunca toca juegos ni partidas actuales: de las
//! copias de partidas (rex_copias) deja siempre las 5 más nuevas de cada carpeta.
use crate::biblioteca;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Clone)]
pub struct Cosa {
    id: String,
    nombre: String,
    detalle: String,
    bytes: u64,
    /// true = se puede borrar sin perder nada (se vuelve a crear solo).
    seguro: bool,
}

/// Copias de partidas: se borran las de más de 30 días, dejando siempre las 5 más nuevas.
const COPIAS_DIAS: u64 = 30;
const COPIAS_GUARDAR: usize = 5;

pub fn tam(p: &Path) -> u64 {
    let Ok(m) = fs::symlink_metadata(p) else { return 0 };
    if m.is_file() { return m.len(); }
    if !m.is_dir() { return 0; }
    fs::read_dir(p).into_iter().flatten().flatten().map(|e| tam(&e.path())).sum()
}

/// Carpetas `rex_copias` dentro de la carpeta de un juego (hasta 4 niveles).
fn carpetas_copias(raiz: &Path, nivel: u8, v: &mut Vec<PathBuf>) {
    for e in fs::read_dir(raiz).into_iter().flatten().flatten() {
        let p = e.path();
        if !e.file_type().is_ok_and(|t| t.is_dir()) { continue; }
        if e.file_name() == "rex_copias" { v.push(p); } else if nivel < 4 { carpetas_copias(&p, nivel + 1, v); }
    }
}

/// Archivos de copias que se pueden borrar: más viejos que `dias`, sin tocar los `guardar` más nuevos de cada carpeta.
pub fn copias_viejas(dir: &Path, dias: u64, guardar: usize) -> Vec<PathBuf> {
    let limite = SystemTime::now() - Duration::from_secs(dias * 86_400);
    let mut v = Vec::new();
    let mut pila = vec![dir.to_path_buf()];
    while let Some(d) = pila.pop() {
        let mut archivos: Vec<(SystemTime, PathBuf)> = Vec::new();
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() { pila.push(p); } else if m.is_file() { archivos.push((m.modified().unwrap_or(SystemTime::now()), p)); }
        }
        archivos.sort_by(|a, b| b.0.cmp(&a.0));
        v.extend(archivos.into_iter().skip(guardar).filter(|(t, _)| *t < limite).map(|x| x.1));
    }
    v
}

fn datos(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

/// Lo que se puede limpiar: (id, nombre, detalle, rutas, seguro).
fn lista(app: &AppHandle) -> Result<Vec<(String, String, String, Vec<PathBuf>, bool)>, String> {
    let d = datos(app)?;
    let mut v = Vec::new();
    let mut add = |id: &str, n: &str, det: &str, r: Vec<PathBuf>, s: bool| v.push((id.to_string(), n.to_string(), det.to_string(), r, s));
    // Versiones viejas que deja «Actualizar» o una descarga cortada.
    let restos: Vec<PathBuf> = fs::read_dir(d.join("emuladores")).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "bak" || x == "nuevo")).collect();
    add("emu_viejos", "Versiones viejas de emuladores", "Copias que quedan al actualizar un emulador. No hacen falta.", restos, true);
    add("actualizacion", "Instaladores de actualizaciones de REX", "Lo que bajó REX para actualizarse. Ya está instalado.", vec![std::env::temp_dir().join("REX-actualizacion")], true);
    add("portadas_moonlight", "Portadas para Moonlight", "REX las vuelve a crear solas cuando hagan falta.", vec![d.join("portadas_moonlight")], true);
    if let Ok(l) = app.path().app_local_data_dir() {
        let w = l.join("EBWebView").join("Default");
        add("cache_ventana", "Caché de la ventana de REX", "Archivos temporales de la interfaz. Se vuelven a crear solos.",
            ["Cache", "Code Cache", "GPUCache", "Service Worker/CacheStorage"].iter().map(|c| w.join(c)).collect(), true);
    }
    // Copias de partidas en las carpetas de los juegos de la biblioteca.
    let mut copias = Vec::new();
    for j in biblioteca::leer(app).unwrap_or_default() {
        let mut cs = Vec::new();
        carpetas_copias(Path::new(&j.carpeta), 0, &mut cs);
        for c in cs { copias.extend(copias_viejas(&c, COPIAS_DIAS, COPIAS_GUARDAR)); }
    }
    add("copias_viejas", "Copias viejas de partidas",
        &format!("Copias de más de {COPIAS_DIAS} días que REX hace antes de cambiar una partida. Siempre quedan las {COPIAS_GUARDAR} más nuevas de cada juego. Lo borrado ya no se puede deshacer desde el Historial."),
        copias, false);
    add("voz", "Voz de REX (Kokoro)", "Si la borras, REX la vuelve a bajar la próxima vez que quieras usar la voz.", vec![d.join("modelos")], false);
    add("consolas", "Núcleos de consolas", "Las consolas que bajaste en Emuladores. Tus juegos y partidas no se tocan.", vec![d.join("consolas").join("nucleos")], false);
    for e in crate::emuladores::EXTERNOS {
        add(&format!("emu_{}", e.id), &format!("Emulador {}", e.nombre),
            "Tendrás que instalarlo otra vez para usarlo. Su configuración se borra con él.", vec![d.join("emuladores").join(e.id)], false);
    }
    add("herramientas", "Herramientas de reescalado (OptiScaler…)", "Se vuelven a bajar si las pides otra vez.", vec![d.join("herramientas")], false);
    add("memoria_traduccion", "Memoria de traducción", "Frases ya traducidas que REX reutiliza (ahorra tiempo y dinero). Si la borras, se traduce todo de nuevo.",
        vec![d.join("memoria_traduccion.sqlite")], false);
    Ok(v)
}

/// Cuánto ocupa cada cosa (solo las que ocupan algo).
#[tauri::command]
pub async fn limpieza_medir(app: AppHandle) -> Result<Vec<Cosa>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        Ok(lista(&app)?.into_iter().map(|(id, nombre, detalle, r, seguro)| Cosa { bytes: r.iter().map(|p| tam(p)).sum(), id, nombre, detalle, seguro })
            .filter(|c| c.bytes > 0).collect())
    }).await.map_err(|e| e.to_string())?
}

/// Borra una cosa de la lista. Devuelve los bytes liberados.
#[tauri::command]
pub async fn limpieza_borrar(app: AppHandle, id: String) -> Result<u64, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (_, nombre, _, rutas, _) = lista(&app)?.into_iter().find(|x| x.0 == id).ok_or("No sé qué es eso")?;
        let antes: u64 = rutas.iter().map(|p| tam(p)).sum();
        let mut fallos = 0;
        for p in &rutas {
            let r = if p.is_dir() { fs::remove_dir_all(p) } else if p.exists() { fs::remove_file(p) } else { Ok(()) };
            if r.is_err() { fallos += 1; }
        }
        let libre = antes.saturating_sub(rutas.iter().map(|p| tam(p)).sum());
        if fallos > 0 && libre == 0 { return Err(format!("No pude borrar «{nombre}»: está en uso. Cierra lo que lo use (o reinicia REX si es la voz) y vuelve a intentarlo.")); }
        Ok(libre)
    }).await.map_err(|e| e.to_string())?
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn deja_las_copias_nuevas() {
        let d = std::env::temp_dir().join(format!("rex_prueba_limpieza_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("historial")).unwrap();
        for i in 0..8 { fs::write(d.join("historial").join(format!("c{i}.rpgsave")), b"x").unwrap(); }
        // Todas son de hoy: ninguna pasa de 30 días.
        assert!(copias_viejas(&d, 30, 5).is_empty());
        // Con 0 días: se borran todas menos las 5 más nuevas.
        assert_eq!(copias_viejas(&d, 0, 5).len(), 3);
        assert_eq!(tam(&d), 8);
        let _ = fs::remove_dir_all(&d);
    }
}
