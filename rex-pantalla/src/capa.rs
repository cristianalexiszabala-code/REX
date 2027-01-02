//! Carteles con la traducción encima del juego, dibujados con GDI (sin WebView: unos KB).
//! Una sola ventana del tamaño del juego, recortada a la forma de los carteles.

use crate::{Cartel, Rect};
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{PCWSTR, w};

/// Un cartel ya medido, relativo a la ventana.
struct Puesto {
    caja: RECT,
    letra: i32,
    texto: Vec<u16>,
    centrado: bool,
}

#[derive(Clone)]
enum Pedido {
    Carteles(Rect, Vec<Cartel>),
    Subtitulo(Rect, String, bool),
}

/// Una ventana con su hilo. Hay dos, para que los subtítulos y los carteles no se quiten entre sí.
struct Capa {
    clase: PCWSTR,
    ventana: AtomicIsize,
    pedido: Mutex<Option<Pedido>>,
    hilo: OnceLock<()>,
}
// «clase» es un texto fijo del programa.
unsafe impl Sync for Capa {}

impl Capa {
    const fn nueva(clase: PCWSTR) -> Self {
        Capa { clase, ventana: AtomicIsize::new(0), pedido: Mutex::new(None), hilo: OnceLock::new() }
    }

    fn pedido(&self) -> std::sync::MutexGuard<'_, Option<Pedido>> {
        self.pedido.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Crea la ventana la primera vez (escondida) y espera a que exista.
    fn arrancar(&'static self) {
        self.hilo.get_or_init(|| {
            let (tx, rx) = std::sync::mpsc::channel();
            let _ = std::thread::Builder::new().name("rex-carteles".into()).spawn(move || hilo(self, tx));
            let _ = rx.recv();
        });
    }

    fn avisar(&self) {
        let h = self.ventana.load(Ordering::Acquire);
        if h != 0 {
            let _ = unsafe { PostMessageW(Some(HWND(h as _)), WM_REX, WPARAM(0), LPARAM(0)) };
        }
    }

    fn poner(&'static self, p: Option<Pedido>) {
        self.arrancar();
        *self.pedido() = p;
        self.avisar();
    }

    fn quitar(&self) {
        if self.pedido().take().is_some() {
            self.avisar();
        }
    }
}

static CARTELES: Capa = Capa::nueva(w!("REXCarteles"));
static SUBTITULOS: Capa = Capa::nueva(w!("REXSubtitulos"));
static ESCONDE: AtomicBool = AtomicBool::new(false);
const WM_REX: u32 = WM_APP + 9;

// Cada ventana vive en su hilo: cada una tiene los suyos.
thread_local!(static PUESTOS: std::cell::RefCell<Vec<Puesto>> = const { std::cell::RefCell::new(vec![]) });

pub fn mostrar(dentro: Rect, carteles: Vec<Cartel>) {
    CARTELES.poner((!carteles.is_empty()).then_some(Pedido::Carteles(dentro, carteles)));
}

pub fn ocultar() {
    CARTELES.quitar();
}

pub fn viendo() -> bool {
    CARTELES.pedido().is_some()
}

pub fn subtitular(dentro: Rect, texto: &str, arriba: bool) {
    SUBTITULOS.poner((!texto.trim().is_empty()).then(|| Pedido::Subtitulo(dentro, texto.trim().into(), arriba)));
}

pub fn quitar_subtitulo() {
    SUBTITULOS.quitar();
}

pub fn se_esconde_de_capturas() -> bool {
    CARTELES.arrancar();
    ESCONDE.load(Ordering::Acquire)
}

/// Número de compilación de Windows (19041 = Windows 10 2004).
fn compilacion() -> u32 {
    let (mut b, mut n) = ([0u16; 16], 32u32);
    let r = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion"),
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            None,
            Some(b.as_mut_ptr() as _),
            Some(&mut n),
        )
    };
    if r.is_err() {
        return 0;
    }
    String::from_utf16_lossy(&b).trim_end_matches('\0').parse().unwrap_or(0)
}

fn hilo(capa: &Capa, listo: std::sync::mpsc::Sender<()>) {
    unsafe {
        let inst: HINSTANCE = GetModuleHandleW(None).map(|m| m.into()).unwrap_or_default();
        let clase = capa.clase;
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc_), hInstance: inst, lpszClassName: clase, ..Default::default() });
        let ex = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
        let Ok(h) = CreateWindowExW(ex, clase, w!("REX traducción"), WS_POPUP, 0, 0, 10, 10, None, None, Some(inst), None) else {
            return;
        };
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 255, LWA_ALPHA);
        // Antes de la 2004, «no salir en las capturas» dejaba un cuadro negro: ahí no se pide.
        if compilacion() >= 19041 {
            ESCONDE.store(SetWindowDisplayAffinity(h, WDA_EXCLUDEFROMCAPTURE).is_ok(), Ordering::Release);
        }
        capa.ventana.store(h.0 as isize, Ordering::Release);
        let _ = listo.send(());
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            DispatchMessageW(&m);
        }
    }
}

