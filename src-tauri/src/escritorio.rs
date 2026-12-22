// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Ajustes de escritorio: abrir REX al encender el PC y dejarlo junto al reloj (bandeja).
//! El cierre a la bandeja lo hace la interfaz (onCloseRequested → ocultar la ventana).

use tauri::{AppHandle, Manager};

fn mostrar(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

static AVISOS_WINDOWS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// ¿Ajustes › Notificaciones deja mandar avisos de Windows?
pub fn avisos_windows() -> bool {
    AVISOS_WINDOWS.load(std::sync::atomic::Ordering::Relaxed)
}

/// Opciones de Ajustes que usa el núcleo: avisos de Windows y cada cuánto mide el monitor.
#[tauri::command]
pub fn ajustes_nucleo(avisos_windows: bool, monitor_ms: u64) {
    AVISOS_WINDOWS.store(avisos_windows, std::sync::atomic::Ordering::Relaxed);
    crate::monitor::intervalo(monitor_ms);
}

/// Abre la carpeta de datos de REX en el explorador de archivos.
#[tauri::command]
pub fn abrir_datos(app: AppHandle) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let programa = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(programa).arg(dir).spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Icono junto al reloj con «Abrir REX» y «Salir». `activar=false` lo quita.
/// Sin `async`: Tauri lo corre en el hilo principal, que es donde se crean los iconos.
#[tauri::command]
pub fn bandeja(app: AppHandle, activar: bool) -> Result<(), String> {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    if !activar {
        let _ = app.remove_tray_by_id("rex");
        return Ok(());
    }
    if app.tray_by_id("rex").is_some() {
        return Ok(());
    }
    let e = |x: tauri::Error| x.to_string();
    let abrir = MenuItem::with_id(&app, "rex-abrir", "Abrir REX", true, None::<&str>).map_err(e)?;
    let salir = MenuItem::with_id(&app, "rex-salir", "Salir de REX", true, None::<&str>).map_err(e)?;
    let menu = Menu::with_items(&app, &[&abrir, &salir]).map_err(e)?;
    let mut b = TrayIconBuilder::with_id("rex")
        .tooltip("REX")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, ev| match ev.id().as_ref() {
            "rex-abrir" => mostrar(app),
            "rex-salir" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|t, ev| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = ev {
                mostrar(t.app_handle());
            }
        });
    if let Some(i) = app.default_window_icon() {
        b = b.icon(i.clone());
    }
    b.build(&app).map_err(e)?;
    Ok(())
}

/// Abrir REX al encender el PC. `activar=None` solo dice cómo está.
#[tauri::command(async)]
pub fn inicio_sistema(activar: Option<bool>) -> Result<bool, String> {
    let exe = std::env::var("APPIMAGE").map(std::path::PathBuf::from).or_else(|_| std::env::current_exe()).map_err(|e| e.to_string())?;
    sistema::poner(&exe, activar)
}

#[cfg(windows)]
mod sistema {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const CLAVE: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    const SIN_VENTANA: u32 = 0x0800_0000;
    fn reg(args: &[&str]) -> bool {
        Command::new("reg").args(args).creation_flags(SIN_VENTANA).output().map(|o| o.status.success()).unwrap_or(false)
    }
    pub fn poner(exe: &std::path::Path, activar: Option<bool>) -> Result<bool, String> {
        match activar {
            Some(true) => {
                let v = format!("\"{}\"", exe.display());
                if !reg(&["add", CLAVE, "/v", "REX", "/t", "REG_SZ", "/d", &v, "/f"]) {
                    return Err("Windows no dejó añadir REX al inicio".into());
                }
            }
            Some(false) => {
                reg(&["delete", CLAVE, "/v", "REX", "/f"]);
            }
            None => {}
        }
        Ok(reg(&["query", CLAVE, "/v", "REX"]))
    }
}

#[cfg(not(windows))]
mod sistema {
    // Linux (y otros escritorios XDG): ~/.config/autostart/rex.desktop
    pub fn poner(exe: &std::path::Path, activar: Option<bool>) -> Result<bool, String> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))
            .ok_or("No encontré la carpeta de configuración")?;
        let f = base.join("autostart").join("rex.desktop");
        match activar {
            Some(true) => {
                std::fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
                let txt = format!("[Desktop Entry]\nType=Application\nName=REX\nExec=\"{}\"\nX-GNOME-Autostart-enabled=true\n", exe.display());
                std::fs::write(&f, txt).map_err(|e| e.to_string())?;
            }
            Some(false) => {
                let _ = std::fs::remove_file(&f);
            }
            None => {}
        }
        Ok(f.exists())
    }
}
