//! RPG Maker XP / VX / VX Ace en el teléfono con mkxp-z (núcleo libretro para el navegador).
//!
//! - El motor (unos 45 MB) es un módulo aparte que se baja una vez (`easyrpg::MKXPZ`).
//! - mkxp-z lee el juego como un .mkxpz: un zip "store" (sin comprimir, para saltar rápido
//!   dentro de los .rgssad). Se arma una vez, en la caché de la app, al abrir el juego.
//! - El RTP (gráficos y sonidos comunes de Enterbrain) no se reparte con REX: el jugador agrega
//!   el suyo una vez (un .zip de la carpeta del RTP) y sirve para todos sus juegos.
//! Firmado: CAZU
use std::fs;
use std::io::{Read, Seek};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager, Runtime};

/// "rpgmaker-xp", "rpgmaker-vx" o "rpgmaker-vxace" según los archivos del juego.
pub fn motor(raiz: &Path) -> Option<&'static str> {
    let nombres: Vec<String> = fs::read_dir(raiz).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect()).unwrap_or_default();
    let datos: Vec<String> = fs::read_dir(raiz.join("Data")).or_else(|_| fs::read_dir(raiz.join("data"))).map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().to_lowercase()).collect()).unwrap_or_default();
    let hay = |ext: &str| nombres.iter().any(|n| n.ends_with(ext)) || datos.iter().any(|n| n.ends_with(ext));
    if hay(".rgss3a") || hay(".rvdata2") {
        Some("rpgmaker-vxace")
    } else if hay(".rgss2a") || hay(".rvdata") {
        Some("rpgmaker-vx")
    } else if hay(".rgssad") || hay(".rxdata") {
        Some("rpgmaker-xp")
    } else {
        None
    }
}

/// Título fijo con el que mkxp-z guarda las partidas (carpeta «REX-»).
pub const TITULO: &str = "REX";

pub fn es_rgss(motor: &str) -> bool {
    matches!(motor, "rpgmaker-xp" | "rpgmaker-vx" | "rpgmaker-vxace")
}

/// Nombre del RTP que pide Game.ini ("Standard", "RPGVX", "RPGVXAce"…), si pide alguno.
pub fn rtp_del_juego(raiz: &Path) -> Option<String> {
    let ini = fs::read_dir(raiz).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("game.ini"))?.path();
    let b = fs::read(ini).ok()?;
    let t = String::from_utf8_lossy(&b);
    t.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        let k = k.trim().to_ascii_lowercase();
        let v = v.trim();
        (matches!(k.as_str(), "rtp" | "rtp1" | "rtp2" | "rtp3") && !v.is_empty() && v.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == ' ')).then(|| {
            // Algunos escriben «RpgVxAce»: en Android las mayúsculas importan para encontrar el RTP agregado.
            ["Standard", "RPGVX", "RPGVXAce"].iter().find(|x| x.eq_ignore_ascii_case(v)).map_or_else(|| v.to_string(), |x| x.to_string())
        })
    })
}

/// Zip sin comprimir de toda la carpeta (se escribe a .part y se renombra al terminar).
pub fn empaquetar(raiz: &Path, destino: &Path, mut avance: impl FnMut(u64, u64, &str)) -> Result<(), String> {
    let mut lista = vec![];
    fn recorrer(base: &Path, d: &Path, v: &mut Vec<(String, PathBuf, u64)>) {
        if let Ok(rd) = fs::read_dir(d) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    recorrer(base, &p, v);
                } else if let Ok(r) = p.strip_prefix(base) {
                    let n = r.to_string_lossy().replace('\\', "/");
                    let baja = n.to_lowercase();
                    // Lo de Windows no sirve aquí.
                    // Ni las partidas: van en su sitio (rex-partidas.js), aquí se verían como del juego.
                    if baja.ends_with(".exe") || baja.ends_with(".dll") || baja.starts_with("rex_copias/") || baja.starts_with(".rex") || ["rpgmaker-xp", "rpgmaker-vx", "rpgmaker-vxace"].iter().any(|m| crate::intercambio::es_partida(m, &n)) {
                        continue;
                    }
                    v.push((n, p.clone(), e.metadata().map(|m| m.len()).unwrap_or(0)));
                }
            }
        }
    }
    recorrer(raiz, raiz, &mut lista);
    let propio = lista.iter().any(|x| x.0.eq_ignore_ascii_case("mkxp.json"));
    let total: u64 = lista.iter().map(|x| x.2).sum();
    if let Some(p) = destino.parent() {
        fs::create_dir_all(p).map_err(|e| e.to_string())?;
    }
    let tmp = destino.with_extension("part");
    let mut z = zip::ZipWriter::new(fs::File::create(&tmp).map_err(|e| e.to_string())?);
    let op = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).large_file(total > u32::MAX as u64);
    if !propio {
        // mkxp-z nombra la carpeta de partidas con el título; con acentos o japonés sale un nombre
        // imposible de adivinar. Con este título fijo REX sabe dónde están (partidas_web.rs).
        z.start_file("mkxp.json", op).map_err(|e| e.to_string())?;
        std::io::Write::write_all(&mut z, format!("{{\"windowTitle\":\"{TITULO}\"}}").as_bytes()).map_err(|e| e.to_string())?;
    }
    let (mut hechos, mut toca) = (0, crate::juegos::cada_rato());
    for (n, p, largo) in lista {
        z.start_file(n.as_str(), op).map_err(|e| e.to_string())?;
        let mut f = fs::File::open(&p).map_err(|e| e.to_string())?;
        let mut suyos = 0;
        crate::juegos::copiar(&mut f, &mut z, |k| {
            suyos += k;
            if toca() { avance(hechos + suyos, total, &n) }
        }).map_err(|e| e.to_string())?;
        hechos += largo;
    }
    z.finish().map_err(|e| e.to_string())?;
    fs::rename(&tmp, destino).map_err(|e| e.to_string())
}

