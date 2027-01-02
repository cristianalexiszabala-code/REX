//! Lo mismo que rex-gancho/src/luz.rs, para DirectX 9. Aquí el juego no deja leer la profundidad: se le
//! da una que sí (INTZ) cuando la pide, del mismo tamaño y uso. Con antialias no existe y no se puede.
use crate::gancho::{aparte, ADENTRO};
use crate::taller;
use std::cell::Cell;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::{Mutex, MutexGuard, OnceLock};
use windows::core::{s, w, Interface, HRESULT, PCSTR};
use windows::Win32::Graphics::Direct3D9::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

pub use crate::piso::nivel;
use crate::piso::{anotar, media, piso};

type P = *mut c_void;
const INTZ: D3DFORMAT = D3DFORMAT(u32::from_le_bytes(*b"INTZ"));
const DIBUJOS_MIN: u32 = 3;
const CARAS: (u32, u32) = (64, 36);
const FLOTANTE: D3DFORMAT = D3DFMT_A16B16G16R16F;

struct Obra {
    vs: IDirect3DVertexShader9,
    ps: [IDirect3DPixelShader9; 4],
    capa: IDirect3DVertexDeclaration9,
    estado: IDirect3DStateBlock9,
    caras: (IDirect3DSurface9, IDirect3DSurface9),
    pedida: u32,
    angulo: f32,
    fe: f32,
    tam: Option<Tam>,
}
struct Tam { d: (u32, u32, D3DFORMAT), pantalla: (IDirect3DTexture9, IDirect3DSurface9), rayos: [(IDirect3DTexture9, IDirect3DSurface9); 2], copia: Option<(u32, u32, IDirect3DTexture9, IDirect3DSurface9)> }

/// Una profundidad nuestra. `s` es la superficie que tiene el juego; `t` la mantiene viva.
struct Prof { s: usize, t: IDirect3DTexture9, w: u32, h: u32, dibujos: u32, guardados: u32, total: u32, al_reves: bool }

#[derive(Default)]
struct Mesa { dev: usize, pantalla: usize, w: u32, h: u32, blanco: usize, prof: usize, profs: Vec<Prof>, principal: usize, obra: Option<Obra>, puesta: bool, en_pantalla: [u32; 2], hondos: [u32; 2], cuadro: u32, hechos: u32, tarde: u32, antialias: bool, refs: u32, propia: Option<IDirect3DSurface9> }
// DirectX 9 se usa desde un solo hilo; esto solo lo guarda.
unsafe impl Send for Mesa {}
static MESA: Mutex<Option<Mesa>> = Mutex::new(None);
static HAY: AtomicBool = AtomicBool::new(false);
fn mesa() -> MutexGuard<'static, Option<Mesa>> { MESA.lock().unwrap_or_else(|p| p.into_inner()) }
thread_local!(static SOLTANDO: Cell<bool> = const { Cell::new(false) });

impl Prof {
    /// ¿Ya solo la tenemos nosotros? (la superficie y la textura cuentan juntas)
    unsafe fn sola(&self) -> bool { let c = self.t.clone().into_raw(); (self.t.vtable().base__.base__.base__.Release)(c) == 1 }
}

/// Cuántos dueños tiene el dispositivo.
unsafe fn duenos(d: &IDirect3DDevice9) -> u32 { let c = d.clone().into_raw(); let r = (Interface::vtable(d).base__.Release)(c); r }

/// Lo llama `al_soltar` con los dueños que quedan: si son solo cosas nuestras, se van, y el dispositivo con ellas.
pub unsafe fn quedan(d: P, n: u32) -> u32 {
    if n == 0 || SOLTANDO.get() || !HAY.load(Acquire) { return n; }
    let mia = { let Ok(g) = MESA.try_lock() else { return n }; g.as_ref().is_some_and(|m| m.dev == d as usize && n <= m.refs + m.profs.iter().filter(|p| p.sola()).count() as u32) };
    if !mia { return n; }
    SOLTANDO.set(true);
    let m = mesa().take();
    HAY.store(false, Release);
    drop(m);
    SOLTANDO.set(false);
    0
}
/// Antes de Reset: nada nuestro puede quedar vivo en la gráfica.
pub unsafe fn soltar() {
    if nivel() == 0 { return; }
    SOLTANDO.set(true);
    let m = mesa().as_mut().map(|m| { m.refs = 0; (m.obra.take(), std::mem::take(&mut m.profs), m.propia.take()) });
    drop(m);
    SOLTANDO.set(false);
}

