//! «Abrir un juego»: cualquier archivo que la persona tenga. Se mira lo que hay DENTRO: un disco
//! suelto se abre tal cual; un .zip, .7z o .rar con un juego de PlayStation se descomprime en su carpeta
//! de juegos; lo demás sigue por los caminos que REX ya tenía. No pregunta de dónde salió.
//! Todo por trozos (los discos pesan de 1 a 50 GB). Firmado: CAZU
use crate::intercambio::ruta_ok;
use crate::play::{aparte, fd, orden, ruta_de, uri_de, Archivo};
use crate::play_disco as disco;
use serde_json::{json, Value};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use tauri::{AppHandle, Emitter, Manager};

type R<T> = Result<T, String>;
static CANCELAR: AtomicBool = AtomicBool::new(false);
use crate::rar::{CLAVE_MALA, PIDE_CLAVE};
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
    if [&b"CISO"[..], b"IsZ!", b"MComprHD", b"\0PBP", b"\x7fELF"].iter().any(|m| ini.starts_with(m)) { return Es::Disco }
    if ext == "cue" && String::from_utf8_lossy(ini).to_ascii_uppercase().contains("FILE") { return Es::Cue }
    let es = disco::identificar(f).is_ok();
    let _ = f.rewind();
    // Un .bin o .img de CD que REX no sabe leer por dentro (audio, otra consola) igual se prueba.
    if es || (["iso", "bin", "img"].contains(&ext.as_str()) && f.seek(std::io::SeekFrom::End(0)).unwrap_or(0) > 10 << 20) { Es::Disco } else { Es::Otro }
}

/// «juego.7z.001», «.z01», «.part2.rar»: un pedazo de un comprimido partido.
fn es_parte(nombre: &str) -> bool {
    let n = nombre.to_ascii_lowercase();
    let cifras = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit());
    let Some((antes, ext)) = n.rsplit_once('.') else { return false };
    (ext.len() == 3 && cifras(ext))
        || ext.strip_prefix('z').is_some_and(|x| x.len() == 2 && cifras(x))
        || (ext == "rar" && antes.rsplit_once(".part").is_some_and(|x| cifras(x.1)))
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
    let fuerte = |i: usize| ["iso", "cso", "isz", "chd", "pbp", "cue"].contains(&ext(i).as_str());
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

pub fn mal(e: impl std::fmt::Display) -> String {
    let t = e.to_string();
    let l = t.to_ascii_lowercase();
    // La página reconoce estos dos y pide la clave (nunca se guarda ni se registra).
    if t == CLAVE_MALA || l.contains("badpassword") || l.contains("password is incorrect") {
        CLAVE_MALA.into()
    } else if t == PIDE_CLAVE || l.contains("password") || l.contains("encrypt") {
        PIDE_CLAVE.into()
    } else if l.contains("no space") || l.contains("os error 28") {
        "No hay espacio en el teléfono para este juego. Libera espacio y prueba otra vez.".into()
    } else if t == CANCELADO || t.starts_with("Faltan ") {
        t
    } else {
        format!("No pude abrirlo: {t}")
    }
}

/// Un comprimido abierto, con las demás partes si es un .rar partido y la clave que escribió la persona.
pub struct Abierto { f: std::fs::File, partes: Vec<std::fs::File>, clave: Option<String> }
impl From<std::fs::File> for Abierto { fn from(f: std::fs::File) -> Self { Abierto { f, partes: vec![], clave: None } } }
impl Abierto {
    fn con_clave(mut self, clave: Option<String>) -> Self { self.clave = clave.filter(|c| !c.is_empty()); self }
}

fn clave_7z(clave: Option<&str>) -> sevenz_rust2::Password {
    clave.map_or_else(sevenz_rust2::Password::empty, sevenz_rust2::Password::from)
}

fn abrir_rar(a: &mut Abierto) -> R<crate::rar::Rar<'_>> {
    a.f.rewind().map_err(mal)?;
    let mut partes = Vec::new();
    for p in &a.partes {
        let mut p = p.try_clone().map_err(mal)?;
        p.rewind().map_err(mal)?;
        partes.push(p);
    }
    crate::rar::abrir(Box::new(std::io::BufReader::with_capacity(1 << 20, &mut a.f)), partes, ram_libre(), a.clave.as_deref())
}

/// Entradas de un .zip, .7z o .rar: (nombre, tamaño). Solo lee el índice.
pub fn indice(a: &mut Abierto, es: Es) -> R<Vec<(String, u64)>> {
    if es == Es::Rar { return Ok(abrir_rar(a)?.indice()) }
    let clave = a.clave.clone();
    let f = &mut a.f;
    let _ = f.rewind();
    if es == Es::SieteZ {
        let a = sevenz_rust2::ArchiveReader::new(f, clave_7z(clave.as_deref())).map_err(mal)?;
        return Ok(a.archive().files.iter().map(|e| (if e.is_directory() { format!("{}/", e.name()) } else { e.name().to_string() }, e.size())).collect());
    }
    let mut z = zip::ZipArchive::new(f).map_err(mal)?;
    (0..z.len()).map(|i| z.by_index_raw(i).map(|e| (e.name().to_string(), e.size())).map_err(mal)).collect()
}

/* ---------------- sacar ---------------- */

/// Dónde se escribe. None = ese archivo ya estaba, igual. `faltan` = lo que queda por sacar.
pub trait Destino {
    fn crear(&mut self, ruta: &str, faltan: u64, bytes: u64) -> R<Option<Box<dyn Write + Send>>>;
}

const BLOQUE: usize = 2 << 20;

