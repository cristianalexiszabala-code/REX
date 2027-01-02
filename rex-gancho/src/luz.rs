//! Sombras suaves, luz que rebota y reflejos con rayos, encima de lo que dibuja el juego (luz.hlsl).
//! Hace falta saber a qué distancia está cada punto: de las imágenes de profundidad que usa el juego se
//! toma la de la escena (la que más dibujos recibe y tiene la forma de la pantalla). La luz se pone antes de
//! los marcadores: cuando ya hubo escena y el juego empieza a dibujar en la pantalla sin mirar distancias.
use crate::gancho::{desvios, puestos, Dentro, ADENTRO};
use crate::taller;
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering::*};
use std::sync::{Mutex, MutexGuard, OnceLock};
use windows::core::{s, w, Interface, BOOL, HRESULT, PCSTR};
use windows::Win32::Foundation::RECT;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

/// Con menos dibujos que estos no es una escena (un adorno, un botón en 3D).
const DIBUJOS_MIN: u32 = 3;
/// Una profundidad que el juego lleva estos cuadros sin usar se suelta.
const OLVIDO: u32 = 90;
/// La imagen de la que se deduce el piso.
const CARAS: (u32, u32) = (64, 36);

/// 0 = apagado; 1 a 3. Lo dice rex_hd/rayos.txt, junto a la .dll.
pub fn nivel() -> u32 {
    static N: OnceLock<u32> = OnceLock::new();
    *N.get_or_init(|| (|| {
        let t = std::fs::read_to_string(std::env::current_exe().ok()?.parent()?.join("rex_hd").join("rayos.txt")).ok()?;
        t.lines().find_map(|l| l.trim().strip_prefix("nivel=")?.trim().parse().ok())
    })().unwrap_or(0).min(3))
}

/// Para la pantalla de REX: si funcionó con este juego y, si no, por qué.
fn anotar(que: &str) {
    static ULTIMA: Mutex<String> = Mutex::new(String::new());
    let mut u = ULTIMA.lock().unwrap_or_else(|p| p.into_inner());
    if *u == que { return; }
    *u = que.into();
    taller::traza(que);
    if let Some(d) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("rex_hd"))) { let _ = std::fs::write(d.join("rayos_estado.txt"), que); }
}

struct Prof {
    t: ID3D11Texture2D,
    d: D3D11_TEXTURE2D_DESC,
    /// Dibujos desde la última vez que se borró, y en la copia guardada.
    dibujos: u32,
    guardados: u32,
    total: u32,
    sin_usar: u32,
    al_reves: bool,
    copia: Option<(ID3D11Texture2D, ID3D11ShaderResourceView)>,
}

struct Obra {
    dev: usize,
    vs: ID3D11VertexShader,
    /// [profundidad normal, con varias muestras] y en cada una: rayos, junta, caras.
    ps: [[ID3D11PixelShader; 3]; 2],
    suave: ID3D11SamplerState,
    datos: ID3D11Buffer,
    mezcla: ID3D11BlendState,
    raster: ID3D11RasterizerState,
    hondo: ID3D11DepthStencilState,
    /// Las que dependen del tamaño: pantalla (con su copia), rayos y reflejos a la mitad.
    tam: Option<Tam>,
    caras: (ID3D11Texture2D, ID3D11RenderTargetView, ID3D11Texture2D),
    pedida: u32,
    /// Cuánto mira hacia abajo la cámara (radianes) y qué tan seguro es.
    angulo: f32,
    fe: f32,
}
struct Tam { w: u32, h: u32, f: DXGI_FORMAT, pantalla: ID3D11Texture2D, vp: ID3D11ShaderResourceView, rtv: [ID3D11RenderTargetView; 2], srv: [ID3D11ShaderResourceView; 2] }

#[derive(Default)]
struct Mesa { profs: Vec<Prof>, principal: usize, obra: Option<Obra>, cuadro: u32, hechos: u32, tarde: u32 }
// Las cosas de DirectX 11 se pueden guardar en cualquier hilo; quien dibuja es siempre el principal.
unsafe impl Send for Mesa {}
static MESA: Mutex<Option<Mesa>> = Mutex::new(None);
fn mesa() -> MutexGuard<'static, Option<Mesa>> { MESA.lock().unwrap_or_else(|p| p.into_inner()) }

/// La imagen que va a la pantalla (solo para comparar).
static PANTALLA: AtomicUsize = AtomicUsize::new(0);
static ANCHO: AtomicU32 = AtomicU32::new(0);
static ALTO: AtomicU32 = AtomicU32::new(0);
static PUESTA: AtomicBool = AtomicBool::new(false);
/// Dibujos en la pantalla después de que hubo escena: [con profundidad, planos].
static EN_PANTALLA: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];
/// Dibujos que lleva la escena en este cuadro.
static ESCENA: AtomicU32 = AtomicU32::new(0);

/// Dónde dibuja ahora este hilo.
#[derive(Clone, Copy, Default)]
struct Aqui { ctx: usize, prof: usize, n: u32, pantalla: bool }
thread_local!(static AQUI: Cell<Aqui> = const { Cell::new(Aqui { ctx: 0, prof: 0, n: 0, pantalla: false }) });

