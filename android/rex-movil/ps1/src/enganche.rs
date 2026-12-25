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

/// Cambia esas llamadas en la biblioteca ya cargada que termina en `nombre`. Dice cuántas cambió.
pub fn poner(nombre: &str) -> usize {
    let cambios: [(&[u8], *const c_void); 5] = [(b"open", abrir as _), (b"open64", abrir as _), (b"__open_2", abrir2 as _), (b"fopen", fabrir as _), (b"fopen64", fabrir as _)];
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
    let mut b = Busca { nombre: nombre.as_bytes(), cambios: &cambios, hechos: 0 };
    unsafe { libc::dl_iterate_phdr(Some(una), &mut b as *mut _ as _); }
    b.hechos
}
