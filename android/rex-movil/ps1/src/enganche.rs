//! Hay núcleos (Play!, para PS2) que abren el juego por su ruta y no aceptan el archivo que Android ya entregó
//! abierto. Aquí se cambia, solo dentro de esa biblioteca, a quién llama cuando pide `open` o `fopen`: si la
//! ruta es del juego se le da el descriptor de REX, y si no, sigue al sistema. Solo en 64 bits.
//! Firmado: CAZU
use std::ffi::{c_char, c_int, c_void, CStr};
use std::os::fd::AsRawFd;

/// Una copia del archivo con su propia posición de lectura, si `ruta` es del juego. Some(-1) = del juego, pero no está.
fn del_juego(ruta: *const c_char) -> Option<c_int> {
    let r = unsafe { CStr::from_ptr(ruta) }.to_str().ok()?;
    let Some(f) = crate::archivos::del_juego(r)? else { return Some(-1) };
    unsafe {
        // Abrirlo de nuevo da una posición aparte; si Android no deja, se duplica.
        let otra = std::ffi::CString::new(format!("/proc/self/fd/{}", f.as_raw_fd())).ok()?;
        let mut d = libc::open(otra.as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC);
        if d < 0 { d = libc::fcntl(f.as_raw_fd(), libc::F_DUPFD_CLOEXEC, 0) }
        if d >= 0 { libc::lseek(d, 0, libc::SEEK_SET); }
        Some(d)
    }
}
unsafe extern "C" fn abrir(p: *const c_char, modo: c_int, permisos: libc::c_uint) -> c_int {
    unsafe { del_juego(p).unwrap_or_else(|| libc::open(p, modo, permisos)) }
}
/// `__open_2` de Android: `open` sin permisos.
unsafe extern "C" fn abrir2(p: *const c_char, modo: c_int) -> c_int { unsafe { abrir(p, modo, 0) } }
unsafe extern "C" fn fabrir(p: *const c_char, modo: *const c_char) -> *mut libc::FILE {
    unsafe { match del_juego(p) { None => libc::fopen(p, modo), Some(-1) => std::ptr::null_mut(), Some(d) => libc::fdopen(d, c"rb".as_ptr()) } }
}

/// Los arreglos por juego de Play! (de su repositorio, licencia BSD). En Android los busca dentro de su propia
/// app; aquí REX hace de esa app. Sin esto varios juegos se cuelgan o van lentos.
static ARREGLOS: &[u8] = include_bytes!("play_GameConfig.xml");
struct Recurso { en: usize }
unsafe extern "C" fn hay_app(_: *const c_void) -> *const c_void { ARREGLOS.as_ptr() as _ }
unsafe extern "C" fn recurso(_: *const c_void, n: *const c_char, _: c_int) -> *mut Recurso {
    if unsafe { CStr::from_ptr(n) }.to_bytes() == b"GameConfig.xml" { Box::into_raw(Box::new(Recurso { en: 0 })) } else { std::ptr::null_mut() }
}
unsafe extern "C" fn r_leer(r: *mut Recurso, a: *mut u8, n: usize) -> c_int {
    unsafe {
        let r = &mut *r;
        let n = n.min(ARREGLOS.len() - r.en);
        std::ptr::copy_nonoverlapping(ARREGLOS[r.en..].as_ptr(), a, n);
        r.en += n;
        n as c_int
    }
}
unsafe extern "C" fn r_ir(r: *mut Recurso, d: i64, desde: c_int) -> i64 {
    let r = unsafe { &mut *r };
    let base = match desde { libc::SEEK_SET => 0, libc::SEEK_CUR => r.en as i64, _ => ARREGLOS.len() as i64 };
    r.en = (base + d).clamp(0, ARREGLOS.len() as i64) as usize;
    r.en as i64
}
unsafe extern "C" fn r_largo(_: *mut Recurso) -> i64 { ARREGLOS.len() as i64 }
unsafe extern "C" fn r_falta(r: *mut Recurso) -> i64 { (ARREGLOS.len() - unsafe { (*r).en }) as i64 }
unsafe extern "C" fn r_cerrar(r: *mut Recurso) { if !r.is_null() { drop(unsafe { Box::from_raw(r) }) } }

