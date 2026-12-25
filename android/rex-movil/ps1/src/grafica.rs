//! La gráfica del celular para los núcleos que dibujan con OpenGL ES (PSP y PS2). El núcleo pinta en una
//! imagen propia (FBO) y REX la estira a la ventana. Todo corre en el hilo del juego; lo único que llega de
//! otro hilo es la ventana nueva (`poner_ventana`). En Linux funciona sin pantalla, para las pruebas.
//! Firmado: CAZU
use libloading::Library;
use std::ffi::{c_char, c_int, c_uint, c_void, CStr};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::{Mutex, OnceLock};

type P = *mut c_void;
type R<T> = Result<T, String>;

/// `retro_hw_render_callback` de libretro.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pedido {
    pub tipo: c_uint,
    pub listo: Option<unsafe extern "C" fn()>,
    pub fbo: Option<unsafe extern "C" fn() -> usize>,
    pub funcion: Option<unsafe extern "C" fn(*const c_char) -> P>,
    pub profundidad: bool,
    pub plantilla: bool,
    pub desde_abajo: bool,
    pub mayor: c_uint,
    pub menor: c_uint,
    pub conservar: bool,
    pub adios: Option<unsafe extern "C" fn()>,
    pub revisar: bool,
}

const CELULAR: bool = cfg!(target_os = "android");
/// El tipo que se le recomienda al núcleo: GLES 3 en el celular, OpenGL de escritorio en las pruebas.
pub const PREFERIDO: c_uint = if CELULAR { 4 } else { 1 };
pub fn sirve(tipo: c_uint) -> bool { if CELULAR { matches!(tipo, 2 | 4 | 5) } else { matches!(tipo, 1 | 3) } }

static FBO: AtomicU32 = AtomicU32::new(0);
/// Ventana que espera a que el hilo del juego la tome. Some(0) = ya no hay.
static VENTANA: Mutex<Option<usize>> = Mutex::new(None);

struct Libs { egl: Library, gl: Option<Library> }
fn libs() -> R<&'static Libs> {
    static L: OnceLock<Option<Libs>> = OnceLock::new();
    L.get_or_init(|| unsafe {
        let una = |n: &[&str]| n.iter().find_map(|n| Library::new(n).ok());
        Some(Libs { egl: una(&["libEGL.so", "libEGL.so.1"])?, gl: una(if CELULAR { &["libGLESv3.so", "libGLESv2.so"] } else { &["libGL.so.1"] }) })
    }).as_ref().ok_or_else(|| "Este celular no deja usar la gráfica (EGL)".into())
}
unsafe extern "C" fn funcion(n: *const c_char) -> P {
    let Ok(l) = libs() else { return std::ptr::null_mut() };
    unsafe {
        let b = CStr::from_ptr(n).to_bytes_with_nul();
        // Primero la biblioteca: hay EGL viejos que no dan las funciones básicas.
        if let Some(f) = l.gl.as_ref().and_then(|g| g.get::<P>(b).ok()) { return *f }
        l.egl.get::<unsafe extern "C" fn(*const c_char) -> P>(b"eglGetProcAddress\0").map_or(std::ptr::null_mut(), |f| f(n))
    }
}
unsafe extern "C" fn fbo_de_ahora() -> usize { FBO.load(SeqCst) as usize }

/// Lo que se le contesta al núcleo al pedir la gráfica.
pub fn completar(p: &mut Pedido) { p.fbo = Some(fbo_de_ahora); p.funcion = Some(funcion) }

macro_rules! egl { ($n:literal ( $($t:ty),* ) -> $r:ty; $($a:expr),*) => {
    (*libs()?.egl.get::<unsafe extern "C" fn($($t),*) -> $r>(concat!($n, "\0").as_bytes()).map_err(|e| e.to_string())?)($($a),*)
}}
macro_rules! gl { ($n:literal ( $($t:ty),* ) $(-> $r:ty)?; $($a:expr),*) => {{
    let f = funcion(concat!($n, "\0").as_ptr() as *const c_char);
    if f.is_null() { return Err(concat!("A la gráfica le falta ", $n).into()) }
    std::mem::transmute::<P, unsafe extern "C" fn($($t),*) $(-> $r)?>(f)($($a),*)
}}}

