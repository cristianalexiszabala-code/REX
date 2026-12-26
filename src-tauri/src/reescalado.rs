//! Herramientas de reescalado (v0.39): cuáles hay, si están instaladas, su página oficial y
//! cómo usarlas al abrir el juego. REX no trae ninguna dentro: Magpie se instala con winget
//! (comprueba la huella del archivo) y las demás se bajan de la página de su fabricante.
//! Magpie no se inyecta: REX lo abre en la bandeja y, cuando el juego está delante, pulsa por
//! ti su atajo de escalar.

use serde::Serialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex, OnceLock};
use tauri::AppHandle;

struct Ficha {
    id: &'static str,
    nombre: &'static str,
    /// libre (código abierto) | gratis (del fabricante) | pago
    tipo: &'static str,
    licencia: &'static str,
    que_hace: &'static str,
    enlace: &'static str,
    winget: Option<&'static str>,
    /// Marca de gráfica que necesita ("" = cualquiera).
    gpu: &'static str,
    /// Nombre del programa, para aceptar uno que elija el usuario ("" = no aplica).
    exe: &'static str,
    linux: bool,
}

const FICHAS: &[Ficha] = &[
    Ficha { id: "magpie", nombre: "Magpie", tipo: "libre", licencia: "GPL-3", que_hace: "Agranda a pantalla completa cualquier juego en ventana (FSR, NIS, Anime4K…). Ideal para RPG Maker, novelas visuales y juegos 2D. REX lo activa solo al jugar.", enlace: "https://github.com/Blinue/Magpie/releases/latest", winget: Some("Blinue.Magpie"), gpu: "", exe: "magpie.exe", linux: false },
    Ficha { id: "optiscaler", nombre: "OptiScaler", tipo: "libre", licencia: "GPL-3", que_hace: "En juegos DX11/DX12 que traen DLSS, XeSS o FSR, los cambia por el que mejor va en tu gráfica y añade cuadros generados. Se instala en cada juego, desde su ficha en la Biblioteca.", enlace: "https://github.com/optiscaler/OptiScaler/releases", winget: None, gpu: "", exe: "", linux: false },
    Ficha { id: "adrenalin", nombre: "AMD Software: Adrenalin", tipo: "gratis", licencia: "de AMD", que_hace: "RSR reescala cualquier juego a pantalla completa y AFMF genera cuadros. Viene con el driver de AMD.", enlace: "https://www.amd.com/drivers", winget: None, gpu: "amd", exe: "", linux: false },
    Ficha { id: "nvidia", nombre: "NVIDIA App", tipo: "gratis", licencia: "de NVIDIA", que_hace: "Escalado de imagen (NIS) en cualquier NVIDIA; en las RTX, además, versiones nuevas de DLSS por juego.", enlace: "https://www.nvidia.com/en-us/software/nvidia-app/", winget: None, gpu: "nvidia", exe: "", linux: false },
    Ficha { id: "lossless", nombre: "Lossless Scaling", tipo: "pago", licencia: "en Steam", que_hace: "Reescalado y cuadros generados en cualquier ventana. No es libre: solo si ya lo tienes o lo quieres comprar.", enlace: "https://store.steampowered.com/app/993090/Lossless_Scaling/", winget: None, gpu: "", exe: "losslessscaling.exe", linux: false },
    Ficha { id: "gamescope", nombre: "Gamescope", tipo: "libre", licencia: "BSD-2", que_hace: "Ventana de Valve que reescala con FSR o NIS. En Steam: opciones de lanzamiento «gamescope -F fsr -f -- %command%».", enlace: "https://github.com/ValveSoftware/gamescope", winget: None, gpu: "", exe: "", linux: true },
];

fn ficha(id: &str) -> Result<&'static Ficha, String> {
    FICHAS.iter().find(|f| f.id == id).ok_or_else(|| "Herramienta desconocida".into())
}

/* ---------------- dónde están ---------------- */

/// Programas que el usuario señaló a mano (copias portátiles): id → ruta.
static ELEGIDAS: LazyLock<Mutex<HashMap<String, PathBuf>>> = LazyLock::new(Default::default);
static ARCHIVO: OnceLock<PathBuf> = OnceLock::new();

