//! Un «juego» mínimo de DirectX 9 para probar el gancho: texturas que llegan a la gráfica de formas
//! distintas, una que cambia cada cuadro y un Reset a mitad. Guarda lo que se ve y dice si al
//! cerrar quedó algo sin soltar. Uso: escena9.exe salida.ppm [segundos] [ex]
#![cfg(windows)]
use std::ffi::c_void;
use windows::core::{w, Interface};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Direct3D9::*;
use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, WINDOW_EX_STYLE, WS_OVERLAPPEDWINDOW};

const L: u32 = 128;
const DXT1: D3DFORMAT = D3DFORMAT(u32::from_le_bytes(*b"DXT1"));
const DXT3: D3DFORMAT = D3DFORMAT(u32::from_le_bytes(*b"DXT3"));
const DXT5: D3DFORMAT = D3DFORMAT(u32::from_le_bytes(*b"DXT5"));

/// (bytes por fila, filas, datos): un color de fondo y un dibujo que la hace única.
fn puntos(f: D3DFORMAT, n: u32) -> (usize, usize, Vec<u8>) {
    if f == DXT1 || f == DXT3 || f == DXT5 {
        let alfa: &[u8] = if f == DXT1 { &[] } else if f == DXT3 { &[255; 8] } else { &[255, 255, 0, 0, 0, 0, 0, 0] };
        let d: Vec<u8> = (0..(L / 4) * (L / 4)).flat_map(|i| {
            let c: u16 = if (i % 32 / 4 + i / 32 / 4 + n) % 2 == 0 { 0xf800 } else { 0x07e0 };
            let mut b = alfa.to_vec();
            b.extend_from_slice(&c.to_le_bytes());
            b.extend_from_slice(&c.to_le_bytes());
            b.extend_from_slice(&[0; 4]);
            b
        }).collect();
        return (d.len() / (L / 4) as usize, (L / 4) as usize, d);
    }
    let d = (0..L * L).flat_map(|i| {
        let (x, y) = (i % L, i / L);
        let borde = x < 8 || y < 8 || (x / 16 + y / 16 + n) % 3 == 0;
        if borde { [255, 255, 255, 255] } else { [200u8.wrapping_sub((20 * n) as u8), 60, (40 * n) as u8, 255] }
    }).collect();
    (L as usize * 4, L as usize, d)
}

unsafe fn llenar(t: &IDirect3DTexture9, f: D3DFORMAT, n: u32) -> windows::core::Result<()> {
    let (fila, filas, d) = puntos(f, n);
    let mut r = D3DLOCKED_RECT::default();
    t.LockRect(0, &mut r, std::ptr::null(), 0)?;
    for y in 0..filas { std::ptr::copy_nonoverlapping(d[y * fila..].as_ptr(), (r.pBits as *mut u8).add(y * r.Pitch as usize), fila); }
    t.UnlockRect(0)
}

/// Cuánto contraste queda al fondo del piso (desviación del verde en una franja junto al horizonte).
fn contraste(rgb: &[u8], w: usize, h: usize) -> f64 {
    let v: Vec<f64> = (h * 53 / 100..h * 56 / 100).flat_map(|y| (w * 46 / 100..w * 54 / 100).map(move |x| rgb[(y * w + x) * 3 + 1] as f64)).collect();
    let m = v.iter().sum::<f64>() / v.len() as f64;
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
}

