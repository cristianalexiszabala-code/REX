//! Potencia AMD Radeon con ADLX (SDK oficial de AMD, licencia MIT).
//! Autor: CAZU.
//!
//! Se carga `amdadlx64.dll` en tiempo de ejecución: si no está (no hay Radeon o
//! el driver es viejo), todo responde «no disponible» sin fallar.
//!
//! Qué hace mientras juegas, y lo deshace al cerrar el juego:
//!  - Limitador de FPS (FRTC; si no existe, Radeon Chill con mín = máx).
//!  - Anti-Lag.
//!  - Undervolt automático de AMD (menos calor, reloj más estable).
//!  - Overclock +5 % (reloj máx.) y +5 % de potencia: SOLO Radeon dedicada y
//!    solo si quien llama lo permite (regla de Qol: torre o portátil con buenos
//!    requisitos, decide el usuario).
//!
//! Reglas de seguridad:
//!  - El ajuste de la GPU (UV/OC/potencia) solo se toca si estaba «de fábrica».
//!    Si el usuario tenía su propio perfil en Adrenalin, REX no lo pisa.
//!  - Antes de cambiar nada se guarda un respaldo en disco. Al cerrar el juego
//!    (o al abrir REX tras un cierre de golpe, con `recuperar`) se vuelve atrás.
//!  - Nunca se sale de los rangos que da el driver.
//!
//! Distribución de vtables tomada de SDK/Include (ADLX 2.0, C), verificada a mano.

