//! Menú de trucos externo por memoria (para Unity IL2CPP como Price for Freedom,
//! donde BepInEx y MelonLoader no funcionan). No inyecta nada en el juego:
//! lee y escribe su memoria con las APIs de Windows, como un buscador de valores.
//! Solo para juegos de un jugador sin conexión ni anti-trampas.

pub mod guiada;
pub mod paquetes;
pub mod scan;
pub mod unity;

use scan::{Filter, Freezer, Hit, Memory, Scanner, Value, ValueType};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
type Proceso = scan::WinProcess;
#[cfg(target_os = "linux")]
type Proceso = scan::LinuxProcess;

struct Sesion {
    #[cfg(any(windows, target_os = "linux"))]
    proc: Arc<Proceso>,
    pid: u32,
    nombre: String,
    scanner: Option<Scanner>,
    guiada: Option<guiada::Guiada>,
}

#[derive(Default)]
pub struct EstadoMemoria {
    sesion: Mutex<Option<Sesion>>,
    congelados: Arc<Mutex<Freezer>>,
}

fn tipo(t: &str) -> Result<ValueType, String> {
    Ok(match t {
        "u8" | "byte" => ValueType::U8,
        "u16" | "entero2" => ValueType::U16,
        "i32" | "entero" => ValueType::I32,
        "i64" | "entero8" => ValueType::I64,
        "f32" | "decimal" => ValueType::F32,
        "f64" | "decimal8" => ValueType::F64,
        _ => return Err("Tipo no válido".into()),
    })
}

fn valor(t: ValueType, v: f64) -> Value {
    match t {
        ValueType::U8 => Value::U8(v as u8),
        ValueType::U16 => Value::U16(v as u16),
        ValueType::I32 => Value::I32(v as i32),
        ValueType::I64 => Value::I64(v as i64),
        ValueType::F32 => Value::F32(v as f32),
        ValueType::F64 => Value::F64(v),
    }
}

fn numero(v: Value) -> f64 {
    match v {
        Value::U8(x) => x as f64,
        Value::U16(x) => x as f64,
        Value::I32(x) => x as f64,
        Value::I64(x) => x as f64,
        Value::F32(x) => x as f64,
        Value::F64(x) => x,
    }
}

#[derive(Serialize)]
pub struct ProcesoInfo {
    pub pid: u32,
    nombre: String,
    ram_mb: u64,
}

/// Procesos que pueden ser juegos (más de 80 MB de RAM), de mayor a menor.
#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn mem_procesos() -> Vec<ProcesoInfo> {
    use sysinfo::{ProcessesToUpdate, System};
    let Ok(mut s) = System::new() else { return vec![] };
    s.refresh_processes(ProcessesToUpdate::All, true);
    let propio = std::process::id();
    const SISTEMA: &[&str] = &["rex", "xorg", "xwayland", "gnome-shell", "plasmashell", "kwin_wayland", "kwin_x11", "webkitwebprocess", "webkitnetworkprocess", "firefox", "chrome", "chromium", "code", "steamwebhelper", "wineserver", "explorer.exe", "msedgewebview2.exe", "svchost.exe", "dwm.exe", "rex.exe", "chrome.exe", "msedge.exe", "firefox.exe", "discord.exe", "code.exe", "claude.exe"];
    let mut v: Vec<ProcesoInfo> = s
        .processes()
        .iter()
        .filter(|(pid, p)| pid.as_u32() != propio && p.memory() > 80 << 20)
        .map(|(pid, p)| ProcesoInfo { pid: pid.as_u32(), nombre: p.name().to_string_lossy().to_string(), ram_mb: p.memory() >> 20 })
        .filter(|p| !SISTEMA.contains(&p.nombre.to_lowercase().as_str()))
        .collect();
    v.sort_by(|a, b| b.ram_mb.cmp(&a.ram_mb));
    v.truncate(25);
    v
}

#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn mem_abrir(app: AppHandle, estado: tauri::State<EstadoMemoria>, pid: u32, nombre: String) -> Result<String, String> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        let proc = Arc::new(Proceso::open(pid)?);
        iniciar_tecla(&app);
        let mut s = estado.sesion.lock().unwrap_or_else(|e| e.into_inner());
        // Antes de cambiar de juego: lo fijado del anterior no debe escribirse en este.
        estado.congelados.lock().unwrap_or_else(|e| e.into_inner()).entries.clear();
        *s = Some(Sesion { proc, pid, nombre: nombre.clone(), scanner: None, guiada: None });
        Ok(format!("Conectado a {nombre}"))
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (app, estado, pid, nombre);
        Err("Solo en Windows".into())
    }
}

#[derive(Serialize)]
pub struct Resultado {
    total: usize,
    muestra: Vec<(String, f64)>,
    /// Se llegó al tope de resultados sin mirar toda la memoria.
    recortado: bool,
}

fn resumen(s: &Scanner) -> Resultado {
    Resultado { total: s.total(), muestra: s.hits.iter().take(60).map(|h: &Hit| (format!("{:X}", h.addr), numero(h.value))).collect(), recortado: s.recortado }
}

#[derive(Clone, Serialize)]
struct Avance {
    hechos: u64,
    total: u64,
}

/// Primera búsqueda (en un hilo aparte: puede tardar unos segundos).
#[tauri::command]
/// `valor_buscado` = None → «valor desconocido» (se compara después con subió/bajó/cambió).
pub async fn mem_buscar(app: AppHandle, valor_buscado: Option<f64>, tipo_valor: String) -> Result<Resultado, String> {
    let t = tipo(&tipo_valor)?;
    #[cfg(any(windows, target_os = "linux"))]
    {
        let proc = {
            let e = app.state::<EstadoMemoria>();
            let g = e.sesion.lock().unwrap_or_else(|e| e.into_inner());
            g.as_ref().ok_or("Primero elige el juego")?.proc.clone()
        };
        let pid = proc.pid;
        let app2 = app.clone();
        let sc = tauri::async_runtime::spawn_blocking(move || {
            let mut ultimo = 0u64;
            let mut avance = |h: u64, tot: u64| {
                if h - ultimo > tot / 50 || h == tot {
                    ultimo = h;
                    let _ = app2.emit("mem-avance", Avance { hechos: h, total: tot });
                }
            };
            match valor_buscado {
                Some(v) => Scanner::first_scan(proc.as_ref() as &dyn Memory, valor(t, v), &mut avance),
                None => Scanner::first_scan_unknown(proc.as_ref() as &dyn Memory, t, &mut avance),
            }
        })
        .await
        .map_err(|e| e.to_string())?;
        let r = resumen(&sc);
        let e = app.state::<EstadoMemoria>();
        // Si mientras tanto se eligió otro juego, estas direcciones no son de ese.
        if let Some(s) = e.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|s| s.pid == pid) {
            s.scanner = Some(sc);
        }
        Ok(r)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (app, valor_buscado, t);
        Err("Solo en Windows".into())
    }
}

