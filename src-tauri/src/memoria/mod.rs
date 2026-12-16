//! Menú de trucos externo por memoria (para Unity IL2CPP como Price for Freedom,
//! donde BepInEx y MelonLoader no funcionan). No inyecta nada en el juego:
//! lee y escribe su memoria con las APIs de Windows, como un buscador de valores.
//! Solo para juegos de un jugador sin conexión ni anti-trampas.

pub mod scan;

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
}

#[derive(Default)]
pub struct EstadoMemoria {
    sesion: Mutex<Option<Sesion>>,
    congelados: Arc<Mutex<Freezer>>,
}

fn tipo(t: &str) -> Result<ValueType, String> {
    Ok(match t {
        "i32" | "entero" => ValueType::I32,
        "i64" | "entero8" => ValueType::I64,
        "f32" | "decimal" => ValueType::F32,
        "f64" | "decimal8" => ValueType::F64,
        _ => return Err("Tipo no válido".into()),
    })
}

fn valor(t: ValueType, v: f64) -> Value {
    match t {
        ValueType::I32 => Value::I32(v as i32),
        ValueType::I64 => Value::I64(v as i64),
        ValueType::F32 => Value::F32(v as f32),
        ValueType::F64 => Value::F64(v),
    }
}

fn numero(v: Value) -> f64 {
    match v {
        Value::I32(x) => x as f64,
        Value::I64(x) => x as f64,
        Value::F32(x) => x as f64,
        Value::F64(x) => x,
    }
}

#[derive(Serialize)]
pub struct ProcesoInfo {
    pid: u32,
    nombre: String,
    ram_mb: u64,
}

/// Procesos que pueden ser juegos (más de 80 MB de RAM), de mayor a menor.
#[tauri::command]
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

