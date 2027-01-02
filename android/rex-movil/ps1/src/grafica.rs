//! La gráfica del celular para los núcleos que dibujan con OpenGL ES (PSP y PS2). El núcleo pinta en una
//! imagen propia (FBO) y REX la estira a la ventana. Todo corre en el hilo del juego; lo único que llega de
//! otro hilo es la ventana nueva (`poner_ventana`). En Linux funciona sin pantalla, para las pruebas.
//! Firmado: CAZU
use libloading::Library;
use std::ffi::{c_char, c_int, c_uint, c_void, CStr};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::SeqCst};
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
pub const VULKAN: c_uint = 6;
pub fn sirve(tipo: c_uint) -> bool { if CELULAR { matches!(tipo, 2 | 4 | 5) } else { matches!(tipo, 1 | 3) } }

static FBO: AtomicU32 = AtomicU32::new(0);
/// Repaso final de la imagen: nitidez (0 a 100) y colores vivos (de 100 para arriba, sí).
pub(crate) static REPASO: AtomicU32 = AtomicU32::new(0);
pub fn poner_repaso(nitidez: u32, vivos: bool) { REPASO.store(nitidez.min(100) + if vivos { 1000 } else { 0 }, SeqCst) }

const VERTICE: &str = "void main() { vec2 p = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.); gl_Position = vec4(p, 0., 1.); }";
/// Marca los bordes según el contraste que ya tienen, sin halos ni quemar lo claro (la idea de CAS, de AMD).
/// `u` = tamaño del dibujo / tamaño del destino; `v` = nitidez, viveza.
const PUNTO: &str = "precision highp float;
precision highp int;
uniform highp sampler2D t; uniform vec4 u; uniform vec2 v; out vec4 sale;
void main() {
  vec2 paso = 1. / vec2(textureSize(t, 0)), p = gl_FragCoord.xy * u.xy * paso, hasta = (u.zw - .5) * paso;
  vec3 e = texture(t, min(p, hasta)).rgb;
  vec3 a = texture(t, min(p + vec2(0., paso.y), hasta)).rgb, b = texture(t, max(p - vec2(0., paso.y), .5 * paso)).rgb;
  vec3 c = texture(t, min(p + vec2(paso.x, 0.), hasta)).rgb, d = texture(t, max(p - vec2(paso.x, 0.), .5 * paso)).rgb;
  vec3 menos = min(e, min(min(a, b), min(c, d))), mas = max(e, max(max(a, b), max(c, d)));
  vec3 w = -sqrt(clamp(min(menos, 1. - mas) / max(mas, .004), 0., 1.)) * v.x;
  vec3 x = clamp(((a + b + c + d) * w + e) / (1. + 4. * w), 0., 1.);
  float gris = dot(x, vec3(.299, .587, .114)), tono = max(x.r, max(x.g, x.b)) - min(x.r, min(x.g, x.b));
  sale = vec4(clamp(mix(vec3(gris), x, 1. + v.y * (1. - tono)), 0., 1.), 1.);
}";
/// Quita el serrucho: busca dónde hay un borde, camina por él hasta sus dos puntas y corre la mirada hacia el lado que
/// toca, tanto como la línea de verdad pasaría por ese punto (la idea de FXAA, de NVIDIA, y MLAA, de Intel).
/// Donde no hay borde no toca nada. `v.x` = 1 suave, 2 fuerte.
const BORDES: &str = "precision highp float;
precision highp int;
uniform highp sampler2D t; uniform vec4 u; uniform vec2 v; out vec4 sale;
vec3 color(vec2 q) { return textureLod(t, clamp(q, vec2(.5), u.zw - .5) / vec2(textureSize(t, 0)), 0.).rgb; }
float luz(vec2 q) { return dot(color(q), vec3(.299, .587, .114)); }
void main() {
  vec2 x = gl_FragCoord.xy * u.xy; vec3 yo = color(x);
  float m = dot(yo, vec3(.299, .587, .114)), n = luz(x + vec2(0., 1.)), s = luz(x - vec2(0., 1.)), e = luz(x + vec2(1., 0.)), o = luz(x - vec2(1., 0.));
  float mas = max(m, max(max(n, s), max(e, o))), menos = min(m, min(min(n, s), min(e, o))), salto = mas - menos;
  if (salto < max(.035, mas * (v.x > 1.5 ? .09 : .14))) { sale = vec4(yo, 1.); return; }
  float ne = luz(x + 1.), so = luz(x - 1.), no = luz(x + vec2(-1., 1.)), se = luz(x + vec2(1., -1.));
  float acostado = abs(no + so - 2. * o) + 2. * abs(n + s - 2. * m) + abs(ne + se - 2. * e);
  float parado = abs(no + ne - 2. * n) + 2. * abs(o + e - 2. * m) + abs(so + se - 2. * s);
  bool h = acostado >= parado;
  float a = h ? s : o, b = h ? n : e, da = abs(a - m), db = abs(b - m), lado = da > db ? -1. : 1.;
  vec2 cruza = h ? vec2(0., lado) : vec2(lado, 0.), sigue = h ? vec2(1., 0.) : vec2(0., 1.);
  float medio = .5 * (m + (da > db ? a : b)), corte = max(da, db) * .25;
  vec2 q = x + cruza * .5; float p1 = 0., p2 = 0., d1 = 0., d2 = 0., paso = 1.;
  bool f1 = false, f2 = false;
  for (int i = 0; i < 10; i++) {
    if (!f1) { p1 += paso; d1 = luz(q - sigue * p1) - medio; f1 = abs(d1) >= corte; }
    if (!f2) { p2 += paso; d2 = luz(q + sigue * p2) - medio; f2 = abs(d2) >= corte; }
    if (f1 && f2) break;
    paso = i < 4 ? 1. : i < 7 ? 2. : 4.;
  }
  float cerca = min(p1, p2), d = p1 < p2 ? d1 : d2;
  float corre = (d < 0.) != (m - medio < 0.) ? .5 - cerca / (p1 + p2) : 0.;
  float suelto = clamp(abs((2. * (n + s + e + o) + ne + so + no + se) / 12. - m) / salto, 0., 1.);
  suelto = suelto * suelto * (3. - 2. * suelto); suelto *= suelto * (v.x > 1.5 ? .75 : .35);
  sale = vec4(color(x + cruza * max(corre, suelto)), 1.);
}";
/// Escalado REX: agranda la imagen siguiendo la dirección de cada borde, en vez de estirarla igual para todos lados
/// (la idea de FSR 1, de AMD). El límite de los cuatro vecinos evita halos.
const ESCALA: &str = "precision highp float;
precision highp int;
uniform highp sampler2D t; uniform vec4 u; uniform vec2 v; out vec4 sale;
void main() {
  vec2 x = gl_FragCoord.xy * u.xy - .5, b = floor(x), f = x - b; ivec2 fin = ivec2(u.zw) - 1;
  vec3 c[16]; float l[16];
  for (int i = 0; i < 16; i++) { c[i] = texelFetch(t, clamp(ivec2(b) + ivec2(i & 3, i >> 2) - 1, ivec2(0), fin), 0).rgb; l[i] = dot(c[i], vec3(.299, .587, .114)); }
  vec3 k = vec3(0.);
  for (int j = 0; j < 9; j++) {
    int i = j % 3 + j / 3 * 4; vec2 q = vec2(j % 3, j / 3) - .5 - f; float p = l[i], n = l[i + 1], m = l[i + 4], o = l[i + 5];
    vec2 g = vec2(n + o - p - m, m + o - p - n); k += vec3(g * g, g.x * g.y) / (.5 + dot(q, q));
  }
  float dif = k.x - k.y, r = sqrt(dif * dif + 4. * k.z * k.z), recto = smoothstep(.35, .9, r / (k.x + k.y + .0005));
  vec2 e = r < 1e-6 ? vec2(1., 0.) : normalize(abs(dif) > 0. || k.z != 0. ? (dif > 0. ? vec2(dif + r, 2. * k.z) : vec2(2. * k.z, r - dif)) : vec2(1., 0.));
  vec2 ancho = vec2(1. + .15 * recto, 1. - .45 * recto); float lobulo = mix(.5, .3, recto);
  vec3 s = vec3(0.); float n = 0.;
  for (int i = 0; i < 16; i++) {
    vec2 d = vec2(i & 3, i >> 2) - 1. - f, q = vec2(dot(d, e), dot(d, vec2(-e.y, e.x))) * ancho;
    float z = min(dot(q, q), 1. / lobulo), y = .4 * z - 1., w = lobulo * z - 1.;
    w = (1.5625 * y * y - .5625) * w * w; s += c[i] * w; n += w;
  }
  vec3 a = min(min(c[5], c[6]), min(c[9], c[10])), z = max(max(c[5], c[6]), max(c[9], c[10]));
  sale = vec4(clamp(s / n, a, z), 1.);
}";
/// Los pasos del repaso, en orden. El último pinta en la pantalla; los demás, en una imagen del tamaño del juego.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) enum Paso { Bordes, Punto, Escala }
/// Serrucho (0 a 2) y, de 10 para arriba, escalado.
static LIMPIEZA: AtomicU32 = AtomicU32::new(0);
pub fn poner_limpieza(bordes: u32, escalado: bool) { LIMPIEZA.store(bordes.min(2) + if escalado { 10 } else { 0 }, SeqCst) }
/// La ventana, del tamaño de la pantalla: agranda REX y no Android. Con imágenes intermedias no, que ya piden bastante.
pub(crate) fn escalar() -> bool { LIMPIEZA.load(SeqCst) >= 10 && MEDIAS.load(SeqCst) == 0 }
/// La luz con rayos de PS1 (android/ps1/rex): la hace el motor sobre la imagen ya subida. 0 = este motor no la trae.
pub(crate) static LUZ: AtomicUsize = AtomicUsize::new(0);
/// Cuántas veces se ha montado la gráfica: lo que el motor guardó en una no sirve en la siguiente.
static MONTADAS: AtomicUsize = AtomicUsize::new(0);
static CON_LUZ: AtomicBool = AtomicBool::new(false);
pub fn poner_luz(x: bool) { CON_LUZ.store(x, SeqCst) }
/// ¿Hace falta la gráfica aunque el juego no la use?
pub fn hay_luz() -> bool { CON_LUZ.load(SeqCst) && LUZ.load(SeqCst) != 0 }
unsafe extern "C" fn para_el_motor(n: *const c_char) -> P { unsafe { funcion(n) as P } }
pub fn hay_repaso() -> bool { LIMPIEZA.load(SeqCst) != 0 || REPASO.load(SeqCst) != 0 }
/// `crece`: el destino es más grande que la imagen.
pub(crate) fn pasos(crece: bool) -> Vec<(Paso, [f32; 2])> {
    let (l, r) = (LIMPIEZA.load(SeqCst), REPASO.load(SeqCst));
    let mut p = vec![];
    if l % 10 > 0 { p.push((Paso::Bordes, [(l % 10) as f32, 0.0])) }
    if r != 0 { p.push((Paso::Punto, [(r % 1000) as f32 / 500.0, if r >= 1000 { 0.3 } else { 0.0 }])) }
    if l >= 10 && crece { p.push((Paso::Escala, [0.0; 2])) }
    // El serrucho se quita al tamaño del juego; agrandar va después, aunque sea sin más.
    if crece && p.last().is_some_and(|x| x.0 == Paso::Bordes) { p.push((Paso::Punto, [0.0; 2])) }
    p
}
/// Imágenes intermedias: refrescos por segundo de la pantalla (0 = apagadas).
pub(crate) static MEDIAS: AtomicU32 = AtomicU32::new(0);
static QUIERE: AtomicU32 = AtomicU32::new(0);
static HZ: AtomicU32 = AtomicU32::new(0);
pub static INVENTADAS: AtomicU32 = AtomicU32::new(0);
/// La gráfica no pudo con las imágenes intermedias.
pub static SIN_MEDIAS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Qué se muestra al llegar cada imagen del juego: qué parte del camino (1 = la del juego, tal cual) y cuánto después,
/// en imágenes del juego. `caben` = refrescos de la pantalla por cada una. Con 60 en 90 Hz caben una y media: de cada
/// dos del juego salen tres, a 2/3, 4/3 y 2 del camino, para que el movimiento sea parejo.
pub(crate) fn plan(caben: f64, fase: &mut bool) -> &'static [(f32, f64)] {
    const T: f64 = 1.0 / 3.0;
    let mitad = (1.42..1.6).contains(&caben);
    *fase = mitad && !*fase;
    if mitad { return if *fase { &[(2.0 / 3.0, T)] } else { &[(1.0 / 3.0, 0.0), (1.0, 2.0 * T)] } }
    if (2.8..3.2).contains(&caben) { return &[(1.0 / 3.0, 0.0), (2.0 / 3.0, T), (1.0, 2.0 * T)] }
    if caben >= 1.92 { &[(0.5, 0.0), (1.0, 0.5)] } else { &[(1.0, 0.0)] }
}
pub fn poner_medias(si: bool) { QUIERE.store(si as u32, SeqCst); juntar_medias() }
pub fn poner_hz(hz: u32) { HZ.store(hz, SeqCst); juntar_medias() }
fn juntar_medias() { MEDIAS.store(QUIERE.load(SeqCst) * HZ.load(SeqCst), SeqCst) }