type Obj = *mut c_void;
type FnBlancos = unsafe extern "system" fn(Obj, u32, *const Obj, Obj);
type FnBlancosUav = unsafe extern "system" fn(Obj, u32, *const Obj, Obj, u32, u32, *const Obj, *const u32);
type FnLimpiar = unsafe extern "system" fn(Obj, Obj, u32, f32, u8);
type FnDraw = unsafe extern "system" fn(Obj, u32, u32);
type FnDrawIndexed = unsafe extern "system" fn(Obj, u32, u32, i32);
type FnDrawInst = unsafe extern "system" fn(Obj, u32, u32, u32, u32);
type FnDrawIndexedInst = unsafe extern "system" fn(Obj, u32, u32, u32, i32, u32);
type FnDrawInd = unsafe extern "system" fn(Obj, Obj, u32);
desvios! {
    blancos FnBlancos, c, (n: u32, r: *const Obj, d: Obj) { blanco(c, n, r, d) }
    blancos_uav FnBlancosUav, c, (n: u32, r: *const Obj, d: Obj, s: u32, m: u32, u: *const Obj, i: *const u32) { if n != u32::MAX { blanco(c, n, r, d) } }
    limpiar FnLimpiar, c, (d: Obj, f: u32, z: f32, e: u8) { if f & 1 != 0 { limpia(c, d, z) } }
    dibujo FnDraw, c, (n: u32, a: u32) { dibuja(c) }
    dibujo_i FnDrawIndexed, c, (n: u32, a: u32, b: i32) { dibuja(c) }
    dibujo_v FnDrawInst, c, (n: u32, m: u32, a: u32, b: u32) { dibuja(c) }
    dibujo_iv FnDrawIndexedInst, c, (n: u32, m: u32, a: u32, b: i32, d: u32) { dibuja(c) }
    dibujo_vg FnDrawInd, c, (b: Obj, o: u32) { dibuja(c) }
    dibujo_ivg FnDrawInd, c, (b: Obj, o: u32) { dibuja(c) }
}

/// De qué imagen es una vista. Solo la dirección: la vista la mantiene viva.
unsafe fn imagen(v: Obj) -> Option<ID3D11Resource> { ID3D11View::from_raw_borrowed(&v)?.GetResource().ok() }

/// Lo dibujado hasta aquí se le apunta a su profundidad.
fn apuntar(a: Aqui) {
    if a.prof == 0 || a.n == 0 { return; }
    if let Some(m) = mesa().as_mut() {
        let principal = m.principal;
        if let Some(p) = m.profs.iter_mut().find(|p| p.t.as_raw() as usize == a.prof) {
            p.dibujos += a.n;
            p.total += a.n;
            p.sin_usar = 0;
            if a.prof == principal { ESCENA.fetch_add(a.n, Relaxed); }
        }
    }
}

unsafe fn blanco(c: Obj, n: u32, r: *const Obj, d: Obj) {
    if ADENTRO.get() { return; }
    apuntar(AQUI.get());
    let pantalla = PANTALLA.load(Relaxed);
    let en = n > 0 && !r.is_null() && !(*r).is_null() && pantalla != 0 && imagen(*r).is_some_and(|i| i.as_raw() as usize == pantalla);
    AQUI.set(Aqui { ctx: c as usize, prof: if d.is_null() { 0 } else { conocer(d, None) }, n: 0, pantalla: en });
}

/// La profundidad de una vista, apuntada si es nueva y puede ser la de la escena.
unsafe fn conocer(d: Obj, limpia: Option<f32>) -> usize {
    let Some(i) = imagen(d) else { return 0 };
    let k = i.as_raw() as usize;
    let mut g = mesa();
    let m = g.get_or_insert_with(Mesa::default);
    let p = match m.profs.iter().position(|p| p.t.as_raw() as usize == k) {
        Some(x) => &mut m.profs[x],
        None => {
            let Ok(t) = i.cast::<ID3D11Texture2D>() else { return 0 };
            let mut td = D3D11_TEXTURE2D_DESC::default();
            t.GetDesc(&mut td);
            let (w, h) = (ANCHO.load(Relaxed), ALTO.load(Relaxed));
            // La forma de la pantalla, aunque el juego dibuje más chico o más grande. Las sombras suelen ser cuadradas.
            if w == 0 || td.ArraySize != 1 || formatos(td.Format).is_none() || td.Width * 5 < w * 2 || td.Width > w * 2 + 8 || ((td.Width * h) as f32 / (td.Height * w).max(1) as f32 - 1.0).abs() > 0.06 { return 0; }
            m.profs.push(Prof { t, d: td, dibujos: 0, guardados: 0, total: 0, sin_usar: 0, al_reves: false, copia: None });
            m.profs.last_mut().unwrap()
        }
    };
    if let Some(z) = limpia { p.al_reves = z < 0.5; }
    k
}

fn formatos(f: DXGI_FORMAT) -> Option<(DXGI_FORMAT, DXGI_FORMAT, f32)> {
    Some(match f {
        DXGI_FORMAT_D24_UNORM_S8_UINT | DXGI_FORMAT_R24G8_TYPELESS => (DXGI_FORMAT_R24G8_TYPELESS, DXGI_FORMAT_R24_UNORM_X8_TYPELESS, 1.0 / 16777216.0),
        DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32_TYPELESS => (DXGI_FORMAT_R32_TYPELESS, DXGI_FORMAT_R32_FLOAT, 1.0 / 16777216.0),
        DXGI_FORMAT_D32_FLOAT_S8X24_UINT | DXGI_FORMAT_R32G8X24_TYPELESS => (DXGI_FORMAT_R32G8X24_TYPELESS, DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS, 1.0 / 16777216.0),
        DXGI_FORMAT_D16_UNORM | DXGI_FORMAT_R16_TYPELESS => (DXGI_FORMAT_R16_TYPELESS, DXGI_FORMAT_R16_UNORM, 1.0 / 65536.0),
        _ => return None,
    })
}

