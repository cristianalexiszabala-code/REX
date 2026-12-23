//! Espacio por juego: cuánto ocupa cada uno, cuáles llevan meses sin abrirse y cuáles están
//! repetidos. Solo mira; no borra nada.

use crate::biblioteca::{self, Juego};
use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

#[derive(Serialize)]
pub struct Fila {
    id: String,
    bytes: u64,
    archivos: usize,
    existe: bool,
}

#[derive(Serialize)]
pub struct Disco {
    donde: String,
    total: u64,
    libre: u64,
}

#[derive(Serialize)]
pub struct Espacio {
    filas: Vec<Fila>,
    discos: Vec<Disco>,
    /// Grupos de juegos que parecen el mismo (mismo .exe) en carpetas distintas.
    repetidos: Vec<Vec<String>>,
}

pub fn discos() -> Vec<Disco> {
    let Ok(l) = sysinfo::Disks::new_with_refreshed_list() else { return Vec::new() };
    let mut v: Vec<Disco> = l
        .iter()
        .filter(|d| d.total_space() > 1 << 30)
        .map(|d| Disco { donde: d.mount_point().display().to_string(), total: d.total_space(), libre: d.available_space() })
        .collect();
    v.sort_by(|a, b| a.donde.cmp(&b.donde));
    v.dedup_by(|a, b| a.donde == b.donde);
    v
}

/// Mismo juego = mismo nombre y tamaño del .exe, y además mismo nombre de juego o mismos bytes en
/// total: «Game.exe» de RPG Maker es idéntico en miles de juegos distintos.
fn repetidos(juegos: &[(String, String, PathBuf, Option<PathBuf>, u64)]) -> Vec<Vec<String>> {
    let limpio = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let mut g: HashMap<(String, u64, String), Vec<(String, PathBuf)>> = HashMap::new();
    for (id, nombre, carpeta, exe, bytes) in juegos {
        let Some(exe) = exe else { continue };
        let Ok(m) = exe.metadata() else { continue };
        let n = exe.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        let real = carpeta.canonicalize().unwrap_or(carpeta.clone());
        for clave in [format!("n:{}", limpio(nombre)), format!("b:{bytes}")] {
            let l = g.entry((n.clone(), m.len(), clave)).or_default();
            if !l.iter().any(|(_, c)| *c == real) {
                l.push((id.clone(), real.clone()));
            }
        }
    }
    let mut v: Vec<Vec<String>> = g
        .into_values()
        .filter(|l| l.len() > 1)
        .map(|l| {
            let mut ids: Vec<String> = l.into_iter().map(|(id, _)| id).collect();
            ids.sort();
            ids
        })
        .collect();
    v.sort();
    v.dedup();
    v
}

#[tauri::command(async)]
pub fn espacio_juegos(app: AppHandle) -> Result<Espacio, String> {
    let juegos: Vec<Juego> = biblioteca::leer(&app)?;
    let (mut filas, mut datos) = (Vec::new(), Vec::new());
    for (i, j) in juegos.iter().enumerate() {
        let _ = app.emit("espacio-avance", (i + 1, juegos.len()));
        let c = Path::new(&j.carpeta);
        let a = super::archivos(c);
        let bytes = a.iter().map(|x| x.1).sum();
        filas.push(Fila { id: j.id.clone(), bytes, archivos: a.len(), existe: c.is_dir() });
        datos.push((j.id.clone(), j.nombre.clone(), c.to_path_buf(), j.exe.as_ref().map(PathBuf::from), bytes));
    }
    Ok(Espacio { filas, discos: discos(), repetidos: repetidos(&datos) })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn reconoce_repetidos_sin_confundir_juegos_distintos() {
        let d = super::super::carpeta_prueba("espacio");
        let mut l = Vec::new();
        for (id, nombre, datos) in [("a", "Luna Roja", 10), ("b", "luna roja!", 25), ("c", "Otro juego", 30)] {
            let c = d.join(id);
            std::fs::create_dir_all(&c).unwrap();
            std::fs::write(c.join("Game.exe"), b"igual").unwrap();
            l.push((id.to_string(), nombre.to_string(), c.clone(), Some(c.join("Game.exe")), datos));
        }
        assert_eq!(repetidos(&l), [["a", "b"]]);
        assert_eq!(super::super::archivos(&d).len(), 3);
        let _ = std::fs::remove_dir_all(d);
    }
}