#[tauri::command]
pub fn mem_abrir(app: AppHandle, estado: tauri::State<EstadoMemoria>, pid: u32, nombre: String) -> Result<String, String> {
    #[cfg(any(windows, target_os = "linux"))]
    {
        let proc = Arc::new(Proceso::open(pid)?);
        iniciar_tecla(&app);
        *estado.sesion.lock().unwrap_or_else(|e| e.into_inner()) = Some(Sesion { proc, pid, nombre: nombre.clone(), scanner: None });
        estado.congelados.lock().unwrap_or_else(|e| e.into_inner()).entries.clear();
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
}

fn resumen(s: &Scanner) -> Resultado {
    Resultado { total: s.hits.len(), muestra: s.hits.iter().take(60).map(|h: &Hit| (format!("{:X}", h.addr), numero(h.value))).collect() }
}

#[derive(Clone, Serialize)]
struct Avance {
    hechos: u64,
    total: u64,
}

/// Primera búsqueda (en un hilo aparte: puede tardar unos segundos).
#[tauri::command]
pub async fn mem_buscar(app: AppHandle, valor_buscado: f64, tipo_valor: String) -> Result<Resultado, String> {
    let t = tipo(&tipo_valor)?;
    #[cfg(any(windows, target_os = "linux"))]
    {
        let proc = {
            let e = app.state::<EstadoMemoria>();
            let g = e.sesion.lock().unwrap_or_else(|e| e.into_inner());
            g.as_ref().ok_or("Primero elige el juego")?.proc.clone()
        };
        let app2 = app.clone();
        let sc = tauri::async_runtime::spawn_blocking(move || {
            let mut ultimo = 0u64;
            Scanner::first_scan(proc.as_ref() as &dyn Memory, valor(t, valor_buscado), |h, tot| {
                if h - ultimo > tot / 50 || h == tot {
                    ultimo = h;
                    let _ = app2.emit("mem-avance", Avance { hechos: h, total: tot });
                }
            })
        })
        .await
        .map_err(|e| e.to_string())?;
        let r = resumen(&sc);
        let e = app.state::<EstadoMemoria>();
        if let Some(s) = e.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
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
        let (proc, mut sc) = {
            let e = app.state::<EstadoMemoria>();
            let mut g = e.sesion.lock().unwrap_or_else(|e| e.into_inner());
            let s = g.as_mut().ok_or("Primero elige el juego")?;
            (s.proc.clone(), s.scanner.take().ok_or("Haz primero una búsqueda nueva")?)
        };
        let f = match filtro.as_str() {
            "exacto" => Filter::Exact(valor(sc.ty, valor_buscado.ok_or("Escribe el valor nuevo")?)),
            "subio" => Filter::Increased,
            "bajo" => Filter::Decreased,
            "cambio" => Filter::Changed,
            "igual" => Filter::Unchanged,
            _ => return Err("Filtro no válido".into()),
        };
        let sc = tauri::async_runtime::spawn_blocking(move || {
            sc.next_scan(proc.as_ref() as &dyn Memory, f);
            sc
        })
        .await
        .map_err(|e| e.to_string())?;
        let r = resumen(&sc);
        let e = app.state::<EstadoMemoria>();
        if let Some(s) = e.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_mut() {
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

/// Escribe un valor. Si `congelar` es true, REX lo vuelve a escribir cada 100 ms.
#[tauri::command]
pub fn mem_poner(estado: tauri::State<EstadoMemoria>, dir: String, valor_nuevo: f64, tipo_valor: String, congelar: bool) -> Result<String, String> {
    let a = direccion(&dir)?;
    let v = valor(tipo(&tipo_valor)?, valor_nuevo);
    #[cfg(any(windows, target_os = "linux"))]
    {
        let g = estado.sesion.lock().unwrap_or_else(|e| e.into_inner());
        let s = g.as_ref().ok_or("Primero elige el juego")?;
        if !scan::write_value(s.proc.as_ref() as &dyn Memory, a, v) {
            return Err("No pude escribir ahí (puede que el juego ya movió ese valor; busca otra vez)".into());
        }
        let mut c = estado.congelados.lock().unwrap_or_else(|e| e.into_inner());
        if congelar {
            c.add(a, v);
        } else {
            c.remove(a);
        }
        Ok(if congelar { format!("Congelado en {valor_nuevo}") } else { format!("Puesto en {valor_nuevo}") })
    }
    #[cfg(not(any(windows, target_os = "linux")))]
    {
        let _ = (estado, a, v, congelar);
        Err("Solo en Windows".into())
    }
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
    conectado: bool,
    pid: u32,
    nombre: String,
    resultados: usize,
    congelados: usize,
}

#[tauri::command]
pub fn mem_estado(estado: tauri::State<EstadoMemoria>) -> EstadoSesion {
    let g = estado.sesion.lock().unwrap_or_else(|e| e.into_inner());
    let c = estado.congelados.lock().unwrap_or_else(|e| e.into_inner()).entries.len();
    match g.as_ref() {
        Some(s) => EstadoSesion { conectado: true, pid: s.pid, nombre: s.nombre.clone(), resultados: s.scanner.as_ref().map_or(0, |x| x.hits.len()), congelados: c },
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

#[tauri::command]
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
#[tauri::command]
pub fn menu_flotante(app: AppHandle, mostrar: Option<bool>) -> Result<(), String> {
    alternar(&app, mostrar)
}

fn alternar(app: &AppHandle, mostrar: Option<bool>) -> Result<(), String> {
    if let Some(w) = app.get_webview_window("trucos") {
        let visible = w.is_visible().unwrap_or(false);
        let quiero = mostrar.unwrap_or(!visible);
        if quiero {
            let _ = w.show();
            let _ = w.set_focus();
        } else {
            let _ = w.hide();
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
        .build()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Hilo que vuelve a escribir los valores congelados cada 100 ms.
pub fn iniciar_congelador(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_millis(100));
        let e = app.state::<EstadoMemoria>();
        #[cfg(any(windows, target_os = "linux"))]
        {
            let proc = match e.sesion.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
                Some(s) => s.proc.clone(),
                None => continue,
            };
            let mut c = e.congelados.lock().unwrap_or_else(|e| e.into_inner());
            if c.entries.is_empty() {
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
        let _ = &e;
    });
}

/// Tecla Insert global (aunque el juego tenga el foco) con RegisterHotKey.
/// Solo mientras hay un juego conectado, para no quitarle Insert al menú dentro
/// de los juegos RPG Maker ni a otros programas.
#[cfg(windows)]
static HILO_TECLA: Mutex<Option<u32>> = Mutex::new(None);

#[cfg(windows)]
pub fn iniciar_tecla(app: &AppHandle) {
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, VK_INSERT};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};
    let mut h = HILO_TECLA.lock().unwrap_or_else(|e| e.into_inner());
    if h.is_some() {
        return;
    }
    let app = app.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || unsafe {
        let _ = tx.send(GetCurrentThreadId());
        if RegisterHotKey(std::ptr::null_mut(), 0x5245, MOD_NOREPEAT, VK_INSERT as u32) == 0 {
            let _ = app.emit("mem-tecla", "La tecla Insert ya la usa otro programa; usa el botón de REX.");
            *HILO_TECLA.lock().unwrap_or_else(|e| e.into_inner()) = None;
            return;
        }
        let mut msg: MSG = core::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            if msg.message == WM_HOTKEY {
                let a = app.clone();
                let _ = app.run_on_main_thread(move || {
                    let _ = alternar(&a, None);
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
    use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut, ShortcutState};
    let gs = app.global_shortcut();
    let tecla = Shortcut::new(None, Code::Insert);
    if gs.is_registered(tecla) {
        return;
    }
    let r = gs.on_shortcut(tecla, |a, _, ev| {
        if ev.state() == ShortcutState::Pressed {
            let a2 = a.clone();
            let _ = a.run_on_main_thread(move || {
                let _ = alternar(&a2, None);
            });
        }
    });
    if r.is_err() {
        let _ = app.emit("mem-tecla", "Linux no dejó usar la tecla Insert global (pasa en Wayland); usa el botón de REX.");
    }
    *APP_TECLA.lock().unwrap() = Some(app.clone());
}
#[cfg(target_os = "linux")]
static APP_TECLA: Mutex<Option<AppHandle>> = Mutex::new(None);
#[cfg(target_os = "linux")]
pub fn detener_tecla() {
    use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Shortcut};
    if let Some(a) = APP_TECLA.lock().unwrap().take() {
        let _ = a.global_shortcut().unregister(Shortcut::new(None, Code::Insert));
    }
}
#[cfg(not(any(windows, target_os = "linux")))]
pub fn iniciar_tecla(_app: &AppHandle) {}
#[cfg(not(any(windows, target_os = "linux")))]
pub fn detener_tecla() {}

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
