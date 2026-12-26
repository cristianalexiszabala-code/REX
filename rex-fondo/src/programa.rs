//! El programa residente: bucle, pausas, icono junto al reloj y arranque con Windows.
use crate::config::{Config, ahora, ajustar, recorte};
use crate::dibujo::{Cuadro, Dibujo, cabecera, preparar};
use crate::escritorio::*;
use crate::gasto::Gasto;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::*;
use windows_sys::Win32::System::ProcessStatus::*;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::RemoteDesktop::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const CLASE_CONTROL: &str = "RexFondoControl";
const RUN: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const NOMBRE_RUN: &str = "REX fondo del escritorio";
const WM_ICONO: u32 = WM_APP + 1;
const WM_ESTADO: u32 = WM_APP + 2;
const PAUSAR: usize = 1;
const QUITAR: usize = 2;

/// Lo que avisa Windows; el bucle lo mira en cada vuelta.
#[derive(Default)]
struct Avisos {
    recolocar: bool,
    bloqueado: bool,
    apagada: bool,
    pausado: bool,
    quitar: bool,
    estado: bool,
    repintar: bool,
    apagando: bool,
    taskbar: u32,
}
thread_local! { static AVISOS: RefCell<Avisos> = RefCell::default(); }
fn avisos<R>(f: impl FnOnce(&mut Avisos) -> R) -> R {
    AVISOS.with(|a| f(&mut a.borrow_mut()))
}

// ───────────── órdenes sueltas ─────────────

fn otro() -> HWND {
    unsafe { FindWindowW(w(CLASE_CONTROL).as_ptr(), null()) }
}

pub fn parar() {
    unsafe {
        let h = otro();
        if h.is_null() {
            return;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(h, &mut pid);
        let p = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        PostMessageW(h, WM_CLOSE, 0, 0);
        if !p.is_null() {
            WaitForSingleObject(p, 4000);
            CloseHandle(p);
        }
    }
}

pub fn quitar(carpeta: &Path) {
    parar();
    olvidar(carpeta);
}

fn olvidar(carpeta: &Path) {
    arranque(false);
    let _ = std::fs::remove_file(carpeta.join("config.json"));
    let _ = std::fs::remove_file(carpeta.join("quieto.bgra"));
}

pub fn pedir_estado() -> Result<(), String> {
    let h = otro();
    if h.is_null() {
        return Err("El fondo no está puesto".into());
    }
    unsafe { PostMessageW(h, WM_ESTADO, 0, 0) };
    Ok(())
}

/// Entrada «Run» del usuario (no pide administrador y se ve en el Administrador de tareas › Inicio).
fn arranque(si: bool) {
    unsafe {
        let mut k: HKEY = null_mut();
        // En un Windows recién instalado la clave «Run» puede no existir: se crea.
        if RegCreateKeyExW(HKEY_CURRENT_USER, w(RUN).as_ptr(), 0, null(), 0, KEY_SET_VALUE, null(), &mut k, null_mut()) != 0 {
            return;
        }
        let n = w(NOMBRE_RUN);
        if let (true, Ok(exe)) = (si, std::env::current_exe()) {
            let v = w(&format!("\"{}\"", exe.display()));
            RegSetValueExW(k, n.as_ptr(), 0, REG_SZ, v.as_ptr() as _, (v.len() * 2) as u32);
        } else {
            RegDeleteValueW(k, n.as_ptr());
        }
        RegCloseKey(k);
    }
}

// ───────────── ventana de control ─────────────

unsafe extern "system" fn control(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_CLOSE => PostQuitMessage(0),
            WM_ENDSESSION if wp != 0 => {
                avisos(|a| a.apagando = true);
                // Windows puede cerrar el proceso apenas se vuelve de aquí.
                AL_APAGAR.with(|f| if let Some(c) = f.borrow().as_ref() { olvidar(c) });
                PostQuitMessage(0);
            }
            WM_DISPLAYCHANGE | WM_SETTINGCHANGE => avisos(|a| a.recolocar = true),
            WM_ESTADO => avisos(|a| a.estado = true),
            WM_WTSSESSION_CHANGE => avisos(|a| match wp as u32 {
                WTS_SESSION_LOCK => a.bloqueado = true,
                WTS_SESSION_UNLOCK => a.bloqueado = false,
                _ => {}
            }),
            WM_POWERBROADCAST if wp as u32 == PBT_POWERSETTINGCHANGE && l != 0 => {
                let s = &*(l as *const POWERBROADCAST_SETTING);
                avisos(|a| a.apagada = s.Data[0] == 0);
                return 1;
            }
            WM_ICONO if matches!(l as u32, WM_RBUTTONUP | WM_LBUTTONUP) => menu(h),
            WM_COMMAND => match wp & 0xFFFF {
                PAUSAR => avisos(|a| a.pausado = !a.pausado),
                QUITAR => avisos(|a| a.quitar = true),
                _ => {}
            },
            _ if m != 0 && m == avisos(|a| a.taskbar) => {
                // El Explorador se reinició: icono y ventanas nuevas.
                icono(h, NIM_ADD);
                avisos(|a| a.recolocar = true);
            }
            _ => return DefWindowProcW(h, m, wp, l),
        }
        0
    }
}
thread_local! {
    /// Carpeta que hay que olvidar al apagar el PC (fondo «hasta que apague»).
    static AL_APAGAR: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

unsafe extern "system" fn lamina(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match m {
            WM_ERASEBKGND => 1,
            WM_PAINT => {
                ValidateRect(h, null());
                avisos(|a| a.repintar = true);
                0
            }
            _ => DefWindowProcW(h, m, wp, l),
        }
    }
}

