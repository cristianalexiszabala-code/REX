//! Archivos del juego sin copiarlos: Android entrega cada uno ya abierto (un descriptor) y el núcleo los
//! pide por nombre («/rexjuego/FIFA.bin»). Es la interfaz VFS v3 de libretro. Lo demás (guardados) va al disco.
//! Firmado: CAZU
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::fs::{File, OpenOptions};
use std::os::unix::fs::{FileExt, MetadataExt};
use std::path::Path;
use std::sync::{Arc, Mutex};

pub const RAIZ: &str = "/rexjuego/";
/// Lecturas pequeñas (sector a sector) se sirven de aquí: en tarjetas SD lentas evita tirones.
const BLOQUE: usize = 128 * 1024;

static JUEGO: Mutex<Vec<(String, Arc<File>)>> = Mutex::new(Vec::new());

pub fn poner(lista: Vec<(String, File)>) {
    *JUEGO.lock().unwrap_or_else(|e| e.into_inner()) = lista.into_iter().map(|(n, f)| (n.to_lowercase(), Arc::new(f))).collect();
}

/// Pasa el juego a la memoria que sobra, de fondo, para que no haya tirones al leerlo. Es la memoria de archivos
/// de Android: si otra cosa la necesita, la recupera sola. Nunca usa más de un tercio de la que está libre.
pub fn a_la_memoria() {
    let libre = std::fs::read_to_string("/proc/meminfo").ok().and_then(|t| t.lines().find_map(|l| l.strip_prefix("MemAvailable:")?.split_whitespace().next()?.parse::<u64>().ok())).unwrap_or(0) << 10;
    let archivos: Vec<_> = JUEGO.lock().unwrap_or_else(|e| e.into_inner()).iter().map(|x| Arc::downgrade(&x.1)).collect();
    let _ = std::thread::Builder::new().name("rex-memoria".into()).spawn(move || cargar(&archivos, libre / 3, std::time::Duration::from_secs(5)));
}
fn cargar(archivos: &[std::sync::Weak<File>], cupo: u64, espera: std::time::Duration) -> u64 {
    // Hereda la prioridad del juego y le quitaría procesador.
    unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10); }
    // Primero que arranque el juego: al principio también lee mucho.
    std::thread::sleep(espera);
    let (mut buf, mut van) = (vec![0u8; 1 << 20], 0u64);
    for a in archivos {
        let mut en = 0;
        // Si el juego se cerró, el archivo ya no existe y se deja de leer.
        while let Some(f) = a.upgrade() {
            if van + buf.len() as u64 > cupo { return van }
            let Ok(n @ 1..) = f.read_at(&mut buf, en) else { break };
            en += n as u64;
            van += n as u64;
            std::thread::sleep(std::time::Duration::from_millis(4));
        }
    }
    van
}

pub(crate) fn del_juego(ruta: &str) -> Option<Option<Arc<File>>> {
    let r = ruta.strip_prefix(RAIZ)?;
    // Hay .cue con rutas de Windows («C:\juegos\x.bin») o con otras mayúsculas.
    let n = r.rsplit(['/', '\\']).next().unwrap_or(r).to_lowercase();
    Some(JUEGO.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(x, _)| *x == n).map(|(_, f)| f.clone()))
}

struct Abierto {
    ruta: CString,
    f: Arc<File>,
    pos: u64,
    tam: u64,
    buf: Vec<u8>,
    buf_en: u64,
}

