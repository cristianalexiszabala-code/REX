//! Dentro de DirectX 9. Cada textura del juego lleva pegada (datos privados, que mueren con ella)
//! una ficha con su estado, igual que en rex-gancho. Dos diferencias: casi ningún juego permite
//! usar DirectX desde otro hilo, así que todo se lee, se crea y se suelta en el hilo del juego
//! (poco a poco); y las que viven solo en la gráfica no se pueden leer, así que se copia lo que
//! el juego les sube.
use crate::formato::{fila, Cabeza};
use crate::luz;
use crate::taller::{self, ajustes, CUENTAS};
use std::cell::Cell;
use std::ffi::c_void;
use std::mem::{transmute, ManuallyDrop};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering::*};
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use windows::core::{IUnknown, Interface, GUID, HRESULT};
use windows::Win32::Graphics::Direct3D9::*;

const FICHA: GUID = GUID::from_u128(0x6b1f0c52_9d3e_4a55_8a07_52455854_4539);
const LADO_MIN: u32 = 32;
const LADO_MAX: u32 = 2600;
/// Una imagen se lee cuando lleva este rato sin que el juego la cambie.
const QUIETA_MS: u64 = 250;
/// Cambia más veces que esto (lo que llega por partes cuenta una vez): es un video o una letra que se va armando. Se deja en paz.
const CAMBIOS_MAX: u32 = 40;
/// Entre una lectura y otra, y entre una mejorada creada y otra, para que no dé tirones.
const PAUSA_MS: u64 = 8;
/// Copias de lo subido a la gráfica que esperan a que la imagen se quede quieta.
const ORIGEN_MAX: usize = if cfg!(target_pointer_width = "32") { 48 << 20 } else { 192 << 20 };

const NUEVA: u8 = 0;
const LEYENDO: u8 = 1;
const PUESTA: u8 = 2;
const DEJADA: u8 = 3;
/// No hay mejorada de lo que tiene ahora; si el juego la cambia se vuelve a mirar.
const SIN: u8 = 4;

const DXT1: D3DFORMAT = D3DFORMAT(u32::from_le_bytes(*b"DXT1"));
const DXT3: D3DFORMAT = D3DFORMAT(u32::from_le_bytes(*b"DXT3"));
const DXT5: D3DFORMAT = D3DFORMAT(u32::from_le_bytes(*b"DXT5"));
/// D3DUSAGE_RENDERTARGET, DEPTHSTENCIL, DYNAMIC y AUTOGENMIPMAP.
const USOS_NO: u32 = 0x1 | 0x2 | 0x200 | 0x400;
const SOLO_LEER: u32 = 0x10;

/// El número con el que REX conoce cada formato (el de DirectX 11).
fn dxgi(f: D3DFORMAT) -> Option<u32> {
    match f { D3DFMT_A8R8G8B8 => Some(87), D3DFMT_X8R8G8B8 => Some(88), DXT1 => Some(71), DXT3 => Some(74), DXT5 => Some(77), _ => None }
}

struct Estado {
    fase: AtomicU8,
    cambios: AtomicU32,
    /// Cuántas veces cambió después de un rato quieta.
    tandas: AtomicU32,
    cambio_ms: AtomicU64,
    /// La mejorada, con una referencia propia.
    hd: AtomicPtr<c_void>,
    /// Vive solo en la gráfica: lo último que el juego le subió.
    origen: Mutex<Option<(Cabeza, Vec<u8>)>>,
    /// Leída del disco, esperando que el hilo del juego la cree.
    pendiente: Mutex<Option<(Cabeza, Vec<u8>)>>,
    gastada: AtomicU64,
}

static ORIGENES: AtomicUsize = AtomicUsize::new(0);
/// Mejoradas que ya no se usan. No se sueltan mientras DirectX destruye la del juego.
static BASURA: Mutex<Vec<usize>> = Mutex::new(vec![]);
static HAY_BASURA: AtomicBool = AtomicBool::new(false);
static ULTIMA_LEIDA: AtomicU64 = AtomicU64::new(0);
static ULTIMA_CREADA: AtomicU64 = AtomicU64::new(0);
thread_local!(pub(crate) static ADENTRO: Cell<bool> = const { Cell::new(false) });

fn cerrojo<T>(m: &Mutex<T>) -> MutexGuard<'_, T> { m.lock().unwrap_or_else(|p| p.into_inner()) }

