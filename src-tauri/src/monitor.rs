//! Monitor de CPU, RAM, GPU y temperatura. Muestrea una vez por segundo solo cuando
//! la pantalla Monitor está abierta o hay un juego abierto desde REX; si no, duerme.
//! Durante cada partida guarda un resumen (media y máximo) para mostrarlo al cerrar.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

static VISIBLE: AtomicBool = AtomicBool::new(false);
/// Cada cuánto mide, en ms (Ajustes › Monitor).
static CADA_MS: AtomicU64 = AtomicU64::new(1000);
static JUEGO: AtomicU32 = AtomicU32::new(0);
static ARRANCADO: AtomicBool = AtomicBool::new(false);
static SESION: OnceLock<Mutex<Option<Resumen>>> = OnceLock::new();
/// Mini panel encima del juego (Ajustes › Monitor). None = apagado.
static MINI: Mutex<Option<Mini>> = Mutex::new(None);
/// 0 nada · 1 midiendo · 2 sin permiso · 3 falló (lo lee Ajustes).
static FPS_ESTADO: AtomicU8 = AtomicU8::new(0);

// PresentMon (Intel, MIT): se baja una vez, solo si el usuario quiere ver los FPS.
const PM_VERSION: &str = "2.6.1";
const PM_URL: &str = "https://github.com/GameTechDev/PresentMon/releases/download/v2.6.1/PresentMon-2.6.1-x64.exe";
const PM_HUELLA: &str = "809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a";

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct Mini {
    /// s/c/i + i/c/d (ver rex_monitor::mini::Config).
    pub pos: String,
    pub escala: f32,
    pub opacidad: u8,
    /// Qué se ve y en qué orden: fps, gen, bajo, ms, cpu, gpu, temp, ram, vram, bat.
    pub datos: Vec<String>,
}

#[derive(Serialize, Clone, Default, Debug)]
pub struct Resumen {
    pub muestras: u32,
    pub cpu_media: f32,
    pub cpu_max: f32,
    pub gpu_media: f32,
    pub gpu_max: f32,
    pub ram_max_gb: f32,
    pub temp_max: Option<f32>,
    pub juego_ram_max_gb: f32,
}

impl Resumen {
    fn sumar(&mut self, s: &rex_monitor::Snapshot) {
        let n = self.muestras as f32;
        let g = s.gpu_percent.unwrap_or(0.0);
        self.cpu_media = (self.cpu_media * n + s.cpu_percent) / (n + 1.0);
        self.gpu_media = (self.gpu_media * n + g) / (n + 1.0);
        self.cpu_max = self.cpu_max.max(s.cpu_percent);
        self.gpu_max = self.gpu_max.max(g);
        self.ram_max_gb = self.ram_max_gb.max(s.ram_used_bytes as f32 / 1_073_741_824.0);
        if let Some(t) = s.temperatures.iter().map(|t| t.celsius).reduce(f32::max) {
            self.temp_max = Some(self.temp_max.map_or(t, |x| x.max(t)));
        }
        if let Some(j) = &s.game {
            self.juego_ram_max_gb = self.juego_ram_max_gb.max(j.ram_bytes as f32 / 1_073_741_824.0);
        }
        self.muestras += 1;
    }
}

fn sesion() -> &'static Mutex<Option<Resumen>> {
    SESION.get_or_init(|| Mutex::new(None))
}

