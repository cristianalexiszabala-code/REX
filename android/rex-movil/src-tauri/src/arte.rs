//! La imagen de la tarjeta, sacada del propio juego: la pantalla de título de cada motor y el
//! ícono y el fondo que traen los juegos de PSP y PS3. La página las achica y se guardan una vez.
//! Firmado: CAZU
use crate::juegos::{self, JuegoLocal};
use crate::play::{abrir_uri, aparte};
use crate::play_disco as disco;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use tauri::{AppHandle, Manager};

const MAX: u64 = 12 << 20;

fn extension(n: &str) -> String {
    n.rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default()
}

/// ¿Parece la pantalla de título? 0 = no. Se mira solo el nombre del archivo.
fn puntos(ruta: &str) -> i32 {
    let baja = ruta.to_lowercase();
    let n = baja.rsplit('/').next().unwrap_or("");
    let Some((n, e)) = n.rsplit_once('.') else { return 0 };
    if !matches!(e, "png" | "jpg" | "jpeg" | "webp" | "bmp" | "rpgmvp" | "png_") {
        return 0;
    }
    let p = match n {
        "main_menu" | "mainmenu" => 100,
        "title" | "title_bg" | "titlebg" | "bg_title" => 90,
        _ if n.starts_with("main_menu") => 80,
        _ if n.starts_with("title") => 70,
        _ if n.contains("main_menu") || n.contains("mainmenu") => 60,
        _ if n.contains("title") => 50,
        _ => 0,
    };
    // Botones, letreros y piezas sueltas del menú también se llaman «title…».
    let pieza = ["logo", "button", "btn", "frame", "select", "hover", "icon", "mask", "bar", "subtitle", "chapter", "overlay", "text", "idle", "cursor"];
    if pieza.iter().any(|x| n.contains(x)) { 0 } else { p }
}

/// Los mejores candidatos primero (a igual nombre, el que más pesa).
fn orden(v: &[(String, u64)], punto: impl Fn(&str) -> i32) -> Vec<usize> {
    let mut r: Vec<(i32, u64, usize)> = v.iter().enumerate().map(|(i, (n, t))| (punto(n), *t, i)).filter(|x| x.0 > 0 && x.1 <= MAX).collect();
    r.sort_by_key(|x| (-x.0, std::cmp::Reverse(x.1), x.2));
    r.into_iter().take(6).map(|x| x.2).collect()
}

/// Es una imagen de verdad y del tamaño de una pantalla, no un botón.
fn sirve(b: Vec<u8>) -> Option<Vec<u8>> {
    let t = imagesize::blob_size(&b).ok()?;
    ((300..=8192).contains(&t.width) && (200..=8192).contains(&t.height)).then_some(b)
}

fn leer(p: &Path) -> Option<Vec<u8>> {
    let mut v = vec![];
    fs::File::open(p).ok()?.take(MAX + 1).read_to_end(&mut v).ok()?;
    (v.len() as u64 <= MAX).then_some(v)
}

/// Carpeta sin mirar mayúsculas (los juegos vienen de Windows).
fn carpeta(d: &Path, ruta: &str) -> Option<PathBuf> {
    ruta.split('/').try_fold(d.to_path_buf(), |d, n| fs::read_dir(d).ok()?.flatten().map(|e| e.path()).find(|p| p.file_name().is_some_and(|x| x.to_string_lossy().eq_ignore_ascii_case(n))))
}

fn sueltos(d: &Path) -> Vec<(String, u64)> {
    let mut v: Vec<(String, u64)> = fs::read_dir(d).into_iter().flatten().flatten().filter_map(|e| Some((e.file_name().to_string_lossy().into_owned(), e.metadata().ok().filter(|m| m.is_file())?.len()))).collect();
    v.sort();
    v
}

