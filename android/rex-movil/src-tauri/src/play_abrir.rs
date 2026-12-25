//! «Abrir un juego»: cualquier archivo que la persona tenga. Se mira lo que hay DENTRO: un disco
//! suelto se abre tal cual; un .zip o .7z con un juego de PlayStation se descomprime en su carpeta
//! de juegos; lo demás sigue por los caminos que REX ya tenía. No pregunta de dónde salió.
//! Todo por trozos (los discos pesan de 1 a 50 GB). Firmado: CAZU
use crate::intercambio::ruta_ok;
use crate::play::{aparte, fd, orden};
use crate::play_disco as disco;
use serde_json::{json, Value};
use std::io::{Read, Seek, Write};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use tauri::{AppHandle, Emitter, Manager};

type R<T> = Result<T, String>;
static CANCELAR: AtomicBool = AtomicBool::new(false);
const CANCELADO: &str = "Cancelado";

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Es { Disco, Cue, Zip, SieteZ, Rar, Exe, Otro }

/// Por lo que hay dentro, no por el nombre.
pub fn mirar<F: Read + Seek>(f: &mut F, nombre: &str) -> Es {
    let mut ini = [0u8; 64];
    let _ = f.rewind();
    let n = f.read(&mut ini).unwrap_or(0);
    let _ = f.rewind();
    let ini = &ini[..n];
    let ext = nombre.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
    if ini.starts_with(b"PK\x03\x04") { return Es::Zip }
    if ini.starts_with(b"7z\xbc\xaf\x27\x1c") { return Es::SieteZ }
    if ini.starts_with(b"Rar!\x1a\x07") { return Es::Rar }
    if ini.starts_with(b"MZ") { return Es::Exe }
    if [&b"CISO"[..], b"MComprHD", b"\0PBP", b"\x7fELF"].iter().any(|m| ini.starts_with(m)) { return Es::Disco }
    if ext == "cue" && String::from_utf8_lossy(ini).to_ascii_uppercase().contains("FILE") { return Es::Cue }
    let es = disco::identificar(f).is_ok();
    let _ = f.rewind();
    // Un .bin o .img de CD que REX no sabe leer por dentro (audio, otra consola) igual se prueba.
    if es || (["iso", "bin", "img"].contains(&ext.as_str()) && f.seek(std::io::SeekFrom::End(0)).unwrap_or(0) > 10 << 20) { Es::Disco } else { Es::Otro }
}

/* ---------------- qué hay en un .zip o .7z ---------------- */

/// Lo que se saca de un comprimido: (posición en el índice, ruta dentro de la subcarpeta, tamaño).
#[derive(Debug, Default)]
pub struct Plan { pub archivos: Vec<(usize, String, u64)>, pub ps3: bool }

impl Plan {
    pub fn total(&self) -> u64 { self.archivos.iter().fold(0, |a, x| a.saturating_add(x.2)) }
}