const NADA: P = std::ptr::null_mut();
pub struct Grafica { dpy: P, cfg: P, ctx: P, fuera: P, ventana: P, nativa: usize, color: c_uint, fondo: c_uint, w: c_int, h: c_int, geo: (u32, u32), pub perdida: bool }
unsafe impl Send for Grafica {}

impl Grafica {
    /// Crea el contexto y la imagen de `w`×`h` (lo más grande que el núcleo va a pintar).
    pub fn nueva(p: &Pedido, w: u32, h: u32) -> R<Self> {
        unsafe {
            let dpy = egl!("eglGetDisplay" (P) -> P; NADA);
            if dpy.is_null() || egl!("eglInitialize" (P, *mut c_int, *mut c_int) -> c_uint; dpy, std::ptr::null_mut(), std::ptr::null_mut()) == 0 { return Err("La gráfica no arranca".into()) }
            egl!("eglBindAPI" (c_uint) -> c_uint; if CELULAR { 0x30A0 } else { 0x30A2 });
            // RGBA de 8 bits, ventana (y pbuffer para cuando no hay ventana), OpenGL ES 3 u OpenGL.
            let pide = [0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8, 0x3033, if CELULAR { 5 } else { 1 }, 0x3040, if CELULAR { 0x40 } else { 8 }, 0x3038];
            let (mut cfg, mut n) = (NADA, 0);
            egl!("eglChooseConfig" (P, *const c_int, *mut P, c_int, *mut c_int) -> c_uint; dpy, pide.as_ptr(), &mut cfg, 1, &mut n);
            if n < 1 { return Err("La gráfica de este celular no tiene OpenGL ES 3".into()) }
            let (mayor, menor) = if CELULAR { (p.mayor.max(3), p.menor) } else { (p.mayor.max(3), p.menor.max(3)) };
            let mut ctx = NADA;
            for (a, b) in [(mayor, menor), (3, 2), (3, 1), (3, 0)] {
                let mut at = vec![0x3098, a as c_int, 0x30FB, b as c_int];
                if !CELULAR { at.extend([0x30FD, 2]) }
                at.push(0x3038);
                ctx = egl!("eglCreateContext" (P, P, P, *const c_int) -> P; dpy, cfg, NADA, at.as_ptr());
                if !ctx.is_null() { break }
            }
            if ctx.is_null() { return Err("La gráfica de este celular no tiene OpenGL ES 3".into()) }
            let chico = [0x3057, 16, 0x3056, 16, 0x3038];
            let fuera = egl!("eglCreatePbufferSurface" (P, P, *const c_int) -> P; dpy, cfg, chico.as_ptr());
            let mut yo = Grafica { dpy, cfg, ctx, fuera, ventana: NADA, nativa: 0, color: 0, fondo: 0, w: 0, h: 0, geo: (0, 0), perdida: false };
            yo.actual(fuera)?;
            yo.revisar_ventana()?;
            let mut f = 0;
            gl!("glGenFramebuffers" (c_int, *mut c_uint); 1, &mut f);
            gl!("glGenTextures" (c_int, *mut c_uint); 1, &mut yo.color);
            gl!("glGenRenderbuffers" (c_int, *mut c_uint); 1, &mut yo.fondo);
            FBO.store(f, SeqCst);
            yo.medir(w, h)?;
            let nombre = |n: c_uint| -> R<String> { let t = gl!("glGetString" (c_uint) -> *const c_char; n); Ok(if t.is_null() { String::new() } else { CStr::from_ptr(t).to_string_lossy().into_owned() }) };
            crate::nucleo::apuntar(&format!("gráfica: {} · {} · imagen {w}x{h}", nombre(0x1F01)?, nombre(0x1F02)?));
            Ok(yo)
        }
    }
    unsafe fn actual(&self, s: P) -> R<()> { unsafe {
        if egl!("eglMakeCurrent" (P, P, P, P) -> c_uint; self.dpy, s, s, self.ctx) == 0 { Err("La gráfica no respondió".into()) } else { Ok(()) }
    } }