fn menu(h: HWND) {
    unsafe {
        let m = CreatePopupMenu();
        let pausado = avisos(|a| a.pausado);
        AppendMenuW(m, MF_STRING, PAUSAR, w(if pausado { "Seguir moviendo el fondo" } else { "Pausar el fondo" }).as_ptr());
        AppendMenuW(m, MF_STRING, QUITAR, w("Quitar y volver a mi fondo de antes").as_ptr());
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        SetForegroundWindow(h); // para que el menú se cierre al hacer clic fuera
        TrackPopupMenu(m, TPM_RIGHTBUTTON, p.x, p.y, 0, h, null());
        DestroyMenu(m);
    }
}

fn icono(h: HWND, que: u32) {
    unsafe {
        let mut d: NOTIFYICONDATAW = std::mem::zeroed();
        d.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        d.hWnd = h;
        d.uID = 1;
        d.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        d.uCallbackMessage = WM_ICONO;
        d.hIcon = LoadIconW(GetModuleHandleW(null()), 1 as _);
        for (a, b) in d.szTip.iter_mut().zip(w("REX · fondo del escritorio")) { *a = b }
        Shell_NotifyIconW(que, &d);
    }
}

fn clase(nombre: &str, f: WNDPROC, estilo: WNDCLASS_STYLES) {
    let n = w(nombre);
    unsafe {
        let c = WNDCLASSW {
            style: estilo, lpfnWndProc: f, cbClsExtra: 0, cbWndExtra: 0, hInstance: GetModuleHandleW(null()),
            hIcon: null_mut(), hCursor: LoadCursorW(null_mut(), IDC_ARROW), hbrBackground: null_mut(),
            lpszMenuName: null(), lpszClassName: n.as_ptr(),
        };
        RegisterClassW(&c);
    }
}

// ───────────── fondo ─────────────

struct Lamina { h: HWND, dc: HDC, pintada: bool }

struct Escena { pantallas: Vec<Pantalla>, sitio: Sitio, laminas: Vec<Lamina> }

fn montar(gl: bool) -> Option<Escena> {
    let sitio = sitio()?;
    let pantallas = pantallas();
    let mut laminas = Vec::new();
    for p in &pantallas {
        let h = colgar(&sitio, p)?;
        let dc = if gl { preparar(h)? } else { unsafe { GetDC(h) } };
        laminas.push(Lamina { h, dc, pintada: false });
    }
    (!laminas.is_empty()).then_some(Escena { pantallas, sitio, laminas })
}