/// Ventana que espera a que el hilo del juego la tome. Some(0) = ya no hay.
pub(crate) static VENTANA: Mutex<Option<usize>> = Mutex::new(None);

#[cfg(not(windows))]
struct Libs { egl: Library, gl: Option<Library> }
#[cfg(not(windows))]
fn libs() -> R<&'static Libs> {
    static L: OnceLock<Option<Libs>> = OnceLock::new();
    L.get_or_init(|| unsafe {
        let una = |n: &[&str]| n.iter().find_map(|n| Library::new(n).ok());
        Some(Libs { egl: una(&["libEGL.so", "libEGL.so.1"])?, gl: una(if CELULAR { &["libGLESv3.so", "libGLESv2.so"] } else { &["libGL.so.1"] }) })
    }).as_ref().ok_or_else(|| "Este celular no deja usar la gráfica (EGL)".into())
}
/// En Windows las funciones de EGL las hace `wgl`.
#[cfg(windows)]
struct Libs { gl: Option<Library> }
#[cfg(windows)]
fn libs() -> R<&'static Libs> {
    static L: OnceLock<Libs> = OnceLock::new();
    Ok(L.get_or_init(|| Libs { gl: unsafe { Library::new("opengl32.dll") }.ok() }))
}
fn de_egl(n: &str) -> R<P> {
    #[cfg(windows)]
    return crate::wgl::buscar(n.trim_end_matches('\0')).ok_or_else(|| n.into());
    #[cfg(not(windows))]
    unsafe { libs()?.egl.get::<P>(n.as_bytes()).map(|f| *f).map_err(|e| e.to_string()) }
}
unsafe extern "C" fn funcion(n: *const c_char) -> P {
    let Ok(l) = libs() else { return std::ptr::null_mut() };
    unsafe {
        let b = CStr::from_ptr(n).to_bytes_with_nul();
        // Primero la biblioteca: hay EGL viejos que no dan las funciones básicas.
        if let Some(f) = l.gl.as_ref().and_then(|g| g.get::<P>(b).ok()) { return *f }
        de_egl("eglGetProcAddress\0").map_or(std::ptr::null_mut(), |f| std::mem::transmute::<P, unsafe extern "C" fn(*const c_char) -> P>(f)(n))
    }
}
unsafe extern "C" fn fbo_de_ahora() -> usize { FBO.load(SeqCst) as usize }

