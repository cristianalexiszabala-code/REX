//! Juegos descargados en el teléfono que no vienen en .zip (v0.39): .7z y .rar.
//! Firmado: CAZU

use crate::intercambio as inter;
use crate::juegos::{self, JuegoLocal};
use serde_json::json;
use std::fs;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Runtime};

/// None = no es de estos formatos (sigue el camino del .zip).
pub fn importar<R: Runtime>(app: &AppHandle<R>, dir: &Path, f: &mut fs::File, nombre: &str, clave: Option<&str>) -> Option<Result<JuegoLocal, String>> {
    let mut ini = [0u8; 8];
    let _ = f.rewind();
    let n = f.read(&mut ini).unwrap_or(0);
    let _ = f.rewind();
    if ini[..n].starts_with(b"Rar!\x1a\x07") {
        return Some(abrir_rar(dir, f, nombre, clave, |hechos, todo| {
            let _ = app.emit("importar-avance", json!({ "hechos": hechos, "total": todo.max(1), "fase": "descomprimiendo" }));
        }));
    }
    if !ini[..n].starts_with(b"7z\xbc\xaf\x27\x1c") {
        return None;
    }
    let total = f.metadata().map(|m| m.len()).unwrap_or(0);
    Some(abrir_7z(dir, f, nombre, clave, |hechos, todo| {
        let _ = app.emit("importar-avance", json!({ "hechos": hechos, "total": todo.max(1), "fase": "descomprimiendo" }));
        let _ = total;
    }))
}

fn abrir_rar(dir: &Path, f: &mut fs::File, nombre: &str, clave: Option<&str>, mut avance: impl FnMut(u64, u64)) -> Result<JuegoLocal, String> {
    dejar_listo(dir, nombre, |tmp| {
        let mut a = crate::rar::abrir(Box::new(std::io::BufReader::with_capacity(1 << 20, f)), vec![], crate::play_abrir::ram_libre(), clave)?;
        let n = a.indice();
        let (todo, mut van) = (n.iter().map(|x| x.1).sum(), 0);
        let mut ultimo = std::time::Instant::now();
        for (i, (nombre, _)) in n.iter().enumerate() {
            let rel = nombre.replace('\\', "/");
            if rel.ends_with('/') || !inter::ruta_ok(&rel) { continue }
            let p = tmp.join(&rel);
            fs::create_dir_all(p.parent().unwrap_or(tmp)).map_err(crate::play_abrir::mal)?;
            // Con una clave mala, lo que sale no se entiende: eso no es «archivo dañado».
            let mal_clave = |e: String| if clave.is_some() && e.starts_with("No pude abrirlo:") { crate::rar::CLAVE_MALA.into() } else { e };
            a.sacar(i, &mut fs::File::create(&p).map_err(crate::play_abrir::mal)?, &mut |k| {
                van += k;
                if ultimo.elapsed().as_millis() > 200 {
                    ultimo = std::time::Instant::now();
                    avance(van, todo);
                }
                Ok(())
            }).map_err(mal_clave)?;
        }
        Ok(())
    })
}

fn abrir_7z(dir: &Path, f: &fs::File, nombre: &str, clave: Option<&str>, mut avance: impl FnMut(u64, u64)) -> Result<JuegoLocal, String> {
    dejar_listo(dir, nombre, |tmp| {
        let error = |e: sevenz_rust2::Error| {
            let t = e.to_string();
            let l = t.to_lowercase();
            if l.contains("badpassword") {
                crate::rar::CLAVE_MALA.to_string()
            } else if l.contains("password") || l.contains("encrypt") {
                crate::rar::PIDE_CLAVE.to_string()
            } else if l.contains("no space") || l.contains("os error 28") {
                "No hay espacio en el teléfono para este juego. Libera espacio y prueba otra vez.".into()
            } else if clave.is_some() {
                crate::rar::CLAVE_MALA.into()
            } else {
                format!("No pude abrir el .7z: {t}")
            }
        };
        let password = clave.map_or_else(sevenz_rust2::Password::empty, sevenz_rust2::Password::from);
        let mut a = sevenz_rust2::ArchiveReader::new(f, password).map_err(error)?;
        let todo: u64 = a.archive().files.iter().map(|e| e.size()).sum();
        let mut van = 0;
        let mut ultimo = std::time::Instant::now();
        a.for_each_entries(|e, r| {
            let rel = e.name().replace('\\', "/");
            if e.is_directory() || !inter::ruta_ok(&rel) {
                // Con archivos «sólidos» hay que leerlos igual para llegar al siguiente.
                std::io::copy(r, &mut std::io::sink())?;
                return Ok(true);
            }
            let p = tmp.join(&rel);
            fs::create_dir_all(p.parent().unwrap_or(tmp))?;
            van += std::io::copy(r, &mut fs::File::create(&p)?)?;
            if ultimo.elapsed().as_millis() > 200 {
                ultimo = std::time::Instant::now();
                avance(van, todo);
            }
            Ok(true)
        })
        .map_err(error)?;
        Ok(())
    })
}