pub fn iniciar(carpeta: PathBuf) {
    let f = carpeta.join("reescalado.json");
    if let Some(m) = std::fs::read(&f).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
        if let Ok(mut e) = ELEGIDAS.lock() {
            *e = m;
        }
    }
    let _ = ARCHIVO.set(f);
}

fn elegida(id: &str) -> Option<PathBuf> {
    ELEGIDAS.lock().ok()?.get(id).filter(|p| p.is_file()).cloned()
}

/// Subcarpetas de `base` cuyo nombre empieza por `prefijo` (sin mirar mayúsculas).
fn carpetas_con(base: &Path, prefijo: &str) -> Vec<PathBuf> {
    std::fs::read_dir(base)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().to_lowercase().starts_with(prefijo))
        .map(|e| e.path())
        .collect()
}

/// Magpie es portátil: puede estar donde lo dejan winget o scoop, en Archivos de programa,
/// o descomprimido en Descargas o en el Escritorio.
fn magpie_en(local: Option<&Path>, programas: &[PathBuf], usuario: Option<&Path>) -> Option<PathBuf> {
    let mut c: Vec<PathBuf> = Vec::new();
    if let Some(l) = local {
        c.push(l.join("Magpie"));
        c.push(l.join("Programs").join("Magpie"));
        c.extend(carpetas_con(&l.join("Microsoft").join("WinGet").join("Packages"), "blinue.magpie"));
    }
    for p in programas {
        c.push(p.join("Magpie"));
        c.extend(carpetas_con(&p.join("WinGet").join("Packages"), "blinue.magpie"));
    }
    if let Some(u) = usuario {
        c.push(u.join("scoop").join("apps").join("magpie").join("current"));
        for d in ["Downloads", "Desktop"] {
            for m in carpetas_con(&u.join(d), "magpie") {
                // El .zip a veces queda como Magpie-v0.13.0-x64/Magpie-v0.13.0-x64/Magpie.exe.
                c.extend(carpetas_con(&m, "magpie").into_iter().filter(|p| p.is_dir()));
                c.push(m);
            }
        }
    }
    c.into_iter().map(|d| d.join("Magpie.exe")).find(|p| p.is_file())
}

fn var(v: &str) -> Option<PathBuf> {
    std::env::var_os(v).map(PathBuf::from)
}

fn programas() -> Vec<PathBuf> {
    ["ProgramFiles", "ProgramFiles(x86)"].iter().filter_map(|v| var(v)).collect()
}

/// Dónde está instalada la herramienta, o None.
pub fn buscar(id: &str) -> Option<PathBuf> {
    if !cfg!(windows) {
        if id != "gamescope" {
            return None;
        }
        return std::env::split_paths(&std::env::var_os("PATH")?).map(|d| d.join("gamescope")).find(|p| p.is_file());
    }
    let en = |rel: &str| programas().into_iter().map(|p| p.join(rel)).find(|p| p.is_file());
    elegida(id).or_else(|| match id {
        "magpie" => magpie_en(var("LOCALAPPDATA").as_deref(), &programas(), var("USERPROFILE").as_deref()),
        "lossless" => crate::tiendas::steam_programa("Lossless Scaling").map(|d| d.join("LosslessScaling.exe")).filter(|p| p.is_file()),
        "adrenalin" => en(r"AMD\CNext\CNext\RadeonSoftware.exe"),
        "nvidia" => en(r"NVIDIA Corporation\NVIDIA App\CEF\NVIDIA App.exe"),
        _ => None,
    })
}

#[derive(Serialize)]
pub struct Herramienta {
    id: &'static str,
    nombre: &'static str,
    tipo: &'static str,
    licencia: &'static str,
    que_hace: &'static str,
    enlace: &'static str,
    gpu: &'static str,
    instalada: Option<String>,
    /// REX la puede instalar solo (winget).
    instalable: bool,
    /// Se puede señalar una copia que ya tengas.
    ubicable: bool,
    /// Se instala dentro de cada juego, no en el equipo.
    por_juego: bool,
}

#[tauri::command(async)]
pub fn reescalado_herramientas() -> Vec<Herramienta> {
    FICHAS
        .iter()
        .filter(|f| f.linux != cfg!(windows))
        .map(|f| Herramienta {
            id: f.id,
            nombre: f.nombre,
            tipo: f.tipo,
            licencia: f.licencia,
            que_hace: f.que_hace,
            enlace: f.enlace,
            gpu: f.gpu,
            instalada: buscar(f.id).map(|p| p.display().to_string()),
            instalable: f.winget.is_some(),
            ubicable: !f.exe.is_empty(),
            por_juego: f.id == "optiscaler",
        })
        .collect()
}