pub fn arrancar(app: &AppHandle) {
    if ARRANCADO.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let Ok(mut m) = rex_monitor::Monitor::new() else { return };
        let mut vuelta: u32 = 0;
        let mut medidor: Option<rex_monitor::fps::Medidor> = None;
        let mut sin_permiso_pid = 0u32; // no reintentar con el mismo juego
        loop {
            std::thread::sleep(Duration::from_millis(CADA_MS.load(Ordering::Relaxed)));
            vuelta = vuelta.wrapping_add(1);
            let pid = JUEGO.load(Ordering::Relaxed);
            let mini = MINI.lock().ok().and_then(|g| g.clone());
            // FPS: PresentMon solo vive mientras hay juego y el mini panel los pide.
            let quiere_fps = pid != 0 && mini.as_ref().is_some_and(|c| c.datos.iter().any(|d| matches!(d.as_str(), "fps" | "gen" | "bajo" | "ms")));
            if !quiere_fps || medidor.as_ref().is_some_and(|x| x.pid != pid) {
                medidor = None;
            }
            if quiere_fps && medidor.is_none() && sin_permiso_pid != pid {
                let exe = presentmon(&app);
                if exe.is_file() {
                    medidor = rex_monitor::fps::Medidor::arrancar(&exe, pid).ok();
                }
            }
            let mut fps = None;
            if let Some(md) = medidor.as_mut() {
                use rex_monitor::fps::Estado;
                match md.estado() {
                    Estado::Midiendo => {
                        FPS_ESTADO.store(1, Ordering::Relaxed);
                        fps = Some(md.tomar());
                    }
                    e => {
                        FPS_ESTADO.store(if e == Estado::SinPermiso { 2 } else { 3 }, Ordering::Relaxed);
                        if e == Estado::SinPermiso {
                            sin_permiso_pid = pid;
                        }
                        medidor = None;
                    }
                }
            }
            let visible = VISIBLE.load(Ordering::Relaxed) || mini.is_some();
            if !visible && pid == 0 {
                continue;
            }
            // Jugando con la pantalla Monitor cerrada, basta medir cada 3 s para el resumen:
            // leer los contadores de GPU y temperaturas cada segundo le quita CPU al juego.
            if !visible && !u64::from(vuelta).is_multiple_of((3000 / CADA_MS.load(Ordering::Relaxed)).max(1)) {
                continue;
            }
            let mut s = m.sample((pid != 0).then_some(pid));
            s.fps = fps;
            #[cfg(windows)]
            if let Some(c) = &mini {
                rex_monitor::mini::poner(trozos(&s, &c.datos));
            }
            if pid != 0 {
                if let Ok(mut g) = sesion().lock() {
                    g.get_or_insert_with(Resumen::default).sumar(&s);
                }
            }
            if VISIBLE.load(Ordering::Relaxed) {
                let _ = app.emit("rex://monitor", &s);
            }
        }
    });
}

/// Cambia cada cuánto mide el monitor (entre 0,5 y 5 s).
pub fn intervalo(ms: u64) {
    CADA_MS.store(ms.clamp(500, 5000), Ordering::Relaxed);
}

/// La interfaz avisa si la pantalla Monitor está a la vista.
#[tauri::command]
pub fn monitor_visible(app: AppHandle, si: bool) {
    arrancar(&app);
    VISIBLE.store(si, Ordering::Relaxed);
}

/// El acelerador avisa del juego abierto (para medir su uso) y lo quita al cerrarse.
pub fn juego_abierto(app: &AppHandle, pid: u32) {
    arrancar(app);
    if let Ok(mut g) = sesion().lock() {
        *g = Some(Resumen::default());
    }
    JUEGO.store(pid, Ordering::Relaxed);
}

/// Devuelve el resumen de la partida que acaba de terminar.
pub fn juego_cerrado() -> Option<Resumen> {
    JUEGO.store(0, Ordering::Relaxed);
    sesion().lock().ok()?.take().filter(|r| r.muestras > 0)
}

/// Cada 2 s mira si otro programa está a pantalla completa (juego, video) y avisa a la
/// interfaz con "rex://pantalla-completa" solo cuando cambia, para pausar los fondos
/// animados aunque el juego no lo haya abierto REX. Si la ventana de delante es REX, no cuenta.
pub fn vigilar_pantalla_completa(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut antes = false;
        loop {
            std::thread::sleep(Duration::from_secs(2));
            let ahora = otro_a_pantalla_completa();
            if ahora != antes {
                antes = ahora;
                let _ = app.emit("rex://pantalla-completa", ahora);
            }
        }
    });
}