impl Estado {
    fn nuevo(fase: u8) -> Arc<Estado> {
        Arc::new(Estado { fase: AtomicU8::new(fase), cambios: AtomicU32::new(0), tandas: AtomicU32::new(0), cambio_ms: AtomicU64::new(ahora()), hd: Default::default(), origen: Mutex::new(None), pendiente: Mutex::new(None), gastada: AtomicU64::new(0) })
    }
    fn guardar_origen(&self, nuevo: Option<(Cabeza, Vec<u8>)>) {
        let mut o = cerrojo(&self.origen);
        if let Some((_, d)) = o.take() { ORIGENES.fetch_sub(d.len(), Relaxed); }
        if let Some((c, d)) = nuevo {
            if ORIGENES.load(Relaxed) + d.len() <= ORIGEN_MAX { ORIGENES.fetch_add(d.len(), Relaxed); *o = Some((c, d)); }
        }
    }
    fn sacar_origen(&self) -> Option<(Cabeza, Vec<u8>)> {
        let o = cerrojo(&self.origen).take();
        if let Some((_, d)) = &o { ORIGENES.fetch_sub(d.len(), Relaxed); }
        o
    }
    fn soltar_hd(&self) {
        let v = self.hd.swap(std::ptr::null_mut(), AcqRel);
        if !v.is_null() { cerrojo(&BASURA).push(v as usize); HAY_BASURA.store(true, Release); }
        *cerrojo(&self.pendiente) = None;
        CUENTAS.gastada.fetch_sub(self.gastada.swap(0, AcqRel), Relaxed);
    }
    fn cambiada(&self) {
        if self.fase.load(Acquire) == DEJADA { return; }
        let t = ahora();
        let n = if t.saturating_sub(self.cambio_ms.swap(t, AcqRel)) >= QUIETA_MS { self.tandas.fetch_add(1, AcqRel) + 1 } else { self.tandas.load(Relaxed) };
        self.cambios.fetch_add(1, AcqRel);
        self.soltar_hd();
        self.guardar_origen(None);
        self.fase.store(if n > CAMBIOS_MAX { DEJADA } else { NUEVA }, Release);
    }
}
impl Drop for Estado {
    fn drop(&mut self) {
        self.soltar_hd();
        self.guardar_origen(None);
    }
}

unsafe fn tirar_basura() {
    if !HAY_BASURA.swap(false, AcqRel) { return; }
    let v = std::mem::take(&mut *cerrojo(&BASURA));
    for p in v { drop(IUnknown::from_raw(p as *mut c_void)); }
}

// ───────── la ficha: un objeto COM mínimo que DirectX suelta junto con la textura ─────────
#[repr(C)]
struct Ficha { tabla: *const TablaFicha, cuenta: AtomicUsize, estado: Arc<Estado> }
#[repr(C)]
struct TablaFicha {
    consultar: unsafe extern "system" fn(*mut Ficha, *const GUID, *mut *mut c_void) -> HRESULT,
    sumar: unsafe extern "system" fn(*mut Ficha) -> u32,
    soltar: unsafe extern "system" fn(*mut Ficha) -> u32,
}
static TABLA: TablaFicha = TablaFicha { consultar, sumar, soltar };
unsafe extern "system" fn consultar(f: *mut Ficha, id: *const GUID, sale: *mut *mut c_void) -> HRESULT {
    if *id == IUnknown::IID { sumar(f); *sale = f as *mut c_void; return HRESULT(0); }
    *sale = std::ptr::null_mut();
    HRESULT(0x80004002u32 as i32)
}
unsafe extern "system" fn sumar(f: *mut Ficha) -> u32 { (*f).cuenta.fetch_add(1, AcqRel) as u32 + 1 }
unsafe extern "system" fn soltar(f: *mut Ficha) -> u32 {
    let n = (*f).cuenta.fetch_sub(1, AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(f)); }
    n as u32
}

unsafe fn ficha(t: &IDirect3DTexture9) -> Option<Arc<Estado>> {
    let (mut p, mut n) = (std::ptr::null_mut::<Ficha>(), size_of::<*mut c_void>() as u32);
    t.GetPrivateData(&FICHA, &mut p as *mut _ as *mut c_void, &mut n).ok()?;
    if p.is_null() { return None; }
    let e = (*p).estado.clone();
    soltar(p);
    Some(e)
}
unsafe fn pegar(t: &IDirect3DTexture9, estado: Arc<Estado>) {
    let f = Box::into_raw(Box::new(Ficha { tabla: &TABLA, cuenta: AtomicUsize::new(1), estado }));
    // Con D3DSPD_IUNKNOWN va el puntero del objeto, no un puntero a él.
    let _ = t.SetPrivateData(&FICHA, f as *const c_void, size_of::<*mut c_void>() as u32, D3DSPD_IUNKNOWN as u32);
    soltar(f);
}

fn ahora() -> u64 {
    static T: OnceLock<std::time::Instant> = OnceLock::new();
    T.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}
fn turno(ultima: &AtomicU64) -> bool {
    let t = ahora();
    if t < ultima.load(Relaxed) + PAUSA_MS { return false; }
    ultima.store(t, Relaxed);
    true
}