fn llenar(de: &mut dyn Read, b: &mut [u8]) -> R<usize> {
    let mut n = 0;
    while n < b.len() {
        match de.read(&mut b[n..]).map_err(mal)? { 0 => break, k => n += k }
    }
    Ok(n)
}

/// Copia por trozos: avisa, se puede cancelar y no deja pasar más de lo que decía el índice.
/// Se descomprime en este hilo y se escribe en otro, para que ninguno espere al otro.
fn copiar(de: &mut dyn Read, a: &mut (dyn Write + Send), tope: u64, avance: &mut dyn FnMut(u64)) -> R<()> {
    std::thread::scope(|hilos| {
        let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(3);
        let escritor = hilos.spawn(move || {
            for b in rx { a.write_all(&b)? }
            a.flush()
        });
        let mut leer = || {
            let mut van = 0u64;
            loop {
                if CANCELAR.load(SeqCst) { return Err(CANCELADO.to_string()) }
                let mut b = vec![0u8; BLOQUE.min(tope.saturating_sub(van).saturating_add(1).min(BLOQUE as u64) as usize)];
                let n = llenar(de, &mut b)?;
                if n == 0 { return Ok(()) }
                van += n as u64;
                if van > tope { return Err("El comprimido está mal hecho (un archivo pesa más de lo que dice)".into()) }
                b.truncate(n);
                // Si el escritor falló, su error sale abajo.
                if tx.send(b).is_err() { return Ok(()) }
                avance(n as u64);
            }
        };
        let r = leer();
        drop(tx);
        escritor.join().unwrap_or_else(|_| Err(std::io::Error::other("fallo al escribir"))).map_err(mal).and(r)
    })
}

/// Tamaño del diccionario LZMA2 a partir de su byte de propiedades.
fn diccionario(p: u8) -> u64 {
    if p >= 40 { u32::MAX as u64 } else { (2 | (p as u64 & 1)) << (p / 2 + 11) }
}

/// Cada hilo de más cuesta unas decenas de diccionarios de RAM: con diccionario grande, uno solo.
fn hilos(dic: u64, libre: u64, nucleos: usize) -> u32 {
    let tope = if dic >= 32 << 20 || libre < 1536 << 20 { 1 } else if dic >= 16 << 20 || libre < 3 << 30 { 2 } else { 4 };
    tope.min(nucleos.max(1)) as u32
}

/// MemAvailable de Linux; 0 si no se puede saber (se usa un solo hilo).
pub fn ram_libre() -> u64 {
    std::fs::read_to_string("/proc/meminfo").ok()
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("MemAvailable:"))?.split_whitespace().next()?.parse::<u64>().ok())
        .map_or(0, |kb| kb * 1024)
}

pub fn sacar(a: &mut Abierto, es: Es, p: &Plan, d: &mut dyn Destino, avance: &mut dyn FnMut(u64, u64)) -> R<()> {
    let con_clave = a.clave.is_some();
    // Con una clave mala, lo que sale no se entiende: eso no es «archivo dañado».
    sacar_de(a, es, p, d, avance).map_err(|e| if con_clave && e.starts_with("No pude abrirlo:") { CLAVE_MALA.into() } else { e })
}

fn sacar_de(a: &mut Abierto, es: Es, p: &Plan, d: &mut dyn Destino, avance: &mut dyn FnMut(u64, u64)) -> R<()> {
    let total = p.total();
    let mut hechos = 0u64;
    let mut sumar = |n: u64| { hechos += n; avance(hechos, total) };
    let mut faltan = total;
    if es == Es::Rar {
        let mut r = abrir_rar(a)?;
        for (i, ruta, t) in &p.archivos {
            match d.crear(ruta, faltan, *t)? {
                Some(mut w) => r.sacar(*i, &mut w, &mut |n| {
                    if CANCELAR.load(SeqCst) { return Err(std::io::Error::other(CANCELADO)) }
                    sumar(n);
                    Ok(())
                })?,
                None => sumar(*t),
            }
            faltan = faltan.saturating_sub(*t);
        }
        return Ok(());
    }
    let clave = a.clave.clone();
    let _ = a.f.rewind();
    let f = std::io::BufReader::with_capacity(BLOQUE, &mut a.f);
    if es == Es::SieteZ {
        let mut a = sevenz_rust2::ArchiveReader::new(f, clave_7z(clave.as_deref())).map_err(mal)?;
        // Varios núcleos cuando el .7z viene partido en trozos (LZMA2), sin comerse la RAM.
        let dic = a.archive().blocks.iter().flat_map(|b| &b.coders).filter(|c| c.encoder_method_id() == [0x21])
            .filter_map(|c| c.properties().first().map(|p| diccionario(*p))).max().unwrap_or(0);
        a.set_thread_count(hilos(dic, ram_libre(), std::thread::available_parallelism().map_or(2, |n| n.get())));
        let quiero: std::collections::HashMap<String, (String, u64)> = {
            let n = &a.archive().files;
            p.archivos.iter().filter_map(|(i, r, t)| n.get(*i).map(|e| (e.name().to_string(), (r.clone(), *t)))).collect()
        };
        let mut quedan = quiero.len();
        let mut fallo = None;
        use sevenz_rust2::EntryDecision as Sigue;
        // Un bloque sin nada que se quiera se salta entero, sin descomprimirlo.
        let utiles: std::collections::HashSet<usize> = {
            let ar = a.archive();
            ar.files.iter().enumerate().filter(|(_, e)| quiero.contains_key(e.name()))
                .filter_map(|(i, _)| ar.stream_map.file_block_index.get(i).copied().flatten()).collect()
        };
        let de_bloque: std::collections::HashMap<String, usize> = {
            let ar = a.archive();
            ar.files.iter().enumerate().filter_map(|(i, e)| Some((e.name().to_string(), ar.stream_map.file_block_index.get(i).copied().flatten()?))).collect()
        };
        a.for_each_entries_with_decision(|e, r| {
            let res = match quiero.get(e.name()) {
                None if de_bloque.get(e.name()).is_some_and(|b| !utiles.contains(b)) => return Ok(Sigue::SkipBlock),
                // En los 7z «sólidos» hay que leer también lo que no se saca.
                None => copiar(r, &mut std::io::sink(), u64::MAX, &mut |_| {}),
                Some((ruta, t)) => {
                    quedan -= 1;
                    let res = d.crear(ruta, faltan, *t).and_then(|w| match w {
                        Some(mut w) => copiar(r, &mut w, *t, &mut sumar),
                        None => copiar(r, &mut std::io::sink(), *t, &mut sumar),
                    });
                    faltan = faltan.saturating_sub(*t);
                    res
                }
            };
            match res {
                Ok(()) if quedan > 0 => Ok(Sigue::Continue),
                Ok(()) => Ok(Sigue::Stop),
                Err(x) => { fallo = Some(x); Ok(Sigue::Stop) }
            }
        })
        .map_err(mal)?;
        return fallo.map_or(Ok(()), Err);
    }
    let mut z = zip::ZipArchive::new(f).map_err(mal)?;
    for (i, ruta, t) in &p.archivos {
        let mut e = match &clave { Some(c) => z.by_index_decrypt(*i, c.as_bytes()), None => z.by_index(*i) }.map_err(mal)?;
        match d.crear(ruta, faltan, *t)? {
            Some(mut w) => copiar(&mut e, &mut w, *t, &mut sumar)?,
            None => sumar(*t),
        }
        faltan = faltan.saturating_sub(*t);
    }
    Ok(())
}

