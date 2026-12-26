//! La biblioteca de «Emuladores» del PC: los juegos de consola de la persona, sus carpetas, su
//! carátula y su sinopsis, y los emuladores que ya tiene. REX solo LEE los juegos y los emuladores:
//! nunca borra ni cambia nada de ellos. Firmado: CAZU
use crate::sinopsis_red::{self, Sinopsis};
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

#[allow(dead_code)]
#[path = "../../android/rex-movil/src-tauri/src/play_disco.rs"]
pub mod play_disco;

const HONDO: usize = 6;
const TOPE_ARCHIVOS: usize = 20_000;
const CONSOLAS: &[&str] = &["ps1", "ps2", "ps3", "ps4", "psp", "nes", "snes", "gb", "gba", "md", "nds"];

/// Consola de las extensiones que no dejan dudas.
pub(crate) fn por_extension(ext: &str) -> Option<&'static str> {
    Some(match ext {
        "nes" | "fds" => "nes",
        "sfc" | "smc" => "snes",
        "gb" | "gbc" => "gb",
        "gba" => "gba",
        "md" | "gen" | "smd" | "sms" | "gg" => "md",
        "nds" => "nds",
        _ => return None,
    })
}

const DE_DISCO: &[&str] = &["iso", "bin", "cso", "chd", "pbp", "cue", "m3u"];

/// Lo que se guarda de cada juego (la clave es la ruta).
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub struct Ficha {
    id: String,
    consola: String,
    nombre: String,
    serie: String,
    bytes: u64,
    /// Tamaño y fecha del archivo principal: si no cambian, no se vuelve a leer.
    marca: (u64, u64),
    propio: bool,
    falta: bool,
    ultima_vez: u64,
    // Lo que puso la persona manda sobre lo automático.
    nombre_mio: String,
    consola_mia: String,
    oculto: bool,
}

#[derive(Serialize, Deserialize, Default)]
#[serde(default)]
pub struct Guardado {
    carpetas: Vec<String>,
    juegos: BTreeMap<String, Ficha>,
}

#[derive(Serialize, Debug)]
pub struct Juego {
    id: String,
    consola: String,
    nombre: String,
    ruta: String,
    bytes: u64,
    serie: String,
    propio: bool,
    existe: bool,
    ultima_vez: u64,
}

#[derive(Serialize)]
pub struct Biblioteca {
    carpetas: Vec<String>,
    juegos: Vec<Juego>,
}

static CANDADO: Mutex<()> = Mutex::new(());

fn leer(base: &Path) -> Guardado {
    let p = base.join("biblioteca.json");
    let Ok(b) = fs::read(&p) else { return Guardado::default() };
    serde_json::from_slice(&b).unwrap_or_else(|_| {
        // Dañado: se aparta en vez de pisarlo, por si se puede rescatar algo.
        let _ = fs::rename(&p, p.with_extension("json.dañado"));
        Guardado::default()
    })
}

fn guardar(base: &Path, g: &Guardado) -> Result<(), String> {
    fs::create_dir_all(base).map_err(|e| e.to_string())?;
    let b = serde_json::to_vec(g).map_err(|e| e.to_string())?;
    crate::traduccion::escribir_seguro(&base.join("biblioteca.json"), b).map_err(|e| format!("No pude guardar la biblioteca: {e}"))
}

/// Lee, cambia y guarda sin que dos órdenes a la vez se pisen.
fn cambiar<T>(base: &Path, f: impl FnOnce(&mut Guardado) -> Result<T, String>) -> Result<T, String> {
    let _uno = CANDADO.lock().unwrap_or_else(|e| e.into_inner());
    let mut g = leer(base);
    let r = f(&mut g)?;
    guardar(base, &g)?;
    Ok(r)
}

fn lista(g: &Guardado) -> Biblioteca {
    let juegos = g.juegos.iter()
        .filter(|(r, f)| !f.oculto && (f.propio || g.carpetas.iter().any(|c| Path::new(r).starts_with(c))))
        .map(|(ruta, f)| Juego {
            id: f.id.clone(),
            consola: if f.consola_mia.is_empty() { f.consola.clone() } else { f.consola_mia.clone() },
            nombre: if f.nombre_mio.is_empty() { f.nombre.clone() } else { f.nombre_mio.clone() },
            ruta: ruta.clone(),
            bytes: f.bytes,
            serie: f.serie.clone(),
            propio: f.propio,
            existe: !f.falta,
            ultima_vez: f.ultima_vez,
        })
        .collect();
    Biblioteca { carpetas: g.carpetas.clone(), juegos }
}

fn huella_ruta(r: &str) -> String {
    let h = r.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{:012x}", h & 0xffff_ffff_ffff)
}

/// Pone un juego en la lista (o actualiza el que ya estaba en esa ruta).
fn meter(g: &mut Guardado, ruta: String, mut f: Ficha) {
    if let Some(v) = g.juegos.get(&ruta) {
        (f.id, f.propio, f.ultima_vez, f.oculto) = (v.id.clone(), v.propio || f.propio, v.ultima_vez, v.oculto);
        (f.nombre_mio, f.consola_mia) = (v.nombre_mio.clone(), v.consola_mia.clone());
    } else {
        let base = if play_disco::serie_valida(&f.serie) { format!("{}-{}", f.consola, f.serie) } else { huella_ruta(&ruta) };
        f.id = base.clone();
        if let Some(otra) = g.juegos.iter().find(|x| x.1.id == base).map(|x| x.0.clone()) {
            if Path::new(&otra).exists() {
                f.id = format!("{base}-{}", huella_ruta(&ruta));
            } else if let Some(v) = g.juegos.remove(&otra) {
                // Se movió o cambió de nombre: conserva lo que la persona le había puesto.
                (f.propio, f.ultima_vez, f.oculto) = (v.propio || f.propio, v.ultima_vez, v.oculto);
                (f.nombre_mio, f.consola_mia) = (v.nombre_mio, v.consola_mia);
            }
        }
    }
    f.falta = false;
    g.juegos.insert(ruta, f);
}

