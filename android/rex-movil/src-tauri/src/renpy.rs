//! Juegos Ren'Py en el teléfono con Ren'Py Web (el motor oficial compilado para el navegador, MIT).
//!
//! El motor (web/ oficial + motor/ con main.py y renpy/ compilado, 9-18 MB) NO va dentro del APK: se baja
//! una vez (`renpy8-web.zip` o `renpy7-web.zip` de la Release, los arma android.yml desde renpy.org).
//! Ren'Py Web lee el motor Python desde game.zip, así que `preparar` lo mete ahí junto al juego.
//!
//! Ren'Py Web mete todo `game.zip` en la memoria del navegador. Un juego de 1-3 GB no cabe en
//! un teléfono, así que se prepara como lo hace el propio Ren'Py al exportar para la web:
//! - los .rpa se leen por dentro, sin sacarlos (antes hacía falta el doble de espacio y varios minutos);
//! - game.zip lleva solo guiones, fuentes, interfaz (gui/) y sonidos cortos;
//! - imágenes, música, voces y videos se piden uno a uno cuando el juego los usa
//!   (lista `renpyweb_remote_files.txt` + miniatura en `_placeholders/`).
//!
//! Para que aguante en un teléfono: rex_movil.rpy (dentro de game.zip) baja la memoria del motor,
//! rex-renpy.js cuida la página, y lo que el motor compila la primera vez se guarda (`guardar_cache`).
//! Firmado: CAZU
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

/// Carpeta (dentro del juego) con lo preparado para Ren'Py Web.
pub const CARPETA: &str = ".rex_renpy";
/// Sonidos más chicos que esto van dentro de game.zip (efectos cortos: suenan al instante).
const AUDIO_CORTO: u64 = 256 * 1024;
/// Miniatura gris de 1×1: Ren'Py la estira al tamaño real mientras baja la imagen.
const PNG_1X1: [u8; 67] = [
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 0, 0, 0, 0, 58, 126, 155, 85, 0, 0, 0, 10, 73, 68, 65, 84, 120, 156, 99, 48, 0, 0, 0, 50, 0, 49, 105, 200, 152, 250, 0, 0, 0, 0,
    73, 69, 78, 68, 174, 66, 96, 130,
];

/// Imágenes de gui/ más grandes que esto se piden aparte (hay juegos con cientos de MB ahí).
const GUI_GRANDE: u64 = 600 * 1024;
/// Ajustes de REX para el motor (memoria y partida automática).
const AJUSTES: &str = include_str!("../recursos/rex_movil.rpy");
/// Lo que va antes del motor en la página.
pub const JS: &str = include_str!("../recursos/rex-renpy.js");
/// Subirlo cuando cambie la forma de preparar: los juegos ya preparados se rehacen solos.
const PREPARACION: u32 = 2;

/// ¿Es un juego Ren'Py? (carpeta game/ con guiones o archivos .rpa, o la carpeta renpy/).
pub fn es_renpy(raiz: &Path) -> bool {
    let game = raiz.join("game");
    if !game.is_dir() {
        return false;
    }
    raiz.join("renpy").is_dir()
        || fs::read_dir(&game).ok().is_some_and(|d| {
            d.flatten().any(|e| {
                let n = e.file_name().to_string_lossy().to_lowercase();
                n.ends_with(".rpa") || n.ends_with(".rpyc") || n.ends_with(".rpy")
            })
        })
}

/// Versión grande de Ren'Py del juego: 7 (Python 2, también sirve para 6.x) u 8 (Python 3).
pub fn mayor(raiz: &Path) -> u8 {
    let leer = |p: &str| fs::read_to_string(raiz.join(p)).unwrap_or_default();
    let numero = |t: &str, clave: &str| -> Option<u8> {
        let i = t.find(clave)? + clave.len();
        let resto = t[i..].trim_start().trim_start_matches('=').trim_start().trim_start_matches("VersionTuple").trim_start_matches(|c: char| c == ' ' || c == 'u' || c == '(' || c == '\'' || c == '"');
        resto.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
    };
    let init = leer("renpy/__init__.py");
    let v = numero(&format!("\n{}", leer("renpy/vc_version.py")), "\nversion =").or_else(|| {
        // 7.5 y 8.0 traen las dos (if PY2: 7.5 … else: 8.0): no dice cuál es.
        let (a, b) = (numero(&init, "version_tuple"), init.rfind("version_tuple = ").and_then(|i| numero(&init[i..], "version_tuple")));
        a.filter(|_| a == b)
    });
    if let Some(n) = v {
        return if n >= 8 { 8 } else { 7 };
    }
    // Si no: las librerías que trae para el PC, y el caché de Python del juego.
    let nombres = |p: &str| -> Vec<String> { fs::read_dir(raiz.join(p)).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect()).unwrap_or_default() };
    let (lib, cache) = (nombres("lib"), nombres("game/cache"));
    if lib.iter().any(|n| n.starts_with("py3-")) || cache.iter().any(|n| n.starts_with("bytecode-3") || n == "py3analysis.rpyb") {
        return 8;
    }
    // Ren'Py 6 y 7 usaban carpetas como «windows-i686» o «py2-…» y un solo «bytecode.rpyb».
    let py2 = lib.iter().any(|n| n.starts_with("py2-") || n.starts_with("windows-") || n.starts_with("linux-") || n == "pythonlib2.7")
        || cache.iter().any(|n| n.starts_with("bytecode-2") || n == "bytecode.rpyb" || n == "pyanalysis.rpyb");
    if py2 {
        7
    } else {
        8
    }
}