/// El juego borra una profundidad (al empezar otra parte, como el arma en la mano): antes se guarda.
unsafe fn limpia(c: Obj, d: Obj, z: f32) {
    if ADENTRO.get() || d.is_null() { return; }
    let a = AQUI.get();
    apuntar(a);
    AQUI.set(Aqui { n: 0, ..a });
    let k = conocer(d, None);
    if k == 0 { return; }
    let Some(ctx) = ID3D11DeviceContext::from_raw_borrowed(&c) else { return };
    let directo = ctx.GetType() == D3D11_DEVICE_CONTEXT_IMMEDIATE;
    let mut g = mesa();
    let Some(m) = g.as_mut() else { return };
    let principal = m.principal;
    let Some(p) = m.profs.iter_mut().find(|p| p.t.as_raw() as usize == k) else { return };
    if k == principal && directo && p.dibujos > p.guardados && p.dibujos >= DIBUJOS_MIN && !PUESTA.load(Relaxed) {
        let _d = Dentro::entrar();
        if p.copiar(ctx).is_some() { p.guardados = p.dibujos; }
    }
    p.dibujos = 0;
    p.al_reves = z < 0.5;
}

impl Prof {
    unsafe fn copiar(&mut self, ctx: &ID3D11DeviceContext) -> Option<()> {
        if self.copia.is_none() {
            let (sin, lee, _) = formatos(self.d.Format)?;
            let d = D3D11_TEXTURE2D_DESC { Format: sin, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, CPUAccessFlags: 0, MiscFlags: 0, ..self.d };
            let sd = D3D11_SHADER_RESOURCE_VIEW_DESC { Format: lee, ViewDimension: if d.SampleDesc.Count > 1 { D3D11_SRV_DIMENSION_TEXTURE2DMS } else { D3D11_SRV_DIMENSION_TEXTURE2D }, Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1 } } };
            let dev = ctx.GetDevice().ok()?;
            let (mut t, mut v) = (None, None);
            dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { MipLevels: 1, ..d }, None, Some(&mut t)).ok()?;
            dev.CreateShaderResourceView(t.as_ref()?, Some(&sd), Some(&mut v)).ok()?;
            self.copia = Some((t?, v?));
        }
        ctx.CopySubresourceRegion(&self.copia.as_ref()?.0, 0, 0, 0, 0, &self.t, 0, None);
        Some(())
    }
}

unsafe fn dibuja(c: Obj) {
    let mut a = AQUI.get();
    if a.ctx != c as usize || ADENTRO.get() { return; }
    a.n += 1;
    AQUI.set(a);
    if !a.pantalla || PUESTA.load(Relaxed) { return; }
    // ¿Ya se dibujó la escena y esto es lo que va encima?
    let suya = { let v = ESCENA.load(Relaxed); if a.prof != 0 { v + a.n } else { v } };
    if suya < DIBUJOS_MIN { return; }
    let Some(ctx) = ID3D11DeviceContext::from_raw_borrowed(&c) else { return };
    let mut plano = a.prof == 0;
    if !plano {
        let (mut e, mut r) = (None, 0);
        ctx.OMGetDepthStencilState(Some(&mut e), Some(&mut r));
        if let Some(e) = e {
            let mut d = D3D11_DEPTH_STENCIL_DESC::default();
            e.GetDesc(&mut d);
            plano = !d.DepthEnable.as_bool() || d.DepthFunc == D3D11_COMPARISON_ALWAYS;
        }
    }
    if !plano { EN_PANTALLA[0].fetch_add(1, Relaxed); return; }
    // El primer dibujo plano suele ser la escena misma, que el juego trae de otra imagen.
    if EN_PANTALLA[0].load(Relaxed) < DIBUJOS_MIN && EN_PANTALLA[1].fetch_add(1, Relaxed) == 0 { return; }
    if ctx.GetType() != D3D11_DEVICE_CONTEXT_IMMEDIATE { return; }
    a.n -= 1;
    apuntar(a);
    AQUI.set(Aqui { n: 1, ..a });
    let mut v = None;
    ctx.OMGetRenderTargets(Some(std::slice::from_mut(&mut v)), None);
    let Some(t) = v.and_then(|v: ID3D11RenderTargetView| v.GetResource().ok()).and_then(|r| r.cast::<ID3D11Texture2D>().ok()) else { return };
    let _d = Dentro::entrar();
    poner_luz(ctx, &t, false);
}

