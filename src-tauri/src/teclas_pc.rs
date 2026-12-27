//! Teclas a gusto en los juegos de PC (v0.49) — CAZU — GPL-3.0-or-later
//! Mientras un juego de la biblioteca con sus teclas puestas está delante, REX cambia una tecla o un clic por otro
//! (W → flecha arriba, clic → Enter…). F9 lo pausa para poder escribir. No lee ni toca nada del juego.
//! Los ganchos de Windows solo existen mientras ese juego está delante.
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

/// Una tecla por su sitio en el teclado (código de escaneo, extendida), un botón del ratón o la rueda.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Entrada { Tecla(u16, bool), Raton(u8), Rueda(bool) }
use Entrada::{Raton, Rueda, Tecla};

const F9: Entrada = Tecla(0x43, false);

/// `KeyboardEvent.code` → sitio en el teclado.
pub fn entrada(n: &str) -> Option<Entrada> {
    const FILAS: [(&str, u16); 3] = [("QWERTYUIOP", 0x10), ("ASDFGHJKL", 0x1E), ("ZXCVBNM", 0x2C)];
    let una = |t: &str| t.chars().next().filter(|_| t.len() == 1);
    if let Some(c) = n.strip_prefix("Key").and_then(una) {
        return FILAS.iter().find_map(|(f, base)| f.find(c).map(|i| Tecla(base + i as u16, false)));
    }
    if let Some(d) = n.strip_prefix("Digit").and_then(una).and_then(|c| c.to_digit(10)) { return Some(Tecla(if d == 0 { 0x0B } else { d as u16 + 1 }, false)) }
    if let Some(d) = n.strip_prefix("Numpad").and_then(una).and_then(|c| c.to_digit(10)) {
        return Some(Tecla([0x52, 0x4F, 0x50, 0x51, 0x4B, 0x4C, 0x4D, 0x47, 0x48, 0x49][d as usize], false));
    }
    if let Some(d) = n.strip_prefix('F').and_then(|x| x.parse::<u16>().ok()) {
        return match d { 1..=10 => Some(Tecla(0x3A + d, false)), 11 | 12 => Some(Tecla(0x4C + d, false)), _ => None };
    }
    Some(match n {
        "Raton0" => Raton(0), "Raton1" => Raton(1), "Raton2" => Raton(2),
        "RuedaArriba" => Rueda(true), "RuedaAbajo" => Rueda(false),
        "ArrowUp" => Tecla(0x48, true), "ArrowDown" => Tecla(0x50, true), "ArrowLeft" => Tecla(0x4B, true), "ArrowRight" => Tecla(0x4D, true),
        "PageUp" => Tecla(0x49, true), "PageDown" => Tecla(0x51, true), "Home" => Tecla(0x47, true), "End" => Tecla(0x4F, true),
        "Insert" => Tecla(0x52, true), "Delete" => Tecla(0x53, true),
        "Escape" => Tecla(0x01, false), "Minus" => Tecla(0x0C, false), "Equal" => Tecla(0x0D, false), "Backspace" => Tecla(0x0E, false),
        "Tab" => Tecla(0x0F, false), "BracketLeft" => Tecla(0x1A, false), "BracketRight" => Tecla(0x1B, false), "Enter" => Tecla(0x1C, false),
        "NumpadEnter" => Tecla(0x1C, true), "ControlLeft" => Tecla(0x1D, false), "ControlRight" => Tecla(0x1D, true),
        "Semicolon" => Tecla(0x27, false), "Quote" => Tecla(0x28, false), "Backquote" => Tecla(0x29, false), "ShiftLeft" => Tecla(0x2A, false),
        "Backslash" => Tecla(0x2B, false), "IntlBackslash" => Tecla(0x56, false), "Comma" => Tecla(0x33, false), "Period" => Tecla(0x34, false),
        "Slash" => Tecla(0x35, false), "ShiftRight" => Tecla(0x36, false), "AltLeft" => Tecla(0x38, false), "AltRight" => Tecla(0x38, true),
        "Space" => Tecla(0x39, false), "CapsLock" => Tecla(0x3A, false),
        "NumpadMultiply" => Tecla(0x37, false), "NumpadDivide" => Tecla(0x35, true), "NumpadSubtract" => Tecla(0x4A, false),
        "NumpadAdd" => Tecla(0x4E, false), "NumpadDecimal" => Tecla(0x53, false),
        _ => return None,
    })
}

