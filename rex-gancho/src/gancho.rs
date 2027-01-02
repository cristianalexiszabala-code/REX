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
/// Cambia más veces que esto (con una pausa en medio): una letra que se va armando. Se deja en paz.
const CAMBIOS_MAX: u32 = 40;
/// Una que se quitó puede estar usándose en otro hilo justo ahora: se suelta pasado este rato.
const SOLTAR_MS: u64 = 3000;

const NUEVA: u8 = 0;
const LEYENDO: u8 = 1;
const PUESTA: u8 = 2;
const DEJADA: u8 = 3;
/// No hay mejorada de lo que tiene ahora; si el juego la cambia se vuelve a mirar.
const SIN: u8 = 4;
/// El juego la usa desde un hilo que no puede leerla: la leerá el principal.
const ESPERA: u8 = 5;

struct Estado {
    fase: AtomicU8,
    cambios: AtomicU32,
    /// Cuántas veces cambió después de un rato quieta (una imagen que llega por partes es una sola).
    tandas: AtomicU32,
    cambio_ms: AtomicU64,
    /// [normal, sRGB]. La vista de la mejorada, con una referencia propia: solo la que pidió el
    /// juego primero (usar las dos de una misma imagen es rarísimo; la otra sigue original).
    hd: [AtomicPtr<c_void>; 2],
    /// Las que se quitaron y cuándo.
    viejas: Mutex<Vec<(u64, usize)>>,
    gastada: AtomicU64,
}

impl Estado {
    fn nuevo(fase: u8) -> Arc<Estado> {
        Arc::new(Estado { fase: AtomicU8::new(fase), cambios: AtomicU32::new(0), tandas: AtomicU32::new(0), cambio_ms: AtomicU64::new(ahora()), hd: Default::default(), viejas: Mutex::new(vec![]), gastada: AtomicU64::new(0) })
    }
    fn cambiada(&self) {
        let fase = self.fase.load(Acquire);
        if fase == DEJADA { return; }
        let t = ahora();
        let n = if t.saturating_sub(self.cambio_ms.swap(t, AcqRel)) >= QUIETA_MS { self.tandas.fetch_add(1, AcqRel) + 1 } else { self.tandas.load(Relaxed) };
        self.cambios.fetch_add(1, AcqRel);
        for h in &self.hd { self.jubilar(h.swap(std::ptr::null_mut(), AcqRel)); }
        CUENTAS.gastada.fetch_sub(self.gastada.swap(0, AcqRel), Relaxed);
        self.fase.store(if n > CAMBIOS_MAX { DEJADA } else { NUEVA }, Release);
        if fase != NUEVA { olvidar(); }
    }
    /// Aparta una mejorada que ya no vale y suelta las que llevan un rato apartadas.
    fn jubilar(&self, v: *mut c_void) {
        if v.is_null() { return; }
        let (t, mut l) = (ahora(), self.viejas.lock().unwrap_or_else(|p| p.into_inner()));
        let fuera: Vec<usize> = l.iter().filter(|x| t - x.0 > SOLTAR_MS).map(|x| x.1).collect();
        l.retain(|x| t - x.0 <= SOLTAR_MS);
        l.push((t, v as usize));
        soltar_luego(fuera);
    }
}
impl Drop for Estado {
    fn drop(&mut self) {
        CUENTAS.gastada.fetch_sub(*self.gastada.get_mut(), Relaxed);
        // DirectX está destruyendo la imagen ahora mismo: soltar aquí otras suyas lo enredaría.
        soltar_luego(self.viejas.get_mut().unwrap_or_else(|p| p.into_inner()).drain(..).map(|x| x.1).chain(self.hd.iter_mut().map(|h| *h.get_mut() as usize)).filter(|p| *p != 0).collect());
    }
}
fn soltar_luego(v: Vec<usize>) {
    if !v.is_empty() { taller::encargar(Box::new(move |_| for p in v { unsafe { drop(windows::core::IUnknown::from_raw(p as *mut c_void)) } })); }
}