/// Un piso de cuadros visto casi de lado, con sus tamaños chicos: así se nota el filtro.
unsafe fn piso(d: &IDirect3DDevice9, sale: &str) -> windows::core::Result<()> {
    const W: u32 = 768;
    let mut t = None;
    d.CreateTexture(256, 256, 9, 0, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED, &mut t, std::ptr::null_mut())?;
    let t = t.unwrap();
    for n in 0..9u32 {
        let l = 256u32 >> n;
        let mut r = D3DLOCKED_RECT::default();
        t.LockRect(n, &mut r, std::ptr::null(), 0)?;
        for i in 0..l * l {
            let v = if (32u32 >> n) == 0 { 128u32 } else if (i % l / (32 >> n) + i / l / (32 >> n)) % 2 == 0 { 255 } else { 0 };
            *((r.pBits as *mut u8).add((i / l) as usize * r.Pitch as usize) as *mut u32).add((i % l) as usize) = 0xff00_0000 | v * 0x01_01_01;
        }
        t.UnlockRect(n)?;
    }
    let (mut rt, mut lee) = (None, None);
    d.CreateRenderTarget(W, W, D3DFMT_X8R8G8B8, D3DMULTISAMPLE_NONE, 0, false, &mut rt, std::ptr::null_mut())?;
    d.CreateOffscreenPlainSurface(W, W, D3DFMT_X8R8G8B8, D3DPOOL_SYSTEMMEM, &mut lee, std::ptr::null_mut())?;
    let (rt, lee) = (rt.unwrap(), lee.unwrap());
    // Esquinas a distancia 1 y 40; rhw = 1/distancia para que la perspectiva salga bien.
    let v: Vec<V> = (0..4).map(|i| {
        let (x, z) = (if i & 1 == 0 { -4.0 } else { 4.0 }, if i < 2 { 1.0 } else { 40.0 });
        let m = W as f32 / 2.0;
        V { x: m + x / z * m - 0.5, y: m + 1.5 / z * m - 0.5, z: 0.5, rhw: 1.0 / z, u: if i & 1 == 0 { 0.0 } else { 8.0 }, v: z }
    }).collect();
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_secs_f32() < 2.0 {
        d.SetRenderTarget(0, &rt)?;
        d.Clear(0, std::ptr::null(), D3DCLEAR_TARGET as u32, 0, 1.0, 0)?;
        d.BeginScene()?;
        d.SetRenderState(D3DRS_LIGHTING, 0)?;
        d.SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE.0 as u32)?;
        d.SetRenderState(D3DRS_ZENABLE, 0)?;
        for e in [D3DSAMP_MINFILTER, D3DSAMP_MAGFILTER, D3DSAMP_MIPFILTER] { d.SetSamplerState(0, e, D3DTEXF_LINEAR.0 as u32)?; }
        d.SetFVF(D3DFVF_XYZRHW | D3DFVF_TEX1)?;
        d.SetTexture(0, &t)?;
        d.DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, v.as_ptr() as *const c_void, size_of::<V>() as u32)?;
        d.EndScene()?;
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    d.GetRenderTargetData(&rt, &lee)?;
    let mut r = D3DLOCKED_RECT::default();
    lee.LockRect(&mut r, std::ptr::null(), 0x10)?;
    let mut rgb = vec![];
    for y in 0..W as usize { for x in 0..W as usize { let p = (r.pBits as *const u8).add(y * r.Pitch as usize + x * 4); rgb.extend_from_slice(&[*p.add(2), *p.add(1), *p]); } }
    lee.UnlockRect()?;
    println!("contraste {:.1}", contraste(&rgb, W as usize, W as usize));
    std::fs::write(sale, [format!("P6 {W} {W} 255\n").as_bytes(), &rgb].concat()).unwrap();
    Ok(())
}

#[repr(C)]
struct V { x: f32, y: f32, z: f32, rhw: f32, u: f32, v: f32 }

unsafe fn crear(d: &IDirect3DDevice9, f: D3DFORMAT, pool: D3DPOOL) -> windows::core::Result<IDirect3DTexture9> {
    let mut t = None;
    d.CreateTexture(L, L, 1, 0, f, pool, &mut t, std::ptr::null_mut())?;
    Ok(t.unwrap())
}

/// Las que viven en la gráfica: se suben desde una de memoria, por textura o por superficie.
unsafe fn subida(d: &IDirect3DDevice9, f: D3DFORMAT, n: u32, por_superficie: bool) -> windows::core::Result<IDirect3DTexture9> {
    let (de, a) = (crear(d, f, D3DPOOL_SYSTEMMEM)?, crear(d, f, D3DPOOL_DEFAULT)?);
    llenar(&de, f, n)?;
    if por_superficie { d.UpdateSurface(&de.GetSurfaceLevel(0)?, std::ptr::null(), &a.GetSurfaceLevel(0)?, std::ptr::null())?; }
    else { d.UpdateTexture(&de, &a)?; }
    Ok(a)
}