/// Lo que se le contesta al núcleo al pedir la gráfica.
pub fn completar(p: &mut Pedido) { p.fbo = Some(fbo_de_ahora); p.funcion = Some(funcion) }

macro_rules! egl { ($n:literal ( $($t:ty),* ) -> $r:ty; $($a:expr),*) => {
    std::mem::transmute::<P, unsafe extern "C" fn($($t),*) -> $r>(de_egl(concat!($n, "\0"))?)($($a),*)
}}
macro_rules! gl { ($n:literal ( $($t:ty),* ) $(-> $r:ty)?; $($a:expr),*) => {{
    let f = funcion(concat!($n, "\0").as_ptr() as *const c_char);
    if f.is_null() { return Err(concat!("A la gráfica le falta ", $n).into()) }
    std::mem::transmute::<P, unsafe extern "C" fn($($t),*) $(-> $r)?>(f)($($a),*)
}}}

#[path = "medias.rs"]
mod medias;

/// Compila y une; None si la gráfica no lo acepta.
unsafe fn programa(vertice: &str, punto: &str) -> Option<c_uint> {
    let f = || -> R<c_uint> { unsafe {
        let p = gl!("glCreateProgram" () -> c_uint;);
        for (tipo, cuerpo) in [(0x8B31, vertice), (0x8B30, punto)] {
            let t = format!("{}\n{cuerpo}", if CELULAR { "#version 300 es" } else { "#version 330 core" });
            let s = gl!("glCreateShader" (c_uint) -> c_uint; tipo);
            gl!("glShaderSource" (c_uint, c_int, *const *const u8, *const c_int); s, 1, &t.as_ptr(), &(t.len() as c_int));
            gl!("glCompileShader" (c_uint); s);
            gl!("glAttachShader" (c_uint, c_uint); p, s);
            gl!("glDeleteShader" (c_uint); s);
        }
        gl!("glLinkProgram" (c_uint); p);
        let mut bien = 0;
        gl!("glGetProgramiv" (c_uint, c_uint, *mut c_int); p, 0x8B82, &mut bien);
        if bien != 0 { return Ok(p) }
        let mut b = [0u8; 600];
        gl!("glGetProgramInfoLog" (c_uint, c_int, *mut c_int, *mut u8); p, 600, std::ptr::null_mut(), b.as_mut_ptr());
        gl!("glDeleteProgram" (c_uint); p);
        Err(String::from_utf8_lossy(&b).trim_matches('\0').to_string())
    } };
    f().map_err(|e| crate::nucleo::apuntar(&format!("programa de la gráfica: {e}"))).ok()
}

