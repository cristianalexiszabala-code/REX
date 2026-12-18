// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! CAZU v0.36: modo juego a toda potencia (sin administrador).
//! - Liberar RAM: pide a los programas de fondo del usuario que suelten la memoria que no usan
//!   (EmptyWorkingSet). No cierra nada; si la vuelven a necesitar, Windows se la devuelve.
//! - Cerrar las demás apps: lista las apps con ventana (menos REX, el juego, el Explorador,
//!   Windows y los lanzadores de juegos) y las cierra como si pulsaras la X, para que pregunten
//!   si hay algo sin guardar. Forzar el cierre solo se hace si el usuario lo confirma otra vez.
//! REX solo avisa y el usuario decide (la interfaz pregunta antes). No se ofrece al teléfono.

use serde::Serialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{LazyLock, Mutex};
use sysinfo::{Pid, ProcessesToUpdate, System};

/// Procesos que nunca se tocan (Windows y el propio escritorio).
const NUNCA: &[&str] = &[
    "system", "registry", "smss.exe", "csrss.exe", "wininit.exe", "winlogon.exe", "services.exe", "lsass.exe",
    "svchost.exe", "dwm.exe", "fontdrvhost.exe", "audiodg.exe", "memory compression", "explorer.exe",
    "sihost.exe", "ctfmon.exe", "taskhostw.exe", "runtimebroker.exe", "applicationframehost.exe",
    "textinputhost.exe", "shellexperiencehost.exe", "startmenuexperiencehost.exe", "searchhost.exe",
    "lockapp.exe", "systemsettingsbroker.exe", "securityhealthsystray.exe", "msmpeng.exe", "conhost.exe",
    "taskmgr.exe", "rex.exe", "rex-rs.exe",
];
/// Lanzadores que el juego puede necesitar abiertos: no se cierran.
const LANZADORES: &[&str] = &[
    "steam.exe", "steamwebhelper.exe", "epicgameslauncher.exe", "eadesktop.exe", "ealauncher.exe", "upc.exe",
    "ubisoftconnect.exe", "battle.net.exe", "galaxyclient.exe", "riotclientservices.exe", "xboxpcapp.exe",
    "gamingservices.exe", "rockstarlauncher.exe", "playnite.desktopapp.exe",
];

/// CAZU v0.36 (2ª tanda): programas de segundo plano que Windows no necesita. Se ofrecen
/// para cerrar (el usuario decide) solo si no tienen ninguna ventana abierta.
/// (nombre del .exe en minúsculas, nombre que ve el usuario)
pub const FONDO: &[(&str, &str)] = &[
    ("onedrive.exe", "OneDrive"), ("phoneexperiencehost.exe", "Enlace móvil"), ("yourphone.exe", "Enlace móvil"),
    ("widgets.exe", "Widgets"), ("widgetservice.exe", "Widgets"), ("msedge.exe", "Edge en segundo plano"),
    ("ms-teams.exe", "Teams"), ("teams.exe", "Teams"), ("skype.exe", "Skype"), ("copilot.exe", "Copilot"),
    ("cortana.exe", "Cortana"), ("gamebar.exe", "Xbox Game Bar"), ("gamebarftserver.exe", "Xbox Game Bar"),
    ("adobearm.exe", "Actualizador de Adobe"), ("adobecollabsync.exe", "Adobe"), ("ccxprocess.exe", "Adobe Creative Cloud"),
    ("creative cloud.exe", "Adobe Creative Cloud"), ("coresync.exe", "Adobe Creative Cloud"), ("adobeipcbroker.exe", "Adobe"),
    ("googledrivefs.exe", "Google Drive"), ("dropbox.exe", "Dropbox"), ("megasync.exe", "MEGA"),
    ("iclouddrive.exe", "iCloud"), ("icloudservices.exe", "iCloud"), ("jusched.exe", "Actualizador de Java"),
    ("microsoft.photos.exe", "Fotos"), ("hxtsr.exe", "Correo de Windows"), ("hxoutlook.exe", "Correo de Windows"),
    ("olk.exe", "Outlook"), ("spotify.exe", "Spotify"), ("discord.exe", "Discord"), ("slack.exe", "Slack"),
    ("zoom.exe", "Zoom"), ("whatsapp.exe", "WhatsApp"), ("telegram.exe", "Telegram"), ("qbittorrent.exe", "qBittorrent"),
    ("utorrent.exe", "uTorrent"), ("wallpaper32.exe", "Wallpaper Engine"), ("wallpaper64.exe", "Wallpaper Engine"),
    ("googleupdate.exe", "Actualizador de Google"), ("msedgeupdate.exe", "Actualizador de Edge"),
    ("microsoftedgeupdate.exe", "Actualizador de Edge"), ("officeclicktorun.exe", "Actualizador de Office"),
    ("grammarly.desktop.exe", "Grammarly"), ("searchapp.exe", "Búsqueda de Windows (se vuelve a abrir sola)"),
];

