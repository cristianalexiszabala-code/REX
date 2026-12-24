//! Foto de la ventana del juego. Se copia de la pantalla ya compuesta (rápido y vale para cualquier gráfica);
//! si sale negra, se le pide a la ventana que se dibuje ella misma.

use crate::{Fallo, Imagen, Rect, Ventana, negra};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PW_CLIENTONLY, PrintWindow};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn ventana_delante() -> Option<Ventana> {
    let v = ventana(unsafe { GetForegroundWindow() }.0 as isize)?;
    // El escritorio y la barra de tareas también cuentan como «ventana de delante».
    let mut c = [0u16; 64];
    let n = unsafe { GetClassNameW(HWND(v.id as _), &mut c) } as usize;
    let clase = String::from_utf16_lossy(&c[..n]);
    let propia = v.pid == unsafe { GetCurrentProcessId() };
    (!propia && !["Progman", "WorkerW", "Shell_TrayWnd"].contains(&clase.as_str())).then_some(v)
}

pub fn ventana(id: isize) -> Option<Ventana> {
    let h = HWND(id as _);
    unsafe {
        if id == 0 || !IsWindow(Some(h)).as_bool() || !IsWindowVisible(h).as_bool() || IsIconic(h).as_bool() {
            return None;
        }
        let (mut r, mut o, mut pid) = (RECT::default(), POINT::default(), 0u32);
        GetClientRect(h, &mut r).ok()?;
        ClientToScreen(h, &mut o).ok().ok()?;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let mut t = [0u16; 256];
        let n = GetWindowTextW(h, &mut t) as usize;
        let rect = Rect { x: o.x, y: o.y, w: r.right, h: r.bottom };
        (rect.w >= 64 && rect.h >= 64).then(|| Ventana { id, pid, titulo: String::from_utf16_lossy(&t[..n]), rect })
    }
}

/// Deja `z` dentro de `v`.
fn recortar(z: Rect, v: Rect) -> Rect {
    let (x, y) = (z.x.clamp(v.x, v.x + v.w), z.y.clamp(v.y, v.y + v.h));
    let (x2, y2) = ((z.x + z.w).clamp(v.x, v.x + v.w), (z.y + z.h).clamp(v.y, v.y + v.h));
    Rect { x, y, w: x2 - x, h: y2 - y }
}

pub fn capturar(id: isize, zona: Rect) -> Result<Imagen, Fallo> {
    let v = ventana(id).ok_or(Fallo::SinVentana)?;
    let z = recortar(zona, v.rect);
    if z.w < 16 || z.h < 16 {
        return Err(Fallo::SinVentana);
    }
    let i = foto(z.w, z.h, |mem| unsafe {
        let pantalla = GetDC(None);
        let r = BitBlt(mem, 0, 0, z.w, z.h, Some(pantalla), z.x, z.y, SRCCOPY).is_ok();
        ReleaseDC(None, pantalla);
        r
    });
    if let Some(i) = i.filter(|i| !negra(i)) {
        return Ok(i);
    }
    let i = foto(v.rect.w, v.rect.h, |mem| unsafe {
        PrintWindow(HWND(id as _), mem, PRINT_WINDOW_FLAGS(PW_CLIENTONLY.0 | PW_RENDERFULLCONTENT)).as_bool()
    });
    let Some(i) = i else { return Err(Fallo::Negra) };
    let (x0, y0) = (z.x - v.rect.x, z.y - v.rect.y);
    let mut px = Vec::with_capacity((z.w * z.h * 4) as usize);
    for y in y0..y0 + z.h {
        let a = ((y * i.w + x0) * 4) as usize;
        px.extend_from_slice(&i.px[a..a + (z.w * 4) as usize]);
    }
    let i = Imagen { w: z.w, h: z.h, px };
    if negra(&i) { Err(Fallo::Negra) } else { Ok(i) }
}

/// Crea un lienzo, deja que `dibujar` lo llene y lo devuelve en BGRA.
fn foto(w: i32, h: i32, dibujar: impl FnOnce(HDC) -> bool) -> Option<Imagen> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h, // negativo: de arriba a abajo
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        let mem = CreateCompatibleDC(None);
        let mut bits = std::ptr::null_mut();
        let Ok(bmp) = CreateDIBSection(Some(mem), &info, DIB_RGB_COLORS, &mut bits, None, 0) else {
            let _ = DeleteDC(mem);
            return None;
        };
        let viejo = SelectObject(mem, bmp.into());
        let bien = dibujar(mem) && !bits.is_null();
        let _ = GdiFlush();
        let i = bien.then(|| {
            let mut px = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).to_vec();
            // GDI deja la transparencia en 0; el lector la quiere opaca.
            px.chunks_exact_mut(4).for_each(|p| p[3] = 255);
            Imagen { w, h, px }
        });
        SelectObject(mem, viejo);
        let _ = DeleteObject(bmp.into());
        let _ = DeleteDC(mem);
        i
    }
}