impl Abierto {
    fn nuevo(ruta: CString, f: Arc<File>) -> Option<Self> {
        let tam = f.metadata().ok()?.size();
        Some(Abierto { ruta, f, pos: 0, tam, buf: vec![], buf_en: 0 })
    }
    fn leer(&mut self, d: &mut [u8]) -> std::io::Result<usize> {
        let mut hechos = 0;
        while hechos < d.len() && self.pos < self.tam {
            let dentro = self.pos.checked_sub(self.buf_en).filter(|o| *o < self.buf.len() as u64);
            if let Some(o) = dentro {
                let trozo = &self.buf[o as usize..];
                let n = trozo.len().min(d.len() - hechos);
                d[hechos..hechos + n].copy_from_slice(&trozo[..n]);
                hechos += n;
                self.pos += n as u64;
            } else if d.len() - hechos >= BLOQUE {
                let n = self.f.read_at(&mut d[hechos..], self.pos)?;
                if n == 0 { break }
                hechos += n;
                self.pos += n as u64;
            } else {
                self.buf.resize(BLOQUE.min((self.tam - self.pos) as usize), 0);
                let n = match self.f.read_at(&mut self.buf, self.pos) {
                    Ok(n) => n,
                    Err(e) => { self.buf.clear(); return Err(e) }
                };
                self.buf.truncate(n);
                self.buf_en = self.pos;
                if n == 0 { break }
            }
        }
        Ok(hechos)
    }
}

