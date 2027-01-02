//! Dentro de DirectX 11. Cada imagen del juego lleva pegada (datos privados, que mueren con ella)
//! una ficha con su estado. Al ponerla para dibujar se mira la ficha: nueva, leyéndose, con
//! mejorada o «déjala». La original sigue viva y completa: si el juego la cambia, la mejorada
//! se descarta y se vuelve a empezar.
use crate::formato::{bloque, fila, Cabeza};
use crate::taller::{self, ajustes, Leida, CUENTAS};
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicU64, AtomicU8, AtomicUsize, Ordering::*};
use std::sync::{Arc, Mutex, OnceLock};
use windows::core::{Interface, GUID, HRESULT};
use windows::Win32::Graphics::Direct3D::D3D11_SRV_DIMENSION_TEXTURE2D;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;

const FICHA: GUID = GUID::from_u128(0x6b1f0c52_9d3e_4a55_8a07_52455854_4558);
const LADO_MIN: u32 = 32;
const LADO_MAX: u32 = 2600;
/// Una imagen se lee cuando lleva este rato sin que el juego la cambie (las hay que llegan por partes).
const QUIETA_MS: u64 = 250;
/// Cambia más que esto: es un video o una letra que se va armando. Se deja en paz.
const CAMBIOS_MAX: u32 = 40;

const NUEVA: u8 = 0;
const LEYENDO: u8 = 1;
const PUESTA: u8 = 2;
const DEJADA: u8 = 3;
/// No hay mejorada de lo que tiene ahora; si el juego la cambia se vuelve a mirar.
const SIN: u8 = 4;

struct Estado {
    fase: AtomicU8,
    cambios: AtomicU32,
    cambio_ms: AtomicU64,
    /// [normal, sRGB]. Vistas de la mejorada, con una referencia propia.
    hd: [AtomicPtr<c_void>; 2],
    /// Las que se quitaron: pueden seguir puestas en la gráfica, se sueltan con la ficha.
    viejas: Mutex<Vec<usize>>,
    gastada: AtomicU64,
}

impl Estado {
    fn nuevo(fase: u8) -> Arc<Estado> {
        Arc::new(Estado { fase: AtomicU8::new(fase), cambios: AtomicU32::new(0), cambio_ms: AtomicU64::new(ahora()), hd: Default::default(), viejas: Mutex::new(vec![]), gastada: AtomicU64::new(0) })
    }
    fn cambiada(&self) {
        if self.fase.load(Acquire) == DEJADA { return; }
        self.cambio_ms.store(ahora(), Relaxed);
        let n = self.cambios.fetch_add(1, AcqRel) + 1;
        for h in &self.hd {
            let v = h.swap(std::ptr::null_mut(), AcqRel);
            if !v.is_null() { self.viejas.lock().unwrap_or_else(|p| p.into_inner()).push(v as usize); }
        }
        CUENTAS.gastada.fetch_sub(self.gastada.swap(0, AcqRel), Relaxed);
        self.fase.store(if n > CAMBIOS_MAX { DEJADA } else { NUEVA }, Release);
    }
}
impl Drop for Estado {
    fn drop(&mut self) {
        CUENTAS.gastada.fetch_sub(*self.gastada.get_mut(), Relaxed);
        let v: Vec<usize> = self.viejas.get_mut().unwrap_or_else(|p| p.into_inner()).drain(..).chain(self.hd.iter_mut().map(|h| *h.get_mut() as usize)).filter(|p| *p != 0).collect();
        // DirectX está destruyendo la imagen ahora mismo: soltar aquí otras suyas lo enredaría.
        if !v.is_empty() { taller::encargar(Box::new(move |_| for p in v { unsafe { drop(windows::core::IUnknown::from_raw(p as *mut c_void)) } })); }
    }
}