/// El .zip, .7z o .rar que va dentro de otro (un solo nivel): el más grande.
pub fn de_dentro(n: &[(String, u64)]) -> Option<Plan> {
    let (i, (_, t)) = n.iter().enumerate().filter(|(_, x)| {
        let b = x.0.to_ascii_lowercase();
        b.ends_with(".zip") || b.ends_with(".7z") || (b.ends_with(".rar") && !es_parte(&b))
    }).max_by_key(|x| x.1 .1)?;
    Some(Plan { archivos: vec![(i, "dentro".into(), *t)], ps3: false })
}

struct Uno(Option<std::fs::File>);
impl Destino for Uno {
    fn crear(&mut self, _: &str, _: u64, _: u64) -> R<Option<Box<dyn Write + Send>>> {
        Ok(self.0.take().map(|f| Box::new(f) as Box<dyn Write + Send>))
    }
}

/// Lee el índice y decide; si solo trae otro comprimido, lo saca a `temporal` y mira ese.
pub fn preparar(mut f: Abierto, es: Es, temporal: &std::path::Path) -> R<Option<(Abierto, Es, Plan)>> {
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
    if !matches!(es2, Es::Zip | Es::SieteZ | Es::Rar) {
        return Ok(None);
    }
    let mut f2 = Abierto::from(f2).con_clave(f.clave);
    let n = indice(&mut f2, es2)?;
    Ok(plan(&n).map(|p| (f2, es2, p)))
}

/// Para «Agregar juego»: ¿este .zip, .7z o .rar es un juego de PlayStation?
pub fn es_play(f: &mut std::fs::File, clave: Option<&str>) -> bool {
    let si = f.try_clone().is_ok_and(|c| match trae_play(c, vec![], clave) { Ok(x) => x, Err(e) => e == crate::rar::FALTAN });
    let _ = f.rewind();
    si
}

/// Para la lista: un .rar al que le faltan partes, o con los nombres bajo clave, también sale; al tocarlo se dice qué hacer.
pub fn es_play_partido(f: std::fs::File, partes: Vec<std::fs::File>) -> bool {
    trae_play(f, partes, None).unwrap_or_else(|e| e == crate::rar::FALTAN || e == PIDE_CLAVE)
}

fn trae_play(mut f: std::fs::File, partes: Vec<std::fs::File>, clave: Option<&str>) -> R<bool> {
    let es = mirar(&mut f, "");
    if !matches!(es, Es::Zip | Es::SieteZ | Es::Rar) { return Ok(false) }
    let mut a = Abierto { f, partes, clave: None }.con_clave(clave.map(String::from));
    Ok(plan(&indice(&mut a, es)?).is_some())
}

/// Con las demás partes, si están en la carpeta de juegos. `cual` elige el archivo tocado.
fn con_partes(f: std::fs::File, cual: impl Fn(&str, &str) -> bool) -> R<Abierto> {
    let uris = crate::play::juntos(cual);
    if uris.len() < 2 { return Ok(f.into()) }
    let mut fs = uris.iter().map(|u| crate::play::abrir_uri(u)).collect::<R<Vec<_>>>()?;
    Ok(Abierto { f: fs.remove(0), partes: fs, clave: None })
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
    fn crear(&mut self, ruta: &str, faltan: u64, _: u64) -> R<Option<Box<dyn Write + Send>>> {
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

/* ---------------- la carpeta propia de REX ---------------- */

/// (…/Android/data/<app>/files/juegos, bytes libres).
fn propia() -> R<(PathBuf, u64)> {
    let v = orden(json!({ "que": "propia" }))?;
    let base: PathBuf = v["ruta"].as_str().ok_or("No encuentro la carpeta de REX")?.into();
    // Solo la primera vez desde que abrió REX: aún no hay ninguna descompresión en marcha.
    static LIMPIO: std::sync::Once = std::sync::Once::new();
    LIMPIO.call_once(|| limpiar_parciales(&base));
    Ok((base, v["libre"].as_u64().unwrap_or(u64::MAX)))
}

fn limpiar_parciales(base: &Path) {
    for e in std::fs::read_dir(base).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().ends_with(PARCIAL) { let _ = std::fs::remove_dir_all(e.path()); }
    }
}

/// Los archivos que REX tiene guardados, para la lista.
pub fn propios() -> Vec<Archivo> {
    let mut r = Vec::new();
    if let Ok((base, _)) = propia() { recorrer(&base, 0, &mut r) }
    r
}

fn recorrer(d: &Path, nivel: u8, r: &mut Vec<Archivo>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let (p, nombre) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if p.is_dir() {
            if nivel < 4 && !nombre.ends_with(PARCIAL) && !nombre.eq_ignore_ascii_case("PS3_GAME") { recorrer(&p, nivel + 1, r) }
        } else {
            r.push(Archivo::nuevo(nombre, uri_de(&p), e.metadata().map_or(0, |m| m.len()), d.to_string_lossy().into_owned()));
        }
    }
}

