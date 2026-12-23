// REX Consola — CAZU — GPL-3.0-or-later
// Carga de un núcleo libretro y sus devoluciones (vídeo, sonido, mandos, entorno).
use libloading::Library;
use libretro_sys as lr;
use std::ffi::{CStr, CString, c_char, c_uint, c_void};
use std::path::Path;
use std::sync::Mutex;

struct Estado {
    formato: c_uint,           // 0 = 0RGB1555, 1 = XRGB8888, 2 = RGB565
    imagen: Vec<u32>,
    ancho: usize,
    alto: usize,
    nuevo: bool,
    sonido: Vec<i16>,
    /// Botones de cada jugador (puertos 0-3).
    botones: [u16; 4],
    /// Lápiz (DS): dónde está y si toca.
    puntero: Option<(i16, i16)>,
    toca: bool,
    sistema: CString,
    guardados: CString,
}

static ESTADO: Mutex<Option<Estado>> = Mutex::new(None);

fn con<R>(f: impl FnOnce(&mut Estado) -> R) -> Option<R> {
    ESTADO.lock().ok()?.as_mut().map(f)
}

pub fn poner_botones(puerto: usize, b: u16) { con(|e| if let Some(x) = e.botones.get_mut(puerto) { *x = b }); }
pub fn poner_puntero(p: Option<(i16, i16)>, toca: bool) { con(|e| { e.puntero = p; e.toca = toca; }); }
pub fn sacar_sonido() -> Vec<i16> { con(|e| std::mem::take(&mut e.sonido)).unwrap_or_default() }
pub fn cuadro() -> Option<(Vec<u32>, usize, usize)> {
    con(|e| if e.nuevo { e.nuevo = false; Some((e.imagen.clone(), e.ancho, e.alto)) } else { None }).flatten()
}

pub fn cuadro_ultimo() -> Option<(Vec<u32>, usize, usize)> {
    con(|e| (e.ancho > 0).then(|| (e.imagen.clone(), e.ancho, e.alto))).flatten()
}

unsafe extern "C" fn entorno(cmd: c_uint, data: *mut c_void) -> bool {
    match cmd {
        lr::ENVIRONMENT_GET_CAN_DUPE => { unsafe { *(data as *mut bool) = true }; true }
        lr::ENVIRONMENT_SET_PIXEL_FORMAT => {
            let f = unsafe { *(data as *const c_uint) };
            f <= 2 && con(|e| e.formato = f).is_some()
        }
        lr::ENVIRONMENT_GET_SYSTEM_DIRECTORY | lr::ENVIRONMENT_GET_SAVE_DIRECTORY => con(|e| {
            let c = if cmd == lr::ENVIRONMENT_GET_SYSTEM_DIRECTORY { &e.sistema } else { &e.guardados };
            unsafe { *(data as *mut *const c_char) = c.as_ptr() };
        }).is_some(),
        lr::ENVIRONMENT_SET_GEOMETRY => true,
        lr::ENVIRONMENT_GET_VARIABLE_UPDATE => { unsafe { *(data as *mut bool) = false }; true }
        _ => false, // opciones, OpenGL, etc.: el núcleo usa sus valores por defecto
    }
}

unsafe extern "C" fn video(data: *const c_void, w: c_uint, h: c_uint, pitch: usize) {
    if data.is_null() { return; } // cuadro repetido
    con(|e| {
        let (w, h) = (w as usize, h as usize);
        e.imagen.resize(w * h, 0);
        for y in 0..h {
            let fila = unsafe { (data as *const u8).add(y * pitch) };
            let destino = &mut e.imagen[y * w..(y + 1) * w];
            match e.formato {
                1 => for (x, d) in destino.iter_mut().enumerate() {
                    *d = unsafe { *(fila as *const u32).add(x) } & 0x00FF_FFFF;
                },
                f => for (x, d) in destino.iter_mut().enumerate() {
                    let p = unsafe { *(fila as *const u16).add(x) } as u32;
                    let (r, g, b) = if f == 2 {
                        ((p >> 11 & 31) << 3, (p >> 5 & 63) << 2, (p & 31) << 3)
                    } else {
                        ((p >> 10 & 31) << 3, (p >> 5 & 31) << 3, (p & 31) << 3)
                    };
                    *d = r << 16 | g << 8 | b;
                },
            }
        }
        e.ancho = w; e.alto = h; e.nuevo = true;
    });
}