fn marca(m: &fs::Metadata) -> (u64, u64) {
    let fecha = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    (m.len(), fecha)
}

fn ext_de(p: &Path) -> String {
    p.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase()
}

fn texto_corto(p: &Path) -> String {
    let mut b = Vec::new();
    if let Ok(f) = File::open(p) {
        let _ = f.take(64 << 10).read_to_end(&mut b);
    }
    String::from_utf8_lossy(&b).trim_start_matches('\u{feff}').to_string()
}

/// Los archivos que nombra un .cue (FILE "x.bin") o un .m3u (una ruta por renglón).
fn nombrados(p: &Path) -> Vec<PathBuf> {
    let Some(dir) = p.parent() else { return Vec::new() };
    let cue = ext_de(p) == "cue";
    texto_corto(p).lines().filter_map(|l| {
        let l = l.trim();
        let n = if cue {
            let r = l.get(..5).filter(|x| x.eq_ignore_ascii_case("FILE "))?.len();
            let r = l[r..].trim();
            match r.strip_prefix('"') { Some(c) => c.split('"').next()?, None => r.split_whitespace().next()? }
        } else {
            if l.is_empty() || l.starts_with('#') { return None }
            l
        };
        // Solo rutas relativas sin «..»: un .cue ajeno no manda a leer fuera de su carpeta.
        let n = Path::new(n);
        (n.file_name().is_some() && n.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))).then(|| dir.join(n))
    }).take(64).collect()
}

/// La consola según el nombre de las carpetas (para .chd, que no se puede mirar por dentro).
fn por_carpeta(p: &Path) -> &'static str {
    for c in p.parent().into_iter().flat_map(|d| d.components().rev()) {
        let n: String = c.as_os_str().to_string_lossy().to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
        for (claves, consola) in [(&["psp"][..], "psp"), (&["ps2", "playstation2"], "ps2"), (&["ps1", "psx", "psone", "playstation1"], "ps1")] {
            if claves.iter().any(|k| n.starts_with(k) || n.ends_with(k)) {
                return consola;
            }
        }
    }
    ""
}

fn disco_de(p: &Path) -> Option<play_disco::Disco> {
    let mut f = File::open(p).ok()?;
    match ext_de(p).as_str() {
        "iso" | "bin" | "img" => play_disco::identificar(&mut f).ok(),
        "cso" => play_disco::identificar(&mut play_disco::Cso::abrir(f).ok()?).ok(),
        "pbp" => play_disco::pbp(&mut f).ok(),
        "cue" | "m3u" => disco_de(nombrados(p).first().filter(|x| ext_de(x) != "m3u" && x.as_path() != p)?),
        _ => None,
    }
}

fn es_megadrive(p: &Path) -> bool {
    let mut b = [0u8; 16];
    File::open(p).is_ok_and(|mut f| f.seek(SeekFrom::Start(0x100)).is_ok() && f.read_exact(&mut b).is_ok()) && b.windows(4).any(|w| w == b"SEGA")
}

