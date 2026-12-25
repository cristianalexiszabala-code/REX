//! Juegos RPG con los datos dentro de un paquete: se sacan a la carpeta del juego para poder traducirlos.
//! - RPG Maker XP, VX y VX Ace: Game.rgssad, .rgss2a y .rgss3a.
//! - RPG Maker MV/MZ con NW.js: package.nw, o el zip pegado al final del .exe.
//! - Un solo .exe hecho con Enigma Virtual Box (enigma.rs).
//!
//! Reglas: primero se saca TODO aparte (REX_empacado/nuevo) y solo si salió entero se pone en su sitio;
//! el paquete original se aparta en REX_empacado y `cerrar` lo deja todo como estaba. Las partidas que
//! haga el jugador no se borran nunca.
use crate::{enigma, segura};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Carpeta que queda dentro del juego con el paquete original.
pub const CARPETA: &str = "REX_empacado";
const NOTA: &str = "abierto.json";
type E<T> = Result<T, String>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Clase {
    /// RPG Maker XP, VX o VX Ace.
    Rgss,
    /// package.nw de NW.js.
    Nw,
    /// Zip de NW.js pegado al .exe.
    ExeNw,
    /// Enigma Virtual Box.
    Enigma,
}

#[derive(Clone, Debug)]
pub struct Paquete { pub clase: Clase, pub archivo: PathBuf }

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
struct Nota {
    paquete: String,
    creados: Vec<String>,
    /// Archivos sueltos que ya estaban y el del paquete tapaba.
    previos: Vec<String>,
}

fn mal(que: &str) -> impl Fn(io::Error) -> String + '_ {
    move |e| match e.kind() {
        io::ErrorKind::StorageFull => "No hay espacio en el disco para abrir el juego. No se cambió nada.".into(),
        io::ErrorKind::PermissionDenied => format!("Windows no deja tocar «{que}»: cierra el juego y prueba otra vez."),
        _ => format!("{que}: {e}"),
    }
}

/// ¿El juego ya fue abierto por REX?
pub fn abierto(raiz: &Path) -> bool { raiz.join(CARPETA).join(NOTA).is_file() }

/// Nombre del paquete que se abrió y su copia (para los parches que se comparten).
pub fn original(raiz: &Path) -> Option<(String, PathBuf)> {
    let n = leer_nota(raiz)?;
    let p = raiz.join(CARPETA).join(&n.paquete);
    p.is_file().then_some((n.paquete, p))
}

fn leer_nota(raiz: &Path) -> Option<Nota> {
    let n: Nota = serde_json::from_str(&fs::read_to_string(raiz.join(CARPETA).join(NOTA)).ok()?).ok()?;
    (segura(&n.paquete) && !n.paquete.contains('/')).then_some(n)
}

/// Mira si los datos del juego están en un paquete. Rápido: solo la carpeta principal y las cabeceras.
pub fn buscar(raiz: &Path) -> Option<Paquete> {
    let mut v: Vec<PathBuf> = fs::read_dir(raiz).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    v.sort();
    let ext = |p: &PathBuf| p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
    let hacer = |clase, p: &PathBuf| Some(Paquete { clase, archivo: p.clone() });
    // RPG Maker lee antes el paquete que la carpeta Data/, aunque existan los dos.
    if let Some(p) = v.iter().find(|p| matches!(ext(p).as_str(), "rgssad" | "rgss2a" | "rgss3a") && version_rgss(p).is_some()) {
        return hacer(Clase::Rgss, p);
    }
    if let Some(p) = v.iter().find(|p| ext(p) == "nw" && zip_rpg(p).is_some()) {
        return hacer(Clase::Nw, p);
    }
    for p in v.iter().filter(|p| ext(p) == "exe") {
        if enigma::es(p) && mapa(p).ok().and_then(|m| enigma::lista(&m).ok()).is_some_and(|l| l.iter().any(|a| es_dato(&a.ruta))) {
            return hacer(Clase::Enigma, p);
        }
        if zip_rpg(p).is_some() { return hacer(Clase::ExeNw, p); }
    }
    None
}

