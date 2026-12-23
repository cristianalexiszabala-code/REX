//! Copia de todas las partidas de un juego de una sola vez («Preparar este juego»).
//! Solo lee las partidas y deja las copias al lado (rex_copias/historial); queda anotado en
//! Actividad y desde ahí «Deshacer» vuelve a esa copia. Firmado: CAZU

use super::{paquete, unity, Paquete};
use crate::historial::{self, nucleo, Copia, Nueva, Reversa};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_ARCHIVOS: usize = 300;
const MAX_TAM: u64 = 50 << 20;

#[derive(Serialize)]
pub struct Partidas {
    cuantas: usize,
    bytes: u64,
    /// Unity: parte de la partida está en el registro de Windows (también se copia).
    registro: bool,
}

/// Archivos de dentro de una carpeta de partidas (hasta 2 niveles), sin copias ni temporales.
fn juntar(dir: &Path, nivel: u8, sirve: &dyn Fn(&str) -> bool, v: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let (p, n) = (e.path(), e.file_name().to_string_lossy().to_lowercase());
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() {
            if nivel < 2 && n != "rex_copias" {
                juntar(&p, nivel + 1, sirve, v);
            }
        } else if t.is_file()
            && v.len() < MAX_ARCHIVOS
            && ![".bak", ".tmp", ".rextmp", ".log"].iter().any(|x| n.ends_with(x))
            && sirve(&n)
            && e.metadata().is_ok_and(|m| m.len() > 0 && m.len() <= MAX_TAM)
        {
            v.push(p);
        }
    }
}

/// Los demás motores: carpetas de partidas conocidas y partidas sueltas junto al juego.
fn genericas(carpeta: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    for base in [carpeta.to_path_buf(), carpeta.join("www"), carpeta.join("game")] {
        for e in fs::read_dir(&base).into_iter().flatten().flatten() {
            let (p, n) = (e.path(), e.file_name().to_string_lossy().to_lowercase());
            if p.is_dir() {
                if matches!(n.as_str(), "save" | "saves" | "savedata" | "savegames" | "saved") {
                    juntar(&p, 0, &|_| true, &mut v);
                }
            } else if v.len() < MAX_ARCHIVOS
                && (n.ends_with(".sav") || (n.starts_with("save") && [".lsd", ".rvdata2", ".rvdata", ".rxdata"].iter().any(|x| n.ends_with(x))))
                && e.metadata().is_ok_and(|m| m.len() > 0 && m.len() <= MAX_TAM)
            {
                v.push(p);
            }
        }
    }
    v
}

pub(crate) fn buscar(carpeta: &str) -> (Vec<PathBuf>, Option<unity::Juego>) {
    let paq = paquete(carpeta).ok();
    let mut v = Vec::new();
    if let Some(Paquete::RpgMaker(save, _)) = &paq {
        juntar(save, 2, &|n| n.ends_with(".rpgsave") || n.ends_with(".rmmzsave"), &mut v);
    } else if let Some(Paquete::Perfil(dir, p)) = &paq {
        juntar(dir, 2, &|n| p.es_partida(n), &mut v);
    } else if let Some(Paquete::Unity(j)) = paq {
        v = unity::listar(&j).iter().filter_map(|g| unity::ruta(&j, &g.archivo).ok()).collect();
        return (v, Some(j));
    }
    if v.is_empty() {
        v = genericas(Path::new(carpeta));
    }
    (v, None)
}

#[tauri::command(async)] // fuera del hilo de la ventana
pub fn partidas_ver(carpeta: String) -> Partidas {
    let (v, j) = buscar(&carpeta);
    Partidas {
        cuantas: v.len(),
        bytes: v.iter().filter_map(|p| p.metadata().ok()).map(|m| m.len()).sum(),
        registro: j.is_some_and(|j| unity::hay_prefs(&j)),
    }
}

fn copiar_todas(archivos: &[PathBuf]) -> Result<Vec<Copia>, String> {
    archivos
        .iter()
        .map(|p| Ok(Copia { archivo: p.display().to_string(), copia: nucleo::copiar(p)?.display().to_string() }))
        .collect()
}

#[tauri::command(async)]
pub fn partidas_copiar(app: tauri::AppHandle, carpeta: String) -> Result<String, String> {
    let (v, j) = buscar(&carpeta);
    let registro = match j.filter(unity::hay_prefs) {
        Some(j) => {
            unity::copiar_prefs(&j)?;
            true
        }
        None => false,
    };
    if v.is_empty() && !registro {
        return Err("Todavía no hay partidas que copiar".into());
    }
    let copias = copiar_todas(&v)?;
    let n = copias.len();
    let mut hecho = Vec::new();
    if n > 0 {
        hecho.push(if n == 1 { "1 archivo de partida copiado".to_string() } else { format!("{n} archivos de partida copiados") });
        historial::anotar(
            &app,
            Nueva {
                tipo: "cheat",
                carpeta,
                resumen: "Copia de tus partidas (Deshacer = volver a esta copia)".into(),
                detalles: vec![hecho[0].clone()],
                reversa: Reversa::Archivos { copias },
            },
        );
    }
    if registro {
        hecho.push("copia de lo guardado en el registro de Windows".into());
    }
    Ok(hecho.join(" y "))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn juego(n: &str, archivos: &[&str]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_prueba_copia_{n}"));
        let _ = fs::remove_dir_all(&d);
        for a in archivos {
            let p = d.join(a);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, b"partida").unwrap();
        }
        d
    }

    #[test]
    fn encuentra_las_partidas_y_no_lo_demas() {
        let d = juego("renpy", &["game/saves/1-1-LT1.save", "game/saves/persistent", "game/saves/rex_copias/historial/x.bak", "game/script.rpy"]);
        assert_eq!(partidas_ver(d.display().to_string()).cuantas, 2);
        let d2 = juego("viejo", &["Save01.lsd", "RPG_RT.ldb", "Map0001.lmu"]);
        assert_eq!(partidas_ver(d2.display().to_string()).cuantas, 1);
        let d3 = juego("nada", &["juego.exe"]);
        assert_eq!(partidas_ver(d3.display().to_string()).cuantas, 0);
        for x in [d, d2, d3] {
            let _ = fs::remove_dir_all(x);
        }
    }

    #[test]
    fn la_copia_se_puede_restaurar() {
        let d = juego("restaurar", &["save/a.dat", "save/sub/b.dat"]);
        let (v, _) = buscar(&d.display().to_string());
        let copias = copiar_todas(&v).unwrap();
        assert_eq!(copias.len(), 2);
        fs::write(d.join("save/a.dat"), b"cambiada").unwrap();
        nucleo::restaurar(&copias).unwrap();
        assert_eq!(fs::read(d.join("save/a.dat")).unwrap(), b"partida");
        // Las copias no cuentan como partidas la próxima vez.
        assert_eq!(buscar(&d.display().to_string()).0.len(), 2);
        let _ = fs::remove_dir_all(d);
    }
}
