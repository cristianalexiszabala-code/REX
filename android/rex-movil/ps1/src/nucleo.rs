//! El núcleo libretro y la partida abierta. Todo se llama desde un solo hilo (el del juego); los estáticos
//! existen porque las devoluciones de libretro no llevan ningún dato propio. Firmado: CAZU
use crate::vivo::{self, Consola};
use crate::{archivos, grafica, memoria, opciones, partidas};
use libloading::Library;
use serde::Deserialize;
use std::collections::HashMap;
use std::ffi::{c_char, c_uint, c_void, CStr, CString};
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Un cuadro tal como lo da el núcleo. `formato`: 0 = 0RGB1555, 1 = XRGB8888, 2 = RGB565.
pub struct Cuadro<'a> { pub datos: &'a [u8], pub ancho: usize, pub alto: usize, pub salto: usize, pub formato: u32 }
type Pintor = Box<dyn FnMut(Cuadro) + Send>;

#[derive(Default)]
struct Estado {
    formato: u32,
    sonido: Vec<i16>,
    botones: u16,
    palancas: [i16; 4],
    /// Jugador 2 (PS1): botones y palancas.
    segundo: (u16, [i16; 4]),
    /// Play! pide siempre una imagen de 5120×3584 (150 MB): basta la de la resolución elegida.
    imagen: Option<(u32, u32)>,
    opciones: HashMap<String, CString>,
    opciones_nuevas: bool,
    /// Cámara rápida. PPSSPP se frena solo a 60 y solo la pregunta con «force_lag_sync» encendido.
    rapido: bool,
    apagar_rapido: u8,
    sistema: CString,
    guardados: CString,
    aviso: Option<String>,
    av: Option<Av>,
    ocupacion: Option<unsafe extern "C" fn(bool, c_uint, bool)>,
    discos: Option<Discos>,
    pide_grafica: Option<grafica::Pedido>,
    /// El jugador eligió Vulkan y este celular lo tiene.
    vulkan: bool,
    /// Tamaño del último cuadro dibujado con la gráfica, y cuántos van.
    pintado: (u32, u32, u64),
    se_cerro: bool,
}
static ESTADO: Mutex<Option<Estado>> = Mutex::new(None);
static PINTOR: Mutex<Option<Pintor>> = Mutex::new(None);
/// Solo en los núcleos que dibujan con la gráfica (PSP y PS2): lo que pidieron, y ya montado.
static GRAFICA: Mutex<Option<grafica::Motor>> = Mutex::new(None);
fn con_grafica<R>(f: impl FnOnce(&mut grafica::Motor) -> R) -> Option<R> { GRAFICA.lock().unwrap_or_else(|e| e.into_inner()).as_mut().map(f) }

fn con<R>(f: impl FnOnce(&mut Estado) -> R) -> Option<R> {
    ESTADO.lock().unwrap_or_else(|e| e.into_inner()).as_mut().map(f)
}
pub fn poner_pintor(p: Option<Pintor>) { *PINTOR.lock().unwrap_or_else(|e| e.into_inner()) = p }

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Geometria { ancho: c_uint, alto: c_uint, ancho_max: c_uint, alto_max: c_uint, aspecto: f32 }
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Av { geo: Geometria, fps: f64, hz: f64 }
#[repr(C)]
struct Info { nombre: *const c_char, version: *const c_char, extensiones: *const c_char, ruta: bool, zip: bool }
#[repr(C)]
struct Juego { ruta: *const c_char, datos: *const c_void, tam: usize, meta: *const c_char }
#[repr(C)]
struct Variable { clave: *const c_char, valor: *const c_char }
#[repr(C)]
struct VfsInfo { version: u32, vfs: *const archivos::Vfs }
#[repr(C)]
#[derive(Clone, Copy)]
struct Discos {
    expulsar: unsafe extern "C" fn(bool) -> bool,
    _expulsado: unsafe extern "C" fn() -> bool,
    cual: unsafe extern "C" fn() -> c_uint,
    poner: unsafe extern "C" fn(c_uint) -> bool,
    cuantos: unsafe extern "C" fn() -> c_uint,
}

/// Una línea en el registro de Android (o en la consola), para saber qué pasó en un celular.
pub fn apuntar(t: &str) {
    #[cfg(target_os = "android")]
    if let Ok(t) = CString::new(t) {
        #[link(name = "log")]
        unsafe extern "C" { fn __android_log_write(n: i32, etiqueta: *const c_char, t: *const c_char) -> i32; }
        unsafe { __android_log_write(4, c"rex".as_ptr(), t.as_ptr()); }
    }
    #[cfg(not(target_os = "android"))]
    eprintln!("rex: {t}");
}
/// Lo que el núcleo cuenta (GET_LOG_INTERFACE). C lo llama con argumentos variables: aquí se reciben los enteros y
/// los textos, que en 64 bits llegan en registros; los decimales salen mal, pero no molestan.
unsafe extern "C" fn cuenta(nivel: c_uint, f: *const c_char, a: usize, b: usize, c: usize, d: usize) {
    if nivel < 2 || f.is_null() { return }
    // PCSX2 lo cuenta todo como «%.*s»: largo y texto.
    if let Some(i) = unsafe { CStr::from_ptr(f) }.to_str().ok().filter(|t| t.trim_end().ends_with("%.*s") && t.matches('%').count() == 1 && b != 0) {
        let t = unsafe { std::slice::from_raw_parts(b as *const u8, (a as c_uint as usize).min(4096)) };
        return apuntar(&i.trim_end().replace("%.*s", String::from_utf8_lossy(t).trim_end()));
    }
    // Más de cuatro datos llegan por otro lado: leerlos aquí sería leer basura.
    let dice = unsafe { CStr::from_ptr(f) }.to_bytes();
    let datos = dice.iter().filter(|x| **x == b'%').count() as isize - 2 * dice.windows(2).filter(|x| x == b"%%").count() as isize;
    if datos > 4 || dice.contains(&b'*') { return apuntar(&String::from_utf8_lossy(dice)) }
    let mut t = [0u8; 512];
    unsafe { libc::snprintf(t.as_mut_ptr() as _, t.len(), f, a, b, c, d); }
    let t = String::from_utf8_lossy(CStr::from_bytes_until_nul(&t).map_or(b"", |x| x.to_bytes())).trim().to_string();
    if !t.is_empty() { apuntar(&t) }
}
/// La máquina de Java del proceso: Play! la pide en Android para sus hilos y sin ella se cae.
static JAVA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn poner_java(vm: usize) { JAVA.store(vm, std::sync::atomic::Ordering::SeqCst) }

const EXPERIMENTAL: c_uint = 0x10000;