fn nombre_de(p: &Path) -> String {
    let n = p.file_stem().unwrap_or_default().to_string_lossy().replace('_', " ");
    n.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Un archivo suelto como juego. None = no es un juego.
fn de_archivo(p: &Path, antes: Option<&Ficha>) -> Option<Ficha> {
    let ext = ext_de(p);
    let chico = por_extension(&ext);
    if chico.is_none() && !DE_DISCO.contains(&ext.as_str()) {
        return None;
    }
    let m = fs::metadata(p).ok().filter(|m| m.is_file())?;
    let marca = marca(&m);
    let bytes = match ext.as_str() {
        "cue" | "m3u" => m.len() + nombrados(p).iter().map(|x| {
            let dentro = if ext_de(x) == "cue" { nombrados(x) } else { Vec::new() };
            std::iter::once(x).chain(&dentro).filter_map(|x| fs::metadata(x).ok()).map(|m| m.len()).sum::<u64>()
        }).sum::<u64>(),
        _ => m.len(),
    };
    if let Some(v) = antes.filter(|v| v.marca == marca && v.bytes == bytes) {
        return Some(v.clone());
    }
    let mut f = Ficha { nombre: nombre_de(p), bytes, marca, ..Default::default() };
    if let Some(c) = chico {
        // «.md» también es un texto cualquiera (README.md).
        if ext == "md" && !es_megadrive(p) {
            return None;
        }
        f.consola = c.into();
    } else if ext == "chd" {
        f.consola = por_carpeta(p).into();
    } else if let Some(d) = disco_de(p) {
        (f.consola, f.serie) = (d.consola.into(), d.serie);
        if !d.titulo.trim().is_empty() {
            f.nombre = d.titulo.trim().to_string();
        }
    } else if ext == "bin" {
        // Un .bin que no es un disco suele ser una BIOS o datos sueltos.
        return None;
    }
    Some(f)
}

/// Archivo de `dir` sin importar mayúsculas.
fn hijo(dir: &Path, ruta: &str) -> Option<PathBuf> {
    ruta.split('/').try_fold(dir.to_path_buf(), |d, n| {
        let exacto = d.join(n);
        if exacto.exists() {
            return Some(exacto);
        }
        fs::read_dir(&d).ok()?.flatten().find(|x| x.file_name().to_string_lossy().eq_ignore_ascii_case(n)).map(|x| x.path())
    })
}

/// Una carpeta de juego de PS3 o PS4: (consola, eboot, PARAM.SFO).
fn carpeta_juego(dir: &Path) -> Option<(&'static str, PathBuf, PathBuf)> {
    if let (Some(sfo), Some(eboot)) = (hijo(dir, "sce_sys/param.sfo"), hijo(dir, "eboot.bin")) {
        return Some(("ps4", eboot, sfo));
    }
    if let Some(sfo) = hijo(dir, "PS3_GAME/PARAM.SFO") {
        return Some(("ps3", hijo(dir, "PS3_GAME/USRDIR/EBOOT.BIN")?, sfo));
    }
    Some(("ps3", hijo(dir, "USRDIR/EBOOT.BIN")?, hijo(dir, "PARAM.SFO")?))
}

fn peso(dir: &Path) -> u64 {
    let (mut pila, mut total, mut n) = (vec![(dir.to_path_buf(), 0)], 0, 0);
    while let Some((d, h)) = pila.pop() {
        for f in fs::read_dir(d).into_iter().flatten().flatten() {
            n += 1;
            if n > TOPE_ARCHIVOS { return total }
            let Ok(t) = f.file_type() else { continue };
            if t.is_dir() && h < HONDO { pila.push((f.path(), h + 1)) }
            if t.is_file() { total += f.metadata().map_or(0, |m| m.len()) }
        }
    }
    total
}

fn de_carpeta(dir: &Path, antes: &BTreeMap<String, Ficha>) -> Option<(String, Ficha)> {
    let (consola, eboot, sfo) = carpeta_juego(dir)?;
    let ruta = eboot.to_string_lossy().into_owned();
    let marca = marca(&fs::metadata(&eboot).ok()?);
    if let Some(v) = antes.get(&ruta).filter(|v| v.marca == marca) {
        return Some((ruta.clone(), v.clone()));
    }
    let mut b = Vec::new();
    if let Ok(f) = File::open(sfo) {
        let _ = f.take(1 << 20).read_to_end(&mut b);
    }
    let campos = play_disco::sfo(&b);
    let de = |k: &str| campos.iter().find(|x| x.0 == k).map_or("", |x| x.1.trim());
    let serie = Some(de("TITLE_ID")).filter(|s| play_disco::serie_valida(s)).unwrap_or("").to_string();
    let nombre = Some(de("TITLE")).filter(|t| !t.is_empty()).map(str::to_string)
        .unwrap_or_else(|| dir.file_name().unwrap_or_default().to_string_lossy().into_owned());
    Some((ruta, Ficha { consola: consola.into(), nombre, serie, bytes: peso(dir), marca, ..Default::default() }))
}

/// Recorre una carpeta: juegos encontrados y archivos que ya cuenta un .cue o un .m3u.
fn recorrer(raiz: &Path, antes: &BTreeMap<String, Ficha>, hallados: &mut BTreeMap<String, Ficha>, tapados: &mut HashSet<PathBuf>, cuenta: &mut usize) {
    let mut pila = vec![(raiz.to_path_buf(), 0)];
    while let Some((d, hondo)) = pila.pop() {
        if let Some((ruta, f)) = de_carpeta(&d, antes) {
            hallados.insert(ruta, f);
            continue;
        }
        // Una carpeta sin permiso o un disco que no responde no detiene la búsqueda.
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let Ok(t) = e.file_type() else { continue };
            let p = e.path();
            if t.is_dir() {
                if hondo < HONDO { pila.push((p, hondo + 1)) }
                continue;
            }
            if !t.is_file() { continue }
            *cuenta += 1;
            if *cuenta > TOPE_ARCHIVOS { return }
            if ["cue", "m3u"].contains(&ext_de(&p).as_str()) {
                for x in nombrados(&p) {
                    if ext_de(&x) == "cue" { tapados.extend(nombrados(&x)) }
                    tapados.insert(x);
                }
            }
            let ruta = p.to_string_lossy().into_owned();
            if let Some(f) = de_archivo(&p, antes.get(&ruta)) {
                hallados.insert(ruta, f);
            }
        }
    }
}

fn buscar(base: &Path) -> Result<Biblioteca, String> {
    let g = { let _uno = CANDADO.lock().unwrap_or_else(|e| e.into_inner()); leer(base) };
    let (mut hallados, mut tapados, mut cuenta) = (BTreeMap::new(), HashSet::new(), 0);
    for c in &g.carpetas {
        recorrer(Path::new(c), &g.juegos, &mut hallados, &mut tapados, &mut cuenta);
    }
    hallados.retain(|r: &String, _| !tapados.contains(Path::new(r)));
    // Los sueltos que no están en ninguna carpeta también se revisan.
    let sueltos: Vec<_> = g.juegos.iter().filter(|(r, f)| f.propio && !hallados.contains_key(*r)).collect();
    for (r, v) in sueltos {
        let p = Path::new(r);
        if let Some(f) = de_archivo(p, Some(v)) {
            hallados.insert(r.clone(), f);
        }
    }
    cambiar(base, |g| {
        for (ruta, f) in hallados.iter() {
            if g.juegos.get(ruta).is_some_and(|v| v.marca != f.marca) {
                borrar_arte(base, &g.juegos[ruta].id);
            }
            meter(g, ruta.clone(), f.clone());
        }
        g.juegos.retain(|r, f| f.propio || !tapados.contains(Path::new(r)));
        for (r, f) in g.juegos.iter_mut() {
            if !hallados.contains_key(r) { f.falta = !Path::new(r).is_file() }
        }
        Ok(lista(g))
    })
}

fn carpeta(base: &Path, ruta: &str, quitar: bool) -> Result<Biblioteca, String> {
    if !quitar && !(Path::new(ruta).is_absolute() && Path::new(ruta).is_dir()) {
        return Err("No encontré esa carpeta".into());
    }
    cambiar(base, |g| {
        g.carpetas.retain(|c| Path::new(c) != Path::new(ruta));
        if !quitar { g.carpetas.push(ruta.to_string()) }
        Ok(lista(g))
    })
}

fn agregar(base: &Path, ruta: &str) -> Result<Biblioteca, String> {
    let p = Path::new(ruta);
    if !p.is_absolute() {
        return Err("No encontré ese archivo".into());
    }
    let antes = BTreeMap::new();
    // Una carpeta de PS3/PS4, o el eboot.bin de dentro.
    let de_eboot = || {
        (p.file_name()?.to_string_lossy().eq_ignore_ascii_case("eboot.bin")).then_some(())?;
        p.ancestors().skip(1).take(3).find_map(|d| de_carpeta(d, &antes))
    };
    let (ruta, mut f) = if p.is_dir() {
        de_carpeta(p, &antes).ok_or("En esa carpeta no hay un juego de PS3 o PS4")?
    } else if let Some(x) = de_eboot() {
        x
    } else {
        (ruta.to_string(), de_archivo(p, None).ok_or("Ese archivo no parece un juego de consola")?)
    };
    f.propio = true;
    cambiar(base, |g| {
        meter(g, ruta.clone(), f);
        g.juegos.get_mut(&ruta).unwrap().oculto = false;
        Ok(lista(g))
    })
}