/// MV/MZ cifrado: 16 bytes de cabecera y los 16 primeros del PNG tapados. Esos 16 son iguales en todos
/// los PNG, así que no hace falta la llave.
fn descifrar(b: Vec<u8>) -> Option<Vec<u8>> {
    if !b.starts_with(b"RPGMV\0") {
        return Some(b);
    }
    let resto = b.get(32..)?;
    Some([b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".as_slice(), resto].concat())
}

/// XYZ de RPG Maker 2000/2003 (256 colores, zlib) → BMP, que la página sí sabe abrir.
fn xyz(b: &[u8]) -> Option<Vec<u8>> {
    let u = |i: usize| Some(u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize);
    let (w, h) = (u(4)?, u(6)?);
    if !b.starts_with(b"XYZ1") || w == 0 || h == 0 || w * h > 4 << 20 {
        return None;
    }
    let mut d = vec![0u8; 768 + w * h];
    flate2::read::ZlibDecoder::new(&b[8..]).read_exact(&mut d).ok()?;
    let fila = w.div_ceil(4) * 4;
    let mut r = b"BM".to_vec();
    for x in [54 + 1024 + fila * h, 0, 54 + 1024, 40, w, h] { r.extend((x as u32).to_le_bytes()) }
    r.extend([1, 0, 8, 0]);
    for x in [0u32, (fila * h) as u32, 0, 0, 256, 0] { r.extend(x.to_le_bytes()) }
    for c in d[..768].chunks(3) { r.extend([c[2], c[1], c[0], 0]) }
    for y in (0..h).rev() {
        r.extend(&d[768 + y * w..768 + (y + 1) * w]);
        r.resize(r.len() + fila - w, 0);
    }
    Some(r)
}

/// De una carpeta que solo tiene pantallas de título: la que se llame como debe o la más grande.
fn de_carpeta(d: &Path, nombre: &str) -> Option<Vec<u8>> {
    let v = sueltos(d);
    let punto = |n: &str| {
        if !matches!(extension(n).as_str(), "png" | "jpg" | "jpeg" | "bmp" | "webp" | "rpgmvp" | "png_" | "xyz") { return 0 }
        let base = n.rsplit_once('.').map_or(n, |x| x.0);
        if !nombre.is_empty() && base.eq_ignore_ascii_case(nombre) { 100 } else { 1 + (puntos(n) / 10) }
    };
    orden(&v, punto).into_iter().find_map(|i| {
        let b = leer(&d.join(&v[i].0))?;
        sirve(if extension(&v[i].0) == "xyz" { xyz(&b)? } else { descifrar(b)? })
    })
}

/// Busca por nombre en toda la carpeta (Tyrano, HTML, Ren'Py suelto…), con tope.
fn por_nombre(raiz: &Path) -> Option<Vec<u8>> {
    let (mut v, mut pila, mut vistos) = (vec![], vec![(raiz.to_path_buf(), 0)], 0);
    while let Some((d, nivel)) = pila.pop() {
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            vistos += 1;
            if vistos > 20_000 { break }
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() {
                if nivel < 6 { pila.push((e.path(), nivel + 1)) }
            } else {
                let r = e.path().to_string_lossy().into_owned();
                if puntos(&r) > 0 { v.push((r, m.len())) }
            }
        }
    }
    v.sort();
    orden(&v, puntos).into_iter().find_map(|i| sirve(descifrar(leer(Path::new(&v[i].0))?)?))
}

/// La pantalla de título de un juego importado, si se encuentra.
pub fn titulo(j: &JuegoLocal) -> Option<Vec<u8>> {
    let (raiz, web) = (Path::new(&j.carpeta), Path::new(&j.web));
    match j.motor.as_str() {
        "rpgmaker-mv" | "rpgmaker-mz" => {
            let sistema: serde_json::Value = fs::read(web.join("data/System.json")).ok().and_then(|b| serde_json::from_slice(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&b)).ok()).unwrap_or_default();
            de_carpeta(&carpeta(web, "img/titles1")?, sistema["title1Name"].as_str().unwrap_or(""))
        }
        "rpgmaker-2k" => de_carpeta(&carpeta(web, "Title")?, ""),
        "rpgmaker-xp" | "rpgmaker-vx" | "rpgmaker-vxace" => {
            let suelta = ["Graphics/Titles1", "Graphics/Titles", "Graphics/System"].iter().find_map(|c| {
                let d = carpeta(web, c)?;
                // En VX el título está con las demás piezas: ahí solo sirve por nombre.
                if c.ends_with("System") {
                    let v = sueltos(&d);
                    return orden(&v, puntos).into_iter().find_map(|i| sirve(leer(&d.join(&v[i].0))?));
                }
                de_carpeta(&d, "")
            });
            suelta.or_else(|| {
                let b = rex_parche_nucleo::empaquetado::uno_de_rgss(web, |v| {
                    orden(v, |r| {
                        let b = r.to_lowercase();
                        if !matches!(extension(&b).as_str(), "png" | "jpg" | "jpeg" | "bmp") { 0 }
                        else if b.starts_with("graphics/titles1/") || b.starts_with("graphics/titles/") { 200 + puntos(r) }
                        else if b.starts_with("graphics/system/") { puntos(r) } else { 0 }
                    }).first().copied()
                })?;
                sirve(b)
            })
        }
        "renpy" => {
            let gui = ["png", "jpg", "webp"].iter().find_map(|e| sirve(leer(&raiz.join(format!("game/gui/main_menu.{e}")))?));
            gui.or_else(|| {
                let m: Vec<_> = crate::renpy::en_rpa(web).0.into_iter().collect();
                let v: Vec<(String, u64)> = m.iter().map(|(n, f)| (n.clone(), f.tam())).collect();
                orden(&v, puntos).into_iter().find_map(|i| sirve(m[i].1.todo().ok()?))
            })
            .or_else(|| por_nombre(raiz))
        }
        "kirikiri" => por_nombre(raiz).or_else(|| {
            let mut l: Vec<String> = sueltos(raiz).into_iter().map(|x| x.0).filter(|n| extension(n) == "xp3").collect();
            l.truncate(8);
            l.iter().find_map(|n| {
                let mut x = crate::traduccion::xp3::Xp3::abrir(&raiz.join(n)).ok()?;
                let v: Vec<(String, u64)> = x.entradas.iter().map(|e| (e.nombre.replace('\\', "/"), 0)).collect();
                // Cifrada: no se reconoce como imagen y se descarta sola.
                orden(&v, puntos).into_iter().find_map(|i| sirve(x.leer(i).ok()?))
            })
        }),
        "unity" => None,
        _ => por_nombre(raiz),
    }
}

