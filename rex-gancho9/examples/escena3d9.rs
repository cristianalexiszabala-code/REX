//! El mismo cuarto de rex-gancho/examples/escena3d.rs con DirectX 9, para probar los rayos (src/luz.rs).
//! Uso: escena3d9.exe salida.ppm [segundos] [modo]. modos: directo, copia, reves, arma, plano, sinmarcas, propia (crea su
//! profundidad en vez de pedirla con la ventana), reinicio (Reset a mitad), ex, muestras (antialias: ahí no se puede). CAZU
#![cfg(windows)]
use std::ffi::c_void;
use windows::core::{w, Interface};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D9::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[repr(C)]
#[derive(Clone, Copy)]
struct V { p: [f32; 3], c: u32, u: [f32; 2] }
#[repr(C)]
struct M { p: [f32; 4], c: u32, u: [f32; 2] }
const FVF: u32 = 0x002 | 0x040 | 0x100;
const FVF_M: u32 = 0x004 | 0x040 | 0x100;

fn color(c: [f32; 3], n: [f32; 3]) -> u32 { let k = 0.75 + 0.125 * n[1]; c.iter().fold(0xff, |a, x| a << 8 | (x * k * 255.0).min(255.0) as u32) }
fn cuadro(v: &mut Vec<V>, p: [[f32; 3]; 4], n: [f32; 3], c: [f32; 3]) {
    let u = |q: [f32; 3]| if n[1].abs() > 0.5 { [q[0] * 0.6, q[2] * 0.6] } else if n[0].abs() > 0.5 { [q[2] * 0.6, q[1] * 0.6] } else { [q[0] * 0.6, q[1] * 0.6] };
    for i in [0, 1, 2, 0, 2, 3] { v.push(V { p: p[i], c: color(c, n), u: u(p[i]) }); }
}
fn caja(v: &mut Vec<V>, a: [f32; 3], b: [f32; 3], c: [f32; 3]) {
    let p = |i: usize| [if i & 1 == 0 { a[0] } else { b[0] }, if i & 2 == 0 { a[1] } else { b[1] }, if i & 4 == 0 { a[2] } else { b[2] }];
    for (q, n) in [([0, 1, 3, 2], [0., 0., -1.]), ([4, 5, 7, 6], [0., 0., 1.]), ([0, 4, 6, 2], [-1., 0., 0.]), ([1, 5, 7, 3], [1., 0., 0.]), ([2, 3, 7, 6], [0., 1., 0.]), ([0, 1, 5, 4], [0., -1., 0.])] { cuadro(v, q.map(p), n, c); }
}
fn bola(v: &mut Vec<V>, o: [f32; 3], r: f32, c: [f32; 3]) {
    let p = |i: u32, j: u32| { let (a, b) = (i as f32 / 24. * 6.28318, j as f32 / 16. * 3.14159); [a.cos() * b.sin(), b.cos(), a.sin() * b.sin()] };
    for i in 0..24 { for j in 0..16 { for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] { let n = p(i + a, j + b); v.push(V { p: [o[0] + n[0] * r, o[1] + n[1] * r, o[2] + n[2] * r], c: color(c, n), u: [0.; 2] }); } } }
}

