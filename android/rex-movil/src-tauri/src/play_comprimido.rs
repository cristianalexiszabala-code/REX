//! Comprimidos con juegos dentro (.zip, .7z y .rar, con clave o sin ella): qué traen y sacarlos por trozos (los discos
//! pesan de 1 a 50 GB). Lo usan la app del celular (play_abrir.rs) y la del PC (con #[path], emu_abrir.rs). Firmado: CAZU
use crate::intercambio::ruta_ok;
use crate::play_disco as disco;
use crate::rar::{CLAVE_MALA, PIDE_CLAVE};
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};

pub(crate) type R<T> = Result<T, String>;
pub(crate) static CANCELAR: AtomicBool = AtomicBool::new(false);
pub(crate) const CANCELADO: &str = "Cancelado";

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
pub(crate) fn es_parte(nombre: &str) -> bool {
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
        "No hay espacio para este juego. Libera espacio y prueba otra vez.".into()
    } else if t == CANCELADO || t.starts_with("Faltan ") {
        t
    } else {
        format!("No pude abrirlo: {t}")
    }
}

/// Un comprimido abierto, con las demás partes si es un .rar partido y la clave que escribió la persona.
pub struct Abierto { pub f: std::fs::File, pub partes: Vec<std::fs::File>, pub clave: Option<String> }
impl From<std::fs::File> for Abierto { fn from(f: std::fs::File) -> Self { Abierto { f, partes: vec![], clave: None } } }
impl Abierto {
    pub fn con_clave(mut self, clave: Option<String>) -> Self { self.clave = clave.filter(|c| !c.is_empty()); self }
}

pub(crate) fn clave_7z(clave: Option<&str>) -> sevenz_rust2::Password {
    clave.map_or_else(sevenz_rust2::Password::empty, sevenz_rust2::Password::from)
}

pub(crate) fn abrir_rar(a: &mut Abierto) -> R<crate::rar::Rar<'_>> {
    a.f.rewind().map_err(mal)?;
    let mut partes = Vec::new();
    for p in &a.partes {
        let mut p = p.try_clone().map_err(mal)?;
        p.rewind().map_err(mal)?;
        partes.push(p);
    }
    crate::rar::abrir(Box::new(std::io::BufReader::with_capacity(1 << 20, &mut a.f)), partes, ram_libre(), a.clave.as_deref())
}

/// Los .zip hechos en Windows japonés o chino guardan los nombres en Shift-JIS o GBK sin decirlo.
/// None = no es ninguno: vale lo que diga el lector de zip (CP437).
pub(crate) fn nombre_zip(crudo: &[u8]) -> Option<String> {
    if let Ok(t) = std::str::from_utf8(crudo) { return Some(t.into()) }
    [encoding_rs::SHIFT_JIS, encoding_rs::GBK].iter().find_map(|c| {
        let (t, _, malo) = c.decode(crudo);
        (!malo).then(|| t.into_owned())
    })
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
    (0..z.len()).map(|i| z.by_index_raw(i).map(|e| (nombre_zip(e.name_raw()).unwrap_or_else(|| e.name().into()), e.size())).map_err(mal)).collect()
}

/* ---------------- sacar ---------------- */

/// Dónde se escribe. None = ese archivo ya estaba, igual. `faltan` = lo que queda por sacar.
pub trait Destino {
    fn crear(&mut self, ruta: &str, faltan: u64, bytes: u64) -> R<Option<Box<dyn Write + Send>>>;
}

pub(crate) const BLOQUE: usize = 2 << 20;

pub(crate) fn llenar(de: &mut dyn Read, b: &mut [u8]) -> R<usize> {
    let mut n = 0;
    while n < b.len() {
        match de.read(&mut b[n..]).map_err(mal)? { 0 => break, k => n += k }
    }
    Ok(n)
}

