//! Juegos Ren'Py en el teléfono con Ren'Py Web (el motor oficial compilado para el navegador, MIT).
//!
//! El motor (web/ oficial + motor/ con main.py y renpy/ compilado, 9-18 MB) NO va dentro del APK: se baja
//! una vez (`renpy8-web.zip` o `renpy7-web.zip` de la Release, los arma android.yml desde renpy.org).
//! Ren'Py Web lee el motor Python desde game.zip, así que `preparar` lo mete ahí junto al juego.
//!
//! Ren'Py Web mete todo `game.zip` en la memoria del navegador. Un juego de 1-3 GB no cabe en
//! un teléfono, así que se prepara como lo hace el propio Ren'Py al exportar para la web:
//! - se sacan los archivos de los .rpa a la carpeta game/ (y se borra el .rpa, es la copia de REX);
//! - game.zip lleva solo guiones, fuentes, interfaz (gui/) y sonidos cortos;
//! - imágenes, música, voces y videos se piden uno a uno cuando el juego los usa
//!   (lista `renpyweb_remote_files.txt` + miniatura en `_placeholders/`).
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
        let resto = t[i..].trim_start_matches(|c: char| c == ' ' || c == '=' || c == '(' || c == '\'' || c == '"');
        resto.split(|c: char| !c.is_ascii_digit()).next()?.parse().ok()
    };
    let v = numero(&leer("renpy/vc_version.py"), "version").or_else(|| numero(&leer("renpy/__init__.py"), "version_tuple"));
    match v {
        Some(n) if n >= 8 => 8,
        Some(_) => 7,
        // Sin la carpeta renpy/: el caché de Python del juego dice la versión.
        None => {
            let py2 = fs::read_dir(raiz.join("game/cache")).ok().is_some_and(|d| d.flatten().any(|e| e.file_name().to_string_lossy().starts_with("bytecode-2")));
            if py2 {
                7
            } else {
                8
            }
        }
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

/// Saca los archivos de un .rpa en `game/` (sin pisar los que ya están sueltos, que Ren'Py prefiere).
fn sacar_rpa(rpa: &Path, game: &Path, mut avance: impl FnMut()) -> Result<(), String> {
    let mut f = fs::File::open(rpa).map_err(|e| e.to_string())?;
    let indice = indice_rpa(&mut f)?;
    for (nombre, desde, largo, prefijo) in indice {
        let rel = Path::new(&nombre);
        if rel.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
            continue;
        }
        let destino = game.join(rel);
        if destino.is_file() {
            continue;
        }
        if let Some(p) = destino.parent() {
            fs::create_dir_all(p).map_err(|e| format!("No hay espacio o permiso: {e}"))?;
        }
        let resto = largo.saturating_sub(prefijo.len() as u64);
        f.seek(SeekFrom::Start(desde)).map_err(|e| e.to_string())?;
        let tmp = destino.with_extension("rextmp");
        let mut out = fs::File::create(&tmp).map_err(|e| format!("No hay espacio o permiso: {e}"))?;
        out.write_all(&prefijo).map_err(|e| format!("No hay espacio: {e}"))?;
        let copiados = std::io::copy(&mut (&mut f).take(resto), &mut out).map_err(|e| format!("No hay espacio: {e}"))?;
        drop(out);
        if copiados != resto {
            let _ = fs::remove_file(&tmp);
            return Err(format!("El archivo {} está incompleto dentro de {}", nombre, rpa.display()));
        }
        fs::rename(&tmp, &destino).map_err(|e| e.to_string())?;
        avance();
    }
    Ok(())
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
        "jpg" | "jpeg" | "png" | "webp" | "avif" if !baja.starts_with("gui/") => Clase::Imagen,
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

#[derive(Debug, Default)]
pub struct Resumen {
    pub en_zip: usize,
    pub a_pedido: usize,
    pub mb_zip: u64,
}

/// Prepara el juego para Ren'Py Web (solo la primera vez). `motor` = carpeta motor/ del módulo
/// (main.py y renpy/ en .pyc: Ren'Py Web los lee de game.zip, no vienen en renpy.data). `avance(hechos, total)`.
pub fn preparar(web: &Path, motor: &Path, mut avance: impl FnMut(u64, u64)) -> Result<Resumen, String> {
    if !motor.join("main.py").is_file() {
        return Err("Al módulo de Ren'Py le faltan piezas: bórralo y vuelve a bajarlo.".into());
    }
    let game = web.join("game");
    // 1) Los .rpa se sacan a game/ y se borran (es la copia de REX, no el juego del PC).
    let mut rpas = vec![];
    recorrer(&game, &game, &mut |rel, p| {
        if rel.to_lowercase().ends_with(".rpa") {
            rpas.push(p.to_path_buf());
        }
    });
    let mut cuenta = 0u64;
    for rpa in &rpas {
        match sacar_rpa(rpa, &game, || {
            cuenta += 1;
            if cuenta % 50 == 0 {
                avance(0, 0);
            }
        }) {
            Ok(()) => {
                let _ = fs::remove_file(rpa);
            }
            // Un .rpa raro se deja tal cual: irá dentro de game.zip (más memoria, pero puede jugar).
            Err(e) if e.starts_with("No hay espacio") => return Err(e),
            Err(_) => {}
        }
    }

    // 2) Lista de archivos y a dónde va cada uno.
    let mut todos: Vec<(String, PathBuf, u64)> = vec![];
    recorrer(&game, &game, &mut |rel, p| {
        let n = rel.to_lowercase();
        if n.ends_with(".rextmp") || n == "renpyweb_remote_files.txt" || n.starts_with("saves/") {
            return;
        }
        todos.push((rel.to_string(), p.to_path_buf(), fs::metadata(p).map(|m| m.len()).unwrap_or(0)));
    });
    let total = todos.len() as u64;
    let dir = web.join(CARPETA);
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let tmp = dir.join("game.zip.part");
    let mut z = zip::ZipWriter::new(fs::File::create(&tmp).map_err(|e| format!("No hay espacio o permiso: {e}"))?);
    let guardar = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).large_file(false);
    let comprimir = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    let mut remotos: BTreeMap<String, String> = BTreeMap::new();
    let mut carpetas = std::collections::BTreeSet::new();
    let mut r = Resumen::default();
    // El motor de Ren'Py (mismo número de versión que renpy.wasm).
    let mut del_motor: Vec<(String, PathBuf)> = vec![];
    recorrer(motor, motor, &mut |rel, p| del_motor.push((rel.to_string(), p.to_path_buf())));
    for (rel, p) in del_motor {
        z.start_file(rel, comprimir).map_err(|e| e.to_string())?;
        let mut f = fs::File::open(p).map_err(|e| e.to_string())?;
        std::io::copy(&mut f, &mut z).map_err(|e| format!("No hay espacio: {e}"))?;
    }
    for (i, (rel, p, tam)) in todos.iter().enumerate() {
        let c = clase(rel, *tam);
        let meta = match c {
            Clase::Imagen => imagesize::size(p).ok().map(|d| format!("image {},{}", d.width, d.height)),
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
                let mut f = fs::File::open(p).map_err(|e| e.to_string())?;
                std::io::copy(&mut f, &mut z).map_err(|e| format!("No hay espacio: {e}"))?;
                r.en_zip += 1;
            }
        }
        avance(i as u64 + 1, total);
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
    z.finish().map_err(|e| format!("No hay espacio: {e}"))?;
    r.mb_zip = fs::metadata(&tmp).map(|m| m.len() / 1_048_576).unwrap_or(0);
    fs::rename(&tmp, game_zip(web)).map_err(|e| e.to_string())?;
    Ok(r)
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
}

/// Prepara un juego Ren'Py (solo la primera vez). Va aparte de juego_abrir porque tarda.
#[tauri::command]
pub async fn juego_preparar_renpy(app: AppHandle, id: String) -> Result<(), String> {
    let j = crate::juegos::buscar_juego(&app, &id)?;
    let web = PathBuf::from(j.web);
    if game_zip(&web).is_file() {
        return Ok(());
    }
    let motor = crate::easyrpg::dir_de(&app, modulo_de(&web))?.join("motor");
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        preparar(&web, &motor, |hechos, total| {
            let _ = a.emit("renpy-avance", Avance { hechos, total });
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
        let r = preparar(&d, &m, |_, _| {}).unwrap();
        assert!(!g.join("archive.rpa").exists(), "el .rpa se borra tras sacarlo");
        assert_eq!(fs::read(g.join("script.rpyc")).unwrap(), b"hola!");
        assert_eq!(fs::read(g.join("images/bg.png")).unwrap(), PNG_1X1);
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
    }
}