// ───────── desvíos ─────────
/// ¿Ya se desvió esta dirección? (la anota si no)
fn puesto(donde: usize) -> bool {
    static P: Mutex<Vec<usize>> = Mutex::new(vec![]);
    let mut p = cerrojo(&P);
    if p.contains(&donde) { return true; }
    p.push(donde);
    false
}

/// La misma función de DirectX puede estar en varias direcciones (según la clase de objeto):
/// cada una guarda a dónde iba.
macro_rules! desvio {
    ($n:ident, ($($a:ident: $t:ty),*) -> $r:ty, $cuerpo:ident) => {
        mod $n {
            use super::*;
            pub type F = unsafe extern "system" fn($($t),*) -> $r;
            static VA: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
            static N: AtomicUsize = AtomicUsize::new(0);
            #[allow(clippy::too_many_arguments)]
            unsafe extern "system" fn pasa<const I: usize>($($a: $t),*) -> $r {
                let va: F = transmute(VA[I].load(Acquire));
                super::$cuerpo(va, $($a),*)
            }
            pub unsafe fn enganchar(donde: usize) {
                if puesto(donde) { return; }
                let i = N.fetch_add(1, AcqRel);
                if i >= 4 { return; }
                let m = [pasa::<0> as F, pasa::<1> as F, pasa::<2> as F, pasa::<3> as F][i];
                let Ok(va) = minhook::MinHook::create_hook(donde as *mut c_void, m as *mut c_void) else { return mal() };
                VA[i].store(va as usize, Release);
                if minhook::MinHook::enable_hook(donde as *mut c_void).is_err() { mal() }
            }
        }
    };
}
static FALLO: AtomicBool = AtomicBool::new(false);
fn mal() { FALLO.store(true, Relaxed); }

type P = *mut c_void;
desvio!(crear, (d: P, a: u32, t: i32, w: P, f: u32, pp: P, sale: *mut P) -> HRESULT, al_crear);
desvio!(crear_ex, (d: P, a: u32, t: i32, w: P, f: u32, pp: P, modo: P, sale: *mut P) -> HRESULT, al_crear_ex);
desvio!(soltar_dev, (d: P) -> u32, al_soltar);
desvio!(textura, (d: P, etapa: u32, t: P) -> HRESULT, al_poner_textura);
desvio!(subir, (d: P, o: P, a: P) -> HRESULT, al_subir);
desvio!(subir_sup, (d: P, o: P, ro: *const c_void, a: P, p: *const [i32; 2]) -> HRESULT, al_subir_sup);
desvio!(estirar, (d: P, o: P, ro: *const c_void, a: P, ra: *const c_void, f: i32) -> HRESULT, al_estirar);
desvio!(abrir_tex, (t: P, nivel: u32, sale: *mut D3DLOCKED_RECT, r: *const c_void, f: u32) -> HRESULT, al_abrir_tex);
desvio!(muestreo, (d: P, etapa: u32, que: i32, valor: u32) -> HRESULT, al_muestreo);
desvio!(reiniciar, (d: P, pp: P) -> HRESULT, al_reiniciar);
desvio!(reiniciar_ex, (d: P, pp: P, modo: P) -> HRESULT, al_reiniciar_ex);
desvio!(abrir_sup, (s: P, sale: *mut D3DLOCKED_RECT, r: *const c_void, f: u32) -> HRESULT, al_abrir_sup);

// Solo con ray tracing (luz.rs).
desvio!(hondo, (d: P, w: u32, h: u32, f: u32, ms: i32, q: u32, x: i32, sale: *mut P, c: P) -> HRESULT, al_crear_hondo);
desvio!(blanco, (d: P, i: u32, s: P) -> HRESULT, al_poner_blanco);
desvio!(poner_hondo, (d: P, s: P) -> HRESULT, al_poner_hondo);
desvio!(limpiar, (d: P, n: u32, r: P, q: u32, c: u32, z: f32, e: u32) -> HRESULT, al_limpiar);
desvio!(dibujar, (d: P, t: i32, a: u32, n: u32) -> HRESULT, al_dibujar);
desvio!(dibujar_i, (d: P, t: i32, b: i32, m: u32, v: u32, a: u32, n: u32) -> HRESULT, al_dibujar_i);
desvio!(dibujar_up, (d: P, t: i32, n: u32, v: P, p: u32) -> HRESULT, al_dibujar_up);
desvio!(dibujar_iup, (d: P, t: i32, m: u32, v: u32, n: u32, i: P, f: u32, p: P, s: u32) -> HRESULT, al_dibujar_iup);
desvio!(ensenar, (d: P, a: P, b: P, w: P, r: P) -> HRESULT, al_ensenar);
desvio!(ensenar_ex, (d: P, a: P, b: P, w: P, r: P, f: u32) -> HRESULT, al_ensenar_ex);
desvio!(ensenar_sc, (c: P, a: P, b: P, w: P, r: P, f: u32) -> HRESULT, al_ensenar_sc);