unsafe fn fuente(px: i32) -> HFONT {
    unsafe {
        CreateFontW(-px, 0, 0, 0, 600, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI"))
    }
}

const FORMATO: DRAW_TEXT_FORMAT = DRAW_TEXT_FORMAT(DT_WORDBREAK.0 | DT_NOPREFIX.0 | DT_EDITCONTROL.0);

/// Busca la letra más grande con la que cabe la traducción y el sitio de la caja, sin salirse del juego.
unsafe fn colocar(dc: HDC, c: &Cartel, dentro: Rect) -> Puesto {
    let mut texto: Vec<u16> = c.texto.encode_utf16().collect();
    let minima = (dentro.h / 60).clamp(12, 22);
    let mut letra = (c.letra * 9 / 10).clamp(minima, 72);
    let margen = |l: i32| (l / 3).max(4);
    loop {
        let m = margen(letra);
        let ancho = c.rect.w.max(letra * 4).min(dentro.w - m * 2).max(1);
        let mut r = RECT { left: 0, top: 0, right: ancho, bottom: 0 };
        unsafe {
            let f = fuente(letra);
            let viejo = SelectObject(dc, f.into());
            DrawTextW(dc, &mut texto, &mut r, FORMATO | DT_CALCRECT);
            SelectObject(dc, viejo);
            let _ = DeleteObject(f.into());
        }
        // Una traducción larga pasa a dos renglones antes de achicar la letra.
        let cabe = r.bottom <= c.rect.h.max(letra * 5 / 2) * 5 / 4 && r.right <= ancho;
        if cabe || letra <= minima {
            // Tapa el original completo aunque la traducción sea más corta.
            let (w, h) = (r.right.max(c.rect.w) + m * 2, r.bottom.max(c.rect.h) + m * 2);
            let x = (c.rect.x - dentro.x - m).clamp(0, (dentro.w - w).max(0));
            let y = (c.rect.y - dentro.y - m).clamp(0, (dentro.h - h).max(0));
            return Puesto { caja: RECT { left: x, top: y, right: x + w, bottom: y + h }, letra, texto, centrado: false };
        }
        letra = (letra * 9 / 10).max(minima);
    }
}

/// Un subtítulo de hasta 3 renglones, abajo (o arriba) y al centro.
unsafe fn colocar_subtitulo(dc: HDC, texto: &str, arriba: bool, dentro: Rect) -> Puesto {
    let mut texto: Vec<u16> = texto.encode_utf16().collect();
    let mut letra = (dentro.h / 22).clamp(16, 64);
    let minima = (dentro.h / 45).clamp(12, 30);
    loop {
        let m = (letra / 3).max(4);
        let mut r = RECT { left: 0, top: 0, right: (dentro.w * 4 / 5 - m * 2).max(1), bottom: 0 };
        unsafe {
            let f = fuente(letra);
            let viejo = SelectObject(dc, f.into());
            DrawTextW(dc, &mut texto, &mut r, FORMATO | DT_CALCRECT);
            SelectObject(dc, viejo);
            let _ = DeleteObject(f.into());
        }
        if r.bottom <= letra * 9 / 2 || letra <= minima {
            let (w, h) = ((r.right + m * 2).min(dentro.w), (r.bottom + m * 2).min(dentro.h));
            let (x, borde) = ((dentro.w - w) / 2, dentro.h / 25);
            let y = if arriba { borde } else { dentro.h - h - borde }.clamp(0, dentro.h - h);
            return Puesto { caja: RECT { left: x, top: y, right: x + w, bottom: y + h }, letra, texto, centrado: true };
        }
        letra = (letra * 9 / 10).max(minima);
    }
}

unsafe fn actualizar(h: HWND) {
    let capa = if CARTELES.ventana.load(Ordering::Acquire) == h.0 as isize { &CARTELES } else { &SUBTITULOS };
    let Some(pedido) = capa.pedido().clone() else {
        PUESTOS.with(|p| p.borrow_mut().clear());
        let _ = unsafe { ShowWindow(h, SW_HIDE) };
        return;
    };
    unsafe {
        let dc = GetDC(Some(h));
        let (dentro, puestos) = match &pedido {
            Pedido::Carteles(d, l) => (*d, l.iter().map(|c| colocar(dc, c, *d)).collect::<Vec<_>>()),
            Pedido::Subtitulo(d, t, arriba) => (*d, vec![colocar_subtitulo(dc, t, *arriba, *d)]),
        };
        ReleaseDC(Some(h), dc);
        let forma = CreateRectRgn(0, 0, 0, 0);
        for p in &puestos {
            let (c, r) = (p.caja, p.letra / 2);
            let uno = CreateRoundRectRgn(c.left, c.top, c.right + 1, c.bottom + 1, r, r);
            CombineRgn(Some(forma), Some(forma), Some(uno), RGN_OR);
            let _ = DeleteObject(uno.into());
        }
        PUESTOS.with(|p| *p.borrow_mut() = puestos);
        // Desde aquí la forma es de Windows: no se borra.
        SetWindowRgn(h, Some(forma), false);
        let _ = SetWindowPos(h, Some(HWND_TOPMOST), dentro.x, dentro.y, dentro.w, dentro.h, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        let _ = InvalidateRect(Some(h), None, false);
        let _ = UpdateWindow(h);
    }
}

unsafe fn pintar(h: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(h, &mut ps);
        SetBkMode(dc, TRANSPARENT);
        SetTextColor(dc, COLORREF(0x00FE_EEF3)); // 0x00BBGGRR, los mismos colores del mini monitor
        let fondo = CreateSolidBrush(COLORREF(0x0012_070A));
        PUESTOS.with(|p| {
            for c in p.borrow_mut().iter_mut() {
                FillRect(dc, &c.caja, fondo);
                let m = (c.letra / 3).max(4);
                let mut r = RECT { left: c.caja.left + m, top: c.caja.top + m, right: c.caja.right - m, bottom: c.caja.bottom - m };
                let f = fuente(c.letra);
                let viejo = SelectObject(dc, f.into());
                DrawTextW(dc, &mut c.texto, &mut r, if c.centrado { FORMATO | DT_CENTER } else { FORMATO });
                SelectObject(dc, viejo);
                let _ = DeleteObject(f.into());
            }
        });
        let _ = DeleteObject(fondo.into());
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