impl Drop for Escena {
    fn drop(&mut self) {
        for l in &self.laminas {
            unsafe { DestroyWindow(l.h) };
        }
        // En el escritorio clásico lo dibujado se queda pegado: se le pide que pinte otra vez el fondo de Windows.
        // No cambia cuál es ni cómo está puesto.
        if self.sitio.iconos.is_none() {
            unsafe { SystemParametersInfoW(SPI_SETDESKWALLPAPER, 0, null_mut(), 0) };
        }
    }
}

/// Movimiento del ratón y parpadeo, igual que rex-fondos.js.
struct Vida { q: Cuadro, objetivo: [f32; 2], pos: POINT, movio: Instant, parpadeo: f32, prox: f32, mira: f32, azar: u32 }

impl Vida {
    fn nueva() -> Self {
        Self { q: Cuadro::default(), objetivo: [0.0; 2], pos: POINT { x: 0, y: 0 }, movio: Instant::now(), parpadeo: -9.0, prox: 2.5, mira: 0.0, azar: ahora() as u32 | 1 }
    }
    fn azar(&mut self) -> f32 {
        self.azar ^= self.azar << 13;
        self.azar ^= self.azar >> 17;
        self.azar ^= self.azar << 5;
        self.azar as f32 / u32::MAX as f32
    }
    fn avanzar(&mut self, dt: f32, c: &Config, pantallas: &[Pantalla]) {
        self.q.t += dt;
        let t = self.q.t;
        let mut p = POINT { x: 0, y: 0 };
        if c.raton && unsafe { GetCursorPos(&mut p) } != 0 && (p.x, p.y) != (self.pos.x, self.pos.y) {
            self.pos = p;
            if let Some(r) = pantallas.iter().map(|m| m.rect).find(|r| p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom) {
                self.objetivo = [(p.x - r.left) as f32 / ancho(&r) as f32 * 2.0 - 1.0, 1.0 - (p.y - r.top) as f32 / alto(&r) as f32 * 2.0];
                self.movio = Instant::now();
            }
        }
        let quieto = !c.raton || self.movio.elapsed() > Duration::from_millis(3500);
        self.q.activo += (if quieto { 0.0 } else { 1.0 } - self.q.activo) * (1.0 - (-dt * if quieto { 0.5 } else { 3.0 }).exp());
        let ojo = c.fondo == "ojo";
        let mut o = self.objetivo;
        if ojo {
            if quieto && t > self.mira {
                self.objetivo = [(self.azar() * 2.0 - 1.0) * 0.65, (self.azar() * 2.0 - 1.0) * 0.5];
                self.mira = t + 0.9 + self.azar() * 2.4;
            }
            if t >= self.prox {
                self.parpadeo = t;
                self.prox = t + 2.8 + self.azar() * 4.5;
            }
            let x = (t - self.parpadeo) / 0.26;
            let suave = |x: f32| x * x * (3.0 - 2.0 * x);
            self.q.parpadeo = if x >= 1.0 { 0.0 } else if x < 0.38 { suave(x / 0.38) } else { 1.0 - suave((x - 0.38) / 0.62) };
        } else {
            let d = 1.0 - self.q.activo;
            o = [o[0] * (1.0 - d) + d * 0.35 * (t * 0.11).sin(), o[1] * (1.0 - d) + d * 0.22 * (t * 0.083 + 1.3).sin()];
        }
        let a = 1.0 - (-dt * c.suavizado).exp();
        for i in 0..2 { self.q.raton[i] += (o[i] - self.q.raton[i]) * a }
    }
}

fn aflojar() {
    unsafe {
        // Menos prioridad que cualquier otro programa, y modo eficiencia del procesador.
        SetPriorityClass(GetCurrentProcess(), BELOW_NORMAL_PRIORITY_CLASS);
        let s = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
            StateMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED,
        };
        SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, &s as *const _ as _, size_of_val(&s) as u32);
    }
}

fn soltar_ram() {
    unsafe { SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX) };
}

