// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Ajustes de escritorio: abrir REX al encender el PC y dejarlo junto al reloj (bandeja).
//! El cierre lo decide la interfaz (rex-escritorio.js, onCloseRequested): pregunta o queda en la bandeja.

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use tauri::{AppHandle, Emitter, Manager};

/// REX se abrió con el PC y sigue escondido junto al reloj (`--oculto`).
static ESCONDIDO: AtomicBool = AtomicBool::new(false);

/// `--oculto` (lo pone «Abrir REX al encender el PC»): deja el icono junto al reloj y no muestra la ventana.
pub fn esconder_si_toca(app: &AppHandle, args: &[String]) {
    if args.iter().any(|a| a == "--oculto") {
        // Sin icono no habría cómo abrirla: entonces se muestra como siempre.
        ESCONDIDO.store(bandeja(app.clone(), true).is_ok(), Ordering::Relaxed);
    }
}

pub fn escondido() -> bool {
    ESCONDIDO.load(Ordering::Relaxed)
}

/// Lo pregunta la interfaz al cargar: escondido entra sin animaciones, saludo ni sonido.
#[tauri::command]
pub fn arranque_oculto() -> bool {
    escondido()
}

pub fn mostrar(app: &AppHandle) {
    ESCONDIDO.store(false, Ordering::Relaxed);
    crate::webview_ram::despertar(app);
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Veces que se pidió cerrar sin que la interfaz contestara.
static SIN_RESPUESTA: AtomicU8 = AtomicU8::new(0);

/// La X, Alt+F4 o «Salir» junto al reloj. La interfaz pregunta y contesta con `cierre_visto`;
/// si se quedó pegada, a la tercera vez REX se cierra igual para no dejar una ventana imposible de cerrar.
pub fn cierre_pedido(app: &AppHandle) {
    crate::webview_ram::despertar(app); // si dormía, la página tiene que poder preguntar
    if SIN_RESPUESTA.fetch_add(1, Ordering::Relaxed) >= 2 {
        app.exit(0);
    }
}

#[tauri::command]
pub fn cierre_visto() {
    SIN_RESPUESTA.store(0, Ordering::Relaxed);
}

/// Cierra REX del todo (ya preguntó la interfaz).
#[tauri::command]
pub fn rex_salir(app: AppHandle) {
    app.exit(0);
}

/// Abre la página donde se saca la clave de cada traductor. Solo estas direcciones.
#[tauri::command(async)]
pub fn abrir_clave(servicio: String) -> Result<(), String> {
    let url = match servicio.as_str() {
        "gemini" => "https://aistudio.google.com/apikey",
        "fancontrol" => "https://github.com/Rem0o/FanControl.Releases",
        "groq" => "https://console.groq.com/keys",
        "chatgpt" => "https://platform.openai.com/api-keys",
        "deepseek" => "https://platform.deepseek.com/api_keys",
        "azure" => "https://portal.azure.com/",
        "deepl" => "https://www.deepl.com/your-account/keys",
        "google" => "https://console.cloud.google.com/apis/credentials",
        "mistral" => "https://console.mistral.ai/api-keys",
        "cerebras" => "https://cloud.cerebras.ai/",
        "openrouter" => "https://openrouter.ai/settings/keys",
        "ollama" => "https://ollama.com/download",
        _ => return Err("No conozco ese traductor".into()),
    };
    let programa = if cfg!(windows) { "explorer" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(programa).arg(url).spawn().map(|_| ()).map_err(|e| format!("No pude abrir el navegador: {e}"))
}

static AVISOS_WINDOWS: AtomicBool = AtomicBool::new(true);

/// ¿Ajustes › Notificaciones deja mandar avisos de Windows?
pub fn avisos_windows() -> bool {
    AVISOS_WINDOWS.load(Ordering::Relaxed)
}

/// Opciones de Ajustes que usa el núcleo: avisos de Windows y cada cuánto mide el monitor.
#[tauri::command]
pub fn ajustes_nucleo(avisos_windows: bool, monitor_ms: u64) {
    AVISOS_WINDOWS.store(avisos_windows, Ordering::Relaxed);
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
    // Se esconde en vez de quitarse: al volver a crearlo, cada clic del menú contaría doble.
    if let Some(t) = app.tray_by_id("rex") {
        return t.set_visible(activar).map_err(|e| e.to_string());
    }
    if !activar {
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
            "rex-salir" => {
                cierre_pedido(app);
                let _ = app.emit("bandeja", "salir");
            }
            // Juegos, modo y celular: los atiende la interfaz (rex-escritorio.js).
            id => {
                crate::webview_ram::despertar(app);
                let _ = app.emit("bandeja", id);
            }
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

#[derive(serde::Deserialize)]
pub struct Opcion {
    id: String,
    texto: String,
    #[serde(default)]
    marcada: bool,
}

/// Lo que muestra el menú junto al reloj, ya en el idioma de REX.
#[derive(serde::Deserialize)]
pub struct MenuBandeja {
    abrir: String,
    salir: String,
    juegos: Vec<Opcion>,
    modo: String,
    modos: Vec<Opcion>,
    celular: Opcion,
}

/// Pone al día el menú junto al reloj. Sin icono no hace nada.
/// Sin `async`: los menús se crean en el hilo principal.
#[tauri::command]
pub fn bandeja_menu(app: AppHandle, menu: MenuBandeja) -> Result<(), String> {
    use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder, SubmenuBuilder};
    let Some(icono) = app.tray_by_id("rex") else {
        return Ok(());
    };
    let e = |x: tauri::Error| x.to_string();
    // «&» en un menú de Windows marca la letra de atajo: se escribe doble.
    let limpio = |t: &str| t.replace('&', "&&");
    let marca = |o: &Opcion| CheckMenuItemBuilder::with_id(&o.id, limpio(&o.texto)).checked(o.marcada).build(&app).map_err(e);
    let mut m = MenuBuilder::new(&app).text("rex-abrir", limpio(&menu.abrir)).separator();
    for j in &menu.juegos {
        m = m.item(&MenuItemBuilder::with_id(&j.id, limpio(&j.texto)).build(&app).map_err(e)?);
    }
    if !menu.juegos.is_empty() {
        m = m.separator();
    }
    let mut modos = SubmenuBuilder::new(&app, limpio(&menu.modo));
    for o in &menu.modos {
        modos = modos.item(&marca(o)?);
    }
    let modos = modos.build().map_err(e)?;
    let celular = marca(&menu.celular)?;
    let m = m.item(&modos).item(&celular).separator().text("rex-salir", limpio(&menu.salir)).build().map_err(e)?;
    icono.set_menu(Some(m)).map_err(e)
}

/// Abrir REX al encender el PC. `activar=None` solo dice cómo está. `oculto`: empieza junto al reloj.
#[tauri::command(async)]
pub fn inicio_sistema(activar: Option<bool>, oculto: Option<bool>) -> Result<bool, String> {
    let exe = std::env::var("APPIMAGE").map(std::path::PathBuf::from).or_else(|_| std::env::current_exe()).map_err(|e| e.to_string())?;
    sistema::poner(&exe, activar, if oculto == Some(true) { " --oculto" } else { "" })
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
    pub fn poner(exe: &std::path::Path, activar: Option<bool>, extra: &str) -> Result<bool, String> {
        match activar {
            Some(true) => {
                let v = format!("\"{}\"{extra}", exe.display());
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
    pub fn poner(exe: &std::path::Path, activar: Option<bool>, extra: &str) -> Result<bool, String> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| std::path::Path::new(&h).join(".config")))
            .ok_or("No encontré la carpeta de configuración")?;
        let f = base.join("autostart").join("rex.desktop");
        match activar {
            Some(true) => {
                std::fs::create_dir_all(f.parent().unwrap()).map_err(|e| e.to_string())?;
                let txt = format!("[Desktop Entry]\nType=Application\nName=REX\nExec=\"{}\"{extra}\nX-GNOME-Autostart-enabled=true\n", exe.display());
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
