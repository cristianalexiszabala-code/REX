//! Monitor de CPU, RAM, GPU y temperatura. Muestrea una vez por segundo solo cuando
//! la pantalla Monitor está abierta o hay un juego abierto desde REX; si no, duerme.
//! Durante cada partida guarda un resumen (media y máximo) para mostrarlo al cerrar.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicU32, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// Quién está mirando el monitor: 1 = la app del PC, 2 = el teléfono. Van por separado para que
/// uno no se lo apague al otro.
static VISIBLE: AtomicU8 = AtomicU8::new(0);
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
pub(crate) const PM_HUELLA: &str = "809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a";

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
    pub ram_total_gb: f32,
    /// Muestras con la gráfica al límite, y con el procesador al límite sin estarlo ella.
    pub tope_gpu: u32,
    pub tope_cpu: u32,
    /// Muestras con la RAM casi llena (92 % o más).
    pub tope_ram: u32,
    /// Muestras con el juego en la integrada habiendo una gráfica dedicada, y sus nombres.
    pub tope_integrada: u32,
    pub integrada: String,
    pub dedicada: String,
    /// Muestras con la memoria de la gráfica dedicada llena (95 % o más), y lo máximo visto en GB.
    pub tope_vram: u32,
    pub vram_max_gb: f32,
    pub vram_total_gb: f32,
}

/// Un mensaje de REX encima del juego (cronómetro, límite de tiempo, medidor). Se ve aunque el
/// mini panel esté apagado. Con pantalla completa exclusiva Windows no deja mostrar nada encima.
struct Encima {
    clave: &'static str,
    etiqueta: String,
    valor: String,
    alto: bool,
    hasta: Option<Instant>,
}
static ENCIMA: Mutex<Vec<Encima>> = Mutex::new(Vec::new());
/// Lo último que midió el mini panel, para volver a pintarlo junto a los mensajes.
#[cfg(windows)]
static PANEL: Mutex<Vec<rex_monitor::mini::Trozo>> = Mutex::new(Vec::new());

pub fn encima(clave: &'static str, etiqueta: &str, valor: &str, alto: bool, segundos: Option<u64>) {
    if let Ok(mut v) = ENCIMA.lock() {
        let e = Encima { clave, etiqueta: etiqueta.into(), valor: valor.into(), alto, hasta: segundos.map(|s| Instant::now() + Duration::from_secs(s)) };
        match v.iter_mut().find(|x| x.clave == clave) {
            Some(x) => *x = e,
            None => v.push(e),
        }
    }
    repintar();
}

pub fn sin_encima(clave: &str) {
    if let Ok(mut v) = ENCIMA.lock() {
        v.retain(|x| x.clave != clave);
    }
    repintar();
}

/// Quita los mensajes que ya caducaron. Devuelve true si cambió algo.
fn caducar(v: &mut Vec<Encima>) -> bool {
    let n = v.len();
    let ya = Instant::now();
    v.retain(|x| x.hasta.is_none_or(|h| h > ya));
    v.len() != n
}

#[cfg(windows)]
fn repintar() {
    use rex_monitor::mini::{self, Trozo};
    let Ok(mut v) = ENCIMA.lock() else { return };
    caducar(&mut v);
    let con_panel = MINI.lock().is_ok_and(|m| m.is_some());
    if !con_panel {
        if v.is_empty() {
            return mini::ocultar();
        }
        mini::mostrar(mini::Config { pos: "sc".into(), escala: 1.15, opacidad: 88 });
    }
    let mut t = if con_panel { PANEL.lock().map(|p| p.clone()).unwrap_or_default() } else { Vec::new() };
    t.extend(v.iter().map(|x| Trozo { etiqueta: x.etiqueta.clone(), valor: x.valor.clone(), alto: x.alto }));
    mini::poner(t);
}
/// Fuera de Windows no hay panel nativo: la interfaz recibe los mismos avisos por eventos.
#[cfg(not(windows))]
fn repintar() {
    if let Ok(v) = ENCIMA.lock() {
        let _ = v.iter().map(|x| (&x.etiqueta, &x.valor, x.alto)).count();
    }
}

/* ---------------- medidor «antes y después» ---------------- */