// ───────── la pantalla: saber cuál es y cerrar cada cuadro ─────────
type FnPresent = unsafe extern "system" fn(Obj, u32, u32) -> HRESULT;
type FnPresent1 = unsafe extern "system" fn(Obj, u32, u32, *const c_void) -> HRESULT;
type FnCadena = unsafe extern "system" fn(Obj, Obj, *const c_void, *mut Obj) -> HRESULT;
type FnCadenaHwnd = unsafe extern "system" fn(Obj, Obj, Obj, *const c_void, *const c_void, Obj, *mut Obj) -> HRESULT;
static VA: [AtomicUsize; 4] = [const { AtomicUsize::new(0) }; 4];
unsafe fn desviar(donde: usize, a: *mut c_void, i: usize) {
    if VA[i].load(Acquire) != 0 || puestos(donde) { return; }
    if let Ok(va) = minhook::MinHook::create_hook(donde as Obj, a) {
        VA[i].store(va as usize, Release);
        let _ = minhook::MinHook::enable_hook(donde as Obj);
    }
}
fn seguro(f: impl FnOnce()) { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); }
/// DXGI_PRESENT_TEST: el juego solo pregunta, no enseña nada.
const DE_PRUEBA: u32 = 1;
unsafe extern "system" fn present(s: Obj, i: u32, f: u32) -> HRESULT {
    if f & DE_PRUEBA == 0 { seguro(|| ensena(s)); }
    std::mem::transmute::<usize, FnPresent>(VA[0].load(Acquire))(s, i, f)
}
unsafe extern "system" fn present1(s: Obj, i: u32, f: u32, p: *const c_void) -> HRESULT {
    if f & DE_PRUEBA == 0 { seguro(|| ensena(s)); }
    std::mem::transmute::<usize, FnPresent1>(VA[1].load(Acquire))(s, i, f, p)
}
unsafe extern "system" fn cadena(f: Obj, d: Obj, de: *const c_void, sale: *mut Obj) -> HRESULT {
    let r = std::mem::transmute::<usize, FnCadena>(VA[2].load(Acquire))(f, d, de, sale);
    if r.is_ok() && !sale.is_null() { seguro(|| mirar_cadena(*sale)); }
    r
}
unsafe extern "system" fn cadena_hwnd(f: Obj, d: Obj, h: Obj, de: *const c_void, fs: *const c_void, o: Obj, sale: *mut Obj) -> HRESULT {
    let r = std::mem::transmute::<usize, FnCadenaHwnd>(VA[3].load(Acquire))(f, d, h, de, fs, o, sale);
    if r.is_ok() && !sale.is_null() { seguro(|| mirar_cadena(*sale)); }
    r
}
pub unsafe fn mirar_cadena(s: Obj) {
    if nivel() == 0 { return; }
    let Some(s) = IDXGISwapChain::from_raw_borrowed(&s) else { return };
    desviar(s.vtable().Present as usize, present as FnPresent as Obj, 0);
    if let Ok(s1) = s.cast::<IDXGISwapChain1>() { desviar(s1.vtable().Present1 as usize, present1 as FnPresent1 as Obj, 1); }
}

unsafe fn ensena(s: Obj) {
    // Present1 puede llamar a Present por dentro.
    if ADENTRO.get() { return; }
    let _d = Dentro::entrar();
    let Some(s) = IDXGISwapChain::from_raw_borrowed(&s) else { return };
    let (Ok(dev), Ok(t)) = (s.GetDevice::<ID3D11Device>(), s.GetBuffer::<ID3D11Texture2D>(0)) else { return };
    let Ok(ctx) = dev.GetImmediateContext() else { return };
    let a = AQUI.get();
    apuntar(a);
    AQUI.set(Aqui { n: 0, ..a });
    let mut d = D3D11_TEXTURE2D_DESC::default();
    t.GetDesc(&mut d);
    let cambio = ANCHO.swap(d.Width, Relaxed) != d.Width || ALTO.swap(d.Height, Relaxed) != d.Height;
    PANTALLA.store(t.as_raw() as usize, Relaxed);
    if !cambio && !PUESTA.load(Relaxed) { poner_luz(&ctx, &t, true); }
    if let Some(m) = mesa().as_mut() {
        if cambio { m.profs.clear(); }
        for p in &mut m.profs { p.sin_usar += 1; }
        m.profs.retain(|p| p.sin_usar < OLVIDO);
        // La escena del cuadro que viene será la misma que la de este.
        m.principal = m.profs.iter().filter(|p| p.total >= DIBUJOS_MIN).max_by_key(|p| p.total).map_or(0, |p| p.t.as_raw() as usize);
        for p in &mut m.profs { if p.t.as_raw() as usize != m.principal { p.copia = None; } (p.dibujos, p.guardados, p.total) = (0, 0, 0); }
        m.cuadro += 1;
        if PUESTA.load(Relaxed) { m.hechos += 1; }
        if m.cuadro % 120 == 0 {
            anotar(&if m.hechos == 0 { format!("rayos=0\nprofundidades={}\n", m.profs.len()) } else { format!("rayos=1\nencima={}\npiso={}\n", (m.tarde * 2 > m.hechos) as u32, m.obra.as_ref().is_some_and(|o| o.fe > 0.5) as u32) });
            (m.hechos, m.tarde) = (0, 0);
        }
    }
    PUESTA.store(false, Relaxed);
    ESCENA.store(0, Relaxed);
    for e in &EN_PANTALLA { e.store(0, Relaxed); }
}

