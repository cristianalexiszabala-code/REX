//! Monitor de CPU, RAM, GPU y temperatura. Muestrea una vez por segundo solo cuando
//! la pantalla Monitor está abierta o hay un juego abierto desde REX; si no, duerme.
//! Durante cada partida guarda un resumen (media y máximo) para mostrarlo al cerrar.

use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

static VISIBLE: AtomicBool = AtomicBool::new(false);
static JUEGO: AtomicU32 = AtomicU32::new(0);
static ARRANCADO: AtomicBool = AtomicBool::new(false);
static SESION: OnceLock<Mutex<Option<Resumen>>> = OnceLock::new();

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
        loop {
            std::thread::sleep(Duration::from_secs(1));
            vuelta = vuelta.wrapping_add(1);
            let pid = JUEGO.load(Ordering::Relaxed);
            let visible = VISIBLE.load(Ordering::Relaxed);
            if !visible && pid == 0 {
                continue;
            }
            // Jugando con la pantalla Monitor cerrada, basta medir cada 3 s para el resumen:
            // leer los contadores de GPU y temperaturas cada segundo le quita CPU al juego.
            if !visible && vuelta % 3 != 0 {
                continue;
            }
            let s = m.sample((pid != 0).then_some(pid));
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