/// Un fallo nuestro no llega al juego.
fn seguro(f: impl FnOnce()) { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); }
#[allow(clippy::too_many_arguments)]
unsafe fn al_crear_hondo(va: hondo::F, d: P, w: u32, h: u32, f: u32, ms: i32, q: u32, x: i32, sale: *mut P, c: P) -> HRESULT {
    if let Some(Some(r)) = aparte(|| luz::hondo(d, w, h, D3DFORMAT(f), ms, sale)) { return r; }
    va(d, w, h, f, ms, q, x, sale, c)
}
unsafe fn al_poner_blanco(va: blanco::F, d: P, i: u32, s: P) -> HRESULT {
    let r = va(d, i, s);
    if r.is_ok() && !ADENTRO.get() { seguro(|| luz::blanco(i, s)); }
    r
}
unsafe fn al_poner_hondo(va: poner_hondo::F, d: P, s: P) -> HRESULT {
    let r = va(d, s);
    if r.is_ok() && !ADENTRO.get() { seguro(|| luz::prof(s)); }
    r
}
#[allow(clippy::too_many_arguments)]
unsafe fn al_limpiar(va: limpiar::F, d: P, n: u32, r: P, q: u32, c: u32, z: f32, e: u32) -> HRESULT { seguro(|| luz::limpia(d, q, z)); va(d, n, r, q, c, z, e) }
unsafe fn al_dibujar(va: dibujar::F, d: P, t: i32, a: u32, n: u32) -> HRESULT { seguro(|| luz::dibuja(d)); va(d, t, a, n) }
#[allow(clippy::too_many_arguments)]
unsafe fn al_dibujar_i(va: dibujar_i::F, d: P, t: i32, b: i32, m: u32, v: u32, a: u32, n: u32) -> HRESULT { seguro(|| luz::dibuja(d)); va(d, t, b, m, v, a, n) }
unsafe fn al_dibujar_up(va: dibujar_up::F, d: P, t: i32, n: u32, v: P, p: u32) -> HRESULT { seguro(|| luz::dibuja(d)); va(d, t, n, v, p) }
#[allow(clippy::too_many_arguments)]
unsafe fn al_dibujar_iup(va: dibujar_iup::F, d: P, t: i32, m: u32, v: u32, n: u32, i: P, f: u32, p: P, s: u32) -> HRESULT { seguro(|| luz::dibuja(d)); va(d, t, m, v, n, i, f, p, s) }
thread_local!(static ENSENANDO: Cell<bool> = const { Cell::new(false) });
/// Una función de enseñar puede llamar a otra por dentro: el cuadro se cierra una sola vez.
unsafe fn cierra(d: P, va: impl FnOnce() -> HRESULT) -> HRESULT {
    if ENSENANDO.replace(true) { return va(); }
    seguro(|| luz::ensena(d));
    let r = va();
    ENSENANDO.set(false);
    r
}
unsafe fn al_ensenar(va: ensenar::F, d: P, a: P, b: P, w: P, r: P) -> HRESULT { cierra(d, || va(d, a, b, w, r)) }
unsafe fn al_ensenar_ex(va: ensenar_ex::F, d: P, a: P, b: P, w: P, r: P, f: u32) -> HRESULT { cierra(d, || va(d, a, b, w, r, f)) }
unsafe fn al_ensenar_sc(va: ensenar_sc::F, c: P, a: P, b: P, w: P, r: P, f: u32) -> HRESULT {
    let d = IDirect3DSwapChain9::from_raw_borrowed(&c).and_then(|s| s.GetDevice().ok());
    cierra(d.as_ref().map_or(std::ptr::null_mut(), |d| d.as_raw()), || va(c, a, b, w, r, f))
}
/// D3DCREATE_PUREDEVICE: con él DirectX no cuenta qué tiene puesto el juego, y hay que dejárselo igual.
const PURO: u32 = 0x10;
fn usos(f: u32) -> u32 { if luz::nivel() > 0 { f & !PURO } else { f } }
unsafe fn con_rayos(d: &IDirect3DDevice9) {
    if luz::nivel() == 0 { return; }
    luz::preparar();
    let t = ManuallyDrop::new(d.vtable());
    hondo::enganchar(t.CreateDepthStencilSurface as usize);
    blanco::enganchar(t.SetRenderTarget as usize);
    poner_hondo::enganchar(t.SetDepthStencilSurface as usize);
    limpiar::enganchar(t.Clear as usize);
    dibujar::enganchar(t.DrawPrimitive as usize);
    dibujar_i::enganchar(t.DrawIndexedPrimitive as usize);
    dibujar_up::enganchar(t.DrawPrimitiveUP as usize);
    dibujar_iup::enganchar(t.DrawIndexedPrimitiveUP as usize);
    ensenar::enganchar(t.Present as usize);
    reiniciar::enganchar(t.Reset as usize);
    if let Ok(e) = d.cast::<IDirect3DDevice9Ex>() { ensenar_ex::enganchar(e.vtable().PresentEx as usize); reiniciar_ex::enganchar(e.vtable().ResetEx as usize); }
    if let Ok(s) = d.GetSwapChain(0) { ensenar_sc::enganchar(s.vtable().Present as usize); }
    aparte(|| luz::estrenar(d));
}