// ───────── los sombreadores ─────────
const HLSL: &str = include_str!("luz.hlsl");
type FnCompilar = unsafe extern "system" fn(*const c_void, usize, PCSTR, *const D3D_SHADER_MACRO, Obj, PCSTR, PCSTR, u32, u32, *mut Option<ID3DBlob>, *mut Option<ID3DBlob>) -> HRESULT;
/// Se traducen en otro hilo mientras el juego carga. El compilador viene con Windows.
fn sombras() -> Option<&'static Vec<Vec<u8>>> {
    static S: OnceLock<Option<Vec<Vec<u8>>>> = OnceLock::new();
    static PEDIDAS: AtomicBool = AtomicBool::new(false);
    if !PEDIDAS.swap(true, AcqRel) {
        std::thread::spawn(|| unsafe {
            let f: Option<FnCompilar> = LoadLibraryW(w!("d3dcompiler_47.dll")).ok().and_then(|m| GetProcAddress(m, s!("D3DCompile"))).map(|f| std::mem::transmute(f));
            let hacer = |entrada: PCSTR, clase: PCSTR, muestras: bool| {
                let m = [D3D_SHADER_MACRO { Name: s!("MUESTRAS"), Definition: s!("1") }, D3D_SHADER_MACRO::default()];
                let (mut b, mut e) = (None, None);
                let r = f?(HLSL.as_ptr() as *const c_void, HLSL.len(), PCSTR::null(), if muestras { m.as_ptr() } else { std::ptr::null() }, std::ptr::null_mut(), entrada, clase, 0, 0, &mut b, &mut e);
                let datos = |b: ID3DBlob| std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec();
                if r.is_err() { taller::traza(&e.map(|e| String::from_utf8_lossy(&datos(e)).into_owned()).unwrap_or_default()); return None; }
                b.map(datos)
            };
            let v: Option<Vec<_>> = std::iter::once(hacer(s!("vs"), s!("vs_4_1"), false)).chain([false, true].into_iter().flat_map(|m| [s!("rayos"), s!("junta"), s!("caras")].map(|n| hacer(n, s!("ps_4_1"), m)))).collect();
            if v.is_none() { anotar("error=sombras\n"); }
            let _ = S.set(v);
        });
    }
    S.get()?.as_ref()
}

#[repr(C)]
struct Datos { tam: [f32; 4], prof: [f32; 4], cuanto: [f32; 4], arriba: [f32; 4], vista: [f32; 4] }

fn imagen_desc(w: u32, h: u32, f: DXGI_FORMAT, lig: D3D11_BIND_FLAG) -> D3D11_TEXTURE2D_DESC {
    D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: f, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: lig.0 as u32, CPUAccessFlags: 0, MiscFlags: 0 }
}
const LEER_Y_PINTAR: D3D11_BIND_FLAG = D3D11_BIND_FLAG(D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0);

impl Obra {
    unsafe fn nueva(dev: &ID3D11Device) -> Option<Obra> {
        let b = sombras()?;
        let mut vs = None;
        dev.CreateVertexShader(&b[0], None, Some(&mut vs)).ok()?;
        let ps = |i: usize| { let mut p = None; dev.CreatePixelShader(&b[i], None, Some(&mut p)).ok()?; p };
        let (mut suave, mut datos, mut mezcla, mut raster, mut hondo) = (None, None, None, None, None);
        dev.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP, AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP, MaxLOD: f32::MAX, ComparisonFunc: D3D11_COMPARISON_NEVER, ..Default::default() }, Some(&mut suave)).ok()?;
        dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: size_of::<Datos>() as u32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(&mut datos)).ok()?;
        let mut bd = D3D11_BLEND_DESC::default();
        for t in &mut bd.RenderTarget { *t = D3D11_RENDER_TARGET_BLEND_DESC { BlendEnable: BOOL(0), SrcBlend: D3D11_BLEND_ONE, DestBlend: D3D11_BLEND_ZERO, BlendOp: D3D11_BLEND_OP_ADD, SrcBlendAlpha: D3D11_BLEND_ONE, DestBlendAlpha: D3D11_BLEND_ZERO, BlendOpAlpha: D3D11_BLEND_OP_ADD, RenderTargetWriteMask: 15 }; }
        dev.CreateBlendState(&bd, Some(&mut mezcla)).ok()?;
        dev.CreateRasterizerState(&D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: BOOL(1), ..Default::default() }, Some(&mut raster)).ok()?;
        let cara = D3D11_DEPTH_STENCILOP_DESC { StencilFailOp: D3D11_STENCIL_OP_KEEP, StencilDepthFailOp: D3D11_STENCIL_OP_KEEP, StencilPassOp: D3D11_STENCIL_OP_KEEP, StencilFunc: D3D11_COMPARISON_ALWAYS };
        dev.CreateDepthStencilState(&D3D11_DEPTH_STENCIL_DESC { DepthEnable: BOOL(0), DepthFunc: D3D11_COMPARISON_ALWAYS, FrontFace: cara, BackFace: cara, ..Default::default() }, Some(&mut hondo)).ok()?;
        let (mut c, mut cv, mut cl) = (None, None, None);
        let cd = imagen_desc(CARAS.0, CARAS.1, DXGI_FORMAT_R16G16B16A16_FLOAT, D3D11_BIND_RENDER_TARGET);
        dev.CreateTexture2D(&cd, None, Some(&mut c)).ok()?;
        dev.CreateRenderTargetView(c.as_ref()?, None, Some(&mut cv)).ok()?;
        dev.CreateTexture2D(&D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, BindFlags: 0, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..cd }, None, Some(&mut cl)).ok()?;
        Some(Obra { dev: dev.as_raw() as usize, vs: vs?, ps: [[ps(1)?, ps(2)?, ps(3)?], [ps(4)?, ps(5)?, ps(6)?]], suave: suave?, datos: datos?, mezcla: mezcla?, raster: raster?, hondo: hondo?, tam: None, caras: (c?, cv?, cl?), pedida: 0, angulo: 0.0, fe: 0.0 })
    }

    unsafe fn medidas(&mut self, dev: &ID3D11Device, d: &D3D11_TEXTURE2D_DESC) -> Option<()> {
        if self.tam.as_ref().is_some_and(|t| (t.w, t.h, t.f) == (d.Width, d.Height, d.Format)) { return Some(()); }
        self.tam = None;
        let (mut pantalla, mut vp) = (None, None);
        dev.CreateTexture2D(&imagen_desc(d.Width, d.Height, d.Format, D3D11_BIND_SHADER_RESOURCE), None, Some(&mut pantalla)).ok()?;
        dev.CreateShaderResourceView(pantalla.as_ref()?, None, Some(&mut vp)).ok()?;
        let media = || {
            let (mut t, mut r, mut s) = (None, None, None);
            dev.CreateTexture2D(&imagen_desc(d.Width.div_ceil(2), d.Height.div_ceil(2), DXGI_FORMAT_R16G16B16A16_FLOAT, LEER_Y_PINTAR), None, Some(&mut t)).ok()?;
            dev.CreateRenderTargetView(t.as_ref()?, None, Some(&mut r)).ok()?;
            dev.CreateShaderResourceView(t.as_ref()?, None, Some(&mut s)).ok()?;
            Some((r?, s?))
        };
        let ((r0, s0), (r1, s1)) = (media()?, media()?);
        self.tam = Some(Tam { w: d.Width, h: d.Height, f: d.Format, pantalla: pantalla?, vp: vp?, rtv: [r0, r1], srv: [s0, s1] });
        Some(())
    }

    /// Dónde está el piso: muchas caras que miran hacia arriba sin inclinarse a los lados.
    unsafe fn leer_caras(&mut self, ctx: &ID3D11DeviceContext) {
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        if self.pedida < 2 || ctx.Map(&self.caras.2, 0, D3D11_MAP_READ, D3D11_MAP_FLAG_DO_NOT_WAIT.0 as u32, Some(&mut m)).is_err() { return; }
        let mut v = vec![];
        for y in 0..CARAS.1 as usize { for x in 0..CARAS.0 as usize { v.push(*((m.pData as *const u8).add(y * m.RowPitch as usize + x * 8) as *const [u16; 4])); } }
        ctx.Unmap(&self.caras.2, 0);
        self.pedida = 0;
        let (a, seguro) = piso(v.iter().map(|p| [media(p[0]), media(p[1]), media(p[2])]));
        if seguro { self.angulo += (a - self.angulo) * if self.fe < 0.1 { 1.0 } else { 0.25 }; }
        self.fe += (seguro as u32 as f32 - self.fe) * 0.15;
    }
}

