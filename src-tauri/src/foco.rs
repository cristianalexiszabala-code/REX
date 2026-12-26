//! Modo foco: mientras juegas, los programas de fondo (navegador, Discord, sincronización…)
//! pasan a «modo eficiencia» de Windows (EcoQoS): gastan menos CPU y energía, y el juego
//! se queda con más del límite de consumo que comparten CPU y gráfica en un portátil.
//! Al cerrar el juego se devuelven a la normalidad. No se cierra nada y no pide administrador.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use sysinfo::{ProcessesToUpdate, System};

/// Programas de fondo conocidos. Nunca procesos del sistema.
pub const LISTA: &[&str] = &[
    "chrome.exe", "msedge.exe", "firefox.exe", "opera.exe", "opera_gx.exe", "brave.exe", "vivaldi.exe",
    "discord.exe", "spotify.exe", "onedrive.exe", "googledrivefs.exe", "dropbox.exe", "megasync.exe",
    "epicgameslauncher.exe", "steamwebhelper.exe", "ms-teams.exe", "teams.exe", "slack.exe",
    "whatsapp.exe", "telegram.exe", "qbittorrent.exe", "utorrent.exe", "ollama.exe", "ollama app.exe",
];

/// Lo que REX le hizo a un programa de fondo.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Default)]
struct Tocado {
    /// Prioridad de memoria que tenía antes de bajársela.
    memoria: Option<u32>,
    /// Es la ventana de REX (WebView2): no se cuenta en el diario.
    de_rex: bool,
}

/// PIDs que REX puso en modo eficiencia, y cuántos juegos en foco hay abiertos.
static ESTADO: LazyLock<Mutex<(usize, HashMap<u32, Tocado>)>> = LazyLock::new(Default::default);

#[cfg(windows)]
fn eficiencia(pid: u32, si: bool) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, ProcessPowerThrottling, SetProcessInformation, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_STATE, PROCESS_SET_INFORMATION,
    };
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        // Con ControlMask = 0 Windows vuelve a decidir solo (estado normal).
        let st = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: if si { PROCESS_POWER_THROTTLING_EXECUTION_SPEED } else { 0 },
            StateMask: if si { PROCESS_POWER_THROTTLING_EXECUTION_SPEED } else { 0 },
        };
        let ok = SetProcessInformation(
            h,
            ProcessPowerThrottling,
            &st as *const _ as *const _,
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        ) != 0;
        CloseHandle(h);
        ok
    }
}
#[cfg(not(windows))]
fn eficiencia(_: u32, _: bool) -> bool {
    false
}

/// Prioridad de memoria baja: si falta RAM, Windows se la quita primero a estos programas y el
/// juego conserva la suya. Devuelve la que tenía, para dejarla igual después (None = no se tocó).
fn bajar_memoria(pid: u32) -> Option<u32> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Threading::MEMORY_PRIORITY_LOW;
        let antes = leer_memoria(pid).filter(|a| *a > MEMORY_PRIORITY_LOW)?;
        return poner_memoria(pid, MEMORY_PRIORITY_LOW).then_some(antes);
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        None
    }
}

#[cfg(windows)]
fn leer_memoria(pid: u32) -> Option<u32> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        GetProcessInformation, OpenProcess, ProcessMemoryPriority, MEMORY_PRIORITY_INFORMATION, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut p = MEMORY_PRIORITY_INFORMATION { MemoryPriority: 0 };
        let ok = GetProcessInformation(h, ProcessMemoryPriority, &mut p as *mut _ as *mut _, std::mem::size_of_val(&p) as u32) != 0;
        CloseHandle(h);
        ok.then_some(p.MemoryPriority)
    }
}

#[cfg(windows)]
fn poner_memoria(pid: u32, prioridad: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, ProcessMemoryPriority, SetProcessInformation, MEMORY_PRIORITY_INFORMATION, PROCESS_SET_INFORMATION,
    };
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let p = MEMORY_PRIORITY_INFORMATION { MemoryPriority: prioridad };
        let ok = SetProcessInformation(h, ProcessMemoryPriority, &p as *const _ as *const _, std::mem::size_of_val(&p) as u32) != 0;
        CloseHandle(h);
        ok
    }
}
#[cfg(not(windows))]
fn poner_memoria(_: u32, _: u32) -> bool {
    false
}

/// CAZU v0.36: lo contrario del modo eficiencia, para el juego. Windows nunca le baja la
/// velocidad ni el reloj (aunque la ventana pierda el foco o salga un aviso encima).
#[cfg(windows)]
pub fn sin_ahorro(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{
        OpenProcess, ProcessPowerThrottling, SetProcessInformation, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
        PROCESS_POWER_THROTTLING_STATE, PROCESS_SET_INFORMATION,
    };
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let st = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
            StateMask: 0,
        };
        let ok = SetProcessInformation(h, ProcessPowerThrottling, &st as *const _ as *const _, std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32) != 0;
        CloseHandle(h);
        ok
    }
}
#[cfg(not(windows))]
pub fn sin_ahorro(_: u32) -> bool {
    false
}

