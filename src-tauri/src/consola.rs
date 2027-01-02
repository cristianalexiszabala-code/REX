//! REX Consola (v0.37, prototipo) — CAZU — GPL-3.0-or-later
//! Juegos de consola en el PC: REX lanza `rex-consola` (Rust, carpeta rex-consola/) con un núcleo
//! libretro que el usuario baja bajo pedido desde buildbot.libretro.com. REX no trae ROMs ni BIOS.
//! Corre en un proceso aparte: si un núcleo falla, REX no se cae.
use serde::Serialize;
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

/// (id del núcleo, consola, extensiones, necesita BIOS)
const NUCLEOS: &[(&str, &str, &[&str], bool)] = &[
    ("fceumm", "NES / Famicom", &["nes", "fds", "unf"], false),
    ("snes9x", "Super Nintendo", &["sfc", "smc"], false),
    ("gambatte", "Game Boy / Color", &["gb", "gbc"], false),
    ("mgba", "Game Boy Advance", &["gba"], false),
    ("genesis_plus_gx", "Mega Drive / Master System / Game Gear", &["md", "gen", "smd", "sms", "gg"], false),
    ("swanstation", "PlayStation 1", &["cue", "chd", "pbp", "m3u"], true),
    ("melondsds", "Nintendo DS", &["nds"], false),
];

#[derive(Serialize)]
pub struct Nucleo {
    id: &'static str,
    consola: &'static str,
    extensiones: &'static [&'static str],
    bios: bool,
    instalado: bool,
}

fn carpeta(app: &AppHandle, sub: &str) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?.join("consolas").join(sub);
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

fn archivo(id: &str) -> String {
    if cfg!(windows) { format!("{id}_libretro.dll") } else { format!("{id}_libretro.so") }
}

#[tauri::command(async)]
pub fn consola_nucleos(app: AppHandle) -> Result<Vec<Nucleo>, String> {
    let dir = carpeta(&app, "nucleos")?;
    Ok(NUCLEOS.iter().map(|&(id, consola, extensiones, bios)| Nucleo {
        id, consola, extensiones, bios, instalado: dir.join(archivo(id)).exists(),
    }).collect())
}

/// Abre la carpeta donde van las BIOS del usuario.
#[tauri::command]
pub fn consola_bios(app: AppHandle) -> Result<(), String> {
    let d = carpeta(&app, "bios")?;
    let programa = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(programa).arg(d).spawn().map(|_| ()).map_err(|e| format!("No pude abrir la carpeta: {e}"))
}

pub(crate) fn ruta_nucleo(app: &AppHandle, id: &str) -> Result<PathBuf, String> { Ok(carpeta(app, "nucleos")?.join(archivo(id))) }

/// Baja un núcleo de la fuente oficial (unos MB) y lo descomprime con tar (viene en Windows 10/11).
#[tauri::command]
pub async fn consola_bajar(app: AppHandle, id: String) -> Result<(), String> {
    if !NUCLEOS.iter().any(|n| n.0 == id) { return Err("Núcleo desconocido".into()); }
    bajar_nucleo(&app, &id).await
}
pub(crate) async fn bajar_nucleo(app: &AppHandle, id: &str) -> Result<(), String> {
    let so = if cfg!(windows) { "windows" } else { "linux" };
    let url = format!("https://buildbot.libretro.com/nightly/{so}/x86_64/latest/{}.zip", archivo(id));
    bajar_nucleo_de(app, id, &url).await
}
pub(crate) async fn bajar_nucleo_de(app: &AppHandle, id: &str, url: &str) -> Result<(), String> {
    let dir = carpeta(app, "nucleos")?;
    let datos = crate::descargas::a_memoria(&format!("nucleo-{id}"), &format!("núcleo {id}"), &crate::descargas::de_motores(url).await).await?; // v10 #4: con progreso
    // buildbot no publica huellas: al menos el zip debe traer solo el núcleo pedido y de un
    // tamaño razonable. Se abre dentro de REX (sin tar), así funciona igual en Windows 10.
    let dll = nucleo_del_zip(&datos, &archivo(id))?;
    crate::traduccion::escribir_seguro(&dir.join(archivo(id)), dll).map_err(|e| format!("No pude guardar el núcleo: {e}"))
}