/// (RAM en uso, memoria reservada) en MB.
fn ram() -> (f64, f64) {
    unsafe {
        let mut m: PROCESS_MEMORY_COUNTERS_EX = std::mem::zeroed();
        m.cb = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        GetProcessMemoryInfo(GetCurrentProcess(), &mut m as *mut _ as _, m.cb);
        (m.WorkingSetSize as f64 / 1048576.0, m.PrivateUsage as f64 / 1048576.0)
    }
}

fn con_bateria() -> bool {
    unsafe {
        let mut s: SYSTEM_POWER_STATUS = std::mem::zeroed();
        GetSystemPowerStatus(&mut s) != 0 && s.ACLineStatus == 0
    }
}

pub fn poner(carpeta: &Path) -> Result<(), String> {
    let c = Config::leer(carpeta).ok_or("Falta config.json o está dañado")?;
    if c.vencido() {
        olvidar(carpeta);
        return Ok(());
    }
    parar(); // el anterior, si había
    let _ = std::fs::remove_file(carpeta.join("error.txt"));
    aflojar();
    clase(CLASE_CONTROL, Some(control), CS_OWNDC);
    clase(CLASE_FONDO, Some(lamina), 0); // con CS_OWNDC no se vería: Windows no lo admite junto a WS_EX_LAYERED
    let ctl = unsafe {
        CreateWindowExW(WS_EX_TOOLWINDOW, w(CLASE_CONTROL).as_ptr(), w("REX fondo").as_ptr(), WS_POPUP, 0, 0, 1, 1,
            null_mut(), null_mut(), GetModuleHandleW(null()), null())
    };
    if ctl.is_null() {
        return Err("No pude crear la ventana de control".into());
    }
    if !c.siempre {
        AL_APAGAR.with(|f| *f.borrow_mut() = Some(carpeta.to_path_buf()));
    }
    avisos(|a| a.taskbar = unsafe { RegisterWindowMessageW(w("TaskbarCreated").as_ptr()) });
    unsafe {
        WTSRegisterSessionNotification(ctl, NOTIFY_FOR_THIS_SESSION);
        // GUID_CONSOLE_DISPLAY_STATE: pantalla apagada o encendida.
        let g = windows_sys::core::GUID::from_u128(0x6fe69556_704a_47a0_8f24_c28d936fda47);
        RegisterPowerSettingNotification(ctl as _, &g, DEVICE_NOTIFY_WINDOW_HANDLE);
    }
    // Al encender el PC, el escritorio puede tardar en aparecer.
    let mut listo = false;
    for _ in 0..60 {
        if sitio().is_some() { listo = true; break }
        std::thread::sleep(Duration::from_millis(500));
    }
    if !listo {
        return Err("No encontré el escritorio de Windows".into());
    }
    let r = if c.quieto { quieto(&c, carpeta, ctl) } else { vivo(&c, carpeta, ctl) };
    icono(ctl, NIM_DELETE);
    let quitado = avisos(|a| a.quitar);
    if r.is_err() || quitado || c.vencido() {
        olvidar(carpeta);
    }
    r
}

/// Atiende mensajes hasta `espera`. Falso = hay que cerrar.
fn atender(reloj: HANDLE, espera: Duration) -> bool {
    unsafe {
        let cuando = -((espera.as_nanos() / 100).max(1) as i64);
        SetWaitableTimer(reloj, &cuando, 0, None, null(), 0);
        loop {
            let r = MsgWaitForMultipleObjectsEx(1, &reloj, INFINITE, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
                if m.message == WM_QUIT {
                    return false;
                }
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
            if r != WAIT_OBJECT_0 + 1 || avisos(|a| a.quitar || a.estado || a.recolocar) {
                return !avisos(|a| a.quitar);
            }
        }
    }
}

fn reloj_fino() -> HANDLE {
    unsafe {
        let r = CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
        if r.is_null() { CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS) } else { r }
    }
}

/// REX marca con este mutex que hay un juego abierto desde él (aunque el juego vaya en ventana
/// o en otra pantalla).
fn hay_juego() -> bool {
    const SYNCHRONIZE: u32 = 0x0010_0000;
    let nombre: Vec<u16> = "Local\\CAZU-REX-juego\0".encode_utf16().collect();
    unsafe {
        let h = OpenMutexW(SYNCHRONIZE, 0, nombre.as_ptr());
        if h.is_null() {
            return false;
        }
        CloseHandle(h);
        true
    }
}