fn forma(m: &Mesa, w: u32, h: u32) -> bool { m.w > 0 && w * 5 >= m.w * 2 && w <= m.w * 2 + 8 && ((w * m.h) as f32 / (h * m.w).max(1) as f32 - 1.0).abs() < 0.06 }

unsafe fn hay_intz(d: &IDirect3DDevice9) -> bool {
    let (Ok(f), mut p, mut modo) = (d.GetDirect3D(), D3DDEVICE_CREATION_PARAMETERS::default(), D3DDISPLAYMODE::default()) else { return false };
    d.GetCreationParameters(&mut p).is_ok() && f.GetAdapterDisplayMode(p.AdapterOrdinal, &mut modo).is_ok()
        && f.CheckDeviceFormat(p.AdapterOrdinal, p.DeviceType, modo.Format, D3DUSAGE_DEPTHSTENCIL as u32, D3DRTYPE_TEXTURE, INTZ).is_ok()
}

/// Una profundidad que se puede leer, del mismo tamaño.
unsafe fn nueva(d: &IDirect3DDevice9, w: u32, h: u32) -> Option<IDirect3DSurface9> {
    let mut t = None;
    d.CreateTexture(w, h, 1, D3DUSAGE_DEPTHSTENCIL as u32, INTZ, D3DPOOL_DEFAULT, &mut t, std::ptr::null_mut()).ok()?;
    t?.GetSurfaceLevel(0).ok()
}

/// El juego estrena el dispositivo o lo acaba de reiniciar.
pub unsafe fn estrenar(d: &IDirect3DDevice9) {
    let Ok(b) = d.GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO) else { return };
    let mut bd = D3DSURFACE_DESC::default();
    if b.GetDesc(&mut bd).is_err() { return; }
    let mut g = mesa();
    let m = g.insert(Mesa { dev: d.as_raw() as usize, pantalla: b.as_raw() as usize, w: bd.Width, h: bd.Height, ..Default::default() });
    HAY.store(true, Release);
    m.blanco = d.GetRenderTarget(0).map_or(0, |s| s.as_raw() as usize);
    if !hay_intz(d) { return anotar("error=profundidad\n"); }
    // La que DirectX creó solo, junto con la ventana.
    if let Ok(z) = d.GetDepthStencilSurface() {
        let mut zd = D3DSURFACE_DESC::default();
        if z.GetDesc(&mut zd).is_err() { return; }
        if zd.MultiSampleType != D3DMULTISAMPLE_NONE { m.antialias = true; return; }
        drop(z);
        let antes = duenos(d);
        if let Some(n) = nueva(d, zd.Width, zd.Height) { if d.SetDepthStencilSurface(&n).is_ok() { m.prof = n.as_raw() as usize; m.propia = Some(n); } }
        m.refs += duenos(d).saturating_sub(antes);
    }
}

/// El juego pide una profundidad: si puede ser la de la escena, se le da una legible.
pub unsafe fn hondo(d: P, w: u32, h: u32, f: D3DFORMAT, ms: i32, sale: *mut P) -> Option<HRESULT> {
    let d = IDirect3DDevice9::from_raw_borrowed(&d)?;
    {
        let mut g = mesa();
        let m = g.as_mut()?;
        if !forma(m, w, h) || sale.is_null() { return None; }
        if ms != 0 { m.antialias = true; return None; }
    }
    if !matches!(f, D3DFMT_D24S8 | D3DFMT_D24X8 | D3DFMT_D16 | D3DFMT_D32 | D3DFMT_D24X4S4) || !hay_intz(d) { return None; }
    *sale = nueva(d, w, h)?.into_raw();
    Some(HRESULT(0))
}

