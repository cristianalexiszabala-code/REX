//! Marcar con el ratón el trozo de pantalla que se lee. Oscurece el juego y espera un rectángulo.

use crate::Rect;
use std::cell::RefCell;
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture, SetFocus, VK_ESCAPE};
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::w;

#[derive(Default)]
struct Marca {
    desde: Option<(i32, i32)>,
    hasta: (i32, i32),
    hecho: Option<Rect>,
    letrero: Vec<u16>,
}

thread_local!(static MARCA: RefCell<Marca> = RefCell::new(Marca::default()));

fn cuadro(a: (i32, i32), b: (i32, i32)) -> Rect {
    Rect { x: a.0.min(b.0), y: a.1.min(b.1), w: (a.0 - b.0).abs(), h: (a.1 - b.1).abs() }
}

pub fn elegir(dentro: Rect, letrero: &str) -> Option<Rect> {
    let letrero = letrero.encode_utf16().collect();
    // Hilo propio: la ventana vive y muere en él, sin mezclarse con los mensajes de quien llama.
    std::thread::spawn(move || unsafe {
        MARCA.with(|m| m.borrow_mut().letrero = letrero);
        let inst: HINSTANCE = GetModuleHandleW(None).map(|m| m.into()).unwrap_or_default();
        let clase = w!("REXZona");
        let cruz = LoadCursorW(None, IDC_CROSS).unwrap_or_default();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(proc_), hInstance: inst, lpszClassName: clase, hCursor: cruz, ..Default::default() });
        let juego = GetForegroundWindow();
        let h = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW, clase, w!("REX: elegir zona"), WS_POPUP,
            dentro.x, dentro.y, dentro.w, dentro.h, None, None, Some(inst), None,
        ).ok()?;
        let _ = SetLayeredWindowAttributes(h, COLORREF(0), 150, LWA_ALPHA);
        let _ = ShowWindow(h, SW_SHOW);
        let _ = SetForegroundWindow(h);
        let _ = SetFocus(Some(h));
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).0 > 0 {
            DispatchMessageW(&m);
        }
        let _ = SetForegroundWindow(juego);
        // Un par de cuadros para que el juego vuelva a verse sin la capa oscura antes de capturar.
        std::thread::sleep(std::time::Duration::from_millis(120));
        let z = MARCA.with(|m| m.borrow().hecho)?;
        Some(Rect { x: z.x + dentro.x, y: z.y + dentro.y, ..z })
    })
    .join()
    .ok()
    .flatten()
}

unsafe fn pintar(h: HWND) {
    unsafe {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(h, &mut ps);
        let mut rc = RECT::default();
        let _ = GetClientRect(h, &mut rc);
        let mem = CreateCompatibleDC(Some(dc));
        let bmp = CreateCompatibleBitmap(dc, rc.right, rc.bottom);
        let viejo = SelectObject(mem, bmp.into());
        let fondo = CreateSolidBrush(COLORREF(0x0012_070A));
        FillRect(mem, &rc, fondo);
        let _ = DeleteObject(fondo.into());
        MARCA.with(|m| {
            let mut m = m.borrow_mut();
            if let Some(a) = m.desde {
                let z = cuadro(a, m.hasta);
                let (dentro, borde) = (CreateSolidBrush(COLORREF(0x00B0_5A70)), CreateSolidBrush(COLORREF(0x00FE_EEF3)));
                let r = RECT { left: z.x, top: z.y, right: z.x + z.w, bottom: z.y + z.h };
                FillRect(mem, &r, dentro);
                for g in 0..3 {
                    FrameRect(mem, &RECT { left: r.left + g, top: r.top + g, right: r.right - g, bottom: r.bottom - g }, borde);
                }
                let _ = DeleteObject(dentro.into());
                let _ = DeleteObject(borde.into());
            }
            let px = (rc.bottom / 32).clamp(16, 40);
            let f = CreateFontW(-px, 0, 0, 0, 700, 0, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY, 0, w!("Segoe UI"));
            let vieja = SelectObject(mem, f.into());
            SetBkMode(mem, TRANSPARENT);
            SetTextColor(mem, COLORREF(0x00FF_FFFF));
            let mut r = RECT { left: px, top: px, right: rc.right - px, bottom: rc.bottom };
            DrawTextW(mem, &mut m.letrero, &mut r, DT_CENTER | DT_WORDBREAK | DT_NOPREFIX);
            SelectObject(mem, vieja);
            let _ = DeleteObject(f.into());
        });
        let _ = BitBlt(dc, 0, 0, rc.right, rc.bottom, Some(mem), 0, 0, SRCCOPY);
        SelectObject(mem, viejo);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        let _ = EndPaint(h, &ps);
    }
}

unsafe extern "system" fn proc_(h: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let sitio = || ((lp.0 & 0xffff) as i16 as i32, ((lp.0 >> 16) & 0xffff) as i16 as i32);
    unsafe {
        match msg {
            WM_PAINT => pintar(h),
            WM_ERASEBKGND => return LRESULT(1),
            WM_LBUTTONDOWN => {
                SetCapture(h);
                MARCA.with(|m| {
                    let mut m = m.borrow_mut();
                    m.desde = Some(sitio());
                    m.hasta = sitio();
                });
            }
            WM_MOUSEMOVE => {
                let marcando = MARCA.with(|m| {
                    let mut m = m.borrow_mut();
                    m.hasta = sitio();
                    m.desde.is_some()
                });
                if marcando {
                    let _ = InvalidateRect(Some(h), None, false);
                }
            }
            WM_LBUTTONUP => {
                let hubo = MARCA.with(|m| {
                    let mut m = m.borrow_mut();
                    m.hecho = m.desde.map(|a| cuadro(a, sitio()));
                    m.hecho.is_some()
                });
                let _ = ReleaseCapture();
                if hubo {
                    let _ = DestroyWindow(h);
                }
            }
            WM_KEYDOWN if wp.0 == VK_ESCAPE.0 as usize => {
                let _ = DestroyWindow(h);
            }
            WM_RBUTTONDOWN => {
                let _ = DestroyWindow(h);
            }
            // Si se cambia de ventana con Alt+Tab, se cancela: nunca queda una capa oscura olvidada.
            WM_ACTIVATE if (wp.0 & 0xffff) == 0 => {
                let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(h, msg, wp, lp),
        }
    }
    LRESULT(0)
}