/// La pantalla de título tal como viene; la página la achica.
#[tauri::command]
pub async fn juego_titulo(app: AppHandle, id: String) -> Result<tauri::ipc::Response, String> {
    let j = juegos::leer_meta(&juegos::dir_juegos(&app)?, &id)?;
    aparte(move || titulo(&j).map(tauri::ipc::Response::new).ok_or_else(|| "sin pantalla de título".into())).await
}

/// Guarda (o quita, con null) el fondo de la tarjeta.
#[tauri::command]
pub fn juego_fondo(app: AppHandle, id: String, datos: Option<String>) -> Result<(), String> {
    let dir = juegos::dir_juegos(&app)?;
    let mut j = juegos::leer_meta(&dir, &id)?;
    if datos.as_deref().is_some_and(|d| !juegos::imagen_ok(d)) {
        return Err("Esa imagen no sirve de fondo".into());
    }
    j.fondo = datos;
    juegos::escribir_meta(&dir, &j)
}

/* ---------------- la copia grande, para la ficha ---------------- */

// La portada y el fondo que van en las listas son chicos. La copia nítida va aparte, en
// app_data/grandes/<sha256 de la clave>, y solo se lee al abrir la ficha.
const TOPE_GRANDES: u64 = 60 << 20;
const LETRAS_GRANDE: usize = 1_200_000;
static GRANDES: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn dir_grandes(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("grandes"))
}

fn ruta_grande(dir: &Path, clave: &str) -> Result<PathBuf, String> {
    if clave.is_empty() || clave.len() > 2000 {
        return Err("Clave no válida".into());
    }
    Ok(dir.join(Sha256::digest(clave).iter().map(|b| format!("{b:02x}")).collect::<String>()))
}

fn leer_grande(dir: &Path, clave: &str) -> Result<Vec<u8>, String> {
    let p = ruta_grande(dir, clave)?;
    let b = fs::read(&p).map_err(|_| "sin copia grande".to_string())?;
    // Recién usada: es la última que se borra al llenarse la carpeta.
    let _ = fs::File::options().write(true).open(&p).and_then(|f| f.set_modified(SystemTime::now()));
    Ok(b)
}

/// Guarda (o borra, con None) y deja la carpeta por debajo de `tope` quitando las usadas hace más.
fn guardar_grande(dir: &Path, clave: &str, datos: Option<&str>, tope: u64) -> Result<(), String> {
    let p = ruta_grande(dir, clave)?;
    let _uno = GRANDES.lock().unwrap_or_else(|e| e.into_inner());
    let Some(d) = datos else {
        return match fs::remove_file(&p) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
            _ => Ok(()),
        };
    };
    let b = juegos::imagen_hasta(d, LETRAS_GRANDE)
        .then(|| d.split_once(',').and_then(|x| base64::engine::general_purpose::STANDARD.decode(x.1).ok()))
        .flatten()
        .filter(|b| !b.is_empty())
        .ok_or("Esa imagen no sirve")?;
    rex_ps1::partidas::escribir(&p, &b)?;
    let mut v: Vec<(SystemTime, u64, PathBuf)> = fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let m = e.metadata().ok()?;
        Some((m.modified().ok()?, m.len(), e.path()))
    }).collect();
    v.sort();
    let mut total: u64 = v.iter().map(|x| x.1).sum();
    for (_, t, vieja) in v {
        if total <= tope { break }
        if vieja != p && fs::remove_file(vieja).is_ok() { total -= t }
    }
    Ok(())
}