/// Siguiente búsqueda: "exacto" (con valor), "subio", "bajo", "cambio", "igual".
#[tauri::command]
pub async fn mem_siguiente(app: AppHandle, filtro: String, valor_buscado: Option<f64>) -> Result<Resultado, String> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        let (proc, mut sc, f) = {
            let e = app.state::<EstadoMemoria>();
            let mut g = e.sesion.lock().unwrap_or_else(|e| e.into_inner());
            let s = g.as_mut().ok_or("Primero elige el juego")?;
            let ty = s.scanner.as_ref().ok_or("Haz primero una búsqueda nueva")?.ty;
            // Antes de sacar la búsqueda: si falta el valor, no se debe perder lo ya filtrado.
            let f = match filtro.as_str() {
                "exacto" => Filter::Exact(valor(ty, valor_buscado.ok_or("Escribe el valor nuevo")?)),
                "subio" => Filter::Increased,
                "bajo" => Filter::Decreased,
                "cambio" => Filter::Changed,
                "igual" => Filter::Unchanged,
                _ => return Err("Filtro no válido".into()),
            };
            (s.proc.clone(), s.scanner.take().ok_or("Haz primero una búsqueda nueva")?, f)
        };
        let pid = proc.pid;
        let sc = tauri::async_runtime::spawn_blocking(move || {
            sc.next_scan(proc.as_ref() as &dyn Memory, f);
            sc
        })
        .await
        .map_err(|e| e.to_string())?;
        let r = resumen(&sc);
        let e = app.state::<EstadoMemoria>();
        // Si mientras tanto se eligió otro juego, estas direcciones no son de ese.
        if let Some(s) = e.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|s| s.pid == pid) {
            s.scanner = Some(sc);
        }
        Ok(r)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (app, filtro, valor_buscado);
        Err("Solo en Windows".into())
    }
}

fn direccion(d: &str) -> Result<u64, String> {
    u64::from_str_radix(d.trim_start_matches("0x"), 16).map_err(|_| "Dirección no válida".to_string())
}

/// Aviso de recorte: lo pedido no cabe en ese tipo de número.
fn aviso_recorte(pedido: f64, puesto: f64) -> String {
    format!(" (Pediste {pedido}: lo recorté a {puesto}, que es lo máximo que cabe.)")
}

#[cfg(any(windows, target_os = "linux"))]
const LLENO: &str = "Ya hay demasiados valores congelados. Descongela alguno antes (son muchos para el juego).";

/// Fija o suelta las direcciones escritas. Devuelve false si no cabía ninguna.
#[cfg(any(windows, target_os = "linux"))]
fn fijar(estado: &EstadoMemoria, hechos: &[guiada::Escrito], congelar: bool) -> bool {
    let mut c = estado.congelados.lock().unwrap_or_else(|e| e.into_inner());
    let mut fijadas = 0;
    for h in hechos {
        if congelar {
            fijadas += c.add(h.dir, h.puesto) as u32;
        } else {
            c.remove(h.dir);
        }
    }
    !congelar || fijadas > 0
}