// ───────── la ficha: un objeto COM mínimo que DirectX suelta junto con la imagen ─────────
#[repr(C)]
struct Ficha { tabla: *const TablaFicha, cuenta: AtomicUsize, estado: Arc<Estado>, srgb: bool }
#[repr(C)]
struct TablaFicha {
    consultar: unsafe extern "system" fn(*mut Ficha, *const GUID, *mut *mut c_void) -> HRESULT,
    sumar: unsafe extern "system" fn(*mut Ficha) -> u32,
    soltar: unsafe extern "system" fn(*mut Ficha) -> u32,
}
static TABLA: TablaFicha = TablaFicha { consultar, sumar, soltar };
unsafe extern "system" fn consultar(f: *mut Ficha, id: *const GUID, sale: *mut *mut c_void) -> HRESULT {
    if *id == windows::core::IUnknown::IID { sumar(f); *sale = f as *mut c_void; return HRESULT(0); }
    *sale = std::ptr::null_mut();
    HRESULT(0x80004002u32 as i32)
}
unsafe extern "system" fn sumar(f: *mut Ficha) -> u32 { (*f).cuenta.fetch_add(1, AcqRel) as u32 + 1 }
unsafe extern "system" fn soltar(f: *mut Ficha) -> u32 {
    let n = (*f).cuenta.fetch_sub(1, AcqRel) - 1;
    if n == 0 { drop(Box::from_raw(f)); }
    n as u32
}

/// La ficha de una imagen o de una vista. El préstamo es corto: se suelta al salir de `con`.
unsafe fn con_ficha<R>(o: &ID3D11DeviceChild, con: impl FnOnce(&Ficha) -> R) -> Option<R> {
    let (mut p, mut n) = (std::ptr::null_mut::<Ficha>(), size_of::<*mut c_void>() as u32);
    o.GetPrivateData(&FICHA, &mut n, Some(&mut p as *mut _ as *mut c_void)).ok()?;
    if p.is_null() { return None; }
    let r = con(&*p);
    soltar(p);
    Some(r)
}
unsafe fn pegar(o: &ID3D11DeviceChild, estado: Arc<Estado>, srgb: bool) {
    let f = Box::into_raw(Box::new(Ficha { tabla: &TABLA, cuenta: AtomicUsize::new(1), estado, srgb }));
    let u = std::mem::ManuallyDrop::new(windows::core::IUnknown::from_raw(f as *mut c_void));
    let _ = o.SetPrivateDataInterface(&FICHA, &*u);
    soltar(f);
}

fn ahora() -> u64 {
    static T: OnceLock<std::time::Instant> = OnceLock::new();
    T.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64
}

// ───────── funciones de DirectX que se desvían ─────────
type FnVistas = unsafe extern "system" fn(*mut c_void, u32, u32, *const *mut c_void);
type FnSubir = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *const D3D11_BOX, *const c_void, u32, u32);
type FnSubir1 = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, *const D3D11_BOX, *const c_void, u32, u32, u32);
type FnCopiar = unsafe extern "system" fn(*mut c_void, *mut c_void, *mut c_void);
type FnCopiarParte = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32, u32, u32, *mut c_void, u32, *const D3D11_BOX);
type FnCopiarParte1 = unsafe extern "system" fn(*mut c_void, *mut c_void, u32, u32, u32, u32, *mut c_void, u32, *const D3D11_BOX, u32);

/// El mismo desvío para las dos clases de contexto (el directo y el diferido pueden tener
/// funciones distintas). Cada una guarda a dónde iba.
macro_rules! desvios {
    ($($n:ident $t:ty, ($($a:ident: $at:ty),*) $antes:block)*) => { $(
        mod $n {
            use super::*;
            pub static VA: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
            #[allow(clippy::too_many_arguments)]
            unsafe fn pasa<const I: usize>(c: *mut c_void, $($a: $at),*) {
                let va: $t = std::mem::transmute(VA[I].load(Acquire));
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $antes));
                va(c, $($a),*)
            }
            pub unsafe extern "system" fn cero(c: *mut c_void, $($a: $at),*) { pasa::<0>(c, $($a),*) }
            pub unsafe extern "system" fn uno(c: *mut c_void, $($a: $at),*) { pasa::<1>(c, $($a),*) }
            pub unsafe fn enganchar(donde: usize, i: usize) -> bool {
                if puestos(donde) { return true; }
                let m = if i == 0 { cero as $t as *mut c_void } else { uno as $t as *mut c_void };
                let Ok(va) = minhook::MinHook::create_hook(donde as *mut c_void, m) else { return false };
                VA[i].store(va as usize, Release);
                minhook::MinHook::enable_hook(donde as *mut c_void).is_ok()
            }
        }
    )* };
}
/// ¿Ya se desvió esta dirección? (la anota si no)
fn puestos(donde: usize) -> bool {
    static P: Mutex<Vec<usize>> = Mutex::new(vec![]);
    let mut p = P.lock().unwrap_or_else(|p| p.into_inner());
    if p.contains(&donde) { return true; }
    p.push(donde);
    false
}
desvios! {
    subir FnSubir, (r: *mut c_void, s: u32, b: *const D3D11_BOX, d: *const c_void, f: u32, p: u32) { escrita(r) }
    subir1 FnSubir1, (r: *mut c_void, s: u32, b: *const D3D11_BOX, d: *const c_void, f: u32, p: u32, x: u32) { escrita(r) }
    copiar FnCopiar, (r: *mut c_void, o: *mut c_void) { escrita(r) }
    copiar_parte FnCopiarParte, (r: *mut c_void, s: u32, x: u32, y: u32, z: u32, o: *mut c_void, so: u32, b: *const D3D11_BOX) { escrita(r) }
    copiar_parte1 FnCopiarParte1, (r: *mut c_void, s: u32, x: u32, y: u32, z: u32, o: *mut c_void, so: u32, b: *const D3D11_BOX, f: u32) { escrita(r) }
}
thread_local!(static ADENTRO: Cell<bool> = const { Cell::new(false) });