#[tauri::command]
pub async fn grande_leer(app: AppHandle, clave: String) -> Result<tauri::ipc::Response, String> {
    let dir = dir_grandes(&app)?;
    aparte(move || leer_grande(&dir, &clave).map(tauri::ipc::Response::new)).await
}

#[tauri::command]
pub async fn grande_guardar(app: AppHandle, clave: String, datos: Option<String>) -> Result<(), String> {
    let dir = dir_grandes(&app)?;
    aparte(move || guardar_grande(&dir, &clave, datos.as_deref(), TOPE_GRANDES)).await
}

/* ---------------- PSP y PS3 ---------------- */

#[derive(Serialize, Deserialize, Default)]
pub struct Arte {
    icono: String,
    fondo: String,
}

/// Ícono y fondo que trae el disco («» = no trae).
#[tauri::command]
pub async fn play_arte(uri: String, nombre: String) -> Result<Arte, String> {
    aparte(move || {
        let mut f = abrir_uri(&uri)?;
        let (icono, fondo) = match extension(&nombre).as_str() {
            "pbp" => disco::arte_pbp(&mut f),
            "cso" => disco::arte(&mut disco::Cso::abrir(f)?),
            _ => disco::arte(&mut f),
        };
        let url = |b: Vec<u8>| if b.is_empty() { String::new() } else { format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)) };
        Ok(Arte { icono: url(icono), fondo: url(fondo) })
    })
    .await
}

static GUARDA: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn archivo_arte(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("play_arte.json"))
}