/// Pone en modo eficiencia los programas de la lista (menos el juego y REX).
/// Devuelve los nombres de los programas afectados.
pub fn activar(juego_pid: u32) -> Vec<String> {
    let Ok(mut est) = ESTADO.lock() else { return vec![] };
    est.0 += 1;
    let Ok(mut sys) = System::new() else { return vec![] };
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let yo = std::process::id();
    // La ventana de REX (WebView2) también cede; el proceso de REX no, que lleva los trucos en vivo.
    // Solo la suya: la de un juego hecho con WebView2 cuelga del juego, y a esa no se la frena.
    let padre = |p: &sysinfo::Process| p.parent().map(|x| x.as_u32());
    let es_de_rex = |p: &sysinfo::Process| {
        padre(p) == Some(yo) || p.parent().and_then(|x| sys.process(x)).is_some_and(|x| padre(x) == Some(yo) && x.name() == p.name())
    };
    let mut nombres = Vec::new();
    for (pid, p) in sys.processes() {
        let pid = pid.as_u32();
        if pid == yo || pid == juego_pid || est.1.contains_key(&pid) {
            continue;
        }
        let n = p.name().to_string_lossy().to_lowercase();
        let de_rex = n == "msedgewebview2.exe" && es_de_rex(p);
        if (de_rex || LISTA.contains(&n.as_str())) && eficiencia(pid, true) {
            est.1.insert(pid, Tocado { memoria: bajar_memoria(pid), de_rex });
            if de_rex {
                continue;
            }
            let bonito = n.trim_end_matches(".exe").to_string();
            if !nombres.contains(&bonito) {
                nombres.push(bonito);
            }
        }
    }
    guardar(&est.1);
    nombres
}

/// v0.39: los programas en modo eficiencia quedan anotados por si REX se cierra de golpe;
/// al abrir REX otra vez, `recuperar` los devuelve a la normalidad.
fn archivo() -> std::path::PathBuf {
    std::env::temp_dir().join("rex_foco_pendiente.json")
}
fn guardar(pids: &HashMap<u32, Tocado>) {
    if pids.is_empty() {
        let _ = std::fs::remove_file(archivo());
    } else if let Ok(t) = serde_json::to_string(pids) {
        let _ = std::fs::write(archivo(), t);
    }
}

/// El archivo de antes (v0.44) era solo la lista de PIDs.
fn leer_pendiente(t: &str) -> HashMap<u32, Tocado> {
    serde_json::from_str(t).unwrap_or_else(|_| {
        serde_json::from_str::<Vec<u32>>(t).unwrap_or_default().into_iter().map(|p| (p, Tocado::default())).collect()
    })
}

fn normal(pid: u32, t: Tocado) -> bool {
    if let Some(antes) = t.memoria {
        poner_memoria(pid, antes);
    }
    eficiencia(pid, false)
}

/// Al abrir REX: si quedaron programas en modo eficiencia de una sesión anterior, quitárselo
/// (solo a los de la lista; a cualquier otro proceso no se le toca).
pub fn recuperar() {
    let Ok(t) = std::fs::read_to_string(archivo()) else { return };
    if let Ok(mut sys) = System::new() {
        sys.refresh_processes(ProcessesToUpdate::All, true);
        for (pid, tocado) in leer_pendiente(&t) {
            let lista = sys
                .process(sysinfo::Pid::from_u32(pid))
                .is_some_and(|p| LISTA.contains(&p.name().to_string_lossy().to_lowercase().as_str()));
            if lista {
                normal(pid, tocado);
            }
        }
    }
    let _ = std::fs::remove_file(archivo());
}

/// Al cerrar el juego: si ya no queda ninguno en foco, todo vuelve a la normalidad.
pub fn desactivar() -> usize {
    let Ok(mut est) = ESTADO.lock() else { return 0 };
    est.0 = est.0.saturating_sub(1);
    if est.0 > 0 {
        return 0;
    }
    let pids: Vec<(u32, Tocado)> = est.1.drain().collect();
    guardar(&est.1);
    pids.into_iter().filter(|&(p, t)| normal(p, t) && !t.de_rex).count()
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn pendiente_viejo_y_nuevo() {
        assert_eq!(super::leer_pendiente("[4,8]").len(), 2);
        assert!(super::leer_pendiente(r#"{"4":{"memoria":5,"de_rex":false}}"#)[&4].memoria == Some(5));
    }
    #[test]
    #[cfg(windows)] // CAZU: usa cmd.exe
    fn eficiencia_en_un_proceso_propio() {
        // Lanza un proceso inofensivo, lo pone en eficiencia y lo devuelve.
        let mut h = std::process::Command::new("cmd").args(["/C", "ping -n 3 127.0.0.1 >NUL"]).spawn().unwrap();
        assert!(super::eficiencia(h.id(), true));
        assert!(super::eficiencia(h.id(), false));
        let antes = super::leer_memoria(h.id());
        println!("prioridad de memoria al nacer: {antes:?}");
        assert!(antes.is_some(), "no se pudo leer: {}", std::io::Error::last_os_error());
        assert!(super::poner_memoria(h.id(), 5));
        assert_eq!(super::bajar_memoria(h.id()), Some(5));
        assert_eq!(super::leer_memoria(h.id()), Some(2));
        assert_eq!(super::bajar_memoria(h.id()), None); // ya estaba baja
        assert!(super::poner_memoria(h.id(), 5));
        assert_eq!(super::leer_memoria(h.id()), Some(5));
        let _ = h.kill();
    }
}