/// El sonido de Play!: su salida guarda un solo trozo y pisa el anterior si todavía no se recogió, así que se
/// perdía la tercera parte. Aquí se ponen en fila.
static SONIDO: std::sync::Mutex<Vec<i16>> = std::sync::Mutex::new(Vec::new());
unsafe extern "C" fn s_poner(_: *mut c_void, d: *const i16, n: libc::c_uint, _hz: libc::c_uint) {
    let mut s = SONIDO.lock().unwrap_or_else(|e| e.into_inner());
    // Nunca más de un cuarto de segundo: si se atrasa, se suelta lo viejo.
    if s.len() > 22050 { s.clear() }
    if !d.is_null() { s.extend_from_slice(unsafe { std::slice::from_raw_parts(d, n as usize) }) }
}
unsafe extern "C" fn s_sacar(_: *mut c_void) {
    let s = std::mem::take(&mut *SONIDO.lock().unwrap_or_else(|e| e.into_inner()));
    if !s.is_empty() { unsafe { crate::nucleo::sonido_lote(s.as_ptr(), s.len() / 2); } }
}

/// «Velocidad de la PS2»: Play! sabe correr con menos ciclos, pero no lo ofrece. Al arrancar vuelve a 1/1 y recarga
/// su límite, y ahí se le pone la que pidió la persona.
pub type Recargar = unsafe extern "C" fn(*mut c_void);
pub type PonerEscala = unsafe extern "C" fn(*mut c_void, libc::c_uint, libc::c_uint);
struct Escala { recargar: Recargar, poner: PonerEscala, es: (u32, u32), dentro: bool }
static ESCALA: std::sync::Mutex<Option<Escala>> = std::sync::Mutex::new(None);
pub fn escala(recargar: Recargar, poner: PonerEscala, es: (u32, u32)) { *ESCALA.lock().unwrap_or_else(|e| e.into_inner()) = Some(Escala { recargar, poner, es, dentro: false }); }
/// La máquina de Play! (CPS2VM), para poder hablarle desde REX.
pub static MAQUINA: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
unsafe extern "C" fn recargar(yo: *mut c_void) {
    MAQUINA.store(yo as usize, std::sync::atomic::Ordering::SeqCst);
    let pedir = |f: &dyn Fn(&mut Escala)| { let mut g = ESCALA.lock().unwrap_or_else(|e| e.into_inner()); g.as_mut().map(|e| { let x = (e.recargar, e.poner, e.es, e.dentro); f(e); x }) };
    let Some((r, p, es, dentro)) = pedir(&|e| e.dentro = true) else { return };
    unsafe {
        r(yo);
        // Ella misma vuelve a llamar aquí: esa vez solo pasa de largo.
        if !dentro { if es != (1, 1) { p(yo, es.0, es.1) } pedir(&|e| e.dentro = false); }
    }
}