/// Lo nuestro nunca debe tumbar al juego ni contarse a sí mismo.
pub(crate) unsafe fn aparte<R>(f: impl FnOnce() -> R) -> Option<R> {
    if ADENTRO.get() { return None; }
    ADENTRO.set(true);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).ok();
    ADENTRO.set(false);
    r
}

unsafe fn al_crear(va: crear::F, d: P, a: u32, t: i32, w: P, f: u32, pp: P, sale: *mut P) -> HRESULT {
    let r = va(d, a, t, w, usos(f), pp, sale);
    if r.is_ok() && !sale.is_null() { dispositivo(*sale); }
    r
}
#[allow(clippy::too_many_arguments)]
unsafe fn al_crear_ex(va: crear_ex::F, d: P, a: u32, t: i32, w: P, f: u32, pp: P, modo: P, sale: *mut P) -> HRESULT {
    let r = va(d, a, t, w, usos(f), pp, modo, sale);
    if r.is_ok() && !sale.is_null() { dispositivo(*sale); }
    r
}

/// El juego va a soltar el dispositivo: antes se van las mejoradas sin dueño, que lo retienen.
unsafe fn al_soltar(va: soltar_dev::F, d: P) -> u32 {
    if HAY_BASURA.load(Acquire) { aparte(|| tirar_basura()); }
    let n = va(d);
    if ADENTRO.get() { n } else { luz::quedan(d, n) }
}

unsafe fn al_poner_textura(va: textura::F, d: P, etapa: u32, t: P) -> HRESULT {
    let otra = if t.is_null() { None } else { aparte(|| { tirar_basura(); mirar(d, t) }).flatten() };
    va(d, etapa, otra.unwrap_or(t))
}

/// Solo las texturas planas: ni cubos ni volúmenes.
unsafe fn plana(t: &P) -> Option<&IDirect3DTexture9> {
    let b = IDirect3DBaseTexture9::from_raw_borrowed(t)?;
    (b.GetType() == D3DRTYPE_TEXTURE).then_some(())?;
    IDirect3DTexture9::from_raw_borrowed(t)
}

unsafe fn medidas(t: &IDirect3DTexture9) -> Option<D3DSURFACE_DESC> {
    let mut d = D3DSURFACE_DESC::default();
    t.GetLevelDesc(0, &mut d).ok()?;
    Some(d)
}

/// Primera vez que se ve: se decide si sirve y se vigila si el juego la abre para escribir.
unsafe fn estrenar(t: &IDirect3DTexture9) -> Arc<Estado> {
    let sirve = medidas(t).is_some_and(|d| d.Usage & USOS_NO == 0 && matches!(d.Pool, D3DPOOL_MANAGED | D3DPOOL_DEFAULT)
        && d.Width.min(d.Height) >= LADO_MIN && d.Width.max(d.Height) <= LADO_MAX && dxgi(d.Format).is_some()
        // Tablas de color (un cubo desplegado): al doble dejarían los colores mal.
        && d.Width != d.Height * d.Height && d.Height != d.Width * d.Width);
    let e = Estado::nuevo(if sirve { NUEVA } else { DEJADA });
    pegar(t, e.clone());
    if sirve {
        abrir_tex::enganchar(t.vtable().LockRect as usize);
        if let Ok(s) = t.GetSurfaceLevel(0) { abrir_sup::enganchar(s.vtable().LockRect as usize); }
    }
    e
}

/// Qué textura poner en lugar de esta. None = la del juego.
unsafe fn mirar(dev: P, t: P) -> Option<P> {
    let t = plana(&t)?;
    let e = match ficha(t) { Some(e) => e, None => estrenar(t) };
    match e.fase.load(Acquire) {
        PUESTA => {
            let h = e.hd.load(Acquire);
            if !h.is_null() { return Some(h); }
        }
        LEYENDO => {
            let mut p = cerrojo(&e.pendiente);
            if p.is_none() || !turno(&ULTIMA_CREADA) { return None; }
            let (c, datos) = p.take()?;
            drop(p);
            taller::traza("subir");
            let h = IDirect3DDevice9::from_raw_borrowed(&dev).and_then(|d| crear_hd(d, c, &datos));
            let Some(h) = h else { e.soltar_hd(); e.fase.store(DEJADA, Release); return None };
            taller::traza("lista");
            let h = h.into_raw();
            e.hd.store(h, Release);
            e.fase.store(PUESTA, Release);
            CUENTAS.puestas.fetch_add(1, Relaxed);
            return Some(h);
        }
        NUEVA if ahora().saturating_sub(e.cambio_ms.load(Relaxed)) >= QUIETA_MS => leer(t, &e),
        _ => {}
    }
    None
}