pub unsafe fn blanco(i: u32, s: P) { if i == 0 { if let Some(m) = mesa().as_mut() { m.blanco = s as usize; } } }
pub unsafe fn prof(s: P) { if let Some(m) = mesa().as_mut() { m.prof = s as usize; } }

impl Mesa {
    /// La profundidad puesta ahora, si es de las nuestras.
    unsafe fn aqui(&mut self) -> Option<&mut Prof> {
        let k = self.prof;
        if k == 0 { return None; }
        if let Some(i) = self.profs.iter().position(|p| p.s == k) { return Some(&mut self.profs[i]); }
        let s = k as P;
        let s = IDirect3DSurface9::from_raw_borrowed(&s)?;
        let mut d = D3DSURFACE_DESC::default();
        s.GetDesc(&mut d).ok()?;
        if d.Format != INTZ || !forma(self, d.Width, d.Height) { return None; }
        let mut t: Option<IDirect3DTexture9> = None;
        s.GetContainer(&IDirect3DTexture9::IID, &mut t as *mut _ as *mut P).ok()?;
        self.profs.push(Prof { s: k, t: t?, w: d.Width, h: d.Height, dibujos: 0, guardados: 0, total: 0, al_reves: false });
        self.profs.last_mut()
    }
}

/// Antes de cada dibujo del juego.
pub unsafe fn dibuja(d: P) {
    if ADENTRO.get() { return; }
    let mut g = mesa();
    let Some(m) = g.as_mut() else { return };
    let (en, principal) = (m.blanco == m.pantalla, m.principal);
    let suya = m.profs.iter().find(|p| p.s == principal).map_or(0, |p| p.total);
    let hay_prof = m.aqui().map(|p| { p.dibujos += 1; p.total += 1; }).is_some();
    let Some(d) = IDirect3DDevice9::from_raw_borrowed(&d) else { return };
    let (mut z, mut f) = (0, 0);
    let _ = d.GetRenderState(D3DRS_ZENABLE, &mut z);
    let _ = d.GetRenderState(D3DRS_ZFUNC, &mut f);
    let hondo = hay_prof && z != 0 && f != D3DCMP_ALWAYS.0 as u32;
    if hondo && m.prof == principal { m.hondos[0] += 1; }
    if !en || m.puesta || suya < DIBUJOS_MIN { return; }
    if hondo { m.en_pantalla[0] += 1; return; }
    // El cielo también es plano, y va al principio: se espera a tener casi toda la escena del cuadro anterior.
    if m.hondos[0] * 10 < m.hondos[1] * 6 { return; }
    // El primer dibujo plano suele ser la escena misma, que el juego trae de otra imagen.
    if m.en_pantalla[0] < DIBUJOS_MIN { m.en_pantalla[1] += 1; if m.en_pantalla[1] == 1 { return; } }
    aparte(|| poner_luz(m, d, false));
}

/// El juego borra la profundidad (el arma en la mano, otra cámara): antes se guarda.
pub unsafe fn limpia(d: P, que: u32, z: f32) {
    if que & D3DCLEAR_ZBUFFER as u32 == 0 || ADENTRO.get() { return; }
    let mut g = mesa();
    let Some(m) = g.as_mut() else { return };
    let (principal, puesta) = (m.principal, m.puesta);
    let Some(p) = m.aqui() else { return };
    let guardar = p.s == principal && !puesta && p.dibujos > p.guardados && p.dibujos >= DIBUJOS_MIN;
    if guardar {
        if let Some(d) = IDirect3DDevice9::from_raw_borrowed(&d) { if aparte(|| guardar_prof(m, d)).flatten().is_some() { if let Some(p) = m.aqui() { p.guardados = p.dibujos; } } }
    }
    if let Some(p) = m.aqui() { p.dibujos = 0; p.al_reves = z < 0.5; }
}