struct Medicion {
    etiqueta: String,
    espera: Duration,
    dura: Duration,
    /// Cuándo empezó la cuenta (al ver el juego abierto).
    desde: Option<Instant>,
    r: Medida,
    fps: Vec<f32>,
}

/// Lo que midió, listo para comparar con otra vez.
#[derive(Serialize, Clone, Default, Debug)]
pub struct Medida {
    etiqueta: String,
    segundos: u32,
    completa: bool,
    /// 0 = no se pudieron medir los FPS (falta el permiso o PresentMon).
    fps: f32,
    fps_min: f32,
    /// Media del 1 % de cuadros más lentos.
    bajo1: f32,
    /// Segundos en los que los cuadros lentos bajaron de la mitad de lo normal.
    tirones: u32,
    cpu: f32,
    gpu: f32,
    temp: Option<f32>,
    ram_gb: f32,
}

static MEDIR: Mutex<Option<Medicion>> = Mutex::new(None);

impl Medicion {
    fn sumar(&mut self, s: &rex_monitor::Snapshot) {
        let n = self.r.segundos as f32;
        let media = |a: f32, b: f32| (a * n + b) / (n + 1.0);
        self.r.cpu = media(self.r.cpu, s.cpu_percent);
        self.r.gpu = media(self.r.gpu, s.gpu_percent.unwrap_or(0.0));
        self.r.ram_gb = self.r.ram_gb.max(s.ram_used_bytes as f32 / 1_073_741_824.0);
        if let Some(t) = s.temperatures.iter().map(|t| t.celsius).chain(s.gpu_temp).reduce(f32::max) {
            self.r.temp = Some(self.r.temp.map_or(t, |x| x.max(t)));
        }
        if let Some(f) = s.fps.filter(|f| f.fps > 0.0) {
            let k = self.fps.len() as f32;
            self.r.bajo1 = (self.r.bajo1 * k + f.bajo1) / (k + 1.0);
            self.r.tirones += u32::from(f.bajo1 > 0.0 && f.bajo1 < f.fps * 0.5);
            self.fps.push(f.fps);
        }
        self.r.segundos += 1;
    }
    fn cerrar(mut self, completa: bool) -> Medida {
        self.r.completa = completa;
        if !self.fps.is_empty() {
            self.r.fps = self.fps.iter().sum::<f32>() / self.fps.len() as f32;
            self.r.fps_min = self.fps.iter().copied().fold(f32::MAX, f32::min);
        }
        self.r.etiqueta = self.etiqueta;
        self.r
    }
}

/// Mide el juego que está abierto, o el próximo que se abra. Al acabar manda «medidor-listo».
#[tauri::command]
pub fn medidor_empezar(app: AppHandle, etiqueta: String, espera: u64, segundos: u64) {
    arrancar(&app);
    if let Ok(mut m) = MEDIR.lock() {
        *m = Some(Medicion {
            etiqueta,
            espera: Duration::from_secs(espera.min(600)),
            dura: Duration::from_secs(segundos.clamp(10, 600)),
            desde: None,
            r: Medida::default(),
            fps: Vec::new(),
        });
    }
}

#[tauri::command]
pub fn medidor_cancelar() {
    if let Ok(mut m) = MEDIR.lock() {
        *m = None;
    }
    sin_encima("medidor");
}