#[derive(Serialize, Clone)]
pub struct App {
    nombre: String,
    titulo: String,
    pids: Vec<u32>,
    /// Programa de segundo plano (sin ventana): se cierra directamente, no hay nada que guardar.
    #[serde(default)]
    fondo: bool,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl App {
    pub fn es_fondo(&self) -> bool {
        self.fondo
    }
    /// Nombre del .exe en minúsculas.
    pub fn exe(&self) -> String {
        format!("{}.exe", self.nombre.to_lowercase())
    }
}

#[derive(Serialize)]
pub struct Cierre {
    cerradas: Vec<String>,
    siguen: Vec<App>,
}

/// REX y todo lo que cuelga de él (la vista web, el juego que abrió, etc.).
fn de_rex(sys: &System) -> HashSet<u32> {
    let mut mios: HashSet<u32> = HashSet::from([std::process::id()]);
    loop {
        let antes = mios.len();
        for (pid, p) in sys.processes() {
            if p.parent().is_some_and(|pp| mios.contains(&pp.as_u32())) {
                mios.insert(pid.as_u32());
            }
        }
        if mios.len() == antes {
            return mios;
        }
    }
}

fn protegido(nombre: &str) -> bool {
    let n = nombre.to_lowercase();
    NUNCA.contains(&n.as_str()) || LANZADORES.contains(&n.as_str())
}

/// Libera la RAM que no usan los programas del usuario. Devuelve (programas, MB liberados).
pub fn liberar_ram(excluir: &[u32]) -> (usize, u64) {
    let Ok(mut sys) = System::new() else { return (0, 0) };
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mios = de_rex(&sys);
    let antes: BTreeMap<u32, u64> = sys.processes().iter().map(|(p, x)| (p.as_u32(), x.memory())).collect();
    let mut tocados = Vec::new();
    for (pid, p) in sys.processes() {
        let pid = pid.as_u32();
        if pid <= 4 || excluir.contains(&pid) || mios.contains(&pid) {
            continue;
        }
        let n = p.name().to_string_lossy().to_lowercase();
        if matches!(n.as_str(), "system" | "registry" | "memory compression" | "csrss.exe" | "lsass.exe" | "audiodg.exe" | "dwm.exe") {
            continue;
        }
        if vaciar(pid) {
            tocados.push(pid);
        }
    }
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let liberado: u64 = tocados
        .iter()
        .filter_map(|p| Some(antes.get(p)?.saturating_sub(sys.process(Pid::from_u32(*p))?.memory())))
        .sum();
    (tocados.len(), liberado / 1_048_576)
}

#[cfg(windows)]
fn vaciar(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::ProcessStatus::EmptyWorkingSet;
    use windows_sys::Win32::System::Threading::{OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_QUOTA};
    unsafe {
        let h = OpenProcess(PROCESS_SET_QUOTA | PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false; // de otro usuario o de Windows: no se puede, y no pasa nada
        }
        let ok = EmptyWorkingSet(h) != 0;
        CloseHandle(h);
        ok
    }
}
#[cfg(not(windows))]
fn vaciar(_: u32) -> bool {
    false
}

#[tauri::command(async)]
pub fn ram_liberar() -> String {
    let (n, mb) = liberar_ram(&[]);
    if n == 0 {
        "No hubo programas a los que pedirles RAM".into()
    } else {
        format!("Liberé unos {mb} MB de RAM de {n} programas (no cerré ninguno)")
    }
}

// ───────────── Apps con ventana ─────────────

#[cfg(windows)]
fn ventanas() -> Vec<(isize, u32, String)> {
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM};
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindow, GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, GW_OWNER,
    };
    unsafe extern "system" fn cada(h: HWND, l: LPARAM) -> BOOL {
        let v = &mut *(l as *mut Vec<(isize, u32, String)>);
        if IsWindowVisible(h) == 0 || !GetWindow(h, GW_OWNER).is_null() {
            return 1;
        }
        let mut oculta: u32 = 0;
        DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, (&mut oculta as *mut u32).cast(), 4);
        let largo = GetWindowTextLengthW(h);
        if oculta != 0 || largo == 0 {
            return 1;
        }
        let mut buf = vec![0u16; largo as usize + 1];
        let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        v.push((h as isize, pid, String::from_utf16_lossy(&buf[..n.max(0) as usize])));
        1
    }
    let mut v: Vec<(isize, u32, String)> = Vec::new();
    unsafe { EnumWindows(Some(cada), &mut v as *mut _ as LPARAM) };
    v
}
#[cfg(not(windows))]
fn ventanas() -> Vec<(isize, u32, String)> {
    Vec::new()
}