/// Se va a enseñar el cuadro.
pub unsafe fn ensena(d: P) {
    if ADENTRO.get() { return; }
    let mut g = mesa();
    let Some(m) = g.as_mut() else { return };
    let Some(d) = IDirect3DDevice9::from_raw_borrowed(&d) else { return };
    if !m.puesta && d.BeginScene().is_ok() { aparte(|| poner_luz(m, d, true)); let _ = d.EndScene(); }
    // Las que el juego ya soltó y no usa se van.
    let puesta = m.prof;
    m.profs.retain(|p| p.total > 0 || p.s == puesta || !p.sola());
    m.principal = m.profs.iter().filter(|p| p.total >= DIBUJOS_MIN).max_by_key(|p| p.total).map_or(0, |p| p.s);
    for p in &mut m.profs { (p.dibujos, p.guardados, p.total) = (0, 0, 0); }
    m.cuadro += 1;
    if m.puesta { m.hechos += 1; }
    if m.cuadro % 30 == 0 {
        anotar(&if m.hechos > 0 { format!("rayos=1\nencima={}\npiso={}\n", (m.tarde * 2 > m.hechos) as u32, m.obra.as_ref().is_some_and(|o| o.fe > 0.5) as u32) } else { format!("rayos=0\nantialias={}\nprofundidades={}\n", m.antialias as u32, m.profs.len()) });
        (m.hechos, m.tarde) = (0, 0);
    }
    (m.puesta, m.en_pantalla, m.hondos) = (false, [0, 0], [0, m.hondos[0]]);
}

// ───────── los sombreadores ─────────
const HLSL: &str = include_str!("../../rex-gancho/src/luz.hlsl");
fn sombras() -> Option<&'static Vec<Vec<u8>>> {
    static S: OnceLock<Option<Vec<Vec<u8>>>> = OnceLock::new();
    static PEDIDAS: AtomicBool = AtomicBool::new(false);
    if !PEDIDAS.swap(true, AcqRel) {
        std::thread::spawn(|| unsafe {
            type Blob = Option<windows::Win32::Graphics::Direct3D::ID3DBlob>;
            type FnCompilar = unsafe extern "system" fn(*const c_void, usize, PCSTR, *const [PCSTR; 2], P, PCSTR, PCSTR, u32, u32, *mut Blob, *mut Blob) -> HRESULT;
            let f: Option<FnCompilar> = LoadLibraryW(w!("d3dcompiler_47.dll")).ok().and_then(|m| GetProcAddress(m, s!("D3DCompile"))).map(|f| std::mem::transmute(f));
            let (nr, np) = [(s!("4"), s!("6")), (s!("6"), s!("8")), (s!("10"), s!("10")), (s!("10"), s!("10"))][nivel().clamp(1, 4) as usize - 1];
            let m = [[s!("NUEVE"), s!("1")], [s!("NR"), nr], [s!("NP"), np], [PCSTR::null(), PCSTR::null()]];
            let hacer = |entrada: PCSTR, clase: PCSTR| {
                let (mut b, mut e) = (None, None);
                let r = f?(HLSL.as_ptr() as *const c_void, HLSL.len(), PCSTR::null(), m.as_ptr(), std::ptr::null_mut(), entrada, clase, 0, 0, &mut b, &mut e);
                let datos = |b: windows::Win32::Graphics::Direct3D::ID3DBlob| std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec();
                if r.is_err() { taller::traza(&e.map(|e| String::from_utf8_lossy(&datos(e)).into_owned()).unwrap_or_default()); return None; }
                b.map(datos)
            };
            let v: Option<Vec<_>> = std::iter::once(hacer(s!("vs"), s!("vs_3_0"))).chain([s!("rayos"), s!("junta"), s!("caras"), s!("copia")].map(|n| hacer(n, s!("ps_3_0")))).collect();
            if v.is_none() { anotar("error=sombras\n"); }
            let _ = S.set(v);
        });
    }
    S.get()?.as_ref()
}

unsafe fn lienzo(d: &IDirect3DDevice9, w: u32, h: u32, f: D3DFORMAT) -> Option<(IDirect3DTexture9, IDirect3DSurface9)> {
    let mut t = None;
    d.CreateTexture(w, h, 1, D3DUSAGE_RENDERTARGET as u32, f, D3DPOOL_DEFAULT, &mut t, std::ptr::null_mut()).ok()?;
    let t = t?;
    let s = t.GetSurfaceLevel(0).ok()?;
    Some((t, s))
}