pub fn modulo_de(raiz: &Path) -> &'static crate::easyrpg::Modulo {
    if mayor(raiz) == 7 {
        &crate::easyrpg::RENPY7
    } else {
        &crate::easyrpg::RENPY8
    }
}

pub fn game_zip(web: &Path) -> PathBuf {
    web.join(CARPETA).join("game.zip")
}

/* ------------------------------------------------------------------ */
/* Archivos .rpa                                                      */
/* ------------------------------------------------------------------ */

/// (nombre, inicio, largo, prefijo) de cada archivo dentro de un .rpa (RPA-2.0, 3.0 y 3.2).
pub fn indice_rpa(f: &mut fs::File) -> Result<Vec<(String, u64, u64, Vec<u8>)>, String> {
    let mut cab = vec![0u8; 128];
    let n = f.read(&mut cab).map_err(|e| e.to_string())?;
    cab.truncate(n);
    let linea = cab.split(|&b| b == b'\n').next().unwrap_or(&[]);
    let linea = String::from_utf8_lossy(linea).to_string();
    let partes: Vec<&str> = linea.split_whitespace().collect();
    let hex = |s: &str| u64::from_str_radix(s, 16).ok();
    // Dónde está el índice y con qué llave, según la versión.
    let candidatos: Vec<(u64, u64)> = match partes.first().copied() {
        Some("RPA-2.0") => partes.get(1).and_then(|s| hex(s)).map(|o| vec![(o, 0)]).unwrap_or_default(),
        Some("RPA-3.0") | Some("RPA-3.2") => {
            // 3.0: «desplazamiento llave»; 3.2 trae un dato más antes o después: se prueban las dos.
            let mut v = vec![];
            for i in 1..partes.len() {
                if let Some(o) = hex(partes[i]) {
                    let llave = partes[i + 1..].iter().filter_map(|s| hex(s)).fold(0, |a, b| a ^ b);
                    v.push((o, llave));
                }
            }
            v
        }
        _ => return Err(format!("Formato de archivo .rpa no conocido ({})", partes.first().unwrap_or(&"?"))),
    };
    let largo = f.metadata().map(|m| m.len()).unwrap_or(0);
    for (desde, llave) in candidatos {
        if desde == 0 || desde >= largo {
            continue;
        }
        let mut comp = vec![];
        // Con tope: un candidato equivocado (3.2) o un .rpa dañado no llena la memoria del teléfono.
        if f.seek(SeekFrom::Start(desde)).and_then(|_| (&mut *f).take(256 << 20).read_to_end(&mut comp)).is_err() {
            continue;
        }
        let mut crudo = vec![];
        if flate2::read::ZlibDecoder::new(&comp[..]).take(512 << 20).read_to_end(&mut crudo).is_err() {
            continue;
        }
        let Ok(v) = serde_pickle::value_from_slice(&crudo, serde_pickle::DeOptions::new().replace_unresolved_globals()) else { continue };
        let serde_pickle::Value::Dict(d) = v else { continue };
        let mut r = vec![];
        for (k, val) in d {
            let nombre = match k {
                serde_pickle::HashableValue::String(s) => s,
                serde_pickle::HashableValue::Bytes(b) => String::from_utf8_lossy(&b).into_owned(),
                _ => continue,
            };
            let lista = match val {
                serde_pickle::Value::List(l) | serde_pickle::Value::Tuple(l) => l,
                _ => continue,
            };
            // Normalmente una sola parte; si hay varias, se usa la primera (como Ren'Py).
            let Some(serde_pickle::Value::List(t) | serde_pickle::Value::Tuple(t)) = lista.into_iter().next() else { continue };
            let num = |v: Option<&serde_pickle::Value>| match v {
                Some(serde_pickle::Value::I64(n)) => Some(*n as u64),
                Some(serde_pickle::Value::Int(n)) => n.to_string().parse::<u64>().ok(),
                _ => None,
            };
            let (Some(o), Some(l)) = (num(t.first()), num(t.get(1))) else { continue };
            let prefijo = match t.get(2) {
                Some(serde_pickle::Value::Bytes(b)) => b.clone(),
                // Python 2 guardaba el prefijo como texto latin-1.
                Some(serde_pickle::Value::String(s)) => s.chars().map(|c| c as u32 as u8).collect(),
                _ => vec![],
            };
            r.push((nombre.replace('\\', "/"), o ^ llave, l ^ llave, prefijo));
        }
        return Ok(r);
    }
    Err("No pude leer el índice del archivo .rpa".into())
}