/* ---------------- editar y arte ---------------- */

const TOPE_IMAGEN: u64 = 8 << 20;

fn tipo_imagen(b: &[u8]) -> Option<&'static str> {
    match b {
        _ if b.starts_with(b"\x89PNG") => Some("image/png"),
        _ if b.starts_with(b"\xff\xd8\xff") => Some("image/jpeg"),
        _ if b.starts_with(b"GIF8") => Some("image/gif"),
        _ if b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP") => Some("image/webp"),
        _ => None,
    }
}

/// Los archivos guardados de un juego: portada de la persona, ícono y fondo del disco.
fn de_arte(base: &Path, id: &str, que: &str) -> PathBuf {
    base.join("arte").join(format!("{id}.{que}"))
}

/// Borra lo sacado del disco (la portada de la persona se queda).
fn borrar_arte(base: &Path, id: &str) {
    for q in ["icono", "fondo"] {
        let _ = fs::remove_file(de_arte(base, id, q));
    }
}

/// Lo que cambia la persona (None = no se toca; "" = volver a lo automático).
#[derive(Default)]
pub struct Cambios {
    nombre: Option<String>,
    consola: Option<String>,
    portada: Option<String>,
    oculto: Option<bool>,
    jugado: Option<bool>,
}

fn editar(base: &Path, id: &str, c: Cambios) -> Result<Biblioteca, String> {
    let imagen = match c.portada.as_deref() {
        Some(r) if !r.is_empty() => {
            let m = fs::metadata(r).map_err(|_| "No pude abrir esa imagen")?;
            if m.len() > TOPE_IMAGEN { return Err("Esa imagen es demasiado grande (máximo 8 MB)".into()) }
            let b = fs::read(r).map_err(|_| "No pude abrir esa imagen")?;
            tipo_imagen(&b).ok_or("Ese archivo no es una imagen (png, jpg, webp o gif)")?;
            Some(b)
        }
        _ => None,
    };
    cambiar(base, |g| {
        let f = g.juegos.values_mut().find(|f| f.id == id).ok_or("Ese juego ya no está en la lista")?;
        if let Some(n) = &c.nombre {
            f.nombre_mio = n.trim().chars().take(200).collect();
        }
        if let Some(x) = &c.consola {
            if !x.is_empty() && !CONSOLAS.contains(&x.as_str()) { return Err("Consola desconocida".into()) }
            f.consola_mia = x.clone();
        }
        if let Some(o) = c.oculto { f.oculto = o }
        if c.jugado == Some(true) {
            f.ultima_vez = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        }
        let portada = de_arte(base, id, "portada");
        if let Some(b) = &imagen {
            fs::create_dir_all(portada.parent().unwrap()).and_then(|_| crate::traduccion::escribir_seguro(&portada, b))
                .map_err(|e| format!("No pude guardar la portada: {e}"))?;
        } else if c.portada.is_some() {
            let _ = fs::remove_file(portada);
        }
        Ok(lista(g))
    })
}

/// (ícono, fondo) que trae el juego en el disco.
fn arte_del_disco(p: &Path, consola: &str) -> (Vec<u8>, Vec<u8>) {
    let ext = ext_de(p);
    if ext == "bin" && (consola == "ps3" || consola == "ps4") {
        let una = |d: &Path, n: &str| hijo(d, n).filter(|x| fs::metadata(x).is_ok_and(|m| m.len() <= TOPE_IMAGEN)).and_then(|x| fs::read(x).ok());
        // PS4: sce_sys junto al eboot. PS3: junto a USRDIR.
        let dir = if consola == "ps4" { p.parent().map(|d| d.join("sce_sys")) } else { p.parent().and_then(Path::parent).map(Path::to_path_buf) };
        let Some(d) = dir else { return Default::default() };
        let (i, f) = if consola == "ps4" { ("icon0.png", "pic1.png") } else { ("ICON0.PNG", "PIC1.PNG") };
        return (una(&d, i).unwrap_or_default(), una(&d, f).unwrap_or_default());
    }
    let Ok(mut f) = File::open(p) else { return Default::default() };
    match ext.as_str() {
        "iso" => play_disco::arte(&mut f),
        "cso" => play_disco::Cso::abrir(f).map(|mut c| play_disco::arte(&mut c)).unwrap_or_default(),
        "pbp" => play_disco::arte_pbp(&mut f),
        _ => Default::default(),
    }
}

#[derive(Serialize, Default, Debug)]
pub struct Arte {
    icono: String,
    fondo: String,
}

fn data_url(b: &[u8]) -> String {
    match tipo_imagen(b) {
        Some(t) => format!("data:{t};base64,{}", base64::engine::general_purpose::STANDARD.encode(b)),
        None => String::new(),
    }
}

fn arte(base: &Path, id: &str) -> Result<Arte, String> {
    let g = { let _uno = CANDADO.lock().unwrap_or_else(|e| e.into_inner()); leer(base) };
    let (ruta, f) = g.juegos.iter().find(|x| x.1.id == id).ok_or("Ese juego ya no está en la lista")?;
    let (icono, fondo) = (de_arte(base, id, "icono"), de_arte(base, id, "fondo"));
    // Lo vacío también se guarda: así no se vuelve a abrir el disco.
    if !icono.is_file() && !f.falta && Path::new(ruta).is_file() {
        let (i, p) = arte_del_disco(Path::new(ruta), &f.consola);
        let _ = fs::create_dir_all(base.join("arte"));
        let _ = fs::write(&fondo, p);
        let _ = fs::write(&icono, i);
    }
    let mia = fs::read(de_arte(base, id, "portada")).ok();
    Ok(Arte {
        icono: data_url(&mia.or_else(|| fs::read(icono).ok()).unwrap_or_default()),
        fondo: data_url(&fs::read(fondo).unwrap_or_default()),
    })
}