// ───────── leer ─────────
/// Copia las filas sin el relleno.
unsafe fn copiar(c: Cabeza, r: &D3DLOCKED_RECT) -> Option<Vec<u8>> {
    let (f, n) = fila(c.ancho, c.alto, c.formato)?;
    if r.pBits.is_null() || (r.Pitch as usize) < f { return None; }
    let mut v = Vec::with_capacity(f * n);
    for i in 0..n { v.extend_from_slice(std::slice::from_raw_parts((r.pBits as *const u8).add(i * r.Pitch as usize), f)); }
    Some(v)
}

fn cabeza(d: &D3DSURFACE_DESC) -> Option<Cabeza> {
    Some(Cabeza { ancho: d.Width, alto: d.Height, niveles: 1, formato: dxgi(d.Format)? })
}

unsafe fn de_textura(t: &IDirect3DTexture9) -> Option<(Cabeza, Vec<u8>)> {
    let c = cabeza(&medidas(t)?)?;
    let mut r = D3DLOCKED_RECT::default();
    t.LockRect(0, &mut r, std::ptr::null(), SOLO_LEER).ok()?;
    let v = copiar(c, &r);
    let _ = t.UnlockRect(0);
    Some((c, v?))
}

/// La de la gráfica no se abre: se usa lo que se le subió. La otra se lee aquí.
unsafe fn leer(t: &IDirect3DTexture9, e: &Arc<Estado>) {
    let managed = medidas(t).is_some_and(|d| d.Pool == D3DPOOL_MANAGED);
    if !managed && cerrojo(&e.origen).is_none() { return; }
    if !turno(&ULTIMA_LEIDA) { return; }
    let version = e.cambios.load(Acquire);
    let Some((c, datos)) = (if managed { de_textura(t) } else { e.sacar_origen() }) else {
        // El juego la tiene abierta ahora: más tarde.
        return e.cambio_ms.store(ahora(), Relaxed);
    };
    e.fase.store(LEYENDO, Release);
    let e = e.clone();
    taller::encargar(Box::new(move |libro| {
        let hd = libro.buscar(c, datos);
        if e.cambios.load(Acquire) != version { return; }
        let pasar = |a: u8| { let _ = e.fase.compare_exchange(LEYENDO, a, AcqRel, Relaxed); };
        let Some((c, datos)) = hd else { return pasar(SIN) };
        let pesa = datos.len() as u64;
        // Con el cerrojo puesto: si el juego la cambia justo ahora, lo de antes no se queda.
        let mut pendiente = cerrojo(&e.pendiente);
        if e.cambios.load(Acquire) != version { return; }
        if CUENTAS.gastada.load(Relaxed) + pesa > ajustes().map_or(0, |a| a.tope) { return pasar(DEJADA); }
        CUENTAS.gastada.fetch_add(pesa, Relaxed);
        e.gastada.store(pesa, Release);
        *pendiente = Some((c, datos));
    }));
}

// ───────── crear la mejorada (en el hilo del juego) ─────────
unsafe fn llenar(t: &IDirect3DTexture9, c: Cabeza, datos: &[u8]) -> Option<()> {
    let mut i = 0;
    for n in 0..c.niveles {
        let (f, filas) = fila((c.ancho >> n).max(1), (c.alto >> n).max(1), c.formato)?;
        let mut r = D3DLOCKED_RECT::default();
        t.LockRect(n, &mut r, std::ptr::null(), 0).ok()?;
        for y in 0..filas {
            std::ptr::copy_nonoverlapping(datos[i..i + f].as_ptr(), (r.pBits as *mut u8).add(y * r.Pitch as usize), f);
            i += f;
        }
        t.UnlockRect(n).ok()?;
    }
    Some(())
}