unsafe fn escrita(r: *mut c_void) {
    if r.is_null() || ADENTRO.get() { return; }
    if let Some(r) = ID3D11Resource::from_raw_borrowed(&r) { con_ficha(r, |f| f.estado.cambiada()); }
}

mod vistas {
    use super::*;
    pub static VA: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
    unsafe fn pasa<const I: usize>(c: *mut c_void, desde: u32, n: u32, v: *const *mut c_void) {
        let va: FnVistas = std::mem::transmute(VA[I].load(Acquire));
        if v.is_null() || n == 0 || n > 128 || ADENTRO.get() { return va(c, desde, n, v); }
        let mut nuevas = [std::ptr::null_mut::<c_void>(); 128];
        let cambio = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ADENTRO.set(true);
            let ctx = ID3D11DeviceContext::from_raw_borrowed(&c);
            let mut cambio = false;
            for i in 0..n as usize {
                let o = *v.add(i);
                nuevas[i] = o;
                if let Some(s) = ID3D11ShaderResourceView::from_raw_borrowed(&o) {
                    if let Some(h) = mirar(s, ctx) { nuevas[i] = h; cambio = true; }
                }
            }
            if LEYENDOSE.load(Relaxed) > 0 { if let Some(c) = ctx { recoger(c); } }
            cambio
        }));
        ADENTRO.set(false);
        va(c, desde, n, if matches!(cambio, Ok(true)) { nuevas.as_ptr() } else { v })
    }
    pub unsafe extern "system" fn cero(c: *mut c_void, a: u32, n: u32, v: *const *mut c_void) { pasa::<0>(c, a, n, v) }
    pub unsafe extern "system" fn uno(c: *mut c_void, a: u32, n: u32, v: *const *mut c_void) { pasa::<1>(c, a, n, v) }
    pub unsafe fn enganchar(donde: usize, i: usize) -> bool {
        if puestos(donde) { return true; }
        let m = if i == 0 { cero as FnVistas as *mut c_void } else { uno as FnVistas as *mut c_void };
        let Ok(va) = minhook::MinHook::create_hook(donde as *mut c_void, m) else { return false };
        VA[i].store(va as usize, Release);
        minhook::MinHook::enable_hook(donde as *mut c_void).is_ok()
    }
}

/// Qué vista poner en lugar de esta. None = la del juego.
unsafe fn mirar(s: &ID3D11ShaderResourceView, ctx: Option<&ID3D11DeviceContext>) -> Option<*mut c_void> {
    let paso = con_ficha(s, |f| (f.estado.fase.load(Acquire), f.estado.hd[f.srgb as usize].load(Acquire), f.estado.cambio_ms.load(Relaxed)));
    match paso {
        Some((PUESTA, h, _)) if !h.is_null() => return Some(h),
        Some((NUEVA, _, t)) if ahora().saturating_sub(t) >= QUIETA_MS => pedir(s, ctx?),
        Some(_) => {}
        None => estrenar(s),
    }
    None
}