use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GpuAmd {
    pub nombre: String,
    pub dedicada: bool,
    pub de_fabrica: bool,
    pub limitador_fps: bool,
    pub chill: bool,
    pub anti_lag: bool,
    pub undervolt_auto: bool,
    pub oc_manual: bool,
    pub oc_auto: bool,
    pub potencia_manual: bool,
    /// Ventiladores que se pueden subir (solo dedicadas).
    #[serde(default)]
    pub ventiladores: bool,
    pub boost: bool,
    /// Globales (no dependen de la gráfica): se repiten en cada una.
    pub afmf: bool,
    pub rsr: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EstadoAmd {
    pub disponible: bool,
    pub motivo: String,
    pub gpus: Vec<GpuAmd>,
    /// Hay un respaldo pendiente (REX cambió algo y aún no lo deshizo).
    pub pendiente: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpcionesAmd {
    /// FPS máximos (ej. tasa de la pantalla − 3). `None` = no limitar.
    pub limitar_fps: Option<i32>,
    pub anti_lag: bool,
    pub undervolt: bool,
    /// Overclock +5 %: quien llama ya comprobó torre/portátil bueno y permiso.
    pub overclock: bool,
    /// Radeon Boost: baja la resolución solo mientras mueves la cámara.
    #[serde(default)]
    pub boost: bool,
    /// AMD Fluid Motion Frames: el controlador inventa un cuadro entre cada dos.
    #[serde(default)]
    pub afmf: bool,
    /// Radeon Super Resolution: reescala si el juego va a pantalla completa con menos resolución.
    #[serde(default)]
    pub rsr: bool,
    /// Ventiladores de la Radeon dedicada al máximo que deja AMD.
    #[serde(default)]
    pub ventiladores: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Informe {
    pub hecho: Vec<String>,
    pub omitido: Vec<String>,
}

/// Lo que había antes de tocar, por GPU (se guarda en disco).
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Previo {
    nombre: String,
    tuning_tocado: bool,
    frtc: Option<(bool, i32)>,
    chill: Option<(bool, i32, i32)>,
    anti_lag: Option<bool>,
    #[serde(default)]
    boost: Option<bool>,
    /// Globales: solo se guardan en la primera gráfica.
    #[serde(default)]
    afmf: Option<bool>,
    #[serde(default)]
    rsr: Option<bool>,
}

/// +5 % sin salir del rango del driver ni del paso.
pub fn mas_cinco(actual: i32, min: i32, max: i32, paso: i32) -> i32 {
    let mut v = actual + (actual as i64 * 5 / 100) as i32;
    if paso > 1 {
        v -= (v - min).rem_euclid(paso);
    }
    v.clamp(min, max)
}

pub fn fps_en_rango(fps: i32, min: i32, max: i32) -> i32 {
    fps.clamp(min, max)
}

#[cfg_attr(not(windows), allow(dead_code))]
fn leer_respaldo(ruta: &Path) -> Option<Vec<Previo>> {
    serde_json::from_slice(&std::fs::read(ruta).ok()?).ok()
}

#[cfg_attr(not(windows), allow(dead_code))]
fn guardar_respaldo(ruta: &Path, p: &[Previo]) -> bool {
    if let Some(d) = ruta.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let tmp = ruta.with_extension("tmp");
    serde_json::to_vec_pretty(p)
        .ok()
        .and_then(|b| std::fs::write(&tmp, b).ok())
        .and_then(|_| std::fs::rename(&tmp, ruta).ok())
        .is_some()
}

/// Al abrir REX: si quedó un respaldo (cierre de golpe), lo deshace.
pub fn recuperar(respaldo: &Path) -> Option<Informe> {
    if respaldo.exists() {
        Some(restaurar(respaldo))
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn estado(respaldo: &Path) -> EstadoAmd {
    EstadoAmd { motivo: "ADLX solo existe en Windows".into(), pendiente: respaldo.exists(), ..Default::default() }
}

#[cfg(not(windows))]
pub fn aplicar(_op: &OpcionesAmd, _respaldo: &Path) -> Informe {
    Informe { omitido: vec!["AMD: solo en Windows".into()], ..Default::default() }
}

#[cfg(not(windows))]
pub fn restaurar(respaldo: &Path) -> Informe {
    let _ = std::fs::remove_file(respaldo);
    Informe::default()
}

#[cfg(windows)]
pub use win::{aplicar, estado, hz_pantalla, restaurar};

#[cfg(not(windows))]
pub fn hz_pantalla() -> Option<i32> {
    None
}

/// Límite de FPS para la pantalla: 3 menos que su tasa (141 en 144 Hz), 60 si no se sabe.
pub fn fps_para_pantalla() -> i32 {
    hz_pantalla().filter(|h| *h > 30).map_or(60, |h| (h - 3).max(30))
}

/// Con Fluid Motion Frames el controlador dobla los cuadros: el juego se topa a la mitad
/// de la pantalla (ej. 72 en 144 Hz) para que el doble no la pase.
pub fn fps_para_pantalla_afmf() -> i32 {
    (fps_para_pantalla() / 2).max(30)
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::null_mut;

    type Res = i32;
    fn bien(r: Res) -> bool {
        r == 0 || r == 1 || r == 2 // OK, ALREADY_ENABLED, ALREADY_INITIALIZED
    }

    #[repr(C)]
    #[derive(Default)]
    struct Rango {
        min: i32,
        max: i32,
        paso: i32,
    }

    extern "system" {
        fn LoadLibraryExW(n: *const u16, f: *mut c_void, flags: u32) -> *mut c_void;
        fn GetProcAddress(m: *mut c_void, n: *const u8) -> *mut c_void;
        fn FreeLibrary(m: *mut c_void) -> i32;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn GetDeviceCaps(hdc: *mut c_void, i: i32) -> i32;
    }
    #[link(name = "user32")]
    extern "system" {
        fn GetDC(h: *mut c_void) -> *mut c_void;
        fn ReleaseDC(h: *mut c_void, hdc: *mut c_void) -> i32;
    }

    /// Tasa de refresco de la pantalla principal (VREFRESH = 116).
    pub fn hz_pantalla() -> Option<i32> {
        unsafe {
            let dc = GetDC(null_mut());
            if dc.is_null() {
                return None;
            }
            let hz = GetDeviceCaps(dc, 116);
            ReleaseDC(null_mut(), dc);
            (hz > 1).then_some(hz)
        }
    }

    unsafe fn ranura(obj: *mut c_void, i: usize) -> *const c_void {
        let vt = *(obj as *const *const *const c_void);
        *vt.add(i)
    }

    /// Llama al método `i` de la vtable de `obj` (convención stdcall = "system").
    macro_rules! m {
        ($o:expr, $i:expr; $($t:ty = $a:expr),*) => {{
            let o: *mut c_void = $o;
            let f: unsafe extern "system" fn(*mut c_void $(, $t)*) -> Res = std::mem::transmute(ranura(o, $i));
            f(o $(, $a)*)
        }};
    }

    /// Interfaz ADLX con cuenta de referencias: Release (ranura 1) al soltarla.
    struct I(*mut c_void);
    impl Drop for I {
        fn drop(&mut self) {
            if !self.0.is_null() {
                unsafe {
                    let f: unsafe extern "system" fn(*mut c_void) -> i32 = std::mem::transmute(ranura(self.0, 1));
                    f(self.0);
                }
            }
        }
    }
    impl I {
        fn ok(p: *mut c_void, r: Res) -> Option<I> {
            if bien(r) && !p.is_null() { Some(I(p)) } else { None }
        }
        unsafe fn qi(&self, iid: &str) -> Option<I> {
            let w: Vec<u16> = iid.encode_utf16().chain(Some(0)).collect();
            let mut p = null_mut();
            let r = m!(self.0, 2; *const u16 = w.as_ptr(), *mut *mut c_void = &mut p);
            I::ok(p, r)
        }
        unsafe fn bool_(&self, i: usize) -> bool {
            let mut b: u8 = 0;
            bien(m!(self.0, i; *mut u8 = &mut b)) && b != 0
        }
        unsafe fn int_(&self, i: usize) -> Option<i32> {
            let mut v = 0i32;
            bien(m!(self.0, i; *mut i32 = &mut v)).then_some(v)
        }
        unsafe fn rango(&self, i: usize) -> Option<Rango> {
            let mut r = Rango::default();
            bien(m!(self.0, i; *mut Rango = &mut r)).then_some(r)
        }
        unsafe fn set_int(&self, i: usize, v: i32) -> bool {
            bien(m!(self.0, i; i32 = v))
        }
        unsafe fn set_bool(&self, i: usize, v: bool) -> bool {
            bien(m!(self.0, i; u8 = v as u8))
        }
        unsafe fn obtener(&self, i: usize) -> Option<I> {
            let mut p = null_mut();
            let r = m!(self.0, i; *mut *mut c_void = &mut p);
            I::ok(p, r)
        }
        /// Métodos `Servicio::GetX(gpu, **out)`.
        unsafe fn de_gpu(&self, i: usize, gpu: &I) -> Option<I> {
            let mut p = null_mut();
            let r = m!(self.0, i; *mut c_void = gpu.0, *mut *mut c_void = &mut p);
            I::ok(p, r)
        }
    }

    // Ranuras (índices de vtable). IADLXSystem NO hereda de IADLXInterface.
    const SYS_GPUS: usize = 1;
    const SYS_3D: usize = 7;
    const SYS_TUNING: usize = 8;
    const LIST_SIZE: usize = 3;
    const LIST_AT_GPU: usize = 11;
    const GPU_TYPE: usize = 5;
    const GPU_NAME: usize = 7;
    const TS_AT_FACTORY: usize = 4;
    const TS_RESET: usize = 5;
    const TS_SUP_AUTO: usize = 6;
    const TS_SUP_GFX: usize = 8;
    const TS_SUP_FAN: usize = 10;
    const TS_FAN: usize = 16;
    const FAN_RANGOS: usize = 3;
    const FAN_ESTADOS: usize = 4;
    const FAN_VALIDOS: usize = 6;
    const FAN_PONER: usize = 7;
    const FE_AT: usize = 11; // At_ManualFanTuningStateList
    const FE_VELOCIDAD: usize = 4; // SetFanSpeed de cada punto
    const TS_SUP_POWER: usize = 11;
    const TS_AUTO: usize = 12;
    const TS_GFX: usize = 14;
    const TS_POWER: usize = 17;
    const AT_SUP_UV: usize = 3;
    const AT_SUP_OC: usize = 4;
    const AT_START_UV: usize = 9;
    const AT_START_OC: usize = 10;
    const G2_MAXF_RANGE: usize = 6;
    const G2_MAXF_GET: usize = 7;
    const G2_MAXF_SET: usize = 8;
    const PW_RANGE: usize = 3;
    const PW_GET: usize = 4;
    const PW_SET: usize = 5;
    const S3D_ANTILAG: usize = 3;
    const S3D_CHILL: usize = 4;
    const S3D_FRTC: usize = 9;
    const S3D_BOOST: usize = 5;
    const S3D_RSR: usize = 14; // sin gráfica: es global
    const S3D1_AFMF: usize = 17; // en IADLX3DSettingsServices1
    const BO_SET: usize = 7;
    const RS_SET: usize = 5; // RSR y AFMF: IsSupported 3, IsEnabled 4, SetEnabled 5
    // Comunes a AntiLag/Chill/FRTC: IsSupported 3, IsEnabled 4.
    const X_SUP: usize = 3;
    const X_ON: usize = 4;
    const AL_SET: usize = 5;
    const CH_RANGE: usize = 5;
    const CH_MIN: usize = 6;
    const CH_MAX: usize = 7;
    const CH_SET: usize = 8;
    const CH_SET_MIN: usize = 9;
    const CH_SET_MAX: usize = 10;
    const FR_RANGE: usize = 5;
    const FR_GET: usize = 6;
    const FR_SET: usize = 7;
    const FR_SET_FPS: usize = 8;

    unsafe fn rsr(s3: &I) -> Option<I> {
        s3.obtener(S3D_RSR).filter(|x| x.bool_(X_SUP))
    }
    unsafe fn afmf(s3: &I) -> Option<I> {
        s3.qi("IADLX3DSettingsServices1")?.obtener(S3D1_AFMF).filter(|x| x.bool_(X_SUP))
    }

    // Oyente vacío para el ajuste automático (AMD lo pide; no esperamos nada).
    #[repr(C)]
    struct Oyente {
        vt: *const OyenteVt,
    }
    #[repr(C)]
    struct OyenteVt {
        on: unsafe extern "system" fn(*mut c_void, *mut c_void) -> u8,
    }
    unsafe extern "system" fn al_terminar(_: *mut c_void, _: *mut c_void) -> u8 {
        1
    }
    static OYENTE_VT: OyenteVt = OyenteVt { on: al_terminar };
    struct OyenteSync(Oyente);
    unsafe impl Sync for OyenteSync {}
    static OYENTE: OyenteSync = OyenteSync(Oyente { vt: &OYENTE_VT });

    /// ADLX abierto. Al soltarlo: ADLXTerminate y FreeLibrary.
    struct Adlx {
        dll: *mut c_void,
        sys: *mut c_void,
        fin: Option<unsafe extern "C" fn() -> Res>,
    }
    impl Drop for Adlx {
        fn drop(&mut self) {
            unsafe {
                if let Some(f) = self.fin {
                    f();
                }
                FreeLibrary(self.dll);
            }
        }
    }

    // Versión pedida: la del ejemplo Rust oficial de AMD (1.5), la aceptan drivers
    // desde 2023; todo lo que usamos existe desde ADLX 1.0.
    const VERSION: u64 = (1 << 48) | (5 << 32) | 124;

    fn abrir() -> Result<Adlx, String> {
        unsafe {
            let n: Vec<u16> = "amdadlx64.dll".encode_utf16().chain(Some(0)).collect();
            // Solo desde System32 (donde lo pone el controlador): el ayudante de administrador
            // también pasa por aquí.
            let dll = LoadLibraryExW(n.as_ptr(), null_mut(), 0x800);
            if dll.is_null() {
                return Err("No hay driver AMD con ADLX (amdadlx64.dll)".into());
            }
            let p = |s: &[u8]| GetProcAddress(dll, s.as_ptr());
            let ini = p(b"ADLXInitialize\0");
            let fin = p(b"ADLXTerminate\0");
            if ini.is_null() || fin.is_null() {
                FreeLibrary(dll);
                return Err("ADLX incompleto: actualiza el driver de AMD".into());
            }
            let ini: unsafe extern "C" fn(u64, *mut *mut c_void) -> Res = std::mem::transmute(ini);
            let fin: unsafe extern "C" fn() -> Res = std::mem::transmute(fin);
            let mut sys = null_mut();
            let r = ini(VERSION, &mut sys);
            if !bien(r) || sys.is_null() {
                fin();
                FreeLibrary(dll);
                return Err(format!("ADLX no arrancó (código {r}); actualiza el driver de AMD"));
            }
            Ok(Adlx { dll, sys, fin: Some(fin) })
        }
    }

    impl Adlx {
        unsafe fn servicio(&self, i: usize) -> Option<I> {
            let mut p = null_mut();
            let r = m!(self.sys, i; *mut *mut c_void = &mut p);
            I::ok(p, r)
        }
        unsafe fn gpus(&self) -> Vec<(I, String, bool)> {
            let mut v = Vec::new();
            let Some(lista) = self.servicio(SYS_GPUS) else { return v };
            let f: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(ranura(lista.0, LIST_SIZE));
            for k in 0..f(lista.0) {
                let mut gp = null_mut();
                let r = m!(lista.0, LIST_AT_GPU; u32 = k, *mut *mut c_void = &mut gp);
                let Some(g) = I::ok(gp, r) else { continue };
                let mut c: *const i8 = std::ptr::null();
                let nombre = if bien(m!(g.0, GPU_NAME; *mut *const i8 = &mut c)) && !c.is_null() {
                    std::ffi::CStr::from_ptr(c).to_string_lossy().into_owned()
                } else {
                    format!("Radeon {k}")
                };
                let tipo = g.int_(GPU_TYPE).unwrap_or(0);
                v.push((g, nombre, tipo == 2)); // 2 = GPUTYPE_DISCRETE
            }
            v
        }
    }

    fn info(a: &Adlx, g: &I, nombre: &str, dedicada: bool) -> GpuAmd {
        unsafe {
            let mut r = GpuAmd { nombre: nombre.into(), dedicada, ..Default::default() };
            if let Some(s3) = a.servicio(SYS_3D) {
                r.limitador_fps = s3.de_gpu(S3D_FRTC, g).map_or(false, |x| x.bool_(X_SUP));
                r.chill = s3.de_gpu(S3D_CHILL, g).map_or(false, |x| x.bool_(X_SUP));
                r.anti_lag = s3.de_gpu(S3D_ANTILAG, g).map_or(false, |x| x.bool_(X_SUP));
                r.boost = s3.de_gpu(S3D_BOOST, g).map_or(false, |x| x.bool_(X_SUP));
                r.afmf = afmf(&s3).is_some();
                r.rsr = rsr(&s3).is_some();
            }
            if let Some(ts) = a.servicio(SYS_TUNING) {
                r.de_fabrica = sup(&ts, TS_AT_FACTORY, g);
                if sup(&ts, TS_SUP_AUTO, g) {
                    if let Some(at) = ts.de_gpu(TS_AUTO, g).and_then(|x| x.qi("IADLXGPUAutoTuning")) {
                        r.undervolt_auto = at.bool_(AT_SUP_UV);
                        r.oc_auto = dedicada && at.bool_(AT_SUP_OC);
                    }
                }
                r.oc_manual = dedicada
                    && sup(&ts, TS_SUP_GFX, g)
                    && ts.de_gpu(TS_GFX, g).and_then(|x| x.qi("IADLXManualGraphicsTuning2")).is_some();
                r.potencia_manual = dedicada && sup(&ts, TS_SUP_POWER, g);
                r.ventiladores = dedicada && ventilador(&ts, g).is_some();
            }
            r
        }
    }

    /// `Servicio::IsX(gpu, *bool)`.
    unsafe fn sup(ts: &I, i: usize, g: &I) -> bool {
        let mut b: u8 = 0;
        bien(m!(ts.0, i; *mut c_void = g.0, *mut u8 = &mut b)) && b != 0
    }

    pub fn estado(respaldo: &Path) -> EstadoAmd {
        let pendiente = respaldo.exists();
        match abrir() {
            Err(e) => EstadoAmd { motivo: e, pendiente, ..Default::default() },
            Ok(a) => unsafe {
                let gpus = a.gpus().iter().map(|(g, n, d)| info(&a, g, n, *d)).collect();
                EstadoAmd { disponible: true, motivo: String::new(), gpus, pendiente }
            },
        }
    }

    pub fn aplicar(op: &OpcionesAmd, respaldo: &Path) -> Informe {
        let mut inf = Informe::default();
        if respaldo.exists() {
            // Hay algo sin deshacer de antes: primero volver a fábrica.
            let r = restaurar(respaldo);
            inf.omitido.extend(r.omitido);
            if respaldo.exists() {
                // Sin poder deshacer lo de antes, guardar encima perdería tus valores.
                inf.omitido.push("No pude devolver el ajuste anterior: no se cambia nada".into());
                return inf;
            }
        }
        let a = match abrir() {
            Ok(a) => a,
            Err(e) => {
                inf.omitido.push(e);
                return inf;
            }
        };
        unsafe {
            let gpus = a.gpus();
            if gpus.is_empty() {
                inf.omitido.push("No se encontró gráfica AMD".into());
                return inf;
            }
            // 1) Leer y guardar lo que había ANTES de tocar nada.
            let s3 = a.servicio(SYS_3D);
            let ts = a.servicio(SYS_TUNING);
            let mut previos: Vec<Previo> = Vec::new();
            for (g, n, _) in &gpus {
                let mut p = Previo { nombre: n.clone(), ..Default::default() };
                if let Some(s3) = &s3 {
                    if let Some(x) = s3.de_gpu(S3D_FRTC, g).filter(|x| x.bool_(X_SUP)) {
                        p.frtc = Some((x.bool_(X_ON), x.int_(FR_GET).unwrap_or(0)));
                    }
                    if let Some(x) = s3.de_gpu(S3D_CHILL, g).filter(|x| x.bool_(X_SUP)) {
                        p.chill = Some((x.bool_(X_ON), x.int_(CH_MIN).unwrap_or(0), x.int_(CH_MAX).unwrap_or(0)));
                    }
                    if let Some(x) = s3.de_gpu(S3D_ANTILAG, g).filter(|x| x.bool_(X_SUP)) {
                        p.anti_lag = Some(x.bool_(X_ON));
                    }
                    if let Some(x) = s3.de_gpu(S3D_BOOST, g).filter(|x| x.bool_(X_SUP)) {
                        p.boost = Some(x.bool_(X_ON));
                    }
                    if previos.is_empty() {
                        p.afmf = afmf(s3).map(|x| x.bool_(X_ON));
                        p.rsr = rsr(s3).map(|x| x.bool_(X_ON));
                    }
                }
                previos.push(p);
            }
            // Se marca tuning_tocado antes de tocar: si REX se cae a mitad, se resetea igual.
            let quiere_tuning = op.undervolt || op.overclock || op.ventiladores;
            if let Some(ts) = &ts {
                for ((g, _, _), p) in gpus.iter().zip(previos.iter_mut()) {
                    p.tuning_tocado = quiere_tuning && sup(ts, TS_AT_FACTORY, g);
                }
            }
            if !guardar_respaldo(respaldo, &previos) {
                inf.omitido.push("No se pudo guardar el respaldo: no se cambia nada".into());
                return inf;
            }

            // 2) Aplicar.
            for ((g, n, dedicada), p) in gpus.iter().zip(previos.iter()) {
                if let (Some(s3), Some(fps)) = (&s3, op.limitar_fps) {
                    limitar(s3, g, n, fps, p, &mut inf);
                }
                if op.anti_lag {
                    match (&s3, p.anti_lag) {
                        (_, None) | (None, _) => inf.omitido.push(format!("{n}: no tiene Anti-Lag")),
                        (_, Some(true)) => inf.omitido.push(format!("{n}: Anti-Lag ya estaba activo")),
                        (Some(s3), Some(false)) => {
                            let ok = s3.de_gpu(S3D_ANTILAG, g).map_or(false, |x| x.set_bool(AL_SET, true));
                            empujar(&mut inf, ok, format!("{n}: Anti-Lag activado"), format!("{n}: el driver no dejó activar Anti-Lag"));
                        }
                    }
                }
                if op.boost {
                    activar(&s3, p.boost, &mut inf, n, "Radeon Boost", |s3| s3.de_gpu(S3D_BOOST, g), BO_SET);
                }
                if quiere_tuning {
                    match &ts {
                        None => inf.omitido.push(format!("{n}: sin ajuste de GPU")),
                        Some(_) if !p.tuning_tocado => inf.omitido.push(format!(
                            "{n}: tienes tu propio ajuste en Adrenalin; REX no lo toca"
                        )),
                        Some(ts) => {
                            afinar(ts, g, n, *dedicada, op, &mut inf);
                            if op.ventiladores && *dedicada {
                                if op.undervolt && !op.overclock {
                                    // El ajuste automático de AMD y el manual no pueden ir juntos.
                                    inf.omitido.push(format!("{n}: con el undervolt automático, AMD maneja los ventiladores"));
                                } else {
                                    let ok = ventiladores(ts, g);
                                    empujar(&mut inf, ok, format!("{n}: ventiladores al máximo"), format!("{n}: el controlador no dejó subir los ventiladores"));
                                }
                            }
                        }
                    }
                }
            }
            // Globales (una sola vez).
            let p0 = &previos[0];
            if op.afmf {
                activar(&s3, p0.afmf, &mut inf, "AMD", "Fluid Motion Frames", |s3| afmf(s3), RS_SET);
            }
            if op.rsr {
                activar(&s3, p0.rsr, &mut inf, "AMD", "Radeon Super Resolution", |s3| rsr(s3), RS_SET);
            }
        }
        inf
    }

    /// Enciende un ajuste de sí/no que estaba apagado (si ya estaba encendido, lo deja).
    unsafe fn activar(s3: &Option<I>, antes: Option<bool>, inf: &mut Informe, n: &str, que: &str, coger: impl Fn(&I) -> Option<I>, set: usize) {
        match (s3, antes) {
            (None, _) | (_, None) => inf.omitido.push(format!("{n}: no tiene {que}")),
            (_, Some(true)) => inf.omitido.push(format!("{n}: {que} ya estaba activo")),
            (Some(s3), Some(false)) => {
                let ok = coger(s3).map_or(false, |x| x.set_bool(set, true));
                empujar(inf, ok, format!("{n}: {que} activado"), format!("{n}: el controlador no dejó activar {que}"));
            }
        }
    }

    fn empujar(inf: &mut Informe, ok: bool, si: String, no: String) {
        if ok { inf.hecho.push(si) } else { inf.omitido.push(no) }
    }

    unsafe fn limitar(s3: &I, g: &I, n: &str, fps: i32, p: &Previo, inf: &mut Informe) {
        if matches!(p.frtc, Some((true, _))) || matches!(p.chill, Some((true, _, _))) {
            inf.omitido.push(format!("{n}: ya tenías un límite de FPS en Adrenalin; se respeta"));
            return;
        }
        if p.frtc.is_some() {
            if let Some(x) = s3.de_gpu(S3D_FRTC, g) {
                let r = x.rango(FR_RANGE).unwrap_or(Rango { min: 30, max: 300, paso: 1 });
                let f = fps_en_rango(fps, r.min, r.max);
                // Hay controladores que solo aceptan el número con el límite encendido.
                x.set_int(FR_SET_FPS, f);
                let ok = x.set_bool(FR_SET, true) && (x.int_(FR_GET) == Some(f) || x.set_int(FR_SET_FPS, f));
                if !ok { x.set_bool(FR_SET, false); }
                return empujar(inf, ok, format!("{n}: FPS limitados a {f}"), format!("{n}: el driver no dejó limitar FPS"));
            }
        }
        if p.chill.is_some() {
            if let Some(x) = s3.de_gpu(S3D_CHILL, g) {
                let r = x.rango(CH_RANGE).unwrap_or(Rango { min: 30, max: 300, paso: 1 });
                let f = fps_en_rango(fps, r.min, r.max);
                // Primero máx y luego mín para no dejar nunca mín > máx.
                x.set_int(CH_SET_MAX, f);
                x.set_int(CH_SET_MIN, f);
                let ok = x.set_bool(CH_SET, true)
                    && (x.int_(CH_MAX) == Some(f) || x.set_int(CH_SET_MAX, f))
                    && (x.int_(CH_MIN) == Some(f) || x.set_int(CH_SET_MIN, f));
                if !ok { x.set_bool(CH_SET, false); }
                return empujar(inf, ok, format!("{n}: FPS limitados a {f} (Chill)"), format!("{n}: el driver no dejó limitar FPS"));
            }
        }
        inf.omitido.push(format!("{n}: no tiene limitador de FPS"));
    }

    unsafe fn ventilador(ts: &I, g: &I) -> Option<I> {
        if !sup(ts, TS_SUP_FAN, g) { return None; }
        ts.de_gpu(TS_FAN, g)?.qi("IADLXManualFanTuning")
    }

    /// Toda la curva a la velocidad más alta del rango de AMD. La deshace «volver a fábrica».
    unsafe fn ventiladores(ts: &I, g: &I) -> bool {
        let Some(v) = ventilador(ts, g) else { return false };
        let (mut vel, mut temp) = (Rango::default(), Rango::default());
        if !bien(m!(v.0, FAN_RANGOS; *mut Rango = &mut vel, *mut Rango = &mut temp)) || vel.max <= 0 { return false; }
        let Some(curva) = v.obtener(FAN_ESTADOS) else { return false };
        let f: unsafe extern "system" fn(*mut c_void) -> u32 = std::mem::transmute(ranura(curva.0, LIST_SIZE));
        let puntos = f(curva.0);
        for k in 0..puntos {
            let mut p = null_mut();
            let r = m!(curva.0, FE_AT; u32 = k, *mut *mut c_void = &mut p);
            if !I::ok(p, r).is_some_and(|p| p.set_int(FE_VELOCIDAD, vel.max)) { return false; }
        }
        let mut malo = -1i32;
        puntos > 0
            && bien(m!(v.0, FAN_VALIDOS; *mut c_void = curva.0, *mut i32 = &mut malo))
            && malo == -1
            && bien(m!(v.0, FAN_PONER; *mut c_void = curva.0))
    }

    unsafe fn afinar(ts: &I, g: &I, n: &str, dedicada: bool, op: &OpcionesAmd, inf: &mut Informe) {
        let auto = if sup(ts, TS_SUP_AUTO, g) { ts.de_gpu(TS_AUTO, g).and_then(|x| x.qi("IADLXGPUAutoTuning")) } else { None };
        let oyente = &OYENTE.0 as *const Oyente as *mut c_void;
        if op.overclock && dedicada {
            // OC manual +5 % al reloj máximo (RDNA2 en adelante), dentro del rango.
            let g2 = if sup(ts, TS_SUP_GFX, g) { ts.de_gpu(TS_GFX, g).and_then(|x| x.qi("IADLXManualGraphicsTuning2")) } else { None };
            let mut hecho = false;
            if let Some(g2) = g2 {
                if let (Some(r), Some(v)) = (g2.rango(G2_MAXF_RANGE), g2.int_(G2_MAXF_GET)) {
                    let nuevo = mas_cinco(v, r.min, r.max, r.paso);
                    if nuevo > v && g2.set_int(G2_MAXF_SET, nuevo) {
                        inf.hecho.push(format!("{n}: reloj máx. {v} → {nuevo} MHz (+5 %)"));
                        hecho = true;
                    }
                }
            } else if let Some(at) = auto.as_ref().filter(|x| x.bool_(AT_SUP_OC)) {
                // Sin ajuste manual: el overclock automático validado por AMD.
                hecho = bien(m!(at.0, AT_START_OC; *mut c_void = oyente));
                if hecho {
                    inf.hecho.push(format!("{n}: overclock automático de AMD"));
                }
            }
            if !hecho {
                inf.omitido.push(format!("{n}: el driver no dejó subir el reloj"));
            }
            if sup(ts, TS_SUP_POWER, g) {
                if let Some(pw) = ts.de_gpu(TS_POWER, g).and_then(|x| x.qi("IADLXManualPowerTuning")) {
                    if let (Some(r), Some(v)) = (pw.rango(PW_RANGE), pw.int_(PW_GET)) {
                        let nuevo = 5.clamp(r.min, r.max);
                        if nuevo > v && pw.set_int(PW_SET, nuevo) {
                            inf.hecho.push(format!("{n}: potencia {v} % → +{nuevo} %"));
                        }
                    }
                }
            }
            return; // OC y undervolt automático no se mezclan.
        }
        if op.overclock && !dedicada {
            inf.omitido.push(format!("{n}: gráfica integrada, sin overclock"));
        }
        if op.undervolt {
            match auto.as_ref().filter(|x| x.bool_(AT_SUP_UV)) {
                Some(at) => {
                    let ok = bien(m!(at.0, AT_START_UV; *mut c_void = oyente));
                    empujar(inf, ok, format!("{n}: undervolt automático de AMD"), format!("{n}: el driver no dejó hacer undervolt"));
                }
                None => inf.omitido.push(format!("{n}: no tiene undervolt automático")),
            }
        }
    }

    pub fn restaurar(respaldo: &Path) -> Informe {
        let mut inf = Informe::default();
        let Some(previos) = leer_respaldo(respaldo) else {
            let _ = std::fs::remove_file(respaldo);
            return inf;
        };
        let a = match abrir() {
            Ok(a) => a,
            Err(e) => {
                // Sin ADLX no se puede deshacer: se conserva el respaldo para otro intento.
                inf.omitido.push(e);
                return inf;
            }
        };
        let mut todo = true;
        unsafe {
            let s3 = a.servicio(SYS_3D);
            let ts = a.servicio(SYS_TUNING);
            for (g, n, _) in a.gpus() {
                let Some(p) = previos.iter().find(|p| p.nombre == n) else { continue };
                if let Some(s3) = &s3 {
                    if let (Some((on, fps)), Some(x)) = (p.frtc, s3.de_gpu(S3D_FRTC, &g)) {
                        // El número primero, con el límite aún encendido.
                        if fps > 0 { x.set_int(FR_SET_FPS, fps); }
                        if !on { x.set_bool(FR_SET, false); }
                    }
                    if let (Some((on, mn, mx)), Some(x)) = (p.chill, s3.de_gpu(S3D_CHILL, &g)) {
                        // Mín primero si baja, máx primero si sube: nunca mín > máx.
                        if mn > 0 && mx >= mn { x.set_int(CH_SET_MIN, mn); x.set_int(CH_SET_MAX, mx); x.set_int(CH_SET_MIN, mn); }
                        if !on { x.set_bool(CH_SET, false); }
                    }
                    if let (Some(on), Some(x)) = (p.anti_lag, s3.de_gpu(S3D_ANTILAG, &g)) {
                        if x.bool_(X_ON) != on { x.set_bool(AL_SET, on); }
                    }
                    if let (Some(on), Some(x)) = (p.boost, s3.de_gpu(S3D_BOOST, &g)) {
                        if x.bool_(X_ON) != on { x.set_bool(BO_SET, on); }
                    }
                    if let (Some(on), Some(x)) = (p.afmf, afmf(s3)) {
                        if x.bool_(X_ON) != on { x.set_bool(RS_SET, on); }
                    }
                    if let (Some(on), Some(x)) = (p.rsr, rsr(s3)) {
                        if x.bool_(X_ON) != on { x.set_bool(RS_SET, on); }
                    }
                }
                if p.tuning_tocado {
                    let ok = ts.as_ref().map_or(false, |ts| bien(m!(ts.0, TS_RESET; *mut c_void = g.0)));
                    todo &= ok;
                    empujar(&mut inf, ok, format!("{n}: gráfica de vuelta a fábrica"), format!("{n}: no se pudo volver a fábrica; usa «Restablecer» en Adrenalin"));
                }
                inf.hecho.push(format!("{n}: ajustes de juego deshechos"));
            }
        }
        if todo {
            let _ = std::fs::remove_file(respaldo);
        }
        inf
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cinco_por_ciento_en_rango() {
        assert_eq!(mas_cinco(2500, 500, 3000, 1), 2625);
        assert_eq!(mas_cinco(2900, 500, 3000, 1), 3000);
        assert_eq!(mas_cinco(2500, 500, 3000, 10), 2620);
        assert_eq!(fps_en_rango(141, 30, 300), 141);
        assert_eq!(fps_en_rango(10, 30, 300), 30);
    }

    #[test]
    fn respaldo_ida_y_vuelta() {
        let d = std::env::temp_dir().join("rex_amd_prueba/respaldo.json");
        let p = vec![Previo { nombre: "RX".into(), tuning_tocado: true, frtc: Some((false, 60)), chill: None, anti_lag: Some(false), ..Default::default() }];
        assert!(guardar_respaldo(&d, &p));
        let l = leer_respaldo(&d).unwrap();
        assert_eq!(l[0].nombre, "RX");
        assert!(l[0].tuning_tocado);
        assert!(recuperar(&d).is_some());
        let _ = std::fs::remove_file(&d);
    }
}