/// Las reglas que sirven: F9 es de REX y una tecla que da lo mismo no se cambia.
pub fn reglas(p: &Value) -> HashMap<Entrada, Entrada> {
    if p["activo"] == false { return HashMap::new() }
    p["reglas"].as_object().into_iter().flatten().take(120)
        .filter_map(|(a, b)| Some((entrada(a)?, entrada(b.as_str()?)?))).filter(|(a, b)| a != b && *a != F9).collect()
}

pub struct Puesto { pub id: String, pub carpeta: PathBuf, pub reglas: HashMap<Entrada, Entrada> }

/// El juego de esa ruta; si hay carpetas una dentro de otra, la más concreta.
fn cual<'a>(l: &'a [Puesto], exe: &Path) -> Option<&'a Puesto> {
    l.iter().filter(|p| exe.starts_with(&p.carpeta)).max_by_key(|p| p.carpeta.components().count())
}

/// Lo que se está apretando y por qué se cambió.
#[derive(Default)]
pub struct Cambio { reglas: HashMap<Entrada, Entrada>, puestas: HashMap<Entrada, Entrada>, pub pausa: bool }

impl Cambio {
    pub fn nuevo(reglas: HashMap<Entrada, Entrada>) -> Self { Cambio { reglas, ..Default::default() } }
    /// None = sigue como estaba. Some = no llega al juego; se manda eso (y si se aprieta o se suelta).
    pub fn pasar(&mut self, e: Entrada, baja: bool) -> Option<Vec<(Entrada, bool)>> {
        if !baja {
            let s = self.puestas.remove(&e)?;
            // Dos teclas que dan lo mismo: se suelta con la última.
            return Some(if self.puestas.values().any(|x| *x == s) { vec![] } else { vec![(s, false)] });
        }
        // Lo que ya estaba apretado sigue siendo lo mismo aunque se acabe de pausar.
        if let Some(s) = self.puestas.get(&e) { return Some(if matches!(e, Tecla(..)) && matches!(s, Tecla(..)) { vec![(*s, true)] } else { vec![] }) }
        if self.pausa { return None }
        let s = *self.reglas.get(&e)?;
        if matches!(s, Rueda(_)) { return Some(vec![(s, true)]) }
        let ya = self.puestas.values().any(|x| *x == s);
        self.puestas.insert(e, s);
        Some(if ya { vec![] } else { vec![(s, true)] })
    }
    /// Suelta todo: al cambiar de ventana, al pausar o al cerrar.
    pub fn soltar(&mut self) -> Vec<(Entrada, bool)> {
        let mut v: Vec<Entrada> = Vec::new();
        for (_, s) in self.puestas.drain() { if !v.contains(&s) { v.push(s) } }
        v.into_iter().map(|s| (s, false)).collect()
    }
}

/// Lee otra vez las teclas de cada juego: al abrir REX, al guardarlas y al lanzar un juego.
pub fn recargar(app: &AppHandle) {
    let t = crate::controles::todos(app);
    let mut puestos: Vec<Puesto> = Vec::new();
    if t.keys().any(|k| k.starts_with("pc:")) {
        for j in crate::biblioteca::leer(app).unwrap_or_default() {
            let Some(p) = t.get(&format!("pc:{}", j.id)) else { continue };
            let reglas = reglas(p);
            // Una carpeta que no está (disco desconectado) se vuelve a mirar al lanzar el juego.
            if let (false, Ok(carpeta)) = (reglas.is_empty(), Path::new(&j.carpeta).canonicalize()) { puestos.push(Puesto { id: j.id, carpeta, reglas }) }
        }
    }
    #[cfg(windows)]
    ganchos::poner(app, puestos);
    #[cfg(not(windows))]
    let _ = puestos;
}

