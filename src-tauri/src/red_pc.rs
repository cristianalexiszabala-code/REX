//! Lo que en Windows deja al teléfono sin llegar al PC aunque todo esté encendido:
//! el Firewall (Sunshine trae su regla; REX no la tenía) y la red marcada como «Pública».
//! REX solo avisa; la regla se pone si el usuario toca el botón (Windows pide permiso).
//! Firmado: CAZU
use serde::Serialize;

pub const REGLA: &str = "REX telefono";

#[derive(Serialize, Default)]
pub struct Diagnostico {
    /// false = falta la regla del Firewall para el puerto del teléfono.
    pub firewall: bool,
    /// true = Windows tiene la red como «Pública» (bloquea casi todo lo que entra).
    pub red_publica: bool,
    pub es_windows: bool,
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
    use windows_sys::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

    const SIN_VENTANA: u32 = 0x0800_0000;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().chain([0]).collect()
    }

    pub fn diagnostico() -> Diagnostico {
        let firewall = Command::new("netsh")
            .args(["advfirewall", "firewall", "show", "rule", &format!("name={REGLA}")])
            .creation_flags(SIN_VENTANA)
            .output()
            .map(|o| o.status.success())
            .unwrap_or(true); // si no se puede saber, no asustar
        let red_publica = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", "(Get-NetConnectionProfile | Where-Object IPv4Connectivity -ne 'Disconnected').NetworkCategory"])
            .creation_flags(SIN_VENTANA)
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).lines().any(|l| l.trim().eq_ignore_ascii_case("Public")))
            .unwrap_or(false);
        Diagnostico { firewall, red_publica, es_windows: true }
    }

    /// Pone la regla con netsh como administrador (aviso UAC de Windows) y espera.
    pub fn permitir(puerto: u16) -> Result<(), String> {
        // Solo direcciones de casa (las mismas que acepta puente::es_local) y solo para el .exe
        // de REX: con IPv6 pública el puerto no queda abierto a internet ni a otros programas.
        let programa = std::env::current_exe()
            .ok()
            .map(|p| p.to_string_lossy().into_owned())
            .filter(|p| !p.contains('"'))
            .map(|p| format!(" program=\"{p}\""))
            .unwrap_or_default();
        let params = w(&format!(
            "advfirewall firewall add rule name=\"{REGLA}\" dir=in action=allow protocol=TCP localport={puerto} remoteip=localsubnet,10.0.0.0/8,172.16.0.0/12,192.168.0.0/16,169.254.0.0/16,fc00::/7,fe80::/10 profile=private,public{programa}"
        ));
        let (verbo, archivo) = (w("runas"), w("netsh.exe"));
        unsafe {
            let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
            info.fMask = SEE_MASK_NOCLOSEPROCESS;
            info.lpVerb = verbo.as_ptr();
            info.lpFile = archivo.as_ptr();
            info.lpParameters = params.as_ptr();
            info.nShow = SW_HIDE;
            if ShellExecuteExW(&mut info) == 0 {
                return Err(match GetLastError() {
                    1223 => "No diste el permiso de Windows.".into(),
                    e => format!("Windows no dejó cambiar el Firewall (error {e})."),
                });
            }
            let h = info.hProcess as HANDLE;
            WaitForSingleObject(h, 60_000);
            let mut codigo = 1u32;
            GetExitCodeProcess(h, &mut codigo);
            CloseHandle(h);
            if codigo == 0 {
                Ok(())
            } else {
                Err(format!("netsh no pudo poner la regla (código {codigo})."))
            }
        }
    }
}

pub fn diagnostico() -> Diagnostico {
    #[cfg(windows)]
    return win::diagnostico();
    #[cfg(not(windows))]
    Diagnostico { firewall: true, red_publica: false, es_windows: false }
}

pub fn permitir_firewall(puerto: u16) -> Result<String, String> {
    #[cfg(windows)]
    {
        win::permitir(puerto)?;
        Ok("Listo: el Firewall de Windows ya deja entrar al teléfono (solo REX, puerto del teléfono).".into())
    }
    #[cfg(not(windows))]
    {
        let _ = puerto;
        Ok("En este sistema no hace falta.".into())
    }
}