/// Saca el núcleo del zip de libretro. Rechaza zips con otros archivos o gigantes.
pub fn nucleo_del_zip(datos: &[u8], esperado: &str) -> Result<Vec<u8>, String> {
    use std::io::Read;
    const TOPE: u64 = 256 * 1024 * 1024;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(datos)).map_err(|e| format!("El núcleo se bajó dañado: {e}"))?;
    if z.len() != 1 {
        return Err(format!("El zip del núcleo trae {} archivos en vez de 1; no lo uso", z.len()));
    }
    let f = z.by_index(0).map_err(|e| e.to_string())?;
    if f.name() != esperado || f.size() > TOPE {
        return Err(format!("El zip del núcleo trae «{}» en vez de «{esperado}»; no lo uso", f.name()));
    }
    let mut b = Vec::new();
    f.take(TOPE).read_to_end(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}

/// El programa rex-consola, que va junto a REX.
pub(crate) fn programa(app: &AppHandle) -> Result<PathBuf, String> {
    let nombre = if cfg!(windows) { "rex-consola.exe" } else { "rex-consola" };
    [std::env::current_exe().ok().map(|e| e.with_file_name(nombre)), app.path().resource_dir().ok().map(|d| d.join(nombre))]
        .into_iter().flatten().find(|p| p.exists()).ok_or_else(|| "Falta rex-consola junto a REX".into())
}

/// Abre la ROM del usuario. Si no se dice el núcleo, se elige por la extensión.
#[tauri::command]
pub async fn consola_jugar(app: AppHandle, rom: String, nucleo: Option<String>, consola: Option<String>, juego: Option<String>) -> Result<(), String> {
    let ruta = PathBuf::from(&rom);
    let ext = ruta.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
    let id = match nucleo {
        Some(n) if NUCLEOS.iter().any(|x| x.0 == n) => n,
        Some(_) => return Err("Núcleo desconocido".into()),
        None => NUCLEOS.iter().find(|n| n.2.contains(&ext.as_str())).map(|n| n.0.to_string())
            .ok_or("No sé qué consola es este archivo")?,
    };
    let dll = carpeta(&app, "nucleos")?.join(archivo(&id));
    if !dll.exists() { return Err(format!("Falta el núcleo «{id}»: bájalo primero")); }
    let exe = programa(&app)?;
    let guardados = carpeta(&app, "guardados")?;
    let error = guardados.join("rex-consola-error.txt");
    let _ = std::fs::remove_file(&error);
    let controles = consola.and_then(|c| crate::controles::archivo_clasica(&app, &c, &juego.unwrap_or_default()).ok());
    let mut hijo = std::process::Command::new(exe)
        .arg(&dll).arg(&ruta)
        .arg("--sistema").arg(carpeta(&app, "bios")?)       // el usuario pone aquí sus BIOS
        .arg("--guardados").arg(&guardados)
        .args(controles.iter().flat_map(|f| ["--controles".as_ref(), f.as_os_str()]))
        .spawn().map_err(|e| format!("No pude abrir REX Consola: {e}"))?;
    // Si falla al arrancar (ROM mala, falta BIOS), se cierra enseguida: mostramos su error.
    for _ in 0..15 {
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        if let Ok(Some(s)) = hijo.try_wait() {
            if !s.success() {
                return Err(std::fs::read_to_string(&error).unwrap_or_else(|_| "REX Consola se cerró al arrancar".into()));
            }
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn nucleo_solo_el_dll_pedido() {
        let hacer = |nombres: &[&str]| {
            let mut z = Vec::new();
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(&mut z));
            for n in nombres {
                w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
                std::io::Write::write_all(&mut w, b"dll").unwrap();
            }
            w.finish().unwrap();
            z
        };
        assert_eq!(super::nucleo_del_zip(&hacer(&["a.dll"]), "a.dll").unwrap(), b"dll");
        assert!(super::nucleo_del_zip(&hacer(&["a.dll", "malo.exe"]), "a.dll").is_err());
        assert!(super::nucleo_del_zip(&hacer(&["otro.dll"]), "a.dll").is_err());
    }
}