/// Primera vez que se ve esta vista: se decide si la imagen sirve.
unsafe fn estrenar(s: &ID3D11ShaderResourceView) {
    let mut d = D3D11_SHADER_RESOURCE_VIEW_DESC::default();
    s.GetDesc(&mut d);
    let (f, srgb) = (d.Format.0 as u32, matches!(d.Format, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8X8_UNORM_SRGB | DXGI_FORMAT_BC1_UNORM_SRGB | DXGI_FORMAT_BC2_UNORM_SRGB | DXGI_FORMAT_BC3_UNORM_SRGB | DXGI_FORMAT_BC7_UNORM_SRGB));
    let nada = || pegar(s, Estado::nuevo(DEJADA), false);
    if d.ViewDimension != D3D11_SRV_DIMENSION_TEXTURE2D || d.Anonymous.Texture2D.MostDetailedMip != 0 || bloque(f).is_none() { return nada(); }
    let Ok(r) = s.GetResource() else { return nada() };
    let Ok(t) = r.cast::<ID3D11Texture2D>() else { return nada() };
    if let Some(e) = con_ficha(&t, |f| f.estado.clone()) { return pegar(s, e, srgb); }
    let mut td = D3D11_TEXTURE2D_DESC::default();
    t.GetDesc(&mut td);
    let sirve = td.ArraySize == 1 && td.SampleDesc.Count == 1 && td.BindFlags == D3D11_BIND_SHADER_RESOURCE.0 as u32
        && matches!(td.Usage, D3D11_USAGE_DEFAULT | D3D11_USAGE_IMMUTABLE)
        && td.Width.min(td.Height) >= LADO_MIN && td.Width.max(td.Height) <= LADO_MAX && bloque(td.Format.0 as u32).is_some();
    let e = Estado::nuevo(if sirve { NUEVA } else { DEJADA });
    pegar(&t, e.clone(), false);
    pegar(s, e, srgb);
}

// ───────── leer la imagen sin frenar el juego ─────────
struct Lectura { t: ID3D11Texture2D, c: Cabeza, estado: Arc<Estado>, version: u32, dev: usize, abierta: bool, lista: Arc<AtomicBool> }
static LECTURAS: Mutex<Vec<Lectura>> = Mutex::new(vec![]);
static LEYENDOSE: AtomicUsize = AtomicUsize::new(0);
static ULTIMA: AtomicU64 = AtomicU64::new(0);

/// Pide una copia a la gráfica: pocas a la vez y espaciadas, para que no dé tirones.
unsafe fn pedir(s: &ID3D11ShaderResourceView, ctx: &ID3D11DeviceContext) {
    if LEYENDOSE.load(Relaxed) >= 4 || ahora() < ULTIMA.load(Relaxed) + 4 || ctx.GetType() != D3D11_DEVICE_CONTEXT_IMMEDIATE { return; }
    let Some(e) = con_ficha(s, |f| f.estado.clone()) else { return };
    let dejar = || e.fase.store(DEJADA, Release);
    let Ok(Ok(t)) = s.GetResource().map(|r| r.cast::<ID3D11Texture2D>()) else { return dejar() };
    let Ok(dev) = t.GetDevice() else { return dejar() };
    let mut d = D3D11_TEXTURE2D_DESC::default();
    t.GetDesc(&mut d);
    (d.MipLevels, d.Usage, d.BindFlags, d.CPUAccessFlags, d.MiscFlags) = (1, D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32, 0);
    let mut copia = None;
    if dev.CreateTexture2D(&d, None, Some(&mut copia)).is_err() { return dejar(); }
    let Some(copia) = copia else { return dejar() };
    ctx.CopySubresourceRegion(&copia, 0, 0, 0, 0, &t, 0, None);
    e.fase.store(LEYENDO, Release);
    ULTIMA.store(ahora(), Relaxed);
    LEYENDOSE.fetch_add(1, AcqRel);
    let l = Lectura { t: copia, c: Cabeza { ancho: d.Width, alto: d.Height, niveles: 1, formato: d.Format.0 as u32 }, version: e.cambios.load(Acquire), estado: e, dev: dev.as_raw() as usize, abierta: false, lista: Arc::new(AtomicBool::new(false)) };
    LECTURAS.lock().unwrap_or_else(|p| p.into_inner()).push(l);
}