impl Obra {
    unsafe fn nueva(d: &IDirect3DDevice9) -> Option<Obra> {
        let b = sombras()?;
        let ps = |i: usize| d.CreatePixelShader(b[i].as_ptr() as *const u32).ok();
        let e = [
            D3DVERTEXELEMENT9 { Stream: 0, Offset: 0, Type: D3DDECLTYPE_FLOAT4.0 as u8, Method: 0, Usage: D3DDECLUSAGE_POSITION.0 as u8, UsageIndex: 0 },
            D3DVERTEXELEMENT9 { Stream: 0xff, Offset: 0, Type: D3DDECLTYPE_UNUSED.0 as u8, Method: 0, Usage: 0, UsageIndex: 0 },
        ];
        let (_, cs) = lienzo(d, CARAS.0, CARAS.1, FLOTANTE)?;
        let mut cl = None;
        d.CreateOffscreenPlainSurface(CARAS.0, CARAS.1, FLOTANTE, D3DPOOL_SYSTEMMEM, &mut cl, std::ptr::null_mut()).ok()?;
        Some(Obra { vs: d.CreateVertexShader(b[0].as_ptr() as *const u32).ok()?, ps: [ps(1)?, ps(2)?, ps(3)?, ps(4)?], capa: d.CreateVertexDeclaration(e.as_ptr()).ok()?, estado: d.CreateStateBlock(D3DSBT_ALL).ok()?, caras: (cs, cl?), pedida: 0, angulo: 0.0, fe: 0.0, tam: None })
    }
    unsafe fn leer_caras(&mut self) {
        let mut r = D3DLOCKED_RECT::default();
        // D3DLOCK_READONLY
        if self.caras.1.LockRect(&mut r, std::ptr::null(), 0x10).is_err() { return; }
        let v: Vec<[u16; 4]> = (0..CARAS.1 as usize).flat_map(|y| (0..CARAS.0 as usize).map(move |x| (x, y))).map(|(x, y)| *((r.pBits as *const u8).add(y * r.Pitch as usize + x * 8) as *const [u16; 4])).collect();
        let _ = self.caras.1.UnlockRect();
        let (a, seguro) = piso(v.iter().map(|p| [media(p[0]), media(p[1]), media(p[2])]));
        if seguro { self.angulo += (a - self.angulo) * if self.fe < 0.1 { 1.0 } else { 0.25 }; }
        self.fe += (seguro as u32 as f32 - self.fe) * 0.15;
    }
}

/// Prepara lo nuestro y cuenta cuánto retiene al dispositivo.
unsafe fn obra<'a>(m: &'a mut Mesa, d: &IDirect3DDevice9) -> Option<&'a mut Obra> {
    let quiero = (m.w, m.h);
    if m.obra.as_ref().is_some_and(|o| o.tam.as_ref().is_some_and(|t| (t.d.0, t.d.1) == quiero)) { return m.obra.as_mut(); }
    let antes = duenos(d);
    if m.obra.is_none() { m.obra = Obra::nueva(d); }
    if let Some(o) = m.obra.as_mut() {
        let (w, h) = quiero;
        let s = d.GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO).ok()?;
        let mut sd = D3DSURFACE_DESC::default();
        s.GetDesc(&mut sd).ok()?;
        o.tam = (|| Some(Tam { d: (w, h, sd.Format), pantalla: lienzo(d, w, h, sd.Format)?, rayos: [lienzo(d, w.div_ceil(2), h.div_ceil(2), FLOTANTE)?, lienzo(d, w.div_ceil(2), h.div_ceil(2), FLOTANTE)?], copia: None }))();
        if o.tam.is_none() { anotar("error=memoria\n"); }
    }
    m.refs += duenos(d).saturating_sub(antes);
    m.obra.as_mut().filter(|o| o.tam.is_some())
}

