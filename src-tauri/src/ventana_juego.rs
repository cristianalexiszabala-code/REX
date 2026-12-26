//! REX — CAZU — GPL-3.0-or-later
//! Cómo se ve la ventana de cada juego en Windows: como venga, centrada, a pantalla completa
//! (sin deformar, con franjas negras) o estirada. Se elige en la ficha del juego o para todos en
//! Ajustes > Juegos, y Ctrl+Alt+Enter la quita y la pone mientras juegas. No toca archivos del
//! juego: solo mueve su ventana. Con Magpie o Lossless Scaling solo se centra, porque ellos
//! necesitan el juego en ventana.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex, OnceLock};
use tauri::AppHandle;

/// Lo que se guarda en `tecnologias` del juego. Sin ninguna, manda el ajuste general.
pub const MARCAS: [&str; 4] = ["ventana_normal", "ventana_centro", "ventana_llena", "ventana_estirada"];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Modo {
    #[default]
    Normal,
    Centro,
    Llena,
    Estirada,
}

impl Modo {
    fn de(marca: &str) -> Option<Modo> {
        Some(match marca {
            "ventana_normal" => Modo::Normal,
            "ventana_centro" => Modo::Centro,
            "ventana_llena" => Modo::Llena,
            "ventana_estirada" => Modo::Estirada,
            _ => return None,
        })
    }

    fn cubre(self) -> bool {
        matches!(self, Modo::Llena | Modo::Estirada)
    }
}

/// Lo que pidió el jugador para un juego.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Pedido {
    propio: Option<Modo>,
    /// Magpie o Lossless Scaling: necesitan el juego en ventana.
    reescalador: bool,
}

impl Pedido {
    fn de(tecnologias: &[String]) -> Pedido {
        Pedido {
            propio: tecnologias.iter().find_map(|t| Modo::de(t)),
            reescalador: tecnologias.iter().any(|t| t == "magpie" || t == "lossless"),
        }
    }

    fn modo(self, general: Modo) -> Modo {
        let m = self.propio.unwrap_or(general);
        if self.reescalador && m.cubre() {
            Modo::Normal
        } else {
            m
        }
    }
}

static ARCHIVO: OnceLock<PathBuf> = OnceLock::new();
static GENERAL: Mutex<Modo> = Mutex::new(Modo::Normal);
/// Juegos abiertos: número de apertura (para no confundir dos seguidas) y lo pedido.
static ABIERTOS: LazyLock<Mutex<HashMap<String, (u64, Pedido)>>> = LazyLock::new(Default::default);