/// De dónde sale un archivo del juego: suelto o dentro de un .rpa (con su trozo inicial, que va en el índice).
#[derive(Clone, Debug)]
pub struct Fuente {
    pub archivo: PathBuf,
    pub desde: u64,
    pub largo: u64,
    pub prefijo: Vec<u8>,
}

impl Fuente {
    pub fn tam(&self) -> u64 {
        self.largo + self.prefijo.len() as u64
    }

    /// `n` bytes desde `ini` (contando el prefijo).
    pub fn leer(&self, ini: u64, n: u64) -> std::io::Result<Vec<u8>> {
        let pre = self.prefijo.len() as u64;
        let n = n.min(self.tam().saturating_sub(ini));
        let mut v = Vec::with_capacity(n as usize);
        if ini < pre {
            v.extend_from_slice(&self.prefijo[ini as usize..(ini + n).min(pre) as usize]);
        }
        let falta = n - v.len() as u64;
        if falta > 0 {
            let mut f = fs::File::open(&self.archivo)?;
            f.seek(SeekFrom::Start(self.desde + ini.max(pre) - pre))?;
            f.take(falta).read_to_end(&mut v)?;
        }
        if v.len() as u64 != n {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        Ok(v)
    }

    pub fn todo(&self) -> std::io::Result<Vec<u8>> {
        self.leer(0, self.tam())
    }
}

/// Lo que hay dentro de los .rpa del juego y los .rpa que no se pudieron leer.
/// Igual que Ren'Py: si un archivo está en dos, gana el .rpa de nombre mayor (así funcionan los parches).
pub fn en_rpa(web: &Path) -> (BTreeMap<String, Fuente>, Vec<PathBuf>) {
    let game = web.join("game");
    let (mut rpas, mut m, mut raros) = (vec![], BTreeMap::new(), vec![]);
    recorrer(&game, &game, &mut |rel, p| {
        if rel.to_lowercase().ends_with(".rpa") {
            rpas.push((rel[..rel.len() - 4].to_string(), p.to_path_buf()));
        }
    });
    rpas.sort();
    for (_, rpa) in rpas.into_iter().rev() {
        let Ok((indice, total)) = fs::File::open(&rpa).map_err(|e| e.to_string()).and_then(|mut f| Ok((indice_rpa(&mut f)?, f.metadata().map(|m| m.len()).unwrap_or(0)))) else {
            raros.push(rpa);
            continue;
        };
        for (nombre, desde, largo, prefijo) in indice {
            let largo = largo.saturating_sub(prefijo.len() as u64);
            let normal = Path::new(&nombre).components().all(|c| matches!(c, std::path::Component::Normal(_)));
            if normal && desde.checked_add(largo).is_some_and(|fin| fin <= total) {
                m.entry(nombre).or_insert(Fuente { archivo: rpa.clone(), desde, largo, prefijo });
            }
        }
    }
    (m, raros)
}

/* ------------------------------------------------------------------ */
/* Preparar game.zip                                                  */
/* ------------------------------------------------------------------ */

#[derive(Clone, Copy, PartialEq, Debug)]
enum Clase {
    Zip,
    Imagen,
    Musica,
    Voz,
    Video,
}

fn clase(rel: &str, tam: u64) -> Clase {
    let baja = rel.to_lowercase();
    let ext = baja.rsplit('.').next().unwrap_or("");
    match ext {
        // La interfaz se usa siempre: dentro del zip, como hace Ren'Py.
        "jpg" | "jpeg" | "png" | "webp" | "avif" if !baja.starts_with("gui/") || tam > GUI_GRANDE => Clase::Imagen,
        "wav" | "mp2" | "mp3" | "ogg" | "opus" | "flac" | "m4a" => {
            if baja.starts_with("voice/") || baja.contains("/voice/") {
                Clase::Voz
            } else if tam > AUDIO_CORTO {
                Clase::Musica
            } else {
                Clase::Zip
            }
        }
        "ogv" | "webm" | "mp4" | "mkv" | "avi" | "mpg" | "mpeg" => Clase::Video,
        _ => Clase::Zip,
    }
}

/// Lo que Ren'Py no usa: dentro de game.zip solo ocuparía memoria.
fn sobra(rel: &str) -> bool {
    let n = rel.to_lowercase();
    n.starts_with("saves/")
        || n == "renpyweb_remote_files.txt"
        || [".rextmp", ".rpa", ".psd", ".xcf", ".kra", ".clip", ".sai", ".blend", ".7z", ".rar", ".exe", ".dll", ".so", ".dylib", ".bak", ".rpy~", ".rpyb"].iter().any(|e| n.ends_with(e))
}

/// ¿El guion compilado (.rpyc) es de este .rpy? Ren'Py guarda al final el MD5 del .rpy, desde la 8.4 con una
/// fecha pegada («_2025-07-06») que cambia entre versiones. Si no coincide con la SUYA, recompila todo el juego
/// en cada arranque: en un teléfono son minutos. Si es el mismo guion, basta con llevar el .rpyc.
fn compilado_al_dia(rpy: &[u8], rpyc: &[u8]) -> bool {
    use md5::{Digest, Md5};
    let Some(fin) = rpyc.len().checked_sub(16).map(|i| &rpyc[i..]) else { return false };
    let base = Md5::new_with_prefix(rpy);
    if base.clone().finalize().as_slice() == fin {
        return true;
    }
    // Ren'Py 7 leía el texto con los saltos de línea de Windows ya cambiados.
    if rpy.contains(&b'\r') {
        let t: Vec<u8> = rpy.iter().enumerate().filter(|(i, b)| !(**b == b'\r' && rpy.get(i + 1) == Some(&b'\n'))).map(|(_, b)| *b).collect();
        if Md5::digest(&t).as_slice() == fin {
            return true;
        }
    }
    (2023..=2030).any(|a| (1..=12).any(|m| (1..=31).any(|d| base.clone().chain_update(format!("_{a}-{m:02}-{d:02}")).finalize().as_slice() == fin)))
}

/// Cambia si cambia cualquier archivo del juego (traducir, editar, actualizar), el motor o la forma de preparar.
fn firma(web: &Path, motor: &Path) -> String {
    let dato = |p: &Path| fs::metadata(p).ok().map(|m| (m.len(), m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis())));
    let (mut n, mut bytes, mut fecha) = (0u64, 0u64, 0u128);
    let game = web.join("game");
    recorrer(&game, &game, &mut |rel, p| {
        if sobra(rel) && !rel.to_lowercase().ends_with(".rpa") {
            return;
        }
        if let Some((b, t)) = dato(p) {
            n += 1;
            bytes += b;
            fecha = fecha.max(t);
        }
    });
    let motor = dato(&motor.join("main.py")).unwrap_or_default();
    format!("{PREPARACION} {n} {bytes} {fecha} {} {}", motor.0, motor.1)
}