/// Qué motor lleva dentro.
pub fn motor(p: &Paquete) -> &'static str {
    let nombres: Vec<String> = match p.clase {
        Clase::Rgss => vec![p.archivo.to_string_lossy().into_owned()],
        Clase::Nw | Clase::ExeNw => zip_rpg(&p.archivo).map(|z| z.file_names().map(String::from).collect()).unwrap_or_default(),
        Clase::Enigma => mapa(&p.archivo).ok().and_then(|m| enigma::lista(&m).ok()).unwrap_or_default().into_iter().map(|a| a.ruta).collect(),
    };
    let nombres: Vec<String> = nombres.into_iter().map(|n| n.to_lowercase().replace('\\', "/")).collect();
    let hay = |x: &[&str]| nombres.iter().any(|n| x.iter().any(|x| n.ends_with(x)));
    if hay(&["js/rmmz_core.js"]) { "RPG Maker MZ" }
    else if hay(&["data/system.json"]) { "RPG Maker MV" }
    else if hay(&[".rgss3a", ".rvdata2"]) { "RPG Maker VX Ace" }
    else if hay(&[".rgss2a", ".rvdata"]) { "RPG Maker VX" }
    else if hay(&[".rgssad", ".rxdata"]) { "RPG Maker XP" }
    else if hay(&["rpg_rt.ldb"]) { "RPG Maker 2000/2003" }
    else { "Wolf RPG" }
}

/// Archivos que dicen que dentro hay un RPG que REX traduce.
fn es_dato(r: &str) -> bool {
    let r = r.to_lowercase().replace('\\', "/");
    ["data/system.json", "data/system.rvdata2", "data/system.rvdata", "data/system.rxdata", "rpg_rt.ldb"].iter().any(|n| r == *n || r.ends_with(&format!("/{n}")))
        || [".rgssad", ".rgss2a", ".rgss3a", ".wolf"].iter().any(|e| r.ends_with(e))
}

fn zip_rpg(p: &Path) -> Option<zip::ZipArchive<File>> {
    let z = zip::ZipArchive::new(File::open(p).ok()?).ok()?;
    let si = z.file_names().any(es_dato);
    si.then_some(z)
}

fn mapa(p: &Path) -> io::Result<memmap2::Mmap> {
    // SAFETY: solo lectura; el paquete no se toca mientras se lee.
    unsafe { memmap2::Mmap::map(&File::open(p)?) }
}

fn version_rgss(p: &Path) -> Option<u8> {
    let mut b = [0u8; 8];
    File::open(p).ok()?.read_exact(&mut b).ok()?;
    (&b[..7] == b"RGSSAD\0" && matches!(b[7], 1 | 3)).then_some(b[7])
}

/// Archivo dentro de un .rgssad: ruta, sitio, tamaño y llave.
#[derive(Debug)]
struct Entrada { ruta: String, desde: u64, tam: u64, llave: u32 }

fn sigue(k: u32) -> u32 { k.wrapping_mul(7).wrapping_add(3) }