/// Escribe un valor y comprueba que se quedó. Si `congelar` es true, REX lo vuelve a escribir cada 100 ms.
#[tauri::command]
pub async fn mem_poner(app: AppHandle, dir: String, valor_nuevo: f64, tipo_valor: String, congelar: bool) -> Result<String, String> {
    let a = direccion(&dir)?;
    if !valor_nuevo.is_finite() {
        return Err("Escribe un número".into());
    }
    let v = valor(tipo(&tipo_valor)?, valor_nuevo);
    #[cfg(any(windows, target_os = "linux"))]
    {
        tauri::async_runtime::spawn_blocking(move || {
            let estado = app.state::<EstadoMemoria>();
            let proc = proceso(&estado)?;
            let hecho = [guiada::cambiar(proc.as_ref() as &dyn Memory, a, v).ok_or("No pude escribir ahí (puede que el juego ya movió ese valor; busca otra vez)")?];
            if !fijar(&estado, &hecho, congelar) {
                return Err(LLENO.to_string());
            }
            // Sin ningún candado cogido: el congelador y los demás comandos siguen.
            std::thread::sleep(guiada::ESPERA_COMPROBAR);
            let puesto = numero(v);
            let recorte = if (puesto - valor_nuevo).abs() >= 1.0 { aviso_recorte(valor_nuevo, puesto) } else { String::new() };
            match guiada::comprobar(proc.as_ref() as &dyn Memory, &hecho) {
                guiada::Comprobado::Quedo(_) => Ok(format!("{} en {puesto} ✓{recorte}", if congelar { "Congelado" } else { "Puesto" })),
                // Ya fijado: el juego lo cambia y REX lo repone cada 100 ms.
                guiada::Comprobado::Devuelto(_) if congelar => Ok(format!("Fijado en {puesto}. El juego lo cambia todo el rato y REX lo repone.{recorte}")),
                guiada::Comprobado::Devuelto(x) => Ok(format!("El juego lo devolvió a {}. Pulsa «❄ Fijar» para mantenerlo.{recorte}", numero(x))),
                guiada::Comprobado::Movido => Err("El juego movió ese dato: búscalo otra vez.".into()),
            }
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (app, a, v, congelar);
        Err("Solo en Windows".into())
    }
}

/// Hay un juego abierto en el buscador de memoria o en el menú de trucos.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn en_uso(app: &AppHandle) -> bool {
    use tauri::Manager;
    app.state::<EstadoMemoria>().sesion.try_lock().map_or(true, |s| s.is_some())
}

/// El proceso del juego conectado (el candado se suelta enseguida).
#[cfg(any(windows, target_os = "linux"))]
fn proceso(estado: &EstadoMemoria) -> Result<Arc<Proceso>, String> {
    Ok(estado.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_ref().ok_or("Primero elige el juego")?.proc.clone())
}

#[tauri::command]
pub fn mem_leer(estado: tauri::State<EstadoMemoria>, dir: String, tipo_valor: String) -> Result<f64, String> {
    let a = direccion(&dir)?;
    let t = tipo(&tipo_valor)?;
    #[cfg(any(windows, target_os = "linux"))]
    {
        let g = estado.sesion.lock().unwrap_or_else(|e| e.into_inner());
        let s = g.as_ref().ok_or("Primero elige el juego")?;
        scan::read_value(s.proc.as_ref() as &dyn Memory, a, t).map(numero).ok_or("No pude leer esa dirección".into())
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (estado, a, t);
        Err("Solo en Windows".into())
    }
}

#[derive(Serialize)]
pub struct EstadoSesion {
    pub conectado: bool,
    pub pid: u32,
    nombre: String,
    resultados: usize,
    congelados: usize,
}

#[tauri::command]
pub fn mem_estado(estado: tauri::State<EstadoMemoria>) -> EstadoSesion {
    let g = estado.sesion.lock().unwrap_or_else(|e| e.into_inner());
    let c = estado.congelados.lock().unwrap_or_else(|e| e.into_inner()).entries.len();
    match g.as_ref() {
        Some(s) => EstadoSesion { conectado: true, pid: s.pid, nombre: s.nombre.clone(), resultados: s.scanner.as_ref().map_or(0, |x| x.total()), congelados: c },
        None => EstadoSesion { conectado: false, pid: 0, nombre: String::new(), resultados: 0, congelados: 0 },
    }
}

#[tauri::command]
pub fn mem_cerrar(estado: tauri::State<EstadoMemoria>) {
    detener_tecla();
    estado.congelados.lock().unwrap_or_else(|e| e.into_inner()).entries.clear();
    *estado.sesion.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/* ---------- trucos guardados por juego ---------- */

#[derive(Serialize, Deserialize, Clone)]
pub struct TrucoGuardado {
    nombre: String,
    tipo: String,
    valor: f64,
    #[serde(default)]
    congelar: bool,
}

fn archivo_trucos(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("trucos_memoria.json"))
}

#[tauri::command]
pub fn mem_trucos(app: AppHandle, juego: String) -> Vec<TrucoGuardado> {
    let Ok(p) = archivo_trucos(&app) else { return vec![] };
    let todo: serde_json::Value = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    serde_json::from_value(todo.get(juego.to_lowercase()).cloned().unwrap_or_default()).unwrap_or_default()
}

#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn mem_trucos_guardar(app: AppHandle, juego: String, trucos: Vec<TrucoGuardado>) -> Result<(), String> {
    let p = archivo_trucos(&app)?;
    let mut todo: serde_json::Map<String, serde_json::Value> = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    todo.insert(juego.to_lowercase(), serde_json::to_value(trucos).map_err(|e| e.to_string())?);
    let tmp = p.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&todo).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(tmp, p).map_err(|e| e.to_string())
}

/* ---------- ventana flotante y tecla Insert ---------- */

/// Abre (o muestra) la ventana flotante del menú de trucos, siempre encima del juego.
///
/// Es `async` a propósito: en Windows, crear una ventana desde un comando síncrono
/// bloquea WebView2 y la ventana sale en blanco (aviso de la documentación de Tauri).
#[tauri::command]
pub async fn menu_flotante(app: AppHandle, mostrar: Option<bool>) -> Result<(), String> {
    alternar(&app, mostrar)
}

/// Deben ser IGUALES a los `additionalBrowserArgs` de la ventana principal en
/// tauri.conf.json: WebView2 no deja crear una segunda ventana con otros argumentos
/// (sale en blanco y no carga nada).
pub(crate) const ARGS_NAVEGADOR: &str = "--disable-features=msWebOOUI,msPdfOOUI --autoplay-policy=no-user-gesture-required";

pub(crate) fn alternar(app: &AppHandle, mostrar: Option<bool>) -> Result<(), String> {
    // Con un juego de consola abierto, la tecla de trucos abre el panel de ese juego.
    if mostrar != Some(false) && crate::emu_juego::hay_juego() {
        return crate::emu_juego::panel(app, None);
    }
    if let Some(w) = app.get_webview_window("trucos") {
        let visible = w.is_visible().unwrap_or(false);
        let quiero = mostrar.unwrap_or(!visible);
        if quiero {
            let _ = w.show();
            let _ = w.set_focus();
        } else {
            let _ = w.hide();
            // Escondida se queda unos minutos (Insert la vuelve a mostrar con la búsqueda a
            // medias); si nadie la abre, se cierra para soltar la memoria del navegador.
            // Los valores congelados siguen: los lleva Rust, no la ventana.
            static ESCONDIDA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let turno = ESCONDIDA.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
            let app2 = app.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_secs(600)).await;
                if ESCONDIDA.load(std::sync::atomic::Ordering::SeqCst) != turno {
                    return; // se volvió a esconder después: ese turno decide
                }
                if let Some(w) = app2.get_webview_window("trucos") {
                    if !w.is_visible().unwrap_or(true) {
                        let _ = w.close();
                    }
                }
            });
        }
        return Ok(());
    }
    if mostrar == Some(false) {
        return Ok(());
    }
    tauri::WebviewWindowBuilder::new(app, "trucos", tauri::WebviewUrl::App("trucos.html".into()))
        .title("REX · Trucos")
        .inner_size(440.0, 640.0)
        .position(40.0, 60.0)
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(true)
        .additional_browser_args(ARGS_NAVEGADOR)
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Hilo que vuelve a escribir los valores congelados cada 100 ms.
pub fn iniciar_congelador(app: &AppHandle) {
    let app = app.clone();
    let mut vueltas = 0u32;
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(100));
        vueltas = vueltas.wrapping_add(1);
        let e = app.state::<EstadoMemoria>();
        #[cfg(any(windows, target_os = "linux"))]
        {
            let proc = match e.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                Some(s) => s.proc.clone(),
                None => continue,
            };
            let mut c = e.congelados.lock().unwrap_or_else(|e| e.into_inner());
            // Sin nada fijo también hay que notar que el juego se cerró: basta mirarlo cada segundo.
            if c.entries.is_empty() && vueltas % 10 != 0 {
                continue;
            }
            if !proc.vivo() {
                drop(c);
                e.congelados.lock().unwrap_or_else(|e| e.into_inner()).entries.clear();
                *e.sesion.lock().unwrap_or_else(|e| e.into_inner()) = None;
                detener_tecla();
                let _ = app.emit("mem-cerrado", ());
                continue;
            }
            let soltadas = c.apply(proc.as_ref() as &dyn Memory);
            drop(c);
            if !soltadas.is_empty() {
                let _ = app.emit("mem-soltado", soltadas.iter().map(|a| format!("{a:X}")).collect::<Vec<_>>());
            }
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        let _ = (&e, vueltas);
    });
}