unsafe extern "C" fn entorno(cmd: c_uint, d: *mut c_void) -> bool {
    // Algunas órdenes son solo preguntas y llegan con el puntero vacío.
    if cmd == 51 | EXPERIMENTAL { return true } // GET_INPUT_BITMASKS
    if cmd == 7 { return con(|e| e.se_cerro = true).is_some() } // SHUTDOWN: viene sin nada más
    if d.is_null() { return cmd == 62 && con(|e| e.ocupacion = None).is_some() }
    unsafe {
        match cmd {
            3 => { *(d as *mut bool) = true; true } // GET_CAN_DUPE
            6 => con(|e| e.aviso = texto(*(d as *const *const c_char))).is_some(), // SET_MESSAGE
            9 => con(|e| *(d as *mut *const c_char) = e.sistema.as_ptr()).is_some(),
            31 => con(|e| *(d as *mut *const c_char) = e.guardados.as_ptr()).is_some(),
            14 => { // SET_HW_RENDER
                let p = &mut *(d as *mut grafica::Pedido);
                let quiere = con(|e| e.vulkan).unwrap_or(false);
                if if quiere { p.tipo != grafica::VULKAN } else { !grafica::sirve(p.tipo) } { return false }
                grafica::completar(p);
                con(|e| e.pide_grafica = Some(*p)).is_some()
            }
            x if x == 43 | EXPERIMENTAL => { crate::vulkan::poner_trato(d as *const crate::vulkan::Trato); true } // …NEGOTIATION_INTERFACE
            x if x == 41 | EXPERIMENTAL => { let m = crate::vulkan::mesa(); *(d as *mut *const c_void) = m; !m.is_null() } // GET_HW_RENDER_INTERFACE
            56 => { *(d as *mut c_uint) = if con(|e| e.vulkan).unwrap_or(false) { grafica::VULKAN } else { grafica::PREFERIDO }; true } // GET_PREFERRED_HW_RENDER
            10 => { let f = *(d as *const c_uint); f <= 2 && con(|e| e.formato = f).is_some() } // SET_PIXEL_FORMAT
            13 => con(|e| e.discos = Some(*(d as *const Discos))).is_some(),
            15 => con(|e| { // GET_VARIABLE
                let v = &mut *(d as *mut Variable);
                let k = texto(v.clave).unwrap_or_default();
                match e.opciones.get(&k) { Some(x) => { v.valor = x.as_ptr(); true } None => false }
            }).unwrap_or(false),
            17 => con(|e| *(d as *mut bool) = std::mem::take(&mut e.opciones_nuevas)).is_some(),
            32 => { // SET_SYSTEM_AV_INFO
                let a = *(d as *const Av);
                let (w, h) = con(|e| e.imagen).flatten().unwrap_or((a.geo.ancho_max, a.geo.alto_max));
                con_grafica(|g| g.medir(w, h));
                con(|e| e.av = Some(a)).is_some()
            }
            37 => con(|e| if let Some(a) = &mut e.av { a.geo = *(d as *const Geometria) }).is_some(),
            62 => con(|e| e.ocupacion = *(d as *const Option<unsafe extern "C" fn(bool, c_uint, bool)>)).is_some(),
            x if x == 49 | EXPERIMENTAL => con(|e| *(d as *mut bool) = e.rapido).is_some(), // GET_FASTFORWARDING
            27 if cfg!(target_pointer_width = "64") => { *(d as *mut unsafe extern "C" fn(c_uint, *const c_char, usize, usize, usize, usize)) = cuenta; true } // GET_LOG_INTERFACE
            63 => true, // SET_MINIMUM_AUDIO_LATENCY: el sonido ya va holgado
            x if x == 45 | EXPERIMENTAL => { // GET_VFS_INTERFACE
                let v = &mut *(d as *mut VfsInfo);
                if v.version > 3 { return false }
                v.version = 3;
                v.vfs = &archivos::VFS;
                true
            }
            _ => false,
        }
    }
}
fn texto(p: *const c_char) -> Option<String> {
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
}
unsafe extern "C" fn video(d: *const c_void, w: c_uint, h: c_uint, salto: usize) {
    if d.is_null() && SIN_IMAGEN_CARGA.load(Relaxed) { FORZADOS.fetch_add(1, Relaxed); }
    if d.is_null() || w == 0 || h == 0 { return } // cuadro saltado o repetido
    if d as isize == -1 { // RETRO_HW_FRAME_BUFFER_VALID: está en la imagen de la gráfica
        if let Some(Err(m)) = con_grafica(|g| g.mostrar(w, h)) {
            static YA: std::sync::Once = std::sync::Once::new();
            YA.call_once(|| apuntar(&format!("no pude mostrar: {m}")));
        }
        con(|e| e.pintado = (w, h, e.pintado.2 + 1));
        return;
    }
    let formato = con(|e| { e.pintado.2 += 1; e.formato }).unwrap_or(2);
    let (ancho, alto) = (w as usize, h as usize);
    let largo = salto * (alto - 1) + ancho * if formato == 1 { 4 } else { 2 };
    let datos = unsafe { std::slice::from_raw_parts(d as *const u8, largo) };
    // En el PC también esto lo muestra la gráfica: escala bien, y con nitidez e imágenes intermedias.
    let c = Cuadro { datos, ancho, alto, salto, formato };
    if let Some(r) = con_grafica(|g| g.subir(&c).and_then(|_| g.mostrar(w, h))) {
        if let Err(m) = r { apuntar(&format!("no pude mostrar: {m}")) }
        con(|e| (e.pintado.0, e.pintado.1) = (w, h));
        return;
    }
    if let Some(p) = PINTOR.lock().unwrap_or_else(|e| e.into_inner()).as_mut() { p(c) }
}
unsafe extern "C" fn sonido_uno(l: i16, r: i16) { con(|e| e.sonido.extend_from_slice(&[l, r])); }
pub(crate) unsafe extern "C" fn sonido_lote(d: *const i16, n: usize) -> usize {
    if !d.is_null() { con(|e| e.sonido.extend_from_slice(unsafe { std::slice::from_raw_parts(d, n * 2) })); }
    n
}
unsafe extern "C" fn leer_mandos() {}
unsafe extern "C" fn mando(puerto: c_uint, disp: c_uint, indice: c_uint, id: c_uint) -> i16 {
    if puerto > 1 { return 0 }
    con(|e| {
        let (b, p) = if puerto == 0 { (e.botones, e.palancas) } else { e.segundo };
        match disp & 0xFF {
            1 if id == 256 => b as i16,
            1 if id < 16 => (b >> id & 1) as i16,
            5 if indice < 2 && id < 2 => p[(indice * 2 + id) as usize],
            _ => 0,
        }
    }).unwrap_or(0)
}