/// Un número de 16 bits de la gráfica.
fn media(h: u16) -> f32 {
    let (s, e, m) = (if h >> 15 == 1 { -1.0 } else { 1.0 }, (h >> 10 & 31) as i32, (h & 1023) as f32);
    s * match e { 0 => m / 1024.0 * 2f32.powi(-14), 31 => 0.0, _ => (1.0 + m / 1024.0) * 2f32.powi(e - 15) }
}

/// El ángulo que más se repite entre las caras que miran hacia arriba, y si son bastantes.
fn piso(v: impl Iterator<Item = [f32; 3]>) -> (f32, bool) {
    const CAJAS: usize = 48;
    let grados = |y: f32, z: f32| (-z).atan2(y);
    let (mut c, mut lista, mut n) = ([0u32; CAJAS], vec![], 0u32);
    for [x, y, z] in v {
        n += 1;
        if x.abs() > 0.06 || y < 0.5 { continue; }
        // De −60° a 60°, en cajas de 2,5°.
        let a = grados(y, z);
        let k = ((a.to_degrees() + 60.0) / 2.5) as usize;
        if k < CAJAS { c[k] += 1; lista.push(a); }
    }
    let k = (0..CAJAS - 1).max_by_key(|&k| c[k] + c[k + 1]).unwrap();
    let centro = ((k + 1) as f32 * 2.5 - 60.0).to_radians();
    let suyas: Vec<f32> = lista.into_iter().filter(|a| (a - centro).abs() < 3f32.to_radians()).collect();
    (suyas.iter().sum::<f32>() / suyas.len().max(1) as f32, suyas.len() as u32 * 25 > n)
}