/// Saca el RTP de un zip (la carpeta que tiene Graphics/ y Audio/) y lo guarda como
/// `<nombre>.mkxpz` en `dir`. Devuelve el nombre ("Standard", "RPGVX" o "RPGVXAce").
pub fn importar_rtp<F: Read + Seek>(archivo: F, dir: &Path) -> Result<String, String> {
    let mut z = zip::ZipArchive::new(archivo).map_err(|_| "Ese archivo no es un .zip. Comprime la carpeta del RTP y pásala aquí.".to_string())?;
    // La raíz del RTP es la carpeta que tiene "Graphics" adentro (la menos profunda).
    let mut raiz: Option<String> = None;
    let mut nombres = vec![];
    for i in 0..z.len() {
        let Ok(e) = z.by_index_raw(i) else { continue };
        let Some(p) = e.enclosed_name() else { continue };
        let s = p.to_string_lossy().replace('\\', "/");
        let baja = s.to_lowercase();
        if let Some(i) = baja.find("graphics/") {
            if i == 0 || baja.as_bytes()[i - 1] == b'/' {
                let pre = s[..i].to_string();
                if raiz.as_ref().is_none_or(|r| pre.len() < r.len()) {
                    raiz = Some(pre);
                }
            }
        }
        nombres.push(baja);
    }
    let raiz = raiz.ok_or("No encontré la carpeta Graphics del RTP dentro del zip.")?;
    let r = raiz.to_lowercase();
    let tiene = |c: &str| nombres.iter().any(|n| n.starts_with(&format!("{r}{c}")));
    let nombre = if tiene("graphics/battlebacks1/") {
        "RPGVXAce"
    } else if tiene("graphics/faces/") {
        "RPGVX"
    } else if tiene("graphics/battlers/") {
        "Standard"
    } else {
        return Err("No reconocí ese RTP (XP, VX o VX Ace).".into());
    };
    fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let destino = dir.join(format!("{nombre}.mkxpz"));
    let tmp = destino.with_extension("part");
    let mut w = zip::ZipWriter::new(fs::File::create(&tmp).map_err(|e| e.to_string())?);
    let op = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).large_file(true);
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        if e.is_dir() {
            continue;
        }
        let Some(p) = e.enclosed_name() else { continue };
        let s = p.to_string_lossy().replace('\\', "/");
        let Some(rel) = s.strip_prefix(&raiz) else { continue };
        if rel.is_empty() || rel.to_lowercase().ends_with(".exe") {
            continue;
        }
        w.start_file(rel, op).map_err(|e| e.to_string())?;
        std::io::copy(&mut e, &mut w).map_err(|e| e.to_string())?;
    }
    w.finish().map_err(|e| e.to_string())?;
    fs::rename(&tmp, &destino).map_err(|e| e.to_string())?;
    Ok(nombre.into())
}

pub fn dir_rtp<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("modulos").join("rtp"))
}