fn lista_rgss(f: &mut (impl Read + Seek), version: u8, largo: u64) -> E<Vec<Entrada>> {
    const ROTO: &str = "El paquete del juego está dañado o usa una protección que REX no conoce.";
    let roto = |_: io::Error| ROTO.to_string();
    fn n32(f: &mut impl Read) -> io::Result<u32> { let mut b = [0u8; 4]; f.read_exact(&mut b)?; Ok(u32::from_le_bytes(b)) }
    f.seek(SeekFrom::Start(8)).map_err(roto)?;
    let (mut v, mut vistos) = (Vec::new(), HashSet::new());
    let mut k = if version == 3 { n32(f).map_err(roto)?.wrapping_mul(9).wrapping_add(3) } else { 0xDEAD_CAFE };
    loop {
        let (desde, tam, llave, n) = if version == 3 {
            let desde = n32(f).map_err(roto)? ^ k;
            if desde == 0 { break; }
            let (t, l, n) = (n32(f).map_err(roto)? ^ k, n32(f).map_err(roto)? ^ k, n32(f).map_err(roto)? ^ k);
            (desde as u64, t as u64, l, n)
        } else {
            if f.stream_position().map_err(roto)? >= largo { break; }
            let n = n32(f).map_err(roto)? ^ k;
            k = sigue(k);
            (0, 0, 0, n)
        };
        if n == 0 || n > 1024 { return Err(ROTO.into()); }
        let mut nombre = vec![0u8; n as usize];
        f.read_exact(&mut nombre).map_err(roto)?;
        for (i, c) in nombre.iter_mut().enumerate() {
            if version == 3 { *c ^= (k >> (8 * (i % 4))) as u8; } else { *c ^= k as u8; k = sigue(k); }
        }
        let (desde, tam, llave) = if version == 3 { (desde, tam, llave) } else {
            let t = (n32(f).map_err(roto)? ^ k) as u64;
            k = sigue(k);
            let d = f.stream_position().map_err(roto)?;
            f.seek(SeekFrom::Start(d + t)).map_err(roto)?;
            (d, t, k)
        };
        let nombre = match String::from_utf8(nombre) {
            Ok(s) => s,
            Err(e) => encoding_rs::SHIFT_JIS.decode(e.as_bytes()).0.into_owned(),
        };
        let ruta = nombre.replace('\\', "/");
        if desde + tam > largo || !segura(&ruta) { return Err(ROTO.into()); }
        if vistos.insert(ruta.to_lowercase()) { v.push(Entrada { ruta, desde, tam, llave }); }
    }
    Ok(v)
}

fn sacar_rgss(f: &mut (impl Read + Seek), e: &Entrada, salida: &mut impl Write) -> io::Result<()> {
    f.seek(SeekFrom::Start(e.desde))?;
    let (mut k, mut faltan, mut b) = (e.llave, e.tam as usize, vec![0u8; 1 << 16]);
    while faltan > 0 {
        let n = faltan.min(b.len());
        f.read_exact(&mut b[..n])?;
        for t in b[..n].chunks_mut(4) {
            for (c, x) in t.iter_mut().zip(k.to_le_bytes()) { *c ^= x; }
            k = sigue(k);
        }
        salida.write_all(&b[..n])?;
        faltan -= n;
    }
    Ok(())
}

/// Un solo archivo del .rgssad/.rgss2a/.rgss3a, sin tocar el juego. `elegir` recibe (ruta, tamaño) de todos.
pub fn uno_de_rgss(raiz: &Path, elegir: impl Fn(&[(String, u64)]) -> Option<usize>) -> Option<Vec<u8>> {
    let ext = |p: &PathBuf| p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
    let p = fs::read_dir(raiz).ok()?.flatten().map(|e| e.path()).find(|p| matches!(ext(p).as_str(), "rgssad" | "rgss2a" | "rgss3a"))?;
    let mut f = io::BufReader::new(File::open(&p).ok()?);
    let lista = lista_rgss(&mut f, version_rgss(&p)?, p.metadata().ok()?.len()).ok()?;
    let e = lista.get(elegir(&lista.iter().map(|e| (e.ruta.clone(), e.tam)).collect::<Vec<_>>())?)?;
    let mut v = Vec::with_capacity(e.tam as usize);
    sacar_rgss(&mut f, e, &mut v).ok()?;
    Some(v)
}