    /// Cambia el tamaño de la imagen sin perder nada del núcleo.
    pub fn medir(&mut self, w: u32, h: u32) -> R<()> {
        let (w, h) = (w.clamp(16, 8192) as c_int, h.clamp(16, 8192) as c_int);
        if w <= self.w && h <= self.h { return Ok(()) }
        unsafe {
            let (fb, tex, rb) = (0x8D40, 0x0DE1, 0x8D41);
            gl!("glBindTexture" (c_uint, c_uint); tex, self.color);
            gl!("glTexImage2D" (c_uint, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint, P); tex, 0, 0x8058, w, h, 0, 0x1908, 0x1401, NADA);
            for (k, v) in [(0x2801, 0x2601), (0x2800, 0x2601), (0x2802, 0x812F), (0x2803, 0x812F)] { gl!("glTexParameteri" (c_uint, c_uint, c_int); tex, k, v) }
            gl!("glBindTexture" (c_uint, c_uint); tex, 0);
            gl!("glBindRenderbuffer" (c_uint, c_uint); rb, self.fondo);
            gl!("glRenderbufferStorage" (c_uint, c_uint, c_int, c_int); rb, 0x88F0, w, h);
            gl!("glBindRenderbuffer" (c_uint, c_uint); rb, 0);
            gl!("glBindFramebuffer" (c_uint, c_uint); fb, FBO.load(SeqCst));
            gl!("glFramebufferTexture2D" (c_uint, c_uint, c_uint, c_uint, c_int); fb, 0x8CE0, tex, self.color, 0);
            gl!("glFramebufferRenderbuffer" (c_uint, c_uint, c_uint, c_uint); fb, 0x821A, rb, self.fondo);
            if gl!("glCheckFramebufferStatus" (c_uint) -> c_uint; fb) != 0x8CD5 { return Err("La gráfica no pudo con esa resolución. Baja la calidad.".into()) }
            gl!("glClearColor" (f32, f32, f32, f32); 0.0, 0.0, 0.0, 1.0);
            gl!("glClear" (c_uint); 0x4000);
        }
        (self.w, self.h) = (w, h);
        Ok(())
    }

    /// Toma la ventana nueva si la hay. Se llama antes de cada cuadro.
    pub fn revisar_ventana(&mut self) -> R<()> {
        let Some(v) = VENTANA.lock().unwrap_or_else(|e| e.into_inner()).take() else { return Ok(()) };
        unsafe {
            self.actual(self.fuera)?;
            self.soltar_ventana()?;
            if v == 0 { return Ok(()) }
            self.nativa = v;
            self.geo = (0, 0);
            let s = egl!("eglCreateWindowSurface" (P, P, P, *const c_int) -> P; self.dpy, self.cfg, v as P, std::ptr::null());
            if s.is_null() { crate::nucleo::apuntar("la gráfica no aceptó la ventana"); return self.soltar_ventana() }
            self.ventana = s;
            self.actual(s)?;
            // El paso lo marca el sonido: esperar también a la pantalla daría tirones.
            egl!("eglSwapInterval" (P, c_int) -> c_uint; self.dpy, 0);
        }
        Ok(())
    }
    unsafe fn soltar_ventana(&mut self) -> R<()> { unsafe {
        if !self.ventana.is_null() { egl!("eglDestroySurface" (P, P) -> c_uint; self.dpy, self.ventana); self.ventana = NADA }
        soltar_nativa(std::mem::take(&mut self.nativa));
        Ok(())
    } }