/// Tecla Insert global (aunque el juego tenga el foco) con RegisterHotKey.
/// Solo mientras hay un juego conectado, o delante y sin menú propio (trucos_enlace.rs),
/// para no quitarle Insert al menú de dentro ni a otros programas.
#[cfg(windows)]
static HILO_TECLA: Mutex<Option<u32>> = Mutex::new(None);

#[cfg(windows)]
pub fn iniciar_tecla(app: &AppHandle) {
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};
    let mut h = HILO_TECLA.lock().unwrap_or_else(|e| e.into_inner());
    if h.is_some() {
        return;
    }
    let app = app.clone();
    let t = crate::modmenu::tecla();
    let modos = MOD_NOREPEAT | if t.ctrl { MOD_CONTROL } else { 0 } | if t.alt { MOD_ALT } else { 0 } | if t.shift { MOD_SHIFT } else { 0 };
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let _ = tx.send(GetCurrentThreadId());
        if RegisterHotKey(std::ptr::null_mut(), 0x5245, modos, t.c as u32) == 0 {
            let _ = app.emit("mem-tecla", format!("La tecla {} ya la usa otro programa; usa el botón de REX.", t.n));
            *HILO_TECLA.lock().unwrap_or_else(|e| e.into_inner()) = None;
            return;
        }
        let mut msg: MSG = core::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_HOTKEY {
                let a = app.clone();
                let _ = app.run_on_main_thread(move || {
                    crate::trucos_enlace::tecla(&a);
                });
            }
        }
        UnregisterHotKey(std::ptr::null_mut(), 0x5245);
    });
    *h = rx.recv().ok();
}

#[cfg(windows)]
pub fn detener_tecla() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
    if let Some(id) = HILO_TECLA.lock().unwrap_or_else(|e| e.into_inner()).take() {
        unsafe {
            PostThreadMessageW(id, WM_QUIT, 0, 0);
        }
    }
}

/// CAZU (Linux): Insert global con el plugin global-shortcut. Funciona en X11 y en
/// XWayland; en Wayland puro el sistema puede no dejarlo (queda el botón de REX).
#[cfg(target_os = "linux")]
pub fn iniciar_tecla(app: &AppHandle) {
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
    let gs = app.global_shortcut();
    let tecla = atajo_linux();
    if gs.is_registered(tecla) {
        return;
    }
    let r = gs.on_shortcut(tecla, |a, _, ev| {
        if ev.state() == ShortcutState::Pressed {
            let a2 = a.clone();
            let _ = a.run_on_main_thread(move || {
                crate::trucos_enlace::tecla(&a2);
            });
        }
    });
    if r.is_err() {
        let _ = app.emit("mem-tecla", "Linux no dejó usar la tecla global del menú (pasa en Wayland); usa el botón de REX.");
    }
    *APP_TECLA.lock().unwrap() = Some((app.clone(), tecla));
}
#[cfg(target_os = "linux")]
static APP_TECLA: Mutex<Option<(AppHandle, tauri_plugin_global_shortcut::Shortcut)>> = Mutex::new(None);
#[cfg(target_os = "linux")]
fn atajo_linux() -> tauri_plugin_global_shortcut::Shortcut {
    use tauri_plugin_global_shortcut::{Code, Shortcut};
    crate::modmenu::tecla().n.parse().unwrap_or_else(|_| Shortcut::new(None, Code::Insert))
}
#[cfg(target_os = "linux")]
pub fn detener_tecla() {
    use tauri_plugin_global_shortcut::GlobalShortcutExt;
    if let Some((a, tecla)) = APP_TECLA.lock().unwrap().take() {
        let _ = a.global_shortcut().unregister(tecla);
    }
}
#[cfg(not(any(windows, target_os = "linux")))]
pub fn iniciar_tecla(_app: &AppHandle) {}
#[cfg(not(any(windows, target_os = "linux")))]
pub fn detener_tecla() {}

/// En Ajustes se eligió otra tecla: si la global está puesta, se cambia al momento.
pub fn cambiar_tecla(app: &AppHandle) {
    #[cfg(windows)]
    let puesta = HILO_TECLA.lock().unwrap_or_else(|e| e.into_inner()).is_some();
    #[cfg(target_os = "linux")]
    let puesta = APP_TECLA.lock().unwrap().is_some();
    #[cfg(not(any(windows, target_os = "linux")))]
    let puesta = false;
    if puesta {
        detener_tecla();
        iniciar_tecla(app);
    }
}

#[cfg(test)]
mod pruebas {
    use super::scan::*;

    #[test]
    fn busca_cambia_y_congela_en_memoria_simulada() {
        let m = FakeMemory::new(0x10000, 4096);
        m.write(0x10010, &500i32.to_le_bytes());
        m.write(0x10100, &500i32.to_le_bytes());
        let mut s = Scanner::first_scan(&m, Value::I32(500), |_, _| {});
        assert!(s.hits.len() >= 2);
        m.write(0x10010, &450i32.to_le_bytes());
        s.next_scan(&m, Filter::Exact(Value::I32(450)));
        assert_eq!(s.hits.len(), 1);
        assert_eq!(s.hits[0].addr, 0x10010);
        assert!(write_value(&m, 0x10010, Value::I32(99999)));
        assert_eq!(read_value(&m, 0x10010, ValueType::I32), Some(Value::I32(99999)));
    }
}