#[cfg(windows)]
fn otro_a_pantalla_completa() -> bool {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Shell::SHQueryUserNotificationState;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut estado = 0;
    // 2 = QUNS_BUSY (pantalla completa sin borde), 3 = QUNS_RUNNING_D3D_FULL_SCREEN, 4 = presentación.
    if unsafe { SHQueryUserNotificationState(&mut estado) } != 0 || !(2..=4).contains(&estado) {
        return false;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
    pid != 0 && pid != unsafe { GetCurrentProcessId() }
}

#[cfg(not(windows))]
fn otro_a_pantalla_completa() -> bool {
    false
}

fn presentmon(app: &AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .unwrap_or_default()
        .join("herramientas")
        .join(format!("PresentMon-{PM_VERSION}.exe"))
}

/// Lo que se lee en el mini panel, en el orden que eligió el usuario.
#[cfg(windows)]
fn trozos(s: &rex_monitor::Snapshot, datos: &[String]) -> Vec<rex_monitor::mini::Trozo> {
    let t = |e: &str, v: String, alto: bool| rex_monitor::mini::Trozo { etiqueta: e.into(), valor: v, alto };
    let temp_cpu = s.temperatures.iter().map(|t| t.celsius).reduce(f32::max);
    let con_temp = datos.iter().any(|d| d == "temp");
    let grados = |c: Option<f32>| c.filter(|_| con_temp).map(|c| format!(" {c:.0}°")).unwrap_or_default();
    let gb = |b: u64| format!("{:.1} GB", b as f64 / 1_073_741_824.0);
    let estado = FPS_ESTADO.load(Ordering::Relaxed);
    let mut v = Vec::new();
    for d in datos {
        match (d.as_str(), s.fps) {
            ("fps", Some(f)) => v.push(t("FPS", format!("{:.0}", f.fps), f.fps > 0.0 && f.fps < 30.0)),
            ("fps", None) => v.push(t("FPS", if estado == 2 { "sin permiso".into() } else { "…".into() }, false)),
            ("gen", Some(f)) if f.generados >= 0.5 => v.push(t("FG", format!("+{:.0}", f.generados), false)),
            ("bajo", Some(f)) if f.bajo1 > 0.0 => v.push(t("1%", format!("{:.0}", f.bajo1), f.bajo1 < 30.0)),
            ("ms", Some(f)) if f.ms > 0.0 => v.push(t("MS", format!("{:.1}", f.ms), f.ms > 33.4)),
            ("cpu", _) => v.push(t("CPU", format!("{:.0}%{}", s.cpu_percent, grados(temp_cpu)), s.cpu_percent > 90.0 || temp_cpu.is_some_and(|c| con_temp && c > 90.0))),
            ("gpu", _) => match s.gpu_percent {
                Some(g) => v.push(t("GPU", format!("{g:.0}%{}", grados(s.gpu_temp)), g > 97.0 || s.gpu_temp.is_some_and(|c| con_temp && c > 85.0))),
                None => v.push(t("GPU", "n/d".into(), false)),
            },
            ("ram", _) => v.push(t("RAM", gb(s.ram_used_bytes), s.ram_total_bytes > 0 && s.ram_used_bytes * 10 > s.ram_total_bytes * 9)),
            ("vram", _) => {
                if let Some(b) = s.gpu_dedicated_bytes.filter(|b| *b > 0) {
                    v.push(t("VRAM", gb(b), false));
                }
            }
            ("bat", _) => {
                if let Some(p) = s.battery.as_ref().and_then(|b| b.percent) {
                    v.push(t("BAT", format!("{p}%"), p < 15));
                }
            }
            _ => {}
        }
    }
    v
}

/// Ajustes enciende, mueve o apaga el mini panel. `None` = apagado.
/// En Windows es una ventanita nativa (sin WebView); en Linux/Mac sigue la de la interfaz.
#[tauri::command]
pub fn monitor_mini(app: AppHandle, cfg: Option<Mini>) {
    arrancar(&app);
    #[cfg(windows)]
    match &cfg {
        Some(c) => rex_monitor::mini::mostrar(rex_monitor::mini::Config { pos: c.pos.clone(), escala: c.escala, opacidad: c.opacidad }),
        None => rex_monitor::mini::ocultar(),
    }
    if let Ok(mut g) = MINI.lock() {
        *g = cfg;
    }
}

#[derive(Serialize)]
pub struct FpsEstado {
    /// PresentMon ya está bajado.
    pub listo: bool,
    /// "" · "midiendo" · "sin_permiso" · "fallo"
    pub estado: &'static str,
}

#[tauri::command]
pub fn monitor_fps_estado(app: AppHandle) -> FpsEstado {
    let estado = match FPS_ESTADO.load(Ordering::Relaxed) {
        1 => "midiendo",
        2 => "sin_permiso",
        3 => "fallo",
        _ => "",
    };
    FpsEstado { listo: presentmon(&app).is_file(), estado }
}

/// Baja PresentMon de GitHub (Intel) y comprueba su huella antes de dejarlo.
#[tauri::command]
pub async fn monitor_fps_preparar(app: AppHandle) -> Result<(), String> {
    let destino = presentmon(&app);
    if destino.is_file() {
        return Ok(());
    }
    if let Some(d) = destino.parent() {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let (ruta, huella) = crate::descargas::a_archivo("presentmon", "PresentMon (FPS)", PM_URL, &destino).await?;
    if huella != PM_HUELLA {
        let _ = std::fs::remove_file(&ruta);
        return Err("PresentMon no coincide con la huella conocida (dañado o cambiado). No lo dejé.".into());
    }
    Ok(())
}

/// Windows solo deja medir FPS a administradores o al grupo «Usuarios del registro de
/// rendimiento». Pide permiso (UAC) UNA vez para meter al usuario en ese grupo.
/// Hace falta cerrar sesión y volver a entrar para que cuente.
#[tauri::command]
pub async fn monitor_fps_permiso() -> Result<(), String> {
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(permiso_windows).await.map_err(|e| e.to_string())?;
    #[cfg(not(windows))]
    Err("Solo hace falta en Windows".into())
}

#[cfg(windows)]
fn permiso_windows() -> Result<(), String> {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError};
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows_sys::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;
    let dom = std::env::var("USERDOMAIN").unwrap_or_default();
    let usr = std::env::var("USERNAME").unwrap_or_default();
    let ok = |s: &str| !s.is_empty() && s.chars().all(|c| c.is_alphanumeric() || " ._-$".contains(c));
    if !ok(&usr) || !(dom.is_empty() || ok(&dom)) {
        return Err("No reconozco tu nombre de usuario de Windows".into());
    }
    let quien = if dom.is_empty() { usr } else { format!("{dom}\\{usr}") };
    // S-1-5-32-559 = «Performance Log Users» en cualquier idioma de Windows.
    let ps = format!(
        "-NoProfile -WindowStyle Hidden -Command \"try {{ Add-LocalGroupMember -SID 'S-1-5-32-559' -Member '{quien}' -ErrorAction Stop }} catch {{ if ($_.FullyQualifiedErrorId -notmatch 'MemberExists') {{ exit 1 }} }}\""
    );
    let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (verbo, exe, params) = (w("runas"), w("powershell.exe"), w(&ps));
    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS;
        info.lpVerb = verbo.as_ptr();
        info.lpFile = exe.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_HIDE;
        if ShellExecuteExW(&mut info) == 0 {
            return Err(match GetLastError() {
                1223 => "No diste el permiso de administrador".into(),
                e => format!("Windows no dejó pedir el permiso (error {e})"),
            });
        }
        let mut code = 1u32;
        if !info.hProcess.is_null() {
            WaitForSingleObject(info.hProcess, INFINITE);
            GetExitCodeProcess(info.hProcess, &mut code);
            CloseHandle(info.hProcess);
        }
        if code != 0 {
            return Err("Windows no dejó añadirte al grupo de registro de rendimiento".into());
        }
    }
    Ok(())
}