/* ---------------- los emuladores que la persona ya tiene (solo lectura) ---------------- */

#[derive(Serialize, Debug)]
pub struct Detectado {
    id: &'static str,
    nombre: &'static str,
    carpeta: String,
    /// Carpetas de juegos que ese emulador tiene configuradas.
    carpetas: Vec<String>,
    juegos: Vec<String>,
}

const EMULADORES: &[&str] = &["pcsx2", "rpcs3", "shadps4", "ppsspp"];

/// Valores de `clave` (o de las claves que empiezan así) dentro de una sección de un .ini.
pub(crate) fn del_ini(t: &str, seccion: &str, clave: impl Fn(&str) -> bool) -> Vec<String> {
    let mut en = false;
    t.lines().filter_map(|l| {
        let l = l.trim().trim_start_matches('\u{feff}');
        if let Some(s) = l.strip_prefix('[') {
            en = s.trim_end_matches(']').eq_ignore_ascii_case(seccion);
            return None;
        }
        let (k, v) = l.split_once('=')?;
        (en && clave(k.trim()) && !v.trim().is_empty()).then(|| v.trim().to_string())
    }).collect()
}

/// `games.yml` de RPCS3: «SERIE: ruta».
fn de_games_yml(t: &str, emulador: &Path) -> Vec<String> {
    let aqui = format!("{}/", emulador.to_string_lossy());
    t.lines().filter_map(|l| {
        let (serie, ruta) = l.split_once(": ")?;
        let r = ruta.trim().trim_matches(['"', '\'']);
        (play_disco::serie_valida(serie.trim()) && !r.is_empty()).then(|| r.replace("$(EmulatorDir)", &aqui))
    }).collect()
}

/// `installDirs = [ "…", '…' ]` del config.toml de shadPS4.
fn de_shadps4(t: &str) -> Vec<String> {
    let Some(resto) = t.find("installDirs").and_then(|i| t[i..].split_once('=')).and_then(|x| x.1.trim_start().strip_prefix('[')) else { return Vec::new() };
    let (mut v, mut comilla, mut actual, mut escape) = (Vec::new(), None, String::new(), false);
    for c in resto.chars() {
        match comilla {
            None if c == ']' => break,
            None if c == '"' || c == '\'' => comilla = Some(c),
            None => {}
            Some(_) if escape => { actual.push(c); escape = false }
            Some('"') if c == '\\' => escape = true,
            Some(q) if c == q => { comilla = None; v.push(std::mem::take(&mut actual)) }
            Some(_) => actual.push(c),
        }
    }
    v
}

/// (carpetas de juegos, juegos sueltos) que el emulador de `dir` tiene anotados.
fn juegos_de(id: &str, dir: &Path, docs: Option<&Path>, datos: Option<&Path>) -> (Vec<String>, Vec<String>) {
    let portable = dir.join("portable.ini").exists() || dir.join("portable.txt").exists();
    let (carpetas, juegos) = match id {
        "pcsx2" => {
            let base = if portable { Some(dir.to_path_buf()) } else { docs.map(|d| d.join("PCSX2")) };
            let t = base.map(|b| texto_corto(&b.join("inis/PCSX2.ini"))).unwrap_or_default();
            (del_ini(&t, "GameList", |k| k == "Paths" || k == "RecursivePaths"), Vec::new())
        }
        "rpcs3" => {
            let mut j = Vec::new();
            for y in ["config/games.yml", "games.yml"] {
                j.extend(de_games_yml(&texto_corto(&dir.join(y)), dir));
            }
            for e in fs::read_dir(dir.join("dev_hdd0/game")).into_iter().flatten().flatten() {
                j.push(e.path().to_string_lossy().into_owned());
            }
            (Vec::new(), j)
        }
        "ppsspp" => {
            let t = [Some(dir.join("memstick/PSP/SYSTEM/ppsspp.ini")), docs.map(|d| d.join("PPSSPP/PSP/SYSTEM/ppsspp.ini"))]
                .into_iter().flatten().map(|p| texto_corto(&p)).find(|t| !t.is_empty()).unwrap_or_default();
            (Vec::new(), del_ini(&t, "Recent", |k| k.starts_with("FileName")))
        }
        "shadps4" => {
            let t = [Some(dir.join("user/config.toml")), datos.map(|d| d.join("shadPS4/config.toml"))]
                .into_iter().flatten().map(|p| texto_corto(&p)).find(|t| !t.is_empty()).unwrap_or_default();
            (de_shadps4(&t), Vec::new())
        }
        _ => Default::default(),
    };
    let limpiar = |v: Vec<String>, sirve: fn(&Path) -> bool| {
        let mut vistas = HashSet::new();
        v.into_iter().filter(|r| Path::new(r).is_absolute() && sirve(Path::new(r)) && vistas.insert(r.clone())).take(2000).collect::<Vec<_>>()
    };
    (limpiar(carpetas, |p| p.is_dir()), limpiar(juegos, |p| p.is_file() || carpeta_juego(p).is_some()))
}

/// Carpetas donde mirar: (ruta, niveles de subcarpetas).
fn donde_mirar(docs: Option<&Path>) -> Vec<(PathBuf, usize)> {
    let mut v: Vec<(PathBuf, usize)> = Vec::new();
    for k in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
        if let Some(p) = std::env::var_os(k).map(PathBuf::from) {
            if k == "LOCALAPPDATA" { v.push((p.join("Programs"), 2)) }
            v.push((p, 1));
        }
    }
    for p in [docs.map(Path::to_path_buf), dirs::download_dir(), dirs::desktop_dir()].into_iter().flatten() {
        v.push((p, 2));
    }
    #[cfg(windows)]
    for l in 'C'..='Z' {
        v.push((PathBuf::from(format!("{l}:\\")), 2));
    }
    for s in crate::tiendas::steam_raices() {
        v.push((s.join("steamapps").join("common"), 1));
    }
    v
}