/// CAZU (Linux): busca, cambia y congela un valor en un proceso de verdad (un hijo).
#[cfg(all(test, target_os = "linux"))]
mod pruebas_linux {
    use super::scan::*;
    #[test]
    fn lee_y_escribe_otro_proceso() {
        // Un hijo con un número conocido en su memoria: python guarda el valor en el montón.
        let mut h = std::process::Command::new("python3")
            .args(["-c", "import ctypes,time,sys\nb=(ctypes.c_int32*4)(0x5EC4E7,1,2,3)\nprint(ctypes.addressof(b),flush=True)\ntime.sleep(5)\nprint(b[0],flush=True)"])
            .stdout(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        use std::io::BufRead;
        let mut out = std::io::BufReader::new(h.stdout.take().unwrap());
        let mut l = String::new();
        out.read_line(&mut l).unwrap();
        let dir: u64 = l.trim().parse().unwrap();
        let p = LinuxProcess::open(h.id()).unwrap();
        assert!(p.vivo());
        let s = Scanner::first_scan(&p, Value::I32(0x5EC4E7), |_, _| {});
        assert!(s.hits.iter().any(|x| x.addr == dir), "no encontró el valor");
        assert!(write_value(&p, dir, Value::I32(4242)));
        l.clear();
        out.read_line(&mut l).unwrap();
        assert_eq!(l.trim(), "4242");
        let _ = h.wait();
    }
}

/* ---------- explorador de objetos Unity (IL2CPP y Mono) ---------- */

/// Un valor encontrado dentro de un objeto del juego, listo para mostrar y editar
/// con `mem_poner` (dirección + tipo).
#[derive(Serialize)]
pub struct ValorUnity {
    clase: String,
    objeto: String,
    etiqueta: String,
    campo: String,
    direccion: String,
    tipo: String,
    valor: f64,
    /// Nombre en palabras sencillas ("💰 Dinero") o vacío si no es de los comunes.
    sencillo: String,
}

#[derive(Serialize)]
pub struct ResultadoUnity {
    motor: String,
    campos: usize,
    objetos: usize,
    valores: Vec<ValorUnity>,
}

#[derive(Clone, Serialize)]
struct AvanceUnity {
    paso: String,
    hechos: u64,
    total: u64,
}

/// Campos de texto que sirven para poner nombre a cada objeto (p. ej. "MainCharacter").
const ETIQUETAS: &[&str] = &["characterId", "characterName", "playerName", "displayName", "id", "Id", "itemId"];
/// Campos que apuntan a otro objeto que sí tiene nombre (p. ej. en Price for Freedom
/// CombatCharacter.characterData → Character.characterData → GameData+Character.characterId).
const ETIQUETAS_PUNTERO: &[&str] = &["characterData", "combatData", "character", "owner", "data"];

/// Nombre legible de un objeto: su campo de texto de nombre, o el de un objeto al que apunta (hasta 3 saltos).
#[cfg(windows)]
fn etiqueta_de(m: &dyn Memory, obj: u64, campos: &[unity::Campo], profundidad: u32) -> Option<String> {
    let mut b = [0u8; 8];
    let ptr = |a: u64, b: &mut [u8; 8]| m.read(a, b).then(|| u64::from_le_bytes(*b)).filter(|p| *p > 0x10000);
    let clase = ptr(obj, &mut b)?;
    let de_clase = campos.iter().filter(|c| c.clase == clase);
    for c in de_clase.clone().filter(|c| c.tipo == unity::TipoCampo::Texto && ETIQUETAS.contains(&c.nombre.as_str())) {
        if let Some(t) = ptr(obj + c.offset as u64, &mut b).and_then(|p| unity::leer_texto_net(m, p)).filter(|t| !t.is_empty()) {
            return Some(t);
        }
    }
    if profundidad == 0 {
        return None;
    }
    for c in de_clase.filter(|c| ETIQUETAS_PUNTERO.contains(&c.nombre.as_str()) && matches!(c.tipo, unity::TipoCampo::Otro(0x12) | unity::TipoCampo::Otro(0x15))) {
        if let Some(t) = ptr(obj + c.offset as u64, &mut b).and_then(|p| etiqueta_de(m, p, campos, profundidad - 1)) {
            return Some(t);
        }
    }
    None
}

/// Busca en el juego conectado los campos con esos nombres (o los típicos: dinero, vida,
/// experiencia…) y los objetos vivos que los tienen. Tarda unos segundos.
#[tauri::command]
pub async fn unity_explorar(app: AppHandle, nombres: Option<Vec<String>>, clase: Option<String>) -> Result<ResultadoUnity, String> {
    #[cfg(windows)]
    {
        let proc = {
            let e = app.state::<EstadoMemoria>();
            let g = e.sesion.lock().unwrap_or_else(|e| e.into_inner());
            g.as_ref().ok_or("Primero elige el juego")?.proc.clone()
        };
        let app2 = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let m = proc.as_ref() as &dyn Memory;
            // Sin nombres: REX busca por parecido (dinero, vida, ataque… en varios idiomas).
            let pedidos_nombres = nombres.filter(|n| !n.is_empty());
            let mut buscar: Vec<String> = pedidos_nombres.clone().unwrap_or_default();
            buscar.extend(ETIQUETAS.iter().chain(ETIQUETAS_PUNTERO).map(|s| s.to_string()));
            let mut ultimo = 0u64;
            let mut av = |paso: &str, h: u64, t: u64| {
                if h < ultimo || h - ultimo > t / 40 || h == t {
                    ultimo = h;
                    let _ = app2.emit("unity-avance", AvanceUnity { paso: paso.into(), hechos: h, total: t });
                }
            };
            let comun = |n: &str| paquetes::categoria(n).is_some();
            let hallados = match &pedidos_nombres {
                Some(_) => unity::buscar_campos(m, &buscar, &mut av),
                None => unity::buscar_campos_por(m, &|n| comun(n) || buscar.iter().any(|b| b == n), &mut av),
            };
            let todos: Vec<unity::Campo> = hallados.into_iter().filter(|c| !c.estatico).collect();
            // Solo los datos pedidos (no los que sirven para poner nombre) deciden qué clases mostrar.
            let pedidos = |c: &unity::Campo| match &pedidos_nombres {
                Some(p) => p.contains(&c.nombre),
                None => comun(&c.nombre) && !unity::es_del_motor(&c.espacio),
            };
            let campos: Vec<unity::Campo> = todos
                .iter()
                .filter(|c| pedidos(c) && c.tipo.numerico() && clase.as_deref().is_none_or(|k| c.clase_nombre == k))
                .cloned()
                .collect();
            if campos.is_empty() {
                return Err("No encontré esos datos. ¿Es un juego Unity y ya estás dentro de una partida?".to_string());
            }
            let motor = format!("{:?}", campos[0].motor);
            let mut clases: Vec<(u64, unity::Motor)> = campos.iter().map(|c| (c.clase, c.motor)).collect();
            clases.sort_by_key(|c| c.0);
            clases.dedup_by_key(|c| c.0);
            // Con muchas clases, menos objetos de cada una: si no, tardaría minutos.
            let max = if clases.len() > 150 { 60 } else { 300 };
            let objs = unity::buscar_objetos(m, &clases, max, |h, t| av("Buscando objetos", h, t));
            let mut valores = Vec::new();
            for (k, lista) in &objs {
                let de_clase: Vec<&unity::Campo> = campos.iter().filter(|c| c.clase == *k).collect();
                for &o in lista {
                    let etiqueta = if de_clase.first().is_some_and(|c| c.motor == unity::Motor::Il2cpp) { etiqueta_de(m, o, &todos, 3).unwrap_or_default() } else { String::new() };
                    for c in de_clase.iter().filter(|c| c.tipo.numerico() && c.tipo != unity::TipoCampo::Bool) {
                        let Some(v) = unity::leer_campo(m, o, c) else { continue };
                        if !v.is_finite() || v.abs() > 1e12 {
                            continue; // objeto falso o ya liberado
                        }
                        let tipo = match c.tipo {
                            unity::TipoCampo::F32 => "f32",
                            unity::TipoCampo::F64 => "f64",
                            unity::TipoCampo::I64 => "i64",
                            _ => "i32",
                        };
                        valores.push(ValorUnity {
                            clase: if c.espacio.is_empty() { c.clase_nombre.clone() } else { format!("{}.{}", c.espacio, c.clase_nombre) },
                            objeto: format!("{o:X}"),
                            etiqueta: etiqueta.clone(),
                            campo: c.nombre.clone(),
                            direccion: format!("{:X}", o + c.offset as u64),
                            tipo: tipo.into(),
                            valor: v,
                            sencillo: paquetes::categoria(&c.nombre).map(|(i, n)| format!("{i} {n}")).unwrap_or_default(),
                        });
                    }
                }
            }
            // Primero lo que se entiende (dinero, vida…), y dentro, lo del jugador.
            let jugador = |v: &ValorUnity| {
                let t = format!("{} {}", v.clase, v.etiqueta).to_lowercase();
                !["player", "hero", "main", "jugador", "protag"].iter().any(|k| t.contains(k))
            };
            valores.sort_by(|a, b| {
                let grupo = |v: &ValorUnity| paquetes::orden(v.sencillo.split(' ').next().unwrap_or(""));
                (grupo(a), paquetes::es_ruido(&a.campo), jugador(a), &a.clase, &a.etiqueta, &a.objeto, &a.campo)
                    .cmp(&(grupo(b), paquetes::es_ruido(&b.campo), jugador(b), &b.clase, &b.etiqueta, &b.objeto, &b.campo))
            });
            // Tope por grupo: que un dato repetido en mil enemigos no deje fuera a los demás.
            let mut cuantos: std::collections::HashMap<String, usize> = Default::default();
            valores.retain(|v| {
                let n = cuantos.entry(v.sencillo.split(' ').next().unwrap_or("").to_string()).or_default();
                *n += 1;
                *n <= 250
            });
            Ok(ResultadoUnity { motor, campos: campos.len(), objetos: objs.values().map(|v| v.len()).sum(), valores })
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[cfg(not(windows))]
    {
        let _ = (app, nombres, clase);
        Err("Solo en Windows".into())
    }
}

/* ---------- búsqueda guiada (cualquier motor, sin elegir tipo) ---------- */

#[derive(Serialize)]
pub struct MotorInfo {
    motor: String,
    consejo: String,
    /// "casi seguro" / "probable" (detector de la Biblioteca) o "" si solo se miró la carpeta.
    certeza: String,
    /// Otros motores que también encajan (p. ej. NW.js además de RPG Maker MZ).
    otros: Vec<String>,
    paquete: paquetes::Paquete,
    /// Antitrampas o modo en línea: solo se avisa.
    aviso: String,
}

/// Motor de un juego a partir de su .exe: detector completo (motores.rs) en la carpeta del
/// .exe y, si no sale nada, hasta 3 carpetas arriba (Unreal pone el .exe en Binaries/Win64).
/// Godot con el .pck metido dentro del .exe se reconoce por "GDPC" al final del archivo.
/// El último valor son los antitrampas encontrados (de cualquier carpeta revisada).
pub fn motor_de_exe(exe: &std::path::Path) -> (String, String, Vec<String>, Vec<String>) {
    let mut dir = exe.parent();
    let mut anti = Vec::new();
    for _ in 0..4 {
        let Some(d) = dir else { break };
        if let Ok(det) = crate::motores::detectar(d) {
            for a in det.antitrampas {
                if !anti.contains(&a) {
                    anti.push(a);
                }
            }
            let mut res = det.resultados.into_iter();
            if let Some(p) = res.next() {
                return (p.motor, p.certeza, res.map(|r| r.motor).collect(), anti);
            }
        }
        dir = d.parent();
    }
    if godot_embebido(exe) {
        return ("Godot".into(), "casi seguro".into(), vec![], anti);
    }
    let m = exe.parent().map_or("Desconocido", guiada::motor_de_carpeta);
    (m.into(), String::new(), vec![], anti)
}

fn godot_embebido(exe: &std::path::Path) -> bool {
    use std::io::{Read, Seek, SeekFrom};
    let Ok(mut f) = std::fs::File::open(exe) else { return false };
    let mut fin = [0u8; 4];
    f.seek(SeekFrom::End(-4)).is_ok() && f.read_exact(&mut fin).is_ok() && &fin == b"GDPC"
}

/// El .exe del juego conectado.
fn exe_conectado(estado: &EstadoMemoria) -> Option<std::path::PathBuf> {
    use sysinfo::{Pid, ProcessesToUpdate, System};
    let pid = estado.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map(|s| s.pid)?;
    let mut s = System::new().ok()?;
    s.refresh_processes(ProcessesToUpdate::Some(&[Pid::from_u32(pid)]), true);
    s.process(Pid::from_u32(pid)).and_then(|p| p.exe()).map(|e| e.to_path_buf())
}

/// ¿Hay un juego conectado por memoria?
#[cfg(windows)]
pub(crate) fn conectado(app: &AppHandle) -> bool {
    app.state::<EstadoMemoria>().sesion.lock().unwrap_or_else(|e| e.into_inner()).is_some()
}

/// Carpeta del juego conectado, para abrir sus partidas sin salir del juego.
#[tauri::command]
pub async fn mem_carpeta(estado: tauri::State<'_, EstadoMemoria>) -> Result<String, String> {
    let exe = exe_conectado(&estado).ok_or("Primero elige el juego en «⚡ En vivo» y pulsa Conectar.")?;
    tauri::async_runtime::spawn_blocking(move || crate::cheats::carpeta_de_exe(&exe).display().to_string()).await.map_err(|e| e.to_string())
}

/// Qué motor usa el juego conectado y qué cheats trae REX para ese motor.
#[tauri::command]
pub async fn mem_motor(estado: tauri::State<'_, EstadoMemoria>) -> Result<MotorInfo, String> {
    let exe = exe_conectado(&estado);
    let (motor, certeza, otros, anti) = match exe {
        Some(e) => tauri::async_runtime::spawn_blocking(move || motor_de_exe(&e)).await.map_err(|e| e.to_string())?,
        None => ("Desconocido".into(), String::new(), vec![], vec![]),
    };
    let aviso = paquetes::aviso(&motor, &anti);
    let paquete = paquetes::paquete(&motor);
    let consejo = match guiada::consejo(&motor) {
        c if paquete.familia == "otro" || paquete.familia == "unity" => c.to_string(),
        _ => paquete.resumen.to_string(),
    };
    Ok(MotorInfo { motor, consejo, certeza, otros, paquete, aviso })
}

#[derive(Serialize)]
pub struct PistaUi {
    dir: String,
    forma: &'static str,
    numero: f64,
}

#[derive(Serialize)]
pub struct ResultadoGuiado {
    total: usize,
    pistas: Vec<PistaUi>,
    forma: Option<&'static str>,
    /// Aún se comparan fotos de la memoria («no sé el número»).
    sin_numero: bool,
    /// Lo que hay que decirle al usuario (escala, «conservo los de antes»…).
    aviso: String,
    /// El filtro no dejó ninguna y se conservaron las de antes.
    conservado: bool,
    hay_atras: bool,
}

fn resumen_guiado(g: &guiada::Guiada) -> ResultadoGuiado {
    ResultadoGuiado {
        total: g.total(),
        pistas: g.pistas.iter().take(30).map(|p| PistaUi { dir: format!("{:X}", p.dir), forma: p.codif.nombre(), numero: p.numero }).collect(),
        forma: g.forma_principal().map(|c| c.nombre()),
        sin_numero: g.barra.is_some(),
        aviso: g.nota_escala().unwrap_or_default(),
        conservado: false,
        hay_atras: g.hay_atras(),
    }
}

/// Saca la búsqueda, la trabaja sin candados y la devuelve (si el juego sigue siendo el mismo).
#[cfg(any(windows, target_os = "linux"))]
async fn con_guiada<T: Send + 'static>(app: AppHandle, hacer: impl FnOnce(&dyn Memory, &mut guiada::Guiada) -> T + Send + 'static) -> Result<(ResultadoGuiado, T), String> {
    let (proc, mut g) = {
        let e = app.state::<EstadoMemoria>();
        let mut s = e.sesion.lock().unwrap_or_else(|e| e.into_inner());
        let s = s.as_mut().ok_or("Primero elige el juego")?;
        (s.proc.clone(), s.guiada.take().ok_or("Empieza escribiendo el número que ves")?)
    };
    let pid = proc.pid;
    let (g, t) = tauri::async_runtime::spawn_blocking(move || {
        let t = hacer(proc.as_ref() as &dyn Memory, &mut g);
        (g, t)
    })
    .await
    .map_err(|e| e.to_string())?;
    let out = resumen_guiado(&g);
    if let Some(s) = app.state::<EstadoMemoria>().sesion.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|s| s.pid == pid) {
        s.guiada = Some(g);
    }
    Ok((out, t))
}