fn todo_el_arte(p: &Path) -> BTreeMap<String, Arte> {
    fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

#[tauri::command]
pub async fn play_arte_lista(app: AppHandle) -> Result<BTreeMap<String, Arte>, String> {
    let p = archivo_arte(&app)?;
    aparte(move || Ok(todo_el_arte(&p))).await
}

#[tauri::command]
pub async fn play_arte_guardar(app: AppHandle, clave: String, icono: String, fondo: String) -> Result<(), String> {
    if clave.is_empty() || clave.len() > 2000 || [&icono, &fondo].iter().any(|d| !d.is_empty() && !juegos::imagen_ok(d)) {
        return Err("Esa imagen no sirve".into());
    }
    let p = archivo_arte(&app)?;
    aparte(move || {
        let _uno = GUARDA.lock().unwrap_or_else(|e| e.into_inner());
        let mut m = todo_el_arte(&p);
        m.insert(clave, Arte { icono, fondo });
        if let Some(d) = p.parent() {
            fs::create_dir_all(d).map_err(|e| e.to_string())?;
        }
        rex_ps1::partidas::escribir(&p, &serde_json::to_vec(&m).map_err(|e| e.to_string())?)
    })
    .await
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Un PNG del tamaño pedido (basta la cabecera: es lo que se mira) con una marca al final.
    fn png(w: u32, h: u32, marca: &str) -> Vec<u8> {
        let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        b.extend(w.to_be_bytes());
        b.extend(h.to_be_bytes());
        b.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
        b.extend(marca.as_bytes());
        b
    }
    fn juego(motor: &str, archivos: &[(&str, Vec<u8>)]) -> JuegoLocal {
        let d = std::env::temp_dir().join(format!("rex_arte_{}_{motor}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        for (n, b) in archivos {
            let p = d.join(n);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, b).unwrap();
        }
        let d: String = d.to_string_lossy().into();
        JuegoLocal { motor: motor.into(), carpeta: d.clone(), web: d, ..Default::default() }
    }

    #[test]
    fn titulo_de_cada_motor() {
        let bueno = png(816, 624, "si");
        let mut tapado = b"RPGMV\0\0\0\0\x03\x01\0\0\0\0\0".to_vec();
        tapado.extend([0xAA; 16]);
        tapado.extend(&bueno[16..]);
        let sistema = br#"{"title1Name":"Castle"}"#.to_vec();
        let casos = [
            juego("rpgmaker-mz", &[("data/System.json", sistema.clone()), ("img/titles1/Castle.png", bueno.clone()), ("img/titles1/Zzz.png", png(816, 624, "otro mas grande"))]),
            juego("rpgmaker-mv", &[("data/System.json", sistema), ("img/titles1/Castle.rpgmvp", tapado)]),
            juego("rpgmaker-vxace", &[("Graphics/Titles1/Book.png", bueno.clone())]),
            juego("rpgmaker-vx", &[("Graphics/System/Title.png", bueno.clone()), ("Graphics/System/Window.png", png(600, 600, "no, es una pieza"))]),
            juego("renpy", &[("game/gui/main_menu.png", bueno.clone())]),
            juego("tyrano", &[("data/bgimage/title.png", bueno.clone()), ("data/image/title_logo.png", png(900, 700, "no")), ("data/image/title_start.png", png(120, 40, "boton"))]),
        ];
        for j in &casos {
            assert_eq!(titulo(j).as_deref(), Some(bueno.as_slice()), "{}", j.motor);
            let _ = fs::remove_dir_all(&j.carpeta);
        }
        let nada = juego("html", &[("index.html", b"x".to_vec()), ("title.png", b"roto".to_vec())]);
        assert!(titulo(&nada).is_none());
        let _ = fs::remove_dir_all(&nada.carpeta);
    }

    #[test]
    fn grande_guarda_lee_borra_y_respeta_el_tope() {
        let d = std::env::temp_dir().join(format!("rex_grandes_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let url = |b: &[u8]| format!("data:image/webp;base64,{}", base64::engine::general_purpose::STANDARD.encode(b));
        assert!(leer_grande(&d, "j:a:f").is_err());
        guardar_grande(&d, "j:a:f", Some(&url(&[1; 100])), 1000).unwrap();
        assert_eq!(leer_grande(&d, "j:a:f").unwrap(), [1; 100]);
        guardar_grande(&d, "j:a:f", None, 1000).unwrap();
        guardar_grande(&d, "j:a:f", None, 1000).unwrap();
        assert!(leer_grande(&d, "j:a:f").is_err());
        let enorme = format!("data:image/png;base64,{}", "A".repeat(LETRAS_GRANDE));
        for malo in ["data:text/html;base64,AAAA", "data:image/png;base64,<svg>", "data:image/png;base64,", enorme.as_str()] {
            assert!(guardar_grande(&d, "j:a:f", Some(malo), 1000).is_err());
        }
        assert!(guardar_grande(&d, "", Some(&url(&[1])), 1000).is_err());
        // Caben dos: al entrar la tercera se va la usada hace más (la «b», porque la «a» se leyó después).
        let antes = |clave: &str, s: u64| fs::File::options().write(true).open(ruta_grande(&d, clave).unwrap()).unwrap().set_modified(SystemTime::now() - std::time::Duration::from_secs(s)).unwrap();
        guardar_grande(&d, "a", Some(&url(&[2; 400])), 1000).unwrap();
        guardar_grande(&d, "b", Some(&url(&[3; 400])), 1000).unwrap();
        antes("a", 200);
        antes("b", 100);
        leer_grande(&d, "a").unwrap();
        guardar_grande(&d, "c", Some(&url(&[4; 400])), 1000).unwrap();
        assert!(leer_grande(&d, "a").is_ok() && leer_grande(&d, "c").is_ok() && leer_grande(&d, "b").is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn xyz_a_bmp() {
        use std::io::Write;
        let mut datos = vec![0u8; 768];
        datos[3..6].copy_from_slice(&[10, 20, 30]);
        datos.extend([1u8; 320 * 240]);
        let mut z = flate2::write::ZlibEncoder::new(b"XYZ1\x40\x01\xf0\0".to_vec(), Default::default());
        z.write_all(&datos).unwrap();
        let j = juego("rpgmaker-2k", &[("title/Titulo.xyz", z.finish().unwrap())]);
        let b = titulo(&j).unwrap();
        assert_eq!((b.len(), &b[58..62], b[1078]), (54 + 1024 + 320 * 240, &[30, 20, 10, 0][..], 1));
        assert!(xyz(b"XYZ1\xff\xff\xff\xff").is_none());
        let _ = fs::remove_dir_all(&j.carpeta);
    }
}