/// Descomprime con `sacar` en una carpeta aparte, busca el juego y lo deja en la biblioteca.
fn dejar_listo(dir: &Path, nombre: &str, sacar: impl FnOnce(&Path) -> Result<(), String>) -> Result<JuegoLocal, String> {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let tmp = dir.join(format!("trayendo_{nanos:x}"));
    fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let r = (|| {
        sacar(&tmp)?;
        let (raiz, motor, web) = buscar_juego(&tmp)?;
        let id = format!("{nanos:x}");
        let fin = dir.join(&id);
        let web = fin.join(web.strip_prefix(&raiz).unwrap_or(Path::new("")));
        // Lo que solo sirve en Windows no ocupa sitio en el teléfono.
        for a in inter::listar_todo(&raiz) {
            if inter::sobra(Path::new(&a.r)) {
                let _ = fs::remove_file(raiz.join(a.r));
            }
        }
        fs::rename(&raiz, &fin).map_err(|e| e.to_string())?;
        let respaldo = Path::new(nombre).file_stem().map(|s| s.to_string_lossy().to_string()).filter(|s| !s.is_empty() && !s.contains(':')).unwrap_or_else(|| "Juego".into());
        let web_s = web.to_string_lossy().trim_end_matches('/').to_string();
        let j = JuegoLocal {
            id,
            nombre: juegos::nombre_de(&fin, Path::new(&web_s), &respaldo),
            motor,
            carpeta: fin.to_string_lossy().into(),
            web: web_s,
            bytes: juegos::tam_carpeta(&fin),
            agregado: juegos::ahora(),
            ..Default::default()
        };
        juegos::escribir_meta(dir, &j)?;
        Ok(j)
    })();
    let _ = fs::remove_dir_all(&tmp);
    r
}

/// La carpeta del juego: la menos profunda que un motor reconoce (hasta 4 niveles).
fn buscar_juego(raiz: &Path) -> Result<(PathBuf, String, PathBuf), String> {
    let mut nivel = vec![raiz.to_path_buf()];
    let mut error = String::new();
    for _ in 0..5 {
        let mut otro = vec![];
        for d in nivel {
            match juegos::detectar(&d) {
                Ok((m, w)) => return Ok((d, m, w)),
                Err(e) if error.is_empty() => error = e,
                Err(_) => {}
            }
            otro.extend(fs::read_dir(&d).map(|x| x.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect::<Vec<_>>()).unwrap_or_default());
        }
        nivel = otro;
    }
    Err(error)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn importa_un_7z() {
        let d = std::env::temp_dir().join(format!("rex_7z_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for r in ["o/Mi juego/www/js/rpg_core.js", "o/Mi juego/www/index.html", "o/Mi juego/Game.exe", "o/Mi juego/locales/es.pak"] {
            fs::create_dir_all(d.join(r).parent().unwrap()).unwrap();
            fs::write(d.join(r), r).unwrap();
        }
        sevenz_rust2::compress_to_path(d.join("o"), d.join("j.7z")).unwrap();
        let dir = d.join("juegos");
        fs::create_dir_all(&dir).unwrap();
        let j = abrir_7z(&dir, &fs::File::open(d.join("j.7z")).unwrap(), "Bonito.7z", None, |_, _| {}).unwrap();
        assert_eq!((j.motor.as_str(), j.nombre.as_str()), ("rpgmaker-mv", "Bonito"));
        assert!(Path::new(&j.web).join("index.html").is_file() && !Path::new(&j.carpeta).join("Game.exe").exists());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        let _ = fs::remove_dir_all(d);
    }
}