/// Saca el paquete a la carpeta del juego. Si algo falla, el juego queda como estaba.
pub fn abrir(raiz: &Path, p: &Paquete, avance: &dyn Fn(usize, usize)) -> E<usize> {
    let base = raiz.join(CARPETA);
    if abierto(raiz) {
        // El juego se actualizó y trae un paquete nuevo: fuera lo que salió del viejo.
        let aparte = p.archivo.with_extension("rexnuevo");
        fs::rename(&p.archivo, &aparte).map_err(mal(CARPETA))?;
        let r = cerrar(raiz);
        fs::rename(&aparte, &p.archivo).map_err(mal(CARPETA))?;
        r?;
    }
    let nuevo = base.join("nuevo");
    let _ = fs::remove_dir_all(&nuevo);
    fs::create_dir_all(&nuevo).map_err(mal(CARPETA))?;
    let nombre = p.archivo.file_name().ok_or("Sin nombre")?.to_string_lossy().into_owned();
    let creados = match sacar_todo(p, &nuevo, &nombre, avance).and_then(|v| por_dentro(&nuevo, v, avance)) {
        Ok(v) if !v.is_empty() => v,
        r => {
            let _ = fs::remove_dir_all(&nuevo);
            let _ = fs::remove_dir(&base);
            return Err(r.err().unwrap_or_else(|| "El paquete del juego está vacío.".into()));
        }
    };
    // Desde aquí se toca el juego: la nota va primero, para poder volver atrás pase lo que pase.
    let previos = creados.iter().filter(|r| raiz.join(r).is_file() && **r != nombre).cloned().collect();
    let nota = Nota { paquete: nombre.clone(), previos, creados };
    let hecho = (|| -> E<()> {
        let t = serde_json::to_string(&nota).map_err(|e| e.to_string())?;
        fs::write(base.join(NOTA), t).map_err(mal(NOTA))?;
        // El paquete primero: si el juego está abierto, falla aquí y no se cambió nada.
        fs::rename(&p.archivo, base.join(&nombre)).map_err(mal(&nombre))?;
        for r in &nota.previos { mover(&raiz.join(r), &base.join("previos").join(r)).map_err(mal(r))?; }
        for r in &nota.creados { mover(&nuevo.join(r), &raiz.join(r)).map_err(mal(r))?; }
        Ok(())
    })();
    let _ = fs::remove_dir_all(&nuevo);
    if let Err(e) = hecho {
        let _ = cerrar(raiz);
        return Err(e);
    }
    Ok(nota.creados.len())
}

/// Un .exe único puede traer dentro otro paquete (.rgss3a): se abre también.
fn por_dentro(nuevo: &Path, mut v: Vec<String>, avance: &dyn Fn(usize, usize)) -> E<Vec<String>> {
    let Some(p) = buscar(nuevo).filter(|p| p.clase == Clase::Rgss) else { return Ok(v) };
    let nombre = p.archivo.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let mas = sacar_todo(&p, nuevo, &nombre, avance)?;
    fs::remove_file(&p.archivo).map_err(mal(&nombre))?;
    v.retain(|r| *r != nombre && !mas.iter().any(|m| m.eq_ignore_ascii_case(r)));
    v.extend(mas);
    Ok(v)
}

fn mover(de: &Path, a: &Path) -> io::Result<()> {
    if let Some(d) = a.parent() { fs::create_dir_all(d)?; }
    fs::rename(de, a)
}