/// Copia por trozos: avisa, se puede cancelar y no deja pasar más de lo que decía el índice.
/// Se descomprime en este hilo y se escribe en otro, para que ninguno espere al otro.
pub(crate) fn copiar(de: &mut dyn Read, a: &mut (dyn Write + Send), tope: u64, avance: &mut dyn FnMut(u64)) -> R<()> {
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
pub(crate) fn diccionario(p: u8) -> u64 {
    if p >= 40 { u32::MAX as u64 } else { (2 | (p as u64 & 1)) << (p / 2 + 11) }
}

/// Cada hilo de más cuesta unas decenas de diccionarios de RAM: con diccionario grande, uno solo.
pub(crate) fn hilos(dic: u64, libre: u64, nucleos: usize) -> u32 {
    let tope = if dic >= 32 << 20 || libre < 1536 << 20 { 1 } else if dic >= 16 << 20 || libre < 3 << 30 { 2 } else { 4 };
    tope.min(nucleos.max(1)) as u32
}

/// La memoria libre; 0 si no se puede saber (se usa un solo hilo).
#[cfg(windows)]
pub fn ram_libre() -> u64 {
    #[link(name = "kernel32")]
    extern "system" { fn GlobalMemoryStatusEx(m: *mut u64) -> i32; }
    // MEMORYSTATUSEX: 64 bytes; el primero, su tamaño; el tercer u64, la memoria física libre.
    let mut m = [0u64; 8];
    m[0] = 64;
    if unsafe { GlobalMemoryStatusEx(m.as_mut_ptr()) } == 0 { 0 } else { m[2] }
}
#[cfg(not(windows))]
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

pub(crate) fn sacar_de(a: &mut Abierto, es: Es, p: &Plan, d: &mut dyn Destino, avance: &mut dyn FnMut(u64, u64)) -> R<()> {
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

pub(crate) struct Uno(Option<std::fs::File>);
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
/// `partes` = las demás de un .rar partido.
pub fn es_play(f: &mut std::fs::File, partes: &[std::fs::File], clave: Option<&str>) -> bool {
    let otras = partes.iter().filter_map(|p| p.try_clone().ok()).collect();
    let si = f.try_clone().is_ok_and(|c| match trae_play(c, otras, clave) { Ok(x) => x, Err(e) => e == crate::rar::FALTAN });
    let _ = f.rewind();
    si
}

/// Para la lista: un .rar al que le faltan partes, o con los nombres bajo clave, también sale; al tocarlo se dice qué hacer.
pub fn es_play_partido(f: std::fs::File, partes: Vec<std::fs::File>) -> bool {
    trae_play(f, partes, None).unwrap_or_else(|e| e == crate::rar::FALTAN || e == PIDE_CLAVE)
}

pub(crate) fn trae_play(mut f: std::fs::File, partes: Vec<std::fs::File>, clave: Option<&str>) -> R<bool> {
    let es = mirar(&mut f, "");
    if !matches!(es, Es::Zip | Es::SieteZ | Es::Rar) { return Ok(false) }
    let mut a = Abierto { f, partes, clave: None }.con_clave(clave.map(String::from));
    Ok(plan(&indice(&mut a, es)?).is_some())
}

pub(crate) fn nombre_limpio(n: &str) -> String {
    let n = n.rsplit_once('.').map_or(n, |x| x.0);
    let s = rex_ps1::partidas::limpio(n);
    if ruta_ok(&s) { s } else { "Juego".into() }
}

pub(crate) fn limpiar_parciales(base: &Path) {
    for e in std::fs::read_dir(base).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().ends_with(PARCIAL) { let _ = std::fs::remove_dir_all(e.path()); }
    }
}

pub(crate) const PARCIAL: &str = ".parcial";

pub(crate) struct Propia { pub dir: PathBuf }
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
pub(crate) fn falta_espacio(libre: u64, pide: u64) -> Option<String> {
    let falta = pide.saturating_add(100 << 20).checked_sub(libre).filter(|f| *f > 0)?;
    let cuanto = if falta >= 1 << 30 { format!("{:.1} GB", falta as f64 / (1u64 << 30) as f64).replace('.', ",") } else { format!("{} MB", (falta >> 20) + 1) };
    Some(format!("Faltan {cuanto} libres para este juego. Libera espacio y prueba otra vez."))
}

/// Saca a una carpeta nueva de `base` (o reutiliza la igual). Se arma en «.parcial» y solo al
/// terminar toma su nombre: si algo falla no queda un juego a medias.
pub(crate) fn en_propia(base: &Path, libre: u64, nombre: &str, p: &Plan, sacar: impl FnOnce(&mut dyn Destino) -> R<()>) -> R<PathBuf> {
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

/// El .cue si hay; si no, el EBOOT.PBP; si no, el más grande de los que se pueden abrir.
pub(crate) fn principal(p: &Plan) -> Option<&str> {
    let bajo = |a: &(usize, String, u64)| a.1.to_ascii_lowercase();
    let se_abre = |a: &&(usize, String, u64)| ["iso", "cso", "isz", "chd", "pbp", "bin", "img", "elf"].iter().any(|e| bajo(a).rsplit('.').next() == Some(*e));
    p.archivos.iter().find(|a| bajo(a).ends_with(".cue"))
        .or_else(|| p.archivos.iter().find(|a| bajo(a).rsplit('/').next() == Some("eboot.pbp")))
        .or_else(|| p.archivos.iter().filter(se_abre).max_by_key(|a| a.2))
        .map(|a| a.1.as_str())
}