unsafe extern "C" fn sonido_uno(l: i16, r: i16) { con(|e| e.sonido.extend_from_slice(&[l, r])); }
unsafe extern "C" fn sonido_lote(data: *const i16, cuadros: usize) -> usize {
    con(|e| e.sonido.extend_from_slice(unsafe { std::slice::from_raw_parts(data, cuadros * 2) }));
    cuadros
}
unsafe extern "C" fn leer_mandos() {}
unsafe extern "C" fn estado_mando(puerto: c_uint, disp: c_uint, _i: c_uint, id: c_uint) -> i16 {
    if puerto == 0 && disp == lr::DEVICE_POINTER {
        // id: 0 = X, 1 = Y, 2 = toca, 3 = cuántos dedos
        return con(|e| match (id, e.puntero) {
            (0, Some(p)) => p.0,
            (1, Some(p)) => p.1,
            (2 | 3, Some(_)) => e.toca as i16,
            _ => 0,
        }).unwrap_or(0);
    }
    if puerto > 3 || disp != lr::DEVICE_JOYPAD { return 0; }
    con(|e| {
        let b = e.botones[puerto as usize];
        if id == 256 { b as i16 } else if id < 16 { (b >> id & 1) as i16 } else { 0 }
    })
    .unwrap_or(0)
}

type F0 = unsafe extern "C" fn();
pub struct Nucleo {
    lib: Library,
    pub nombre: String,
    pleno: bool, // el núcleo quiere la ruta y no los datos
    _rom: Vec<u8>,
    _ruta: CString,
    run: Option<F0>,
    /// Lo último que se leyó o guardó de la partida del cartucho.
    sram_puesta: std::cell::RefCell<Vec<u8>>,
}

macro_rules! f { ($s:expr, $n:literal, $t:ty) => {
    *$s.lib.get::<$t>(concat!($n, "\0").as_bytes()).map_err(|e| format!("{}: {e}", $n))?
}}

impl Nucleo {
    pub fn cargar(ruta: &Path, sistema: &Path, guardados: &Path) -> Result<Self, String> {
        let cs = |p: &Path| CString::new(p.to_string_lossy().as_bytes()).unwrap_or_default();
        *ESTADO.lock().map_err(|e| e.to_string())? = Some(Estado {
            formato: 0, imagen: vec![], ancho: 0, alto: 0, nuevo: false, sonido: Vec::with_capacity(8192),
            botones: [0; 4], puntero: None, toca: false, sistema: cs(sistema), guardados: cs(guardados),
        });
        let lib = unsafe { Library::new(ruta) }.map_err(|e| format!("no se pudo abrir el núcleo: {e}"))?;
        let mut n = Nucleo { lib, nombre: String::new(), pleno: false, _rom: vec![], _ruta: CString::default(), run: None, sram_puesta: Default::default() };
        unsafe {
            f!(n, "retro_set_environment", unsafe extern "C" fn(lr::EnvironmentFn))(entorno);
            f!(n, "retro_set_video_refresh", unsafe extern "C" fn(lr::VideoRefreshFn))(video);
            f!(n, "retro_set_audio_sample", unsafe extern "C" fn(lr::AudioSampleFn))(sonido_uno);
            f!(n, "retro_set_audio_sample_batch", unsafe extern "C" fn(lr::AudioSampleBatchFn))(sonido_lote);
            f!(n, "retro_set_input_poll", unsafe extern "C" fn(lr::InputPollFn))(leer_mandos);
            f!(n, "retro_set_input_state", unsafe extern "C" fn(lr::InputStateFn))(estado_mando);
            f!(n, "retro_init", F0)();
            let mut info: lr::SystemInfo = std::mem::zeroed();
            f!(n, "retro_get_system_info", unsafe extern "C" fn(*mut lr::SystemInfo))(&mut info);
            if !info.library_name.is_null() {
                n.nombre = CStr::from_ptr(info.library_name).to_string_lossy().into_owned();
            }
            n.pleno = info.need_fullpath;
            n.run = Some(f!(n, "retro_run", F0));
        }
        Ok(n)
    }

