//! La ventana del juego en Linux (X11 o XWayland): una hija dentro de la de REX Consola, como en Windows.
//! Todo corre en el hilo del juego. Firmado: CAZU
use libloading::Library;
use std::ffi::{c_int, c_uint, c_ulong, c_void};
use std::sync::Mutex;

type P = *mut c_void;
struct X { lib: Library, d: usize, hija: c_ulong }
static ESTA: Mutex<Option<X>> = Mutex::new(None);

macro_rules! x { ($l:expr, $n:literal ( $($t:ty),* ) -> $r:ty; $($a:expr),*) => {
    $l.get::<unsafe extern "C" fn($($t),*) -> $r>(concat!($n, "\0").as_bytes()).map(|f| f($($a),*))
}}

/// La conexión con la pantalla: se abre una vez y dura lo que dure REX Consola.
pub fn pantalla() -> P {
    let mut g = ESTA.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() { unsafe {
        let Ok(lib) = Library::new("libX11.so.6") else { return std::ptr::null_mut() };
        let d = x!(lib, "XOpenDisplay" (P) -> P; std::ptr::null_mut()).unwrap_or(std::ptr::null_mut());
        if d.is_null() { return d }
        *g = Some(X { lib, d: d as usize, hija: 0 });
    } }
    g.as_ref().map_or(std::ptr::null_mut(), |x| x.d as P)
}
/// Con qué colores está hecha la ventana de afuera: la imagen tiene que usar los mismos.
pub fn visual(v: usize) -> c_int {
    let d = pantalla();
    let g = ESTA.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = g.as_ref() else { return 0 };
    // XWindowAttributes: x, y, ancho, alto, borde, profundidad (6 enteros) y el puntero al visual.
    let mut a = [0u64; 32];
    unsafe {
        if !matches!(x!(e.lib, "XGetWindowAttributes" (P, c_ulong, *mut u64) -> c_int; d, v as c_ulong, a.as_mut_ptr()), Ok(1..)) { return 0 }
        x!(e.lib, "XVisualIDFromVisual" (P) -> c_ulong; a[3] as P).unwrap_or(0) as c_int
    }
}
pub fn hija(v: usize) -> usize {
    let d = pantalla();
    let mut g = ESTA.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = g.as_mut() else { return 0 };
    unsafe {
        let h = x!(e.lib, "XCreateSimpleWindow" (P, c_ulong, c_int, c_int, c_uint, c_uint, c_uint, c_ulong, c_ulong) -> c_ulong; d, v as c_ulong, 0, 0, 16, 16, 0, 0, 0).unwrap_or(0);
        if h != 0 { let _ = x!(e.lib, "XMapWindow" (P, c_ulong) -> c_int; d, h); let _ = x!(e.lib, "XSync" (P, c_int) -> c_int; d, 0); }
        e.hija = h;
        h as usize
    }
}
pub fn soltar(h: usize) {
    let mut g = ESTA.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = g.as_mut().filter(|e| h != 0 && e.hija == h as c_ulong) else { return };
    unsafe { let _ = x!(e.lib, "XDestroyWindow" (P, c_ulong) -> c_int; e.d as P, e.hija); let _ = x!(e.lib, "XSync" (P, c_int) -> c_int; e.d as P, 0); }
    e.hija = 0;
}
pub fn acomodar(x: i32, y: i32, w: i32, h: i32) {
    let g = ESTA.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = g.as_ref().filter(|e| e.hija != 0) else { return };
    unsafe { let _ = x!(e.lib, "XMoveResizeWindow" (P, c_ulong, c_int, c_int, c_uint, c_uint) -> c_int; e.d as P, e.hija, x, y, w.max(1) as c_uint, h.max(1) as c_uint); let _ = x!(e.lib, "XFlush" (P) -> c_int; e.d as P); }
}
/// Le pide al escritorio poner la ventana de afuera en pantalla llena, o quitarla.
pub fn pantalla_llena(v: usize, si: bool) {
    let d = pantalla();
    let g = ESTA.lock().unwrap_or_else(|e| e.into_inner());
    let Some(e) = g.as_ref() else { return };
    unsafe {
        let atomo = |n: &std::ffi::CStr| x!(e.lib, "XInternAtom" (P, *const std::ffi::c_char, c_int) -> c_ulong; d, n.as_ptr(), 0).unwrap_or(0) as i64;
        // XClientMessageEvent: tipo 33, serie, enviado, pantalla, ventana, mensaje, formato y cinco datos.
        let mut m = [0i64; 24];
        m[..8].copy_from_slice(&[33, 0, 1, d as i64, v as i64, atomo(c"_NET_WM_STATE"), 32, si as i64]);
        (m[8], m[10]) = (atomo(c"_NET_WM_STATE_FULLSCREEN"), 1);
        let raiz = x!(e.lib, "XDefaultRootWindow" (P) -> c_ulong; d).unwrap_or(0);
        let _ = x!(e.lib, "XSendEvent" (P, c_ulong, c_int, i64, *mut i64) -> c_int; d, raiz, 0, 1 << 20 | 1 << 19, m.as_mut_ptr());
        let _ = x!(e.lib, "XFlush" (P) -> c_int; d);
    }
}