/// PPSSPP lee sus ajustes propios de «/ppsspp.ini», donde Android no deja escribir. Al bajarlo se cambia ese
/// nombre por otro del mismo largo que apunta a un archivo de REX ya abierto (el descriptor 999).
const INI: &[u8; 12] = b"\0ppsspp.ini\0";
const INI_REX: &[u8; 12] = b"\0dev/fd/999\0";
pub fn preparar_psp(so: &mut [u8]) -> bool {
    let l: Vec<usize> = (0..so.len().saturating_sub(12)).filter(|i| so[*i] == 0 && so[*i..].starts_with(INI)).collect();
    if l.len() != 1 { return false }
    so[l[0]..l[0] + 12].copy_from_slice(INI_REX);
    true
}
/// Las partidas sin cifrar: así REX puede enseñarlas y cambiarlas, y siguen sirviendo en PPSSPP.
fn ajustes_psp(datos: &Path) {
    let f = datos.join("ppsspp.ini");
    if std::fs::write(&f, "[SystemParam]\nEncryptSave = False\n").is_err() { return }
    #[cfg(unix)]
    if let Ok(f) = File::open(&f) {
        use std::os::fd::AsRawFd;
        unsafe { if libc::fcntl(999, libc::F_GETFD) < 0 { libc::dup2(f.as_raw_fd(), 999); } }
    }
}

/// Lo que REX le hace a la imagen ya dibujada; el núcleo no se entera.
fn repaso(c: Consola, ops: &HashMap<String, String>) {
    // En el PC, PS1 también pasa por la gráfica.
    let pre = opciones::prefijo(c);
    let x = |k: &str| ops.get(&format!("{pre}_rex_{k}")).map_or("", |x| x.as_str());
    grafica::poner_repaso(x("nitidez").parse().unwrap_or(0), x("vivos") == "enabled");
    grafica::poner_limpieza(x("bordes").parse().unwrap_or(0), x("escalado") == "enabled");
    grafica::poner_medias(x("medias") == "enabled");
    grafica::poner_luz(c == Consola::Ps1 && ["luz", "reflejos", "detalle"].iter().any(|k| !matches!(x(k), "" | "0")));
}
fn imagen_ps2(ops: &HashMap<String, String>) -> Option<(u32, u32)> {
    let m: u32 = ops.get("play_res_multi").or_else(|| ops.get("pcsx2_upscale_multiplier"))?.trim_end_matches('x').parse().ok()?;
    Some((704 * m, 576 * m))
}

/// Lo que manda la página para abrir un juego.
#[derive(Deserialize)]
pub struct Pedido {
    pub nucleo: PathBuf,
    /// Carpeta de datos de PS1 en la app (bios/, partidas/, rapidas/, trucos/).
    pub datos: PathBuf,
    /// Dónde van las partidas rápidas si no es en «rapidas»: las de un motor de PSP no abren en el otro.
    #[serde(default)]
    pub rapidas: String,
    pub id: String,
    /// «ps1» (de fábrica), «psp» o «ps2».
    #[serde(default)]
    pub consola: String,
    /// Nombre del archivo que se abre (.cue, .chd, .pbp, .m3u…).
    pub principal: String,
    /// En el PC no hay descriptores: el núcleo abre el juego por su ruta de siempre.
    #[serde(default)]
    pub ruta: Option<PathBuf>,
    /// Cómo se llama el juego para la gente.
    #[serde(default)]
    pub titulo: String,
    #[serde(default)]
    pub calidad: String,
    #[serde(default)]
    pub ajustes: HashMap<String, String>,
}

type Nada = unsafe extern "C" fn();
pub struct Partida {
    lib: Library,
    correr: Nada,
    p: Pedido,
    tarjeta: partidas::Tarjeta,
    carpetas: Option<partidas::Carpetas>,
    pub buscador: crate::vivo::Buscador,
    atras: crate::atras::Atras,
    /// Jugando con amigos; si además es el que invita, contesta a quien busque.
    con_amigos: bool,
    _invito: Option<crate::amigos::Invito>,
    trucos: Vec<memoria::Truco>,
    activos: Vec<Vec<(u32, u16)>>,
    /// En PSP y PS2 los códigos son de otro tipo (CWCheat y PNACH).
    activos_otros: Vec<vivo::Codigo>,
    cuadros: std::cell::Cell<u32>,
    saltar: bool,
    sono: std::cell::Cell<bool>,
    escribe: std::cell::Cell<Option<std::thread::JoinHandle<Result<(), String>>>>,
    vueltas: std::cell::Cell<u32>,
    pub consola: Consola,
    /// PS2 con Play!, el nuestro o el de siempre: varias mañas son solo de él.
    play: bool,
    /// Play! tal como lo publica libretro: lo que el nuestro ya resuelve por dentro, aquí se hace desde afuera.
    enganchado: bool,
    _ruta: CString,
}

macro_rules! f { ($l:expr, $n:literal, $t:ty) => {
    *$l.get::<$t>(concat!($n, "\0").as_bytes()).map_err(|e| format!("El núcleo no sirve ({}): {e}", $n))?
}}

/// Cuándo mostrar la imagen que se está haciendo (reloj monótono, en ns; 0 = ya).
static HORA: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
static DORMIDO: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// Devuelve cuánto se esperó desde la vez anterior.
pub fn poner_hora(ns: i64) -> i64 { HORA.store(ns, std::sync::atomic::Ordering::Relaxed); DORMIDO.swap(0, std::sync::atomic::Ordering::Relaxed) }
/// Sin hora = cámara rápida: no hay que esperar a la pantalla.
pub fn hora() -> i64 { HORA.load(std::sync::atomic::Ordering::Relaxed) }
pub fn sin_hora() -> bool { hora() == 0 }
/// Se llama justo antes de mostrar: Android saca el sonido en bloques de 20 ms, y si la imagen lo sigue, salen
/// dos cuadros en el mismo refresco y uno no se ve.
pub fn esperar_hora() {
    let h = HORA.swap(0, std::sync::atomic::Ordering::Relaxed);
    if h == 0 { return }
    let falta = h - ns();
    if falta > 0 {
        let falta = falta.min(100_000_000);
        std::thread::sleep(std::time::Duration::from_nanos(falta as u64));
        DORMIDO.fetch_add(falta, std::sync::atomic::Ordering::Relaxed);
    }
}

