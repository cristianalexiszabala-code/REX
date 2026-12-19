//! Mini panel encima del juego, dibujado a mano con Win32/GDI (sin WebView).
//! Ventana por capas, siempre encima, que deja pasar el ratón y nunca toma el foco.
//! Solo se repinta cuando cambia el texto (≈1 vez por segundo). Coste: un hilo y unos KB.
//! No se ve sobre juegos en «pantalla completa exclusiva»; sí en «ventana sin bordes».

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// Fila + columna: s/c/i (arriba, centro, abajo) + i/c/d (izquierda, centro, derecha).
    /// En el centro de un lado («ci», «cd») va en columna.
    pub pos: String,
    /// 0,8 = pequeño · 1 = normal · 1,3 = grande.
    pub escala: f32,
    /// 30–100 %.
    pub opacidad: u8,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Trozo {
    pub etiqueta: String,
    pub valor: String,
    pub alto: bool,
}

#[derive(Default)]
struct Datos {
    cfg: Option<Config>,
    trozos: Vec<Trozo>,
}

static HWND_MINI: AtomicIsize = AtomicIsize::new(0);
static DATOS: OnceLock<Mutex<Datos>> = OnceLock::new();
const WM_REX: u32 = WM_APP + 7;

fn datos() -> &'static Mutex<Datos> {
    DATOS.get_or_init(Default::default)
}

fn avisar() {
    let h = HWND_MINI.load(Ordering::Acquire);
    if h != 0 {
        unsafe {
            let _ = PostMessageW(Some(HWND(h as _)), WM_REX, WPARAM(0), LPARAM(0));
        }
    }
}

/// Muestra el panel (o lo cambia de sitio/tamaño). Crea el hilo la primera vez.
pub fn mostrar(cfg: Config) {
    if let Ok(mut d) = datos().lock() {
        if d.cfg.as_ref() == Some(&cfg) {
            return;
        }
        d.cfg = Some(cfg);
    }
    if HWND_MINI.load(Ordering::Acquire) == 0 {
        static HILO: OnceLock<()> = OnceLock::new();
        HILO.get_or_init(|| {
            std::thread::Builder::new()
                .name("rex-mini".into())
                .spawn(hilo)
                .ok();
        });
    } else {
        avisar();
    }
}

pub fn ocultar() {
    if let Ok(mut d) = datos().lock() {
        if d.cfg.take().is_none() {
            return;
        }
        d.trozos.clear();
    }
    avisar();
}

/// Cambia lo que se lee. No hace nada si es igual a lo que ya se ve.
pub fn poner(trozos: Vec<Trozo>) {
    if let Ok(mut d) = datos().lock() {
        if d.cfg.is_none() || d.trozos == trozos {
            return;
        }
        d.trozos = trozos;
    }
    avisar();
}

// ───────────── hilo de la ventana ─────────────

struct Vista {
    fuente: HFONT,
    px: i32,
    ancho: i32,
    alto: i32,
    cfg: Option<Config>,
}

thread_local! {
    static VISTA: std::cell::RefCell<Vista> = std::cell::RefCell::new(Vista { fuente: HFONT::default(), px: 0, ancho: 0, alto: 0, cfg: None });
}

fn hilo() {
    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(None).map(|m| m.into()).unwrap_or_default();
        let clase = w!("REXMiniMonitor");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(proc_),
            hInstance: inst,
            lpszClassName: clase,
            ..Default::default()
        };
        RegisterClassW(&wc);
        let ex =
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let Ok(h) = CreateWindowExW(
            ex,
            clase,
            w!("REX monitor"),
            WS_POPUP,
            0,
            0,
            10,
            10,
            None,
            None,
            Some(inst),
            None,
        ) else {
            return;
        };
        HWND_MINI.store(h.0 as isize, Ordering::Release);
        let _ = PostMessageW(Some(h), WM_REX, WPARAM(0), LPARAM(0));
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() {
            DispatchMessageW(&m);
        }
    }
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().collect()
}

unsafe fn medir(dc: HDC, s: &str) -> SIZE {
    let mut t = SIZE::default();
    // Los dígitos se miden como «0» para que el panel no baile cuando cambian los números.
    let v: Vec<u16> = s
        .chars()
        .map(|c| if c.is_ascii_digit() { '0' } else { c })
        .collect::<String>()
        .encode_utf16()
        .collect();
    let _ = unsafe { GetTextExtentPoint32W(dc, &v, &mut t) };
    t
}

/// Coloca cada trozo: (x etiqueta, x valor, y). Devuelve también el tamaño total.
unsafe fn maquetar(
    dc: HDC,
    trozos: &[Trozo],
    columna: bool,
    px: i32,
) -> (Vec<(i32, i32, i32)>, i32, i32) {
    let (pad, hueco, entre) = (px * 3 / 4, px, px / 4);
    let mut sitios = Vec::with_capacity(trozos.len());
    let (mut x, mut y, mut ancho, mut fila) = (pad, pad, 0, 0);
    for t in trozos {
        let e = unsafe { medir(dc, &t.etiqueta) };
        let v = unsafe { medir(dc, &t.valor) };
        let xv = x + if e.cx > 0 { e.cx + entre } else { 0 };
        sitios.push((x, xv, y));
        let fin = xv + v.cx;
        fila = fila.max(e.cy.max(v.cy));
        ancho = ancho.max(fin);
        if columna {
            y += fila + entre;
        } else {
            x = fin + hueco;
        }
    }
    let alto = if columna {
        y - entre + pad
    } else {
        y + fila + pad
    };
    (sitios, ancho + pad, alto.max(pad * 2))
}