/// Una vuelta del medidor. `s` = lo que se acaba de leer (None si el juego se cerró).
fn medir(app: &AppHandle, s: Option<&rex_monitor::Snapshot>) {
    let Ok(mut g) = MEDIR.lock() else { return };
    let Some(m) = g.as_mut() else { return };
    let Some(s) = s else {
        if m.desde.is_some() {
            let r = g.take().map(|m| m.cerrar(false));
            drop(g);
            sin_encima("medidor");
            let _ = app.emit("medidor-listo", r);
        }
        return;
    };
    let va = m.desde.get_or_insert_with(Instant::now).elapsed();
    if va < m.espera {
        let falta = (m.espera - va).as_secs() + 1;
        drop(g);
        return encima("medidor", "REX", &format!("Empiezo a medir en {falta} s"), false, None);
    }
    if va < m.espera + m.dura {
        m.sumar(s);
        let falta = (m.espera + m.dura - va).as_secs() + 1;
        drop(g);
        return encima("medidor", "REX", &format!("Midiendo, quedan {falta} s"), false, None);
    }
    let r = g.take().map(|m| m.cerrar(true));
    drop(g);
    encima("medidor", "REX", "Medición lista", false, Some(8));
    let _ = app.emit("medidor-listo", r);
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
        self.ram_total_gb = s.ram_total_bytes as f32 / 1_073_741_824.0;
        self.tope_ram += u32::from(s.ram_total_bytes > 0 && s.ram_used_bytes * 100 >= s.ram_total_bytes * 92);
        if s.gpu_percent.is_some() {
            if g >= 90.0 {
                self.tope_gpu += 1;
            } else if g < 80.0 && (s.cpu_percent >= 85.0 || s.cpu_per_core.iter().any(|&c| c >= 95.0)) {
                self.tope_cpu += 1;
            }
        }
        self.sumar_grafica(s.grafica_juego.as_ref(), s.gpu_dedicated_bytes, rex_monitor::reparto::graficas());
        if let Some(t) = s.temperatures.iter().map(|t| t.celsius).chain(s.gpu_temp).reduce(f32::max) {
            self.temp_max = Some(self.temp_max.map_or(t, |x| x.max(t)));
        }
        if let Some(j) = &s.game {
            self.juego_ram_max_gb = self.juego_ram_max_gb.max(j.ram_bytes as f32 / 1_073_741_824.0);
        }
        self.muestras += 1;
    }

    /// Qué gráfica usó el juego y si le quedó corta su memoria. Sin una dedicada no dice nada:
    /// en una integrada la «memoria dedicada» es solo la que reserva la BIOS.
    fn sumar_grafica(&mut self, usa: Option<&rex_monitor::reparto::Grafica>, bytes: Option<u64>, todas: &[rex_monitor::reparto::Grafica]) {
        let (Some(usa), Some(dedicada)) = (usa, todas.iter().find(|g| !g.integrada)) else { return };
        if usa.integrada {
            self.tope_integrada += 1;
            self.integrada.clone_from(&usa.nombre);
            self.dedicada.clone_from(&dedicada.nombre);
        } else if let Some(b) = bytes.filter(|_| usa.vram_mb > 0) {
            let gb = b as f32 / 1_073_741_824.0;
            let total = usa.vram_mb as f32 / 1024.0;
            self.vram_max_gb = self.vram_max_gb.max(gb).min(total); // Windows suma también la de la integrada
            self.vram_total_gb = total;
            self.tope_vram += u32::from(gb >= total * 0.95);
        }
    }

    /// En una frase, qué frenó la partida. Con menos de 40 muestras (unos 2 min) no dice nada.
    pub fn freno(&self) -> Option<String> {
        if self.muestras < 40 {
            return None;
        }
        let casi_siempre = |n: u32| n * 10 >= self.muestras * 6;
        // Un pico al cargar no cuenta: la RAM frena si pasa llena un buen rato (una de cada cinco).
        if casi_siempre(self.tope_integrada) {
            Some(format!("El juego usó la gráfica integrada ({}) y no la dedicada ({}). En REX pon este juego en «Máximo» (pide la gráfica potente) o elígela en Configuración › Pantalla › Gráficos.", self.integrada, self.dedicada))
        } else if self.tope_ram * 5 >= self.muestras {
            Some(format!("Lo que más frenó: la RAM (llegó a {:.1} de {:.1} GB). Cierra otros programas antes de jugar o baja la calidad de las texturas.", self.ram_max_gb, self.ram_total_gb))
        } else if self.tope_vram * 5 >= self.muestras {
            Some(format!("Lo que más frenó: la memoria de la gráfica (llena, {:.1} de {:.1} GB). Baja la calidad de las texturas.", self.vram_max_gb, self.vram_total_gb))
        } else if casi_siempre(self.tope_gpu) {
            Some("Lo que más frenó: la gráfica. Lo que más ayuda es bajar la resolución o las sombras dentro del juego.".into())
        } else if casi_siempre(self.tope_cpu) {
            Some("Lo que más frenó: el procesador. Bajar la resolución casi no ayuda; baja la distancia de dibujado, la física o la cantidad de personajes.".into())
        } else {
            None
        }
    }
}