/// La máquina de Play! (CPS2VM), para poder hablarle desde REX.
pub static MAQUINA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Desde cuándo está Play! haciendo el cuadro (ns, 0 = no está).
static DENTRO: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(0);
/// Cuántas veces hubo que pedirle que repitiera la imagen.
pub static FORZADOS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// Con nuestro Play!, un cuadro sin imagen es que el juego está cargando. En PSP es un cuadro saltado y no cuenta.
static SIN_IMAGEN_CARGA: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static VIGILA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
use std::sync::atomic::Ordering::Relaxed;
use crate::sistema::ns;
/// Mientras un juego de PS2 carga no toca la imagen, y Play! no vuelve hasta que la toca: REX quedaba sin sonido,
/// sin menú y sin botones. Tras 40 ms se le pide que muestre otra vez la última.
fn vigilar_ps2(lib: &Library) {
    let (Ok(gs), Ok(flip)) = (unsafe { lib.get::<unsafe extern "C" fn(*mut c_void) -> *mut c_void>(b"_ZN6CPS2VM12GetGSHandlerEv\0") },
        unsafe { lib.get::<unsafe extern "C" fn(*mut c_void, c_uint)>(b"_ZN10CGSHandler4FlipEj\0") }) else { return };
    let (gs, flip) = (*gs, *flip);
    let yo = VIGILA.fetch_add(1, Relaxed) + 1;
    let h = std::thread::spawn(move || while VIGILA.load(Relaxed) == yo {
        std::thread::sleep(std::time::Duration::from_millis(10));
        let d = DENTRO.load(Relaxed);
        if d == 0 || ns() - d < 40_000_000 || DENTRO.compare_exchange(d, ns(), Relaxed, Relaxed).is_err() { continue }
        unsafe { let v = MAQUINA.load(Relaxed) as *mut c_void; if !v.is_null() { let g = gs(v); if !g.is_null() { FORZADOS.fetch_add(1, Relaxed); flip(g, 2) } } }
    });
    *VIGIA.lock().unwrap_or_else(|e| e.into_inner()) = Some(h);
}
static VIGIA: Mutex<Option<std::thread::JoinHandle<()>>> = Mutex::new(None);
/// Antes de cerrar el juego: el vigilante no puede quedar hablándole a una máquina que ya no existe.
fn no_vigilar() {
    VIGILA.fetch_add(1, Relaxed);
    if let Some(h) = VIGIA.lock().unwrap_or_else(|e| e.into_inner()).take() { let _ = h.join(); }
    MAQUINA.store(0, Relaxed);
}