/// REX se cierra: nada queda apretado.
pub fn terminar() {
    #[cfg(windows)]
    ganchos::terminar();
}

#[cfg(windows)]
mod ganchos {
    use super::*;
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    use tauri::Emitter;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    static PUESTOS: Mutex<Vec<Puesto>> = Mutex::new(Vec::new());
    /// Sube al cambiar las reglas: el hilo las vuelve a mirar.
    static VEZ: AtomicU64 = AtomicU64::new(0);
    static VIVE: AtomicBool = AtomicBool::new(false);
    static HILO: AtomicU32 = AtomicU32::new(0);

    struct Aqui { app: AppHandle, id: String, ventana: isize, c: Cambio, sueltas: Vec<(Instant, Entrada)>, teclado: HHOOK, raton: HHOOK }
    thread_local! { static AQUI: RefCell<Option<Aqui>> = const { RefCell::new(None) }; }

    pub fn poner(app: &AppHandle, l: Vec<Puesto>) {
        let hay = !l.is_empty();
        *PUESTOS.lock().unwrap_or_else(|e| e.into_inner()) = l;
        VEZ.fetch_add(1, Ordering::SeqCst);
        if hay && !VIVE.swap(true, Ordering::SeqCst) {
            let app = app.clone();
            std::thread::spawn(move || vivir(app));
        }
    }

    pub fn terminar() {
        let h = HILO.load(Ordering::SeqCst);
        if h == 0 { return }
        unsafe { PostThreadMessageW(h, WM_QUIT, 0, 0) };
        for _ in 0..20 { if !VIVE.load(Ordering::SeqCst) { break } std::thread::sleep(Duration::from_millis(10)); }
    }

    fn exe(h: HWND) -> Option<PathBuf> {
        let (mut pid, mut b, mut n) = (0u32, [0u16; 1024], 1024u32);
        unsafe {
            GetWindowThreadProcessId(h, &mut pid);
            if pid == 0 || pid == std::process::id() { return None }
            let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if p.is_null() { return None }
            let bien = QueryFullProcessImageNameW(p, 0, b.as_mut_ptr(), &mut n) != 0;
            CloseHandle(p);
            if !bien { return None }
        }
        PathBuf::from(String::from_utf16_lossy(&b[..n as usize])).canonicalize().ok()
    }