fn archivo_firma(web: &Path) -> PathBuf {
    web.join(CARPETA).join("firma.txt")
}

/// ¿Ya está preparado y nada cambió desde entonces?
pub fn listo(web: &Path, motor: &Path) -> bool {
    game_zip(web).is_file() && fs::read_to_string(archivo_firma(web)).is_ok_and(|f| f == firma(web, motor))
}

/* Lo que el motor compiló en el primer arranque (game/cache/…): llega por trozos desde rex-renpy.js. */

fn dir_cache(web: &Path) -> PathBuf {
    web.join(CARPETA).join("cache")
}

/// «i/total/ruta(base64)/datos(base64)», y al final «listo».
pub fn guardar_cache(x: &str, llegando: &mut Vec<u8>, web: &Path) -> Result<(), String> {
    use base64::Engine;
    let nueva = web.join(CARPETA).join("cache_nueva");
    if x == "listo" {
        let _ = fs::remove_dir_all(dir_cache(web));
        return fs::rename(nueva, dir_cache(web)).map_err(|e| e.to_string());
    }
    let p: Vec<&str> = x.split('/').collect();
    let [i, total, r, d] = p[..] else { return Err("trozo no válido".into()) };
    let dec = |x: &str| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(x).map_err(|e| e.to_string());
    let (i, total): (u32, u32) = (i.parse().map_err(|_| "trozo no válido")?, total.parse().map_err(|_| "trozo no válido")?);
    if i == 0 {
        llegando.clear();
    }
    llegando.extend(dec(d)?);
    if llegando.len() > 32 << 20 {
        llegando.clear();
        return Err("demasiado grande".into());
    }
    if i + 1 == total {
        let b = std::mem::take(llegando);
        let r = String::from_utf8(dec(r)?).map_err(|e| e.to_string())?;
        if !crate::intercambio::ruta_ok(&r) || ![".rpyb", ".rpyc", ".rpymc"].iter().any(|e| r.ends_with(e)) {
            return Err("no es del motor".into());
        }
        let p = nueva.join(&r);
        fs::create_dir_all(p.parent().unwrap_or(&nueva)).and_then(|_| fs::write(p, b)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Suma a game.zip lo compilado que llegó en la partida anterior (el motor lo revisa: si no sirve, lo rehace).
pub fn juntar_cache(web: &Path) -> Result<(), String> {
    let (dir, marca) = (dir_cache(web), web.join(CARPETA).join("cache_puesta"));
    if !dir.is_dir() || marca.is_file() {
        return Ok(());
    }
    let ef = archivo_firma(web);
    let f = fs::read_to_string(&ef).map_err(|e| e.to_string())?;
    // Sin firma mientras se escribe: si se corta aquí, la próxima vez se prepara de nuevo.
    fs::remove_file(&ef).map_err(|e| e.to_string())?;
    let zip = fs::File::options().read(true).write(true).open(game_zip(web)).map_err(|e| e.to_string())?;
    let mut z = zip::ZipWriter::new_append(zip).map_err(|e| e.to_string())?;
    meter_cache(&mut z, web)?;
    z.finish().map_err(|e| e.to_string())?;
    fs::write(marca, b"").and_then(|_| fs::write(ef, f)).map_err(|e| e.to_string())
}

fn meter_cache<W: Write + Seek>(z: &mut zip::ZipWriter<W>, web: &Path) -> Result<(), String> {
    let dir = dir_cache(web);
    let mut l = vec![];
    recorrer(&dir, &dir, &mut |rel, p| l.push((rel.to_string(), p.to_path_buf())));
    for (rel, p) in l {
        z.start_file(format!("game/{rel}"), comprimido()).map_err(|e| e.to_string())?;
        z.write_all(&fs::read(p).map_err(|e| e.to_string())?).map_err(|e| format!("No hay espacio: {e}"))?;
    }
    Ok(())
}

/// Lo que la página necesita saber: tamaño de game.zip y si ya lleva lo compilado.
pub fn datos(web: &Path) -> serde_json::Value {
    let m = fs::metadata(game_zip(web)).ok();
    let v = m.as_ref().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
    serde_json::json!({ "zip": m.map_or(0, |m| m.len()), "v": v, "mayor": mayor(web), "cache": web.join(CARPETA).join("cache_puesta").is_file() })
}

fn comprimido() -> zip::write::SimpleFileOptions {
    zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)
}

#[derive(Debug, Default)]
pub struct Resumen {
    pub en_zip: usize,
    pub a_pedido: usize,
    pub mb_zip: u64,
}

/// Prepara el juego para Ren'Py Web (la primera vez y cuando cambian sus archivos). `motor` = carpeta motor/ del módulo
/// (main.py y renpy/ en .pyc: Ren'Py Web los lee de game.zip, no vienen en renpy.data). `avance(hechos, total, archivo)`: cuenta archivos.
pub fn preparar(web: &Path, motor: &Path, mut avance: impl FnMut(u64, u64, &str)) -> Result<Resumen, String> {
    if !motor.join("main.py").is_file() {
        return Err("Al módulo de Ren'Py le faltan piezas: bórralo y vuelve a bajarlo.".into());
    }
    let game = web.join("game");
    // 1) Todos los archivos: los de los .rpa y, por encima, los sueltos (Ren'Py los prefiere).
    let (dentro, raros) = en_rpa(web);
    let mut todos: BTreeMap<String, Fuente> = BTreeMap::new();
    for (rel, f) in dentro {
        // Los guiones en texto y las opciones se sacan: el traductor, «Archivos» y las partidas los buscan sueltos.
        let baja = rel.to_lowercase();
        let p = game.join(&rel);
        if (baja.ends_with(".rpy") || baja == "options.rpyc") && !p.exists() {
            let b = f.todo().map_err(|e| format!("No pude leer {rel}: {e}"))?;
            fs::create_dir_all(p.parent().unwrap_or(&game)).and_then(|_| fs::write(&p, b)).map_err(|e| format!("No hay espacio o permiso: {e}"))?;
        }
        if !sobra(&rel) {
            todos.insert(rel, f);
        }
    }
    recorrer(&game, &game, &mut |rel, p| {
        // Un .rpa que REX no sabe leer va entero (más memoria, pero puede jugar).
        if !sobra(rel) || raros.iter().any(|r| r == p) {
            todos.insert(rel.to_string(), Fuente { archivo: p.to_path_buf(), desde: 0, largo: fs::metadata(p).map(|m| m.len()).unwrap_or(0), prefijo: vec![] });
        }
    });
    // 2) Guion en texto y compilado del mismo guion: solo el compilado.
    let guiones: Vec<String> = todos.keys().filter(|r| r.ends_with(".rpy") || r.ends_with(".rpym")).cloned().collect();
    for r in guiones {
        let Some(c) = todos.get(&format!("{r}c")) else { continue };
        let (Ok(a), Ok(b)) = (todos[&r].todo(), c.todo()) else { continue };
        todos.remove(&if compilado_al_dia(&a, &b) { r } else { format!("{r}c") });
    }
    let dir = web.join(CARPETA);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let _ = fs::remove_file(archivo_firma(web));
    // Lo compilado era de los archivos de antes: el motor lo rehace en el próximo arranque.
    let _ = fs::remove_dir_all(dir_cache(web));
    let _ = fs::remove_dir_all(dir.join("cache_nueva"));
    let _ = fs::remove_file(dir.join("cache_puesta"));
    let tmp = dir.join("game.zip.part");
    let mut z = zip::ZipWriter::new(fs::File::create(&tmp).map_err(|e| format!("No hay espacio o permiso: {e}"))?);
    let guardar = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).large_file(false);
    let comprimir = comprimido();
    let mut remotos: BTreeMap<String, String> = BTreeMap::new();
    let mut carpetas = std::collections::BTreeSet::new();
    let mut r = Resumen::default();
    // El motor de Ren'Py (mismo número de versión que renpy.wasm).
    let mut del_motor: Vec<(String, PathBuf)> = vec![];
    recorrer(motor, motor, &mut |rel, p| del_motor.push((rel.to_string(), p.to_path_buf())));
    let (del_juego, mut toca) = (todos.len() as u64, crate::juegos::cada_rato());
    let (motor_n, total) = (del_motor.len() as u64, del_motor.len() as u64 + del_juego);
    for (i, (rel, p)) in del_motor.into_iter().enumerate() {
        if toca() { avance(i as u64, total, &rel) }
        z.start_file(rel, comprimir).map_err(|e| e.to_string())?;
        let mut f = fs::File::open(p).map_err(|e| e.to_string())?;
        std::io::copy(&mut f, &mut z).map_err(|e| format!("No hay espacio: {e}"))?;
    }
    for (i, (rel, f)) in todos.iter().enumerate() {
        if toca() { avance(motor_n + i as u64, total, rel) }
        let c = clase(rel, f.tam());
        let meta = match c {
            Clase::Imagen => medida(f).map(|d| format!("image {},{}", d.width, d.height)),
            Clase::Musica => Some("music -".into()),
            Clase::Voz => Some("voice -".into()),
            Clase::Video => Some("video -".into()),
            Clase::Zip => None,
        };
        match meta {
            Some(m) => {
                if c == Clase::Imagen {
                    z.start_file(format!("_placeholders/{rel}"), guardar).map_err(|e| e.to_string())?;
                    z.write_all(&PNG_1X1).map_err(|e| e.to_string())?;
                }
                // Ren'Py Web escribe lo que baja en game/<carpeta>/: la carpeta tiene que existir en el zip.
                let mut carpeta = Path::new(rel.as_str()).parent();
                while let Some(c) = carpeta.filter(|c| !c.as_os_str().is_empty()) {
                    let n = format!("game/{}/", c.to_string_lossy().replace('\\', "/"));
                    if carpetas.insert(n.clone()) {
                        z.add_directory(n, guardar).map_err(|e| e.to_string())?;
                    }
                    carpeta = c.parent();
                }
                remotos.insert(rel.clone(), m);
                r.a_pedido += 1;
            }
            None => {
                let ext = rel.rsplit('.').next().unwrap_or("").to_lowercase();
                let ya_comprimido = matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "avif" | "ogg" | "opus" | "mp3" | "rpa" | "zip" | "ttf" | "otf");
                z.start_file(format!("game/{rel}"), if ya_comprimido { guardar } else { comprimir }).map_err(|e| e.to_string())?;
                let mut a = fs::File::open(&f.archivo).map_err(|e| e.to_string())?;
                a.seek(SeekFrom::Start(f.desde)).map_err(|e| e.to_string())?;
                z.write_all(&f.prefijo).map_err(|e| format!("No hay espacio: {e}"))?;
                std::io::copy(&mut a.take(f.largo), &mut z).map_err(|e| format!("No hay espacio: {e}"))?;
                r.en_zip += 1;
            }
        }
    }
    let mut lista = String::new();
    for (f, m) in &remotos {
        lista.push_str(f);
        lista.push('\n');
        lista.push_str(m);
        lista.push('\n');
    }
    z.start_file("game/renpyweb_remote_files.txt", comprimir).map_err(|e| e.to_string())?;
    z.write_all(lista.as_bytes()).map_err(|e| e.to_string())?;
    z.start_file("game/rex_movil_cazu.rpy", comprimir).map_err(|e| e.to_string())?;
    z.write_all(AJUSTES.as_bytes()).map_err(|e| e.to_string())?;
    z.finish().map_err(|e| format!("No hay espacio: {e}"))?;
    r.mb_zip = fs::metadata(&tmp).map(|m| m.len() / 1_048_576).unwrap_or(0);
    fs::rename(&tmp, game_zip(web)).map_err(|e| e.to_string())?;
    fs::write(archivo_firma(web), firma(web, motor)).map_err(|e| e.to_string())?;
    Ok(r)
}