unsafe fn actualizar(h: HWND) {
    let (cfg, trozos) = match datos().lock() {
        Ok(d) => (d.cfg.clone(), d.trozos.clone()),
        Err(_) => return,
    };
    let Some(cfg) = cfg.filter(|_| !trozos.is_empty()) else {
        let _ = unsafe { ShowWindow(h, SW_HIDE) };
        VISTA.with(|v| v.borrow_mut().cfg = None);
        return;
    };
    let dpi = unsafe { GetDpiForWindow(h) }.max(96) as f32;
    let px = (13.0 * cfg.escala.clamp(0.6, 2.0) * dpi / 96.0).round() as i32;
    VISTA.with(|v| {
        let mut v = v.borrow_mut();
        if v.cfg.as_ref() != Some(&cfg) {
            v.ancho = 0; // la configuración cambió: se vuelve a medir desde cero
            v.alto = 0;
        }
        if v.px != px {
            unsafe {
                if !v.fuente.is_invalid() {
                    let _ = DeleteObject(v.fuente.into());
                }
                v.fuente = CreateFontW(
                    -px,
                    0,
                    0,
                    0,
                    600,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,
                    CLEARTYPE_QUALITY,
                    0,
                    w!("Segoe UI"),
                );
            }
            v.px = px;
        }
        let columna = cfg.pos.starts_with('c') && !cfg.pos.ends_with('c');
        unsafe {
            let dc = GetDC(Some(h));
            let viejo = SelectObject(dc, v.fuente.into());
            let (_, an, al) = maquetar(dc, &trozos, columna, px);
            SelectObject(dc, viejo);
            ReleaseDC(Some(h), dc);
            // Solo crece mientras dura la partida: así no tiembla cuando cambian los dígitos.
            let cambio = an > v.ancho || al > v.alto || v.cfg.is_none();
            v.ancho = v.ancho.max(an);
            v.alto = v.alto.max(al);
            // Monitor donde está el juego (la ventana de delante).
            let mon = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTOPRIMARY);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let _ = GetMonitorInfoW(mon, &mut mi);
            let r = mi.rcMonitor;
            let m = px;
            let b = cfg.pos.as_bytes();
            let x = match b.get(1) {
                Some(b'd') => r.right - v.ancho - m,
                Some(b'c') => (r.left + r.right - v.ancho) / 2,
                _ => r.left + m,
            };
            let y = match b.first() {
                Some(b'i') => r.bottom - v.alto - m,
                Some(b'c') => (r.top + r.bottom - v.alto) / 2,
                _ => r.top + m,
            };
            let _ = SetWindowPos(
                h,
                Some(HWND_TOPMOST),
                x,
                y,
                v.ancho,
                v.alto,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
            if cambio {
                let rgn = CreateRoundRectRgn(0, 0, v.ancho + 1, v.alto + 1, px, px);
                SetWindowRgn(h, Some(rgn), true);
                let a = (cfg.opacidad.clamp(30, 100) as u32 * 255 / 100) as u8;
                let _ = SetLayeredWindowAttributes(h, COLORREF(0), a, LWA_ALPHA);
            }
            let _ = InvalidateRect(Some(h), None, false);
        }
        v.cfg = Some(cfg);
    });
}

const FONDO: COLORREF = COLORREF(0x0012_070A); // 0x00BBGGRR
const ETIQUETA: COLORREF = COLORREF(0x00FF_9CB9);
const VALOR: COLORREF = COLORREF(0x00FE_EEF3);
const ALTO: COLORREF = COLORREF(0x009A_8AFF);

unsafe fn pintar(h: HWND) {
    let trozos = datos().lock().map(|d| d.trozos.clone()).unwrap_or_default();
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(h, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(h, &mut rc);
        // Doble búfer: se dibuja aparte y se copia de una vez (sin parpadeo).
        let mem = CreateCompatibleDC(Some(dc));
        let bmp = CreateCompatibleBitmap(dc, rc.right, rc.bottom);
        let viejo_bmp = SelectObject(mem, bmp.into());
        let pincel = CreateSolidBrush(FONDO);
        FillRect(mem, &rc, pincel);
        let _ = DeleteObject(pincel.into());
        VISTA.with(|v| {
            let v = v.borrow();
            let viejo = SelectObject(mem, v.fuente.into());
            SetBkMode(mem, TRANSPARENT);
            let columna = v
                .cfg
                .as_ref()
                .is_some_and(|c| c.pos.starts_with('c') && !c.pos.ends_with('c'));
            let (sitios, _, _) = maquetar(mem, &trozos, columna, v.px);
            for (t, (xe, xv, y)) in trozos.iter().zip(sitios) {
                SetTextColor(mem, ETIQUETA);
                let _ = TextOutW(mem, xe, y, &wide(&t.etiqueta));
                SetTextColor(mem, if t.alto { ALTO } else { VALOR });
                let _ = TextOutW(mem, xv, y, &wide(&t.valor));
            }
            SelectObject(mem, viejo);
        });
        let _ = BitBlt(dc, 0, 0, rc.right, rc.bottom, Some(mem), 0, 0, SRCCOPY);
        SelectObject(mem, viejo_bmp);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        let _ = EndPaint(h, &ps);
    }
}

unsafe extern "system" fn proc_(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_REX => {
            unsafe { actualizar(h) };
            LRESULT(0)
        }
        WM_PAINT => {
            unsafe { pintar(h) };
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        _ => unsafe { DefWindowProcW(h, msg, wp, lp) },
    }
}