fn main() -> windows::core::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let seg: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let ex = a.get(3).is_some_and(|s| s == "ex");
    unsafe {
        let ventana = CreateWindowExW(WINDOW_EX_STYLE(0), w!("STATIC"), w!("escena9"), WS_OVERLAPPEDWINDOW, 0, 0, 800, 800, None, None, None, None)?;
        let mut pp = D3DPRESENT_PARAMETERS { Windowed: true.into(), SwapEffect: D3DSWAPEFFECT_DISCARD, hDeviceWindow: ventana, BackBufferWidth: 64, BackBufferHeight: 64, BackBufferFormat: D3DFMT_X8R8G8B8, ..Default::default() };
        let flags = D3DCREATE_SOFTWARE_VERTEXPROCESSING as u32;
        let (d, dex): (IDirect3DDevice9, Option<IDirect3DDevice9Ex>) = if ex {
            let f = Direct3DCreate9Ex(D3D_SDK_VERSION)?;
            let mut d = None;
            f.CreateDeviceEx(0, D3DDEVTYPE_HAL, HWND(ventana.0), flags, &mut pp, std::ptr::null_mut(), &mut d)?;
            let d = d.unwrap();
            (d.cast()?, Some(d))
        } else {
            let f = Direct3DCreate9(D3D_SDK_VERSION).expect("sin Direct3D 9");
            let mut d = None;
            f.CreateDevice(0, D3DDEVTYPE_HAL, HWND(ventana.0), flags, &mut pp, &mut d)?;
            (d.unwrap(), None)
        };
        if a.get(3).is_some_and(|s| s == "piso") { return piso(&d, &a[1]); }
        // Fijas: en el dispositivo normal MANAGED; con Ex no existe y se suben.
        let fijas = [D3DFMT_A8R8G8B8, D3DFMT_X8R8G8B8, DXT1, DXT3, DXT5];
        let mut texturas = vec![];
        for (i, f) in fijas.into_iter().enumerate() {
            texturas.push(if ex { subida(&d, f, i as u32 + 1, false)? } else { let t = crear(&d, f, D3DPOOL_MANAGED)?; llenar(&t, f, i as u32 + 1)?; t });
        }
        let en_grafica = |d: &IDirect3DDevice9| -> windows::core::Result<[IDirect3DTexture9; 2]> { Ok([subida(d, D3DFMT_A8R8G8B8, 6, false)?, subida(d, D3DFMT_A8R8G8B8, 7, true)?]) };
        let mut grafica = Some(en_grafica(&d)?);
        let (origen_video, video) = if ex { (Some(crear(&d, D3DFMT_A8R8G8B8, D3DPOOL_SYSTEMMEM)?), crear(&d, D3DFMT_A8R8G8B8, D3DPOOL_DEFAULT)?) } else { (None, crear(&d, D3DFMT_A8R8G8B8, D3DPOOL_MANAGED)?) };
        let mut video = Some(video);

        let (an, al) = (768u32, 768u32);
        let lienzo = |d: &IDirect3DDevice9| -> windows::core::Result<IDirect3DSurface9> { let mut s = None; d.CreateRenderTarget(an, al, D3DFMT_X8R8G8B8, D3DMULTISAMPLE_NONE, 0, false, &mut s, std::ptr::null_mut())?; Ok(s.unwrap()) };
        let mut rt = Some(lienzo(&d)?);
        let mut lee = None;
        d.CreateOffscreenPlainSurface(an, al, D3DFMT_X8R8G8B8, D3DPOOL_SYSTEMMEM, &mut lee, std::ptr::null_mut())?;
        let lee = lee.unwrap();
        let t0 = std::time::Instant::now();
        let (mut n, mut peor, mut reiniciado) = (0u32, 0f32, false);
        while t0.elapsed().as_secs_f32() < seg {
            let t = std::time::Instant::now();
            if !reiniciado && t0.elapsed().as_secs_f32() > seg / 2.0 {
                reiniciado = true;
                d.SetTexture(0, None)?;
                // Como cualquier juego: suelta lo suyo de la gráfica, reinicia y lo rehace.
                rt = None;
                if !ex { grafica = None; }
                match &dex { Some(x) => x.ResetEx(&mut pp, std::ptr::null_mut())?, None => d.Reset(&mut pp)? }
                rt = Some(lienzo(&d)?);
                if !ex { grafica = Some(en_grafica(&d)?); }
                eprintln!("reset: bien");
            }
            match (&origen_video, &video) {
                (Some(o), Some(v)) => { llenar(o, D3DFMT_A8R8G8B8, n % 5)?; d.UpdateTexture(o, v)?; }
                (None, Some(v)) => llenar(v, D3DFMT_A8R8G8B8, n % 5)?,
                _ => {}
            }
            d.SetRenderTarget(0, rt.as_ref())?;
            d.Clear(0, std::ptr::null(), D3DCLEAR_TARGET as u32, 0, 1.0, 0)?;
            d.BeginScene()?;
            d.SetRenderState(D3DRS_LIGHTING, 0)?;
            d.SetRenderState(D3DRS_CULLMODE, D3DCULL_NONE.0 as u32)?;
            d.SetRenderState(D3DRS_ZENABLE, 0)?;
            d.SetSamplerState(0, D3DSAMP_MINFILTER, D3DTEXF_LINEAR.0 as u32)?;
            d.SetSamplerState(0, D3DSAMP_MAGFILTER, D3DTEXF_LINEAR.0 as u32)?;
            d.SetFVF(D3DFVF_XYZRHW | D3DFVF_TEX1)?;
            let g = grafica.as_ref().unwrap();
            let todas = texturas.iter().chain(g.iter()).chain(video.iter());
            for (i, tex) in todas.enumerate() {
                let (x, y) = ((i % 3 * 256) as f32 - 0.5, (i / 3 * 256) as f32 - 0.5);
                let v = [V { x, y, z: 0., rhw: 1., u: 0., v: 0. }, V { x: x + 256., y, z: 0., rhw: 1., u: 1., v: 0. }, V { x, y: y + 256., z: 0., rhw: 1., u: 0., v: 1. }, V { x: x + 256., y: y + 256., z: 0., rhw: 1., u: 1., v: 1. }];
                d.SetTexture(0, tex)?;
                d.DrawPrimitiveUP(D3DPT_TRIANGLESTRIP, 2, v.as_ptr() as *const c_void, size_of::<V>() as u32)?;
            }
            d.EndScene()?;
            n += 1;
            if n > 5 { peor = peor.max(t.elapsed().as_secs_f32() * 1000.); }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        d.GetRenderTargetData(rt.as_ref().unwrap(), &lee)?;
        let mut r = D3DLOCKED_RECT::default();
        lee.LockRect(&mut r, std::ptr::null(), 0x10)?;
        let mut b = format!("P6 {an} {al} 255\n").into_bytes();
        for y in 0..al as usize { for x in 0..an as usize { let p = (r.pBits as *const u8).add(y * r.Pitch as usize + x * 4); b.extend_from_slice(&[*p.add(2), *p.add(1), *p]); } }
        lee.UnlockRect()?;
        std::fs::write(&a[1], b).unwrap();
        d.SetTexture(0, None)?;
        let back = d.GetBackBuffer(0, 0, D3DBACKBUFFER_TYPE_MONO)?;
        d.SetRenderTarget(0, &back)?;
        drop((back, rt, lee, texturas, grafica, origen_video, video.take(), dex));
        let quedan = (d.vtable().base__.Release)(d.into_raw());
        println!("{n} cuadros, el peor {peor:.1} ms, referencias al cerrar: {quedan}");
    }
    Ok(())
}