/// Abre la página oficial en el navegador. Solo enlaces de la lista de arriba.
#[tauri::command]
pub fn reescalado_pagina(id: String) -> Result<(), String> {
    let url = ficha(&id)?.enlace;
    let prog = if cfg!(windows) { "explorer" } else { "xdg-open" };
    Command::new(prog).arg(url).spawn().map(|_| ()).map_err(|e| format!("No pude abrir el navegador: {e}. La página es {url}"))
}

/// Instala con winget, que baja el archivo del autor y comprueba su huella.
#[tauri::command]
pub async fn reescalado_instalar(id: String) -> Result<String, String> {
    let f = ficha(&id)?;
    let paquete = f.winget.ok_or("Esta herramienta se baja de su página oficial")?;
    if !cfg!(windows) {
        return Err("Solo existe en Windows".into());
    }
    if buscar(&id).is_some() {
        return Ok(format!("{} ya está instalado", f.nombre));
    }
    let mut c = tokio::process::Command::new("winget");
    c.args(["install", "--id", paquete, "-e", "--source", "winget", "--silent", "--disable-interactivity", "--accept-source-agreements", "--accept-package-agreements"]);
    #[cfg(windows)]
    c.creation_flags(0x0800_0000); // sin ventana negra
    let r = c.output().await.map_err(|_| format!("Este Windows no tiene winget. Descarga {} de su página oficial", f.nombre))?;
    if buscar(&id).is_some() {
        return Ok(format!("{} instalado", f.nombre));
    }
    crate::registro::anotar("AVISO", &format!("winget {paquete}: {:?}", r.status.code()));
    Err(format!("No se pudo instalar {} con winget. Descárgalo de su página oficial y, si es portátil, dile a REX dónde está", f.nombre))
}

/// El usuario señala el .exe de una copia que ya tiene.
#[tauri::command]
pub fn reescalado_ubicar(id: String, ruta: String) -> Result<(), String> {
    let f = ficha(&id)?;
    let p = PathBuf::from(&ruta);
    let nombre = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    if f.exe.is_empty() || nombre != f.exe || !p.is_file() {
        return Err(format!("Ese archivo no es {}: busca «{}»", f.nombre, f.exe));
    }
    let mut e = ELEGIDAS.lock().map_err(|e| e.to_string())?;
    e.insert(id, p);
    let archivo = ARCHIVO.get().ok_or("No hay carpeta de datos")?;
    if let Some(d) = archivo.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    std::fs::write(archivo, serde_json::to_vec_pretty(&*e).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

/* ---------------- Magpie solo, al jugar ---------------- */

/// Abre el programa desde su carpeta; Magpie directo a la bandeja, sin tapar el juego.
pub fn abrir(id: &str, exe: &Path, en_bandeja: bool) -> std::io::Result<()> {
    let mut c = Command::new(exe);
    if let Some(d) = exe.parent() {
        c.current_dir(d);
    }
    if id == "magpie" && en_bandeja {
        c.arg("-t");
    }
    c.spawn().map(|_| ())
}

/// Atajo de Magpie: byte bajo = tecla; 0x100 Win, 0x200 Ctrl, 0x400 Alt, 0x800 Mayús.
#[cfg_attr(not(windows), allow(dead_code))]
const ATAJO_DE_FABRICA: u32 = 0x400 | 0x800 | 0x41; // Alt+Mayús+A

/// El atajo de escalar que tenga puesto el usuario. None = lo quitó.
#[cfg_attr(not(windows), allow(dead_code))]
fn atajo_en(config: Option<&[u8]>) -> Option<u32> {
    let v = config
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(b)).ok())
        .and_then(|v| v.get("shortcuts").or_else(|| v.get("hotkeys"))?.get("scale")?.as_u64());
    match v {
        None => Some(ATAJO_DE_FABRICA),
        Some(n) if n & 0xff != 0 && n <= 0xfff => Some(n as u32),
        Some(_) => None,
    }
}