type M = *mut c_void;
fn texto(p: *const c_char) -> Option<String> {
    (!p.is_null()).then(|| unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
}
fn a<'a>(h: M) -> Option<&'a mut Abierto> {
    unsafe { (h as *mut Abierto).as_mut() }
}

unsafe extern "C" fn get_path(h: M) -> *const c_char {
    a(h).map_or(std::ptr::null(), |x| x.ruta.as_ptr())
}
unsafe extern "C" fn open(p: *const c_char, modo: u32, _pistas: u32) -> M {
    let Some(r) = texto(p) else { return std::ptr::null_mut() };
    let f = match del_juego(&r) {
        // El juego nunca se escribe.
        Some(j) => if modo & 2 == 0 { j } else { None },
        None => {
            let (lee, escribe, sigue) = (modo & 1 != 0, modo & 2 != 0, modo & 4 != 0);
            OpenOptions::new().read(lee).write(escribe).create(escribe && !sigue).truncate(escribe && !sigue).open(&r).ok().map(Arc::new)
        }
    };
    f.and_then(|f| Abierto::nuevo(CString::new(r).ok()?, f)).map_or(std::ptr::null_mut(), |x| Box::into_raw(Box::new(x)) as M)
}
unsafe extern "C" fn close(h: M) -> c_int {
    if h.is_null() { return -1 }
    drop(unsafe { Box::from_raw(h as *mut Abierto) });
    0
}
unsafe extern "C" fn size(h: M) -> i64 {
    a(h).map_or(-1, |x| x.tam as i64)
}
unsafe extern "C" fn tell(h: M) -> i64 {
    a(h).map_or(-1, |x| x.pos as i64)
}
/// Devuelve 0 como RetroArch (los núcleos solo miran si es -1).
unsafe extern "C" fn seek(h: M, d: i64, desde: c_int) -> i64 {
    let Some(x) = a(h) else { return -1 };
    let base = match desde { 0 => 0, 1 => x.pos as i64, 2 => x.tam as i64, _ => return -1 };
    match base.checked_add(d) {
        Some(p) if p >= 0 => { x.pos = p as u64; 0 }
        _ => -1,
    }
}
unsafe extern "C" fn read(h: M, d: M, n: u64) -> i64 {
    let Some(x) = a(h) else { return -1 };
    if d.is_null() { return -1 }
    x.leer(unsafe { std::slice::from_raw_parts_mut(d as *mut u8, n as usize) }).map_or(-1, |n| n as i64)
}
unsafe extern "C" fn write(h: M, d: *const c_void, n: u64) -> i64 {
    let Some(x) = a(h) else { return -1 };
    if d.is_null() { return -1 }
    let datos = unsafe { std::slice::from_raw_parts(d as *const u8, n as usize) };
    if x.f.write_all_at(datos, x.pos).is_err() { return -1 }
    x.buf.clear();
    x.pos += n;
    x.tam = x.tam.max(x.pos);
    n as i64
}
unsafe extern "C" fn flush(h: M) -> c_int {
    a(h).map_or(-1, |_| 0)
}
unsafe extern "C" fn truncate(h: M, n: i64) -> i64 {
    let Some(x) = a(h) else { return -1 };
    if n < 0 || x.f.set_len(n as u64).is_err() { return -1 }
    x.buf.clear();
    x.tam = n as u64;
    0
}
unsafe extern "C" fn remove(p: *const c_char) -> c_int {
    match texto(p) { Some(r) if del_juego(&r).is_none() => std::fs::remove_file(r).map_or(-1, |_| 0), _ => -1 }
}
unsafe extern "C" fn rename(de: *const c_char, a: *const c_char) -> c_int {
    match (texto(de), texto(a)) {
        (Some(x), Some(y)) if del_juego(&x).is_none() && del_juego(&y).is_none() => std::fs::rename(x, y).map_or(-1, |_| 0),
        _ => -1,
    }
}
unsafe extern "C" fn stat(p: *const c_char, tam: *mut i32) -> c_int {
    let Some(r) = texto(p) else { return 0 };
    let m = match del_juego(&r) {
        Some(Some(f)) => f.metadata().ok(),
        // La carpeta inventada del juego.
        Some(None) if r == RAIZ => return 3,
        Some(None) => None,
        None if Path::new(&r) == Path::new(RAIZ) => return 3,
        None => std::fs::metadata(&r).ok(),
    };
    let Some(m) = m else { return 0 };
    if !tam.is_null() { unsafe { *tam = m.len().min(i32::MAX as u64) as i32 } }
    if m.is_dir() { 3 } else { 1 }
}
/// 0 = creada, -1 = error, -2 = ya estaba.
unsafe extern "C" fn mkdir(p: *const c_char) -> c_int {
    let Some(r) = texto(p) else { return -1 };
    match std::fs::create_dir(&r) {
        Ok(()) => 0,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => -2,
        Err(_) => -1,
    }
}

struct Carpeta {
    entradas: Vec<(CString, bool)>,
    i: usize,
}
unsafe extern "C" fn opendir(p: *const c_char, _ocultos: bool) -> M {
    let Some(r) = texto(p) else { return std::ptr::null_mut() };
    let Ok(rd) = std::fs::read_dir(&r) else { return std::ptr::null_mut() };
    let entradas = rd.flatten().filter_map(|e| Some((CString::new(e.file_name().to_string_lossy().as_bytes()).ok()?, e.path().is_dir()))).collect();
    Box::into_raw(Box::new(Carpeta { entradas, i: 0 })) as M
}
fn c<'a>(h: M) -> Option<&'a mut Carpeta> {
    unsafe { (h as *mut Carpeta).as_mut() }
}
unsafe extern "C" fn readdir(h: M) -> bool {
    c(h).is_some_and(|x| { x.i += 1; x.i <= x.entradas.len() })
}
unsafe extern "C" fn dirent_name(h: M) -> *const c_char {
    c(h).and_then(|x| x.entradas.get(x.i.wrapping_sub(1))).map_or(std::ptr::null(), |e| e.0.as_ptr())
}
unsafe extern "C" fn dirent_is_dir(h: M) -> bool {
    c(h).and_then(|x| x.entradas.get(x.i.wrapping_sub(1))).is_some_and(|e| e.1)
}
unsafe extern "C" fn closedir(h: M) -> c_int {
    if h.is_null() { return -1 }
    drop(unsafe { Box::from_raw(h as *mut Carpeta) });
    0
}

/// `struct retro_vfs_interface` hasta la versión 3 (el orden es parte del contrato de libretro).
#[repr(C)]
pub struct Vfs {
    get_path: unsafe extern "C" fn(M) -> *const c_char,
    open: unsafe extern "C" fn(*const c_char, u32, u32) -> M,
    close: unsafe extern "C" fn(M) -> c_int,
    size: unsafe extern "C" fn(M) -> i64,
    tell: unsafe extern "C" fn(M) -> i64,
    seek: unsafe extern "C" fn(M, i64, c_int) -> i64,
    read: unsafe extern "C" fn(M, M, u64) -> i64,
    write: unsafe extern "C" fn(M, *const c_void, u64) -> i64,
    flush: unsafe extern "C" fn(M) -> c_int,
    remove: unsafe extern "C" fn(*const c_char) -> c_int,
    rename: unsafe extern "C" fn(*const c_char, *const c_char) -> c_int,
    truncate: unsafe extern "C" fn(M, i64) -> i64,
    stat: unsafe extern "C" fn(*const c_char, *mut i32) -> c_int,
    mkdir: unsafe extern "C" fn(*const c_char) -> c_int,
    opendir: unsafe extern "C" fn(*const c_char, bool) -> M,
    readdir: unsafe extern "C" fn(M) -> bool,
    dirent_name: unsafe extern "C" fn(M) -> *const c_char,
    dirent_is_dir: unsafe extern "C" fn(M) -> bool,
    closedir: unsafe extern "C" fn(M) -> c_int,
}
pub static VFS: Vfs = Vfs { get_path, open, close, size, tell, seek, read, write, flush, remove, rename, truncate, stat, mkdir, opendir, readdir, dirent_name, dirent_is_dir, closedir };

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn carga_en_memoria_con_tope_y_para_al_cerrar() {
        let r = std::env::temp_dir().join(format!("rex_memoria_{}", std::process::id()));
        std::fs::write(&r, vec![1u8; 3 << 20]).unwrap();
        let f = Arc::new(File::open(&r).unwrap());
        let (d, ya) = ([Arc::downgrade(&f)], std::time::Duration::ZERO);
        assert_eq!((cargar(&d, 9 << 20, ya), cargar(&d, 2 << 20, ya)), (3 << 20, 2 << 20));
        drop(f);
        assert_eq!(cargar(&d, 9 << 20, ya), 0);
        let _ = std::fs::remove_file(&r);
    }
    use std::io::Write;

    #[test]
    fn el_juego_se_lee_y_no_se_toca() {
        let r = std::env::temp_dir().join(format!("rex_vfs_{}", std::process::id()));
        let datos: Vec<u8> = (0..400_000u32).map(|i| (i % 251) as u8).collect();
        File::create(&r).unwrap().write_all(&datos).unwrap();
        poner(vec![("Juego.BIN".into(), File::open(&r).unwrap())]);
        let p = |s: &str| CString::new(s).unwrap();
        unsafe {
            assert!(open(p("/rexjuego/otro.bin").as_ptr(), 1, 0).is_null());
            assert!(open(p("/rexjuego/juego.bin").as_ptr(), 3, 0).is_null(), "no se abre para escribir");
            assert_eq!(remove(p("/rexjuego/juego.bin").as_ptr()), -1);
            let h = open(p("/rexjuego/c:\\x\\JUEGO.bin").as_ptr(), 1, 0);
            assert!(!h.is_null());
            assert_eq!(size(h), 400_000);
            let mut b = vec![0u8; 300_000];
            for (en, n) in [(0i64, 10usize), (5, 2352), (131_070, 100), (100_000, 300_000), (399_995, 100), (500_000, 4)] {
                assert_eq!(seek(h, en, 0), 0);
                let hay = 400_000usize.saturating_sub(en as usize).min(n);
                assert_eq!(read(h, b.as_mut_ptr() as M, n as u64), hay as i64);
                assert_eq!(b[..hay], datos[(en as usize).min(400_000)..(en as usize).min(400_000) + hay]);
            }
            assert_eq!(seek(h, -1, 0), -1);
            let mut t = 0;
            assert_eq!((stat(p("/rexjuego/juego.bin").as_ptr(), &mut t), t), (1, 400_000));
            close(h);
        }
        let _ = std::fs::remove_file(r);
    }
}