fn detectar(mirar: &[(PathBuf, usize)], docs: Option<&Path>, datos: Option<&Path>) -> Vec<Detectado> {
    let mut vistas = HashSet::new();
    let mut hallados = Vec::new();
    for (raiz, niveles) in mirar {
        let mut pila = vec![(raiz.clone(), 0)];
        while let Some((d, n)) = pila.pop() {
            for e in fs::read_dir(d).into_iter().flatten().flatten() {
                if !e.file_type().is_ok_and(|t| t.is_dir()) { continue }
                let (p, nombre) = (e.path(), e.file_name().to_string_lossy().to_lowercase());
                let suyo = EMULADORES.iter().find(|id| nombre.contains(**id));
                if let Some(x) = suyo.and_then(|id| crate::emuladores::EXTERNOS.iter().find(|x| x.id == *id)) {
                    if let Some(exe) = crate::emuladores::programa(&p, x) {
                        let dir = exe.parent().map_or_else(|| p.clone(), Path::to_path_buf);
                        if vistas.insert((x.id, dir.clone())) {
                            let (carpetas, juegos) = juegos_de(x.id, &dir, docs, datos);
                            hallados.push(Detectado { id: x.id, nombre: x.nombre, carpeta: dir.to_string_lossy().into_owned(), carpetas, juegos });
                        }
                        continue;
                    }
                }
                if n + 1 < *niveles { pila.push((p, n + 1)) }
            }
        }
    }
    hallados.sort_by(|a, b| (a.id, &a.carpeta).cmp(&(b.id, &b.carpeta)));
    hallados
}

/// (consola, serie, id, nombre) de los juegos que están y traen número de serie, para pasar partidas.
pub(crate) fn para_partidas(app: &AppHandle) -> Result<Vec<(String, String, String, String)>, String> {
    Ok(emu_biblioteca(app.clone())?.juegos.into_iter()
        .filter(|j| j.existe && !j.serie.is_empty() && ["ps1", "psp", "ps2"].contains(&j.consola.as_str()))
        .map(|j| (j.consola, j.serie, j.id, j.nombre)).collect())
}

/* ---------------- comandos ---------------- */

fn base(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("emuladores"))
}

async fn aparte<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

#[tauri::command(async)]
pub fn emu_biblioteca(app: AppHandle) -> Result<Biblioteca, String> {
    let b = base(&app)?;
    let _uno = CANDADO.lock().unwrap_or_else(|e| e.into_inner());
    Ok(lista(&leer(&b)))
}

#[tauri::command]
pub async fn emu_buscar(app: AppHandle) -> Result<Biblioteca, String> {
    let b = base(&app)?;
    aparte(move || buscar(&b)).await
}

#[tauri::command]
pub async fn emu_carpeta(app: AppHandle, ruta: String, quitar: bool) -> Result<Biblioteca, String> {
    let b = base(&app)?;
    aparte(move || carpeta(&b, &ruta, quitar)).await
}

#[tauri::command]
pub async fn emu_agregar(app: AppHandle, ruta: String) -> Result<Biblioteca, String> {
    let b = base(&app)?;
    aparte(move || agregar(&b, &ruta)).await
}

#[tauri::command]
pub async fn emu_editar(app: AppHandle, id: String, nombre: Option<String>, consola: Option<String>, portada: Option<String>, oculto: Option<bool>, jugado: Option<bool>) -> Result<Biblioteca, String> {
    let b = base(&app)?;
    let cambios = Cambios { nombre, consola, portada, oculto, jugado };
    aparte(move || editar(&b, &id, cambios)).await
}

#[tauri::command]
pub async fn emu_arte(app: AppHandle, id: String) -> Result<Arte, String> {
    let b = base(&app)?;
    aparte(move || arte(&b, &id)).await
}

#[tauri::command]
pub async fn emu_detectar(app: AppHandle) -> Result<Vec<Detectado>, String> {
    let (docs, datos) = (app.path().document_dir().ok(), app.path().data_dir().ok());
    aparte(move || Ok(detectar(&donde_mirar(docs.as_deref()), docs.as_deref(), datos.as_deref()))).await
}

fn escribir(p: &Path, b: &[u8]) -> Result<(), String> {
    crate::traduccion::escribir_seguro(p, b).map_err(|e| format!("No pude guardar la sinopsis: {e}"))
}

/// La guardada; con `buscar`, la busca en internet por el nombre (se manda solo eso).
#[tauri::command]
pub async fn emu_sinopsis(app: AppHandle, id: String, idioma: String, buscar: bool) -> Result<Option<Sinopsis>, String> {
    let b = base(&app)?;
    let p = b.join("sinopsis.json");
    if let Some(s) = sinopsis_red::todas(&p).remove(&id) {
        // «Buscar otra vez» nunca cambia la que escribió la persona.
        if !buscar || s.fuente == "mia" { return Ok(Some(s)) }
    }
    if !buscar {
        return Ok(None);
    }
    let g = { let _uno = CANDADO.lock().unwrap_or_else(|e| e.into_inner()); leer(&b) };
    let j = lista(&g).juegos.into_iter().find(|j| j.id == id).ok_or("Ese juego ya no está en la lista")?;
    let Some((s, firme)) = sinopsis_red::en_internet(&j.nombre, &j.consola, &idioma).await? else { return Ok(None) };
    if !firme {
        return Ok(Some(s));
    }
    fs::create_dir_all(&b).map_err(|e| e.to_string())?;
    sinopsis_red::poner(&p, &id, Some(s), false, escribir)
}