/// None = ahí no hay un juego de PlayStation. `n` = (nombre, tamaño) de cada entrada.
pub fn plan(n: &[(String, u64)]) -> Option<Plan> {
    let rutas: Vec<String> = n.iter().map(|x| x.0.replace('\\', "/")).collect();
    let bajo: Vec<String> = rutas.iter().map(|r| r.to_ascii_lowercase()).collect();
    let buena = |i: usize| !rutas[i].ends_with('/') && ruta_ok(&rutas[i]);
    let ext = |i: usize| bajo[i].rsplit('/').next().and_then(|x| x.rsplit_once('.')).map(|x| x.1.to_string()).unwrap_or_default();
    // Una carpeta de PS3 (con PS3_GAME) o de homebrew de PSP (con EBOOT.PBP) va entera.
    for (marca, ps3) in [("ps3_game/param.sfo", true), ("eboot.pbp", false)] {
        let donde = (0..n.len()).find(|&i| buena(i) && (bajo[i] == marca || bajo[i].ends_with(&format!("/{marca}"))));
        if let Some(i) = donde {
            let base = &rutas[i][..rutas[i].len() - marca.len()];
            let archivos = (0..n.len()).filter(|&k| buena(k) && rutas[k].starts_with(base)).map(|k| (k, rutas[k][base.len()..].to_string(), n[k].1)).collect();
            return Some(Plan { archivos, ps3 });
        }
    }
    // Un juego de PC (RPG Maker, Unity, Ren'Py…) también trae .bin o .img: esos no son discos.
    let de_pc = bajo.iter().any(|r| {
        let f = r.rsplit('/').next().unwrap_or("");
        ["index.html", "game.ini", "package.json", "rpg_rt.ldb", "androidmanifest.xml", "startup.tjs"].contains(&f) || [".exe", ".rpa", ".rpyc", ".xp3", ".rgssad", ".rgss2a", ".rgss3a", ".apk"].iter().any(|e| f.ends_with(e))
    });
    let fuerte = |i: usize| ["iso", "cso", "chd", "pbp", "cue"].contains(&ext(i).as_str());
    let hay_fuerte = (0..n.len()).any(|i| buena(i) && fuerte(i));
    if de_pc && !hay_fuerte { return None }
    let sirve = |i: usize| buena(i) && (fuerte(i) || (["bin", "img"].contains(&ext(i).as_str()) && (hay_fuerte || n[i].1 > 10 << 20)) || (ext(i) == "elf" && !de_pc));
    let cuales: Vec<usize> = (0..n.len()).filter(|&i| sirve(i)).collect();
    // Se quita la carpeta que todos comparten.
    let mut base = rutas[*cuales.first()?].rsplit_once('/').map_or(String::new(), |x| format!("{}/", x.0));
    while !cuales.iter().all(|&i| rutas[i].starts_with(&base)) {
        base = base.trim_end_matches('/').rsplit_once('/').map_or(String::new(), |x| format!("{}/", x.0));
    }
    Some(Plan { archivos: cuales.into_iter().map(|i| (i, rutas[i][base.len()..].to_string(), n[i].1)).collect(), ps3: false })
}

fn mal(e: impl std::fmt::Display) -> String {
    let t = e.to_string();
    let l = t.to_ascii_lowercase();
    if l.contains("password") || l.contains("encrypt") || l.contains("aes") {
        "Tiene contraseña. Descomprímelo aparte (por ejemplo con ZArchiver) y abre el juego.".into()
    } else if l.contains("no space") || l.contains("os error 28") {
        "No hay espacio en el teléfono para este juego. Libera espacio y prueba otra vez.".into()
    } else if t == CANCELADO {
        t
    } else {
        format!("No pude abrirlo: {t}")
    }
}

/// Entradas de un .zip o .7z: (nombre, tamaño). Solo lee el índice.
pub fn indice<F: Read + Seek>(f: &mut F, es: Es) -> R<Vec<(String, u64)>> {
    let _ = f.rewind();
    if es == Es::SieteZ {
        let a = sevenz_rust2::ArchiveReader::new(f, sevenz_rust2::Password::empty()).map_err(mal)?;
        return Ok(a.archive().files.iter().map(|e| (if e.is_directory() { format!("{}/", e.name()) } else { e.name().to_string() }, e.size())).collect());
    }
    let mut z = zip::ZipArchive::new(f).map_err(mal)?;
    (0..z.len()).map(|i| z.by_index_raw(i).map(|e| (e.name().to_string(), e.size())).map_err(mal)).collect()
}

/* ---------------- sacar ---------------- */

/// Dónde se escribe. None = ese archivo ya estaba, igual.
pub trait Destino {
    fn crear(&mut self, ruta: &str, faltan: u64) -> R<Option<Box<dyn Write>>>;
}

/// Copia por trozos: avisa, se puede cancelar y no deja pasar más de lo que decía el índice.
fn copiar(de: &mut dyn Read, a: &mut dyn Write, tope: u64, avance: &mut dyn FnMut(u64)) -> R<()> {
    let mut b = vec![0u8; 1 << 20];
    let mut van = 0u64;
    loop {
        if CANCELAR.load(SeqCst) { return Err(CANCELADO.into()) }
        let n = de.read(&mut b).map_err(mal)?;
        if n == 0 { return a.flush().map_err(mal) }
        van += n as u64;
        if van > tope { return Err("El comprimido está mal hecho (un archivo pesa más de lo que dice)".into()) }
        a.write_all(&b[..n]).map_err(mal)?;
        avance(n as u64);
    }
}