/// Lo que el juego tenía puesto. El bloque de estado guarda casi todo; los destinos van aparte.
struct Antes { rt: [Option<IDirect3DSurface9>; 4], z: Option<IDirect3DSurface9>, estado: IDirect3DStateBlock9 }
impl Antes {
    unsafe fn guardar(d: &IDirect3DDevice9, o: &Obra) -> Option<Antes> {
        o.estado.Capture().ok()?;
        let a = Antes { rt: std::array::from_fn(|i| d.GetRenderTarget(i as u32).ok()), z: d.GetDepthStencilSurface().ok(), estado: o.estado.clone() };
        let _ = d.SetDepthStencilSurface(None);
        for i in 1..4 { let _ = d.SetRenderTarget(i, None); }
        for (e, v) in [(D3DRS_ZENABLE, 0), (D3DRS_ZWRITEENABLE, 0), (D3DRS_ALPHABLENDENABLE, 0), (D3DRS_ALPHATESTENABLE, 0), (D3DRS_STENCILENABLE, 0), (D3DRS_SCISSORTESTENABLE, 0), (D3DRS_CULLMODE, D3DCULL_NONE.0 as u32), (D3DRS_FILLMODE, D3DFILL_SOLID.0 as u32), (D3DRS_COLORWRITEENABLE, 15), (D3DRS_COLORWRITEENABLE1, 15), (D3DRS_SRGBWRITEENABLE, 0), (D3DRS_CLIPPLANEENABLE, 0), (D3DRS_FOGENABLE, 0)] { let _ = d.SetRenderState(e, v); }
        for s in 0..4 {
            let f = if s == 1 { D3DTEXF_POINT } else { D3DTEXF_LINEAR }.0 as u32;
            for (e, v) in [(D3DSAMP_ADDRESSU, D3DTADDRESS_CLAMP.0 as u32), (D3DSAMP_ADDRESSV, D3DTADDRESS_CLAMP.0 as u32), (D3DSAMP_MINFILTER, f), (D3DSAMP_MAGFILTER, f), (D3DSAMP_MIPFILTER, 0), (D3DSAMP_SRGBTEXTURE, 0), (D3DSAMP_MAXMIPLEVEL, 0), (D3DSAMP_MIPMAPLODBIAS, 0)] { let _ = d.SetSamplerState(s, e, v); }
        }
        let _ = (d.SetVertexDeclaration(&o.capa), d.SetVertexShader(&o.vs), d.SetStreamSourceFreq(0, 1));
        Some(a)
    }
    unsafe fn reponer(self, d: &IDirect3DDevice9) {
        for i in 0..4 { let _ = d.SetTexture(i, None); }
        for (i, s) in self.rt.iter().enumerate() { if i == 0 || s.is_some() { let _ = d.SetRenderTarget(i as u32, s.as_ref()); } }
        let _ = d.SetDepthStencilSurface(self.z.as_ref());
        let _ = self.estado.Apply();
    }
}

unsafe fn pasada(d: &IDirect3DDevice9, ps: &IDirect3DPixelShader9, a: &[&IDirect3DSurface9], w: u32, h: u32, t: [Option<&IDirect3DTexture9>; 4]) {
    for i in 0..4 { let _ = d.SetTexture(i, None); }
    for (i, s) in a.iter().enumerate() { let _ = d.SetRenderTarget(i as u32, *s); }
    for (i, t) in t.iter().enumerate() { if let Some(t) = t { let _ = d.SetTexture(i as u32, *t); } }
    let _ = (d.SetViewport(&D3DVIEWPORT9 { X: 0, Y: 0, Width: w, Height: h, MinZ: 0.0, MaxZ: 1.0 }), d.SetPixelShader(ps), d.SetVertexShaderConstantF(0, [-1.0 / w as f32, 1.0 / h as f32, 0.0, 0.0].as_ptr(), 1));
    let v: [[f32; 4]; 3] = [[-1.0, 1.0, 0.0, 0.0], [3.0, 1.0, 2.0, 0.0], [-1.0, -3.0, 0.0, 2.0]];
    let _ = d.DrawPrimitiveUP(D3DPT_TRIANGLELIST, 1, v.as_ptr() as *const c_void, 16);
    for i in 1..a.len() { let _ = d.SetRenderTarget(i as u32, None); }
}