/// Primera pasada (con número o sin él), con la barra de avance.
#[cfg(any(windows, target_os = "linux"))]
async fn empezar(app: AppHandle, hacer: impl FnOnce(&dyn Memory, &mut dyn FnMut(u64, u64)) -> guiada::Guiada + Send + 'static) -> Result<ResultadoGuiado, String> {
    let proc = proceso(&app.state::<EstadoMemoria>())?;
    let pid = proc.pid;
    let app2 = app.clone();
    let g = tauri::async_runtime::spawn_blocking(move || {
        let mut ultimo = 0u64;
        let mut avance = |h: u64, tot: u64| {
            if h < ultimo || h - ultimo > tot / 50 || h == tot {
                ultimo = h;
                let _ = app2.emit("mem-avance", Avance { hechos: h, total: tot });
            }
        };
        hacer(proc.as_ref() as &dyn Memory, &mut avance)
    })
    .await
    .map_err(|e| e.to_string())?;
    let r = resumen_guiado(&g);
    if let Some(s) = app.state::<EstadoMemoria>().sesion.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|s| s.pid == pid) {
        s.guiada = Some(g);
    }
    Ok(r)
}

/// Paso 1: «¿Cuánto ves en pantalla?». Busca en todas las formas a la vez.
/// `motor` (opcional): busca solo con las formas de ese motor; si no sale nada, prueba todas
/// y, por último, el número escalado (centavos, porcentajes…).
#[tauri::command]
pub async fn mem_guiada_buscar(app: AppHandle, numero: f64, motor: Option<String>) -> Result<ResultadoGuiado, String> {
    if !numero.is_finite() {
        return Err("Escribe el número que ves".into());
    }
    #[cfg(any(windows, target_os = "linux"))]
    {
        empezar(app, move |mem, avance| {
            let p = paquetes::paquete(motor.as_deref().unwrap_or(""));
            let mut g = guiada::Guiada::buscar_en(mem, numero, &p.formas, p.molde, &mut *avance);
            if g.pistas.is_empty() && p.formas.len() < guiada::Codif::TODAS.len() {
                g = guiada::Guiada::buscar(mem, numero, &mut *avance);
            }
            if g.pistas.is_empty() {
                g = guiada::Guiada::buscar_escalado(mem, numero, &mut *avance);
            }
            g
        })
        .await
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (app, motor);
        Err("Solo en Windows".into())
    }
}

