//! Ventanas detrás de los iconos del escritorio y qué pantallas están tapadas.
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

#[derive(Clone, Copy)]
pub struct Pantalla {
    pub rect: RECT,
    pub trabajo: RECT,
    pub principal: bool,
}

pub fn ancho(r: &RECT) -> i32 { r.right - r.left }
pub fn alto(r: &RECT) -> i32 { r.bottom - r.top }

pub fn pantallas() -> Vec<Pantalla> {
    unsafe extern "system" fn una(m: HMONITOR, _: HDC, _: *mut RECT, l: LPARAM) -> BOOL {
        unsafe {
            let mut i: MONITORINFO = std::mem::zeroed();
            i.cbSize = size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(m, &mut i) != 0 {
                (*(l as *mut Vec<Pantalla>)).push(Pantalla { rect: i.rcMonitor, trabajo: i.rcWork, principal: i.dwFlags & 1 != 0 });
            }
        }
        1
    }
    let mut v: Vec<Pantalla> = Vec::new();
    unsafe { EnumDisplayMonitors(null_mut(), null(), Some(una), &mut v as *mut _ as LPARAM) };
    v.sort_by_key(|p| !p.principal);
    v
}

/// Dónde se cuelga el fondo.
pub struct Sitio {
    pub padre: HWND,
    /// Windows 11 24H2 o posterior: iconos y fondo son hijos de Progman; hay que quedar justo debajo de los iconos.
    pub iconos: Option<HWND>,
}