const PARCIAL: &str = ".parcial";

struct Propia { dir: PathBuf }
impl Destino for Propia {
    fn crear(&mut self, ruta: &str, _: u64, bytes: u64) -> R<Option<Box<dyn Write + Send>>> {
        let p = self.dir.join(ruta);
        std::fs::create_dir_all(p.parent().unwrap_or(&self.dir)).map_err(mal)?;
        let f = std::fs::File::create(p).map_err(mal)?;
        let _ = f.set_len(bytes);
        Ok(Some(Box::new(f)))
    }
}

/// Con 100 MB de margen: «Faltan 1,3 GB…», o None si cabe.
fn falta_espacio(libre: u64, pide: u64) -> Option<String> {
    let falta = pide.saturating_add(100 << 20).checked_sub(libre).filter(|f| *f > 0)?;
    let cuanto = if falta >= 1 << 30 { format!("{:.1} GB", falta as f64 / (1u64 << 30) as f64).replace('.', ",") } else { format!("{} MB", (falta >> 20) + 1) };
    Some(format!("Faltan {cuanto} libres para este juego. Libera espacio y prueba otra vez."))
}

/// Saca a una carpeta nueva de `base` (o reutiliza la igual). Se arma en «.parcial» y solo al
/// terminar toma su nombre: si algo falla no queda un juego a medias.
fn en_propia(base: &Path, libre: u64, nombre: &str, p: &Plan, sacar: impl FnOnce(&mut dyn Destino) -> R<()>) -> R<PathBuf> {
    let limpio = nombre_limpio(nombre);
    let mut dir = base.join(&limpio);
    for k in 2..50 {
        if !dir.exists() { break }
        if p.archivos.iter().all(|(_, r, t)| std::fs::metadata(dir.join(r)).is_ok_and(|m| m.len() == *t)) { return Ok(dir) }
        dir = base.join(format!("{limpio} ({k})"));
    }
    if let Some(e) = falta_espacio(libre, p.total()) { return Err(e) }
    let mut parcial = dir.clone().into_os_string();
    parcial.push(PARCIAL);
    let parcial = PathBuf::from(parcial);
    let _ = std::fs::remove_dir_all(&parcial);
    let r = std::fs::create_dir_all(&parcial).map_err(mal)
        .and_then(|_| sacar(&mut Propia { dir: parcial.clone() }))
        .and_then(|_| std::fs::rename(&parcial, &dir).map_err(mal));
    if r.is_err() { let _ = std::fs::remove_dir_all(&parcial); }
    r.map(|_| dir)
}

fn avisar<'a>(app: &'a AppHandle, nombre: &'a str) -> impl FnMut(u64, u64) + 'a {
    let mut ultimo = std::time::Instant::now();
    move |hechos, total| {
        if ultimo.elapsed().as_millis() > 200 {
            ultimo = std::time::Instant::now();
            let _ = app.emit("importar-avance", json!({ "hechos": hechos, "total": total.max(1), "fase": "descomprimiendo", "nombre": nombre }));
        }
    }
}

fn listo(app: &AppHandle) {
    let _ = app.emit("importar-avance", json!({ "hechos": 1, "total": 1, "fase": "listo" }));
}

/// {tipo: "juego", uri, juego}: con lo que la ficha necesita, sin volver a mirar toda la carpeta.
fn juego(archivos: Vec<Archivo>, uri: String) -> Value {
    let juego = crate::play::juegos_de(&archivos).into_iter().find(|j| j.tiene(&uri));
    json!({ "tipo": "juego", "uri": uri, "juego": juego })
}

/// El .cue si hay; si no, el EBOOT.PBP; si no, el más grande de los que se pueden abrir.
fn principal(p: &Plan) -> Option<&str> {
    let bajo = |a: &(usize, String, u64)| a.1.to_ascii_lowercase();
    let se_abre = |a: &&(usize, String, u64)| ["iso", "cso", "isz", "chd", "pbp", "bin", "img", "elf"].iter().any(|e| bajo(a).rsplit('.').next() == Some(*e));
    p.archivos.iter().find(|a| bajo(a).ends_with(".cue"))
        .or_else(|| p.archivos.iter().find(|a| bajo(a).rsplit('/').next() == Some("eboot.pbp")))
        .or_else(|| p.archivos.iter().filter(se_abre).max_by_key(|a| a.2))
        .map(|a| a.1.as_str())
}