/// Lo que la gráfica ya terminó pasa al taller, y se cierra lo que el taller ya leyó.
unsafe fn recoger(ctx: &ID3D11DeviceContext) {
    if ctx.GetType() != D3D11_DEVICE_CONTEXT_IMMEDIATE { return; }
    let Ok(dev) = ctx.GetDevice() else { return };
    // Una por llamada, para no frenar el cuadro.
    let lista = LISTAS.try_lock().ok().and_then(|mut v| { let i = v.iter().position(|l| l.dev.as_raw() == dev.as_raw())?; Some(v.remove(i)) });
    if let Some(l) = lista { LEYENDOSE.fetch_sub(1, AcqRel); vestir(l); }
    let Ok(mut v) = LECTURAS.try_lock() else { return };
    v.retain_mut(|l| {
        if l.dev != dev.as_raw() as usize { return true; }
        if l.abierta {
            if !l.lista.load(Acquire) { return true; }
            ctx.Unmap(&l.t, 0);
            LEYENDOSE.fetch_sub(1, AcqRel);
            return false;
        }
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        match ctx.Map(&l.t, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut m)) {
            Ok(()) => {
                l.abierta = true;
                let leida = Leida { c: l.c, datos: m.pData as *const u8, paso: m.RowPitch as usize };
                let (estado, version, lista, c, dev) = (l.estado.clone(), l.version, l.lista.clone(), l.c, dev.clone());
                taller::encargar(Box::new(move |libro| {
                    let leida = leida;
                    let datos = libro.copiar(&leida);
                    lista.store(true, Release);
                    let hd = datos.and_then(|d| libro.buscar(c, d));
                    terminar(&dev, &estado, version, hd);
                }));
                true
            }
            Err(e) if e.code() == windows::Win32::Graphics::Dxgi::DXGI_ERROR_WAS_STILL_DRAWING => true,
            Err(_) => { l.estado.fase.store(DEJADA, Release); LEYENDOSE.fetch_sub(1, AcqRel); false }
        }
    });
}

/// Una mejorada a medio poner: las vistas las crea el hilo que dibuja.
struct Lista { dev: ID3D11Device, estado: Arc<Estado>, version: u32, c: Cabeza, t: Option<ID3D11Texture2D>, datos: Vec<u8> }
static LISTAS: Mutex<Vec<Lista>> = Mutex::new(vec![]);

/// REX_MODO (solo para pruebas): 0 = todo en el taller, 1 = la imagen en el taller y sus vistas
/// en el hilo que dibuja, 2 = todo en el que dibuja.
fn modo() -> u8 {
    static M: OnceLock<u8> = OnceLock::new();
    *M.get_or_init(|| std::env::var("REX_MODO").ok().and_then(|m| m.parse().ok()).unwrap_or(1))
}

/// (En el taller) Deja la mejorada casi lista. El hilo que dibuja la recoge en `recoger`.
fn terminar(dev: &ID3D11Device, e: &Arc<Estado>, version: u32, hd: Option<(Cabeza, Vec<u8>)>) {
    let sigue = || e.cambios.load(Acquire) == version;
    let Some((c, datos)) = hd else { if sigue() { let _ = e.fase.compare_exchange(LEYENDO, SIN, AcqRel, Relaxed); } return };
    let pesa = datos.len() as u64;
    if !sigue() || CUENTAS.gastada.load(Relaxed) + pesa > ajustes().map_or(0, |a| a.tope) { return dejar(e, version); }
    let mut l = Lista { dev: dev.clone(), estado: e.clone(), version, c, t: None, datos };
    if modo() < 2 && !crear(&mut l) { return dejar(e, version); }
    if modo() == 0 { return vestir(l); }
    LEYENDOSE.fetch_add(1, AcqRel);
    LISTAS.lock().unwrap_or_else(|p| p.into_inner()).push(l);
}

fn dejar(e: &Estado, version: u32) {
    if e.cambios.load(Acquire) == version { let _ = e.fase.compare_exchange(LEYENDO, DEJADA, AcqRel, Relaxed); }
}

fn crear(l: &mut Lista) -> bool {
    taller::traza("subir");
    let c = l.c;
    let d = D3D11_TEXTURE2D_DESC { Width: c.ancho, Height: c.alto, MipLevels: c.niveles, ArraySize: 1, Format: if c.formato == 98 { DXGI_FORMAT_BC7_TYPELESS } else { DXGI_FORMAT_R8G8B8A8_TYPELESS }, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, CPUAccessFlags: 0, MiscFlags: 0 };
    let (mut ini, mut i) = (vec![], 0);
    for n in 0..c.niveles {
        let Some((f, a)) = fila((c.ancho >> n).max(1), (c.alto >> n).max(1), c.formato) else { return false };
        ini.push(D3D11_SUBRESOURCE_DATA { pSysMem: l.datos[i..].as_ptr() as *const c_void, SysMemPitch: f as u32, SysMemSlicePitch: 0 });
        i += f * a;
    }
    let bien = unsafe { l.dev.CreateTexture2D(&d, Some(ini.as_ptr()), Some(&mut l.t)).is_ok() } && l.t.is_some();
    taller::traza("subida");
    bien
}