// ───────── atajo: lo decidido para cada vista, sin volver a preguntarle a DirectX ─────────
// Un juego pone miles de vistas por cuadro. Cada hilo recuerda las suyas mientras nada cambie:
// `EPOCA` sube cuando una imagen cambia o se destruye (su dirección puede tocarle a otra).
static EPOCA: AtomicU64 = AtomicU64::new(1);
const ATAJOS: usize = 1024;
thread_local!(static ATAJO: [Cell<(usize, u64, usize)>; ATAJOS] = const { [const { Cell::new((0, 0, 0)) }; ATAJOS] });
fn olvidar() { EPOCA.fetch_add(1, AcqRel); }
fn casilla(v: usize) -> usize { (v >> 4 ^ v >> 14) % ATAJOS }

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
    if n == 0 { olvidar(); drop(Box::from_raw(f)); }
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

type FnEjecutar = unsafe extern "system" fn(*mut c_void, *mut c_void, i32);

/// El mismo desvío para las dos clases de contexto (el directo y el diferido pueden tener
/// funciones distintas). Cada una guarda a dónde iba.
macro_rules! desvios {
    ($($n:ident $t:ty, $c:ident, ($($a:ident: $at:ty),*) $antes:block)*) => { $(
        mod $n {
            use super::*;
            pub static VA: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
            #[allow(clippy::too_many_arguments)]
            unsafe fn pasa<const I: usize>($c: *mut c_void, $($a: $at),*) {
                let va: $t = std::mem::transmute(VA[I].load(Acquire));
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $antes));
                va($c, $($a),*)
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
pub(crate) use desvios;
/// ¿Ya se desvió esta dirección? (la anota si no)
pub(crate) fn puestos(donde: usize) -> bool {
    static P: Mutex<Vec<usize>> = Mutex::new(vec![]);
    let mut p = P.lock().unwrap_or_else(|p| p.into_inner());
    if p.contains(&donde) { return true; }
    p.push(donde);
    false
}
desvios! {
    subir FnSubir, _c, (r: *mut c_void, s: u32, b: *const D3D11_BOX, d: *const c_void, f: u32, p: u32) { escrita(r) }
    subir1 FnSubir1, _c, (r: *mut c_void, s: u32, b: *const D3D11_BOX, d: *const c_void, f: u32, p: u32, x: u32) { escrita(r) }
    copiar FnCopiar, _c, (r: *mut c_void, o: *mut c_void) { escrita(r) }
    copiar_parte FnCopiarParte, _c, (r: *mut c_void, s: u32, x: u32, y: u32, z: u32, o: *mut c_void, so: u32, b: *const D3D11_BOX) { escrita(r) }
    copiar_parte1 FnCopiarParte1, _c, (r: *mut c_void, s: u32, x: u32, y: u32, z: u32, o: *mut c_void, so: u32, b: *const D3D11_BOX, f: u32) { escrita(r) }
    ejecutar FnEjecutar, c, (l: *mut c_void, r: i32) { ya_ejecuta(c) }
}
thread_local!(pub(crate) static ADENTRO: Cell<bool> = const { Cell::new(false) });

unsafe fn escrita(r: *mut c_void) {
    if r.is_null() || ADENTRO.get() { return; }
    if let Some(r) = ID3D11Resource::from_raw_borrowed(&r) { con_ficha(r, |f| f.estado.cambiada()); }
}

/// El hilo principal manda lo que grabaron los demás: buen momento para leer lo que pidieron.
unsafe fn ya_ejecuta(c: *mut c_void) {
    if ADENTRO.get() || (PENDIENTES.load(Relaxed) == 0 && LEYENDOSE.load(Relaxed) == 0) { return; }
    let Some(ctx) = ID3D11DeviceContext::from_raw_borrowed(&c) else { return };
    let _d = Dentro::entrar();
    atender(ctx);
    recoger(ctx);
}
/// Mientras viva, lo que se le pida a DirectX desde este hilo es nuestro.
pub(crate) struct Dentro;
impl Dentro { pub(crate) fn entrar() -> Dentro { ADENTRO.set(true); Dentro } }
impl Drop for Dentro { fn drop(&mut self) { ADENTRO.set(false); } }

mod vistas {
    use super::*;
    pub static VA: [AtomicUsize; 2] = [AtomicUsize::new(0), AtomicUsize::new(0)];
    unsafe fn pasa<const I: usize>(c: *mut c_void, desde: u32, n: u32, v: *const *mut c_void) {
        let va: FnVistas = std::mem::transmute(VA[I].load(Acquire));
        if v.is_null() || n == 0 || n > 128 || ADENTRO.get() { return va(c, desde, n, v); }
        let mut nuevas = [std::ptr::null_mut::<c_void>(); 128];
        let cambio = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _d = Dentro::entrar();
            let epoca = EPOCA.load(Acquire);
            let ctx = ID3D11DeviceContext::from_raw_borrowed(&c);
            let mut cambio = false;
            for i in 0..n as usize {
                let o = *v.add(i);
                nuevas[i] = o;
                let Some(s) = ID3D11ShaderResourceView::from_raw_borrowed(&o) else { continue };
                let (c, sabida) = (casilla(o as usize), |k: usize| ATAJO.with(|a| a[k].get()));
                let (v, e, h) = sabida(c);
                let h = if v == o as usize && e == epoca { h as *mut c_void } else {
                    let (h, fija) = mirar(s, ctx);
                    if fija { ATAJO.with(|a| a[c].set((o as usize, epoca, h as usize))); }
                    h
                };
                if !h.is_null() { nuevas[i] = h; cambio = true; }
            }
            if let (true, Some(c)) = (LEYENDOSE.load(Relaxed) > 0 || PENDIENTES.load(Relaxed) > 0, ctx) { atender(c); recoger(c); }
            cambio
        }));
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

/// Qué vista poner en lugar de esta (nula = la del juego) y si eso ya no cambia solo.
unsafe fn mirar(s: &ID3D11ShaderResourceView, ctx: Option<&ID3D11DeviceContext>) -> (*mut c_void, bool) {
    let nada = std::ptr::null_mut();
    match con_ficha(s, |f| (f.estado.fase.load(Acquire), f.estado.hd[f.srgb as usize].load(Acquire), f.estado.cambio_ms.load(Relaxed))) {
        Some((PUESTA, h, _)) => return (h, true),
        Some((DEJADA | SIN, ..)) => return (nada, true),
        Some((NUEVA, _, t)) if ahora().saturating_sub(t) >= QUIETA_MS => if let Some(c) = ctx { pedir(s, c) },
        Some(_) => {}
        None => estrenar(s),
    }
    (nada, false)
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
        && td.MiscFlags & D3D11_RESOURCE_MISC_TILED.0 as u32 == 0
        // Una tabla de colores (1024×32) se lee por posición exacta: agrandada, tiñe el juego.
        && td.Width != td.Height * td.Height && td.Height != td.Width * td.Width
        && td.Width.min(td.Height) >= LADO_MIN && td.Width.max(td.Height) <= LADO_MAX && bloque(td.Format.0 as u32).is_some();
    let e = Estado::nuevo(if sirve { NUEVA } else { DEJADA });
    pegar(&t, e.clone(), false);
    pegar(s, e, srgb);
}

// ───────── leer la imagen sin frenar el juego ─────────
struct Lectura { t: ID3D11Texture2D, c: Cabeza, estado: Arc<Estado>, version: u32, srgb: bool, dev: usize, abierta: bool, lista: Arc<AtomicBool> }
static LECTURAS: Mutex<Vec<Lectura>> = Mutex::new(vec![]);
static LEYENDOSE: AtomicUsize = AtomicUsize::new(0);
static ULTIMA: AtomicU64 = AtomicU64::new(0);

struct Pendiente { t: ID3D11Texture2D, e: Arc<Estado>, srgb: bool, dev: usize }
// Solo se guarda y se suelta; quien la usa es el hilo principal.
unsafe impl Send for Pendiente {}
static COLA: Mutex<Vec<Pendiente>> = Mutex::new(vec![]);
static PENDIENTES: AtomicUsize = AtomicUsize::new(0);

fn hay_turno() -> bool { LEYENDOSE.load(Relaxed) < 4 && ahora() >= ULTIMA.load(Relaxed) + 4 }

/// Pide una copia a la gráfica: pocas a la vez y espaciadas, para que no dé tirones.
unsafe fn pedir(s: &ID3D11ShaderResourceView, ctx: &ID3D11DeviceContext) {
    let directo = ctx.GetType() == D3D11_DEVICE_CONTEXT_IMMEDIATE;
    if if directo { !hay_turno() } else { PENDIENTES.load(Relaxed) >= 8 } { return; }
    let Some((e, srgb)) = con_ficha(s, |f| (f.estado.clone(), f.srgb)) else { return };
    let (Ok(Ok(t)), Ok(dev)) = (s.GetResource().map(|r| r.cast::<ID3D11Texture2D>()), s.GetDevice()) else { return e.fase.store(DEJADA, Release) };
    if directo { return copiar_a_ram(ctx, &dev, &t, e, srgb); }
    if e.fase.compare_exchange(NUEVA, ESPERA, AcqRel, Relaxed).is_err() { return; }
    let mut c = COLA.lock().unwrap_or_else(|p| p.into_inner());
    c.push(Pendiente { t, e, srgb, dev: dev.as_raw() as usize });
    PENDIENTES.store(c.len(), Relaxed);
}

/// Lo que pidieron los otros hilos, en el que sí puede.
unsafe fn atender(ctx: &ID3D11DeviceContext) {
    if PENDIENTES.load(Relaxed) == 0 || ctx.GetType() != D3D11_DEVICE_CONTEXT_IMMEDIATE { return; }
    let Ok(dev) = ctx.GetDevice() else { return };
    while hay_turno() {
        let p = {
            let mut c = COLA.lock().unwrap_or_else(|p| p.into_inner());
            let Some(i) = c.iter().position(|p| p.dev == dev.as_raw() as usize) else { return };
            let p = c.remove(i);
            PENDIENTES.store(c.len(), Relaxed);
            p
        };
        // Si cambió mientras esperaba, ya volverá a pedirse.
        if p.e.fase.load(Acquire) == ESPERA { copiar_a_ram(ctx, &dev, &p.t, p.e, p.srgb); }
    }
}

unsafe fn copiar_a_ram(ctx: &ID3D11DeviceContext, dev: &ID3D11Device, t: &ID3D11Texture2D, e: Arc<Estado>, srgb: bool) {
    let mut d = D3D11_TEXTURE2D_DESC::default();
    t.GetDesc(&mut d);
    (d.MipLevels, d.Usage, d.BindFlags, d.CPUAccessFlags, d.MiscFlags) = (1, D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32, 0);
    let mut copia = None;
    let _ = dev.CreateTexture2D(&d, None, Some(&mut copia));
    let Some(copia) = copia else { return e.fase.store(DEJADA, Release) };
    // Antes de copiar: si otro hilo la cambia a la mitad, no vale.
    let version = e.cambios.load(Acquire);
    e.fase.store(LEYENDO, Release);
    ctx.CopySubresourceRegion(&copia, 0, 0, 0, 0, t, 0, None);
    ULTIMA.store(ahora(), Relaxed);
    LEYENDOSE.fetch_add(1, AcqRel);
    let l = Lectura { t: copia, c: Cabeza { ancho: d.Width, alto: d.Height, niveles: 1, formato: d.Format.0 as u32 }, version, srgb, estado: e, dev: dev.as_raw() as usize, abierta: false, lista: Arc::new(AtomicBool::new(false)) };
    LECTURAS.lock().unwrap_or_else(|p| p.into_inner()).push(l);
}

/// Lo que la gráfica ya terminó pasa al taller, y se cierra lo que el taller ya leyó.
unsafe fn recoger(ctx: &ID3D11DeviceContext) {
    if ctx.GetType() != D3D11_DEVICE_CONTEXT_IMMEDIATE { return; }
    let Ok(dev) = ctx.GetDevice() else { return };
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
                let (estado, version, srgb, lista, c, dev) = (l.estado.clone(), l.version, l.srgb, l.lista.clone(), l.c, dev.clone());
                taller::encargar(Box::new(move |libro| {
                    let leida = leida;
                    let datos = libro.copiar(&leida);
                    lista.store(true, Release);
                    let hd = datos.and_then(|d| libro.buscar(c, d));
                    terminar(&dev, &estado, version, srgb, hd);
                }));
                true
            }
            Err(e) if e.code() == windows::Win32::Graphics::Dxgi::DXGI_ERROR_WAS_STILL_DRAWING => true,
            Err(_) => { l.estado.fase.store(DEJADA, Release); LEYENDOSE.fetch_sub(1, AcqRel); false }
        }
    });
}