fn main() -> windows::core::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let seg: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let modo = a.get(3).map_or("directo", |m| m.as_str());
    let (w_, h_) = (960u32, 540u32);
    unsafe extern "system" fn ventana(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, b) }
    unsafe {
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(ventana), lpszClassName: w!("rex3d9"), ..Default::default() });
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("rex3d9"), w!("rex3d9"), WS_POPUP | WS_VISIBLE, 0, 0, w_ as i32, h_ as i32, None, None, None, None)?;
        let ms = if modo == "muestras" { D3DMULTISAMPLE_4_SAMPLES } else { D3DMULTISAMPLE_NONE };
        let mut pp = D3DPRESENT_PARAMETERS { Windowed: true.into(), SwapEffect: if ms == D3DMULTISAMPLE_NONE { D3DSWAPEFFECT_COPY } else { D3DSWAPEFFECT_DISCARD }, BackBufferCount: 1, hDeviceWindow: hwnd, BackBufferWidth: w_, BackBufferHeight: h_, BackBufferFormat: D3DFMT_X8R8G8B8, MultiSampleType: ms, EnableAutoDepthStencil: (modo != "propia").into(), AutoDepthStencilFormat: D3DFMT_D24S8, PresentationInterval: 0x8000_0000, ..Default::default() };
        // Con PUREDEVICE cuando se puede, como varios juegos.
        let mut d = None;
        for f in [0x40 | 0x10, 0x40, 0x20] {
            let r = if modo == "ex" { let mut e: Option<IDirect3DDevice9Ex> = None; let r = Direct3DCreate9Ex(D3D_SDK_VERSION)?.CreateDeviceEx(0, D3DDEVTYPE_HAL, hwnd, f, &mut pp, std::ptr::null_mut(), &mut e); d = e.and_then(|e| e.cast().ok()); r }
                else { Direct3DCreate9(D3D_SDK_VERSION).expect("sin DirectX 9").CreateDevice(0, D3DDEVTYPE_HAL, hwnd, f, &mut pp, &mut d) };
            if r.is_ok() { break; }
        }
        let d: IDirect3DDevice9 = d.expect("dispositivo");

        let (g, blanco) = ([1.0, 0.97, 0.92], [1.0; 3]);
        let (mut v, mut trozos) = (vec![], vec![0]);
        cuadro(&mut v, [[-4., 0., -1.], [4., 0., -1.], [4., 0., 8.], [-4., 0., 8.]], [0., 1., 0.], g); trozos.push(v.len());
        cuadro(&mut v, [[-4., 0., 8.], [4., 0., 8.], [4., 5., 8.], [-4., 5., 8.]], [0., 0., -1.], g); trozos.push(v.len());
        cuadro(&mut v, [[-4., 0., -1.], [-4., 0., 8.], [-4., 5., 8.], [-4., 5., -1.]], [1., 0., 0.], [0.75, 0.16, 0.12]); cuadro(&mut v, [[4., 0., -1.], [4., 0., 8.], [4., 5., 8.], [4., 5., -1.]], [-1., 0., 0.], [0.14, 0.6, 0.2]); trozos.push(v.len());
        caja(&mut v, [-2.6, 0., 5.0], [-0.8, 2.8, 6.4], [0.8, 0.8, 0.78]); trozos.push(v.len());
        caja(&mut v, [1.0, 0., 4.0], [2.4, 1.2, 5.2], [0.2, 0.35, 0.9]); trozos.push(v.len());
        bola(&mut v, [1.7, 1.75, 4.6], 0.55, [0.95, 0.55, 0.15]); bola(&mut v, [-0.1, 0.5, 3.6], 0.5, [0.85, 0.85, 0.82]); trozos.push(v.len());
        bola(&mut v, [-3.2, 1.6, 4.2], 0.35, [1.4, 1.35, 1.0]); trozos.push(v.len());
        let arma = v.len(); caja(&mut v, [0.5, 0.9, 0.4], [0.7, 1.05, 1.0], [0.3; 3]);
        let _ = blanco;
        let plano = |x0: f32, y0: f32, x1: f32, y1: f32, c: u32| [(x0, y0, 0., 0.), (x1, y0, 1., 0.), (x0, y1, 0., 1.), (x1, y1, 1., 1.)].map(|(x, y, u, v)| M { p: [x - 0.5, y - 0.5, 0.0, 1.0], c, u: [u, v] });

        // Ladrillos.
        let mut t = None;
        d.CreateTexture(64, 64, 1, 0, D3DFMT_X8R8G8B8, if modo == "ex" { D3DPOOL_SYSTEMMEM } else { D3DPOOL_MANAGED }, &mut t, std::ptr::null_mut())?;
        let mut t = t.unwrap();
        let mut r = D3DLOCKED_RECT::default();
        t.LockRect(0, &mut r, std::ptr::null(), 0)?;
        for y in 0..64usize { for x in 0..64usize { let f = y / 16; let k = if y % 16 < 2 || (x + f % 2 * 16) % 32 < 2 { 90u32 } else { 205 + (x * 7 + y * 13) as u32 % 24 }; *((r.pBits as *mut u8).add(y * r.Pitch as usize) as *mut u32).add(x) = k * 0x010101; } }
        t.UnlockRect(0)?;
        if modo == "ex" { let mut b = None; d.CreateTexture(64, 64, 1, 0, D3DFMT_X8R8G8B8, D3DPOOL_DEFAULT, &mut b, std::ptr::null_mut())?; let b = b.unwrap(); d.UpdateTexture(&t, &b)?; t = b; }

        let reves = modo == "reves";
        let (nz, fz, ang) = (0.1f32, 100f32, 0.22f32);
        let (c, s) = (ang.cos(), ang.sin());
        // v = (p - camara) girada; filas como las quiere DirectX 9.
        let (cy, cz) = (2.3f32, -1.6f32);
        let vista = [1f32, 0., 0., 0., 0., c, -s, 0., 0., s, c, 0., 0., -cy * c - cz * s, cy * s - cz * c, 1.];
        let (pz, pw) = if reves { (0.0, nz) } else { (fz / (fz - nz), -nz * fz / (fz - nz)) };
        let pro = [1.0, 0., 0., 0., 0., 1.0 / 0.5625, 0., 0., 0., 0., pz, 1f32, 0., 0., pw, 0.];
        let uno = [1f32, 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.];
        struct Cosas { aparte: Option<IDirect3DTexture9>, z: Option<IDirect3DSurface9> }
        let cosas = |d: &IDirect3DDevice9| -> windows::core::Result<Cosas> {
            let (mut q, mut z) = (None, None);
            if modo == "copia" { d.CreateTexture(w_, h_, 1, D3DUSAGE_RENDERTARGET as u32, D3DFMT_X8R8G8B8, D3DPOOL_DEFAULT, &mut q, std::ptr::null_mut())?; }
            if modo == "propia" { d.CreateDepthStencilSurface(w_, h_, D3DFMT_D24S8, D3DMULTISAMPLE_NONE, 0, true, &mut z, std::ptr::null_mut())?; d.SetDepthStencilSurface(z.as_ref())?; }
            Ok(Cosas { aparte: q, z })
        };
        let mut k = cosas(&d)?;
        let (t0, mut n, mut falta) = (std::time::Instant::now(), 0u32, modo == "reinicio");
        while t0.elapsed().as_secs_f32() < seg {
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
            if falta && t0.elapsed().as_secs_f32() > seg * 0.5 { falta = false; drop(std::mem::replace(&mut k, Cosas { aparte: None, z: None })); d.Reset(&mut pp)?; k = cosas(&d)?; println!("reinicio: bien"); }
            let pantalla = d.GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO)?;
            let fuera = k.aparte.as_ref().map(|t| t.GetSurfaceLevel(0)).transpose()?;
            d.SetRenderTarget(0, fuera.as_ref().unwrap_or(&pantalla))?;
            d.Clear(0, std::ptr::null(), (D3DCLEAR_TARGET | D3DCLEAR_ZBUFFER) as u32, 0xff73a6e6, if reves { 0.0 } else { 1.0 }, 0)?;
            d.BeginScene()?;
            for (e, v) in [(D3DRS_LIGHTING, 0), (D3DRS_CULLMODE, D3DCULL_NONE.0 as u32), (D3DRS_ZENABLE, 1), (D3DRS_ZWRITEENABLE, 1), (D3DRS_ZFUNC, if reves { D3DCMP_GREATEREQUAL.0 } else { D3DCMP_LESSEQUAL.0 } as u32)] { d.SetRenderState(e, v)?; }
            for e in [D3DSAMP_MINFILTER, D3DSAMP_MAGFILTER] { d.SetSamplerState(0, e, D3DTEXF_LINEAR.0 as u32)?; }
            d.SetTransform(D3DTRANSFORMSTATETYPE(256), uno.as_ptr().cast())?; d.SetTransform(D3DTS_VIEW, vista.as_ptr().cast())?; d.SetTransform(D3DTS_PROJECTION, pro.as_ptr().cast())?;
            d.SetFVF(FVF)?;
            let dibuja = |a: usize, b: usize| { let _ = if a < trozos[2] { d.SetTexture(0, &t) } else { d.SetTexture(0, None) }; d.DrawPrimitiveUP(D3DPT_TRIANGLELIST, (b - a) as u32 / 3, v[a..].as_ptr() as *const c_void, size_of::<V>() as u32) };
            // «cielo»: lo primero que dibujan muchos juegos es plano y no es la escena.
            if modo == "cielo" { d.SetRenderState(D3DRS_ZENABLE, 0)?; for _ in 0..6 { dibuja(trozos[0], trozos[1])?; } d.SetRenderState(D3DRS_ZENABLE, 1)?; }
            if modo != "plano" { for t in trozos.windows(2) { dibuja(t[0], t[1])?; } }
            if modo == "arma" { d.Clear(0, std::ptr::null(), D3DCLEAR_ZBUFFER as u32, 0, 1.0, 0)?; dibuja(arma, v.len())?; }
            d.SetRenderState(D3DRS_ZENABLE, 0)?;
            d.SetFVF(FVF_M)?;
            let marca = |m: [M; 4]| d.DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, m.as_ptr() as *const c_void, size_of::<M>() as u32);
            if let Some(f) = &k.aparte { d.SetRenderTarget(0, &pantalla)?; d.SetTexture(0, f)?; marca(plano(0., 0., w_ as f32, h_ as f32, u32::MAX))?; }
            d.SetTexture(0, None)?;
            if modo != "sinmarcas" { marca(plano(24., 16., 240., 44., 0xff1a1a1a))?; marca(plano(29., 19., 235., 40., 0xff33cc33))?; marca(plano(744., 459., 936., 513., 0xffe0e0e0))?; }
            d.EndScene()?;
            d.Present(std::ptr::null(), std::ptr::null(), HWND::default(), std::ptr::null())?;
            n += 1;
        }
        let b = d.GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO)?;
        let (mut lee, mut rt) = (None, None);
        d.CreateOffscreenPlainSurface(w_, h_, D3DFMT_X8R8G8B8, D3DPOOL_SYSTEMMEM, &mut lee, std::ptr::null_mut())?;
        d.CreateRenderTarget(w_, h_, D3DFMT_X8R8G8B8, D3DMULTISAMPLE_NONE, 0, false, &mut rt, std::ptr::null_mut())?;
        let (lee, rt) = (lee.unwrap(), rt.unwrap());
        d.StretchRect(&b, std::ptr::null(), &rt, std::ptr::null(), D3DTEXF_NONE)?;
        d.GetRenderTargetData(&rt, &lee)?;
        let mut r = D3DLOCKED_RECT::default();
        lee.LockRect(&mut r, std::ptr::null(), 0x10)?;
        let mut o = format!("P6 {w_} {h_} 255\n").into_bytes();
        for y in 0..h_ as usize { for x in 0..w_ as usize { let p = (r.pBits as *const u8).add(y * r.Pitch as usize + x * 4); o.extend_from_slice(&[*p.add(2), *p.add(1), *p]); } }
        lee.UnlockRect()?;
        std::fs::write(&a[1], o).unwrap();
        let _ = k.z.take();
        drop((lee, rt, b, t, k));
        let c = d.into_raw();
        println!("{modo}: {n} cuadros en {seg} s; dueños del dispositivo al cerrar: {}", drop_contado(c));
    }
    Ok(())
}
unsafe fn drop_contado(c: *mut c_void) -> u32 { let d = IDirect3DDevice9::from_raw(c); let f = Interface::vtable(&d).base__.Release; std::mem::forget(d); f(c) }