/// Apps que se pueden cerrar, agrupadas por programa. `excluir`: PIDs del juego.
fn listar(excluir: &[u32]) -> Vec<App> {
    let Ok(mut sys) = System::new() else { return vec![] };
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mios = de_rex(&sys);
    let mut por_nombre: BTreeMap<String, App> = BTreeMap::new();
    for (_, pid, titulo) in ventanas() {
        if mios.contains(&pid) || excluir.contains(&pid) {
            continue;
        }
        let Some(p) = sys.process(Pid::from_u32(pid)) else { continue };
        let exe = p.name().to_string_lossy().to_string();
        if protegido(&exe) {
            continue;
        }
        let nombre = exe.trim_end_matches(".exe").trim_end_matches(".EXE").to_string();
        let a = por_nombre.entry(nombre.to_lowercase()).or_insert_with(|| App { nombre, titulo: titulo.clone(), pids: vec![], fondo: false });
        if !a.pids.contains(&pid) {
            a.pids.push(pid);
        }
    }
    // Programas de fondo conocidos que no tienen ninguna ventana abierta (del usuario o no).
    let con_ventana: HashSet<String> = por_nombre.keys().cloned().collect();
    for (pid, p) in sys.processes() {
        let pid = pid.as_u32();
        let exe = p.name().to_string_lossy().to_lowercase();
        let Some((_, bonito)) = FONDO.iter().find(|(e, _)| *e == exe) else { continue };
        let tallo = exe.trim_end_matches(".exe").to_string();
        if mios.contains(&pid) || excluir.contains(&pid) || con_ventana.contains(&tallo) {
            continue;
        }
        let a = por_nombre.entry(tallo.clone()).or_insert_with(|| App { nombre: tallo, titulo: bonito.to_string(), pids: vec![], fondo: true });
        a.pids.push(pid);
    }
    por_nombre.into_values().collect()
}

#[tauri::command(async)]
pub fn apps_abiertas() -> Vec<App> {
    let v = listar(&[]);
    if let Ok(mut l) = LISTADOS.lock() {
        for a in &v {
            for p in &a.pids {
                l.insert(*p, (a.nombre.clone(), a.fondo));
            }
        }
    }
    v
}

/// PIDs que REX enseñó en la lista (con su nombre). Solo esos se pueden cerrar o forzar:
/// así nunca se cierra un PID cualquiera, aunque la app ya se haya ido a la bandeja.
static LISTADOS: LazyLock<Mutex<HashMap<u32, (String, bool)>>> = LazyLock::new(Default::default);

/// Los de `pids` que siguen vivos con el mismo nombre (por si Windows reutilizó el número).
fn vivos(sys: &mut System, pids: &[(u32, String)]) -> Vec<(u32, String)> {
    sys.refresh_processes(ProcessesToUpdate::All, true);
    pids.iter()
        .filter(|(p, n)| {
            sys.process(Pid::from_u32(*p))
                .is_some_and(|x| x.name().to_string_lossy().trim_end_matches(".exe").trim_end_matches(".EXE").eq_ignore_ascii_case(n))
        })
        .cloned()
        .collect()
}