fn escribir_estado(carpeta: &Path, mut v: serde_json::Value) {
    let (uso, reservada) = ram();
    v["ram_mb"] = ((uso * 10.0).round() / 10.0).into();
    v["reservada_mb"] = ((reservada * 10.0).round() / 10.0).into();
    v["hora"] = ahora().into();
    let t = carpeta.join("estado.tmp");
    if std::fs::write(&t, v.to_string()).is_ok() {
        let _ = std::fs::rename(t, carpeta.join("estado.json"));
    }
}

const MIRAR: Duration = Duration::from_millis(400);

fn vivo(c: &Config, carpeta: &Path, ctl: HWND) -> Result<(), String> {
    let mut d = Dibujo::nuevo(ctl, c, carpeta)?;
    let mut e = montar(true).ok_or("No pude poner la ventana detrás de los iconos")?;
    arranque(c.siempre);
    icono(ctl, NIM_ADD);
    let reloj = reloj_fino();
    let mut vida = Vida::nueva();
    let (mut escala, mut fps, mut ms) = (c.escala, c.fps, 0.0f32);
    let (mut gasto, mut uso) = (Gasto::nuevo(), 0.0f32);
    let mut tapada = tapadas(&e.pantallas);
    let (mut miro, mut reviso, mut ajusto) = (Instant::now(), Instant::now(), Instant::now());
    let mut bateria = c.pausa_bateria && con_bateria();
    let mut jugando = hay_juego();
    let (mut gdi, mut cuadros, mut comprobar) = (false, 0u32, Some(12u32));
    let mut antes = Instant::now();
    let mut dormido = false;
    loop {
        let ini = Instant::now();
        if c.vencido() {
            return Ok(());
        }
        if miro.elapsed() >= MIRAR {
            miro = ini;
            tapada = tapadas(&e.pantallas);
            bateria = c.pausa_bateria && con_bateria();
            jugando = hay_juego();
        }
        if avisos(|a| std::mem::take(&mut a.recolocar)) || reviso.elapsed() > Duration::from_secs(5) {
            reviso = ini;
            let p = pantallas();
            let igual = p.len() == e.pantallas.len() && p.iter().zip(&e.pantallas).all(|(a, b)| (a.rect.left, a.rect.top, a.rect.right, a.rect.bottom) == (b.rect.left, b.rect.top, b.rect.right, b.rect.bottom));
            if !igual || e.laminas.iter().any(|l| unsafe { IsWindow(l.h) } == 0) {
                match montar(!gdi) {
                    Some(n) => { e = n; tapada = tapadas(&e.pantallas) }
                    // El Explorador se está reiniciando: se intenta en la próxima vuelta.
                    None => { if !atender(reloj, Duration::from_secs(1)) { return Ok(()) } avisos(|a| a.recolocar = true); continue }
                }
            } else {
                for (l, p) in e.laminas.iter().zip(&e.pantallas) {
                    if !en_su_sitio(l.h, &e.sitio) { acomodar(l.h, &e.sitio, p) }
                }
            }
        }
        if avisos(|a| std::mem::take(&mut a.repintar)) {
            for l in &mut e.laminas { l.pintada = false }
        }
        let (pausado, ciego) = avisos(|a| (a.pausado, a.bloqueado || a.apagada));
        let quieto = pausado || bateria || jugando;
        // Se dibuja en las pantallas a la vista; en pausa, solo la que perdió su dibujo.
        let toca: Vec<usize> = (0..e.laminas.len()).filter(|&i| !ciego && !tapada[i] && (!quieto || !e.laminas[i].pintada)).collect();
        let parado = toca.is_empty();
        if avisos(|a| std::mem::take(&mut a.estado)) {
            let porque = if ciego { "pantalla bloqueada" } else if pausado { "en pausa" } else if bateria { "con batería" } else if jugando { "jugando" } else if parado { "tapado por otra ventana" } else { "" };
            escribir_estado(carpeta, serde_json::json!({ "fondo": c.fondo, "gpu": d.gpu, "ms": ms, "uso_gpu": if parado { 0.0 } else { uso }, "fps": if parado { 0.0 } else { fps }, "escala": escala,
                "pausa": porque, "por": if gdi { "gdi" } else { "gl" }, "cuadros": cuadros, "elevado": e.sitio.iconos.is_some() }));
        }
        if parado {
            if !dormido {
                dormido = true;
                soltar_ram();
            }
            if !atender(reloj, MIRAR) { return Ok(()) }
            antes = Instant::now();
            continue;
        }
        if std::mem::take(&mut dormido) {
            gasto.reiniciar(); // el rato parado no cuenta
            ajusto = ini;
        }
        vida.avanzar(antes.elapsed().as_secs_f32().min(0.1), c, &e.pantallas);
        antes = ini;
        let p0 = e.pantallas[toca[0]].rect;
        // Mientras se comprueba si se ve hace falta el lienzo.
        let directo = toca.len() == 1 && escala >= 1.0 && !gdi && comprobar.is_none();
        if directo {
            match d.directo(e.laminas[toca[0]].dc, ancho(&p0), alto(&p0), &vida.q) {
                Ok(()) => e.laminas[toca[0]].pintada = true,
                Err(_) => avisos(|a| a.recolocar = true),
            }
        } else {
            d.dibujar(ancho(&p0), alto(&p0), escala, &vida.q)?;
        }
        for &i in toca.iter().filter(|_| !directo) {
            let r = e.pantallas[i].rect;
            match d.mostrar(e.laminas[i].dc, ancho(&r), alto(&r), gdi) {
                Ok(()) => e.laminas[i].pintada = true,
                Err(_) => avisos(|a| a.recolocar = true),
            }
        }
        cuadros += 1;
        if let Some(n) = d.ms() {
            ms = if ms == 0.0 { n } else { ms * 0.9 + n * 0.1 };
        }
        if cuadros > 20 && ajusto.elapsed() > Duration::from_millis(1500) {
            ajusto = ini;
            // Si Windows no da la cifra, al menos lo que tarda el dibujo.
            uso = gasto.uso().unwrap_or(ms * fps / 10.0);
            (escala, fps) = ajustar(uso, escala, fps, c);
        }
        if cuadros == 30 {
            soltar_ram(); // lo que usó el driver para arrancar
        }
        if comprobar == Some(0) {
            comprobar = None;
            // Algunos drivers no logran mostrar OpenGL detrás de los iconos: se mira la pantalla de verdad.
            if !se_ve(&mut d, &e.pantallas[toca[0]].rect)? {
                gdi = true;
                e = montar(false).ok_or("No pude poner la ventana detrás de los iconos")?;
            }
            d.olvidar_copia();
        } else if let Some(n) = comprobar.as_mut() {
            *n -= 1;
        }
        let falta = Duration::from_secs_f32(1.0 / fps).saturating_sub(ini.elapsed());
        if !atender(reloj, falta.max(Duration::from_millis(1))) { return Ok(()) }
    }
}

