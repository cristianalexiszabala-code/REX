//! Partidas con nombre: guarda todas las partidas de un juego con el nombre que quieras («antes
//! del jefe») y vuelve a ellas con un clic. Las fotos viven en la carpeta de datos de REX, así
//! que aguantan aunque se reinstale el juego. Antes de volver a una, REX guarda cómo está todo.

use crate::cheats::{copia, unity};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

const MAX: usize = 60;
/// Las que hace REX sola antes de volver a otra; de esas solo guarda las últimas.
const MAX_SOLAS: usize = 5;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Foto {
    pub id: u64,
    pub nombre: String,
    pub bytes: u64,
    /// true = la hizo REX antes de volver a otra.
    pub sola: bool,
    /// Dónde va cada archivo; la copia es «<n>.dat».
    pub archivos: Vec<PathBuf>,
    /// Lo que Unity guarda en el registro de Windows.
    #[serde(default)]
    pub registro: Vec<serde_json::Value>,
}

fn sitio(app: &AppHandle, carpeta: &str) -> Result<PathBuf, String> {
    let clave = crate::actualizador::sha256_hex(carpeta.trim_end_matches(['/', '\\']).to_lowercase().as_bytes());
    super::datos(app, &format!("partidas/{}", &clave[..24]))
}

fn leer(dir: &Path) -> Vec<Foto> {
    let mut v: Vec<Foto> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| serde_json::from_slice(&fs::read(e.path().join("foto.json")).ok()?).ok())
        .collect();
    v.sort_by_key(|f| std::cmp::Reverse(f.id));
    v
}

fn guardar(dir: &Path, nombre: &str, sola: bool, archivos: Vec<PathBuf>, registro: Vec<serde_json::Value>) -> Result<Foto, String> {
    let id = leer(dir).first().map_or(0, |f| f.id + 1).max(super::ahora_ms());
    let d = dir.join(id.to_string());
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let mut bytes = 0;
    for (i, p) in archivos.iter().enumerate() {
        bytes += fs::copy(p, d.join(format!("{i}.dat"))).map_err(|e| {
            let _ = fs::remove_dir_all(&d);
            format!("No pude copiar «{}»: {e}", p.display())
        })?;
    }
    let f = Foto { id, nombre: nombre.into(), bytes, sola, archivos, registro };
    // Lo último: sin este archivo la foto no existe, así una copia a medias nunca se ofrece.
    fs::write(d.join("foto.json"), serde_json::to_vec(&f).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    for vieja in leer(dir).iter().filter(|f| f.sola).skip(MAX_SOLAS) {
        let _ = fs::remove_dir_all(dir.join(vieja.id.to_string()));
    }
    Ok(f)
}

fn poner(dir: &Path, f: &Foto) -> Result<(), String> {
    let d = dir.join(f.id.to_string());
    if (0..f.archivos.len()).any(|i| !d.join(format!("{i}.dat")).is_file()) {
        return Err("A esa partida le falta un archivo. No cambié nada.".into());
    }
    for (i, p) in f.archivos.iter().enumerate() {
        if let Some(c) = p.parent() {
            fs::create_dir_all(c).map_err(|e| e.to_string())?;
        }
        let tmp = p.with_extension("rextmp");
        fs::copy(d.join(format!("{i}.dat")), &tmp).and_then(|_| fs::rename(&tmp, p)).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("No pude poner «{}»: {e}", p.display())
        })?;
    }
    Ok(())
}

fn ahora(carpeta: &str) -> (Vec<PathBuf>, Vec<serde_json::Value>, Option<unity::Juego>) {
    let (v, j) = copia::buscar(carpeta);
    let r = j.as_ref().map(unity::sacar_prefs).unwrap_or_default();
    (v, r, j)
}

#[tauri::command(async)]
pub fn ranuras_ver(app: AppHandle, carpeta: String) -> Result<Vec<Foto>, String> {
    Ok(leer(&sitio(&app, &carpeta)?))
}

#[tauri::command(async)]
pub fn ranuras_guardar(app: AppHandle, carpeta: String, nombre: String) -> Result<Foto, String> {
    let nombre = nombre.trim();
    if nombre.is_empty() || nombre.chars().count() > 80 {
        return Err("Ponle un nombre de hasta 80 letras".into());
    }
    let dir = sitio(&app, &carpeta)?;
    if leer(&dir).iter().filter(|f| !f.sola).count() >= MAX {
        return Err(format!("Ya tienes {MAX} partidas guardadas de este juego. Borra alguna que no uses."));
    }
    let (v, r, _) = ahora(&carpeta);
    if v.is_empty() && r.is_empty() {
        return Err("Todavía no encuentro partidas de este juego. Guarda una dentro del juego y vuelve.".into());
    }
    guardar(&dir, nombre, false, v, r)
}

#[tauri::command(async)]
pub fn ranuras_volver(app: AppHandle, carpeta: String, id: u64) -> Result<String, String> {
    if crate::acelerador::hay_juego_abierto() || crate::cheats::juego_abierto_en(carpeta.clone()) {
        return Err("Cierra el juego primero: si no, puede pisar la partida al salir".into());
    }
    let dir = sitio(&app, &carpeta)?;
    let f = leer(&dir).into_iter().find(|f| f.id == id).ok_or("Esa partida ya no está")?;
    let (v, r, j) = ahora(&carpeta);
    let antes = if v.is_empty() && r.is_empty() { None } else { Some(guardar(&dir, &format!("Antes de volver a «{}»", f.nombre), true, v, r)?) };
    let registro = |l: &[serde_json::Value]| match &j {
        Some(j) if !l.is_empty() => unity::poner_prefs(j, l),
        _ => Ok(()),
    };
    if let Err(e) = poner(&dir, &f).and_then(|_| registro(&f.registro)) {
        if let Some(a) = antes {
            let _ = poner(&dir, &a).and_then(|_| registro(&a.registro));
        }
        return Err(format!("{e} Dejé tus partidas como estaban."));
    }
    Ok(format!("Listo: volviste a «{}»", f.nombre))
}

#[tauri::command(async)]
pub fn ranuras_borrar(app: AppHandle, carpeta: String, id: u64) -> Result<(), String> {
    fs::remove_dir_all(sitio(&app, &carpeta)?.join(id.to_string())).map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn guarda_vuelve_y_poda_las_solas() {
        let d = super::super::carpeta_prueba("ranuras");
        let (juego, dir) = (d.join("juego"), d.join("fotos"));
        fs::create_dir_all(juego.join("save")).unwrap();
        let p = juego.join("save/a.sav");
        fs::write(&p, b"antes del jefe").unwrap();
        let (v, _, _) = ahora(&juego.display().to_string());
        assert_eq!(v, [p.clone()]);
        let f = guardar(&dir, "Antes del jefe", false, v.clone(), vec![]).unwrap();
        fs::write(&p, b"perdi todo").unwrap();
        for _ in 0..7 {
            guardar(&dir, "x", true, v.clone(), vec![]).unwrap();
        }
        poner(&dir, &f).unwrap();
        assert_eq!(fs::read(&p).unwrap(), b"antes del jefe");
        let l = leer(&dir);
        assert_eq!((l.len(), l.iter().filter(|f| f.sola).count()), (6, 5));
        fs::remove_file(dir.join(f.id.to_string()).join("0.dat")).unwrap();
        assert!(poner(&dir, &f).is_err());
        let _ = fs::remove_dir_all(d);
    }
}