pub fn sacar<F: Read + Seek>(f: &mut F, es: Es, p: &Plan, d: &mut dyn Destino, avance: &mut dyn FnMut(u64, u64)) -> R<()> {
    let _ = f.rewind();
    let total = p.total();
    let mut hechos = 0u64;
    let mut sumar = |n: u64| { hechos += n; avance(hechos, total) };
    let mut faltan = total;
    if es == Es::SieteZ {
        let mut a = sevenz_rust2::ArchiveReader::new(f, sevenz_rust2::Password::empty()).map_err(mal)?;
        let quiero: std::collections::HashMap<String, (String, u64)> = {
            let n = &a.archive().files;
            p.archivos.iter().filter_map(|(i, r, t)| n.get(*i).map(|e| (e.name().to_string(), (r.clone(), *t)))).collect()
        };
        let mut quedan = quiero.len();
        let mut fallo = None;
        a.for_each_entries(|e, r| {
            let res = match quiero.get(e.name()) {
                // En los 7z «sólidos» hay que leer también lo que no se saca.
                None => copiar(r, &mut std::io::sink(), u64::MAX, &mut |_| {}),
                Some((ruta, t)) => {
                    quedan -= 1;
                    let res = d.crear(ruta, faltan).and_then(|w| match w {
                        Some(mut w) => copiar(r, &mut w, *t, &mut sumar),
                        None => copiar(r, &mut std::io::sink(), *t, &mut sumar),
                    });
                    faltan = faltan.saturating_sub(*t);
                    res
                }
            };
            match res {
                Ok(()) => Ok(quedan > 0),
                Err(x) => { fallo = Some(x); Ok(false) }
            }
        })
        .map_err(mal)?;
        return fallo.map_or(Ok(()), Err);
    }
    let mut z = zip::ZipArchive::new(f).map_err(mal)?;
    for (i, ruta, t) in &p.archivos {
        let mut e = z.by_index(*i).map_err(mal)?;
        match d.crear(ruta, faltan)? {
            Some(mut w) => copiar(&mut e, &mut w, *t, &mut sumar)?,
            None => sumar(*t),
        }
        faltan = faltan.saturating_sub(*t);
    }
    Ok(())
}

/// El .zip o .7z que va dentro de otro (un solo nivel): el más grande.
pub fn de_dentro(n: &[(String, u64)]) -> Option<Plan> {
    let (i, (nombre, t)) = n.iter().enumerate().filter(|(_, x)| {
        let b = x.0.to_ascii_lowercase();
        b.ends_with(".zip") || b.ends_with(".7z")
    }).max_by_key(|x| x.1 .1)?;
    Some(Plan { archivos: vec![(i, format!("dentro{}", if nombre.to_ascii_lowercase().ends_with(".7z") { ".7z" } else { ".zip" }), *t)], ps3: false })
}

struct Uno(Option<std::fs::File>);
impl Destino for Uno {
    fn crear(&mut self, _: &str, _: u64) -> R<Option<Box<dyn Write>>> {
        Ok(self.0.take().map(|f| Box::new(f) as Box<dyn Write>))
    }
}

/// Lee el índice y decide; si solo trae otro comprimido, lo saca a `temporal` y mira ese.
pub fn preparar(mut f: std::fs::File, es: Es, temporal: &std::path::Path) -> R<Option<(std::fs::File, Es, Plan)>> {
    let n = indice(&mut f, es)?;
    if let Some(p) = plan(&n) {
        return Ok(Some((f, es, p)));
    }
    let Some(d) = de_dentro(&n) else { return Ok(None) };
    let salida = std::fs::File::create(temporal).map_err(mal)?;
    sacar(&mut f, es, &d, &mut Uno(Some(salida)), &mut |_, _| {})?;
    let mut f2 = std::fs::File::open(temporal).map_err(mal)?;
    // Abierto ya se puede borrar: no queda ocupando sitio.
    let _ = std::fs::remove_file(temporal);
    let es2 = mirar(&mut f2, "");
    if !matches!(es2, Es::Zip | Es::SieteZ) {
        return Ok(None);
    }
    let n = indice(&mut f2, es2)?;
    Ok(plan(&n).map(|p| (f2, es2, p)))
}

