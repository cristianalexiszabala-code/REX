//! Juegos descargados en el teléfono que no vienen en .zip (v0.39): .7z y .rar.
//! Firmado: CAZU

use crate::intercambio as inter;
use crate::juegos::{self, JuegoLocal};
use crate::unity::Plan;
use serde_json::json;
use std::fs;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Runtime};

/// None = no es de estos formatos (sigue el camino del .zip). `unity` = el jugador ya aceptó un Unity de Windows.
pub fn importar<R: Runtime>(app: &AppHandle<R>, dir: &Path, f: &mut fs::File, partes: Vec<fs::File>, nombre: &str, unity: bool, clave: Option<&str>) -> Option<Result<JuegoLocal, String>> {
    let mut ini = [0u8; 8];
    let _ = f.rewind();
    let n = f.read(&mut ini).unwrap_or(0);
    let _ = f.rewind();
    if ini[..n].starts_with(b"Rar!\x1a\x07") {
        return Some(abrir_rar(dir, f, partes, nombre, unity, clave, |hechos, todo, archivo| {
            let _ = app.emit("importar-avance", json!({ "hechos": hechos, "total": todo.max(1), "fase": "descomprimiendo", "archivo": archivo }));
        }));
    }
    if !ini[..n].starts_with(b"7z\xbc\xaf\x27\x1c") {
        return None;
    }
    let total = f.metadata().map(|m| m.len()).unwrap_or(0);
    Some(abrir_7z(dir, f, nombre, unity, clave, |hechos, todo, archivo| {
        let _ = app.emit("importar-avance", json!({ "hechos": hechos, "total": todo.max(1), "fase": "descomprimiendo", "archivo": archivo }));
        let _ = total;
    }))
}

fn abrir_rar(dir: &Path, f: &fs::File, partes: Vec<fs::File>, nombre: &str, unity: bool, clave: Option<&str>, mut avance: impl FnMut(u64, u64, &str)) -> Result<JuegoLocal, String> {
    let mut a = crate::play_abrir::Abierto { f: f.try_clone().map_err(crate::play_abrir::mal)?, partes, clave: clave.map(String::from) };
    let mut a = crate::play_abrir::abrir_rar(&mut a)?;
    let n = a.indice();
    let plan = plan_unity(n.iter().map(|x| (x.0.as_str(), x.1)));
    dejar_listo(dir, nombre, plan, unity, |tmp| {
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
                    avance(van, todo, &rel);
                }
                Ok(())
            }).map_err(mal_clave)?;
        }
        Ok(())
    })
}

fn abrir_7z(dir: &Path, f: &fs::File, nombre: &str, unity: bool, clave: Option<&str>, mut avance: impl FnMut(u64, u64, &str)) -> Result<JuegoLocal, String> {
    {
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
        let plan = plan_unity(a.archive().files.iter().map(|e| (e.name(), e.size())));
        dejar_listo(dir, nombre, plan, unity, |tmp| {
        let todo: u64 = a.archive().files.iter().map(|e| e.size()).sum();
        let mut van = 0;
        let mut toca = juegos::cada_rato();
        a.for_each_entries(|e, r| {
            let rel = e.name().replace('\\', "/");
            if e.is_directory() || !inter::ruta_ok(&rel) {
                // Con archivos «sólidos» hay que leerlos igual para llegar al siguiente.
                van += std::io::copy(r, &mut std::io::sink())?;
                return Ok(true);
            }
            let p = tmp.join(&rel);
            fs::create_dir_all(p.parent().unwrap_or(tmp))?;
            juegos::copiar(r, &mut fs::File::create(&p)?, |k| {
                van += k;
                if toca() { avance(van, todo, &rel) }
            })?;
            Ok(true)
        })
        .map_err(error)?;
        Ok(())
        })
    }
}

fn plan_unity<'a>(n: impl Iterator<Item = (&'a str, u64)>) -> Option<Plan> {
    let v: Vec<(PathBuf, u64)> = n.map(|(r, t)| (r.replace('\\', "/"), t)).filter(|x| inter::ruta_ok(&x.0)).map(|(r, t)| (r.into(), t)).collect();
    crate::unity::plan(&v)
}