/// Lo que REX toca al pintar él mismo. El núcleo cree que nadie más usa la gráfica: después todo vuelve a como estaba.
struct Como { llaves: [bool; 6], prog: c_int, vao: c_int, activa: c_int, tex: [(c_int, c_int); 5], vista: [c_int; 4], color: [u8; 4] }
const LLAVES: [c_uint; 6] = [0x0BE2, 0x0B71, 0x0B44, 0x0B90, 0x0C11, 0x8C89];
impl Como {
    unsafe fn guardar() -> R<Self> { unsafe {
        let uno = |n: c_uint| -> R<c_int> { let mut x = [0; 4]; gl!("glGetIntegerv" (c_uint, *mut c_int); n, x.as_mut_ptr()); Ok(x[0]) };
        let mut y = Como { llaves: [false; 6], prog: uno(0x8B8D)?, vao: uno(0x85B5)?, activa: uno(0x84E0)?, tex: [(0, 0); 5], vista: [0; 4], color: [1; 4] };
        for (k, x) in LLAVES.iter().zip(&mut y.llaves) { *x = gl!("glIsEnabled" (c_uint) -> u8; *k) != 0; if *x { gl!("glDisable" (c_uint); *k) } }
        for i in 0..5 { gl!("glActiveTexture" (c_uint); 0x84C0 + i as c_uint); y.tex[i] = (uno(0x8069)?, uno(0x8919)?) }
        gl!("glGetIntegerv" (c_uint, *mut c_int); 0x0BA2, y.vista.as_mut_ptr());
        gl!("glGetBooleanv" (c_uint, *mut u8); 0x0C23, y.color.as_mut_ptr());
        gl!("glColorMask" (u8, u8, u8, u8); 1, 1, 1, 1);
        Ok(y)
    } }
    unsafe fn devolver(&self) -> R<()> { unsafe {
        for (i, (t, m)) in self.tex.iter().enumerate() {
            gl!("glActiveTexture" (c_uint); 0x84C0 + i as c_uint);
            gl!("glBindTexture" (c_uint, c_uint); 0x0DE1, *t as c_uint);
            gl!("glBindSampler" (c_uint, c_uint); i as c_uint, *m as c_uint);
        }
        gl!("glActiveTexture" (c_uint); self.activa as c_uint);
        gl!("glBindVertexArray" (c_uint); self.vao as c_uint);
        gl!("glUseProgram" (c_uint); self.prog as c_uint);
        let (c, v) = (self.color, self.vista);
        gl!("glColorMask" (u8, u8, u8, u8); c[0], c[1], c[2], c[3]);
        gl!("glViewport" (c_int, c_int, c_int, c_int); v[0], v[1], v[2], v[3]);
        for (k, x) in LLAVES.iter().zip(self.llaves) { if x { gl!("glEnable" (c_uint); *k) } }
        Ok(())
    } }
}

/// Una imagen para pintar en ella y leerla después: (marco, textura). La deja puesta como destino.
unsafe fn lienzo(w: u32, h: u32) -> R<(c_uint, c_uint)> { unsafe {
    let (mut f, mut t) = (0, 0);
    gl!("glGenFramebuffers" (c_int, *mut c_uint); 1, &mut f);
    gl!("glGenTextures" (c_int, *mut c_uint); 1, &mut t);
    gl!("glBindTexture" (c_uint, c_uint); 0x0DE1, t);
    gl!("glTexStorage2D" (c_uint, c_int, c_uint, c_int, c_int); 0x0DE1, 1, 0x8058, w as c_int, h as c_int);
    for (k, v) in [(0x2801, 0x2601), (0x2800, 0x2601), (0x2802, 0x812F), (0x2803, 0x812F)] { gl!("glTexParameteri" (c_uint, c_uint, c_int); 0x0DE1, k, v) }
    gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA9, f);
    gl!("glFramebufferTexture2D" (c_uint, c_uint, c_uint, c_uint, c_int); 0x8CA9, 0x8CE0, 0x0DE1, t, 0);
    Ok((f, t))
} }

const NADA: P = std::ptr::null_mut();
/// Por cada paso: programa (0 = esta gráfica no pudo) y dónde van `u` y `v`. `medio`: donde pintan los que no son el último.
struct Repaso { vao: c_uint, prog: [(c_uint, c_int, c_int); 3], medio: [(c_uint, c_uint); 2], tam: (u32, u32) }
pub struct Grafica { dpy: P, cfg: P, ctx: P, fuera: P, ventana: P, nativa: usize, color: c_uint, fondo: c_uint, w: c_int, h: c_int, geo: (u32, u32, bool),
    repaso: Option<Repaso>,
    medias: Option<medias::Medias>, sin_medias: bool, fase: bool, hora: i64, ritmo: i64, espera: c_int, pub perdida: bool, cuadro: Vec<u8> }
unsafe impl Send for Grafica {}