fn sacar_todo(p: &Paquete, nuevo: &Path, nombre: &str, avance: &dyn Fn(usize, usize)) -> E<Vec<String>> {
    let mut v = Vec::new();
    let crear = |r: &str| -> E<BufWriter<File>> {
        let d = nuevo.join(r);
        fs::create_dir_all(d.parent().unwrap()).and_then(|_| File::create(&d)).map(BufWriter::new).map_err(mal(r))
    };
    let fin = |s: BufWriter<File>, r: &str| s.into_inner().map(drop).map_err(|e| mal(r)(e.into_error()));
    match p.clase {
        Clase::Rgss => {
            let mut f = io::BufReader::new(File::open(&p.archivo).map_err(mal(nombre))?);
            let largo = fs::metadata(&p.archivo).map_err(mal(nombre))?.len();
            let l = lista_rgss(&mut f, version_rgss(&p.archivo).ok_or("No es un paquete de RPG Maker.")?, largo)?;
            for (i, e) in l.iter().enumerate() {
                avance(i, l.len());
                let mut s = crear(&e.ruta)?;
                sacar_rgss(&mut f, e, &mut s).map_err(mal(&e.ruta))?;
                fin(s, &e.ruta)?;
                v.push(e.ruta.clone());
            }
            // Con una llave que no es la suya sale basura: los datos de RPG Maker empiezan siempre por 04 08.
            for r in v.iter().filter(|r| es_dato(r)) {
                let mut b = [0u8; 2];
                if File::open(nuevo.join(r)).and_then(|mut f| f.read_exact(&mut b)).is_err() || b != [4, 8] {
                    return Err("El paquete del juego usa una protección que REX no conoce.".into());
                }
            }
        }
        Clase::Nw | Clase::ExeNw => {
            let mut z = zip_rpg(&p.archivo).ok_or("No pude leer el paquete del juego.")?;
            let total = z.len();
            for i in 0..total {
                avance(i, total);
                let mut e = z.by_index(i).map_err(|e| format!("El paquete del juego está dañado: {e}"))?;
                if e.is_dir() { continue; }
                let r = e.name().replace('\\', "/");
                if !segura(&r) { return Err(format!("El paquete trae un nombre raro: {r}")); }
                let mut s = crear(&r)?;
                io::copy(&mut e, &mut s).map_err(mal(&r))?;
                fin(s, &r)?;
                v.push(r);
            }
            if p.clase == Clase::ExeNw {
                // El .exe sin el zip es el NW.js normal, que abre el package.json de su carpeta.
                let hasta = z.offset();
                if hasta == 0 { return Err("No pude separar el programa de sus datos.".into()); }
                let mut s = crear(nombre)?;
                io::copy(&mut File::open(&p.archivo).map_err(mal(nombre))?.take(hasta), &mut s).map_err(mal(nombre))?;
                fin(s, nombre)?;
                v.push(nombre.into());
            }
        }
        Clase::Enigma => {
            let m = mapa(&p.archivo).map_err(mal(nombre))?;
            // Si el programa no se puede rehacer, no tiene sentido sacar lo demás.
            let mut s = crear(nombre)?;
            enigma::exe_limpio(&m, &mut s).map_err(|e| format!("No pude abrir este .exe (Enigma Virtual Box): {e}."))?;
            fin(s, nombre)?;
            v.push(nombre.into());
            let l = enigma::lista(&m)?;
            for (i, a) in l.iter().filter(|a| !a.ruta.eq_ignore_ascii_case(nombre)).enumerate() {
                avance(i, l.len());
                let mut s = crear(&a.ruta)?;
                enigma::sacar(&m, a, &mut s)?;
                fin(s, &a.ruta)?;
                v.push(a.ruta.clone());
            }
        }
    }
    Ok(v)
}

/// Deja el juego como estaba: borra lo que salió del paquete y devuelve el paquete. false = no estaba abierto.
pub fn cerrar(raiz: &Path) -> E<bool> {
    let base = raiz.join(CARPETA);
    let Some(nota) = leer_nota(raiz) else { return Ok(false) };
    let copia = base.join(&nota.paquete);
    // Si el paquete no llegó a apartarse, el juego todavía es el original.
    if copia.is_file() {
        let mut carpetas = HashSet::new();
        // Si una actualización dejó un paquete nuevo, ese es el bueno: el viejo no lo pisa.
        let nuevo = buscar(raiz).is_some_and(|p| p.archivo == raiz.join(&nota.paquete));
        for r in nota.creados.iter().filter(|r| segura(r)) {
            let p = raiz.join(r);
            if nuevo && *r == nota.paquete { continue; }
            if p.is_file() { fs::remove_file(&p).map_err(mal(r))?; }
            carpetas.extend(Path::new(r).ancestors().skip(1).filter(|a| !a.as_os_str().is_empty()).map(Path::to_path_buf));
        }
        for r in nota.previos.iter().filter(|r| segura(r)) {
            let o = base.join("previos").join(r);
            if o.is_file() { mover(&o, &raiz.join(r)).map_err(mal(r))?; }
        }
        // Solo las que quedaron vacías: las partidas del jugador se quedan.
        let mut carpetas: Vec<PathBuf> = carpetas.into_iter().collect();
        carpetas.sort_by_key(|c| std::cmp::Reverse(c.components().count()));
        for c in carpetas { let _ = fs::remove_dir(raiz.join(c)); }
        if !nuevo { fs::rename(&copia, raiz.join(&nota.paquete)).map_err(mal(&nota.paquete))?; }
    }
    fs::remove_dir_all(&base).map_err(mal(CARPETA))?;
    Ok(true)
}

#[cfg(test)]
pub(crate) mod pruebas {
    use super::*;