unsafe fn crear_hd(d: &IDirect3DDevice9, c: Cabeza, datos: &[u8]) -> Option<IDirect3DTexture9> {
    let formato = match c.formato { 71 => DXT1, 77 => DXT5, 87 => D3DFMT_A8R8G8B8, _ => return None };
    let nueva = |pool| {
        let mut t = None;
        d.CreateTexture(c.ancho, c.alto, c.niveles, 0, formato, pool, &mut t, std::ptr::null_mut()).ok()?;
        t
    };
    // Con Direct3D 9Ex no hay MANAGED (y su Reset no pide soltar nada): se llena una copia en
    // memoria y se sube. Sin Ex va MANAGED, que sobrevive a Reset.
    let t = if d.cast::<IDirect3DDevice9Ex>().is_ok() {
        let (paso, t) = (nueva(D3DPOOL_SYSTEMMEM)?, nueva(D3DPOOL_DEFAULT)?);
        llenar(&paso, c, datos)?;
        d.UpdateTexture(&paso, &t).ok()?;
        t
    } else {
        let t = nueva(D3DPOOL_MANAGED)?;
        llenar(&t, c, datos)?;
        t
    };
    // Un juego que guarda y repone lo puesto puede devolvernos la nuestra.
    pegar(&t, Estado::nuevo(DEJADA));
    Some(t)
}

// ───────── cambios ─────────
/// La textura de la que es esta superficie, si es su nivel grande.
unsafe fn duena(s: &IDirect3DSurface9) -> Option<IDirect3DTexture9> {
    let mut p = std::ptr::null_mut();
    s.GetContainer(&IDirect3DTexture9::IID, &mut p).ok()?;
    if p.is_null() { return None; }
    let t = IDirect3DTexture9::from_raw(p);
    let mut d = D3DSURFACE_DESC::default();
    s.GetDesc(&mut d).ok()?;
    (medidas(&t)?.Width == d.Width).then_some(t)
}

unsafe fn cambio_en_superficie(s: P) -> Option<(IDirect3DTexture9, Arc<Estado>)> {
    let t = duena(IDirect3DSurface9::from_raw_borrowed(&s)?)?;
    let e = match ficha(&t) { Some(e) => e, None => estrenar(&t) };
    e.cambiada();
    Some((t, e))
}

/// ¿Vale la pena copiar lo que se le sube? Solo a las que viven en la gráfica.
unsafe fn quiere(t: &IDirect3DTexture9, e: &Estado) -> Option<D3DSURFACE_DESC> {
    medidas(t).filter(|d| d.Pool == D3DPOOL_DEFAULT && e.fase.load(Acquire) == NUEVA)
}

unsafe fn al_subir(va: subir::F, d: P, o: P, a: P) -> HRESULT {
    let r = va(d, o, a);
    if r.is_ok() {
        aparte(|| {
            let Some(t) = plana(&a) else { return };
            let e = match ficha(t) { Some(e) => e, None => estrenar(t) };
            e.cambiada();
            let Some(m) = quiere(t, &e) else { return };
            let Some(de) = plana(&o) else { return };
            if !medidas(de).is_some_and(|x| (x.Width, x.Height, x.Format) == (m.Width, m.Height, m.Format)) { return; }
            e.guardar_origen(de_textura(de));
        });
    }
    r
}

unsafe fn al_subir_sup(va: subir_sup::F, d: P, o: P, ro: *const c_void, a: P, p: *const [i32; 2]) -> HRESULT {
    let r = va(d, o, ro, a, p);
    if r.is_ok() {
        aparte(|| {
            let Some((t, e)) = cambio_en_superficie(a) else { return };
            // Solo si sube la imagen entera: un trozo no dice cómo quedó.
            if !ro.is_null() || (!p.is_null() && *p != [0, 0]) { return; }
            let Some(m) = quiere(&t, &e) else { return };
            let Some(s) = IDirect3DSurface9::from_raw_borrowed(&o) else { return };
            let mut x = D3DSURFACE_DESC::default();
            if s.GetDesc(&mut x).is_err() || (x.Width, x.Height, x.Format) != (m.Width, m.Height, m.Format) { return; }
            let Some(c) = cabeza(&x) else { return };
            let mut l = D3DLOCKED_RECT::default();
            if s.LockRect(&mut l, std::ptr::null(), SOLO_LEER).is_err() { return; }
            let v = copiar(c, &l);
            let _ = s.UnlockRect();
            e.guardar_origen(v.map(|v| (c, v)));
        });
    }
    r
}

unsafe fn al_estirar(va: estirar::F, d: P, o: P, ro: *const c_void, a: P, ra: *const c_void, f: i32) -> HRESULT {
    let r = va(d, o, ro, a, ra, f);
    if r.is_ok() { aparte(|| { cambio_en_superficie(a); }); }
    r
}

unsafe fn al_abrir_tex(va: abrir_tex::F, t: P, nivel: u32, sale: *mut D3DLOCKED_RECT, r: *const c_void, f: u32) -> HRESULT {
    if nivel == 0 && f & SOLO_LEER == 0 {
        aparte(|| if let Some(e) = plana(&t).and_then(|t| ficha(t)) { e.cambiada() });
    }
    va(t, nivel, sale, r, f)
}