impl Grafica {
    /// Crea el contexto y la imagen de `w`×`h` (lo más grande que el núcleo va a pintar).
    pub fn nueva(p: &Pedido, w: u32, h: u32) -> R<Self> {
        MONTADAS.fetch_add(1, SeqCst);
        unsafe {
            // En el PC la ventana ya está cuando se abre el juego; en las pruebas no hay (o es un 1).
            let v = VENTANA.lock().unwrap_or_else(|e| e.into_inner()).unwrap_or(0);
            let dpy = egl!("eglGetDisplay" (P) -> P; if v > 1 { pantalla() } else { NADA });
            if dpy.is_null() || egl!("eglInitialize" (P, *mut c_int, *mut c_int) -> c_uint; dpy, std::ptr::null_mut(), std::ptr::null_mut()) == 0 { return Err("La gráfica no arranca".into()) }
            egl!("eglBindAPI" (c_uint) -> c_uint; if CELULAR { 0x30A0 } else { 0x30A2 });
            // RGBA de 8 bits, ventana (y pbuffer para cuando no hay ventana), OpenGL ES 3 u OpenGL.
            let pide = [0x3024, 8, 0x3023, 8, 0x3022, 8, 0x3021, 8, 0x3033, if CELULAR || v > 1 { 5 } else { 1 }, 0x3040, if CELULAR { 0x40 } else { 8 }, 0x3038];
            let (mut cfg, mut n) = (NADA, 0);
            egl!("eglChooseConfig" (P, *const c_int, *mut P, c_int, *mut c_int) -> c_uint; dpy, pide.as_ptr(), &mut cfg, 1, &mut n);
            if n < 1 { return Err("La gráfica de este celular no tiene OpenGL ES 3".into()) }
            #[cfg(target_os = "linux")]
            if v > 1 {
                // Los colores tienen que ser los de la ventana de afuera; la transparencia sobra.
                let (mut todas, quiere) = ([NADA; 128], crate::x11::visual(v));
                let mut pide = pide;
                pide[7] = 0;
                egl!("eglChooseConfig" (P, *const c_int, *mut P, c_int, *mut c_int) -> c_uint; dpy, pide.as_ptr(), todas.as_mut_ptr(), 128, &mut n);
                for c in &todas[..n.clamp(0, 128) as usize] {
                    let mut x = 0;
                    egl!("eglGetConfigAttrib" (P, P, c_int, *mut c_int) -> c_uint; dpy, *c, 0x302E, &mut x);
                    if x == quiere { cfg = *c; break }
                }
            }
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
            let mut yo = Grafica { dpy, cfg, ctx, fuera, ventana: NADA, nativa: 0, color: 0, fondo: 0, w: 0, h: 0, geo: (0, 0, false), repaso: None, medias: None, sin_medias: false, fase: false, hora: 0, ritmo: 0, espera: 0, perdida: false, cuadro: vec![] };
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
            self.geo = (0, 0, false);
            // En las pruebas de Linux la «ventana» es otra imagen sin pantalla.
            if !CELULAR && v > 1 { self.nativa = hija(v) }
            let s = if CELULAR || v > 1 { egl!("eglCreateWindowSurface" (P, P, P, *const c_int) -> P; self.dpy, self.cfg, self.nativa as P, std::ptr::null()) }
                else { egl!("eglCreatePbufferSurface" (P, P, *const c_int) -> P; self.dpy, self.cfg, [0x3057, 960, 0x3056, 544, 0x3038].as_ptr()) };
            if s.is_null() { crate::nucleo::apuntar("la gráfica no aceptó la ventana"); return self.soltar_ventana() }
            self.ventana = s;
            self.actual(s)?;
            // El paso lo marca el sonido: esperar también a la pantalla daría tirones.
            egl!("eglSwapInterval" (P, c_int) -> c_uint; self.dpy, 0);
            self.espera = 0;
        }
        Ok(())
    }
    unsafe fn soltar_ventana(&mut self) -> R<()> { unsafe {
        if !self.ventana.is_null() { egl!("eglDestroySurface" (P, P) -> c_uint; self.dpy, self.ventana); self.ventana = NADA }
        soltar_nativa(std::mem::take(&mut self.nativa));
        Ok(())
    } }