/// Descomprime con `sacar` en una carpeta aparte, busca el juego y lo deja en la biblioteca.
fn dejar_listo(dir: &Path, nombre: &str, unity: Option<Plan>, con_unity: bool, sacar: impl FnOnce(&Path) -> Result<(), String>) -> Result<JuegoLocal, String> {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    if let Some(p) = unity {
        let publica = crate::unity::carpeta_publica().ok_or("Es un juego Unity de Windows: juégalo desde tu PC con Moonlight (pestaña Jugar).")?;
        return if con_unity { dejar_unity(dir, &publica, &p, format!("{nanos:x}"), sacar) } else { Err(crate::unity::aviso(&p)) };
    }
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
        if j.motor == "html" {
            crate::unity::abrir_web(Path::new(&j.web))?;
        }
        juegos::escribir_meta(dir, &j)?;
        Ok(j)
    })();
    let _ = fs::remove_dir_all(&tmp);
    r
}

/// Un Unity de Windows va completo a la carpeta que lee GameNative (unity.rs).
fn dejar_unity(dir: &Path, publica: &Path, p: &Plan, id: String, sacar: impl FnOnce(&Path) -> Result<(), String>) -> Result<JuegoLocal, String> {
    let fin = crate::unity::destino(publica, p)?;
    // Dentro de la misma carpeta: pasarlo a su sitio es cambiarle el nombre.
    let tmp = fin.join(".rex");
    let r = (|| {
        fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        sacar(&tmp)?;
        for e in fs::read_dir(tmp.join(&p.zip.base)).map_err(|e| e.to_string())?.flatten() {
            fs::rename(e.path(), fin.join(e.file_name())).map_err(|e| e.to_string())?;
        }
        let _ = fs::remove_dir_all(&tmp);
        let unity = Some(crate::unity::terminar(&fin, p)?);
        let carpeta = fin.to_string_lossy().to_string();
        let j = JuegoLocal { id, nombre: p.zip.nombre.clone(), motor: "unity".into(), web: carpeta.clone(), carpeta, bytes: juegos::tam_carpeta(&fin), agregado: juegos::ahora(), unity, ..Default::default() };
        juegos::escribir_meta(dir, &j)?;
        Ok(j)
    })();
    if r.is_err() {
        let _ = fs::remove_dir_all(&fin);
    }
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
    fn rar_partido_y_solido() {
        let d = std::env::temp_dir().join(format!("rex_rar_partes_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let abrir = |n: u32| fs::File::open(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("pruebas/rar/juego.part{n}.rar"))).unwrap();
        assert_eq!(abrir_rar(&d, &abrir(1), vec![abrir(2)], "juego.rar", false, None, |_, _, _| {}).unwrap_err(), crate::rar::FALTAN);
        let mut f = abrir(1);
        assert!(!crate::play_abrir::es_play(&mut f, &[abrir(2), abrir(3)], None));
        let j = abrir_rar(&d, &f, vec![abrir(2), abrir(3)], "juego.rar", false, None, |_, _, _| {}).unwrap();
        assert!(Path::new(&j.web).join("js/rpg_core.js").metadata().is_ok_and(|m| m.len() == 9000), "{}", j.web);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn unity_en_7z_va_a_la_carpeta_publica() {
        let d = std::env::temp_dir().join(format!("rex_7z_unity_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for r in ["o/P/G.exe", "o/P/UnityCrashHandler64.exe", "o/P/G_Data/globalgamemanagers"] {
            fs::create_dir_all(d.join(r).parent().unwrap()).unwrap();
            fs::write(d.join(r), r).unwrap();
        }
        let p = plan_unity(["P/G.exe", "P\\G_Data\\globalgamemanagers", "../x"].into_iter().map(|n| (n, 1))).unwrap();
        assert_eq!((p.zip.base.clone(), p.bytes), (PathBuf::from("P"), 2));
        fs::create_dir_all(d.join("juegos")).unwrap();
        let sacar = |t: &Path| fs::rename(d.join("o/P"), t.join("P")).map_err(|e| e.to_string());
        let j = dejar_unity(&d.join("juegos"), &d.join("pub"), &p, "a1".into(), sacar).unwrap();
        let c = Path::new(&j.carpeta);
        assert_eq!((j.motor.as_str(), c), ("unity", d.join("pub/G").as_path()));
        assert!(c.join("G.exe").is_file() && c.join(".gamenative").is_file() && !c.join(".rex").exists() && !c.join("UnityCrashHandler64.exe").exists());
        assert!(d.join("juegos/a1.json").is_file());
        let _ = fs::remove_dir_all(&d);
    }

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
        let j = abrir_7z(&dir, &fs::File::open(d.join("j.7z")).unwrap(), "Bonito.7z", false, None, |_, _, _| {}).unwrap();
        assert_eq!((j.motor.as_str(), j.nombre.as_str()), ("rpgmaker-mv", "Bonito"));
        assert!(Path::new(&j.web).join("index.html").is_file() && !Path::new(&j.carpeta).join("Game.exe").exists());
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
        let _ = fs::remove_dir_all(d);
    }
}