#[cfg(windows)]
fn atajo_magpie(exe: &Path) -> Option<u32> {
    // Portátil: config/ junto al .exe. Normal: %LOCALAPPDATA%\Magpie\config\v4 (v3 en los viejos).
    let mut c = vec![exe.with_file_name("config").join("config.json")];
    if let Some(l) = var("LOCALAPPDATA") {
        for v in ["v4", "v3"] {
            c.push(l.join("Magpie").join("config").join(v).join("config.json"));
        }
    }
    atajo_en(c.iter().find_map(|p| std::fs::read(p).ok()).as_deref())
}

/// Espera a que la ventana del juego esté delante y quieta, y activa Magpie sobre ella.
/// El resultado llega a la interfaz con el evento «reescalado-aviso».
#[cfg(windows)]
pub fn magpie_al_jugar(app: &AppHandle, pid: u32, carpeta: &Path) {
    use tauri::Emitter;
    let Some(exe) = buscar("magpie") else { return };
    let (app, carpeta) = (app.clone(), carpeta.to_path_buf());
    std::thread::spawn(move || {
        let (bien, texto) = match ventana::escalar(&exe, pid, &carpeta) {
            Ok(t) => (true, t),
            Err(t) => (false, t),
        };
        crate::registro::anotar("INFO", &format!("Magpie: {texto}"));
        crate::webview_ram::despertar(&app);
        let _ = app.emit("reescalado-aviso", serde_json::json!({ "bien": bien, "texto": texto }));
    });
}

#[cfg(not(windows))]
pub fn magpie_al_jugar(_: &AppHandle, _: u32, _: &Path) {}