    unsafe fn armar_repaso(&self) -> R<Repaso> { unsafe {
        let mut r = Repaso { vao: 0, prog: [(0, 0, 0); 3], medio: [(0, 0); 2], tam: (0, 0) };
        gl!("glGenVertexArrays" (c_int, *mut c_uint); 1, &mut r.vao);
        for (x, punto) in r.prog.iter_mut().zip([BORDES, PUNTO, ESCALA]) {
            let Some(p) = programa(VERTICE, punto) else { continue };
            let donde = |n: &CStr| -> R<c_int> { Ok(gl!("glGetUniformLocation" (c_uint, *const c_char) -> c_int; p, n.as_ptr())) };
            *x = (p, donde(c"u")?, donde(c"v")?);
        }
        Ok(r)
    } }
    /// Pinta la imagen del núcleo (w×h) en `destino` (a×b) con el repaso. false = no se pudo o está apagado.
    unsafe fn repasar(&mut self, destino: c_uint, w: u32, h: u32, a: c_int, b: c_int) -> R<bool> { unsafe {
        let mut ps = pasos(a > w as c_int || b > h as c_int);
        if ps.is_empty() { return Ok(false) }
        if self.repaso.is_none() { self.repaso = Some(self.armar_repaso()?) }
        let Some(r) = self.repaso.as_mut() else { return Ok(false) };
        ps.retain(|p| r.prog[p.0 as usize].0 != 0);
        let Some(fin) = ps.len().checked_sub(1) else { return Ok(false) };
        let como = Como::guardar()?;
        gl!("glActiveTexture" (c_uint); 0x84C0);
        gl!("glBindSampler" (c_uint, c_uint); 0, 0);
        if fin > 0 && r.tam != (w, h) { for m in &mut r.medio {
            if m.0 != 0 { gl!("glDeleteFramebuffers" (c_int, *const c_uint); 1, &m.0); gl!("glDeleteTextures" (c_int, *const c_uint); 1, &m.1) }
            *m = lienzo(w, h)?;
        } r.tam = (w, h) }
        gl!("glBindVertexArray" (c_uint); r.vao);
        let mut de = self.color;
        for (i, (p, v)) in ps.into_iter().enumerate() {
            let ((f, t), (a, b)) = if i == fin { ((destino, 0), (a, b)) } else { (r.medio[i & 1], (w as c_int, h as c_int)) };
            let (prog, du, dv) = r.prog[p as usize];
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA9, f);
            // Lo que había no importa: que la gráfica del celular no lo lea.
            if t != 0 && CELULAR { gl!("glInvalidateFramebuffer" (c_uint, c_int, *const c_uint); 0x8CA9, 1, &0x8CE0) }
            gl!("glViewport" (c_int, c_int, c_int, c_int); 0, 0, a, b);
            gl!("glUseProgram" (c_uint); prog);
            gl!("glBindTexture" (c_uint, c_uint); 0x0DE1, de);
            gl!("glUniform4f" (c_int, f32, f32, f32, f32); du, w as f32 / a as f32, h as f32 / b as f32, w as f32, h as f32);
            gl!("glUniform2f" (c_int, f32, f32); dv, v[0], v[1]);
            gl!("glDrawArrays" (c_uint, c_int, c_int); 4, 0, 3);
            de = t;
        }
        como.devolver()?;
        Ok(true)
    } }

    unsafe fn cambiar(&mut self) -> R<()> { unsafe {
        // 0x300E: el celular le quitó la gráfica a REX. No se puede seguir dibujando.
        if egl!("eglSwapBuffers" (P, P) -> c_uint; self.dpy, self.ventana) == 0 && egl!("eglGetError" () -> c_uint;) == 0x300E { self.perdida = true }
        Ok(())
    } }
    /// Deja la imagen del núcleo en `medias.imagen[cual]`, con su nitidez, y mira cómo se movió todo.
    unsafe fn captar(&mut self, w: u32, h: u32) -> R<()> { unsafe {
        if self.medias.as_ref().is_none_or(|m| (m.w, m.h) != (w, h)) {
            if let Some(m) = self.medias.take() { m.soltar()? }
            let como = Como::guardar()?;
            let m = medias::Medias::nueva(w, h);
            como.devolver()?;
            self.medias = Some(m?);
        }
        let mut m = self.medias.take().ok_or("")?;
        m.cual = 1 - m.cual;
        m.destino(m.imagen[m.cual])?;
        if !self.repasar(m.fbo, w, h, w as c_int, h as c_int)? {
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA8, FBO.load(SeqCst));
            gl!("glBlitFramebuffer" (c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint); 0, 0, w as c_int, h as c_int, 0, 0, w as c_int, h as c_int, 0x4000, 0x2600);
        }
        let como = Como::guardar()?;
        let r = m.mirar();
        como.devolver()?;
        m.hay = true;
        self.medias = Some(m);
        r
    } }
    /// Muestra la imagen del medio y deja la de verdad en la fila, para medio cuadro después. false = así no toca.
    unsafe fn con_medias(&mut self, w: u32, h: u32, a: c_int, b: c_int) -> R<bool> { unsafe {
        let hz = MEDIAS.load(SeqCst) as i64;
        let hora = crate::nucleo::hora();
        // Apagadas, cámara rápida o en pausa.
        if hz == 0 || hora == 0 || self.sin_medias {
            if self.espera != 0 { egl!("eglSwapInterval" (P, c_int) -> c_uint; self.dpy, 0); self.espera = 0 }
            if let Some(m) = self.medias.as_mut() { m.hay = false }
            self.hora = 0;
            return Ok(false);
        }
        // Cuánto dura cada imagen del juego: hay juegos que alternan entre 60 y 30.
        let d = hora - std::mem::replace(&mut self.hora, hora);
        let seguida = (8_000_000..75_000_000).contains(&d);
        if !seguida { if let Some(m) = self.medias.as_mut() { m.hay = false } }
        self.ritmo = if seguida && (d - self.ritmo).abs() * 4 < self.ritmo { (self.ritmo * 7 + d) / 8 } else { d };
        if let Err(e) = self.captar(w, h) { crate::nucleo::apuntar(&e); self.sin_medias = true; SIN_MEDIAS.store(true, SeqCst); return Ok(false) }
        let plan = plan(if seguida { self.ritmo as f64 * hz as f64 / 1e9 } else { 0.0 }, &mut self.fase);
        if self.espera == 0 { egl!("eglSwapInterval" (P, c_int) -> c_uint; self.dpy, 1); self.espera = 1 }
        let Some(m) = self.medias.take() else { return Ok(false) };
        for &(t, tras) in plan {
            if t < 1.0 {
                let como = Como::guardar()?;
                let r = m.pintar(0, t, a, b);
                como.devolver()?;
                r?;
            } else {
                gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA8, m.fbo);
                gl!("glFramebufferTexture2D" (c_uint, c_uint, c_uint, c_uint, c_int); 0x8CA8, 0x8CE0, 0x0DE1, m.imagen[m.cual], 0);
                gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA9, 0);
                gl!("glBlitFramebuffer" (c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint); 0, 0, w as c_int, h as c_int, 0, 0, a, b, 0x4000, 0x2601);
            }
            crate::nucleo::esperar_hora();
            let f = funcion(c"eglPresentationTimeANDROID".as_ptr());
            if !f.is_null() { std::mem::transmute::<P, unsafe extern "C" fn(P, P, i64) -> c_uint>(f)(self.dpy, self.ventana, hora + (self.ritmo as f64 * tras) as i64); }
            self.cambiar()?;
        }
        INVENTADAS.fetch_add(plan.len() as u32 - 1, SeqCst);
        self.medias = Some(m);
        gl!("glBindFramebuffer" (c_uint, c_uint); 0x8D40, FBO.load(SeqCst));
        Ok(true)
    } }
    /// Para las pruebas: una imagen RGB como si la hubiera pintado el núcleo.
    fn poner_rgb(&mut self, w: u32, h: u32, d: &[u8]) -> R<()> { unsafe {
        let v: Vec<u8> = (0..h as usize).rev().flat_map(|y| d[y * w as usize * 3..(y + 1) * w as usize * 3].chunks_exact(3).flat_map(|p| [p[0], p[1], p[2], 255])).collect();
        gl!("glBindTexture" (c_uint, c_uint); 0x0DE1, self.color);
        gl!("glTexSubImage2D" (c_uint, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint, *const u8); 0x0DE1, 0, 0, 0, w as c_int, h as c_int, 0x1908, 0x1401, v.as_ptr());
        Ok(())
    } }
    /// La imagen como saldría en una pantalla de a×b, con el repaso que esté puesto.
    pub fn probar_repaso(&mut self, w: u32, h: u32, d: &[u8], a: u32, b: u32) -> R<Vec<u8>> { self.poner_rgb(w, h, d)?; self.foto_a(w, h, a, b) }
    /// La imagen del medio entre dos RGB del mismo tamaño.
    pub fn probar_medias(&mut self, w: u32, h: u32, t: f32, dos: [&[u8]; 2]) -> R<Vec<u8>> {
        for d in dos { self.poner_rgb(w, h, d)?; unsafe { self.captar(w, h)?; } }
        unsafe {
            let m = self.medias.take().ok_or("")?;
            let r = m.pintar(FBO.load(SeqCst), t, w as c_int, h as c_int);
            self.medias = Some(m);
            r?;
        }
        self.foto(w, h)
    }

    /// Lleva a la pantalla lo que el núcleo acaba de pintar.
    pub fn mostrar(&mut self, w: u32, h: u32) -> R<()> {
        if self.ventana.is_null() { return Ok(()) }
        unsafe {
            // La ventana, del tamaño del juego: Android la estira gratis. Más grande que la pantalla no vale la pena.
            // Con el escalado de REX, del tamaño de la pantalla.
            let grande = escalar();
            if self.geo != (w, h, grande) {
                self.geo = (w, h, grande);
                let mut f = 0;
                egl!("eglGetConfigAttrib" (P, P, c_int, *mut c_int) -> c_uint; self.dpy, self.cfg, 0x302E, &mut f);
                medir_nativa(self.nativa, w, h, f, grande);
            }
            let (mut a, mut b) = (0, 0);
            egl!("eglQuerySurface" (P, P, c_int, *mut c_int) -> c_uint; self.dpy, self.ventana, 0x3057, &mut a);
            egl!("eglQuerySurface" (P, P, c_int, *mut c_int) -> c_uint; self.dpy, self.ventana, 0x3056, &mut b);
            gl!("glDisable" (c_uint); 0x0C11);
            if self.con_medias(w, h, a, b)? { return Ok(()) }
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA8, FBO.load(SeqCst));
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA9, 0);
            if !self.repasar(0, w, h, a, b)? { gl!("glBlitFramebuffer" (c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint); 0, 0, w as c_int, h as c_int, 0, 0, a, b, 0x4000, 0x2601); }
            // La profundidad ya no hace falta: así la gráfica no la escribe en la memoria.
            if CELULAR { gl!("glInvalidateFramebuffer" (c_uint, c_int, *const c_uint); 0x8CA8, 1, &0x821A) }
            crate::nucleo::esperar_hora();
            self.cambiar()?;
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8D40, FBO.load(SeqCst));
        }
        Ok(())
    }

    /// Un cuadro que el núcleo dibujó en la memoria (PS1): pasa a la imagen de la gráfica, y sale como los demás.
    pub fn subir(&mut self, c: &crate::nucleo::Cuadro) -> R<()> {
        self.medir(c.ancho as u32, c.alto as u32)?;
        let uno = if c.formato == 1 { 4 } else { 2 };
        // De abajo hacia arriba, como la quiere OpenGL.
        self.cuadro.clear();
        for y in (0..c.alto).rev() {
            let f = &c.datos[y * c.salto..][..c.ancho * uno];
            match c.formato {
                1 => self.cuadro.extend(f.chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], 255])),
                n => self.cuadro.extend(f.chunks_exact(2).flat_map(|p| {
                    let p = u16::from_le_bytes([p[0], p[1]]) as u32;
                    let cinco = |x: u32| ((x & 31) * 527 + 23 >> 6) as u8;
                    if n == 2 { [cinco(p >> 11), ((p >> 5 & 63) * 259 + 33 >> 6) as u8, cinco(p), 255] } else { [cinco(p >> 10), cinco(p >> 5), cinco(p), 255] }
                })),
            }
        }
        unsafe {
            gl!("glBindTexture" (c_uint, c_uint); 0x0DE1, self.color);
            gl!("glTexSubImage2D" (c_uint, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint, *const u8); 0x0DE1, 0, 0, 0, c.ancho as c_int, c.alto as c_int, 0x1908, 0x1401, self.cuadro.as_ptr());
            gl!("glBindTexture" (c_uint, c_uint); 0x0DE1, 0);
            if hay_luz() {
                let antes = Como::guardar()?;
                let f = std::mem::transmute::<usize, unsafe extern "C" fn(unsafe extern "C" fn(*const c_char) -> P, P, c_uint, c_int, c_int) -> c_int>(LUZ.load(SeqCst));
                let r = f(para_el_motor, MONTADAS.load(SeqCst) as P, self.color, c.ancho as c_int, c.alto as c_int);
                antes.devolver()?;
                gl!("glBindFramebuffer" (c_uint, c_uint); 0x8D40, FBO.load(SeqCst));
                if r < 0 { poner_luz(false); crate::nucleo::apuntar("la gráfica no pudo con los rayos de PS1") }
            }
        }
        Ok(())
    }

    /// El primer error de OpenGL pendiente (0 = ninguno).
    pub fn error(&self) -> u32 { (|| -> R<u32> { unsafe { Ok(gl!("glGetError" () -> c_uint;)) } })().unwrap_or(1) }

    /// La imagen en RGB, de arriba a abajo (pruebas y miniaturas).
    pub fn foto(&mut self, w: u32, h: u32) -> R<Vec<u8>> { self.foto_a(w, h, w, h) }
    /// La misma, como sale en una pantalla de a×b.
    pub fn foto_a(&mut self, w: u32, h: u32, a: u32, b: u32) -> R<Vec<u8>> {
        // Con el repaso, tal como sale en la pantalla.
        let (mut f, mut t) = (0, 0);
        if hay_repaso() || (a, b) != (w, h) { unsafe {
            (f, t) = lienzo(a, b)?;
            if !self.repasar(f, w, h, a as c_int, b as c_int)? {
                gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA8, FBO.load(SeqCst));
                gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA9, f);
                gl!("glBlitFramebuffer" (c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_int, c_uint, c_uint); 0, 0, w as c_int, h as c_int, 0, 0, a as c_int, b as c_int, 0x4000, 0x2601);
            }
        } }
        let (w, h) = (a, b);
        let de = if f != 0 { f } else { FBO.load(SeqCst) };
        let (w, h) = (w as usize, h as usize);
        let mut b = vec![0u8; w * h * 4];
        unsafe {
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8CA8, de);
            gl!("glBindBuffer" (c_uint, c_uint); 0x88EB, 0);
            gl!("glPixelStorei" (c_uint, c_int); 0x0D05, 4);
            gl!("glPixelStorei" (c_uint, c_int); 0x0D02, 0);
            gl!("glReadPixels" (c_int, c_int, c_int, c_int, c_uint, c_uint, *mut u8); 0, 0, w as c_int, h as c_int, 0x1908, 0x1401, b.as_mut_ptr());
            gl!("glBindFramebuffer" (c_uint, c_uint); 0x8D40, FBO.load(SeqCst));
            if f != 0 { gl!("glDeleteFramebuffers" (c_int, *const c_uint); 1, &f); gl!("glDeleteTextures" (c_int, *const c_uint); 1, &t) }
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
pub(crate) fn soltar_nativa(v: usize) {
    #[link(name = "android")]
    extern "C" { fn ANativeWindow_release(v: *mut c_void); }
    if v != 0 { unsafe { ANativeWindow_release(v as P) } }
}
#[cfg(target_os = "linux")]
pub(crate) fn soltar_nativa(v: usize) { crate::x11::soltar(v) }
#[cfg(not(any(target_os = "android", target_os = "linux")))]
pub(crate) fn soltar_nativa(_: usize) {}
/// PC: dónde va la imagen dentro de la ventana de REX Consola.
pub fn acomodar(x: i32, y: i32, w: i32, h: i32) {
    #[cfg(windows)]
    crate::wgl::acomodar(x, y, w, h);
    #[cfg(target_os = "linux")]
    crate::x11::acomodar(x, y, w, h);
    let _ = (x, y, w, h);
}
fn pantalla() -> P {
    #[cfg(target_os = "linux")]
    return crate::x11::pantalla();
    #[cfg(not(target_os = "linux"))]
    NADA
}
/// En Windows la hija la hace `wgl` al pedirle la superficie.
fn hija(v: usize) -> usize {
    #[cfg(target_os = "linux")]
    return crate::x11::hija(v);
    #[cfg(not(target_os = "linux"))]
    v
}
#[cfg(target_os = "android")]
fn medir_nativa(v: usize, w: u32, h: u32, f: c_int, grande: bool) {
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
        if cabe && !grande { ANativeWindow_setBuffersGeometry(v as P, w as i32, h as i32, f); }
    }
}
#[cfg(not(target_os = "android"))]
fn medir_nativa(_: usize, _: u32, _: u32, _: c_int, _: bool) {}

