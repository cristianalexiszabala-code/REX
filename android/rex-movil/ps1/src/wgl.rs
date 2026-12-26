//! EGL para Windows: las mismas funciones que `grafica` ya usa en Android y Linux, hechas con WGL (opengl32.dll).
//! La imagen va en una ventana hija dentro de la de REX Consola: así se centra con su forma y el ratón y el teclado
//! siguen siendo de la de afuera. Todo corre en el hilo del juego. Firmado: CAZU
use std::ffi::{c_char, c_int, c_uint, c_void, CStr};
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering::SeqCst};

type P = *mut c_void;
type H = isize;
const NADA: P = std::ptr::null_mut();

#[repr(C)]
struct Clase { tam: u32, estilo: u32, proc: unsafe extern "system" fn(H, u32, usize, isize) -> isize, extra: [i32; 2], modulo: H, icono: H, cursor: H, fondo: H, menu: *const u16, nombre: *const u16, chico: H }
/// PIXELFORMATDESCRIPTOR
#[repr(C)]
#[derive(Default)]
struct Forma { tam: u16, version: u16, llaves: u32, tipo: u8, color: u8, _a: [u8; 6], alfa: u8, _b: u8, acum: [u8; 5], fondo: u8, plantilla: u8, aux: u8, capa: u8, _c: u8, _d: [u32; 3] }

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(c: *const Clase) -> u16;
    fn CreateWindowExW(ex: u32, clase: *const u16, titulo: *const u16, estilo: u32, x: i32, y: i32, w: i32, h: i32, padre: H, menu: H, modulo: H, dato: P) -> H;
    fn DestroyWindow(v: H) -> i32;
    fn DefWindowProcW(v: H, m: u32, a: usize, b: isize) -> isize;
    fn GetDC(v: H) -> H;
    fn ReleaseDC(v: H, d: H) -> i32;
    fn GetClientRect(v: H, r: *mut [i32; 4]) -> i32;
    fn MoveWindow(v: H, x: i32, y: i32, w: i32, h: i32, pinta: i32) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn ChoosePixelFormat(d: H, f: *const Forma) -> i32;
    fn SetPixelFormat(d: H, n: i32, f: *const Forma) -> i32;
    fn SwapBuffers(d: H) -> i32;
    fn GetStockObject(n: i32) -> H;
}
#[link(name = "kernel32")]
extern "system" { fn GetModuleHandleW(n: *const u16) -> H; }
#[link(name = "opengl32")]
extern "system" {
    fn wglCreateContext(d: H) -> H;
    fn wglDeleteContext(c: H) -> i32;
    fn wglMakeCurrent(d: H, c: H) -> i32;
    fn wglGetProcAddress(n: *const c_char) -> P;
}

/// Una «superficie»: ventana y su lienzo.
struct Sup { v: H, d: H }
static HIJA: AtomicIsize = AtomicIsize::new(0);
static ESPERA: AtomicUsize = AtomicUsize::new(0);

fn ancho(t: &str) -> Vec<u16> { t.encode_utf16().chain([0]).collect() }
unsafe fn sup(padre: H) -> Option<Sup> { unsafe {
    let nombre = ancho("RexJuego");
    let modulo = GetModuleHandleW(std::ptr::null());
    static YA: std::sync::Once = std::sync::Once::new();
    // CS_OWNDC: el lienzo es siempre el mismo. Fondo negro (4).
    YA.call_once(|| { RegisterClassExW(&Clase { tam: std::mem::size_of::<Clase>() as u32, estilo: 0x20, proc: DefWindowProcW, extra: [0; 2], modulo, icono: 0, cursor: 0, fondo: GetStockObject(4), menu: std::ptr::null(), nombre: nombre.as_ptr(), chico: 0 }); });
    // Hija, visible y desactivada (lo que se toque le llega a la de afuera), o suelta y escondida.
    let (estilo, mut r) = (if padre != 0 { 0x4000_0000 | 0x1000_0000 | 0x0800_0000 } else { 0x8000_0000 }, [0, 0, 16, 16]);
    if padre != 0 { GetClientRect(padre, &mut r); }
    let v = CreateWindowExW(0, nombre.as_ptr(), nombre.as_ptr(), estilo, 0, 0, r[2].max(1), r[3].max(1), padre, 0, modulo, NADA);
    if v == 0 { return None }
    let d = GetDC(v);
    // Ventana, OpenGL y dos imágenes; el fondo y la plantilla los pone cada núcleo en la suya.
    let f = Forma { tam: std::mem::size_of::<Forma>() as u16, version: 1, llaves: 4 | 0x20 | 1, color: 24, alfa: 8, ..Default::default() };
    if d == 0 || SetPixelFormat(d, ChoosePixelFormat(d, &f), &f) == 0 { DestroyWindow(v); return None }
    Some(Sup { v, d })
} }
fn caja(s: Option<Sup>) -> P { s.map_or(NADA, |s| Box::into_raw(Box::new(s)) as P) }

/// Dónde va la imagen dentro de la ventana de afuera.
pub fn acomodar(x: i32, y: i32, w: i32, h: i32) { let v = HIJA.load(SeqCst); if v != 0 { unsafe { MoveWindow(v, x, y, w.max(1), h.max(1), 0); } } }