/// Ancho y alto sin abrir la imagen entera (casi siempre está en los primeros 64 KB).
fn medida(f: &Fuente) -> Option<imagesize::ImageSize> {
    f.leer(0, 64 << 10).ok().and_then(|b| imagesize::blob_size(&b).ok()).or_else(|| imagesize::blob_size(&f.todo().ok()?).ok())
}

fn recorrer(base: &Path, d: &Path, f: &mut dyn FnMut(&str, &Path)) {
    let Ok(rd) = fs::read_dir(d) else { return };
    let mut v: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    v.sort();
    for p in v {
        if p.is_dir() {
            recorrer(base, &p, f);
        } else if let Ok(r) = p.strip_prefix(base) {
            f(&r.to_string_lossy().replace('\\', "/"), &p);
        }
    }
}

#[derive(serde::Serialize, Clone)]
struct Avance {
    hechos: u64,
    total: u64,
    archivo: String,
}

/// Prepara un juego Ren'Py (solo la primera vez). Va aparte de juego_abrir porque tarda.
#[tauri::command]
pub async fn juego_preparar_renpy(app: AppHandle, id: String) -> Result<(), String> {
    let j = crate::juegos::buscar_juego(&app, &id)?;
    let web = PathBuf::from(j.web);
    let motor = crate::easyrpg::dir_de(&app, modulo_de(&web))?.join("motor");
    if listo(&web, &motor) {
        return Ok(());
    }
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        preparar(&web, &motor, |hechos, total, archivo| {
            let _ = a.emit("renpy-avance", Avance { hechos, total, archivo: archivo.into() });
        })
        .map(|_| ())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_renpy_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    /// RPA-3.0 de verdad, hecho con Python 3 (pickle protocolo 2, como Ren'Py 8):
    /// {"script.rpyc": [(51^k, 5^k, b"")], "images/bg.png": [(56^k, 67^k, b"")]}, llave 0x42424242.
    fn rpa_de_prueba() -> Vec<u8> {
        let llave: u64 = 0x4242_4242;
        let mut datos = b"RPA-3.0 XXXXXXXXXXXXXXXX 42424242\n".to_vec();
        let ini_a = datos.len() as u64;
        datos.extend_from_slice(b"hola!");
        let ini_b = datos.len() as u64;
        datos.extend_from_slice(&PNG_1X1);
        let mut d = BTreeMap::new();
        let ent = |o: u64, l: u64| serde_pickle::Value::List(vec![serde_pickle::Value::Tuple(vec![serde_pickle::Value::I64((o ^ llave) as i64), serde_pickle::Value::I64((l ^ llave) as i64), serde_pickle::Value::Bytes(vec![])])]);
        d.insert(serde_pickle::HashableValue::String("script.rpyc".into()), ent(ini_a, 5));
        d.insert(serde_pickle::HashableValue::String("images/bg.png".into()), ent(ini_b, PNG_1X1.len() as u64));
        let p = serde_pickle::value_to_vec(&serde_pickle::Value::Dict(d), serde_pickle::SerOptions::new()).unwrap();
        let mut zc = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::default());
        zc.write_all(&p).unwrap();
        let indice = zc.finish().unwrap();
        let off = datos.len() as u64;
        datos.extend_from_slice(&indice);
        let h = format!("{off:016x}");
        datos[8..24].copy_from_slice(h.as_bytes());
        datos
    }

    #[test]
    fn reconoce_renpy_y_version() {
        let d = tmp("ver");
        fs::create_dir_all(d.join("game")).unwrap();
        fs::write(d.join("game/script.rpyc"), b"x").unwrap();
        assert!(es_renpy(&d));
        assert_eq!(mayor(&d), 8);
        fs::create_dir_all(d.join("renpy")).unwrap();
        fs::write(d.join("renpy/__init__.py"), "version_tuple = (7, 4, 11, vc_version)").unwrap();
        assert_eq!(mayor(&d), 7);
        fs::write(d.join("renpy/vc_version.py"), "version = '8.3.4.24120703'").unwrap();
        assert_eq!(mayor(&d), 8);
        assert!(!es_renpy(&tmp("vacio")));
    }

    #[test]
    fn saca_rpa_y_arma_game_zip_liviano() {
        let d = tmp("prep");
        let g = d.join("game");
        fs::create_dir_all(g.join("gui")).unwrap();
        fs::create_dir_all(g.join("audio")).unwrap();
        fs::write(g.join("archive.rpa"), rpa_de_prueba()).unwrap();
        fs::write(g.join("gui/boton.png"), PNG_1X1).unwrap();
        fs::write(g.join("audio/tema.ogg"), vec![0u8; (AUDIO_CORTO + 1) as usize]).unwrap();
        fs::write(g.join("audio/clic.ogg"), b"corto").unwrap();
        let m = d.join("motor");
        fs::create_dir_all(m.join("renpy")).unwrap();
        fs::write(m.join("main.py"), b"#").unwrap();
        fs::write(m.join("renpy/__init__.pyc"), b"x").unwrap();
        let r = preparar(&d, &m, |_, _, _| {}).unwrap();
        assert!(g.join("archive.rpa").exists() && !g.join("images").exists(), "el .rpa se lee sin sacarlo");
        let (dentro, raros) = en_rpa(&d);
        assert!(raros.is_empty());
        assert_eq!(dentro["script.rpyc"].todo().unwrap(), b"hola!");
        assert_eq!(dentro["images/bg.png"].todo().unwrap(), PNG_1X1);
        assert_eq!((r.en_zip, r.a_pedido), (3, 2));
        let mut z = zip::ZipArchive::new(fs::File::open(game_zip(&d)).unwrap()).unwrap();
        let nombres: Vec<String> = z.file_names().map(String::from).collect();
        for n in ["main.py", "renpy/__init__.pyc", "game/script.rpyc", "game/gui/boton.png", "game/audio/clic.ogg", "_placeholders/images/bg.png", "game/images/", "game/renpyweb_remote_files.txt"] {
            assert!(nombres.contains(&n.to_string()), "falta {n}: {nombres:?}");
        }
        assert!(!nombres.iter().any(|n| n == "game/images/bg.png" || n == "game/audio/tema.ogg"));
        let mut lista = String::new();
        z.by_name("game/renpyweb_remote_files.txt").unwrap().read_to_string(&mut lista).unwrap();
        assert_eq!(lista, "audio/tema.ogg\nmusic -\nimages/bg.png\nimage 1,1\n");
        drop(z);

        // Lo compilado en el celular entra en game.zip una sola vez y se olvida si el juego cambia.
        use base64::Engine;
        let b64 = |b: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b);
        let mut trozos = vec![];
        assert!(guardar_cache(&format!("0/1/{}/{}", b64(b"../fuera.rpyb"), b64(b"x")), &mut trozos, &d).is_err());
        guardar_cache(&format!("0/2/{}/{}", b64(b"cache/screens.rpyb"), b64(b"ho")), &mut trozos, &d).unwrap();
        guardar_cache(&format!("1/2/{}/{}", b64(b"cache/screens.rpyb"), b64(b"la")), &mut trozos, &d).unwrap();
        guardar_cache("listo", &mut trozos, &d).unwrap();
        assert!(listo(&d, &m));
        juntar_cache(&d).unwrap();
        juntar_cache(&d).unwrap();
        assert!(listo(&d, &m));
        let mut z = zip::ZipArchive::new(fs::File::open(game_zip(&d)).unwrap()).unwrap();
        let mut b = String::new();
        z.by_name("game/cache/screens.rpyb").unwrap().read_to_string(&mut b).unwrap();
        assert_eq!(b, "hola");
        fs::write(g.join("traduccion.rpy"), b"# otra").unwrap();
        assert!(!listo(&d, &m), "una traducción nueva obliga a preparar otra vez");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn el_ultimo_rpa_por_nombre_manda() {
        let d = tmp("orden");
        let g = d.join("game");
        fs::create_dir_all(&g).unwrap();
        let bueno = rpa_de_prueba();
        let mut parche = bueno.clone();
        let i = parche.windows(5).position(|v| v == b"hola!").unwrap();
        parche[i..i + 5].copy_from_slice(b"nuevo");
        fs::write(g.join("archive.rpa"), bueno).unwrap();
        fs::write(g.join("patch.rpa"), parche).unwrap();
        fs::write(g.join("roto.rpa"), b"otra cosa").unwrap();
        let (dentro, raros) = en_rpa(&d);
        assert_eq!(dentro["script.rpyc"].todo().unwrap(), b"nuevo");
        assert_eq!(raros, vec![g.join("roto.rpa")]);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn reconoce_lo_compilado_del_mismo_guion() {
        use md5::{Digest, Md5};
        let rpyc = |t: &[u8]| [b"RENPY RPC2".to_vec(), Md5::digest(t).to_vec()].concat();
        assert!(compilado_al_dia(b"a\nb", &rpyc(b"a\nb")));
        assert!(compilado_al_dia(b"a\r\nb", &rpyc(b"a\nb")));
        assert!(compilado_al_dia(b"a", &rpyc(b"a_2025-07-06")));
        assert!(!compilado_al_dia(b"a", &rpyc(b"b")) && !compilado_al_dia(b"a", b""));
    }
}