/// «Es una barra, no veo el número».
#[tauri::command]
pub async fn mem_guiada_sin_numero(app: AppHandle, motor: Option<String>) -> Result<ResultadoGuiado, String> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        empezar(app, move |mem, avance| {
            let p = paquetes::paquete(motor.as_deref().unwrap_or(""));
            guiada::Guiada::sin_numero(mem, &p.formas, p.molde, avance)
        })
        .await
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (app, motor);
        Err("Solo en Windows".into())
    }
}

/// Paso 2 y siguientes: «Ahora vale…», «Subió», «Bajó», «Cambió», «No cambió».
#[tauri::command]
pub async fn mem_guiada_filtrar(app: AppHandle, filtro: String, numero: Option<f64>) -> Result<ResultadoGuiado, String> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        let (mut out, r) = con_guiada(app, move |mem, g| g.filtrar(mem, &filtro, numero)).await?;
        if let Some(a) = r? {
            out.aviso = a;
            out.conservado = true;
        }
        Ok(out)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (app, filtro, numero);
        Err("Solo en Windows".into())
    }
}

/// «↶ Paso atrás»: las pistas de antes del último filtro.
#[tauri::command]
pub async fn mem_guiada_atras(app: AppHandle) -> Result<ResultadoGuiado, String> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        let (out, ok) = con_guiada(app, |_, g| g.atras()).await?;
        if !ok {
            return Err("No hay un paso anterior".into());
        }
        Ok(out)
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = app;
        Err("Solo en Windows".into())
    }
}