#[cfg(windows)]
pub(crate) mod ventana {
    use std::path::Path;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL, VK_LWIN, VK_MENU, VK_SHIFT,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, GetForegroundWindow, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible};

    /// Nombre de clase de la ventana escalada; el autor promete no cambiarlo (wiki de Magpie).
    pub(crate) fn escalando() -> bool {
        let clase: Vec<u16> = "Window_Magpie_967EB565-6F73-4E94-AE53-00CC42592A22\0".encode_utf16().collect();
        unsafe {
            let h = FindWindowW(clase.as_ptr(), std::ptr::null());
            !h.is_null() && IsWindowVisible(h) != 0
        }
    }

    pub(crate) fn es_del_juego(pid: u32, juego: u32, carpeta: &Path) -> bool {
        if pid == juego {
            return true;
        }
        let Ok(mut s) = sysinfo::System::new() else { return false };
        let p = sysinfo::Pid::from_u32(pid);
        s.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[p]), true);
        let exe = s.process(p).and_then(|p| p.exe()).and_then(|e| e.canonicalize().ok());
        matches!((exe, carpeta.canonicalize()), (Some(e), Ok(c)) if e.starts_with(&c))
    }

    fn medidas(h: HWND) -> Option<(RECT, RECT)> {
        unsafe {
            let mut r: RECT = std::mem::zeroed();
            let mut m: MONITORINFO = std::mem::zeroed();
            m.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            (GetWindowRect(h, &mut r) != 0 && GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m) != 0).then_some((r, m.rcMonitor))
        }
    }

    fn pulsar(atajo: u32) -> bool {
        let mut teclas: Vec<u16> = Vec::new();
        for (bit, vk) in [(0x100, VK_LWIN), (0x200, VK_CONTROL), (0x400, VK_MENU), (0x800, VK_SHIFT)] {
            if atajo & bit != 0 {
                teclas.push(vk);
            }
        }
        teclas.push((atajo & 0xff) as u16);
        let una = |vk: u16, f: u32| INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: f, time: 0, dwExtraInfo: 0 } } };
        let v: Vec<INPUT> = teclas.iter().map(|k| una(*k, 0)).chain(teclas.iter().rev().map(|k| una(*k, KEYEVENTF_KEYUP))).collect();
        unsafe { SendInput(v.len() as u32, v.as_ptr(), std::mem::size_of::<INPUT>() as i32) == v.len() as u32 }
    }

    pub fn escalar(exe: &Path, juego: u32, carpeta: &Path) -> Result<String, String> {
        let limite = Instant::now() + Duration::from_secs(120);
        let (mut antes, mut quieta) = (0isize, 0);
        let mut ultimo = (0u32, false); // último programa visto delante y si es del juego
        loop {
            if Instant::now() > limite {
                return Err("no vi la ventana del juego delante; actívalo tú con su atajo".into());
            }
            std::thread::sleep(Duration::from_secs(1));
            // Con perfil automático en Magpie ya puede estar escalando: el atajo lo apagaría.
            if escalando() {
                return Ok("activo".into());
            }
            let h = unsafe { GetForegroundWindow() };
            let mut pid = 0u32;
            if !h.is_null() {
                unsafe { GetWindowThreadProcessId(h, &mut pid) };
            }
            if pid != ultimo.0 {
                ultimo = (pid, pid != 0 && es_del_juego(pid, juego, carpeta));
            }
            let Some((r, m)) = medidas(h).filter(|_| ultimo.1) else {
                quieta = 0;
                continue;
            };
            if h as isize != antes || r.right - r.left < 200 || r.bottom - r.top < 150 {
                (antes, quieta) = (h as isize, 0);
                continue;
            }
            quieta += 1;
            // 4 s seguidos: así no escala el logo de carga. Y nunca con una tecla de atajo pisada.
            let pisada = [VK_LWIN, VK_CONTROL, VK_MENU, VK_SHIFT].iter().any(|k| unsafe { GetAsyncKeyState(*k as i32) } < 0);
            if quieta < 4 || pisada {
                continue;
            }
            if r.left <= m.left && r.top <= m.top && r.right >= m.right && r.bottom >= m.bottom {
                return Err("el juego ya está a pantalla completa. Para que Magpie lo mejore, ponlo en ventana con menos resolución".into());
            }
            break;
        }
        let atajo = super::atajo_magpie(exe).ok_or("Magpie no tiene atajo de escalar; ponle uno en Magpie > Inicio")?;
        if !pulsar(atajo) {
            return Err("Windows no dejó pulsar el atajo (¿el juego va como administrador?); actívalo tú".into());
        }
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(300));
            if escalando() {
                return Ok("activo; su atajo lo quita y lo pone".into());
            }
        }
        Err("no llegó a activarse; pulsa tú su atajo (de fábrica, Alt+Mayús+A)".into())
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn carpeta(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_reesc_{n}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn encuentra_magpie_de_winget_y_de_descargas() {
        let d = carpeta("busca");
        let (local, usuario) = (d.join("Local"), d.join("yo"));
        assert_eq!(magpie_en(Some(&local), &[], Some(&usuario)), None);
        let zip = usuario.join("Downloads/Magpie-v0.13.0-x64/Magpie-v0.13.0-x64");
        std::fs::create_dir_all(&zip).unwrap();
        std::fs::write(zip.join("Magpie.exe"), b"MZ").unwrap();
        assert_eq!(magpie_en(Some(&local), &[], Some(&usuario)), Some(zip.join("Magpie.exe")));
        let wg = local.join("Microsoft/WinGet/Packages/Blinue.Magpie_Microsoft.Winget.Source_8wekyb3d8bbwe");
        std::fs::create_dir_all(&wg).unwrap();
        std::fs::write(wg.join("Magpie.exe"), b"MZ").unwrap();
        assert_eq!(magpie_en(Some(&local), &[], Some(&usuario)), Some(wg.join("Magpie.exe")));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lee_el_atajo_del_usuario() {
        assert_eq!(atajo_en(None), Some(0xC41));
        assert_eq!(atajo_en(Some(b"no es json")), Some(0xC41));
        assert_eq!(atajo_en(Some(br#"{"shortcuts":{"scale":2368}}"#)), Some(0x940));
        assert_eq!(atajo_en(Some(br#"{"hotkeys":{"scale":2369}}"#)), Some(0x941));
        assert_eq!(atajo_en(Some(br#"{"shortcuts":{"scale":0}}"#)), None);
    }

    #[test]
    fn solo_acepta_el_programa_correcto() {
        let d = carpeta("ubicar");
        std::fs::write(d.join("otro.exe"), b"MZ").unwrap();
        assert!(reescalado_ubicar("magpie".into(), d.join("otro.exe").display().to_string()).is_err());
        assert!(reescalado_ubicar("nvidia".into(), d.join("otro.exe").display().to_string()).is_err());
        assert!(reescalado_ubicar("nada".into(), String::new()).is_err());
        assert!(FICHAS.iter().all(|f| f.enlace.starts_with("https://")));
        let _ = std::fs::remove_dir_all(&d);
    }
}