/// Comprimido ya revisado → a la carpeta de REX. Un juego de PS3 va a la carpeta elegida.
fn instalar(app: &AppHandle, f: &mut Abierto, es: Es, p: &Plan, nombre: &str) -> R<Value> {
    let titulo = nombre_limpio(nombre);
    if p.ps3 {
        puede_escribir()?;
        return a_la_carpeta(app, f, es, p, nombre);
    }
    let (base, libre) = propia()?;
    let r = en_propia(&base, libre, nombre, p, |d| sacar(f, es, p, d, &mut avisar(app, &titulo)));
    listo(app);
    let dir = r?;
    let principal = principal(p).ok_or("No hay juego")?;
    let mut suyos = Vec::new();
    recorrer(&dir, 0, &mut suyos);
    Ok(juego(suyos, uri_de(&dir.join(principal))))
}

/// Un disco suelto cuyo permiso Android no deja guardar: se copia a la carpeta de REX.
fn copiar_suelto(app: &AppHandle, f: &mut std::fs::File, nombre: &str, bytes: u64) -> R<Value> {
    let titulo = nombre_limpio(nombre);
    let archivo = titulo.clone() + &nombre.rsplit_once('.').map_or(String::new(), |x| format!(".{}", x.1));
    let p = Plan { archivos: vec![(0, archivo.clone(), bytes)], ps3: false };
    let (base, libre) = propia()?;
    let mut avisa = avisar(app, &titulo);
    let r = en_propia(&base, libre, nombre, &p, |d| {
        let mut hechos = 0;
        let Some(mut w) = d.crear(&archivo, bytes, bytes)? else { return Ok(()) };
        copiar(f, &mut w, bytes, &mut |n| { hechos += n; avisa(hechos, bytes) })
    });
    listo(app);
    let ruta = r?.join(&archivo);
    let uri = uri_de(&ruta);
    Ok(juego(vec![Archivo::nuevo(archivo, uri.clone(), bytes, String::new())], uri))
}

/// «Borrar juego»: solo lo que está en la carpeta de REX. El .zip original no se toca.
#[tauri::command]
pub async fn play_borrar_juego(uri: String) -> R<()> {
    aparte(move || {
        let (base, _) = propia()?;
        let ruta = ruta_de(&uri).ok_or("Ese juego no está en la carpeta de REX")?;
        let arriba = carpeta_de(&base, &ruta)?;
        let mut todos = Vec::new();
        recorrer(&arriba, 0, &mut todos);
        borrar_en(&base, &ruta, &crate::play::juegos_de(&todos).iter().map(|j| j.rutas()).collect::<Vec<_>>())
    })
    .await
}

/// La carpeta (o el archivo suelto) de primer nivel donde está `ruta`, sin salirse de `base`.
fn carpeta_de(base: &Path, ruta: &Path) -> R<PathBuf> {
    let resto = ruta.strip_prefix(base).map_err(|_| "Ese juego no está en la carpeta de REX")?;
    match resto.components().next() {
        Some(std::path::Component::Normal(x)) if resto.components().all(|c| matches!(c, std::path::Component::Normal(_))) => Ok(base.join(x)),
        _ => Err("Ruta no válida".into()),
    }
}

/// `juegos` = los archivos de cada juego que hay en esa carpeta. Si vienen varios, solo se borra
/// el de `ruta` (un homebrew, con su subcarpeta); si era el único, la carpeta entera.
fn borrar_en(base: &Path, ruta: &Path, juegos: &[Vec<PathBuf>]) -> R<()> {
    let arriba = carpeta_de(base, ruta)?;
    let eboot = |p: &Path| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("EBOOT.PBP"));
    let mio = juegos.iter().find(|j| j.iter().any(|p| p == ruta));
    let solo = !juegos.iter().any(|j| !j.iter().any(|p| p == ruta));
    if !solo {
        match ruta.parent() {
            Some(d) if eboot(ruta) && d != arriba && d.starts_with(&arriba) => std::fs::remove_dir_all(d).map_err(mal)?,
            _ => for p in mio.ok_or("No encuentro ese juego")? {
                if p.starts_with(&arriba) { std::fs::remove_file(p).map_err(mal)? }
            },
        }
        return Ok(());
    }
    if arriba.is_dir() { std::fs::remove_dir_all(arriba) } else { std::fs::remove_file(arriba) }.map_err(mal)
}

/// Descomprime en una subcarpeta nueva (o reutiliza la igual). Si algo falla, borra solo lo creado.
fn a_la_carpeta(app: &AppHandle, f: &mut Abierto, es: Es, p: &Plan, nombre: &str) -> R<Value> {
    let base = nombre_limpio(nombre);
    let hay: Vec<String> = listar("")?.iter().filter_map(|x| x["nombre"].as_str().map(str::to_lowercase)).collect();
    let mut sub = base.clone();
    let mut hecho = false;
    for k in 2..50 {
        if !hay.contains(&sub.to_lowercase()) { break }
        if ya_esta(&sub, p)? { hecho = true; break }
        sub = format!("{base} ({k})");
    }
    if !hecho {
        let mut d = Carpeta { sub: sub.clone() };
        let r = sacar(f, es, p, &mut d, &mut avisar(app, &base));
        listo(app);
        if let Err(e) = r {
            let _ = orden(json!({ "que": "borrar", "para": "juegos", "ruta": sub }));
            return Err(e);
        }
    }
    Ok(json!({ "tipo": "ps3", "carpeta": sub }))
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

/* ---------------- «Abrir con REX» ---------------- */
/// Lo que mandó otra app, hasta que la página lo pida (puede llegar antes de que exista).
static ABRIR_CON: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// La primera dirección `content://` que no sea de REX.
fn de_fuera<'a>(urls: impl IntoIterator<Item = &'a str>) -> Option<String> {
    urls.into_iter().find(|u| u.strip_prefix("content://").is_some_and(|r| !r.starts_with("com.cazu.rex.movil"))).map(String::from)
}