/// Con qué se dibuja: lo elige el jugador. Las dos hacen lo mismo.
pub enum Motor { Gl(Grafica), Vk(Box<crate::vulkan::Vulkan>) }
macro_rules! a_cual { ($yo:expr, $g:ident => $x:expr) => { match $yo { Motor::Gl($g) => $x, Motor::Vk($g) => $x } } }
impl Motor {
    pub fn nuevo(p: &Pedido, w: u32, h: u32) -> R<Self> {
        if p.tipo == VULKAN { return Ok(Motor::Vk(Box::new(crate::vulkan::Vulkan::nueva()?))) }
        Ok(Motor::Gl(Grafica::nueva(p, w, h)?))
    }
    /// En Vulkan las imágenes son del núcleo: él les cambia el tamaño.
    pub fn medir(&mut self, w: u32, h: u32) -> R<()> { if let Motor::Gl(g) = self { g.medir(w, h) } else { Ok(()) } }
    pub fn subir(&mut self, c: &crate::nucleo::Cuadro) -> R<()> { if let Motor::Gl(g) = self { g.subir(c) } else { Ok(()) } }
    pub fn mostrar(&mut self, w: u32, h: u32) -> R<()> { a_cual!(self, g => g.mostrar(w, h)) }
    pub fn foto(&mut self, w: u32, h: u32) -> R<Vec<u8>> { a_cual!(self, g => g.foto_a(w, h, w, h)) }
    pub fn foto_a(&mut self, w: u32, h: u32, a: u32, b: u32) -> R<Vec<u8>> { a_cual!(self, g => g.foto_a(w, h, a, b)) }
    /// Para las pruebas: la imagen inventada entre las dos últimas.
    pub fn foto_del_medio(&mut self) -> R<Vec<u8>> { if let Motor::Vk(g) = self { g.foto_del_medio() } else { Err("Solo en Vulkan".into()) } }
    pub fn revisar_ventana(&mut self) -> R<()> { a_cual!(self, g => g.revisar_ventana()) }
    pub fn error(&self) -> u32 { if let Motor::Gl(g) = self { g.error() } else { 0 } }
    pub fn perdida(&self) -> bool { a_cual!(self, g => g.perdida) }
}