pub fn sitio() -> Option<Sitio> {
    unsafe extern "system" fn con_iconos(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            if !FindWindowExW(h, null_mut(), w("SHELLDLL_DefView").as_ptr(), null()).is_null() {
                *(l as *mut HWND) = h;
                return 0;
            }
        }
        1
    }
    unsafe {
        let progman = FindWindowW(w("Progman").as_ptr(), null());
        if progman.is_null() {
            return None;
        }
        let def = w("SHELLDLL_DefView");
        let obrero = w("WorkerW");
        let buscar = || -> Option<Sitio> {
            let iconos = FindWindowExW(progman, null_mut(), def.as_ptr(), null());
            let elevado = GetWindowLongPtrW(progman, GWL_EXSTYLE) as u32 & WS_EX_NOREDIRECTIONBITMAP != 0;
            if !iconos.is_null() && elevado {
                if std::env::var("REX_FONDO_VAR").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(0) & 4 != 0 {
                    return Some(Sitio { padre: FindWindowExW(progman, null_mut(), obrero.as_ptr(), null()), iconos: None });
                }
                return Some(Sitio { padre: progman, iconos: Some(iconos) });
            }
            // Windows 10 y 11 hasta 23H2: el WorkerW que va detrás del que tiene los iconos.
            let mut dueno: HWND = null_mut();
            EnumWindows(Some(con_iconos), &mut dueno as *mut _ as LPARAM);
            if dueno.is_null() {
                return None;
            }
            let atras = FindWindowExW(null_mut(), dueno, obrero.as_ptr(), null());
            (!atras.is_null()).then_some(Sitio { padre: atras, iconos: None })
        };
        // El mensaje 0x052C le pide al Explorador separar los iconos del fondo; una vez basta.
        if let Some(s) = buscar()
            && std::env::var("REX_FONDO_VAR").ok().and_then(|v| v.parse::<u32>().ok()).unwrap_or(0) & 8 == 0
            && (s.iconos.is_none() || !FindWindowExW(progman, null_mut(), obrero.as_ptr(), null()).is_null())
        {
            return Some(s);
        }
        let mut r = 0usize;
        SendMessageTimeoutW(progman, 0x052C, 0xD, 1, SMTO_NORMAL, 1000, &mut r);
        for _ in 0..20 {
            if let Some(s) = buscar() {
                return Some(s);
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        None
    }
}

pub const CLASE_FONDO: &str = "RexFondoVentana";

pub fn colgar(s: &Sitio, p: &Pantalla) -> Option<HWND> {
    unsafe {
        // Se crea suelta e invisible, y ya con su estilo se cuelga del escritorio.
        // En el escritorio nuevo (24H2) solo se ven los hijos con WS_EX_LAYERED.
        let capa = if s.iconos.is_some() { WS_EX_LAYERED } else { 0 };
        let var: u32 = std::env::var("REX_FONDO_VAR").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let directa = var & 16 != 0;
        let h = CreateWindowExW(
            capa | if var & 1 != 0 { 0 } else { WS_EX_TRANSPARENT } | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            w(CLASE_FONDO).as_ptr(), w("REX fondo").as_ptr(), if directa { WS_CHILD | WS_CLIPSIBLINGS } else { WS_POPUP },
            p.rect.left, p.rect.top, ancho(&p.rect), alto(&p.rect),
            if directa { s.padre } else { null_mut() }, null_mut(), GetModuleHandleW(null()), null(),
        );
        if h.is_null() {
            return None;
        }
        if capa != 0 {
            SetLayeredWindowAttributes(h, 0, 255, LWA_ALPHA);
        }
        if !directa {
        SetWindowLongPtrW(h, GWL_STYLE, (WS_CHILD | WS_CLIPSIBLINGS) as isize);
        SetParent(h, s.padre);
        }
        if GetAncestor(h, GA_PARENT) != s.padre {
            DestroyWindow(h);
            return None;
        }
        if var & 2 != 0 { SetLayeredWindowAttributes(h, 0, 255, LWA_ALPHA); }
        acomodar(h, s, p);
        Some(h)
    }
}

/// Posición y orden correctos (el Explorador a veces vuelve a crear su capa encima).
pub fn acomodar(h: HWND, s: &Sitio, p: &Pantalla) {
    unsafe {
        let mut o = POINT { x: p.rect.left, y: p.rect.top };
        MapWindowPoints(null_mut(), s.padre, &mut o, 1);
        let detras = s.iconos.unwrap_or(HWND_TOP);
        SetWindowPos(h, detras, o.x, o.y, ancho(&p.rect), alto(&p.rect), SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
}

/// ¿Sigue colgada, visible y por encima de la capa del fondo de Windows?
pub fn en_su_sitio(h: HWND, s: &Sitio) -> bool {
    unsafe {
        if IsWindow(h) == 0 || IsWindow(s.padre) == 0 || IsWindowVisible(h) == 0 {
            return false;
        }
        let Some(iconos) = s.iconos else { return true };
        let obrero: Vec<u16> = w("WorkerW");
        let mut x = GetWindow(h, GW_HWNDPREV);
        let mut vio_iconos = false;
        while !x.is_null() {
            if x == iconos { vio_iconos = true }
            let mut n = [0u16; 16];
            let k = GetClassNameW(x, n.as_mut_ptr(), 16) as usize;
            if n[..k] == obrero[..obrero.len() - 1] && IsWindowVisible(x) != 0 {
                return false;
            }
            x = GetWindow(x, GW_HWNDPREV);
        }
        vio_iconos
    }
}

/// Para cada pantalla: ¿una ventana la tapa entera (maximizada, juego, pantalla completa)?
pub fn tapadas(p: &[Pantalla]) -> Vec<bool> {
    struct D<'a> { p: &'a [Pantalla], r: Vec<bool> }
    unsafe extern "system" fn una(h: HWND, l: LPARAM) -> BOOL {
        unsafe {
            let d = &mut *(l as *mut D);
            if IsWindowVisible(h) == 0 || IsIconic(h) != 0 {
                return 1;
            }
            if GetWindowLongPtrW(h, GWL_EXSTYLE) as u32 & WS_EX_TRANSPARENT != 0 {
                return 1; // capas que dejan pasar los clics (monitores, grabadores)
            }
            let mut r: RECT = std::mem::zeroed();
            GetWindowRect(h, &mut r);
            let cubre = |t: &RECT| r.left <= t.left + 2 && r.top <= t.top + 2 && r.right >= t.right - 2 && r.bottom >= t.bottom - 2;
            if !d.p.iter().zip(&d.r).any(|(p, ya)| !ya && cubre(&p.trabajo)) {
                return 1;
            }
            let mut n = [0u16; 32];
            let k = GetClassNameW(h, n.as_mut_ptr(), 32) as usize;
            let clase = String::from_utf16_lossy(&n[..k]);
            if matches!(clase.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd") {
                return 1;
            }
            let mut oculta = 0u32;
            DwmGetWindowAttribute(h, DWMWA_CLOAKED as u32, &mut oculta as *mut _ as _, 4);
            if oculta != 0 {
                return 1;
            }
            for (i, p) in d.p.iter().enumerate() {
                if cubre(&p.trabajo) { d.r[i] = true }
            }
        }
        1
    }
    let mut d = D { p, r: vec![false; p.len()] };
    unsafe { EnumWindows(Some(una), &mut d as *mut _ as LPARAM) };
    d.r
}

/// ¿En ese punto está el escritorio a la vista (sin ventanas encima)?
pub fn es_escritorio(x: i32, y: i32) -> bool {
    unsafe {
        let raiz = GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT);
        let mut n = [0u16; 16];
        let k = GetClassNameW(raiz, n.as_mut_ptr(), 16) as usize;
        matches!(String::from_utf16_lossy(&n[..k]).as_str(), "Progman" | "WorkerW")
    }
}

/// Lo que se ve de verdad en una pantalla, en BGRA y de abajo hacia arriba.
/// CAPTUREBLT: sin él, Windows puede dejar fuera las ventanas por capas, como la del fondo.
pub fn capturar(r: &RECT) -> Vec<u8> {
    let (w, h) = (ancho(r), alto(r));
    let mut v = vec![0u8; (w * h * 4) as usize];
    unsafe {
        let dc = GetDC(null_mut());
        let mem = CreateCompatibleDC(dc);
        let b = CreateCompatibleBitmap(dc, w, h);
        let antes = SelectObject(mem, b);
        BitBlt(mem, 0, 0, w, h, dc, r.left, r.top, SRCCOPY | CAPTUREBLT);
        SelectObject(mem, antes);
        let mut cab = crate::dibujo::cabecera(w, h);
        GetDIBits(mem, b, 0, h as u32, v.as_mut_ptr() as _, &mut cab, DIB_RGB_COLORS);
        DeleteObject(b);
        DeleteDC(mem);
        ReleaseDC(null_mut(), dc);
    }
    v
}