unsafe fn al_abrir_sup(va: abrir_sup::F, s: P, sale: *mut D3DLOCKED_RECT, r: *const c_void, f: u32) -> HRESULT {
    if f & SOLO_LEER == 0 {
        aparte(|| if let Some(e) = IDirect3DSurface9::from_raw_borrowed(&s).and_then(|s| duena(s)).and_then(|t| ficha(&t)) { e.cambiada() });
    }
    va(s, sale, r, f)
}

// ───────── filtro anisotrópico ─────────
/// El que da la gráfica, hasta el pedido; 0 = no tocar.
static FILTRO: AtomicU32 = AtomicU32::new(0);

/// Suelos y paredes vistos de lado: lo «lineal» al alejar pasa a anisotrópico. Lo de puntos no.
unsafe fn al_muestreo(va: muestreo::F, d: P, etapa: u32, que: i32, valor: u32) -> HRESULT {
    let f = FILTRO.load(Relaxed);
    let otro = match D3DSAMPLERSTATETYPE(que) {
        _ if f < 2 => valor,
        D3DSAMP_MINFILTER if valor == D3DTEXF_LINEAR.0 as u32 => D3DTEXF_ANISOTROPIC.0 as u32,
        D3DSAMP_MAXANISOTROPY => valor.max(f),
        _ => valor,
    };
    if otro != valor { taller::filtrado(); }
    va(d, etapa, que, otro)
}

/// El dispositivo recién creado o reiniciado trae 1 en todas las etapas.
unsafe fn afinar(dev: P) {
    let f = FILTRO.load(Relaxed);
    let Some(d) = IDirect3DDevice9::from_raw_borrowed(&dev) else { return };
    if f > 1 { for etapa in 0..16 { let _ = d.SetSamplerState(etapa, D3DSAMP_MAXANISOTROPY, f); } }
}

unsafe fn al_reiniciar(va: reiniciar::F, d: P, pp: P) -> HRESULT {
    aparte(|| { tirar_basura(); luz::soltar() });
    let r = va(d, pp);
    if r.is_ok() { afinar(d); if let (true, Some(d)) = (luz::nivel() > 0, IDirect3DDevice9::from_raw_borrowed(&d)) { aparte(|| luz::estrenar(d)); } }
    r
}
unsafe fn al_reiniciar_ex(va: reiniciar_ex::F, d: P, pp: P, modo: P) -> HRESULT {
    aparte(|| { tirar_basura(); luz::soltar() });
    let r = va(d, pp, modo);
    if r.is_ok() { afinar(d); if let (true, Some(d)) = (luz::nivel() > 0, IDirect3DDevice9::from_raw_borrowed(&d)) { aparte(|| luz::estrenar(d)); } }
    r
}

unsafe fn filtro(d: &IDirect3DDevice9) {
    let pedido = ajustes().map_or(0, |a| a.filtro);
    let mut caps = Default::default();
    if pedido < 2 || d.GetDeviceCaps(&mut caps).is_err() || caps.TextureFilterCaps & D3DPTFILTERCAPS_MINFANISOTROPIC as u32 == 0 { return; }
    FILTRO.store(pedido.min(caps.MaxAnisotropy), Relaxed);
    let t = ManuallyDrop::new(d.vtable());
    muestreo::enganchar(t.SetSamplerState as usize);
    reiniciar::enganchar(t.Reset as usize);
    if let Ok(x) = d.cast::<IDirect3DDevice9Ex>() { reiniciar_ex::enganchar(x.vtable().ResetEx as usize); }
    afinar(d.as_raw());
}

// ───────── arranque ─────────
/// El objeto de Direct3DCreate9: de él salen los dispositivos.
pub unsafe fn fabrica(d: P, ex: bool) {
    if ajustes().is_none() && luz::nivel() == 0 { return; }
    let _ = std::panic::catch_unwind(|| {
        let Some(f) = IDirect3D9::from_raw_borrowed(&d) else { return };
        crear::enganchar(f.vtable().CreateDevice as usize);
        if ex {
            if let Some(f) = IDirect3D9Ex::from_raw_borrowed(&d) { crear_ex::enganchar(f.vtable().CreateDeviceEx as usize); }
        }
    });
}

unsafe fn dispositivo(dev: P) {
    let _ = std::panic::catch_unwind(|| {
        let Some(d) = IDirect3DDevice9::from_raw_borrowed(&dev) else { return };
        let t = ManuallyDrop::new(d.vtable());
        soltar_dev::enganchar(t.base__.Release as usize);
        con_rayos(d);
        if ajustes().is_none() { return; }
        textura::enganchar(t.SetTexture as usize);
        subir::enganchar(t.UpdateTexture as usize);
        subir_sup::enganchar(t.UpdateSurface as usize);
        estirar::enganchar(t.StretchRect as usize);
        filtro(d);
        taller::anotar_estado(if FALLO.load(Relaxed) { "error=no pude poner todos los desvíos\n" } else { "" });
    });
}