    pub fn abrir_juego(&mut self, rom: &Path) -> Result<lr::SystemAvInfo, String> {
        self._ruta = CString::new(rom.to_string_lossy().as_bytes()).map_err(|e| e.to_string())?;
        if !self.pleno {
            self._rom = std::fs::read(rom).map_err(|e| format!("no se pudo leer la ROM: {e}"))?;
        }
        let juego = lr::GameInfo {
            path: self._ruta.as_ptr(),
            data: if self.pleno { std::ptr::null() } else { self._rom.as_ptr() as *const c_void },
            size: self._rom.len(),
            meta: std::ptr::null(),
        };
        unsafe {
            if !f!(self, "retro_load_game", unsafe extern "C" fn(*const lr::GameInfo) -> bool)(&juego) {
                return Err("el núcleo no aceptó el juego (¿consola equivocada o falta la BIOS?)".into());
            }
            let mut av: lr::SystemAvInfo = std::mem::zeroed();
            f!(self, "retro_get_system_av_info", unsafe extern "C" fn(*mut lr::SystemAvInfo))(&mut av);
            Ok(av)
        }
    }

    pub fn correr_cuadro(&self) {
        if let Some(r) = self.run { unsafe { r() } }
    }

    fn sram(&self) -> Option<&mut [u8]> {
        unsafe {
            let d = self.lib.get::<unsafe extern "C" fn(c_uint) -> *mut c_void>(b"retro_get_memory_data\0").ok()?(lr::MEMORY_SAVE_RAM);
            let t = self.lib.get::<unsafe extern "C" fn(c_uint) -> usize>(b"retro_get_memory_size\0").ok()?(lr::MEMORY_SAVE_RAM);
            (!d.is_null() && t > 0).then(|| std::slice::from_raw_parts_mut(d as *mut u8, t))
        }
    }
    pub fn cargar_sram(&self, p: &Path) {
        if let (Some(m), Ok(d)) = (self.sram(), std::fs::read(p)) { let n = m.len().min(d.len()); m[..n].copy_from_slice(&d[..n]); }
        if let Some(m) = self.sram() { *self.sram_puesta.borrow_mut() = m.to_vec(); }
    }
    pub fn guardar_sram(&self, p: &Path) {
        let Some(m) = self.sram() else { return };
        // Solo si cambió, y primero al lado: así nunca queda una partida a medias.
        if p.exists() && self.sram_puesta.borrow().as_slice() == &*m { return; }
        let tmp = p.with_extension("srm.tmp");
        if std::fs::write(&tmp, &*m).and_then(|_| std::fs::rename(&tmp, p)).is_ok() { *self.sram_puesta.borrow_mut() = m.to_vec(); }
    }

    pub fn guardar_estado(&self, p: &Path) {
        unsafe {
            let Ok(t) = self.lib.get::<unsafe extern "C" fn() -> usize>(b"retro_serialize_size\0") else { return };
            let Ok(s) = self.lib.get::<unsafe extern "C" fn(*mut c_void, usize) -> bool>(b"retro_serialize\0") else { return };
            let mut b = vec![0u8; t()];
            if s(b.as_mut_ptr() as *mut c_void, b.len()) {
                if p.exists() { let _ = std::fs::copy(p, p.with_extension("state.bak")); }
                let _ = std::fs::write(p, b);
            }
        }
    }
    pub fn cargar_estado(&self, p: &Path) {
        let Ok(b) = std::fs::read(p) else { return };
        if let Ok(u) = unsafe { self.lib.get::<unsafe extern "C" fn(*const c_void, usize) -> bool>(b"retro_unserialize\0") } {
            unsafe { u(b.as_ptr() as *const c_void, b.len()) };
        }
    }
}

impl Drop for Nucleo {
    fn drop(&mut self) {
        unsafe {
            if let Ok(u) = self.lib.get::<F0>(b"retro_unload_game\0") { u() }
            if let Ok(d) = self.lib.get::<F0>(b"retro_deinit\0") { d() }
        }
    }
}