/// Cambia esas llamadas en la biblioteca ya cargada que termina en `nombre`. Dice cuántas cambió.
pub fn poner(nombre: &str) -> usize {
    let cambios: &[(&[u8], *const c_void)] = &[(b"open", abrir as _), (b"open64", abrir as _), (b"__open_2", abrir2 as _), (b"fopen", fabrir as _), (b"fopen64", fabrir as _),
        (b"_ZNK9Framework7Android13CAssetManager15GetAssetManagerEv", hay_app as _), (b"AAssetManager_open", recurso as _), (b"AAsset_read", r_leer as _), (b"AAsset_seek64", r_ir as _),
        (b"AAsset_getLength64", r_largo as _), (b"AAsset_getRemainingLength64", r_falta as _), (b"AAsset_close", r_cerrar as _),
        (b"_ZN14CSH_LibreAudio5WriteEPsjj", s_poner as _), (b"_ZN14CSH_LibreAudio13ProcessBufferEv", s_sacar as _)];
    let cambios: Vec<_> = cambios.iter().copied().chain(ESCALA.lock().unwrap_or_else(|e| e.into_inner()).is_some().then_some((&b"_ZN6CPS2VM20ReloadFrameRateLimitEv"[..], recargar as *const c_void))).collect();
    let cambios = &cambios[..];
    if cfg!(not(target_pointer_width = "64")) { return 0 }
    struct Busca<'a> { nombre: &'a [u8], cambios: &'a [(&'a [u8], *const c_void)], hechos: usize }
    unsafe extern "C" fn una(i: *mut libc::dl_phdr_info, _: libc::size_t, b: *mut c_void) -> c_int {
        unsafe {
            let (i, b) = (&*i, &mut *(b as *mut Busca));
            if i.dlpi_name.is_null() || !CStr::from_ptr(i.dlpi_name).to_bytes().ends_with(b.nombre) { return 0 }
            let base = i.dlpi_addr as usize;
            let partes = std::slice::from_raw_parts(i.dlpi_phdr, i.dlpi_phnum as usize);
            let Some(din) = partes.iter().find(|p| p.p_type == libc::PT_DYNAMIC) else { return 1 };
            let (mut sim, mut txt, mut tablas) = (0usize, 0usize, [(0usize, 0usize); 2]);
            let mut d = (base + din.p_vaddr as usize) as *const [u64; 2];
            while (*d)[0] != 0 {
                let v = (*d)[1] as usize;
                // glibc ya les sumó la base; Android no.
                let dir = if v < base { v + base } else { v };
                match (*d)[0] { 5 => txt = dir, 6 => sim = dir, 7 => tablas[0].0 = dir, 8 => tablas[0].1 = v, 23 => tablas[1].0 = dir, 2 => tablas[1].1 = v, _ => {} }
                d = d.add(1);
            }
            if sim == 0 || txt == 0 { return 1 }
            let hoja = libc::sysconf(libc::_SC_PAGESIZE) as usize;
            for (t, n) in tablas.into_iter().filter(|t| t.0 != 0) {
                for r in std::slice::from_raw_parts(t as *const [u64; 3], n / 24) {
                    let s = (r[1] >> 32) as usize;
                    if s == 0 { continue }
                    let nombre = CStr::from_ptr((txt + *((sim + s * 24) as *const u32) as usize) as *const c_char).to_bytes();
                    let Some((_, f)) = b.cambios.iter().find(|c| c.0 == nombre) else { continue };
                    let a = (base + r[0] as usize) as *mut *const c_void;
                    let h = a as usize / hoja * hoja;
                    if libc::mprotect(h as _, hoja, libc::PROT_READ | libc::PROT_WRITE) != 0 { continue }
                    a.write_volatile(*f);
                    b.hechos += 1;
                }
            }
            1
        }
    }
    let mut b = Busca { nombre: nombre.as_bytes(), cambios, hechos: 0 };
    unsafe { libc::dl_iterate_phdr(Some(una), &mut b as *mut _ as _); }
    b.hechos
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn da_los_arreglos_por_juego() {
        unsafe {
            assert!(recurso(std::ptr::null(), c"otro".as_ptr(), 0).is_null());
            let r = recurso(std::ptr::null(), c"GameConfig.xml".as_ptr(), 0);
            let mut b = vec![0u8; ARREGLOS.len() + 9];
            assert_eq!((r_leer(r, b.as_mut_ptr(), 12), &b[..12], r_falta(r)), (12, b"<GameConfigs".as_slice(), r_largo(r) - 12));
            assert_eq!((r_ir(r, 0, libc::SEEK_SET), r_leer(r, b.as_mut_ptr(), b.len()), r_falta(r)), (0, ARREGLOS.len() as c_int, 0));
            r_cerrar(r);
        }
    }
}