#[cfg(target_os = "android")]
pub fn recibir(app: &AppHandle, urls: &[tauri::Url]) {
    let Some(u) = de_fuera(urls.iter().map(|u| u.as_str())) else { return };
    *ABRIR_CON.lock().unwrap() = Some(u);
    let _ = tauri::Emitter::emit(app, "abrir-con", ());
}

/// {uri, nombre, bytes} de lo que mandó otra app, una sola vez; null si no hay nada.
#[tauri::command]
pub async fn abrir_con() -> R<Value> {
    aparte(move || {
        let Some(uri) = ABRIR_CON.lock().unwrap().take() else { return Ok(Value::Null) };
        let info = orden(json!({ "que": "info", "uri": uri })).unwrap_or(Value::Null);
        Ok(json!({ "uri": uri, "nombre": info["nombre"], "bytes": info["bytes"] }))
    })
    .await
}

/// {tipo: "juego", uri} · {tipo: "importar"} · {tipo: "apk"} · {tipo: "ps3", carpeta}.
/// «ES_CARPETA» = primero hay que elegir la carpeta de juegos.
#[tauri::command]
pub async fn play_archivo(app: AppHandle, ruta: String, clave: Option<String>) -> R<Value> {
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
        let es_rar = crate::rar::parte(&nombre).is_some();
        if es_parte(&nombre) && !es_rar {
            return Err("Es una parte de un comprimido partido. Junta todas y descomprímelo con ZArchiver (gratis); luego abre el juego aquí.".into());
        }
        match mirar(&mut f, &nombre) {
            Es::Disco => {
                let bytes = f.seek(std::io::SeekFrom::End(0)).map_err(mal)?;
                f.rewind().map_err(mal)?;
                if orden(json!({ "que": "fijar", "uri": ruta }))?.as_bool() == Some(true) {
                    recordar(&app, &ruta, &nombre, bytes)?;
                    return Ok(juego(vec![Archivo::nuevo(nombre.clone(), ruta.clone(), bytes, "suelto".into())], ruta.clone()));
                }
                copiar_suelto(&app, &mut f, &nombre, bytes).map(|mut r| { r["entero"] = true.into(); r })
            }
            Es::Cue => Err("Ese .cue no basta: falta su .bin. Pon los dos en tu carpeta de juegos y toca «Buscar juegos».".into()),
            es @ (Es::Zip | Es::SieteZ | Es::Rar) => {
                let mut f = Abierto::from(f).con_clave(clave.clone());
                let mut n = indice(&mut f, es);
                if es == Es::Rar && (es_parte(&nombre) || n.as_ref().is_err_and(|e| e == crate::rar::FALTAN)) {
                    f = con_partes(f.f, |_, x| x == nombre)?.con_clave(clave.clone());
                    n = indice(&mut f, es);
                }
                let n = n?;
                let nombre = crate::rar::sin_parte(&nombre);
                let hay = |x: &str| n.iter().any(|e| e.0.eq_ignore_ascii_case(x));
                if hay("AndroidManifest.xml") || (hay("manifest.json") && n.iter().any(|e| e.0.ends_with(".apk"))) || n.iter().any(|e| e.0 == "base.apk") {
                    return Ok(json!({ "tipo": "apk" }));
                }
                match preparar(f, es, &cache.join("play_dentro"))? {
                    Some((mut f, es, p)) => {
                        // Entero = se sacó todo lo que traía: solo así la página dice que ya se puede borrar.
                        let entero = plan(&n).is_some_and(|p| p.archivos.len() == n.iter().filter(|e| !e.0.ends_with('/')).count());
                        instalar(&app, &mut f, es, &p, &nombre).map(|mut r| { r["entero"] = entero.into(); r })
                    }
                    None => Ok(json!({ "tipo": "importar" })),
                }
            }
            Es::Exe => Ok(json!({ "tipo": "importar" })),
            Es::Otro => Err("No reconozco este juego. REX abre .iso, .cso, .chd, .pbp, .bin, .img, .elf, .zip, .7z, .rar, .exe y .apk.".into()),
        }
    })
    .await
}

/// Un «📦» de la carpeta de juegos: se descomprime al lado.
#[tauri::command]
pub async fn play_descomprimir(app: AppHandle, uri: String, nombre: String, clave: Option<String>) -> R<Value> {
    aparte(move || {
        CANCELAR.store(false, SeqCst);
        let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        let mut f = fd(json!({ "que": "fd", "uri": uri }))?;
        let es = mirar(&mut f, &nombre);
        let f = if es == Es::Rar { con_partes(f, |u, _| u == uri)? } else { f.into() }.con_clave(clave);
        let nombre = crate::rar::sin_parte(&nombre);
        let (mut f, es, p) = preparar(f, es, &cache.join("play_dentro"))?.ok_or("Ahí dentro no hay un juego de PlayStation")?;
        instalar(&app, &mut f, es, &p, &nombre)
    })
    .await
}

#[tauri::command]
pub fn play_cancelar() {
    CANCELAR.store(true, SeqCst);
}

/// «Borrar el comprimido para ahorrar espacio» (solo si la persona lo toca). Un .rar partido se va entero.
#[tauri::command]
pub async fn play_borrar_zip(uri: String) -> R<()> {
    aparte(move || {
        let mut todos = crate::play::juntos(|u, _| u == uri);
        if todos.is_empty() { todos.push(uri) }
        todos.iter().try_for_each(|u| orden(json!({ "que": "borrar_uri", "uri": u })).map(|_| ()))
    })
    .await
}