fn general() -> Modo {
    *GENERAL.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn iniciar(datos: PathBuf) {
    let a = datos.join("ventana_juegos.txt");
    if let Some(m) = std::fs::read_to_string(&a).ok().and_then(|t| Modo::de(t.trim())) {
        *GENERAL.lock().unwrap_or_else(|e| e.into_inner()) = m;
    }
    let _ = ARCHIVO.set(a);
}

/// Ajuste para todos los juegos que no tengan el suyo.
#[tauri::command(async)]
pub fn ventana_general(modo: String) -> Result<(), String> {
    let m = Modo::de(&modo).ok_or("Forma de ventana desconocida")?;
    *GENERAL.lock().unwrap_or_else(|e| e.into_inner()) = m;
    match ARCHIVO.get() {
        Some(a) => std::fs::write(a, modo).map_err(|e| format!("No se pudo guardar: {e}")),
        None => Ok(()),
    }
}

/// Cambió la ficha del juego: si está abierto, se nota al momento.
pub fn cambiar(id: &str, tecnologias: &[String]) {
    if let Some(a) = ABIERTOS.lock().unwrap_or_else(|e| e.into_inner()).get_mut(id) {
        a.1 = Pedido::de(tecnologias);
    }
}

pub fn al_cerrar(id: &str) {
    ABIERTOS.lock().unwrap_or_else(|e| e.into_inner()).remove(id);
}

/// Cuida la ventana del juego hasta que se cierre. Devuelve la línea para el diario.
pub fn al_jugar(app: &AppHandle, id: &str, pid: u32, carpeta: &Path, tecnologias: &[String]) -> Option<String> {
    #[cfg(windows)]
    {
        static CUENTA: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = CUENTA.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let p = Pedido::de(tecnologias);
        ABIERTOS.lock().unwrap_or_else(|e| e.into_inner()).insert(id.to_string(), (n, p));
        let (app, id, carpeta) = (app.clone(), id.to_string(), carpeta.to_path_buf());
        std::thread::spawn(move || {
            let pedido = || match ABIERTOS.lock().unwrap_or_else(|e| e.into_inner()).get(&id) {
                Some((x, p)) if *x == n => Some(p.modo(general())),
                _ => None,
            };
            sis::cuidar(pid, &carpeta, pedido, |texto| {
                use tauri::Emitter;
                crate::registro::anotar("INFO", &format!("Ventana del juego: {texto}"));
                crate::webview_ram::despertar(&app);
                let _ = app.emit("ventana-aviso", texto);
            });
        });
        if p.reescalador && p.propio.unwrap_or(general()).cubre() {
            return Some("Ventana: la pantalla completa la pone tu reescalador, REX no la toca".into());
        }
        let que = match p.modo(general()) {
            Modo::Normal => return None,
            Modo::Centro => "centrada en la pantalla",
            Modo::Llena => "a pantalla completa, sin deformar",
            Modo::Estirada => "estirada a toda la pantalla",
        };
        Some(format!("Ventana: {que} en cuanto aparezca el juego (Ctrl+Alt+Enter la quita y la pone)"))
    }
    #[cfg(not(windows))]
    {
        let _ = (app, id, pid, carpeta, tecnologias, general());
        None
    }
}

/// REX se cierra con un juego abierto: que ninguno se quede encima de todo.
pub fn soltar() {
    #[cfg(windows)]
    sis::soltar();
}

/// REX tiene este juego llenando la pantalla (con sus franjas negras).
#[cfg(windows)]
pub fn llenando(h: isize) -> bool {
    sis::ENCIMA.lock().unwrap_or_else(|e| e.into_inner()).contains(&h)
}

type Caja = [i32; 4]; // izquierda, arriba, derecha, abajo

/// El rectángulo más grande con la forma `(w, h)` que cabe centrado en `m`.
#[cfg_attr(not(windows), allow(dead_code))]
fn encajar(m: Caja, (w, h): (i32, i32), estirar: bool) -> Caja {
    let (mw, mh) = (m[2] - m[0], m[3] - m[1]);
    if estirar || w <= 0 || h <= 0 {
        return m;
    }
    let (w, h, mw64, mh64) = (w as i64, h as i64, mw as i64, mh as i64);
    let (nw, nh) = if mw64 * h > mh64 * w { ((mh64 * w + h / 2) / h, mh64) } else { (mw64, (mw64 * h + w / 2) / w) };
    // Por unos píxeles (1366×768 no es 16:9 exacto) no se ponen franjas.
    let (nw, nh) = (if (mw64 - nw) * 100 <= mw64 { mw } else { nw as i32 }, if (mh64 - nh) * 100 <= mh64 { mh } else { nh as i32 });
    let (x, y) = (m[0] + (mw - nw) / 2, m[1] + (mh - nh) / 2);
    [x, y, x + nw, y + nh]
}

/// Dónde va la esquina para centrar una ventana en el espacio libre. Si no cabe, el título queda a la vista.
#[cfg_attr(not(windows), allow(dead_code))]
fn centrar(util: Caja, r: Caja) -> (i32, i32) {
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    (util[0] + (util[2] - util[0] - w) / 2, util[1] + ((util[3] - util[1] - h) / 2).max(0))
}

#[cfg(windows)]
mod sis {
    use super::{centrar, encajar, Caja, Modo};
    use crate::reescalado::ventana::{es_del_juego, escalando};
    use std::path::Path;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::{HWND, RECT};
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, GetStockObject, MonitorFromWindow, BLACK_BRUSH, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, UnregisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, VK_RETURN};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// Ventanas que REX puso encima de la barra de tareas (hay que bajarlas al terminar).
    pub static ENCIMA: Mutex<Vec<isize>> = Mutex::new(Vec::new());

    const MARCO: u32 = WS_CAPTION | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU;
    const BORDES: u32 = WS_EX_DLGMODALFRAME | WS_EX_CLIENTEDGE | WS_EX_STATICEDGE | WS_EX_WINDOWEDGE;
    const QUIETA: u32 = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE;
    const ATAJO: i32 = 0x5245;

    pub fn soltar() {
        for h in ENCIMA.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
            unsafe { SetWindowPos(h as HWND, HWND_NOTOPMOST, 0, 0, 0, 0, QUIETA | SWP_ASYNCWINDOWPOS) };
        }
    }

    fn caja(r: RECT) -> Caja {
        [r.left, r.top, r.right, r.bottom]
    }

    pub(super) fn donde(h: HWND) -> Option<Caja> {
        let mut r: RECT = unsafe { std::mem::zeroed() };
        (unsafe { GetWindowRect(h, &mut r) } != 0).then(|| caja(r))
    }

    /// Todo el monitor de la ventana y lo que deja libre la barra de tareas.
    pub(super) fn monitor(h: HWND) -> Option<(Caja, Caja)> {
        unsafe {
            let mut m: MONITORINFO = std::mem::zeroed();
            m.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            (GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut m) != 0).then(|| (caja(m.rcMonitor), caja(m.rcWork)))
        }
    }

    fn cubre(r: Caja, m: Caja) -> bool {
        r[0] <= m[0] && r[1] <= m[1] && r[2] >= m[2] && r[3] >= m[3]
    }

    fn cerca(a: Caja, b: Caja) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 8)
    }

    /// La ventana principal de un juego, no un aviso, una consola ni un cuadro de opciones.
    fn sirve(h: HWND, r: Caja) -> bool {
        let mut n = [0u16; 32];
        let l = unsafe { GetClassNameW(h, n.as_mut_ptr(), n.len() as i32) }.max(0) as usize;
        let clase = String::from_utf16_lossy(&n[..l]);
        r[2] - r[0] >= 200 && r[3] - r[1] >= 150 && clase != "#32770" && clase != "ConsoleWindowClass" && unsafe { IsWindowVisible(h) != 0 && IsIconic(h) == 0 && GetWindow(h, GW_OWNER).is_null() }
    }

    /// El fondo negro que va detrás del juego.
    struct Telon(HWND);
    impl Telon {
        fn nuevo() -> Telon {
            unsafe {
                let clase: Vec<u16> = "RexTelon\0".encode_utf16().collect();
                let modulo = GetModuleHandleW(std::ptr::null());
                let mut c: WNDCLASSW = std::mem::zeroed();
                c.lpfnWndProc = Some(DefWindowProcW);
                c.hInstance = modulo;
                c.lpszClassName = clase.as_ptr();
                c.hbrBackground = GetStockObject(BLACK_BRUSH) as _;
                c.hCursor = LoadCursorW(std::ptr::null_mut(), IDC_ARROW);
                RegisterClassW(&c); // la segunda vez falla porque ya está: da igual
                Telon(CreateWindowExW(
                    WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                    clase.as_ptr(),
                    std::ptr::null(),
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    modulo,
                    std::ptr::null(),
                ))
            }
        }
        /// Justo detrás de `tras`, tapando el monitor.
        fn poner(&self, tras: HWND, m: Caja) {
            unsafe { SetWindowPos(self.0, tras, m[0], m[1], m[2] - m[0], m[3] - m[1], SWP_NOACTIVATE | SWP_SHOWWINDOW) };
        }
        fn quitar(&self) {
            unsafe { ShowWindow(self.0, SW_HIDE) };
        }
    }
    impl Drop for Telon {
        fn drop(&mut self) {
            unsafe { DestroyWindow(self.0) };
        }
    }

    /// Una ventana que REX ya colocó, y cómo estaba.
    pub(super) struct Puesta {
        pub h: HWND,
        pub modo: Modo,
        estilo: i32,
        estilo_ex: i32,
        antes: Caja,
        pub destino: Caja,
        pantalla: Caja,
        /// Quedan huecos a los lados: hace falta el fondo negro.
        franjas: bool,
        encima: bool,
        intentos: u8,
    }

    impl Puesta {
        /// Solo se anota que esta ventana ya se vio (no hay nada que cambiar).
        fn intacta(h: HWND, modo: Modo, r: Caja) -> Puesta {
            Puesta { h, modo, estilo: 0, estilo_ex: 0, antes: r, destino: r, pantalla: r, franjas: false, encima: false, intentos: 9 }
        }

        fn cambiada(&self) -> bool {
            self.estilo != 0
        }

        /// Quita el marco y la lleva a su sitio.
        fn colocar(&self) -> bool {
            let d = self.destino;
            unsafe {
                SetWindowLongW(self.h, GWL_STYLE, self.estilo & !(MARCO as i32));
                SetWindowLongW(self.h, GWL_EXSTYLE, self.estilo_ex & !(BORDES as i32));
                SetWindowPos(self.h, HWND_TOP, d[0], d[1], d[2] - d[0], d[3] - d[1], SWP_FRAMECHANGED | SWP_NOACTIVATE) != 0
            }
        }

        fn en_su_sitio(&self) -> bool {
            donde(self.h).is_some_and(|r| cerca(r, self.destino))
        }

        /// Sube el juego por encima de la barra de tareas mientras está delante, y lo baja al
        /// pasar a otro programa sin taparlo.
        fn capas(&mut self, telon: &Telon, delante: HWND) {
            if !self.franjas {
                return;
            }
            if unsafe { IsIconic(self.h) != 0 || IsWindowVisible(self.h) == 0 } {
                telon.quitar();
                self.bajar();
                return;
            }
            if delante == self.h && !self.encima {
                telon.poner(HWND_TOPMOST, self.pantalla);
                unsafe { SetWindowPos(self.h, HWND_TOPMOST, 0, 0, 0, 0, QUIETA) };
                self.encima = true;
                ENCIMA.lock().unwrap_or_else(|e| e.into_inner()).push(self.h as isize);
            } else if delante != self.h && self.encima && !delante.is_null() {
                let arriba = unsafe { GetWindowLongW(delante, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST != 0;
                self.bajar();
                if !arriba {
                    unsafe { SetWindowPos(self.h, delante, 0, 0, 0, 0, QUIETA) };
                }
                telon.poner(self.h, self.pantalla);
            }
        }

        fn bajar(&mut self) {
            if std::mem::take(&mut self.encima) {
                unsafe { SetWindowPos(self.h, HWND_NOTOPMOST, 0, 0, 0, 0, QUIETA) };
                ENCIMA.lock().unwrap_or_else(|e| e.into_inner()).retain(|x| *x != self.h as isize);
            }
        }

        /// Deja la ventana como la abrió el juego.
        fn devolver(&mut self, telon: &Telon) {
            telon.quitar();
            self.bajar();
            if self.cambiada() && unsafe { IsWindow(self.h) } != 0 {
                let r = self.antes;
                unsafe {
                    SetWindowLongW(self.h, GWL_STYLE, self.estilo);
                    SetWindowLongW(self.h, GWL_EXSTYLE, self.estilo_ex & !(WS_EX_TOPMOST as i32));
                    SetWindowPos(self.h, HWND_TOP, r[0], r[1], r[2] - r[0], r[3] - r[1], SWP_FRAMECHANGED | SWP_NOACTIVATE);
                }
            }
        }
    }

    /// Pone la ventana como se pidió. Err = lo que hay que decirle al jugador.
    pub(super) fn poner(h: HWND, modo: Modo) -> Result<Puesta, &'static str> {
        const NO: &str = "este juego no deja cambiar su ventana. Prueba su propia pantalla completa (Alt+Enter o F4) o Magpie";
        let (Some(r), Some((todo, util))) = (donde(h), monitor(h)) else { return Err(NO) };
        if cubre(r, todo) || (modo == Modo::Centro && unsafe { IsZoomed(h) } != 0) {
            return Ok(Puesta::intacta(h, modo, r)); // ya llena la pantalla por su cuenta
        }
        if modo == Modo::Centro {
            let (x, y) = centrar(util, r);
            return if unsafe { SetWindowPos(h, std::ptr::null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE) } != 0 { Ok(Puesta::intacta(h, modo, r)) } else { Err(NO) };
        }
        if unsafe { IsZoomed(h) } != 0 {
            unsafe { ShowWindow(h, SW_RESTORE) };
        }
        let antes = donde(h).ok_or(NO)?;
        let mut c: RECT = unsafe { std::mem::zeroed() };
        unsafe { GetClientRect(h, &mut c) };
        let destino = encajar(todo, (c.right, c.bottom), modo == Modo::Estirada);
        let (estilo, estilo_ex) = unsafe { (GetWindowLongW(h, GWL_STYLE), GetWindowLongW(h, GWL_EXSTYLE)) };
        let mut p = Puesta { h, modo, estilo, estilo_ex, antes, destino, pantalla: todo, franjas: destino != todo, encima: false, intentos: 0 };
        if !p.colocar() {
            return Err(NO);
        }
        std::thread::sleep(Duration::from_millis(250));
        if !p.en_su_sitio() {
            p.colocar();
            std::thread::sleep(Duration::from_millis(400));
            if !p.en_su_sitio() {
                let t = Telon(std::ptr::null_mut());
                p.devolver(&t);
                return Err(NO);
            }
        }
        Ok(p)
    }

    /// Atajo Ctrl+Alt+Enter, solo mientras el juego está delante.
    struct Atajo(bool);
    impl Atajo {
        fn activo(&mut self, si: bool) {
            if si != self.0 {
                unsafe {
                    if si {
                        RegisterHotKey(std::ptr::null_mut(), ATAJO, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_RETURN as u32);
                    } else {
                        UnregisterHotKey(std::ptr::null_mut(), ATAJO);
                    }
                }
                self.0 = si;
            }
        }
    }

    fn mensajes() -> bool {
        let mut pulsado = false;
        unsafe {
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                pulsado |= m.message == WM_HOTKEY && m.wParam == ATAJO as usize;
                DispatchMessageW(&m);
            }
        }
        pulsado
    }

    /// Sigue la ventana del juego hasta que `pedido` diga que se cerró (None).
    pub fn cuidar(juego: u32, carpeta: &Path, pedido: impl Fn() -> Option<Modo>, avisar: impl Fn(&str)) {
        let telon = Telon::nuevo();
        let mut atajo = Atajo(false);
        let mut puesta: Option<Puesta> = None;
        let mut a_mano: Option<(Modo, Modo)> = None; // lo pedido cuando se usó el atajo, y lo que se quiso
        let mut programa = (0u32, false); // último programa delante y si es del juego
        let mut vista = (0isize, [0; 4], Instant::now());
        let mut fallo = (0isize, Modo::Normal);
        while let Some(base) = pedido() {
            if a_mano.is_some_and(|(b, _)| b != base) {
                a_mano = None;
            }
            let mut quiero = a_mano.map_or(base, |(_, m)| m);
            let h = unsafe { GetForegroundWindow() };
            let mut pid = 0u32;
            if !h.is_null() {
                unsafe { GetWindowThreadProcessId(h, &mut pid) };
            }
            if pid != programa.0 {
                programa = (pid, pid != 0 && es_del_juego(pid, juego, carpeta));
            }
            let del_juego = programa.1;
            atajo.activo(del_juego);
            if mensajes() && !escalando() {
                quiero = if quiero.cubre() {
                    if base.cubre() { Modo::Normal } else { base }
                } else if base.cubre() {
                    base
                } else {
                    Modo::Llena
                };
                a_mano = Some((base, quiero));
                fallo.0 = 0;
            }

            // La ventana que REX colocó ya no está, o ahora se quiere otra cosa.
            if let Some(p) = puesta.as_mut() {
                if unsafe { IsWindow(p.h) } == 0 {
                    telon.quitar();
                    p.bajar();
                    puesta = None;
                } else if p.modo != quiero {
                    p.devolver(&telon);
                    puesta = None;
                }
            }

            if let Some(r) = donde(h).filter(|r| del_juego && sirve(h, *r)) {
                if vista.0 != h as isize || vista.1 != r {
                    vista = (h as isize, r, Instant::now());
                }
                let otra = puesta.as_ref().is_none_or(|p| p.h != h && unsafe { IsWindowVisible(p.h) } == 0);
                // Quieta 2 s: así no se agarra el logo de carga ni se corta un arrastre.
                if quiero != Modo::Normal && otra && fallo != (h as isize, quiero) && vista.2.elapsed() >= Duration::from_secs(2) && !escalando() {
                    if let Some(p) = puesta.as_mut() {
                        p.devolver(&telon);
                    }
                    puesta = match poner(h, quiero) {
                        Ok(p) => Some(p),
                        Err(t) => {
                            fallo = (h as isize, quiero);
                            avisar(t);
                            None
                        }
                    };
                }
            }

            if let Some(p) = puesta.as_mut().filter(|p| p.cambiada()) {
                // Algunos juegos vuelven a su tamaño al cambiar de escena: se insiste un par de veces.
                if delante_y_movida(p, h) {
                    let suya = donde(p.h).is_some_and(|r| cubre(r, p.pantalla));
                    if suya || p.intentos >= 3 {
                        // Puso su propia pantalla completa, o insiste en su tamaño: manda el juego.
                        if suya {
                            telon.quitar();
                            p.bajar();
                        } else {
                            p.devolver(&telon);
                            avisar("este juego vuelve siempre a su tamaño. Prueba Magpie");
                        }
                        *p = Puesta::intacta(p.h, p.modo, p.antes);
                    } else {
                        p.intentos += 1;
                        p.colocar();
                    }
                }
                p.capas(&telon, h);
            }
            let rapido = puesta.as_ref().is_some_and(|p| p.franjas);
            std::thread::sleep(Duration::from_millis(if rapido { 80 } else { 300 }));
        }
        atajo.activo(false);
        if let Some(p) = puesta.as_mut() {
            p.bajar();
        }
    }

    fn delante_y_movida(p: &Puesta, delante: HWND) -> bool {
        delante == p.h && unsafe { IsIconic(p.h) } == 0 && !p.en_su_sitio()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const HD: Caja = [0, 0, 1920, 1080];

    fn t(x: &[&str]) -> Vec<String> {
        x.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn llena_sin_deformar_y_centrada() {
        assert_eq!(encajar(HD, (816, 624), false), [254, 0, 1666, 1080]); // RPG Maker MV
        assert_eq!(encajar(HD, (1280, 720), false), HD);
        assert_eq!(encajar([0, 0, 1366, 768], (1280, 720), false), [0, 0, 1366, 768]);
        assert_eq!(encajar(HD, (2560, 1080), false), [0, 135, 1920, 945]);
        assert_eq!(encajar(HD, (816, 624), true), HD);
        // Segundo monitor a la izquierda
        assert_eq!(encajar([-1920, 0, 0, 1080], (640, 480), false), [-1680, 0, -240, 1080]);
        assert_eq!(encajar(HD, (0, 0), false), HD);
    }

    #[test]
    fn centra_sin_tapar_la_barra() {
        assert_eq!(centrar([0, 0, 1920, 1040], [5, 9, 805, 609]), (560, 220));
        assert_eq!(centrar([0, 0, 1366, 728], [0, 0, 1366, 800]).1, 0); // más alta que la pantalla
    }

    #[test]
    fn manda_el_juego_y_luego_el_general() {
        assert_eq!(Pedido::de(&t(&[])).modo(Modo::Centro), Modo::Centro);
        assert_eq!(Pedido::de(&t(&["ventana_normal"])).modo(Modo::Llena), Modo::Normal);
        assert_eq!(Pedido::de(&t(&["rsr", "ventana_estirada"])).modo(Modo::Normal), Modo::Estirada);
        // Magpie necesita el juego en ventana: centrar sí, llenar no.
        assert_eq!(Pedido::de(&t(&["magpie", "ventana_llena"])).modo(Modo::Normal), Modo::Normal);
        assert_eq!(Pedido::de(&t(&["lossless", "ventana_centro"])).modo(Modo::Llena), Modo::Centro);
        assert!(MARCAS.iter().all(|m| Modo::de(m).is_some()));
    }

    /// Con una ventana de verdad de otro hilo, como la de un juego.
    #[cfg(windows)]
    #[test]
    fn ventana_de_verdad() {
        use std::sync::atomic::{AtomicU8, Ordering};
        use std::sync::{mpsc, Arc};
        use std::time::Duration;
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || unsafe {
            let clase: Vec<u16> = "RexPruebaJuego\0".encode_utf16().collect();
            let mut c: WNDCLASSW = std::mem::zeroed();
            c.lpfnWndProc = Some(DefWindowProcW);
            c.lpszClassName = clase.as_ptr();
            RegisterClassW(&c);
            let h = CreateWindowExW(0, clase.as_ptr(), clase.as_ptr(), WS_OVERLAPPEDWINDOW | WS_VISIBLE, 10, 20, 500, 400, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null());
            SetForegroundWindow(h);
            tx.send(h as isize).unwrap();
            let mut m: MSG = std::mem::zeroed();
            while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
                DispatchMessageW(&m);
            }
        });
        let asa = rx.recv().unwrap();
        let h = asa as windows_sys::Win32::Foundation::HWND;
        let espera = |que: &str, f: &dyn Fn() -> bool| {
            for _ in 0..60 {
                if f() {
                    return;
                }
                std::thread::sleep(Duration::from_millis(150));
            }
            panic!("{que}: quedó en {:?} de {:?}", sis::donde(h), sis::monitor(h));
        };
        let antes = sis::donde(h).unwrap();
        let (todo, util) = sis::monitor(h).unwrap();
        // 0 normal, 1 centro, 2 llena, 3 estirada, 9 el juego se cerró
        let modo = Arc::new(AtomicU8::new(1));
        let m2 = modo.clone();
        let hilo = std::thread::spawn(move || {
            sis::cuidar(
                std::process::id(),
                Path::new("."),
                || [Modo::Normal, Modo::Centro, Modo::Llena, Modo::Estirada].get(m2.load(Ordering::SeqCst) as usize).copied(),
                |t| eprintln!("{t}"),
            )
        });
        let titulo = || unsafe { GetWindowLongW(h, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION };
        let (x, y) = centrar(util, antes);
        espera("centrar", &|| sis::donde(h).is_some_and(|r| (r[0], r[1]) == (x, y)));
        assert!(titulo());

        modo.store(2, Ordering::SeqCst);
        espera("llena", &|| sis::donde(h).is_some_and(|r| r[1] == todo[1] && r[3] == todo[3] && r[0] > todo[0] && r[2] < todo[2]));
        assert!(!titulo());
        espera("encima de la barra", &|| llenando(asa));

        modo.store(3, Ordering::SeqCst);
        espera("estirada", &|| sis::donde(h) == Some(todo));
        assert!(!llenando(asa));

        modo.store(0, Ordering::SeqCst);
        espera("como estaba", &|| titulo() && sis::donde(h).is_some_and(|r| r[2] - r[0] == antes[2] - antes[0] && (r[0], r[1]) == (x, y)));

        modo.store(9, Ordering::SeqCst);
        hilo.join().unwrap();
        assert!(!llenando(asa));
    }
}