/// Lo que el juego tenía puesto, para dejárselo igual.
struct Antes {
    rtv: [Option<ID3D11RenderTargetView>; 8], dsv: Option<ID3D11DepthStencilView>,
    vp: [D3D11_VIEWPORT; 16], nvp: u32, ti: [RECT; 16], nti: u32,
    raster: Option<ID3D11RasterizerState>, mezcla: Option<ID3D11BlendState>, factor: [f32; 4], mascara: u32, hondo: Option<ID3D11DepthStencilState>, refe: u32,
    vs: Option<ID3D11VertexShader>, hs: Option<ID3D11HullShader>, ds: Option<ID3D11DomainShader>, gs: Option<ID3D11GeometryShader>, ps: Option<ID3D11PixelShader>,
    srv: [Option<ID3D11ShaderResourceView>; 4], sam: [Option<ID3D11SamplerState>; 1], cb: [Option<ID3D11Buffer>; 1],
    capa: Option<ID3D11InputLayout>, topo: D3D_PRIMITIVE_TOPOLOGY, pred: Option<ID3D11Predicate>, pv: BOOL,
}
impl Antes {
    unsafe fn guardar(c: &ID3D11DeviceContext) -> Antes {
        let mut a = Antes { rtv: Default::default(), dsv: None, vp: Default::default(), nvp: 16, ti: Default::default(), nti: 16, raster: None, mezcla: None, factor: [0.0; 4], mascara: 0, hondo: None, refe: 0, vs: None, hs: None, ds: None, gs: None, ps: None, srv: Default::default(), sam: Default::default(), cb: Default::default(), capa: None, topo: D3D_PRIMITIVE_TOPOLOGY_UNDEFINED, pred: None, pv: BOOL(0) };
        c.OMGetRenderTargets(Some(&mut a.rtv), Some(&mut a.dsv));
        c.RSGetViewports(&mut a.nvp, Some(a.vp.as_mut_ptr()));
        c.RSGetScissorRects(&mut a.nti, Some(a.ti.as_mut_ptr()));
        a.raster = c.RSGetState().ok();
        c.OMGetBlendState(Some(&mut a.mezcla), Some(&mut a.factor), Some(&mut a.mascara));
        c.OMGetDepthStencilState(Some(&mut a.hondo), Some(&mut a.refe));
        c.VSGetShader(&mut a.vs, None, None); c.HSGetShader(&mut a.hs, None, None); c.DSGetShader(&mut a.ds, None, None); c.GSGetShader(&mut a.gs, None, None); c.PSGetShader(&mut a.ps, None, None);
        c.PSGetShaderResources(0, Some(&mut a.srv)); c.PSGetSamplers(0, Some(&mut a.sam)); c.PSGetConstantBuffers(0, Some(&mut a.cb));
        a.capa = c.IAGetInputLayout().ok();
        a.topo = c.IAGetPrimitiveTopology();
        c.GetPredication(Some(&mut a.pred), Some(&mut a.pv));
        a
    }
    unsafe fn reponer(self, c: &ID3D11DeviceContext) {
        c.PSSetShaderResources(0, Some(&self.srv)); c.PSSetSamplers(0, Some(&self.sam)); c.PSSetConstantBuffers(0, Some(&self.cb));
        c.OMSetRenderTargets(Some(&self.rtv), self.dsv.as_ref());
        c.RSSetViewports(Some(&self.vp[..self.nvp.min(16) as usize]));
        c.RSSetScissorRects(Some(&self.ti[..self.nti.min(16) as usize]));
        c.RSSetState(self.raster.as_ref());
        c.OMSetBlendState(self.mezcla.as_ref(), Some(&self.factor), self.mascara);
        c.OMSetDepthStencilState(self.hondo.as_ref(), self.refe);
        c.VSSetShader(self.vs.as_ref(), None); c.HSSetShader(self.hs.as_ref(), None); c.DSSetShader(self.ds.as_ref(), None); c.GSSetShader(self.gs.as_ref(), None); c.PSSetShader(self.ps.as_ref(), None);
        c.IASetInputLayout(self.capa.as_ref());
        c.IASetPrimitiveTopology(self.topo);
        c.SetPredication(self.pred.as_ref(), self.pv.as_bool());
    }
}

fn es_srgb(f: DXGI_FORMAT) -> bool { matches!(f, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB | DXGI_FORMAT_B8G8R8X8_UNORM_SRGB) }

/// Lanza los rayos y deja la luz puesta sobre la pantalla. Se llama con `Dentro` ya puesto.
unsafe fn poner_luz(ctx: &ID3D11DeviceContext, pantalla: &ID3D11Texture2D, tarde: bool) {
    let mut g = mesa();
    let Some(m) = g.as_mut() else { return };
    let Some(ip) = m.profs.iter().position(|p| p.t.as_raw() as usize == m.principal) else { return };
    let Ok(dev) = ctx.GetDevice() else { return };
    if m.obra.as_ref().is_none_or(|o| o.dev != dev.as_raw() as usize) { m.obra = None; m.obra = Obra::nueva(&dev); }
    let (Some(o), p) = (m.obra.as_mut(), &mut m.profs[ip]) else { return };
    if p.dibujos >= p.guardados && p.dibujos >= DIBUJOS_MIN && p.copiar(ctx).is_none() { return anotar("error=profundidad\n"); }
    if p.dibujos.max(p.guardados) < DIBUJOS_MIN { return; }
    let Some((_, prof)) = p.copia.clone() else { return };
    let (pd, al_reves) = (p.d, p.al_reves);
    let mut d = D3D11_TEXTURE2D_DESC::default();
    pantalla.GetDesc(&mut d);
    // Con varias muestras no se puede leer directa; y en HDR los colores van de otra forma.
    if d.SampleDesc.Count != 1 || matches!(d.Format, DXGI_FORMAT_R16G16B16A16_FLOAT) { return anotar("error=pantalla\n"); }
    if o.medidas(&dev, &d).is_none() { return anotar("error=memoria\n"); }
    let mut salida = None;
    if dev.CreateRenderTargetView(pantalla, None, Some(&mut salida)).is_err() { return anotar("error=pantalla\n"); }
    o.leer_caras(ctx);
    let Some(t) = o.tam.as_ref() else { return };
    let antes = Antes::guardar(ctx);
    ctx.OMSetRenderTargets(None, None);
    ctx.CopyResource(&t.pantalla, pantalla);

    let n = nivel().clamp(1, 3) as usize - 1;
    let (rayos, pasos) = [(4.0, 6.0), (6.0, 8.0), (10.0, 10.0)][n];
    let (sombra, luz, reflejo) = [(0.55, 0.45, 0.35), (0.8, 0.7, 0.55), (0.95, 0.85, 0.7)][n];
    let fe = ((o.fe - 0.3) * 2.0).clamp(0.0, 1.0);
    let alto = 0.5625f32;
    let u = Datos {
        tam: [d.Width.div_ceil(2) as f32, d.Height.div_ceil(2) as f32, d.Width as f32, d.Height as f32],
        prof: [pd.Width as f32, pd.Height as f32, formatos(pd.Format).map_or(0.0, |f| f.2), al_reves as u32 as f32],
        cuanto: [sombra, luz, reflejo * fe, rayos],
        arriba: [0.0, o.angulo.cos(), -o.angulo.sin(), es_srgb(d.Format) as u32 as f32],
        vista: [alto * d.Width as f32 / d.Height as f32, alto, pasos, 0.0],
    };
    ctx.UpdateSubresource(&o.datos, 0, None, &u as *const _ as *const c_void, 0, 0);
    ctx.SetPredication(None, false);
    ctx.IASetInputLayout(None);
    ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
    ctx.VSSetShader(&o.vs, None); ctx.HSSetShader(None, None); ctx.DSSetShader(None, None); ctx.GSSetShader(None, None);
    ctx.RSSetState(&o.raster);
    ctx.OMSetBlendState(&o.mezcla, None, u32::MAX);
    ctx.OMSetDepthStencilState(&o.hondo, 0);
    ctx.PSSetSamplers(0, Some(&[Some(o.suave.clone())]));
    ctx.PSSetConstantBuffers(0, Some(&[Some(o.datos.clone())]));
    let ps = &o.ps[(pd.SampleDesc.Count > 1) as usize];
    let pasada = |ps: &ID3D11PixelShader, a: &[Option<ID3D11RenderTargetView>], w: u32, h: u32, v: [Option<ID3D11ShaderResourceView>; 4]| {
        ctx.PSSetShaderResources(0, Some(&[None, None, None, None]));
        ctx.OMSetRenderTargets(Some(a), None);
        ctx.PSSetShaderResources(0, Some(&v));
        ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0.0, TopLeftY: 0.0, Width: w as f32, Height: h as f32, MinDepth: 0.0, MaxDepth: 1.0 }]));
        ctx.PSSetShader(ps, None);
        ctx.Draw(3, 0);
    };
    let (col, prof) = (Some(t.vp.clone()), Some(prof));
    pasada(&ps[0], &[Some(t.rtv[0].clone()), Some(t.rtv[1].clone())], d.Width.div_ceil(2), d.Height.div_ceil(2), [col.clone(), prof.clone(), None, None]);
    pasada(&ps[1], &[salida], d.Width, d.Height, [col, prof.clone(), Some(t.srv[0].clone()), Some(t.srv[1].clone())]);
    // Cada pocos cuadros se mira dónde está el piso.
    if o.pedida == 0 && m.cuadro % 4 == 0 {
        pasada(&ps[2], &[Some(o.caras.1.clone())], CARAS.0, CARAS.1, [None, prof, None, None]);
        ctx.CopyResource(&o.caras.2, &o.caras.0);
        o.pedida = 1;
    } else if o.pedida > 0 { o.pedida += 1; }
    ctx.OMSetRenderTargets(None, None);
    antes.reponer(ctx);
    PUESTA.store(true, Relaxed);
    if tarde { m.tarde += 1; }
}