/// Crea las dos vistas y la deja puesta para la próxima vez que se dibuje.
fn vestir(mut l: Lista) {
    let (c, e, version) = (l.c, l.estado.clone(), l.version);
    let pesa = l.datos.len() as u64;
    if l.t.is_none() && !crear(&mut l) { return dejar(&e, version); }
    let r = (|| unsafe {
        let t = l.t.as_ref()?;
        let mut v = [std::ptr::null_mut(); 2];
        let formatos = if c.formato == 98 { [DXGI_FORMAT_BC7_UNORM, DXGI_FORMAT_BC7_UNORM_SRGB] } else { [DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB] };
        for (k, f) in formatos.into_iter().enumerate() {
            let sd = D3D11_SHADER_RESOURCE_VIEW_DESC { Format: f, ViewDimension: D3D11_SRV_DIMENSION_TEXTURE2D, Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_SRV { MostDetailedMip: 0, MipLevels: c.niveles } } };
            let mut s = None;
            l.dev.CreateShaderResourceView(t, Some(&sd), Some(&mut s)).ok()?;
            taller::traza("vista");
            let s = s?;
            // Una herramienta que guarda y repone lo que hay puesto puede devolvernos la nuestra.
            pegar(&s, Estado::nuevo(DEJADA), false);
            v[k] = s.into_raw();
        }
        Some(v)
    })();
    let Some(v) = r else { return dejar(&e, version) };
    taller::traza("lista");
    for (h, p) in e.hd.iter().zip(v) {
        let viejo = h.swap(p, AcqRel);
        if !viejo.is_null() { e.viejas.lock().unwrap_or_else(|p| p.into_inner()).push(viejo as usize); }
    }
    CUENTAS.gastada.fetch_add(pesa, Relaxed);
    e.gastada.store(pesa, Release);
    let sigue = || e.cambios.load(Acquire) == version;
    if sigue() && e.fase.compare_exchange(LEYENDO, PUESTA, AcqRel, Relaxed).is_ok() {
        CUENTAS.puestas.fetch_add(1, Relaxed);
        taller::encargar(Box::new(|_| {})); // que lo anote
        // El juego la cambió justo ahora: la nuestra ya no vale.
        if !sigue() { e.cambiada(); }
    }
}

pub fn activo() -> bool { ajustes().is_some() }

/// Pone los desvíos la primera vez que el juego crea un dispositivo (luego ya están).
pub unsafe fn poner(dev: *mut c_void) {
    if !activo() { return; }
    let _ = std::panic::catch_unwind(|| {
        let Some(dev) = ID3D11Device::from_raw_borrowed(&dev) else { return };
        // BC7 pide DirectX 11 de verdad.
        if dev.GetFeatureLevel().0 < 0xb000 { return taller::anotar_estado("error=gráfica sin DirectX 11\n"); }
        let mut bien = true;
        let directo = dev.GetImmediateContext().ok();
        let mut diferido = None;
        let _ = dev.CreateDeferredContext(0, Some(&mut diferido));
        for (i, c) in [directo, diferido].into_iter().enumerate() {
            let Some(c) = c else { continue };
            let t = c.vtable();
            bien &= vistas::enganchar(t.PSSetShaderResources as usize, i);
            bien &= subir::enganchar(t.UpdateSubresource as usize, i);
            bien &= copiar::enganchar(t.CopyResource as usize, i);
            bien &= copiar_parte::enganchar(t.CopySubresourceRegion as usize, i);
            if let Ok(c1) = c.cast::<ID3D11DeviceContext1>() {
                let t = c1.vtable();
                bien &= subir1::enganchar(t.UpdateSubresource1 as usize, i);
                bien &= copiar_parte1::enganchar(t.CopySubresourceRegion1 as usize, i);
            }
        }
        taller::anotar_estado(if bien { "" } else { "error=no pude poner todos los desvíos\n" });
    });
}