#[cfg(test)]
mod pruebas_freno {
    use super::Resumen;

    #[test]
    fn grafica_equivocada_y_vram_llena() {
        use rex_monitor::reparto::Grafica;
        let g = |nombre: &str, integrada, vram_mb| Grafica { nombre: nombre.into(), integrada, vram_mb, ..Default::default() };
        let todas = [g("Radeon 780M", true, 512), g("RTX 4060", false, 8192)];
        let mut r = Resumen { muestras: 100, ..Default::default() };
        for _ in 0..60 {
            r.sumar_grafica(Some(&todas[0]), Some(500 << 20), &todas);
        }
        assert!(r.freno().unwrap().contains("integrada (Radeon 780M) y no la dedicada (RTX 4060)"));
        let mut r = Resumen { muestras: 100, tope_gpu: 100, ..Default::default() };
        for _ in 0..20 {
            r.sumar_grafica(Some(&todas[1]), Some(8000 << 20), &todas);
        }
        assert!(r.freno().unwrap().contains("la memoria de la gráfica (llena, 7.8 de 8.0 GB)"));
        // Solo integrada: su memoria llena es normal.
        let mut r = Resumen { muestras: 100, ..Default::default() };
        for _ in 0..100 {
            r.sumar_grafica(Some(&todas[0]), Some(512 << 20), &todas[..1]);
        }
        assert_eq!(r.freno(), None);
    }

    #[test]
    fn que_freno() {
        let base = Resumen { muestras: 100, ram_total_gb: 16.0, ram_max_gb: 10.0, ..Default::default() };
        let de = |r: Resumen| r.freno().unwrap_or_default();
        assert_eq!(base.freno(), None);
        assert!(de(Resumen { ram_max_gb: 15.0, tope_ram: 20, tope_gpu: 100, ..base.clone() }).contains("la RAM (llegó a 15.0 de 16.0 GB)"));
        assert_eq!(Resumen { ram_max_gb: 15.0, tope_ram: 19, ..base.clone() }.freno(), None);
        assert!(de(Resumen { tope_gpu: 60, ..base.clone() }).contains("la gráfica"));
        assert!(de(Resumen { tope_cpu: 60, tope_gpu: 40, ..base.clone() }).contains("el procesador"));
        assert_eq!(Resumen { tope_gpu: 59, ..base.clone() }.freno(), None);
        assert_eq!(Resumen { muestras: 39, tope_gpu: 39, ..base }.freno(), None);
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
            if ENCIMA.lock().is_ok_and(|mut v| caducar(&mut v)) {
                repintar();
            }
            let midiendo = MEDIR.lock().is_ok_and(|m| m.is_some());
            if pid != 0 {
                crate::herramientas::limite::tic(&app);
            } else if midiendo {
                medir(&app, None);
            }
            // FPS: PresentMon solo vive mientras hay juego y el mini panel los pide.
            let quiere_fps = pid != 0 && (midiendo || mini.as_ref().is_some_and(|c| c.datos.iter().any(|d| matches!(d.as_str(), "fps" | "gen" | "bajo" | "ms"))));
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
            let visible = VISIBLE.load(Ordering::Relaxed) != 0 || mini.is_some() || (midiendo && pid != 0);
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
                if let Ok(mut p) = PANEL.lock() {
                    *p = trozos(&s, &c.datos);
                }
                repintar();
            }
            if midiendo && pid != 0 {
                medir(&app, Some(&s));
            }
            if pid != 0 {
                if let Ok(mut g) = sesion().lock() {
                    g.get_or_insert_with(Resumen::default).sumar(&s);
                }
            }
            if VISIBLE.load(Ordering::Relaxed) != 0 && !crate::webview_ram::dormida() {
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
    mirando(&app, 1, si);
}

/// Lo mismo, pedido por el teléfono (puente).
pub fn visible_telefono(app: &AppHandle, si: bool) {
    mirando(app, 2, si);
}

fn mirando(app: &AppHandle, quien: u8, si: bool) {
    arrancar(app);
    if si {
        VISIBLE.fetch_or(quien, Ordering::Relaxed);
    } else {
        VISIBLE.fetch_and(!quien, Ordering::Relaxed);
    }
}

/// El acelerador avisa del juego abierto (para medir su uso) y lo quita al cerrarse.
pub fn juego_abierto(app: &AppHandle, pid: u32) {
    arrancar(app);
    if let Ok(mut g) = sesion().lock() {
        *g = Some(Resumen::default());
    }
    JUEGO.store(pid, Ordering::Relaxed);
}

/// Juego que está midiendo (0 = ninguno).
pub fn pid_juego() -> u32 {
    JUEGO.load(Ordering::Relaxed)
}

/// Hay una medición antes/después en curso.
pub fn midiendo() -> bool {
    MEDIR.lock().map_or(true, |m| m.is_some())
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
            let delante = otro_a_pantalla_completa();
            let ahora = delante.is_some();
            crate::webview_ram::vigilar(&app, delante.is_some_and(|h| misma_pantalla(&app, h)));
            // Si la página estuvo suspendida, se le repite el estado.
            if crate::webview_ram::recien_despierta() || ahora != antes {
                antes = ahora;
                let _ = app.emit("rex://pantalla-completa", ahora);
            }
        }
    });
}