/// Pone los desvíos la primera vez que el juego crea un dispositivo.
pub unsafe fn poner(dev: Obj) {
    if nivel() == 0 { return; }
    seguro(|| {
        let Some(dev) = ID3D11Device::from_raw_borrowed(&dev) else { return };
        if dev.GetFeatureLevel().0 < 0xa100 { return anotar("error=gráfica sin DirectX 11\n"); }
        sombras();
        let directo = dev.GetImmediateContext().ok();
        let mut diferido = None;
        let _ = dev.CreateDeferredContext(0, Some(&mut diferido));
        let mut bien = true;
        for (i, c) in [directo, diferido].into_iter().enumerate() {
            let Some(c) = c else { continue };
            let t = c.vtable();
            bien &= blancos::enganchar(t.OMSetRenderTargets as usize, i);
            bien &= blancos_uav::enganchar(t.OMSetRenderTargetsAndUnorderedAccessViews as usize, i);
            bien &= limpiar::enganchar(t.ClearDepthStencilView as usize, i);
            bien &= dibujo::enganchar(t.Draw as usize, i);
            bien &= dibujo_i::enganchar(t.DrawIndexed as usize, i);
            bien &= dibujo_v::enganchar(t.DrawInstanced as usize, i);
            bien &= dibujo_iv::enganchar(t.DrawIndexedInstanced as usize, i);
            bien &= dibujo_vg::enganchar(t.DrawInstancedIndirect as usize, i);
            bien &= dibujo_ivg::enganchar(t.DrawIndexedInstancedIndirect as usize, i);
        }
        if let Ok(f) = dev.cast::<IDXGIDevice>().and_then(|d| d.GetAdapter()).and_then(|a| a.GetParent::<IDXGIFactory>()) {
            desviar(f.vtable().CreateSwapChain as usize, cadena as FnCadena as Obj, 2);
            if let Ok(f) = f.cast::<IDXGIFactory2>() { desviar(f.vtable().CreateSwapChainForHwnd as usize, cadena_hwnd as FnCadenaHwnd as Obj, 3); }
        }
        anotar(if bien { "rayos=0\n" } else { "error=desvíos\n" });
    });
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn encuentra_el_piso_y_no_lo_confunde_con_la_pared() {
        // Cámara que mira 20° hacia abajo: piso, pared del frente y pared de lado.
        let a = 20f32.to_radians();
        let v = (0..300).map(|i| match i % 3 { 0 => [0.0, a.cos(), -a.sin()], 1 => [0.01, -a.sin(), -a.cos()], _ => [1.0, 0.0, 0.0] });
        let (r, si) = piso(v);
        assert!(si && (r - a).abs() < 0.02, "{r}");
        assert!(!piso((0..300).map(|_| [0.0, 0.0, -1.0])).1);
        assert_eq!((media(0x3c00), media(0xc000), media(0)), (1.0, -2.0, 0.0));
    }
}