/// Cambia el número y comprueba que se quedó. `dir` vacío = a todas las que quedan (solo si
/// son 12 o menos): así no hace falta saber cuál es la buena.
#[tauri::command]
pub async fn mem_guiada_poner(app: AppHandle, dir: String, numero: f64, congelar: bool) -> Result<String, String> {
    if !numero.is_finite() {
        return Err("Escribe el número nuevo".into());
    }
    let a = if dir.is_empty() { None } else { Some(direccion(&dir)?) };
    #[cfg(any(windows, target_os = "linux"))]
    {
        tauri::async_runtime::spawn_blocking(move || {
            let estado = app.state::<EstadoMemoria>();
            let (proc, elegidas) = {
                let g = estado.sesion.lock().unwrap_or_else(|e| e.into_inner());
                let s = g.as_ref().ok_or("Primero elige el juego")?;
                let gu = s.guiada.as_ref().ok_or("Empieza escribiendo el número que ves")?;
                if a.is_none() && (gu.barra.is_some() || gu.pistas.len() > 12) {
                    return Err("Aún quedan muchas. Cambia el número en el juego y pulsa otra vez.".to_string());
                }
                (s.proc.clone(), gu.pistas.iter().filter(|p| a.is_none_or(|a| p.dir == a)).cloned().collect::<Vec<_>>())
            };
            let mem = proc.as_ref() as &dyn Memory;
            let mut recorte = String::new();
            let hechos: Vec<guiada::Escrito> = elegidas
                .iter()
                .filter_map(|p| {
                    let (v, recortado) = p.escribir(numero);
                    if recortado {
                        recorte = aviso_recorte(numero, p.leer(v).unwrap_or_default());
                    }
                    guiada::cambiar(mem, p.dir, v)
                })
                .collect();
            if hechos.is_empty() {
                return Err("No pude cambiarlo (puede que el juego movió ese dato; búscalo otra vez)".into());
            }
            if !fijar(&estado, &hechos, congelar) {
                return Err(LLENO.to_string());
            }
            // Se recuerda lo que había la primera vez («↺ Como estaba»).
            if let Some(gu) = estado.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|s| s.pid == proc.pid).and_then(|s| s.guiada.as_mut()) {
                for h in &hechos {
                    if !gu.originales.iter().any(|x| x.0 == h.dir) {
                        gu.originales.push((h.dir, h.antes));
                    }
                }
            }
            std::thread::sleep(guiada::ESPERA_COMPROBAR);
            let hecho = if congelar { "Fijado" } else { "Puesto" };
            match guiada::comprobar(mem, &hechos) {
                guiada::Comprobado::Quedo(q) if q.len() == elegidas.len() => Ok(format!("{hecho} en {numero} ✓{recorte}")),
                guiada::Comprobado::Quedo(q) => {
                    if let Some(gu) = estado.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|s| s.pid == proc.pid).and_then(|s| s.guiada.as_mut()) {
                        gu.conservar(&q);
                    }
                    Ok(format!("{hecho} en {numero} ✓. Se quedó en {} de {} copias; me quedo con esas.{recorte}", q.len(), elegidas.len()))
                }
                guiada::Comprobado::Devuelto(_) if congelar => Ok(format!("Fijado en {numero}. El juego lo cambia todo el rato y REX lo repone.{recorte}")),
                guiada::Comprobado::Devuelto(_) => Ok(format!("El juego lo devolvió a como estaba. Pulsa «❄ Fijar» para mantenerlo.{recorte}")),
                guiada::Comprobado::Movido => Err("El juego movió ese dato: búscalo otra vez.".into()),
            }
        })
        .await
        .map_err(|e| e.to_string())?
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (app, a, congelar);
        Err("Solo en Windows".into())
    }
}

/// «↺ Como estaba»: repone lo que había antes de cambiar y suelta lo fijado.
#[tauri::command]
pub async fn mem_guiada_volver(app: AppHandle) -> Result<String, String> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        let estado = app.state::<EstadoMemoria>();
        let (proc, viejos) = {
            let mut g = estado.sesion.lock().unwrap_or_else(|e| e.into_inner());
            let s = g.as_mut().ok_or("Primero elige el juego")?;
            let v = s.guiada.as_mut().map(|g| std::mem::take(&mut g.originales)).unwrap_or_default();
            (s.proc.clone(), v)
        };
        if viejos.is_empty() {
            return Err("Todavía no cambiaste nada".into());
        }
        let mut c = estado.congelados.lock().unwrap_or_else(|e| e.into_inner());
        let mut hechas = 0;
        for (d, v) in &viejos {
            c.remove(*d);
            hechas += scan::write_value(proc.as_ref() as &dyn Memory, *d, *v) as usize;
        }
        if hechas == 0 {
            return Err("No pude reponerlo: el juego movió ese dato.".into());
        }
        Ok("Puse lo que había antes ✓".into())
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = app;
        Err("Solo en Windows".into())
    }
}