#[cfg(windows)]
fn misma_pantalla(app: &AppHandle, otra: isize) -> bool {
    use windows_sys::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
    let Some(h) = app.get_webview_window("main").and_then(|w| w.hwnd().ok()) else { return false };
    unsafe { MonitorFromWindow(h.0 as _, MONITOR_DEFAULTTONEAREST) == MonitorFromWindow(otra as _, MONITOR_DEFAULTTONEAREST) }
}
#[cfg(not(windows))]
fn misma_pantalla(_: &AppHandle, _: isize) -> bool {
    false
}

/// La ventana ocupa su pantalla entera, con la barra de tareas incluida, y no es el escritorio.
#[cfg(windows)]
fn cubre_pantalla(h: windows_sys::Win32::Foundation::HWND) -> bool {
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetClassNameW, GetWindowRect};
    if h.is_null() {
        return false;
    }
    unsafe {
        let mut clase = [0u16; 32];
        let n = GetClassNameW(h, clase.as_mut_ptr(), clase.len() as i32).max(0) as usize;
        if matches!(String::from_utf16_lossy(&clase[..n]).as_str(), "Progman" | "WorkerW") {
            return false;
        }
        let mut v = std::mem::zeroed();
        let mut m: MONITORINFO = std::mem::zeroed();
        m.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        let p = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
        if GetWindowRect(h, &mut v) == 0 || GetMonitorInfoW(p, &mut m) == 0 {
            return false;
        }
        let r = m.rcMonitor;
        v.left <= r.left && v.top <= r.top && v.right >= r.right && v.bottom >= r.bottom
    }
}

/// La ventana de otro programa que está delante a pantalla completa.
#[cfg(windows)]
fn otro_a_pantalla_completa() -> Option<isize> {
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Shell::SHQueryUserNotificationState;
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut estado = 0;
    // 2 = QUNS_BUSY (pantalla completa sin borde), 3 = QUNS_RUNNING_D3D_FULL_SCREEN, 4 = presentación.
    if unsafe { SHQueryUserNotificationState(&mut estado) } != 0 {
        return None;
    }
    let h = unsafe { GetForegroundWindow() };
    if crate::ventana_juego::llenando(h as isize) {
        return Some(h as isize); // con franjas negras a los lados: también lo tapa todo
    }
    // 6 = «hora tranquila»: la primera hora con un usuario nuevo o tras actualizar Windows no dice
    // si hay pantalla completa, así que se mira el tamaño de la ventana de delante.
    if !((2..=4).contains(&estado) || (estado == 6 && cubre_pantalla(h))) {
        return None;
    }
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(h, &mut pid) };
    (pid != 0 && pid != unsafe { GetCurrentProcessId() }).then_some(h as isize)
}

#[cfg(not(windows))]
fn otro_a_pantalla_completa() -> Option<isize> {
    None
}

pub(crate) fn presentmon(app: &AppHandle) -> PathBuf {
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