    /// Lleva a la pantalla lo que el núcleo acaba de pintar.
    pub fn mostrar(&mut self, w: u32, h: u32) -> R<()> {
        if self.ventana.is_null() { return Ok(()) }
        unsafe {
            // La ventana, del tamaño del juego: Android la estira gratis. Más grande que la pantalla no vale la pena.
            if self.geo != (w, h) {
                self.geo = (w, h);
                let mut f = 0;
                egl!("eglGetConfigAttrib" (P, P, c_int, *mut c_int) -> c_uint; self.dpy, self.cfg, 0x302E, &mut f);
                medir_nativa(self.nativa, w, h, f);
            }
            let (mut a, mut b) = (0, 0);
            egl!("eglQuerySurface" (P, P, c_int, *mut c_int) -> c_uint; self.dpy, self.ventana, 0x3057, &mut a);
            egl!("eglQuerySurface" (P, P, c_int, *mut c_int) -> c_uint; self.dpy, self.ventana, 0x3056, &mut b);
            gl!("glDisable" (c_uint); 0x0C11);
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA8, FBO.load(SeqCst));
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA9, 0);
            gl!("glBlitFramebuffer" (c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint); 0, 0, w as c_int, h as c_int, 0, 0, a, b, 0x4000, 0x2601);
            // La profundidad ya no hace falta: así la gráfica no la escribe en la memoria.
            if CELULAR { gl!("glInvalidateFramebuffer" (c_uint, c_int, *const c_uint); 0x8CA8, 1, &0x821A) }
            crate::nucleo::esperar_hora();
            // 0x300E: el celular le quitó la gráfica a REX. No se puede seguir dibujando.
            if egl!("eglSwapBuffers" (P, P) -> c_uint; self.dpy, self.ventana) == 0 && egl!("eglGetError" () -> c_uint;) == 0x300E { self.perdida = true }
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8D40, FBO.load(SeqCst));
        }
        Ok(())
    }

    /// El primer error de OpenGL pendiente (0 = ninguno).
    pub fn error(&self) -> u32 { (|| -> R<u32> { unsafe { Ok(gl!("glGetError" () -> c_uint;)) } })().unwrap_or(1) }

    /// La imagen en RGB, de arriba a abajo (pruebas y miniaturas).
    pub fn foto(&self, w: u32, h: u32) -> R<Vec<u8>> {
        let (w, h) = (w as usize, h as usize);
        let mut b = vec![0u8; w * h * 4];
        unsafe {
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA8, FBO.load(SeqCst));
            gl!("glBindBuffer" (c_uint, c_uint); 0x88EB, 0);
            gl!("glPixelStorei" (c_uint, c_int); 0x0D05, 4);
            gl!("glPixelStorei" (c_uint, c_int); 0x0D02, 0);
            gl!("glReadPixels" (c_int, c_int, c_int, c_int, c_uint, c_uint, *mut u8); 0, 0, w as c_int, h as c_int, 0x1908, 0x1401, b.as_mut_ptr());
        }
        Ok((0..h).rev().flat_map(|y| b[y * w * 4..(y + 1) * w * 4].chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect::<Vec<_>>()).collect())
    }

    fn cerrar(&mut self) -> R<()> {
        unsafe {
            self.actual(self.fuera)?;
            self.soltar_ventana()?;
            egl!("eglMakeCurrent" (P, P, P, P) -> c_uint; self.dpy, NADA, NADA, NADA);
            egl!("eglDestroySurface" (P, P) -> c_uint; self.dpy, self.fuera);
            egl!("eglDestroyContext" (P, P) -> c_uint; self.dpy, self.ctx);
        }
        FBO.store(0, SeqCst);
        Ok(())
    }
}
impl Drop for Grafica { fn drop(&mut self) { let _ = self.cerrar(); } }

/// La ventana de Android (ANativeWindow ya tomada, `grafica` la suelta) o 0 cuando desaparece.
pub fn poner_ventana(v: usize) {
    let vieja = VENTANA.lock().unwrap_or_else(|e| e.into_inner()).replace(v);
    soltar_nativa(vieja.unwrap_or(0));
}
#[cfg(target_os = "android")]
fn soltar_nativa(v: usize) {
    #[link(name = "android")]
    extern "C" { fn ANativeWindow_release(v: *mut c_void); }
    if v != 0 { unsafe { ANativeWindow_release(v as P) } }
}
#[cfg(not(target_os = "android"))]
fn soltar_nativa(_: usize) {}
#[cfg(target_os = "android")]
fn medir_nativa(v: usize, w: u32, h: u32, f: c_int) {
    #[link(name = "android")]
    extern "C" {
        fn ANativeWindow_getWidth(v: *mut c_void) -> i32;
        fn ANativeWindow_setBuffersGeometry(v: *mut c_void, w: i32, h: i32, f: i32) -> i32;
    }
    if v == 0 { return }
    unsafe {
        // Con 0×0 vuelve al tamaño de la pantalla.
        ANativeWindow_setBuffersGeometry(v as P, 0, 0, f);
        let cabe = w as i32 <= ANativeWindow_getWidth(v as P);
        if cabe { ANativeWindow_setBuffersGeometry(v as P, w as i32, h as i32, f); }
    }
}
#[cfg(not(target_os = "android"))]
fn medir_nativa(_: usize, _: u32, _: u32, _: c_int) {}