/// Cierra las apps pedidas (solo PIDs de la última lista, nunca REX ni Windows).
/// Sin `forzar`, como pulsar la X (preguntan si hay algo sin guardar); con `forzar`, las termina.
#[tauri::command]
pub async fn apps_cerrar(pids: Vec<u32>, forzar: bool) -> Result<Cierre, String> {
    let mut sys = System::new().map_err(|e| e.to_string())?;
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let mios = de_rex(&sys);
    let conocidos = LISTADOS.lock().map_err(|e| e.to_string())?.clone();
    let objetivo: Vec<(u32, String)> = pids
        .iter()
        .filter(|p| !mios.contains(p))
        .filter_map(|p| Some((*p, conocidos.get(p)?.0.clone())))
        .filter(|(_, n)| !protegido(&format!("{n}.exe")))
        .collect();
    let objetivo = vivos(&mut sys, &objetivo);
    if objetivo.is_empty() {
        return Ok(Cierre { cerradas: vec![], siguen: vec![] });
    }
    let set: HashSet<u32> = objetivo.iter().map(|(p, _)| *p).collect();
    // Los de segundo plano no tienen ventana ni nada que guardar: se cierran directamente.
    let de_fondo: HashSet<u32> = set.iter().copied().filter(|p| conocidos.get(p).is_some_and(|c| c.1)).collect();
    #[cfg(not(windows))]
    let _ = (forzar, &set, &de_fondo);
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{OpenProcess, TerminateProcess, PROCESS_TERMINATE};
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
        for (h, pid, _) in ventanas() {
            if !forzar && set.contains(&pid) {
                PostMessageW(h as _, WM_CLOSE, 0, 0);
            }
        }
        for p in &set {
            if forzar || de_fondo.contains(p) {
                let h = OpenProcess(PROCESS_TERMINATE, 0, *p);
                if !h.is_null() {
                    TerminateProcess(h, 1);
                    CloseHandle(h);
                }
            }
        }
    }
    // Hasta 8 s para que cierren (o pregunten «¿Guardar cambios?»).
    let mut quedan = objetivo.clone();
    for _ in 0..16 {
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        quedan = vivos(&mut sys, &objetivo);
        if quedan.is_empty() {
            break;
        }
    }
    let mut siguen: BTreeMap<String, App> = BTreeMap::new();
    for (p, n) in &quedan {
        siguen.entry(n.clone()).or_insert_with(|| App { nombre: n.clone(), titulo: String::new(), pids: vec![], fondo: de_fondo.contains(p) }).pids.push(*p);
    }
    let mut cerradas: Vec<String> = objetivo.iter().map(|(_, n)| n.clone()).filter(|n| !siguen.contains_key(n)).collect();
    cerradas.sort();
    cerradas.dedup();
    Ok(Cierre { cerradas, siguen: siguen.into_values().collect() })
}

// ───────────── Gráfica potente por juego (v0.36, 2ª tanda) ─────────────

#[cfg(windows)]
const GPU_PREF: &str = r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences";

#[cfg(windows)]
fn reg(args: &[&str]) -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("reg").args(args).creation_flags(0x0800_0000).output().is_ok_and(|o| o.status.success())
}

/// Pide a Windows la gráfica de alto rendimiento para este juego (lo que hace Configuración >
/// Pantalla > Gráficos). En portátiles con dos gráficas el juego deja de usar la integrada.
/// Si el usuario ya eligió algo para ese juego, no se toca. Devuelve true si REX lo puso
/// (entonces hay que quitarlo con `gpu_volver` al cerrar el juego).
#[cfg(windows)]
pub fn gpu_potente(exe: &str) -> bool {
    !reg(&["query", GPU_PREF, "/v", exe]) && reg(&["add", GPU_PREF, "/v", exe, "/t", "REG_SZ", "/d", "GpuPreference=2;", "/f"])
}
#[cfg(windows)]
pub fn gpu_volver(exe: &str) {
    reg(&["delete", GPU_PREF, "/v", exe, "/f"]);
}
#[cfg(not(windows))]
pub fn gpu_potente(_: &str) -> bool {
    false
}
#[cfg(not(windows))]
pub fn gpu_volver(_: &str) {}
