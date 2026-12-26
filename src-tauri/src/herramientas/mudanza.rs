//! Mover un juego a otro disco sin perder nada. Pasos: copiar, comprobar cada archivo con su
//! huella, apartar la carpeta vieja (no se borra) y dejar en su sitio un enlace a la nueva. Con el
//! enlace siguen sirviendo la biblioteca, los accesos directos, Steam y todo lo que REX sabe del
//! juego. La carpeta vieja se borra después, cuando el usuario ya probó que abre.

use crate::biblioteca;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter};

static CANCELAR: AtomicBool = AtomicBool::new(false);
static OCUPADO: Mutex<()> = Mutex::new(());
#[cfg_attr(not(windows), allow(dead_code))]
pub fn ocupada() -> bool {
    OCUPADO.try_lock().is_err()
}

const APARTADA: &str = ".rex_viejo";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Mudanza {
    pub id: String,
    pub nombre: String,
    /// Donde estaba (ahora es un enlace).
    pub vieja: PathBuf,
    /// La carpeta original, apartada.
    pub apartada: PathBuf,
    pub nueva: PathBuf,
    pub bytes: u64,
    pub fecha: u64,
}

fn lista_en(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(super::datos(app, "herramientas")?.join("mudanzas.json"))
}

fn leer(app: &AppHandle) -> Vec<Mudanza> {
    lista_en(app).ok().and_then(|p| fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn escribir(app: &AppHandle, l: &[Mudanza]) -> Result<(), String> {
    fs::write(lista_en(app)?, serde_json::to_vec_pretty(l).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn copiar(origen: &Path, destino: &Path) -> Result<[u8; 32], String> {
    let err = |e: std::io::Error| format!("No pude copiar «{}»: {e}", origen.display());
    let (mut a, mut b) = (fs::File::open(origen).map_err(err)?, fs::File::create_new(destino).map_err(err)?);
    let (mut h, mut buf) = (Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        if CANCELAR.load(Ordering::Relaxed) {
            return Err("Mudanza cancelada".into());
        }
        let n = a.read(&mut buf).map_err(err)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
        b.write_all(&buf[..n]).map_err(err)?;
    }
    b.sync_all().map_err(err)?;
    // La fecha importa: algunos juegos ordenan las partidas por ella.
    if let Ok(t) = a.metadata().and_then(|m| m.modified()) {
        let _ = b.set_modified(t);
    }
    Ok(h.finalize().into())
}

fn huella(p: &Path) -> Result<[u8; 32], String> {
    let mut h = Sha256::new();
    let mut f = fs::File::open(p).map_err(|e| e.to_string())?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        if CANCELAR.load(Ordering::Relaxed) {
            return Err("Mudanza cancelada".into());
        }
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            return Ok(h.finalize().into());
        }
        h.update(&buf[..n]);
    }
}

/// Copia todo y lo comprueba. Si algo falla, borra lo copiado (la carpeta nueva la creó REX).
fn copiar_todo(vieja: &Path, nueva: &Path, mut avance: impl FnMut(&str, u64, u64)) -> Result<u64, String> {
    let lista = super::archivos(vieja);
    let total: u64 = lista.iter().map(|x| x.1).sum();
    let hacer = |avance: &mut dyn FnMut(&str, u64, u64)| -> Result<(), String> {
        crear_carpetas(vieja, nueva)?;
        let (mut hecho, mut huellas) = (0, Vec::with_capacity(lista.len()));
        for (p, n) in &lista {
            let d = nueva.join(p.strip_prefix(vieja).map_err(|e| e.to_string())?);
            huellas.push((copiar(p, &d)?, d));
            hecho += n;
            avance("copiando", hecho, total);
        }
        hecho = 0;
        for ((h, d), (_, n)) in huellas.iter().zip(&lista) {
            if huella(d)? != *h {
                return Err(format!("«{}» no quedó igual al copiarlo. No cambié nada.", d.display()));
            }
            hecho += n;
            avance("comprobando", hecho, total);
        }
        Ok(())
    };
    fs::create_dir(nueva).map_err(|e| format!("No pude crear la carpeta nueva: {e}"))?;
    if let Err(e) = hacer(&mut avance) {
        let _ = fs::remove_dir_all(nueva);
        return Err(e);
    }
    Ok(total)
}

/// También las carpetas vacías: hay juegos que fallan si les falta «save».
fn crear_carpetas(vieja: &Path, nueva: &Path) -> Result<(), String> {
    for e in fs::read_dir(vieja).map_err(|e| e.to_string())?.flatten() {
        let t = e.file_type().map_err(|e| e.to_string())?;
        if t.is_symlink() {
            return Err(format!("«{}» es un enlace a otra carpeta. Este juego no se puede mover así.", e.path().display()));
        }
        if t.is_dir() {
            let d = nueva.join(e.file_name());
            fs::create_dir(&d).map_err(|e| e.to_string())?;
            crear_carpetas(&e.path(), &d)?;
        }
    }
    Ok(())
}

#[cfg(windows)]
fn enlazar(enlace: &Path, destino: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    // «junction»: no pide administrador y sirve entre discos del mismo PC.
    let r = std::process::Command::new("cmd")
        .raw_arg(format!("/D /C \"mklink /J \"{}\" \"{}\"\"", enlace.display(), destino.display()))
        .creation_flags(0x0800_0000)
        .output()
        .map_err(|e| e.to_string())?;
    if r.status.success() { Ok(()) } else { Err("Windows no dejó crear el enlace en ese disco".into()) }
}
#[cfg(unix)]
fn enlazar(enlace: &Path, destino: &Path) -> Result<(), String> {
    std::os::unix::fs::symlink(destino, enlace).map_err(|e| e.to_string())
}

/// Quita solo el enlace. Si ya no es un enlace, no toca nada.
fn quitar_enlace(p: &Path) -> Result<(), String> {
    if !es_enlace(p) {
        return Err(format!("«{}» ya no es un enlace de REX: no lo toco.", p.display()));
    }
    // En Windows un «junction» se quita como carpeta y nunca borra lo de dentro.
    (if cfg!(windows) { fs::remove_dir(p) } else { fs::remove_file(p) }).map_err(|e| e.to_string())
}

fn es_enlace(p: &Path) -> bool {
    fs::read_link(p).is_ok()
}

/// Aparta la vieja y pone el enlace. Si falla, todo vuelve a su sitio.
fn cambiar(vieja: &Path, apartada: &Path, nueva: &Path) -> Result<(), String> {
    fs::rename(vieja, apartada).map_err(|e| format!("No pude apartar la carpeta vieja (¿hay algo del juego abierto?): {e}"))?;
    let r = enlazar(vieja, nueva).and_then(|_| if fs::read_dir(vieja).is_ok() { Ok(()) } else { Err("El enlace no abre la carpeta nueva".into()) });
    if let Err(e) = r {
        if es_enlace(vieja) {
            let _ = quitar_enlace(vieja);
        }
        fs::rename(apartada, vieja).map_err(|x| format!("{e}. Además no pude devolver la carpeta: está en {} ({x})", apartada.display()))?;
        return Err(e);
    }
    Ok(())
}

fn revisar(vieja: &Path, destino: &Path) -> Result<(PathBuf, PathBuf), String> {
    if !vieja.is_dir() {
        return Err("La carpeta del juego ya no está".into());
    }
    if es_enlace(vieja) {
        return Err("Este juego ya se movió. Usa «Volver» si quieres traerlo de nuevo.".into());
    }
    let nombre = vieja.file_name().ok_or("No se puede mover un disco entero")?;
    let (v, d) = (vieja.canonicalize().map_err(|e| e.to_string())?, destino.canonicalize().map_err(|_| "Esa carpeta no existe")?);
    if d.starts_with(&v) {
        return Err("No puedes mover el juego dentro de sí mismo".into());
    }
    if [vieja, destino].iter().any(|p| p.to_string_lossy().contains(['%', '"'])) {
        return Err("La ruta tiene un signo % o comillas. Cámbiale el nombre a la carpeta primero.".into());
    }
    let nueva = destino.join(nombre);
    if nueva.exists() {
        return Err(format!("Ya hay algo en {}. Elige otra carpeta.", nueva.display()));
    }
    let mut a = vieja.as_os_str().to_os_string();
    a.push(APARTADA);
    let apartada = PathBuf::from(a);
    if apartada.exists() {
        return Err(format!("Quedó una copia de otra mudanza en {}. Revísala y quítala primero.", apartada.display()));
    }
    Ok((nueva, apartada))
}

#[tauri::command(async)]
pub fn juego_mover(app: AppHandle, id: String, destino: String) -> Result<Mudanza, String> {
    let _g = OCUPADO.try_lock().map_err(|_| "Ya hay una mudanza en marcha")?;
    let j = biblioteca::leer(&app)?.into_iter().find(|j| j.id == id).ok_or("Ese juego ya no está en la biblioteca")?;
    if crate::acelerador::hay_juego_abierto() || crate::cheats::juego_abierto_en(j.carpeta.clone()) {
        return Err("Cierra el juego antes de moverlo".into());
    }
    let (vieja, destino) = (PathBuf::from(&j.carpeta), PathBuf::from(destino));
    let (nueva, apartada) = revisar(&vieja, &destino)?;
    let pesa: u64 = super::archivos(&vieja).iter().map(|x| x.1).sum();
    if crate::descargas::libre(&destino).is_some_and(|l| l < pesa + (200 << 20)) {
        return Err("En ese disco no cabe el juego".into());
    }
    CANCELAR.store(false, Ordering::Relaxed);
    let mut ultimo = 0;
    let bytes = copiar_todo(&vieja, &nueva, |fase, hecho, total| {
        let p = if total == 0 { 100 } else { hecho * 100 / total };
        if p != ultimo {
            ultimo = p;
            let _ = app.emit("mudanza-avance", serde_json::json!({ "fase": fase, "hecho": hecho, "total": total }));
        }
    })?;
    if crate::acelerador::hay_juego_abierto() {
        let _ = fs::remove_dir_all(&nueva);
        return Err("Se abrió un juego mientras copiaba. No cambié nada; inténtalo con todo cerrado.".into());
    }
    cambiar(&vieja, &apartada, &nueva).inspect_err(|_| {
        let _ = fs::remove_dir_all(&nueva);
    })?;
    let m = Mudanza { id, nombre: j.nombre, vieja, apartada, nueva, bytes, fecha: super::ahora_ms() };
    let mut l = leer(&app);
    l.push(m.clone());
    escribir(&app, &l)?;
    Ok(m)
}

#[tauri::command]
pub fn mudanza_cancelar() {
    CANCELAR.store(true, Ordering::Relaxed);
}

#[derive(Serialize)]
pub struct Linea {
    #[serde(flatten)]
    m: Mudanza,
    /// La carpeta vieja sigue apartada: se puede volver sin copiar todo, o borrarla.
    queda_vieja: bool,
}

#[tauri::command(async)]
pub fn mudanza_lista(app: AppHandle) -> Vec<Linea> {
    leer(&app).into_iter().filter(|m| es_enlace(&m.vieja)).map(|m| Linea { queda_vieja: m.apartada.is_dir(), m }).collect()
}

/// El usuario ya probó el juego: borra la carpeta vieja y libera el espacio.
#[tauri::command(async)]
pub fn mudanza_borrar_vieja(app: AppHandle, id: String) -> Result<(), String> {
    let _g = OCUPADO.try_lock().map_err(|_| "Hay una mudanza en marcha")?;
    let m = leer(&app).into_iter().find(|m| m.id == id).ok_or("No encuentro esa mudanza")?;
    if !m.nueva.is_dir() || !es_enlace(&m.vieja) {
        return Err("No veo el juego en su sitio nuevo (¿está conectado ese disco?). No borré nada.".into());
    }
    if !m.apartada.to_string_lossy().ends_with(APARTADA) {
        return Err("Esa carpeta no la apartó REX".into());
    }
    fs::remove_dir_all(&m.apartada).map_err(|e| format!("No pude borrar la carpeta vieja: {e}"))
}

/// Devuelve lo que se escribió en la carpeta nueva después de mudarse (partidas, ajustes).
fn traer_cambios(nueva: &Path, apartada: &Path) -> Result<usize, String> {
    let mut n = 0;
    for (p, _) in super::archivos(nueva) {
        let d = apartada.join(p.strip_prefix(nueva).map_err(|e| e.to_string())?);
        let igual = match (p.metadata(), d.metadata()) {
            (Ok(a), Ok(b)) => a.len() == b.len() && a.modified().ok() == b.modified().ok(),
            _ => false,
        };
        // La fecha puede redondearse entre discos (exFAT): ante la duda se compara el contenido.
        if igual || (d.is_file() && huella(&p)? == huella(&d)?) {
            continue;
        }
        if let Some(c) = d.parent() {
            fs::create_dir_all(c).map_err(|e| e.to_string())?;
        }
        fs::copy(&p, &d).map_err(|e| format!("No pude traer «{}»: {e}", p.display()))?;
        n += 1;
    }
    Ok(n)
}

/// Deshace la mudanza: el juego vuelve a su carpeta de siempre, con lo que se haya jugado mientras.
#[tauri::command(async)]
pub fn mudanza_volver(app: AppHandle, id: String) -> Result<String, String> {
    let _g = OCUPADO.try_lock().map_err(|_| "Hay una mudanza en marcha")?;
    if crate::acelerador::hay_juego_abierto() {
        return Err("Cierra el juego primero".into());
    }
    let mut l = leer(&app);
    let i = l.iter().position(|m| m.id == id).ok_or("No encuentro esa mudanza")?;
    let m = l[i].clone();
    if crate::cheats::juego_abierto_en(m.nueva.display().to_string()) {
        return Err("Cierra el juego primero".into());
    }
    if !m.nueva.is_dir() {
        return Err("No veo la carpeta nueva (¿está conectado ese disco?)".into());
    }
    CANCELAR.store(false, Ordering::Relaxed);
    if m.apartada.is_dir() {
        traer_cambios(&m.nueva, &m.apartada)?;
    } else {
        // La vieja ya se borró: se copia de vuelta entera, comprobando otra vez.
        if m.apartada.parent().and_then(crate::descargas::libre).is_some_and(|l| l < m.bytes + (200 << 20)) {
            return Err("En el disco de antes ya no cabe el juego".into());
        }
        copiar_todo(&m.nueva, &m.apartada, |fase, hecho, total| {
            let _ = app.emit("mudanza-avance", serde_json::json!({ "fase": fase, "hecho": hecho, "total": total }));
        })?;
    }
    quitar_enlace(&m.vieja)?;
    fs::rename(&m.apartada, &m.vieja).map_err(|e| format!("Tu juego está completo en {}, pero no pude ponerle su nombre: {e}", m.apartada.display()))?;
    l.remove(i);
    escribir(&app, &l)?;
    // Lo de la carpeta nueva ya está entero en la vieja.
    let _ = fs::remove_dir_all(&m.nueva);
    Ok(format!("«{}» volvió a su carpeta de siempre", m.nombre))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn muda_con_enlace_y_vuelve_con_lo_jugado() {
        let d = super::super::carpeta_prueba("mudanza");
        let (vieja, otro) = (d.join("Juego viejo"), d.join("disco2"));
        fs::create_dir_all(vieja.join("save")).unwrap();
        fs::create_dir_all(vieja.join("vacia")).unwrap();
        fs::create_dir_all(&otro).unwrap();
        fs::write(vieja.join("Game.exe"), vec![7u8; 3 << 20]).unwrap();
        fs::write(vieja.join("save/a.sav"), b"uno").unwrap();
        let (nueva, apartada) = revisar(&vieja, &otro).unwrap();
        assert!(revisar(&vieja, &vieja.join("save")).is_err(), "dentro de sí mismo");
        assert_eq!(copiar_todo(&vieja, &nueva, |_, _, _| {}).unwrap(), (3 << 20) + 3);
        assert!(nueva.join("vacia").is_dir());
        cambiar(&vieja, &apartada, &nueva).unwrap();
        assert!(es_enlace(&vieja) && apartada.is_dir());
        assert!(revisar(&vieja, &otro).is_err(), "ya se movió");
        // Se juega en la nueva a través del enlace.
        fs::write(vieja.join("save/a.sav"), b"dos").unwrap();
        fs::write(vieja.join("save/b.sav"), b"nueva").unwrap();
        assert_eq!(traer_cambios(&nueva, &apartada).unwrap(), 2);
        quitar_enlace(&vieja).unwrap();
        fs::rename(&apartada, &vieja).unwrap();
        assert!(quitar_enlace(&vieja).is_err(), "una carpeta de verdad no se toca");
        assert_eq!(fs::read(vieja.join("save/a.sav")).unwrap(), b"dos");
        assert_eq!(fs::read(vieja.join("save/b.sav")).unwrap(), b"nueva");
        assert!(nueva.join("Game.exe").is_file());
        let _ = fs::remove_dir_all(d);
    }
}