unsafe fn ext<T>(n: &CStr) -> Option<T> { unsafe {
    let f = wglGetProcAddress(n.as_ptr());
    // Hay controladores que contestan 1, 2, 3 o -1 en vez de nada.
    (!matches!(f as isize, -1..=3)).then(|| std::mem::transmute_copy(&f))
} }

unsafe extern "C" fn uno(_: P) -> P { 1 as P }
unsafe extern "C" fn iniciar(_: P, _: *mut c_int, _: *mut c_int) -> c_uint { 1 }
unsafe extern "C" fn api(_: c_uint) -> c_uint { 1 }
unsafe extern "C" fn elegir(_: P, _: *const c_int, c: *mut P, _: c_int, n: *mut c_int) -> c_uint { unsafe { *c = 1 as P; *n = 1; 1 } }
/// Los datos llegan como en EGL: [mayor, a, menor, b, …].
unsafe extern "C" fn contexto(_: P, _: P, _: P, at: *const c_int) -> P { unsafe {
    type Crear = unsafe extern "system" fn(H, H, *const c_int) -> H;
    let Some(s) = sup(0) else { return NADA };
    let (a, b) = (*at.add(1), *at.add(3));
    let viejo = wglCreateContext(s.d);
    wglMakeCurrent(s.d, viejo);
    let mut c = 0;
    if let Some(crear) = ext::<Crear>(c"wglCreateContextAttribsARB") {
        // Primero el que también entiende lo viejo (es el que piden los núcleos); si no lo hay, el estricto.
        for perfil in [2, 1] { if c == 0 { c = crear(s.d, 0, [0x2091, a, 0x2092, b, 0x9126, perfil, 0].as_ptr()) } }
    }
    wglMakeCurrent(0, 0);
    if c != 0 { wglDeleteContext(viejo); }
    ReleaseDC(s.v, s.d);
    DestroyWindow(s.v);
    c as P
} }
unsafe extern "C" fn fuera(_: P, _: P, _: *const c_int) -> P { unsafe { caja(sup(0)) } }
unsafe extern "C" fn ventana(_: P, _: P, v: P, _: *const c_int) -> P { unsafe {
    let s = sup(v as H);
    HIJA.store(s.as_ref().map_or(0, |s| s.v), SeqCst);
    caja(s)
} }
unsafe extern "C" fn actual(_: P, s: P, _: P, c: P) -> c_uint { unsafe {
    let bien = match (s as *const Sup).as_ref() { Some(s) => wglMakeCurrent(s.d, c as H), None => wglMakeCurrent(0, 0) };
    // En Windows la espera se guarda por ventana.
    if bien != 0 && !s.is_null() { espera(NADA, ESPERA.load(SeqCst) as c_int); }
    bien as c_uint
} }
unsafe extern "C" fn espera(_: P, n: c_int) -> c_uint { unsafe {
    ESPERA.store(n as usize, SeqCst);
    ext::<unsafe extern "system" fn(c_int) -> i32>(c"wglSwapIntervalEXT").map_or(0, |f| f(n) as c_uint)
} }
unsafe extern "C" fn cambiar(_: P, s: P) -> c_uint { unsafe { (s as *const Sup).as_ref().map_or(0, |s| SwapBuffers(s.d) as c_uint) } }
unsafe extern "C" fn medida(_: P, s: P, que: c_int, a: *mut c_int) -> c_uint { unsafe {
    let mut r = [0; 4];
    let Some(s) = (s as *const Sup).as_ref() else { return 0 };
    GetClientRect(s.v, &mut r);
    *a = if que == 0x3057 { r[2] } else { r[3] };
    1
} }
unsafe extern "C" fn atributo(_: P, _: P, _: c_int, a: *mut c_int) -> c_uint { unsafe { *a = 0; 1 } }
unsafe extern "C" fn soltar(_: P, s: P) -> c_uint { unsafe {
    if s.is_null() { return 0 }
    let s = Box::from_raw(s as *mut Sup);
    let _ = HIJA.compare_exchange(s.v, 0, SeqCst, SeqCst);
    ReleaseDC(s.v, s.d);
    DestroyWindow(s.v) as c_uint
} }
unsafe extern "C" fn soltar_contexto(_: P, c: P) -> c_uint { unsafe { wglDeleteContext(c as H) as c_uint } }
unsafe extern "C" fn error() -> c_int { 0x3000 }
unsafe extern "C" fn funcion(n: *const c_char) -> P { unsafe { ext::<P>(CStr::from_ptr(n)).unwrap_or(NADA) } }

/// La función con ese nombre de EGL.
pub fn buscar(n: &str) -> Option<P> {
    Some(match n {
        "eglGetDisplay" => uno as *const () as P, "eglInitialize" => iniciar as *const () as P, "eglBindAPI" => api as *const () as P,
        "eglChooseConfig" => elegir as *const () as P, "eglCreateContext" => contexto as *const () as P, "eglCreatePbufferSurface" => fuera as *const () as P,
        "eglCreateWindowSurface" => ventana as *const () as P, "eglMakeCurrent" => actual as *const () as P, "eglSwapInterval" => espera as *const () as P,
        "eglSwapBuffers" => cambiar as *const () as P, "eglQuerySurface" => medida as *const () as P, "eglGetConfigAttrib" => atributo as *const () as P,
        "eglDestroySurface" => soltar as *const () as P, "eglDestroyContext" => soltar_contexto as *const () as P, "eglGetError" => error as *const () as P,
        "eglGetProcAddress" => funcion as *const () as P, _ => return None,
    })
}