/// Para «Agregar juego»: ¿este .zip o .7z es un juego de PlayStation?
pub fn es_play(f: &mut std::fs::File) -> bool {
    let es = mirar(f, "");
    let si = matches!(es, Es::Zip | Es::SieteZ) && indice(f, es).is_ok_and(|n| plan(&n).is_some());
    let _ = f.rewind();
    si
}

/* ---------------- la carpeta de juegos (Android) ---------------- */

fn nombre_limpio(n: &str) -> String {
    let n = n.rsplit_once('.').map_or(n, |x| x.0);
    let s = rex_ps1::partidas::limpio(n);
    if ruta_ok(&s) { s } else { "Juego".into() }
}

fn listar(ruta: &str) -> R<Vec<Value>> {
    Ok(orden(json!({ "que": "listar", "para": "juegos", "ruta": ruta }))?.as_array().cloned().unwrap_or_default())
}

struct Carpeta { sub: String }
impl Destino for Carpeta {
    fn crear(&mut self, ruta: &str, faltan: u64) -> R<Option<Box<dyn Write>>> {
        let ruta = format!("{}/{ruta}", self.sub);
        let f = fd(json!({ "que": "crear", "para": "juegos", "ruta": ruta, "bytes": faltan })).map_err(mal)?;
        Ok(Some(Box::new(f)))
    }
}