/// Compara lo dibujado con lo que se ve en los huecos del escritorio sin iconos ni ventanas.
fn se_ve(d: &mut Dibujo, r: &RECT) -> Result<bool, String> {
    std::thread::sleep(Duration::from_millis(60));
    let (aw, ah) = (ancho(r), alto(r));
    let px = d.leer(aw, ah)?;
    let ve = capturar(r);
    let (mut n, mut mal) = (0, 0);
    for j in 1..10 {
        for i in 1..16 {
            let (x, y) = (aw * i / 16, ah * j / 10);
            if !es_escritorio(r.left + x, r.top + y) { continue }
            let k = (((ah - 1 - y) * aw + x) * 4) as usize;
            let dif: i32 = (k..k + 3).map(|a| (px[a] as i32 - ve[a] as i32).abs()).sum();
            n += 1;
            if dif > 60 { mal += 1 }
        }
    }
    // Con pocos huecos a la vista no se puede saber: se deja como está.
    Ok(n < 12 || mal * 2 < n)
}

/// Imagen quieta: un proceso la dibuja con la gráfica y se cierra; otro, sin abrir la gráfica, la deja puesta.
fn quieto(c: &Config, carpeta: &Path, ctl: HWND) -> Result<(), String> {
    let archivo = carpeta.join("quieto.bgra");
    if !archivo.exists() {
        let mut d = Dibujo::nuevo(ctl, c, carpeta)?;
        let r = pantallas().first().ok_or("No hay pantalla")?.rect;
        let (w, h) = (ancho(&r), alto(&r));
        d.dibujar(w, h, 1.0, &Cuadro { t: 8.0, ..Default::default() })?;
        let mut b = Vec::with_capacity((w * h * 4 + 8) as usize);
        b.extend(w.to_le_bytes());
        b.extend(h.to_le_bytes());
        b.extend(d.leer(w, h)?);
        std::fs::write(&archivo, b).map_err(|e| format!("No pude guardar la imagen: {e}"))?;
        drop(d);
        // El nuevo cierra a este al arrancar. Así el driver de la gráfica no se queda en la RAM.
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        std::process::Command::new(exe).arg("--carpeta").arg(carpeta).spawn().map_err(|e| e.to_string())?;
        AL_APAGAR.with(|f| *f.borrow_mut() = None);
        let reloj = reloj_fino();
        atender(reloj, Duration::from_secs(5));
        return Ok(());
    }
    arranque(c.siempre);
    icono(ctl, NIM_ADD);
    let reloj = reloj_fino();
    let mut e = montar(false).ok_or("No pude poner la ventana detrás de los iconos")?;
    let mut pintar = true;
    loop {
        if c.vencido() {
            return Ok(());
        }
        if avisos(|a| std::mem::take(&mut a.repintar)) || pintar {
            pintar = false;
            pintar_quieto(&archivo, &e)?;
            soltar_ram();
        }
        if !atender(reloj, Duration::from_secs(5)) { return Ok(()) }
        if avisos(|a| std::mem::take(&mut a.estado)) {
            escribir_estado(carpeta, serde_json::json!({ "fondo": c.fondo, "uso_gpu": 0, "fps": 0, "pausa": "", "quieto": true, "por": "gdi", "elevado": e.sitio.iconos.is_some() }));
        }
        avisos(|a| a.recolocar = false);
        let p = pantallas();
        let igual = p.len() == e.pantallas.len() && p.iter().zip(&e.pantallas).all(|(a, b)| (a.rect.left, a.rect.top, a.rect.right, a.rect.bottom) == (b.rect.left, b.rect.top, b.rect.right, b.rect.bottom));
        if !igual || e.laminas.iter().any(|l| unsafe { IsWindow(l.h) } == 0) {
            if let Some(n) = montar(false) {
                e = n;
                pintar = true;
            }
        } else {
            for (l, p) in e.laminas.iter().zip(&e.pantallas) {
                if !en_su_sitio(l.h, &e.sitio) { acomodar(l.h, &e.sitio, p) }
            }
        }
    }
}

fn pintar_quieto(archivo: &Path, e: &Escena) -> Result<(), String> {
    let b = std::fs::read(archivo).map_err(|x| x.to_string())?;
    let n = |i: usize| b.get(i..i + 4).map_or(0, |x| i32::from_le_bytes([x[0], x[1], x[2], x[3]]));
    let (w, h) = (n(0), n(4));
    if w <= 0 || h <= 0 || b.len() as i64 != w as i64 * h as i64 * 4 + 8 {
        let _ = std::fs::remove_file(archivo);
        return Err("La imagen guardada está dañada".into());
    }
    let cab = cabecera(w, h);
    for (l, p) in e.laminas.iter().zip(&e.pantallas) {
        let (aw, ah) = (ancho(&p.rect), alto(&p.rect));
        let r = recorte(w, h, aw, ah);
        unsafe {
            SetStretchBltMode(l.dc, HALFTONE);
            StretchDIBits(l.dc, 0, 0, aw, ah, r.0, r.1, r.2 - r.0, r.3 - r.1, b[8..].as_ptr() as _, &cab, DIB_RGB_COLORS, SRCCOPY);
        }
    }
    Ok(())
}