unsafe fn guardar_prof(m: &mut Mesa, d: &IDirect3DDevice9) -> Option<()> {
    let k = m.prof;
    let (t, w, h) = m.profs.iter().find(|p| p.s == k).map(|p| (p.t.clone(), p.w, p.h))?;
    obra(m, d)?;
    if m.obra.as_ref()?.tam.as_ref()?.copia.as_ref().is_none_or(|c| (c.0, c.1) != (w, h)) {
        let antes = duenos(d);
        let (ct, cs) = lienzo(d, w, h, D3DFMT_R32F)?;
        m.obra.as_mut()?.tam.as_mut()?.copia = Some((w, h, ct, cs));
        m.refs += duenos(d).saturating_sub(antes);
    }
    let o = m.obra.as_ref()?;
    let a = Antes::guardar(d, o)?;
    pasada(d, &o.ps[3], &[&o.tam.as_ref()?.copia.as_ref()?.3], w, h, [None, Some(&t), None, None]);
    a.reponer(d);
    Some(())
}

unsafe fn poner_luz(m: &mut Mesa, d: &IDirect3DDevice9, tarde: bool) {
    let k = m.principal;
    let Some((pt, pw, ph, viva, al_reves)) = m.profs.iter().find(|p| p.s == k && p.dibujos.max(p.guardados) >= DIBUJOS_MIN).map(|p| (p.t.clone(), p.w, p.h, p.dibujos >= p.guardados, p.al_reves)) else { return };
    let Ok(s) = d.GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO) else { return };
    let (w, h, cuadro) = (m.w, m.h, m.cuadro);
    let Some(o) = obra(m, d) else { return };
    if o.pedida == 1 && cuadro % 4 == 2 { o.leer_caras(); o.pedida = 0; }
    let Some(t) = o.tam.as_ref() else { return };
    let prof = if viva { &pt } else if let Some(c) = &t.copia { &c.2 } else { return };
    if d.StretchRect(&s, std::ptr::null(), &t.pantalla.1, std::ptr::null(), D3DTEXF_NONE).is_err() { return anotar("error=pantalla\n"); }
    let Some(a) = Antes::guardar(d, o) else { return };
    let n = nivel().clamp(1, 4) as usize - 1;
    let (rayos, pasos) = [(4.0, 6.0), (6.0, 8.0), (10.0, 10.0), (10.0, 10.0)][n];
    let (sombra, luz, reflejo) = [(0.55, 0.45, 0.35), (0.8, 0.7, 0.55), (0.95, 0.85, 0.7), (0.95, 0.9, 0.7)][n];
    let fe = ((o.fe - 0.3) * 2.0).clamp(0.0, 1.0);
    let (mw, mh, alto) = (w.div_ceil(2), h.div_ceil(2), 0.5625f32);
    let u: [[f32; 4]; 5] = [
        [mw as f32, mh as f32, w as f32, h as f32],
        [pw as f32, ph as f32, 1.0 / 16777216.0, al_reves as u32 as f32],
        [sombra, luz, reflejo * fe, rayos],
        [0.0, o.angulo.cos(), -o.angulo.sin(), 0.0],
        [alto * w as f32 / h as f32, alto, pasos, if n == 3 { fe } else { 0.0 }],
    ];
    let _ = d.SetPixelShaderConstantF(0, u.as_ptr() as *const f32, 5);
    pasada(d, &o.ps[0], &[&t.rayos[0].1, &t.rayos[1].1], mw, mh, [Some(&t.pantalla.0), Some(prof), None, None]);
    pasada(d, &o.ps[1], &[&s], w, h, [Some(&t.pantalla.0), Some(prof), Some(&t.rayos[0].0), Some(&t.rayos[1].0)]);
    // Cada pocos cuadros se mira dónde está el piso; se lee dos cuadros después para no esperar a la gráfica.
    if cuadro % 4 == 0 {
        pasada(d, &o.ps[2], &[&o.caras.0], CARAS.0, CARAS.1, [None, Some(prof), None, None]);
        if d.GetRenderTargetData(&o.caras.0, &o.caras.1).is_ok() { o.pedida = 1; }
    }
    a.reponer(d);
    m.puesta = true;
    if tarde { m.tarde += 1; }
}

/// Lo que hay que desviar lo pone gancho.rs, que ya sabe cómo; aquí solo se empieza a traducir los sombreadores.
pub fn preparar() { sombras(); }