/// (En el taller) Sube la mejorada y la deja lista para la próxima vez que se dibuje.
fn terminar(dev: &ID3D11Device, e: &Arc<Estado>, version: u32, srgb: bool, hd: Option<(Cabeza, Vec<u8>)>) {
    let sigue = || e.cambios.load(Acquire) == version;
    let pasar = |a: u8| { if sigue() { let _ = e.fase.compare_exchange(LEYENDO, a, AcqRel, Relaxed); } };
    let Some((c, datos)) = hd else { return pasar(SIN) };
    let pesa = datos.len() as u64;
    // Las grandes ya se ven bien: solo pueden gastar la mitad, y queda sitio para las chicas.
    let tope = TOPE.load(Relaxed).min(ajustes().map_or(0, |a| a.tope)) / if c.ancho as u64 * c.alto as u64 > 2048 * 2048 { 2 } else { 1 };
    if !sigue() || CUENTAS.gastada.load(Relaxed) + pesa > tope { return pasar(SIN); }
    // Con su tipo exacto y una sola vista: pedir las dos (normal y sRGB) de una imagen sin tipo
    // cierra el juego con el DirectX por software de Windows.
    let formato = match (c.formato == 98, srgb) {
        (true, false) => DXGI_FORMAT_BC7_UNORM,
        (true, true) => DXGI_FORMAT_BC7_UNORM_SRGB,
        (false, false) => DXGI_FORMAT_R8G8B8A8_UNORM,
        (false, true) => DXGI_FORMAT_R8G8B8A8_UNORM_SRGB,
    };
    taller::traza("subir");
    let r = (|| unsafe {
        let d = D3D11_TEXTURE2D_DESC { Width: c.ancho, Height: c.alto, MipLevels: c.niveles, ArraySize: 1, Format: formato, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, CPUAccessFlags: 0, MiscFlags: 0 };
        let (mut ini, mut i) = (vec![], 0);
        for n in 0..c.niveles {
            let (f, a) = fila((c.ancho >> n).max(1), (c.alto >> n).max(1), c.formato)?;
            ini.push(D3D11_SUBRESOURCE_DATA { pSysMem: datos[i..].as_ptr() as *const c_void, SysMemPitch: f as u32, SysMemSlicePitch: 0 });
            i += f * a;
        }
        let (mut t, mut s) = (None, None);
        dev.CreateTexture2D(&d, Some(ini.as_ptr()), Some(&mut t)).ok()?;
        dev.CreateShaderResourceView(&t?, None, Some(&mut s)).ok()?;
        let s = s?;
        // Una herramienta que guarda y repone lo que hay puesto puede devolvernos la nuestra.
        pegar(&s, Estado::nuevo(DEJADA), false);
        Some(s.into_raw())
    })();
    let Some(v) = r else { return pasar(DEJADA) };
    taller::traza("lista");
    e.jubilar(e.hd[srgb as usize].swap(v, AcqRel));
    CUENTAS.gastada.fetch_add(pesa, Relaxed);
    e.gastada.store(pesa, Release);
    if sigue() && e.fase.compare_exchange(LEYENDO, PUESTA, AcqRel, Relaxed).is_ok() {
        CUENTAS.puestas.fetch_add(1, Relaxed);
        // El juego la cambió justo ahora: la nuestra ya no vale.
        if !sigue() { e.cambiada(); }
    }
}