pub fn cache_juego<R: Runtime>(app: &AppHandle<R>, id: &str) -> Result<PathBuf, String> {
    Ok(app.path().app_cache_dir().map_err(|e| e.to_string())?.join("mkxpz").join(format!("{id}-2.mkxpz")))
}

#[derive(serde::Serialize, Clone)]
struct Avance {
    hechos: u64,
    total: u64,
    archivo: String,
}

/// Arma el .mkxpz del juego (solo la primera vez). Va aparte de juego_abrir porque tarda.
#[tauri::command]
pub async fn juego_preparar_xp(app: AppHandle, id: String) -> Result<(), String> {
    let j = crate::juegos::buscar_juego(&app, &id)?;
    let destino = cache_juego(&app, &id)?;
    if destino.is_file() {
        return Ok(());
    }
    let web = PathBuf::from(j.web);
    let a = app.clone();
    tauri::async_runtime::spawn_blocking(move || empaquetar(&web, &destino, |hechos, total, archivo| {
        let _ = a.emit("xp-avance", Avance { hechos, total, archivo: archivo.into() });
    }))
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn rtp_importar(app: AppHandle, ruta: String) -> Result<String, String> {
    let dir = dir_rtp(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let f = crate::juegos::abrir_origen(&app, &ruta)?;
        importar_rtp(f, &dir)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Los RTP que ya tiene el jugador.
#[tauri::command]
pub fn rtp_lista(app: AppHandle) -> Result<Vec<String>, String> {
    let d = dir_rtp(&app)?;
    Ok(fs::read_dir(d).map(|rd| rd.flatten().filter_map(|e| e.file_name().to_string_lossy().strip_suffix(".mkxpz").map(String::from)).collect()).unwrap_or_default())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Write;

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_rgss_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn reconoce_xp_vx_vxace_y_rtp() {
        let d = tmp("motor");
        fs::write(d.join("Game.rgss3a"), "x").unwrap();
        fs::write(d.join("Game.ini"), "[Game]\r\nLibrary=System\\RGSS301.dll\r\nScripts=Data\\Scripts.rvdata2\r\nTitle=Prueba\r\nRTP=RPGVXAce\r\n").unwrap();
        assert_eq!(motor(&d), Some("rpgmaker-vxace"));
        assert_eq!(rtp_del_juego(&d).as_deref(), Some("RPGVXAce"));
        let x = tmp("xp");
        fs::create_dir_all(x.join("Data")).unwrap();
        fs::write(x.join("Data/Scripts.rxdata"), "x").unwrap();
        fs::write(x.join("Game.ini"), "[Game]\nRTP1=Standard\nRTP2=\n").unwrap();
        assert_eq!(motor(&x), Some("rpgmaker-xp"));
        assert_eq!(rtp_del_juego(&x).as_deref(), Some("Standard"));
        let _ = (fs::remove_dir_all(d), fs::remove_dir_all(x));
    }

    #[test]
    fn empaqueta_sin_comprimir_y_saca_el_rtp() {
        let d = tmp("emp");
        fs::create_dir_all(d.join("juego/Graphics")).unwrap();
        fs::write(d.join("juego/Game.rgssad"), "datos").unwrap();
        fs::write(d.join("juego/Game.exe"), "MZ").unwrap();
        fs::write(d.join("juego/Graphics/a.png"), "png").unwrap();
        let z = d.join("j.mkxpz");
        empaquetar(&d.join("juego"), &z, |_, _, _| {}).unwrap();
        let mut a = zip::ZipArchive::new(fs::File::open(&z).unwrap()).unwrap();
        assert_eq!(a.len(), 3); // con mkxp.json
        assert_eq!(a.by_name("Graphics/a.png").unwrap().compression(), zip::CompressionMethod::Stored);
        // RTP de XP dentro de otra carpeta.
        let rz = d.join("rtp.zip");
        let mut w = zip::ZipWriter::new(fs::File::create(&rz).unwrap());
        for n in ["RGSS/Standard/Graphics/Battlers/x.png", "RGSS/Standard/Audio/BGM/y.mid"] {
            w.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(b"x").unwrap();
        }
        w.finish().unwrap();
        let n = importar_rtp(fs::File::open(&rz).unwrap(), &d.join("rtp")).unwrap();
        assert_eq!(n, "Standard");
        let mut r = zip::ZipArchive::new(fs::File::open(d.join("rtp/Standard.mkxpz")).unwrap()).unwrap();
        assert!(r.by_name("Audio/BGM/y.mid").is_ok());
        let _ = fs::remove_dir_all(d);
    }
}