    pub(super) fn mandar(v: &[(Entrada, bool)]) {
        let l: Vec<INPUT> = v.iter().map(|&(e, baja)| match e {
            Tecla(s, ext) => {
                let f = KEYEVENTF_SCANCODE | if ext { KEYEVENTF_EXTENDEDKEY } else { 0 } | if baja { 0 } else { KEYEVENTF_KEYUP };
                INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: 0, wScan: s, dwFlags: f, time: 0, dwExtraInfo: 0 } } }
            }
            Raton(_) | Rueda(_) => {
                let (f, d) = match e {
                    Raton(0) => (if baja { MOUSEEVENTF_LEFTDOWN } else { MOUSEEVENTF_LEFTUP }, 0),
                    Raton(1) => (if baja { MOUSEEVENTF_MIDDLEDOWN } else { MOUSEEVENTF_MIDDLEUP }, 0),
                    Rueda(arriba) => (MOUSEEVENTF_WHEEL, if arriba { 120 } else { -120 }),
                    _ => (if baja { MOUSEEVENTF_RIGHTDOWN } else { MOUSEEVENTF_RIGHTUP }, 0),
                };
                INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi: MOUSEINPUT { dx: 0, dy: 0, mouseData: d as _, dwFlags: f, time: 0, dwExtraInfo: 0 } } }
            }
        }).collect();
        if !l.is_empty() { unsafe { SendInput(l.len() as u32, l.as_ptr(), std::mem::size_of::<INPUT>() as i32) }; }
    }

    /// Pasa una entrada por las reglas. true = no sigue. Se manda ya sin nada prestado: SendInput vuelve a entrar aquí.
    fn pasar(e: Entrada, baja: bool) -> bool {
        let v = AQUI.with(|a| {
            let mut a = a.try_borrow_mut().ok()?;
            let a = a.as_mut()?;
            if unsafe { GetForegroundWindow() } as isize != a.ventana && baja { return None }
            if e == F9 {
                if !baja { return Some(vec![]) }
                a.c.pausa = !a.c.pausa;
                let v = if a.c.pausa { a.c.soltar() } else { vec![] };
                let _ = a.app.emit("teclas-pc", serde_json::json!({ "que": if a.c.pausa { "pausa" } else { "sigue" }, "id": a.id }));
                return Some(v);
            }
            let r = a.c.pasar(e, baja)?;
            // La rueda no se suelta: su tecla dura lo justo para que el juego la vea.
            if let (Rueda(_), Some(&(s, _))) = (e, r.first()) {
                a.c.puestas.remove(&e);
                a.sueltas.push((Instant::now() + Duration::from_millis(45), s));
            }
            Some(r)
        });
        match v { Some(v) => { mandar(&v); true } None => false }
    }

    unsafe extern "system" fn del_teclado(c: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if c == HC_ACTION as i32 {
            let k = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
            let baja = matches!(w as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            let s = k.scanCode as u16;
            // El Shift derecho llega como extendida según el teclado. Alt+Tab, Alt+F4 y Alt+Enter son de Windows.
            let e = Tecla(s, k.flags & LLKHF_EXTENDED != 0 && s != 0x36);
            let con_alt = baja && k.flags & LLKHF_ALTDOWN != 0;
            if k.flags & LLKHF_INJECTED == 0 && !con_alt && pasar(e, baja) { return 1 }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), c, w, l) }
    }

    /// ¿El puntero está dentro del juego? (no en su título, ni en otra ventana)
    fn dentro(p: POINT) -> bool {
        let Some(h) = AQUI.with(|a| a.try_borrow().ok()?.as_ref().map(|a| a.ventana)) else { return false };
        unsafe {
            let h = h as HWND;
            if GetAncestor(WindowFromPoint(p), GA_ROOT) != GetAncestor(h, GA_ROOT) { return false }
            let (mut r, mut o): (RECT, POINT) = (std::mem::zeroed(), std::mem::zeroed());
            GetClientRect(h, &mut r) != 0 && ClientToScreen(h, &mut o) != 0 && p.x >= o.x && p.y >= o.y && p.x < o.x + r.right && p.y < o.y + r.bottom
        }
    }

    unsafe extern "system" fn del_raton(c: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if c == HC_ACTION as i32 && w as u32 != WM_MOUSEMOVE {
            let m = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
            let e = match w as u32 {
                WM_LBUTTONDOWN => Some((Raton(0), true)),
                WM_LBUTTONUP => Some((Raton(0), false)),
                WM_MBUTTONDOWN => Some((Raton(1), true)),
                WM_MBUTTONUP => Some((Raton(1), false)),
                WM_RBUTTONDOWN => Some((Raton(2), true)),
                WM_RBUTTONUP => Some((Raton(2), false)),
                WM_MOUSEWHEEL => Some((Rueda((m.mouseData >> 16) as i16 > 0), true)),
                _ => None,
            };
            if let Some((e, baja)) = e {
                if m.flags & LLMHF_INJECTED == 0 && (!baja || dentro(m.pt)) && pasar(e, baja) { return 1 }
            }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), c, w, l) }
    }

    /// Quita los ganchos y suelta lo apretado.
    fn quitar() {
        let Some(mut a) = AQUI.with(|a| a.borrow_mut().take()) else { return };
        unsafe {
            if !a.teclado.is_null() { UnhookWindowsHookEx(a.teclado); }
            if !a.raton.is_null() { UnhookWindowsHookEx(a.raton); }
        }
        let mut v = a.c.soltar();
        v.extend(a.sueltas.drain(..).map(|x| (x.1, false)));
        mandar(&v);
        let _ = a.app.emit("teclas-pc", serde_json::json!({ "que": "fuera", "id": a.id }));
    }

    fn vivir(app: AppHandle) {
        HILO.store(unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() }, Ordering::SeqCst);
        let (mut vista, mut vez, mut pausado) = (0isize, 0u64, String::new());
        let mut paso = 0u32;
        unsafe {
            let reloj = SetTimer(std::ptr::null_mut(), 0, 20, None);
            let mut m: MSG = std::mem::zeroed();
            while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
                if m.message != WM_TIMER { continue }
                let ya: Vec<(Entrada, bool)> = AQUI.with(|a| {
                    let mut a = a.borrow_mut();
                    let Some(a) = a.as_mut() else { return vec![] };
                    let ahora = Instant::now();
                    let v = a.sueltas.iter().filter(|x| x.0 <= ahora).map(|x| (x.1, false)).collect();
                    a.sueltas.retain(|x| x.0 > ahora);
                    v
                });
                mandar(&ya);
                // Qué hay delante se mira unas 6 veces por segundo; el .exe, solo si cambió la ventana.
                paso += 1;
                if paso % 8 != 0 { continue }
                let (h, v) = (GetForegroundWindow(), VEZ.load(Ordering::SeqCst));
                if h as isize == vista && v == vez { continue }
                (vista, vez) = (h as isize, v);
                // La pausa se recuerda al salir y volver al mismo juego.
                AQUI.with(|a| if let Some(a) = a.borrow().as_ref() { pausado = if a.c.pausa { a.id.clone() } else { String::new() } });
                quitar();
                let Some(e) = exe(h) else { continue };
                let hallado = {
                    let l = PUESTOS.lock().unwrap_or_else(|e| e.into_inner());
                    cual(&l, &e).map(|p| (p.id.clone(), p.reglas.clone()))
                };
                let Some((id, reglas)) = hallado else { continue };
                let mut c = Cambio::nuevo(reglas);
                c.pausa = pausado == id;
                let yo = GetModuleHandleW(std::ptr::null());
                let teclado = SetWindowsHookExW(WH_KEYBOARD_LL, Some(del_teclado), yo, 0);
                let raton = if c.reglas.keys().any(|e| !matches!(e, Tecla(..))) { SetWindowsHookExW(WH_MOUSE_LL, Some(del_raton), yo, 0) } else { std::ptr::null_mut() };
                if teclado.is_null() { crate::registro::anotar("AVISO", "Windows no dejó poner las teclas del juego"); }
                let _ = app.emit("teclas-pc", serde_json::json!({ "que": if c.pausa { "pausa" } else { "puestas" }, "id": id }));
                AQUI.with(|a| *a.borrow_mut() = Some(Aqui { app: app.clone(), id, ventana: h as isize, c, sueltas: vec![], teclado, raton }));
            }
            KillTimer(std::ptr::null_mut(), reloj);
        }
        quitar();
        HILO.store(0, Ordering::SeqCst);
        VIVE.store(false, Ordering::SeqCst);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    fn wasd() -> Cambio {
        Cambio::nuevo(reglas(&json!({ "reglas": { "KeyW": "ArrowUp", "KeyE": "Enter", "Raton0": "Enter", "RuedaArriba": "ArrowUp", "F9": "KeyA", "KeyZ": "KeyZ", "Nada": "KeyA", "KeyX": "Pad1" } })))
    }

    #[test]
    fn nombres_del_teclado() {
        assert_eq!(entrada("KeyW"), Some(Tecla(0x11, false)));
        assert_eq!(entrada("KeyM"), Some(Tecla(0x32, false)));
        assert_eq!(entrada("KeyL"), Some(Tecla(0x26, false)));
        assert_eq!(entrada("Digit0"), Some(Tecla(0x0B, false)));
        assert_eq!(entrada("Digit1"), Some(Tecla(0x02, false)));
        assert_eq!(entrada("F9"), Some(F9));
        assert_eq!(entrada("F12"), Some(Tecla(0x58, false)));
        assert_eq!(entrada("ArrowUp"), Some(Tecla(0x48, true)));
        assert_eq!(entrada("Numpad8"), Some(Tecla(0x48, false)));
        assert!(entrada("Pad0").is_none() && entrada("Keyé").is_none() && entrada("F99").is_none() && entrada("").is_none());
    }

    #[test]
    fn cambia_y_suelta_una_sola_vez() {
        let (w, e, clic, arriba, enter) = (entrada("KeyW").unwrap(), entrada("KeyE").unwrap(), Raton(0), entrada("ArrowUp").unwrap(), entrada("Enter").unwrap());
        let mut c = wasd();
        assert_eq!(c.reglas.len(), 4);
        assert_eq!(c.pasar(w, true), Some(vec![(arriba, true)]));
        assert_eq!(c.pasar(w, true), Some(vec![(arriba, true)])); // repetición del teclado
        assert_eq!(c.pasar(w, false), Some(vec![(arriba, false)]));
        assert_eq!(c.pasar(w, false), None);
        assert_eq!(c.pasar(clic, true), Some(vec![(enter, true)]));
        assert_eq!(c.pasar(e, true), Some(vec![]));
        assert_eq!(c.pasar(clic, false), Some(vec![]));
        assert_eq!(c.pasar(e, false), Some(vec![(enter, false)]));
        assert_eq!(c.pasar(entrada("KeyA").unwrap(), true), None);
    }

    #[test]
    fn la_pausa_no_deja_nada_apretado() {
        let (w, arriba) = (entrada("KeyW").unwrap(), entrada("ArrowUp").unwrap());
        let mut c = wasd();
        c.pasar(w, true);
        c.pausa = true;
        assert_eq!(c.soltar(), vec![(arriba, false)]);
        assert_eq!(c.pasar(w, true), None);
        assert!(reglas(&json!({ "activo": false, "reglas": { "KeyW": "ArrowUp" } })).is_empty());
    }

    /// En Windows de verdad: lo que manda REX lo ve un juego que pregunta por la tecla.
    #[cfg(windows)]
    #[test]
    fn las_teclas_llegan() {
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
        for (n, vk) in [("ArrowUp", VK_UP), ("Enter", VK_RETURN), ("PageUp", VK_PRIOR), ("ControlLeft", VK_LCONTROL), ("KeyZ", VK_Z)] {
            let e = entrada(n).unwrap();
            let abajo = || { std::thread::sleep(std::time::Duration::from_millis(60)); unsafe { GetAsyncKeyState(vk as i32) < 0 } };
            ganchos::mandar(&[(e, true)]);
            let si = abajo();
            ganchos::mandar(&[(e, false)]);
            assert!(si, "{n} no llegó");
            assert!(!abajo(), "{n} se quedó apretada");
        }
    }

    #[test]
    fn el_juego_mas_concreto() {
        let p = |id: &str, c: &str| Puesto { id: id.into(), carpeta: c.into(), reglas: HashMap::new() };
        let l = [p("todo", "/j"), p("uno", "/j/uno")];
        assert_eq!(cual(&l, Path::new("/j/uno/Game.exe")).unwrap().id, "uno");
        assert_eq!(cual(&l, Path::new("/j/unos/Game.exe")).unwrap().id, "todo");
        assert!(cual(&l, Path::new("/k/Game.exe")).is_none());
    }
}