/// Lo que esta gráfica puede prestar para mejoradas.
static TOPE: AtomicU64 = AtomicU64::new(512 << 20);
unsafe fn medir_memoria(dev: &ID3D11Device) {
    let Ok(d) = dev.cast::<windows::Win32::Graphics::Dxgi::IDXGIDevice>().and_then(|d| d.GetAdapter()).and_then(|a| a.GetDesc()) else { return };
    let (suya, prestada) = (d.DedicatedVideoMemory as u64, d.SharedSystemMemory as u64);
    // Una integrada usa la RAM del PC, que también necesita el juego.
    let n = if suya >= 2 << 30 { suya / 4 } else { (suya + prestada) / 8 };
    // En 32 bits el juego entero cabe en 2 a 4 GB.
    TOPE.store(if cfg!(target_pointer_width = "32") { n.min(384 << 20) } else { n }, Relaxed);
}

/// Filtro anisotrópico: los muestreos «lineales del todo» pasan a anisotrópicos, para que los
/// suelos y paredes vistos de lado no salgan borrosos. Los de sombras y los de puntos no.
mod muestreo {
    use super::*;
    type Fn_ = unsafe extern "system" fn(*mut c_void, *const D3D11_SAMPLER_DESC, *mut *mut c_void) -> HRESULT;
    static VA: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "system" fn pasa(d: *mut c_void, desc: *const D3D11_SAMPLER_DESC, sale: *mut *mut c_void) -> HRESULT {
        let va: Fn_ = std::mem::transmute(VA.load(Acquire));
        let filtro = ajustes().map_or(0, |a| a.filtro);
        if filtro > 1 && !desc.is_null() && !sale.is_null() && (*desc).Filter == D3D11_FILTER_MIN_MAG_MIP_LINEAR && (*desc).MaxLOD > 0.0 {
            let otro = D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_ANISOTROPIC, MaxAnisotropy: filtro, ..*desc };
            let r = va(d, &otro, sale);
            // Una gráfica muy vieja puede no dar tanto: entonces va como lo pidió el juego.
            if r.is_ok() { taller::filtrado(); return r; }
        }
        va(d, desc, sale)
    }
    pub unsafe fn enganchar(donde: usize) -> bool {
        if puestos(donde) { return true; }
        let Ok(va) = minhook::MinHook::create_hook(donde as *mut c_void, pasa as Fn_ as *mut c_void) else { return false };
        VA.store(va as usize, Release);
        minhook::MinHook::enable_hook(donde as *mut c_void).is_ok()
    }
}

pub fn activo() -> bool { ajustes().is_some() }

/// Pone los desvíos la primera vez que el juego crea un dispositivo (luego ya están).
pub unsafe fn poner(dev: *mut c_void) {
    if !activo() { return; }
    let _ = std::panic::catch_unwind(|| {
        let Some(dev) = ID3D11Device::from_raw_borrowed(&dev) else { return };
        if ajustes().is_some_and(|a| a.filtro > 1) { muestreo::enganchar(dev.vtable().CreateSamplerState as usize); }
        // BC7 pide DirectX 11 de verdad.
        if dev.GetFeatureLevel().0 < 0xb000 { return taller::anotar_estado("error=gráfica sin DirectX 11\n"); }
        medir_memoria(dev);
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
            if i == 0 { bien &= ejecutar::enganchar(t.ExecuteCommandList as usize, i); }
            if let Ok(c1) = c.cast::<ID3D11DeviceContext1>() {
                let t = c1.vtable();
                bien &= subir1::enganchar(t.UpdateSubresource1 as usize, i);
                bien &= copiar_parte1::enganchar(t.CopySubresourceRegion1 as usize, i);
            }
        }
        taller::anotar_estado(if bien { "" } else { "error=no pude poner todos los desvíos\n" });
    });
}