#[cfg(test)]
mod pruebas_plan {
    #[test]
    fn el_serrucho_se_quita_antes_de_agrandar() {
        use super::{pasos, poner_limpieza, poner_repaso, Paso::*};
        let hace = |b, e, n, crece| { poner_limpieza(b, e); poner_repaso(n, false); pasos(crece).into_iter().map(|p| p.0).collect::<Vec<_>>() };
        assert_eq!(hace(1, true, 50, true), [Bordes, Punto, Escala]);
        assert_eq!(hace(2, true, 0, false), [Bordes]);
        assert_eq!(hace(1, false, 0, true), [Bordes, Punto]);
        assert_eq!(hace(0, true, 0, true), [Escala]);
        assert_eq!(hace(0, false, 0, true), []);
    }
    #[test]
    fn imagenes_parejas_segun_la_pantalla() {
        // (FPS del juego, Hz de la pantalla) → cuántas se ven por segundo; si no caben el doble o 1,5, no se inventa.
        for (fps, hz, ven) in [(60, 60, 60), (60, 90, 90), (60, 120, 120), (30, 60, 60), (30, 90, 90), (30, 120, 60), (60, 144, 120), (50, 60, 50)] {
            let (mut fase, mut horas) = (false, vec![]);
            for i in 0..fps * 2 { for (t, tras) in super::plan(hz as f64 / fps as f64, &mut fase) { horas.push((i as f64 + tras, i as f64 - 1.0 + *t as f64)) } }
            assert_eq!(horas.len(), ven * 2, "{fps} en {hz}");
            // Cada imagen sale igual de separada de la anterior, y muestra justo lo que va en ese momento.
            for h in horas.windows(2) { let paso = fps as f64 / ven as f64; for d in [h[1].0 - h[0].0, h[1].1 - h[0].1] { assert!((d - paso).abs() < 1e-3, "{fps} en {hz}: {h:?}") } }
        }
    }
}