    fn dir(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_empaquetado_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// Arma un .rgssad (1) o .rgss3a (3) como los de RPG Maker.
    pub(crate) fn armar(version: u8, archivos: &[(&str, &[u8])]) -> Vec<u8> {
        let mut b = b"RGSSAD\0".to_vec();
        b.push(version);
        let cifra = |d: &[u8], mut k: u32| d.chunks(4).flat_map(|t| { let x = k.to_le_bytes(); k = sigue(k); t.iter().zip(x).map(|(a, b)| a ^ b).collect::<Vec<_>>() }).collect::<Vec<u8>>();
        if version == 1 {
            let mut k = 0xDEAD_CAFEu32;
            for (n, d) in archivos {
                b.extend((n.len() as u32 ^ k).to_le_bytes());
                k = sigue(k);
                for c in n.bytes() { b.push(c ^ k as u8); k = sigue(k); }
                b.extend((d.len() as u32 ^ k).to_le_bytes());
                k = sigue(k);
                b.extend(cifra(d, k));
            }
        } else {
            let semilla = 0x1234_5678u32;
            b.extend(semilla.to_le_bytes());
            let k = semilla.wrapping_mul(9).wrapping_add(3);
            let mut desde = 12 + archivos.iter().map(|a| 16 + a.0.len()).sum::<usize>() + 4;
            for (i, (n, d)) in archivos.iter().enumerate() {
                for x in [desde as u32, d.len() as u32, 77 + i as u32, n.len() as u32] { b.extend((x ^ k).to_le_bytes()); }
                b.extend(n.bytes().enumerate().map(|(i, c)| c ^ (k >> (8 * (i % 4))) as u8));
                desde += d.len();
            }
            b.extend(k.to_le_bytes());
            for (i, (_, d)) in archivos.iter().enumerate() { b.extend(cifra(d, 77 + i as u32)); }
        }
        b
    }

    #[test]
    fn rgss_ida_y_vuelta() {
        let grande: Vec<u8> = (0..200_003u32).map(|i| (i * 7) as u8).collect();
        for (v, n, datos) in [(1, "Game.rgssad", "Data\\System.rxdata"), (3, "Game.rgss3a", "Data\\System.rvdata2")] {
            let d = dir(n);
            let paq = armar(v, &[(datos, b"\x04\x08hola"), ("Graphics\\Titles1\\fondo.png", &grande), ("Data\\vacio.txt", b"")]);
            fs::write(d.join(n), &paq).unwrap();
            // Uno suelto que el paquete tapa.
            fs::create_dir_all(d.join("Data")).unwrap();
            fs::write(d.join("Data").join(&datos[5..]), "viejo").unwrap();
            assert_eq!(uno_de_rgss(&d, |l| l.iter().position(|e| e.0.ends_with("fondo.png"))).unwrap(), grande);
            assert!(uno_de_rgss(&d, |_| None).is_none());
            let p = buscar(&d).unwrap();
            assert_eq!(p.clase, Clase::Rgss);
            assert_eq!(abrir(&d, &p, &|_, _| {}).unwrap(), 3);
            assert!(abierto(&d) && buscar(&d).is_none() && !d.join(n).exists());
            assert_eq!(fs::read(d.join("Data").join(&datos[5..])).unwrap(), b"\x04\x08hola");
            assert_eq!(fs::read(d.join("Graphics/Titles1/fondo.png")).unwrap(), grande);
            fs::write(d.join("Data/partida.sav"), "mía").unwrap();
            assert!(cerrar(&d).unwrap());
            assert_eq!(fs::read(d.join(n)).unwrap(), paq);
            assert_eq!(fs::read_to_string(d.join("Data").join(&datos[5..])).unwrap(), "viejo");
            assert!(d.join("Data/partida.sav").is_file() && !d.join("Graphics").exists() && !d.join(CARPETA).exists());
            assert!(!cerrar(&d).unwrap());
        }
    }

    #[test]
    fn con_otra_proteccion_no_toca_nada() {
        let d = dir("malo");
        for (malo, por) in [(armar(3, &[("Data\\System.rvdata2", b"basura")]), "protección"), (armar(1, &[("..\\fuera.txt", b"x")]), "dañado")] {
            fs::write(d.join("Game.rgss3a"), &malo).unwrap();
            let p = buscar(&d).unwrap();
            assert!(abrir(&d, &p, &|_, _| {}).unwrap_err().contains(por));
            assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
        }
    }

    fn zip_con(v: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
        for (n, t) in v {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(t).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    #[test]
    fn nw_suelto_y_pegado_al_exe() {
        let mv = zip_con(&[("package.json", b"{}"), ("www/data/System.json", b"{\"gameTitle\":\"Hi\"}"), ("www/js/plugins.js", b"x")]);
        let d = dir("nw");
        fs::write(d.join("package.nw"), &mv).unwrap();
        let p = buscar(&d).unwrap();
        assert_eq!((p.clase, abrir(&d, &p, &|_, _| {}).unwrap()), (Clase::Nw, 3));
        assert!(d.join("www/data/System.json").is_file() && !d.join("package.nw").exists());
        cerrar(&d).unwrap();
        assert!(d.join("package.nw").is_file() && !d.join("www").exists());

        let d = dir("exenw");
        let programa = [b"MZ".to_vec(), vec![7; 5000]].concat();
        let todo = [programa.clone(), mv].concat();
        fs::write(d.join("Game.exe"), &todo).unwrap();
        let p = buscar(&d).unwrap();
        assert_eq!((p.clase, abrir(&d, &p, &|_, _| {}).unwrap()), (Clase::ExeNw, 4));
        assert_eq!(fs::read(d.join("Game.exe")).unwrap(), programa);
        cerrar(&d).unwrap();
        assert_eq!(fs::read(d.join("Game.exe")).unwrap(), todo);
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
    }

    #[test]
    fn una_actualizacion_trae_paquete_nuevo() {
        let d = dir("nuevo");
        let g = d.join("Game.rgss3a");
        let (v1, v2) = (armar(3, &[("Data\\System.rvdata2", b"\x04\x081"), ("Data\\Viejo.rvdata2", b"\x04\x08")]), armar(3, &[("Data\\System.rvdata2", b"\x04\x082")]));
        fs::write(&g, &v1).unwrap();
        abrir(&d, &buscar(&d).unwrap(), &|_, _| {}).unwrap();
        fs::write(&g, &v2).unwrap();
        abrir(&d, &buscar(&d).unwrap(), &|_, _| {}).unwrap();
        assert!(fs::read(d.join("Data/System.rvdata2")).unwrap() == b"\x04\x082" && !d.join("Data/Viejo.rvdata2").exists());
        fs::write(&g, &v1).unwrap();
        cerrar(&d).unwrap();
        assert!(fs::read(&g).unwrap() == v1 && !d.join("Data").exists());
    }

    #[test]
    fn paquete_dentro_de_paquete() {
        let d = dir("doble");
        let dentro = armar(3, &[("Data\\System.rvdata2", b"\x04\x08x"), ("Data\\Map001.rvdata2", b"\x04\x08y")]);
        fs::write(d.join("package.nw"), zip_con(&[("Game.ini", b"[Game]"), ("Game.rgss3a", &dentro)])).unwrap();
        assert_eq!(abrir(&d, &buscar(&d).unwrap(), &|_, _| {}).unwrap(), 3);
        assert!(d.join("Data/Map001.rvdata2").is_file() && d.join("Game.ini").is_file() && !d.join("Game.rgss3a").exists());
        cerrar(&d).unwrap();
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
    }

    #[test]
    fn enigma_ida_y_vuelta() {
        let d = dir("enigma");
        let b = fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("muestras/x64_PackerTestApp_packed_20240826.exe")).unwrap();
        fs::write(d.join("Game.exe"), &b).unwrap();
        // El de muestra no trae un RPG: buscar no lo toma, abrirlo a mano sí funciona.
        assert!(buscar(&d).is_none());
        assert_eq!(abrir(&d, &Paquete { clase: Clase::Enigma, archivo: d.join("Game.exe") }, &|_, _| {}).unwrap(), 2);
        assert!(d.join("README.txt").is_file() && !enigma::es(&d.join("Game.exe")));
        cerrar(&d).unwrap();
        assert_eq!(fs::read(d.join("Game.exe")).unwrap(), b);
        assert!(!d.join("README.txt").exists());
    }
}