/// ¿Ya se descomprimió antes? Mismos archivos con el mismo tamaño.
fn ya_esta(sub: &str, p: &Plan) -> R<bool> {
    let mut vistas = std::collections::HashMap::<String, Vec<Value>>::new();
    for (_, ruta, t) in &p.archivos {
        let ruta = format!("{sub}/{ruta}");
        let (dir, n) = ruta.rsplit_once('/').unwrap_or(("", ruta.as_str()));
        if !vistas.contains_key(dir) {
            vistas.insert(dir.to_string(), listar(dir)?);
        }
        if !vistas[dir].iter().any(|x| x["nombre"] == n && x["bytes"].as_u64() == Some(*t)) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Descomprime en una subcarpeta nueva (o reutiliza la igual). Si algo falla, borra solo lo creado.
fn a_la_carpeta(app: &AppHandle, f: &mut std::fs::File, es: Es, p: &Plan, nombre: &str) -> R<Value> {
    let base = nombre_limpio(nombre);
    let hay: Vec<String> = listar("")?.iter().filter_map(|x| x["nombre"].as_str().map(str::to_lowercase)).collect();
    let mut sub = base.clone();
    let mut listo = false;
    for k in 2..50 {
        if !hay.contains(&sub.to_lowercase()) { break }
        if ya_esta(&sub, p)? { listo = true; break }
        sub = format!("{base} ({k})");
    }
    if !listo {
        let mut ultimo = std::time::Instant::now();
        let mut d = Carpeta { sub: sub.clone() };
        let r = sacar(f, es, p, &mut d, &mut |hechos, total| {
            if ultimo.elapsed().as_millis() > 200 {
                ultimo = std::time::Instant::now();
                let _ = app.emit("importar-avance", json!({ "hechos": hechos, "total": total.max(1), "fase": "descomprimiendo" }));
            }
        });
        let _ = app.emit("importar-avance", json!({ "hechos": 1, "total": 1, "fase": "listo" }));
        if let Err(e) = r {
            let _ = orden(json!({ "que": "borrar", "para": "juegos", "ruta": sub }));
            return Err(e);
        }
    }
    if p.ps3 {
        return Ok(json!({ "tipo": "ps3", "carpeta": sub }));
    }
    // El archivo que se abre: el .cue si hay; si no, el más grande.
    let principal = p.archivos.iter().find(|a| a.1.to_ascii_lowercase().ends_with(".cue")).or_else(|| p.archivos.iter().max_by_key(|a| a.2)).ok_or("No hay juego")?;
    let uri = orden(json!({ "que": "uri", "para": "juegos", "ruta": format!("{sub}/{}", principal.1) }))?;
    Ok(json!({ "tipo": "juego", "uri": uri }))
}

/// Puede que la carpeta elegida no exista o solo deje leer (versiones de antes).
fn puede_escribir() -> R<()> {
    if orden(json!({ "que": "escribible", "para": "juegos" }))?.as_bool() == Some(true) { Ok(()) } else { Err("ES_CARPETA".into()) }
}

/// Juegos sueltos abiertos con «Abrir un juego»: su permiso quedó guardado.
pub fn sueltos(app: &AppHandle) -> Vec<Value> {
    app.path().app_data_dir().ok().and_then(|d| std::fs::read(d.join("play_sueltos.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn recordar(app: &AppHandle, uri: &str, nombre: &str, bytes: u64) -> R<()> {
    let mut l = sueltos(app);
    l.retain(|x| x["uri"] != uri);
    l.push(json!({ "nombre": nombre, "uri": uri, "bytes": bytes, "carpeta": "suelto" }));
    // Android deja guardar pocos permisos: se quedan los 60 últimos.
    let sobran = l.len().saturating_sub(60);
    l.drain(..sobran);
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?;
    rex_ps1::partidas::escribir(&d.join("play_sueltos.json"), &serde_json::to_vec(&l).map_err(|e| e.to_string())?)
}

/// {tipo: "juego", uri} · {tipo: "importar"} · {tipo: "apk"} · {tipo: "ps3", carpeta}.
/// «ES_CARPETA» = primero hay que elegir la carpeta de juegos.
#[tauri::command]
pub async fn play_archivo(app: AppHandle, ruta: String) -> R<Value> {
    aparte(move || {
        CANCELAR.store(false, SeqCst);
        let info = if ruta.starts_with("content://") { orden(json!({ "que": "info", "uri": ruta }))? } else { Value::Null };
        let nombre = info["nombre"].as_str().map(String::from).unwrap_or_else(|| ruta.rsplit('/').next().unwrap_or("Juego").to_string());
        let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        let mut f = crate::juegos::abrir_origen(&app, &ruta)?;
        // Algunos proveedores no dejan saltar dentro del archivo: se copia primero.
        if f.seek(std::io::SeekFrom::End(0)).is_err() || f.rewind().is_err() {
            let t = cache.join("play_copia");
            std::io::copy(&mut f, &mut std::fs::File::create(&t).map_err(mal)?).map_err(mal)?;
            f = std::fs::File::open(&t).map_err(mal)?;
            let _ = std::fs::remove_file(&t);
        }
        match mirar(&mut f, &nombre) {
            Es::Disco => {
                let bytes = f.seek(std::io::SeekFrom::End(0)).map_err(mal)?;
                f.rewind().map_err(mal)?;
                if orden(json!({ "que": "fijar", "uri": ruta }))?.as_bool() == Some(true) {
                    recordar(&app, &ruta, &nombre, bytes)?;
                    return Ok(json!({ "tipo": "juego", "uri": ruta }));
                }
                // No deja guardar el permiso: se copia a la carpeta de juegos.
                puede_escribir()?;
                let p = Plan { archivos: vec![(0, nombre.clone(), bytes)], ps3: false };
                copiar_suelto(&app, &mut f, &p, &nombre)
            }
            Es::Cue => Err("Ese .cue no basta: falta su .bin. Pon los dos en tu carpeta de juegos y toca «Buscar juegos».".into()),
            es @ (Es::Zip | Es::SieteZ) => {
                let n = indice(&mut f, es)?;
                let hay = |x: &str| n.iter().any(|e| e.0.eq_ignore_ascii_case(x));
                if hay("AndroidManifest.xml") || (hay("manifest.json") && n.iter().any(|e| e.0.ends_with(".apk"))) || n.iter().any(|e| e.0 == "base.apk") {
                    return Ok(json!({ "tipo": "apk" }));
                }
                match preparar(f, es, &cache.join("play_dentro"))? {
                    Some((mut f, es, p)) => {
                        puede_escribir()?;
                        a_la_carpeta(&app, &mut f, es, &p, &nombre)
                    }
                    None => Ok(json!({ "tipo": "importar" })),
                }
            }
            Es::Rar => Err("Es un .rar y REX no puede abrirlos. Descomprímelo con la app ZArchiver (gratis), comprime la carpeta del juego en .zip o .7z y ábrela.".into()),
            Es::Exe => Ok(json!({ "tipo": "importar" })),
            Es::Otro => Err("No reconozco este juego. REX abre .iso, .cso, .chd, .pbp, .bin, .img, .elf, .zip, .7z, .exe y .apk.".into()),
        }
    })
    .await
}

fn copiar_suelto(app: &AppHandle, f: &mut std::fs::File, p: &Plan, nombre: &str) -> R<Value> {
    let sub = nombre_limpio(nombre);
    let ruta = format!("{sub}/{}", nombre_limpio(nombre) + &nombre.rsplit_once('.').map_or(String::new(), |x| format!(".{}", x.1)));
    let listo = listar(&sub)?.iter().any(|x| ruta.ends_with(x["nombre"].as_str().unwrap_or("/")) && x["bytes"].as_u64() == Some(p.total()));
    if !listo {
        let mut w = fd(json!({ "que": "crear", "para": "juegos", "ruta": ruta, "bytes": p.total() })).map_err(mal)?;
        let mut hechos = 0;
        let r = copiar(f, &mut w, p.total(), &mut |n| {
            hechos += n;
            let _ = app.emit("importar-avance", json!({ "hechos": hechos, "total": p.total().max(1), "fase": "descomprimiendo" }));
        });
        let _ = app.emit("importar-avance", json!({ "hechos": 1, "total": 1, "fase": "listo" }));
        if let Err(e) = r {
            let _ = orden(json!({ "que": "borrar", "para": "juegos", "ruta": ruta }));
            return Err(e);
        }
    }
    Ok(json!({ "tipo": "juego", "uri": orden(json!({ "que": "uri", "para": "juegos", "ruta": ruta }))? }))
}

/// Un «📦» de la carpeta de juegos: se descomprime al lado.
#[tauri::command]
pub async fn play_descomprimir(app: AppHandle, uri: String, nombre: String) -> R<Value> {
    aparte(move || {
        CANCELAR.store(false, SeqCst);
        puede_escribir()?;
        let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        let mut f = fd(json!({ "que": "fd", "uri": uri }))?;
        let es = mirar(&mut f, &nombre);
        let (mut f, es, p) = preparar(f, es, &cache.join("play_dentro"))?.ok_or("Ahí dentro no hay un juego de PlayStation")?;
        a_la_carpeta(&app, &mut f, es, &p, &nombre)
    })
    .await
}

#[tauri::command]
pub fn play_cancelar() {
    CANCELAR.store(true, SeqCst);
}

/// «Borrar el .zip para ahorrar espacio» (solo si la persona lo toca).
#[tauri::command]
pub async fn play_borrar_zip(uri: String) -> R<()> {
    aparte(move || orden(json!({ "que": "borrar_uri", "uri": uri })).map(|_| ())).await
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::path::PathBuf;

    struct Dir { d: PathBuf, libre: u64, hechos: usize }
    impl Destino for Dir {
        fn crear(&mut self, ruta: &str, faltan: u64) -> R<Option<Box<dyn Write>>> {
            if faltan > self.libre { return Err(mal("No space left")) }
            let p = self.d.join(ruta);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            self.hechos += 1;
            Ok(Some(Box::new(std::fs::File::create(p).unwrap())))
        }
    }

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_abrir_{n}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn zip_de(archivos: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (n, d) in archivos {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(d).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    fn abrir(d: &std::path::Path, datos: &[u8], libre: u64) -> R<Option<(Vec<String>, bool)>> {
        std::fs::write(d.join("a"), datos).unwrap();
        let mut f = std::fs::File::open(d.join("a")).unwrap();
        let es = mirar(&mut f, "");
        let Some((mut f, es, p)) = preparar(f, es, &d.join("t"))? else { return Ok(None) };
        let mut o = Dir { d: d.join("sal"), libre, hechos: 0 };
        sacar(&mut f, es, &p, &mut o, &mut |_, _| {})?;
        let mut r: Vec<String> = p.archivos.iter().map(|a| a.1.clone()).collect();
        r.sort();
        for a in &p.archivos { assert_eq!(std::fs::metadata(d.join("sal").join(&a.1)).unwrap().len(), a.2) }
        Ok(Some((r, p.ps3)))
    }

    #[test]
    fn que_saca_de_cada_comprimido() {
        let d = tmp("zip");
        let casos: [(&[(&str, &[u8])], Option<(&[&str], bool)>); 6] = [
            (&[("FIFA/juego.iso", b"1234"), ("FIFA/leeme.txt", b"x")], Some((&["juego.iso"], false))),
            (&[("a/j.cue", b"FILE"), ("a/j (1).bin", b"11"), ("a/j (2).bin", b"22")], Some((&["j (1).bin", "j (2).bin", "j.cue"], false))),
            (&[("X/PS3_GAME/PARAM.SFO", b"p"), ("X/PS3_GAME/USRDIR/EBOOT.BIN", b"e")], Some((&["PS3_GAME/PARAM.SFO", "PS3_GAME/USRDIR/EBOOT.BIN"], true))),
            (&[("J/www/index.html", b"h"), ("J/Game.exe", b"MZ"), ("J/snapshot_blob.bin", b"s")], None),
            (&[("../malo.iso", b"no"), ("bien.iso", b"si")], Some((&["bien.iso"], false))),
            (&[("leeme.txt", b"x")], None),
        ];
        for (dentro, espera) in casos {
            let r = abrir(&d, &zip_de(dentro), u64::MAX).unwrap();
            assert_eq!(r.as_ref().map(|x| (x.0.iter().map(String::as_str).collect::<Vec<_>>(), x.1)), espera.map(|x| (x.0.to_vec(), x.1)), "{:?}", dentro[0].0);
        }
        // Un zip dentro de un zip.
        let dentro = zip_de(&[("j.cso", b"CISO")]);
        assert_eq!(abrir(&d, &zip_de(&[("p/dentro.zip", &dentro)]), u64::MAX).unwrap().unwrap().0, ["j.cso"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn siete_z_sin_espacio_y_cancelar() {
        let d = tmp("7z");
        std::fs::create_dir_all(d.join("o/Juego")).unwrap();
        std::fs::write(d.join("o/Juego/uno.iso"), vec![7u8; 3 << 20]).unwrap();
        std::fs::write(d.join("o/Juego/nota.txt"), b"x").unwrap();
        sevenz_rust2::compress_to_path(d.join("o"), d.join("j.7z")).unwrap();
        let j = std::fs::read(d.join("j.7z")).unwrap();
        assert_eq!(abrir(&d, &j, u64::MAX).unwrap().unwrap().0, ["uno.iso"]);
        assert!(abrir(&d, &j, 100).unwrap_err().contains("espacio"));
        CANCELAR.store(true, SeqCst);
        assert_eq!(copiar(&mut &b"abc"[..], &mut Vec::new(), 9, &mut |_| {}).unwrap_err(), CANCELADO);
        CANCELAR.store(false, SeqCst);
        assert!(copiar(&mut &b"abc"[..], &mut Vec::new(), 2, &mut |_| {}).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn mira_el_contenido() {
        let ver = |d: &[u8], n: &str| mirar(&mut std::io::Cursor::new(d.to_vec()), n);
        assert_eq!(ver(b"PK\x03\x04..", "x.iso"), Es::Zip);
        assert_eq!(ver(b"CISO....", "x"), Es::Disco);
        assert_eq!(ver(b"MZ..", "x.zip"), Es::Exe);
        assert_eq!(ver(b"FILE \"a.bin\" BINARY", "a.cue"), Es::Cue);
        assert_eq!(ver(b"hola", "x.iso"), Es::Otro);
        assert_eq!(ver(&crate::play_disco::pruebas::disco(&[("SYSTEM.CNF", b"BOOT = cdrom:\\A.1")]), "raro"), Es::Disco);
    }
}