/// La que escribe la persona. Vacía = se quita.
#[tauri::command]
pub async fn emu_sinopsis_guardar(app: AppHandle, id: String, texto: String) -> Result<Option<Sinopsis>, String> {
    let b = base(&app)?;
    let t: String = texto.trim().chars().take(sinopsis_red::TOPE).collect();
    let s = (!t.is_empty()).then(|| Sinopsis::nueva(t, "mia", String::new()));
    aparte(move || {
        fs::create_dir_all(&b).map_err(|e| e.to_string())?;
        sinopsis_red::poner(&b.join("sinopsis.json"), &id, s, true, escribir)
    }).await
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use super::play_disco::pruebas::disco;

    struct Temp(PathBuf);
    impl Temp {
        fn nueva(n: &str) -> Self {
            let d = std::env::temp_dir().join(format!("rex_juegos_{n}_{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(&d).unwrap();
            Temp(d)
        }
        fn poner(&self, r: &str, b: &[u8]) -> String {
            let p = self.0.join(r);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(&p, b).unwrap();
            p.to_string_lossy().into_owned()
        }
        fn ruta(&self, r: &str) -> String {
            self.0.join(r).to_string_lossy().into_owned()
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn sfo(campos: &[(&str, &str)]) -> Vec<u8> {
        let (mut claves, mut datos, mut tabla) = (vec![], vec![], vec![]);
        for (k, v) in campos {
            tabla.extend((claves.len() as u16).to_le_bytes());
            tabla.extend([4, 2]);
            for n in [v.len() as u32 + 1, v.len() as u32 + 1, datos.len() as u32] { tabla.extend(n.to_le_bytes()) }
            claves.extend(k.bytes().chain([0]));
            datos.extend(v.bytes().chain([0]));
        }
        let ini = 20 + tabla.len();
        let mut r = b"\0PSF\x01\x01\0\0".to_vec();
        for n in [ini, ini + claves.len(), campos.len()] { r.extend((n as u32).to_le_bytes()) }
        [r, tabla, claves, datos].concat()
    }

    fn ps2() -> Vec<u8> {
        disco(&[("SYSTEM.CNF", b"BOOT2 = cdrom0:\\SLUS_216.78;1\r\n"), ("SLUS_216.78", b"elf")])
    }

    fn nombres(b: &Biblioteca) -> Vec<(String, String)> {
        let mut v: Vec<_> = b.juegos.iter().map(|j| (j.consola.clone(), j.nombre.clone())).collect();
        v.sort();
        v
    }

    fn par(v: &[(&str, &str)]) -> Vec<(String, String)> {
        v.iter().map(|x| (x.0.into(), x.1.into())).collect()
    }

    #[test]
    fn busca_cada_clase_y_no_pierde_lo_de_la_persona() {
        let t = Temp::nueva("busca");
        let base = t.0.join("app");
        // .cue + .bin, con un .m3u encima.
        let ps1 = disco(&[("SYSTEM.CNF", b"BOOT = cdrom:\\SCUS_944.26;1")]);
        t.poner("j/PS1/Uno.bin", &ps1);
        t.poner("j/PS1/Uno.cue", b"FILE \"Uno.bin\" BINARY\n  TRACK 01 MODE2/2352\n");
        t.poner("j/PS1/Varios (disco 1).bin", &ps1);
        t.poner("j/PS1/Varios (disco 1).cue", b"FILE \"Varios (disco 1).bin\" BINARY\n");
        t.poner("j/PS1/Varios.m3u", b"# discos\nVarios (disco 1).cue\n");
        t.poner("j/Dos_Juego.iso", &ps2());
        t.poner("j/roto.iso", &[7u8; 90_000]);
        t.poner("j/bios/scph1001.bin", &[1u8; 4096]);
        t.poner("j/README.md", b"# hola");
        let mut md = vec![0u8; 0x200];
        md[0x100..0x104].copy_from_slice(b"SEGA");
        t.poner("j/Sonic.md", &md);
        t.poner("j/Mario.sfc", b"rom");
        t.poner("j/PSP/Cerrado.chd", b"MComprHD");
        t.poner("j/ps3/Juego/PS3_GAME/PARAM.SFO", &sfo(&[("TITLE", "FIFA 19"), ("TITLE_ID", "BLES02250")]));
        t.poner("j/ps3/Juego/PS3_GAME/USRDIR/EBOOT.BIN", b"eboot");
        t.poner("j/ps3/Juego/PS3_GAME/ICON0.PNG", b"\x89PNG\r\n\x1a\nicono");
        t.poner("j/ps3/Juego/PS3_GAME/USRDIR/datos.iso", b"no es otro juego");
        t.poner("j/ps4/CUSA00001/eboot.bin", b"eboot4");
        t.poner("j/ps4/CUSA00001/sce_sys/param.sfo", &sfo(&[("TITLE", "Kakarot"), ("TITLE_ID", "CUSA00001")]));
        t.poner("j/ps4/CUSA00001/sce_sys/icon0.png", b"\x89PNG\r\n\x1a\nicono4");

        carpeta(&base, &t.ruta("j"), false).unwrap();
        let b = buscar(&base).unwrap();
        assert_eq!(nombres(&b), par(&[("", "roto"), ("md", "Sonic"), ("ps1", "Uno"), ("ps1", "Varios"), ("ps2", "Dos Juego"), ("ps3", "FIFA 19"), ("ps4", "Kakarot"), ("psp", "Cerrado"), ("snes", "Mario")]));
        let de = |b: &Biblioteca, n: &str| b.juegos.iter().find(|j| j.nombre == n).map(|j| j.id.clone()).unwrap();
        assert_eq!(de(&b, "Dos Juego"), "ps2-SLUS-21678");
        assert!(arte(&base, &de(&b, "FIFA 19")).unwrap().icono.starts_with("data:image/png;base64,"));
        assert!(arte(&base, &de(&b, "Kakarot")).unwrap().icono.starts_with("data:image/png"));
        assert_eq!(arte(&base, &de(&b, "Mario")).unwrap().icono, "");

        // Nombre, consola y portada de la persona mandan, incluso tras buscar y mover el archivo.
        let id = de(&b, "Dos Juego");
        let portada = t.poner("mia.jpg", b"\xff\xd8\xffdatos");
        editar(&base, &id, Cambios { nombre: Some("Mi juego".into()), consola: Some("ps1".into()), portada: Some(portada), jugado: Some(true), ..Default::default() }).unwrap();
        fs::rename(t.ruta("j/Dos_Juego.iso"), t.ruta("j/PS1/Movido.iso")).unwrap();
        let b = buscar(&base).unwrap();
        let j = b.juegos.iter().find(|j| j.id == id).unwrap();
        assert_eq!((j.nombre.as_str(), j.consola.as_str(), j.existe, j.ultima_vez > 0), ("Mi juego", "ps1", true, true));
        assert!(arte(&base, &id).unwrap().icono.starts_with("data:image/jpeg"));
        assert!(editar(&base, &id, Cambios { consola: Some("xbox".into()), ..Default::default() }).is_err());

        // Desaparecido: se queda, marcado. Quitado de la lista: no vuelve a salir.
        fs::remove_file(t.ruta("j/Mario.sfc")).unwrap();
        let b = buscar(&base).unwrap();
        assert!(!b.juegos.iter().find(|j| j.nombre == "Mario").unwrap().existe);
        editar(&base, &id, Cambios { oculto: Some(true), ..Default::default() }).unwrap();
        assert!(buscar(&base).unwrap().juegos.iter().all(|j| j.id != id));
        assert_eq!(carpeta(&base, &t.ruta("j"), true).unwrap().juegos.len(), 0);
        assert!(Path::new(&t.ruta("j/PS1/Uno.cue")).exists());
    }

    #[test]
    fn suelto_y_sin_releer_lo_igual() {
        let t = Temp::nueva("suelto");
        let base = t.0.join("app");
        let iso = t.poner("x/Juego.iso", &ps2());
        assert_eq!(agregar(&base, &iso).unwrap().juegos[0].consola, "ps2");
        // Mismo tamaño y fecha: no se vuelve a abrir.
        let v = leer(&base).juegos[&iso].clone();
        let falsa = Ficha { nombre: "guardado".into(), ..v };
        assert_eq!(de_archivo(Path::new(&iso), Some(&falsa)).unwrap().nombre, "guardado");
        t.poner("x/Juego.iso", &[ps2(), vec![0; 2048]].concat());
        assert_eq!(de_archivo(Path::new(&iso), Some(&falsa)).unwrap().nombre, "Juego");
        assert!(agregar(&base, &t.poner("x/nota.txt", b"hola")).is_err());
        t.poner("x/g/sce_sys/param.sfo", &sfo(&[("TITLE", "Cuatro")]));
        let e = t.poner("x/g/eboot.bin", b"e");
        assert!(agregar(&base, &e).unwrap().juegos.iter().any(|j| j.nombre == "Cuatro" && j.consola == "ps4" && j.propio));
        fs::write(base.join("biblioteca.json"), b"{roto").unwrap();
        assert!(leer(&base).juegos.is_empty() && base.join("biblioteca.json.dañado").exists());
    }

    #[test]
    fn lee_lo_que_anotan_los_emuladores() {
        let t = Temp::nueva("emus");
        let docs = t.0.join("docs");
        fs::create_dir_all(t.0.join("juegos ps2")).unwrap();
        fs::create_dir_all(t.0.join("juegos ps4")).unwrap();
        t.poner("docs/PCSX2/inis/PCSX2.ini", format!("[UI]\nPaths = /no\n[GameList]\nRecursivePaths = {}\nPaths = {}\n", t.ruta("juegos ps2"), t.ruta("no existe")).as_bytes());
        let pc = t.0.join("emus/PCSX2 2.0");
        t.poner("emus/PCSX2 2.0/pcsx2-qt", b"");
        t.poner("emus/PCSX2 2.0/pcsx2-qt.exe", b"");
        assert_eq!(juegos_de("pcsx2", &pc, Some(&docs), None).0, vec![t.ruta("juegos ps2")]);

        t.poner("otros/rpcs3/rpcs3", b"");
        t.poner("otros/rpcs3/rpcs3.exe", b"");
        let iso = t.poner("juego.iso", b"x");
        t.poner("otros/rpcs3/config/games.yml", format!("BLES00001: {iso}\nBLES00002: \"/no/esta\"\nbasura\n").as_bytes());
        t.poner("otros/rpcs3/dev_hdd0/game/NPUB1/PARAM.SFO", &sfo(&[("TITLE", "Digital")]));
        t.poner("otros/rpcs3/dev_hdd0/game/NPUB1/USRDIR/EBOOT.BIN", b"e");
        t.poner("otros/rpcs3/dev_hdd0/game/datos/x", b"");

        let v = detectar(&[(t.0.join("emus"), 2), (t.0.clone(), 2)], Some(&docs), None);
        let r: Vec<_> = v.iter().map(|d| (d.id, d.carpetas.len(), d.juegos.len())).collect();
        assert_eq!(r, vec![("pcsx2", 1, 0), ("rpcs3", 0, 2)]);
        assert_eq!(de_shadps4("[GUI]\ninstallDirs = [\"C:\\\\Juegos\", 'D:\\PS4']\n"), vec!["C:\\Juegos", "D:\\PS4"]);
        assert_eq!(de_games_yml("BLES1: $(EmulatorDir)x", Path::new("/e")), vec!["/e/x"]);
        assert_eq!(del_ini("[Recent]\nFileName0 = a\nMax = 3\n", "Recent", |k| k.starts_with("FileName")), vec!["a"]);
    }

    #[test]
    fn danado_no_rompe() {
        let t = Temp::nueva("danado");
        for (n, b) in [("a.iso", &[0u8; 10][..]), ("b.cso", b"CISO"), ("c.pbp", b"\0PBP"), ("d.cue", b"FILE \"d.cue\""), ("e.cue", b"FILE \"../../etc/passwd\"\nFILE\nFILE \""), ("f.m3u", b"f.m3u\n")] {
            let p = t.poner(n, b);
            let f = de_archivo(Path::new(&p), None).unwrap();
            assert_eq!(f.consola, "", "{n}");
        }
        assert!(nombrados(Path::new(&t.ruta("e.cue"))).is_empty());
        assert!(carpeta(&t.0, "relativa", false).is_err());
    }
}
