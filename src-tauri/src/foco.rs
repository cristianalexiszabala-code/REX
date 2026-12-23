//! Modo foco: mientras juegas, los programas de fondo (navegador, Discord, sincronización…)
//! pasan a «modo eficiencia» de Windows (EcoQoS): gastan menos CPU y energía, y el juego
//! se queda con más del límite de consumo que comparten CPU y gráfica en un portátil.
//! Al cerrar el juego se devuelven a la normalidad. No se cierra nada y no pide administrador.

use std::collections::HashSet;
use std::sync::{LazyLock, Mutex};
use sysinfo::{ProcessesToUpdate, System};

/// Programas de fondo conocidos. Nunca procesos del sistema.
pub const LISTA: &[&str] = &[
    "chrome.exe", "msedge.exe", "firefox.exe", "opera.exe", "opera_gx.exe", "brave.exe", "vivaldi.exe",
    "discord.exe", "spotify.exe", "onedrive.exe", "googledrivefs.exe", "dropbox.exe", "megasync.exe",
    "epicgameslauncher.exe", "steamwebhelper.exe", "ms-teams.exe", "teams.exe", "slack.exe",
    "whatsapp.exe", "telegram.exe", "qbittorrent.exe", "utorrent.exe", "ollama.exe", "ollama app.exe",
];

/// PIDs que REX puso en modo eficiencia, y cuántos juegos en foco hay abiertos.
static ESTADO: LazyLock<Mutex<(usize, HashSet<u32>)>> = LazyLock::new(Default::default);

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
    let mut nombres = Vec::new();
    for (pid, p) in sys.processes() {
        let pid = pid.as_u32();
        if pid == yo || pid == juego_pid || est.1.contains(&pid) {
            continue;
        }
        let n = p.name().to_string_lossy().to_lowercase();
        if LISTA.contains(&n.as_str()) && eficiencia(pid, true) {
            est.1.insert(pid);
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
fn guardar(pids: &HashSet<u32>) {
    if pids.is_empty() {
        let _ = std::fs::remove_file(archivo());
    } else if let Ok(t) = serde_json::to_string(pids) {
        let _ = std::fs::write(archivo(), t);
    }
}

/// Al abrir REX: si quedaron programas en modo eficiencia de una sesión anterior, quitárselo
/// (solo a los de la lista; a cualquier otro proceso no se le toca).
pub fn recuperar() {
    let Ok(t) = std::fs::read_to_string(archivo()) else { return };
    let pids: Vec<u32> = serde_json::from_str(&t).unwrap_or_default();
    if let Ok(mut sys) = System::new() {
        sys.refresh_processes(ProcessesToUpdate::All, true);
        for pid in pids {
            let lista = sys
                .process(sysinfo::Pid::from_u32(pid))
                .is_some_and(|p| LISTA.contains(&p.name().to_string_lossy().to_lowercase().as_str()));
            if lista {
                eficiencia(pid, false);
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
    let pids: Vec<u32> = est.1.drain().collect();
    guardar(&est.1);
    pids.into_iter().filter(|&p| eficiencia(p, false)).count()
}

#[cfg(test)]
mod pruebas {
    #[test]
    #[cfg(windows)] // CAZU: usa cmd.exe
    fn eficiencia_en_un_proceso_propio() {
        // Lanza un proceso inofensivo, lo pone en eficiencia y lo devuelve.
        let mut h = std::process::Command::new("cmd").args(["/C", "ping -n 3 127.0.0.1 >NUL"]).spawn().unwrap();
        assert!(super::eficiencia(h.id(), true));
        assert!(super::eficiencia(h.id(), false));
        let _ = h.kill();
    }
}