/// «Borrar juego» de la carpeta de la persona o abierto suelto: todos sus archivos (.cue y .bin, discos…).
/// Si Android no deja, el error empieza por `ES_PERMISO` y la página ofrece quitarlo de la lista.
#[tauri::command]
pub async fn play_borrar_archivos(app: AppHandle, uris: Vec<String>) -> R<()> {
    aparte(move || {
        if uris.is_empty() || uris.iter().any(|u| !u.starts_with("content://")) {
            return Err("Ese juego no está en tus carpetas".into());
        }
        for u in &uris {
            match orden(json!({ "que": "borrar_uri", "uri": u })) {
                Ok(v) if v.as_bool() == Some(false) => return Err("ES_PERMISO".into()),
                Ok(_) => {}
                // Ya no estaba: queda borrado igual.
                Err(e) if e.contains("FileNotFound") => {}
                Err(e) if ["SecurityException", "Permission Denial", "UnsupportedOperation"].iter().any(|x| e.contains(x)) => return Err(format!("ES_PERMISO {e}")),
                Err(e) => return Err(e),
            }
        }
        let mut l = sueltos(&app);
        let antes = l.len();
        l.retain(|x| !uris.iter().any(|u| x["uri"] == u.as_str()));
        if l.len() < antes {
            let d = app.path().app_data_dir().map_err(|e| e.to_string())?;
            rex_ps1::partidas::escribir(&d.join("play_sueltos.json"), &serde_json::to_vec(&l).map_err(|e| e.to_string())?)?;
        }
        Ok(())
    })
    .await
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn con_clave() {
        use zip::unstable::write::FileOptionsExt;
        let d = tmp("clave");
        let datos: &[u8] = &[7u8; 5000];
        let zip_con = |o: zip::write::SimpleFileOptions| {
            let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
            z.start_file("juego.iso", o).unwrap();
            z.write_all(datos).unwrap();
            z.finish().unwrap().into_inner()
        };
        let base = zip::write::SimpleFileOptions::default;
        let siete = |nombres_cifrados: bool| {
            use sevenz_rust2::{encoder_options::AesEncoderOptions, ArchiveEntry, ArchiveWriter, EncoderMethod, Password};
            let mut z = ArchiveWriter::new(std::io::Cursor::new(Vec::new())).unwrap();
            z.set_content_methods(vec![AesEncoderOptions::new(Password::from("mi clave")).into(), EncoderMethod::LZMA2.into()]);
            z.set_encrypt_header(nombres_cifrados);
            z.push_archive_entry(ArchiveEntry::new_file("juego.iso"), Some(datos)).unwrap();
            z.finish().unwrap().into_inner()
        };
        let casos = [
            ("zipcrypto", zip_con(base().with_deprecated_encryption(b"mi clave")), false),
            ("aes", zip_con(base().with_aes_encryption(zip::AesMode::Aes256, "mi clave")), false),
            ("7z", siete(false), false),
            ("7z nombres", siete(true), true),
        ];
        for (nombre, bytes, sin_nombres) in casos {
            std::fs::write(d.join("a"), bytes).unwrap();
            let probar = |clave: Option<&str>| -> R<()> {
                let mut f = std::fs::File::open(d.join("a")).unwrap();
                let es = mirar(&mut f, "");
                let a = Abierto::from(f).con_clave(clave.map(String::from));
                let (mut a, es, p) = preparar(a, es, &d.join("t"))?.ok_or("sin juego")?;
                sacar(&mut a, es, &p, &mut Dir { d: d.join("sal"), libre: u64::MAX, hechos: 0 }, &mut |_, _| {})?;
                assert_eq!(std::fs::read(d.join("sal/juego.iso")).unwrap(), datos);
                Ok(())
            };
            assert_eq!(probar(None).unwrap_err(), PIDE_CLAVE, "{nombre}");
            assert_eq!(probar(Some("otra")).unwrap_err(), CLAVE_MALA, "{nombre}");
            probar(Some("mi clave")).unwrap_or_else(|e| panic!("{nombre}: {e}"));
            // En la lista sale aunque no se puedan leer los nombres; «Agregar juego» no lo da por hecho.
            let mut f = std::fs::File::open(d.join("a")).unwrap();
            assert!(es_play_partido(f.try_clone().unwrap(), vec![]), "{nombre}");
            assert_eq!(es_play(&mut f, None), !sin_nombres, "{nombre}");
            assert!(es_play(&mut f, Some("mi clave")), "{nombre}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn solo_lo_de_otra_app() {
        assert_eq!(de_fuera(["file:///x", "content://com.cazu.rex.movil.fileprovider/a", "content://descargas/1"]).as_deref(), Some("content://descargas/1"));
        assert_eq!(de_fuera(["https://x"]), None);
    }

    struct Dir { d: PathBuf, libre: u64, hechos: usize }
    impl Destino for Dir {
        fn crear(&mut self, ruta: &str, faltan: u64, _: u64) -> R<Option<Box<dyn Write + Send>>> {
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
        let Some((mut f, es, p)) = preparar(f.into(), es, &d.join("t"))? else { return Ok(None) };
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

    /// Un .rar 4 sin comprimir (los comprimidos de verdad se prueban en rar.rs).
    fn rar_de(archivos: &[(&str, &[u8])]) -> Vec<u8> {
        let crc = |b: &[u8]| { let mut c = flate2::Crc::new(); c.update(b); c.sum() };
        let bloque = |b: Vec<u8>| [&(crc(&b) as u16).to_le_bytes()[..], &b].concat();
        let mut r = b"Rar!\x1a\x07\0".to_vec();
        r.extend(bloque([&[0x73u8, 0, 0, 13, 0][..], &[0; 6]].concat()));
        for (n, d) in archivos {
            let t = (d.len() as u32).to_le_bytes();
            r.extend(bloque([&[0x74u8, 0, 0x80][..], &(32 + n.len() as u16).to_le_bytes(), &t, &t, &[2], &crc(d).to_le_bytes(), &[0, 0, 0x21, 0x50, 20, 0x30], &(n.len() as u16).to_le_bytes(), &[0x20, 0, 0, 0], n.as_bytes()].concat()));
            r.extend_from_slice(d);
        }
        r.extend(bloque(vec![0x7b, 0, 0x40, 7, 0]));
        r
    }

    #[test]
    fn rar_igual_que_zip() {
        let d = tmp("rar");
        let iso = vec![7u8; 3 << 20];
        let r = rar_de(&[("Juego/uno.iso", &iso), ("Juego/nota.txt", b"x"), ("../malo.iso", b"no")]);
        assert_eq!(abrir(&d, &r, u64::MAX).unwrap().unwrap().0, ["uno.iso"]);
        assert!(std::fs::read(d.join("sal/uno.iso")).unwrap() == iso);
        assert!(abrir(&d, &r, 100).unwrap_err().contains("espacio"));
        // Uno dentro de otro, y uno que no es de PlayStation.
        assert_eq!(abrir(&d, &zip_de(&[("p/x.rar", &r)]), u64::MAX).unwrap().unwrap().0, ["uno.iso"]);
        assert_eq!(abrir(&d, &rar_de(&[("leeme.txt", b"x")]), u64::MAX).unwrap(), None);
        // Descarga cortada.
        assert!(abrir(&d, &r[..2 << 20], u64::MAX).unwrap_err().contains("dañado"));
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
    fn carpeta_propia_entera_o_nada_y_borrar() {
        let d = tmp("propia");
        let p = Plan { archivos: vec![(0, "j.iso".into(), 3)], ps3: false };
        let poner = |o: &mut dyn Destino| { o.crear("j.iso", 3, 3)?.unwrap().write_all(b"abc").map_err(mal) };
        assert!(en_propia(&d, u64::MAX, "FIFA.zip", &p, |_| Err(CANCELADO.into())).is_err());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
        let dir = en_propia(&d, u64::MAX, "FIFA.zip", &p, poner).unwrap();
        // La segunda vez no se vuelve a sacar.
        assert_eq!(en_propia(&d, 0, "FIFA.zip", &p, |_| panic!()).unwrap(), dir);
        assert!(en_propia(&d, 0, "otro.zip", &p, poner).unwrap_err().contains("Faltan 101 MB"));
        assert_eq!(falta_espacio(1 << 30, 100), None);
        assert!(falta_espacio(0, 2 << 30).unwrap().starts_with("Faltan 2,1 GB"));
        assert!(borrar_en(&d, &d, &[]).is_err());
        assert!(borrar_en(&d, &d.join("../x"), &[]).is_err());
        // Dos juegos del mismo .zip: borrar uno deja el otro.
        std::fs::write(dir.join("otro.iso"), b"x").unwrap();
        borrar_en(&d, &dir.join("otro.iso"), &[vec![dir.join("j.iso")], vec![dir.join("otro.iso")]]).unwrap();
        assert!(dir.join("j.iso").exists() && !dir.join("otro.iso").exists());
        borrar_en(&d, &dir.join("j.iso"), &[vec![dir.join("j.iso")]]).unwrap();
        assert!(!dir.exists() && d.exists());
        let raro = d.join("FIFA #1 100% ?.iso");
        assert_eq!(ruta_de(&uri_de(&raro)), Some(raro));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Velocidad: `cargo test --release --lib velocidad -- --ignored --nocapture` con REX_BENCH=<carpeta con z.zip y s.7z>.
    #[test]
    #[ignore]
    fn velocidad() {
        let d = PathBuf::from(std::env::var("REX_BENCH").unwrap());
        for n in ["z.zip", "s.7z"] {
            let mut f = std::fs::File::open(d.join(n)).unwrap();
            let es = mirar(&mut f, n);
            let mut f = Abierto::from(f);
            let p = plan(&indice(&mut f, es).unwrap()).unwrap();
            let t = std::time::Instant::now();
            let dir = en_propia(&d.join("sal"), u64::MAX, n, &p, |o| sacar(&mut f, es, &p, o, &mut |_, _| {})).unwrap();
            println!("{n}: {:.0} MB/s", p.total() as f64 / 1e6 / t.elapsed().as_secs_f64());
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn hilos_principal_partes_y_restos() {
        // 2: con diccionario grande o poca RAM, un solo hilo.
        assert_eq!((diccionario(24), diccionario(28)), (16 << 20, 64 << 20));
        assert_eq!(hilos(64 << 20, 8 << 30, 8), 1);
        assert_eq!(hilos(16 << 20, 8 << 30, 8), 2);
        assert_eq!(hilos(4 << 20, 8 << 30, 8), 4);
        assert_eq!(hilos(4 << 20, 1 << 30, 8), 1);
        // 9: un homebrew con un archivo más pesado que su EBOOT.PBP.
        let p = Plan { archivos: vec![(0, "datos.pak".into(), 900), (1, "EBOOT.PBP".into(), 5)], ps3: false };
        assert_eq!(principal(&p), Some("EBOOT.PBP"));
        assert!(es_parte("juego.7z.001") && es_parte("juego.z01") && es_parte("juego.part1.rar") && !es_parte("juego.7z"));
        let d = tmp("restos");
        std::fs::create_dir_all(d.join("a.parcial")).unwrap();
        std::fs::create_dir_all(d.join("b")).unwrap();
        limpiar_parciales(&d);
        assert!(!d.join("a.parcial").exists() && d.join("b").exists());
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