impl Partida {
    pub fn abrir(mut p: Pedido, mut lista: Vec<(String, File)>) -> Result<Self, String> {
        // Play! conoce el disco por el apellido del archivo y con otro se cierra de golpe, aunque adentro sea un .iso.
        let play = p.consola == "ps2" && !opciones::es_pcsx2(&p.nucleo);
        let enganchado = play && !opciones::es_play_rex(&p.nucleo);
        opciones::motor_ps2(p.consola == "ps2" && !play);
        if play && [".bin", ".img"].iter().any(|x| p.principal.to_lowercase().ends_with(x)) {
            for (n, _) in lista.iter_mut().filter(|x| x.0 == p.principal) { n.push_str(".iso") }
            p.principal.push_str(".iso");
        }
        let dir = |s: &str| { let d = p.datos.join(s); let _ = std::fs::create_dir_all(&d); d };
        let cs = |p: &Path| CString::new(p.to_string_lossy().as_bytes()).unwrap_or_default();
        archivos::poner(lista);
        if !opciones::seguro(&p.ajustes) { archivos::a_la_memoria(); }
        let consola = Consola::de(if p.consola.is_empty() { "ps1" } else { &p.consola })?;
        let ops = opciones::al_momento(opciones::para_nucleo(consola, &p.calidad, &p.ajustes), false);
        repaso(consola, &ops);
        let vulkan = consola == Consola::Psp && ops.get("ppsspp_rex_grafica").is_some_and(|x| x == "vulkan") && {
            let si = crate::vulkan::sirve();
            if !si { apuntar("este aparato no tiene Vulkan: va con OpenGL") }
            si
        };
        if consola == Consola::Psp { ajustes_psp(&p.datos) }
        *ESTADO.lock().unwrap_or_else(|e| e.into_inner()) = Some(Estado {
            formato: 0, sistema: cs(&dir("bios")), guardados: cs(&dir("nucleo")),
            imagen: imagen_ps2(&ops),
            vulkan,
            opciones: ops.iter().filter_map(|(k, v)| Some((k.clone(), CString::new(v.as_str()).ok()?))).collect(),
            ..Default::default()
        });
        let ruta = CString::new(p.ruta.as_ref().map_or_else(|| format!("{}{}", archivos::RAIZ, p.principal), |r| r.to_string_lossy().into_owned())).map_err(|e| e.to_string())?;
        SIN_IMAGEN_CARGA.store(play && !enganchado, Relaxed);
        if play && !enganchado {
            // Las partidas siguen donde siempre: se puede cambiar de motor sin perder nada.
            let _ = std::fs::remove_file(p.datos.join("ultimo.txt"));
            std::env::set_var("REX_PS2_DATOS", dir("nucleo/Play Data Files"));
            if let Ok(r) = CString::new(p.datos.join("ultimo.txt").to_string_lossy().as_bytes()) { con(|e| e.opciones.insert("play_rex_aviso".into(), r)); }
        }
        let lib = unsafe { Library::new(&p.nucleo) }.map_err(|e| format!("No pude abrir el emulador: {e}"))?;
        if enganchado {
            // Play! guarda su tarjeta de memoria en esta carpeta y abre el juego por su ruta.
            if cfg!(target_os = "android") { std::env::set_var("EXTERNAL_STORAGE", dir("nucleo")) } else { std::env::set_var("XDG_DATA_HOME", dir("nucleo")) }
            // Lo que Play! solo lee de su archivo de ajustes. El idioma de fábrica es japonés.
            let ruta = |s: &str| p.datos.join("nucleo/Play Data Files").join(s);
            let xml = format!("<Config>\n\t<Preference Name=\"system.language\" Type=\"integer\" Value=\"{}\" />\n\t<Preference Name=\"renderer.widescreen\" Type=\"boolean\" Value=\"{}\" />\n\t<Preference Name=\"audio.spublockcount\" Type=\"integer\" Value=\"8\" />\n</Config>\n", ops["play_language"], ops["play_widescreen"]);
            partidas::escribir(&ruta("config.xml"), xml.as_bytes())?;
            let n = p.nucleo.file_name().unwrap_or_default().to_string_lossy();
            #[cfg(any(target_os = "android", target_os = "linux"))]
            let puesto = unsafe {
                let escala = match ops["play_ee_velocidad"].as_str() { "3/4" => (3, 4), "1/2" => (1, 2), _ => (1, 1) };
                if let (Ok(a), Ok(b)) = (lib.get::<crate::enganche::Recargar>(b"_ZN6CPS2VM20ReloadFrameRateLimitEv\0"), lib.get::<crate::enganche::PonerEscala>(b"_ZN6CPS2VM19SetEeFrequencyScaleEjj\0")) {
                    crate::enganche::escala(*a, *b, escala);
                }
                crate::enganche::avisar_en(p.datos.join("ultimo.txt"));
                if let Some(Some(f)) = archivos::del_juego(&format!("{}{}", archivos::RAIZ, p.principal)) { crate::enganche::segunda_capa(&f); }
                crate::enganche::poner(&n) > 0
            };
            #[cfg(not(any(target_os = "android", target_os = "linux")))]
            let puesto = !n.is_empty() && false;
            if !puesto { return Err("Este celular no deja abrir juegos de PS2 dentro de REX".into()) }
        }
        if let Ok(f) = unsafe { lib.get::<unsafe extern "C" fn(usize)>(b"_ZN9Framework7CJavaVM9SetJavaVMEP7_JavaVM\0") } { unsafe { f(JAVA.load(std::sync::atomic::Ordering::SeqCst)) } }
        let correr = unsafe {
            f!(lib, "retro_set_environment", unsafe extern "C" fn(unsafe extern "C" fn(c_uint, *mut c_void) -> bool))(entorno);
            f!(lib, "retro_set_video_refresh", unsafe extern "C" fn(unsafe extern "C" fn(*const c_void, c_uint, c_uint, usize)))(video);
            f!(lib, "retro_set_audio_sample", unsafe extern "C" fn(unsafe extern "C" fn(i16, i16)))(sonido_uno);
            f!(lib, "retro_set_audio_sample_batch", unsafe extern "C" fn(unsafe extern "C" fn(*const i16, usize) -> usize))(sonido_lote);
            f!(lib, "retro_set_input_poll", unsafe extern "C" fn(Nada))(leer_mandos);
            f!(lib, "retro_set_input_state", unsafe extern "C" fn(unsafe extern "C" fn(c_uint, c_uint, c_uint, c_uint) -> i16))(mando);
            f!(lib, "retro_init", Nada)();
            let mut i: Info = std::mem::zeroed();
            f!(lib, "retro_get_system_info", unsafe extern "C" fn(*mut Info))(&mut i);
            f!(lib, "retro_run", Nada)
        };
        grafica::LUZ.store(unsafe { lib.get::<Nada>(b"retro_rex_luz\0") }.map_or(0, |f| *f as usize), std::sync::atomic::Ordering::SeqCst);
        let j = Juego { ruta: ruta.as_ptr(), datos: std::ptr::null(), tam: 0, meta: std::ptr::null() };
        unsafe {
            if !f!(lib, "retro_load_game", unsafe extern "C" fn(*const Juego) -> bool)(&j) {
                f!(lib, "retro_deinit", Nada)();
                let a = con(|e| e.aviso.take()).flatten().map(|a| format!(" ({a})")).unwrap_or_default();
                return Err(format!("El juego no abrió{a}. Revisa que esté completo: un .cue necesita sus archivos .bin en la misma carpeta."));
            }
            let mut av = Av::default();
            f!(lib, "retro_get_system_av_info", unsafe extern "C" fn(*mut Av))(&mut av);
            con(|e| e.av = Some(av));
        }
        if let Some(q) = con(|e| e.pide_grafica).flatten() {
            let g = con(|e| e.av).flatten().unwrap_or_default().geo;
            let (w, h) = con(|e| e.imagen).flatten().unwrap_or((g.ancho_max.max(g.ancho), g.alto_max.max(g.alto)));
            let montada = grafica::Motor::nuevo(&q, w, h);
            match montada {
                Ok(g) => { *GRAFICA.lock().unwrap_or_else(|e| e.into_inner()) = Some(g); if let Some(f) = q.listo { unsafe { f() } } }
                Err(e) => { unsafe { f!(lib, "retro_unload_game", Nada)(); f!(lib, "retro_deinit", Nada)() } return Err(e) }
            }
        }
        let tarjeta = partidas::Tarjeta::nueva(&dir("partidas"), &p.id);
        let carpetas = match consola {
            Consola::Psp => Some("nucleo/PSP/SAVEDATA"),
            // La tarjeta de memoria de PS2 es una carpeta: cada partida, otra carpeta adentro.
            Consola::Ps2 if play => ["nucleo/Play Data Files/vfs/mc0", "nucleo/vfs/mc0"].into_iter().find(|d| p.datos.join(d).is_dir()).or(Some("nucleo/Play Data Files/vfs/mc0")),
            _ => None,
        }.map(|d| partidas::Carpetas::nueva(p.datos.join(d), p.datos.join("partidas/copias")));
        if enganchado { vigilar_ps2(&lib) }
        let con_amigos = ops.contains_key("ppsspp_enable_wlan");
        let _invito = p.ajustes.get("rex_amigos").filter(|_| con_amigos).and_then(|x| x.strip_prefix("anfitrion:")?.parse().ok()).and_then(|ip| crate::amigos::Invito::nuevo(ip, &p.titulo).map_err(|e| apuntar(&format!("invitar: {e}"))).ok());
        let mut yo = Partida { lib, correr, p, tarjeta, carpetas, buscador: Default::default(), atras: Default::default(), con_amigos, _invito, trucos: vec![], activos: vec![], activos_otros: vec![], cuadros: Default::default(), saltar: false, sono: Default::default(), escribe: Default::default(), vueltas: Default::default(), consola, play, enganchado, _ruta: ruta };
        if let Some(m) = yo.zona(0) { yo.tarjeta.cargar(m) }
        yo.trucos = std::fs::read(yo.ruta_trucos()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        yo.activar();
        Ok(yo)
    }

    /// 0 = tarjeta de memoria, 2 = memoria del juego. La memoria es del núcleo, vive tanto como `self.lib`.
    fn zona(&self, cual: c_uint) -> Option<&'static mut [u8]> {
        unsafe {
            let d = self.lib.get::<unsafe extern "C" fn(c_uint) -> *mut u8>(b"retro_get_memory_data\0").ok()?(cual);
            let n = self.lib.get::<unsafe extern "C" fn(c_uint) -> usize>(b"retro_get_memory_size\0").ok()?(cual);
            (!d.is_null() && n > 0).then(|| std::slice::from_raw_parts_mut(d, n))
        }
    }
    pub fn ram(&self) -> Result<vivo::RamDe<'static>, String> {
        let r = self.zona(2).ok_or("El juego todavía no arranca")?;
        Ok(vivo::RamDe::nueva(self.consola, r))
    }
    /// La imagen en RGB: (ancho, alto, puntos). Solo si el núcleo dibuja con la gráfica.
    pub fn foto(&self) -> Option<(u32, u32, Vec<u8>)> {
        let (w, h, n) = con(|e| e.pintado)?;
        if n == 0 { return None }
        con_grafica(|g| g.foto(w, h))?.ok().map(|b| (w, h, b))
    }
    /// Como sale en una pantalla de a×b.
    pub fn foto_a(&self, a: u32, b: u32) -> Option<Vec<u8>> { let (w, h, _) = con(|e| e.pintado)?; con_grafica(|g| g.foto_a(w, h, a, b))?.ok() }
    pub fn foto_del_medio(&self) -> Option<Vec<u8>> { con_grafica(|g| g.foto_del_medio())?.ok() }
    /// ¿De verdad se dibuja con Vulkan? Si el celular no puede, se eligió OpenGL solo.
    pub fn con_vulkan(&self) -> bool { con_grafica(|g| matches!(g, grafica::Motor::Vk(_))).unwrap_or(false) }
    /// PC: que la gráfica muestre también lo que el núcleo dibuja en la memoria. Si falla, lo pinta `poner_pintor`.
    pub fn con_grafica_propia(&self) -> Result<(), String> {
        let mut g = GRAFICA.lock().unwrap_or_else(|e| e.into_inner());
        if g.is_some() { return Ok(()) }
        let a = con(|e| e.av).flatten().unwrap_or_default().geo;
        let q = grafica::Pedido { tipo: 3, listo: None, fbo: None, funcion: None, profundidad: false, plantilla: false, desde_abajo: true, mayor: 3, menor: 3, conservar: false, adios: None, revisar: false };
        *g = Some(grafica::Motor::nuevo(&q, a.ancho_max.max(a.ancho), a.alto_max.max(a.alto))?);
        Ok(())
    }
    pub fn pintados(&self) -> u64 { con(|e| e.pintado.2).unwrap_or(0) }
    /// El emulador se cerró solo: juego dañado o que no puede abrir.
    /// El juego ya está andando: PPSSPP lo abre poco a poco, y hasta entonces no hay sonido.
    pub fn arranco(&self) -> bool { self.consola != Consola::Psp || self.sono.get() }
    pub fn se_cerro(&self) -> bool { con(|e| e.se_cerro).unwrap_or(false) || con_grafica(|g| g.perdida()).unwrap_or(false) }

    /// (cuadros por segundo, muestras por segundo, ancho/alto en pantalla)
    pub fn av(&self) -> (f64, f64, f32) {
        let a = con(|e| e.av).flatten().unwrap_or_default();
        let asp = if a.geo.aspecto > 0.1 { a.geo.aspecto } else { 4.0 / 3.0 };
        (if a.fps > 1.0 { a.fps } else { 60.0 }, if a.hz > 1.0 { a.hz } else { 44100.0 }, asp)
    }

    /// Un cuadro. `lleno`: qué tan lleno está el sonido (0-100); con eso el núcleo decide si salta dibujar.
    pub fn cuadro(&self, botones: u16, palancas: [i16; 4], lleno: u32) -> Vec<i16> {
        let avisar = con(|e| { e.botones = botones; e.palancas = palancas.map(|x| x.max(-32767)); /* con -32768 Play! entiende el lado contrario */ e.ocupacion }).flatten();
        if let Some(a) = avisar { unsafe { a(true, lleno.min(100), lleno < 25) } }
        con_grafica(|g| g.revisar_ventana());
        if self.enganchado { DENTRO.store(ns(), Relaxed) }
        unsafe { (self.correr)() }
        DENTRO.store(0, Relaxed);
        if !self.activos_otros.is_empty() {
            if let Ok(mut r) = self.ram() {
                // Un sitio que ya no existe (cambió el nivel) solo detiene su código.
                for c in &self.activos_otros {
                    // PPSSPP marca con 0x68… el código que ya tradujo: pisarlo lo obliga a traducir de nuevo.
                    if let (Consola::Psp, vivo::Codigo::Fijo(l)) = (self.consola, c) {
                        use vivo::Puerta;
                        if l.iter().any(|x| r.leer(x.0 & !3, 4).is_ok_and(|b| b[3] >> 2 == 0x1A)) { continue }
                    }
                    let _ = vivo::aplicar(self.consola, &mut r, c);
                }
            }
            // Los trucos que ya venían encendidos: el juego pudo empezar antes que ellos.
            let n = self.cuadros.get() + 1;
            self.cuadros.set(n);
            if n == 900 && self.play { let _ = self.releer_codigo(); }
        }
        if !self.activos.is_empty() {
            if let Some(r) = self.zona(2) { for c in &self.activos { memoria::aplicar(r, c) } }
        }
        let s = con(|e| std::mem::take(&mut e.sonido)).unwrap_or_default();
        if !s.is_empty() && !self.sono.replace(true) { apuntar("el juego arrancó") }
        let v = self.vueltas.get() + 1;
        self.vueltas.set(v);
        // Leer la imagen frena a la gráfica: solo en las pruebas.
        if cfg!(debug_assertions) && matches!(v, 120 | 600 | 1800) {
            let luz = self.foto().map(|(w, h, b)| format!("{w}x{h}, luz {}", b.iter().map(|x| *x as u64).sum::<u64>() / b.len().max(1) as u64));
            let error = con_grafica(|g| g.error()).unwrap_or(0);
            apuntar(&format!("vuelta {v}: arrancó {}, pintados {}, {luz:?}, error de la gráfica {error:x}", self.arranco(), self.pintados()));
        }
        s
    }
    /// Se llama antes de cada cuadro. Al soltarla, PPSSPP tiene que oír el «no» antes de que se apague la opción:
    /// si no, el juego se queda acelerado.
    pub fn rapido(&self, si: bool) {
        let psp = self.consola == Consola::Psp;
        con(|e| {
            if e.rapido != si {
                e.rapido = si;
                e.apagar_rapido = if si { 0 } else { 3 };
                if si && psp { e.opciones.insert("ppsspp_force_lag_sync".into(), c"enabled".into()); e.opciones_nuevas = true }
            } else if e.apagar_rapido > 0 {
                e.apagar_rapido -= 1;
                if e.apagar_rapido == 0 && psp { e.opciones.insert("ppsspp_force_lag_sync".into(), c"disabled".into()); e.opciones_nuevas = true }
            }
        });
    }
    pub fn segundo(botones: u16, palancas: [i16; 4]) { con(|e| e.segundo = (botones, palancas)); }
    pub fn aviso(&self) -> Option<String> { con(|e| e.aviso.take()).flatten() }

    pub fn cambiar_ajustes(&mut self, calidad: String, ajustes: HashMap<String, String>) {
        let ops = opciones::al_momento(opciones::para_nucleo(self.consola, &calidad, &ajustes), self.saltar);
        (self.p.calidad, self.p.ajustes) = (calidad, ajustes);
        repaso(self.consola, &ops);
        if let Some((w, h)) = imagen_ps2(&ops) { con(|e| e.imagen = Some((w, h))); con_grafica(|g| g.medir(w, h)); }
        // Se actualiza valor por valor: el núcleo puede conservar el puntero de los que no cambian.
        con(|e| for (k, v) in ops {
            if e.opciones.get(&k).is_none_or(|x| x.as_bytes() != v.as_bytes()) {
                if let Ok(c) = CString::new(v) { e.opciones.insert(k, c); e.opciones_nuevas = true }
            }
        });
    }
    /// PSP: saltar cuadros «si hace falta». Quién lo necesita lo mide la pantalla, no PPSSPP.
    pub fn saltar(&mut self, si: bool) {
        if self.saltar != si { self.saltar = si; self.cambiar_ajustes(self.p.calidad.clone(), self.p.ajustes.clone()) }
    }
    pub fn por_dentro(&self) -> Result<serde_json::Value, String> {
        let f = archivos::del_juego(&format!("{}{}", archivos::RAIZ, self.p.principal)).flatten().ok_or("No encuentro el archivo del juego")?;
        crate::dentro::mirar(&f)
    }
    /// true = palancas (DualShock); false = mando normal de cruceta.
    pub fn palancas(&self, si: bool) {
        if let Ok(s) = unsafe { self.lib.get::<unsafe extern "C" fn(c_uint, c_uint)>(b"retro_set_controller_port_device\0") } {
            for puerto in 0..if self.consola == Consola::Ps1 { 2 } else { 1 } { unsafe { s(puerto, if si { (2 << 8) | 5 } else { 1 }) } }
        }
    }
    pub fn reiniciar(&self) { if let Ok(r) = unsafe { self.lib.get::<Nada>(b"retro_reset\0") } { unsafe { r() } } }

    /// (disco puesto, cuántos hay)
    pub fn discos(&self) -> (u32, u32) { con(|e| e.discos).flatten().map_or((0, 1), |d| unsafe { ((d.cual)(), (d.cuantos)()) }) }
    pub fn cambiar_disco(&self, n: u32) -> bool {
        con(|e| e.discos).flatten().is_some_and(|d| unsafe { (d.expulsar)(true) && { let ok = (d.poner)(n); (d.expulsar)(false) && ok } })
    }

    pub fn guardar_tarjeta(&mut self) -> Result<bool, String> { if let Some(c) = &mut self.carpetas { return c.revisar() } match self.zona(0) { Some(m) => self.tarjeta.guardar(m), None => Ok(false) } }

    pub fn tarjeta(&self) -> Option<Vec<u8>> { self.zona(0).map(|m| m.to_vec()) }
    /// Cambia la tarjeta por otra (de otro emulador o de una copia) y reinicia el juego para que la lea.
    pub fn meter_tarjeta(&mut self, d: &[u8]) -> Result<(), String> {
        // .gme trae 3904 bytes de cabecera; .mcr/.mcd/.mc/.srm son la tarjeta tal cual.
        let d = if d.len() == 0x20000 + 3904 { &d[3904..] } else { d };
        if !partidas::tarjeta_buena(d) { return Err("Ese archivo no es una tarjeta de memoria de PS1 (.mcr, .mcd, .srm o .gme)".into()) }
        self.guardar_tarjeta()?;
        let Some(m) = self.zona(0).filter(|m| m.len() == d.len()) else { return Err("El juego todavía no arranca".into()) };
        m.copy_from_slice(d);
        // La de hoy tiene que quedar en las copias.
        self.tarjeta.copiar_otra();
        self.guardar_tarjeta()?;
        self.reiniciar();
        Ok(())
    }

    fn ruta_rapida(&self, n: u32) -> PathBuf { self.p.datos.join(if self.p.rapidas.is_empty() { "rapidas".into() } else { partidas::limpio(&self.p.rapidas) }).join(partidas::limpio(&self.p.id)).join(format!("{n}.estado")) }
    pub fn hay_rapida(&self, n: u32) -> bool { let f = self.ruta_rapida(n); f.is_file() || partidas::copia_de(&f).is_file() }
    /// Play! sigue emulando en su hilo entre cuadro y cuadro. Sin pedirle más imágenes, termina la que lleva y
    /// espera: solo entonces la consola está quieta y se puede guardar o volver.
    fn quieto(&self) { if self.enganchado { std::thread::sleep(std::time::Duration::from_millis(150)) } }
    pub fn borrar_rapida(&self, n: u32) { let _ = self.acabar(); let f = self.ruta_rapida(n); let _ = std::fs::remove_file(partidas::copia_de(&f)); let _ = std::fs::remove_file(f); }
    /// «Empezar desde el inicio»: el momento que había pasa a otro lugar, no se pierde.
    pub fn apartar_rapida(&self, de: u32, a: u32) {
        let _ = self.acabar();
        let (de, a) = (self.ruta_rapida(de), self.ruta_rapida(a));
        let de = if de.is_file() { de } else { partidas::copia_de(&de) };
        let _ = std::fs::rename(de, a);
    }
    /// Espera a que termine de escribirse lo último que se guardó aparte.
    fn acabar(&self) -> Result<(), String> { self.escribe.take().and_then(|h| h.join().ok()).unwrap_or(Ok(())) }
    pub fn guardar_rapida(&self, n: u32) -> Result<(), String> {
        let _ = self.acabar();
        partidas::escribir_con_copia(&self.ruta_rapida(n), &partidas::apretar(&self.momento()?))
    }
    /// Lo mismo sin frenar el juego: el momento se toma ya y el archivo lo escribe otro hilo. Si falla, se dice en la siguiente.
    pub fn guardar_aparte(&self, n: u32) -> Result<(), String> {
        let antes = self.acabar();
        let (r, b) = (self.ruta_rapida(n), self.momento()?);
        self.escribe.set(Some(std::thread::spawn(move || {
            // Hereda la prioridad del juego y le quitaría procesador.
            crate::sistema::sin_prisa();
            partidas::escribir_con_copia(&r, &partidas::apretar(&b))
        })));
        antes
    }
    fn momento(&self) -> Result<Vec<u8>, String> {
        Ok(unsafe {
            // Antes de que el juego arranque, el tamaño que dicen no es de verdad.
            if self.zona(2).is_none() || !self.arranco() { return Err("El juego todavía está cargando. Prueba en un momento.".into()) }
            self.quieto();
            let tam = f!(self.lib, "retro_serialize_size", unsafe extern "C" fn() -> usize)();
            let mut b = vec![0u8; tam];
            if tam == 0 || !f!(self.lib, "retro_serialize", unsafe extern "C" fn(*mut c_void, usize) -> bool)(b.as_mut_ptr() as _, tam) {
                return Err("El juego no dejó guardar en este momento. Prueba otra vez.".into());
            }
            b
        })
    }
    /// Retroceder: guarda en la memoria cómo va el juego en el segundo `s`. No hace nada si el anterior no ha terminado.
    pub fn retro_tomar(&mut self, s: u32, tope_mb: usize) -> Result<(), String> {
        if self.atras.ocupado() { return Ok(()) }
        let b = self.momento()?;
        self.atras.poner(s, b, tope_mb << 20);
        Ok(())
    }
    pub fn retro_lista(&mut self) -> (Vec<u32>, usize) { self.atras.lista() }
    pub fn retro_volver(&mut self, s: u32) -> Result<(), String> { let b = self.atras.volver(s).ok_or("Ese momento ya no está")?; self.poner_momento(b) }
    pub fn retro_vaciar(&mut self) { self.atras.vaciar() }
    /// La tarjeta no se toca: si no, volver a una partida rápida vieja borraría lo guardado después.
    pub fn cargar_rapida(&mut self, n: u32) -> Result<(), String> {
        let _ = self.acabar();
        let r = self.ruta_rapida(n);
        // Si la última está dañada, la de antes.
        let mut error = "No hay partida rápida guardada".to_string();
        for f in [r.clone(), partidas::copia_de(&r)] {
            let Ok(b) = std::fs::read(&f) else { continue };
            match self.poner_momento(b) { Ok(()) => return Ok(()), Err(e) => error = e }
        }
        Err(error)
    }
    fn poner_momento(&mut self, mut b: Vec<u8>) -> Result<(), String> {
        // Volver a otro momento le quita al juego su conexión: el amigo se quedaría solo.
        if self.con_amigos { return Err("Jugando con amigos no se puede volver a otro momento: se cortaría la conexión.".into()) }
        if let Some(x) = partidas::soltar(&b) { b = x? } else if self.consola == Consola::Ps2 {
            // Las de antes, sin apretar: el tamaño va al final.
            let f = b.len().saturating_sub(8);
            let tam = b.get(f..).and_then(|x| x.try_into().ok()).map_or(0, u64::from_le_bytes) as usize;
            if tam < f || tam > 256 << 20 { return Err("Esa partida rápida está dañada".into()) }
            b.truncate(f);
            b.resize(tam, 0);
        }
        // PSP y PS2 abren el juego en los primeros cuadros: volver antes de eso no sirve, el arranque lo pisa.
        if self.consola != Consola::Ps1 { for _ in 0..1500 { if self.sono.get() || self.se_cerro() { break } self.cuadro(0, [0; 4], 50); std::thread::sleep(std::time::Duration::from_millis(10)); } }
        self.quieto();
        let tarjeta = self.zona(0).map(|m| m.to_vec());
        let bien = unsafe { f!(self.lib, "retro_unserialize", unsafe extern "C" fn(*const c_void, usize) -> bool)(b.as_ptr() as _, b.len()) };
        if let (Some(m), Some(t)) = (self.zona(0), tarjeta) { m.copy_from_slice(&t) }
        self.buscador.reiniciar();
        if bien { Ok(()) } else { Err("Esa partida rápida es de otra versión del núcleo y no se puede abrir. Lo que guardaste dentro del juego sigue intacto.".into()) }
    }

    fn ruta_trucos(&self) -> PathBuf { self.p.datos.join("trucos").join(format!("{}.json", partidas::limpio(&self.p.id))) }
    pub fn trucos(&self) -> &[memoria::Truco] { &self.trucos }
    /// Se revisa todo antes de cambiar nada.
    pub fn poner_trucos(&mut self, t: Vec<memoria::Truco>) -> Result<(), String> {
        for x in &t {
            let bien = if self.consola == Consola::Ps1 { memoria::leer_codigo(&x.codigo).map(|_| ()) } else { vivo::entender(self.consola, &x.codigo).map(|_| ()) };
            bien.map_err(|e| format!("«{}»: {e}", x.nombre))?;
        }
        partidas::escribir(&self.ruta_trucos(), &serde_json::to_vec_pretty(&t).map_err(|e| e.to_string())?)?;
        self.trucos = t;
        self.activar();
        if self.play && !self.activos_otros.is_empty() { self.releer_codigo()? }
        Ok(())
    }
    /// Play! guarda ya traducido el código del juego: solo lo vuelve a leer al cargar un momento.
    fn releer_codigo(&self) -> Result<(), String> {
        if self.zona(2).is_none() { return Ok(()) }
        if let Ok(mut r) = self.ram() { for c in &self.activos_otros { let _ = vivo::aplicar(self.consola, &mut r, c); } }
        self.quieto();
        unsafe {
            let tam = f!(self.lib, "retro_serialize_size", unsafe extern "C" fn() -> usize)();
            let mut b = vec![0u8; tam];
            if tam > 0 && f!(self.lib, "retro_serialize", unsafe extern "C" fn(*mut c_void, usize) -> bool)(b.as_mut_ptr() as _, tam) {
                f!(self.lib, "retro_unserialize", unsafe extern "C" fn(*const c_void, usize) -> bool)(b.as_ptr() as _, tam);
            }
        }
        Ok(())
    }
    fn activar(&mut self) {
        let van = self.trucos.iter().filter(|t| t.activo);
        if self.consola == Consola::Psp {
            // Los códigos que cambian instrucciones (60 FPS…) solo se notan si PPSSPP sabe que esa parte cambió, así que
            // los pone él. REX repite además los sencillos en cada cuadro, para que «infinito» no parpadee.
            let l: Vec<_> = van.clone().filter_map(|t| crate::programa::renglones(self.consola, &t.codigo).ok()).flatten().map(|(a, v)| format!("0x{a:08X}+0x{v:08X}")).collect();
            unsafe {
                if let Ok(f) = self.lib.get::<Nada>(b"retro_cheat_reset\0") { f() }
                if let (false, Ok(f), Ok(c)) = (l.is_empty(), self.lib.get::<unsafe extern "C" fn(c_uint, bool, *const std::ffi::c_char)>(b"retro_cheat_set\0"), CString::new(l.join("+"))) { f(0, true, c.as_ptr()) }
            }
        }
        if self.consola == Consola::Ps1 { self.activos = van.filter_map(|t| memoria::leer_codigo(&t.codigo).ok()).collect() }
        else {
            self.activos_otros = van.filter_map(|t| vivo::entender(self.consola, &t.codigo).ok())
                .filter(|c| self.consola != Consola::Psp || matches!(c, vivo::Codigo::Fijo(_))).collect()
        }
    }
}

impl Drop for Partida {
    fn drop(&mut self) {
        no_vigilar();
        let _ = self.acabar();
        let _ = self.guardar_tarjeta();
        // Salir mientras PPSSPP todavía abre el juego lo tumba: se le deja acabar de abrirlo.
        if self.consola == Consola::Psp { for _ in 0..500 { if self.arranco() || self.se_cerro() { break } self.cuadro(0, [0; 4], 50); std::thread::sleep(std::time::Duration::from_millis(10)); } }
        if let Some(f) = con(|e| e.pide_grafica).flatten().filter(|_| con_grafica(|_| ()).is_some()).and_then(|p| p.adios) { unsafe { f() } }
        unsafe {
            for n in [&b"retro_unload_game\0"[..], b"retro_deinit\0"] { if let Ok(x) = self.lib.get::<Nada>(n) { x() } }
        }
        poner_pintor(None);
        grafica::LUZ.store(0, std::sync::atomic::Ordering::SeqCst);
        *GRAFICA.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *ESTADO.lock().unwrap_or_else(|e| e.into_inner()) = None;
        archivos::poner(vec![]);
    }
}
