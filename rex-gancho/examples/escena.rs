//! Un «juego» mínimo de DirectX 11 para probar el gancho: dibuja 6 imágenes que llegan a la
//! gráfica de formas distintas y guarda lo que se ve. Uso: escena.exe salida.ppm [segundos] [modo]
//! modos: probar (lo de REX sin REX), diferido (dibuja como los juegos de varios hilos), medir
#![cfg(windows)]
use std::ffi::c_void;
use windows::core::{s, Interface};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;

const HLSL: &str = "Texture2D t:register(t0);SamplerState m:register(s0);struct P{float4 p:SV_Position;float2 u:TEXCOORD;};
P vs(uint i:SV_VertexID){P o;o.u=float2(i&1,i>>1);o.p=float4(o.u*float2(2,-2)+float2(-1,1),0,1);return o;}
float4 ps(P i):SV_Target{return t.Sample(m,i.u);}";
const L: u32 = 128;

/// Cada imagen: un color de fondo y un dibujo que la hace única.
fn puntos(n: u32) -> Vec<u8> {
    (0..L * L).flat_map(|i| {
        let (x, y) = (i % L, i / L);
        let borde = x < 8 || y < 8 || (x / 16 + y / 16 + n) % 3 == 0;
        if borde { [255, 255, 255, 255] } else { [(40 * n) as u8, 60, 200 - (20 * n) as u8, 255] }
    }).collect()
}
/// BC1 de bloques lisos.
fn bc1() -> Vec<u8> {
    (0..(L / 4) * (L / 4)).flat_map(|i| {
        let c: u16 = if (i % 32 / 4 + i / 32 / 4) % 2 == 0 { 0xf800 } else { 0x07e0 };
        let b = c.to_le_bytes();
        [b[0], b[1], 0, 0, 0, 0, 0, 0]
    }).collect()
}


/// Cuánto contraste queda al fondo del piso (desviación del verde en una franja junto al horizonte).
fn contraste(rgb: &[u8], w: usize, h: usize) -> f64 {
    let v: Vec<f64> = (h * 53 / 100..h * 56 / 100).flat_map(|y| (w * 46 / 100..w * 54 / 100).map(move |x| rgb[(y * w + x) * 3 + 1] as f64)).collect();
    let m = v.iter().sum::<f64>() / v.len() as f64;
    (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt()
}

const PISO: &str = "Texture2D t:register(t0);SamplerState m:register(s0);struct P{float4 p:SV_Position;float2 u:TEXCOORD;};
P vs(uint i:SV_VertexID){P o;float2 c=float2(i&1,i>>1);float z=lerp(1,40,c.y);o.p=float4((1-c.x*2)*4,-1.5,z*0.5,z);o.u=float2(c.x*8,z);return o;}
float4 ps(P i):SV_Target{return t.Sample(m,i.u);}";

/// Un piso de cuadros visto casi de lado, con sus tamaños chicos: así se nota el filtro.
unsafe fn piso(dev: &ID3D11Device, ctx: &ID3D11DeviceContext, sale: &str) -> windows::core::Result<()> {
    const L: u32 = 256;
    const W: u32 = 768;
    let compilar = |f, p| { let (mut b, mut e) = (None, None); D3DCompile(PISO.as_ptr() as *const c_void, PISO.len(), None, None, None, f, p, 0, 0, &mut b, Some(&mut e)).expect("sombra"); let b = b.unwrap(); std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec() };
    let (mut vs, mut ps, mut sam) = (None, None, None);
    dev.CreateVertexShader(&compilar(s!("vs"), s!("vs_4_0")), None, Some(&mut vs))?;
    dev.CreatePixelShader(&compilar(s!("ps"), s!("ps_4_0")), None, Some(&mut ps))?;
    dev.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: D3D11_TEXTURE_ADDRESS_WRAP, AddressV: D3D11_TEXTURE_ADDRESS_WRAP, AddressW: D3D11_TEXTURE_ADDRESS_WRAP, MaxLOD: f32::MAX, ..Default::default() }, Some(&mut sam))?;
    let niveles: Vec<Vec<u8>> = (0..9).map(|n| {
        let l = L >> n;
        (0..l * l).flat_map(|i| {
            // Cada tamaño es el promedio del anterior: de cuadros de 32 en adelante, gris.
            let v = if (32u32 >> n) == 0 { 128 } else if (i % l / (32 >> n) + i / l / (32 >> n)) % 2 == 0 { 255 } else { 0 };
            [v, v, v, 255]
        }).collect()
    }).collect();
    let datos: Vec<_> = niveles.iter().enumerate().map(|(n, d)| D3D11_SUBRESOURCE_DATA { pSysMem: d.as_ptr() as *const c_void, SysMemPitch: (L >> n) * 4, SysMemSlicePitch: 0 }).collect();
    let desc = |w, h, m, uso, lig: D3D11_BIND_FLAG, cpu: u32| D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: m, ArraySize: 1, Format: DXGI_FORMAT_R8G8B8A8_UNORM, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: uso, BindFlags: lig.0 as u32, CPUAccessFlags: cpu, MiscFlags: 0 };
    let (mut t, mut v, mut rt, mut rtv, mut lee) = (None, None, None, None, None);
    dev.CreateTexture2D(&desc(L, L, 9, D3D11_USAGE_IMMUTABLE, D3D11_BIND_SHADER_RESOURCE, 0), Some(datos.as_ptr()), Some(&mut t))?;
    dev.CreateShaderResourceView(&t.unwrap(), None, Some(&mut v))?;
    dev.CreateTexture2D(&desc(W, W, 1, D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET, 0), None, Some(&mut rt))?;
    dev.CreateTexture2D(&desc(W, W, 1, D3D11_USAGE_STAGING, D3D11_BIND_FLAG(0), D3D11_CPU_ACCESS_READ.0 as u32), None, Some(&mut lee))?;
    let (rt, lee) = (rt.unwrap(), lee.unwrap());
    dev.CreateRenderTargetView(&rt, None, Some(&mut rtv))?;
    let t0 = std::time::Instant::now();
    while t0.elapsed().as_secs_f32() < 2.0 {
        ctx.ClearRenderTargetView(rtv.as_ref().unwrap(), &[0.0, 0.0, 0.0, 1.0]);
        ctx.OMSetRenderTargets(Some(&[rtv.clone()]), None);
        ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
        ctx.VSSetShader(vs.as_ref(), None);
        ctx.PSSetShader(ps.as_ref(), None);
        ctx.PSSetSamplers(0, Some(&[sam.clone()]));
        ctx.PSSetShaderResources(0, Some(&[v.clone()]));
        ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0., TopLeftY: 0., Width: W as f32, Height: W as f32, MinDepth: 0., MaxDepth: 1. }]));
        ctx.Draw(4, 0);
        ctx.Flush();
        std::thread::sleep(std::time::Duration::from_millis(16));
    }
    ctx.CopyResource(&lee, &rt);
    let mut m = D3D11_MAPPED_SUBRESOURCE::default();
    ctx.Map(&lee, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
    let mut rgb = vec![];
    for y in 0..W as usize { for x in 0..W as usize { rgb.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize + x * 4), 3)); } }
    ctx.Unmap(&lee, 0);
    println!("contraste {:.1}", contraste(&rgb, W as usize, W as usize));
    std::fs::write(sale, [format!("P6 {W} {W} 255\n").as_bytes(), &rgb].concat()).unwrap();
    Ok(())
}

/// Si se cierra de golpe, dice en qué .dll y desde dónde.
unsafe extern "system" fn caida(i: *const windows::Win32::System::Diagnostics::Debug::EXCEPTION_POINTERS) -> i32 {
    use windows::Win32::System::LibraryLoader::*;
    let donde = |p: *const c_void| {
        let (mut m, mut n) = (HMODULE::default(), [0u16; 260]);
        let _ = GetModuleHandleExW(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, windows::core::PCWSTR(p as *const u16), &mut m);
        let l = GetModuleFileNameW(Some(m), &mut n) as usize;
        format!("{}+{:x}", String::from_utf16_lossy(&n[..l]), (p as usize).wrapping_sub(m.0 as usize))
    };
    let r = &*(*i).ExceptionRecord;
    eprintln!("CAIDA {:x} en {} datos {:x?}", r.ExceptionCode.0, donde(r.ExceptionAddress), &r.ExceptionInformation[..2]);
    let mut v = [std::ptr::null_mut(); 24];
    let n = windows::Win32::System::Diagnostics::Debug::RtlCaptureStackBackTrace(0, &mut v, None) as usize;
    for p in &v[..n] { eprintln!("  {}", donde(*p)); }
    1
}

fn main() -> windows::core::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let seg: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let modo = a.get(3).map_or("", |m| m.as_str());
    unsafe {
        windows::Win32::System::Diagnostics::Debug::SetUnhandledExceptionFilter(Some(caida));
        let (mut dev, mut ctx) = (None, None);
        let crear = |t, dev: &mut Option<ID3D11Device>, ctx: &mut Option<ID3D11DeviceContext>| D3D11CreateDevice(None, t, HMODULE::default(), D3D11_CREATE_DEVICE_FLAG(0), None, D3D11_SDK_VERSION, Some(dev), None, Some(ctx));
        if crear(D3D_DRIVER_TYPE_HARDWARE, &mut dev, &mut ctx).is_err() { crear(D3D_DRIVER_TYPE_WARP, &mut dev, &mut ctx)?; }
        let (dev, ctx) = (dev.unwrap(), ctx.unwrap());
        if a.get(3).is_some_and(|s| s == "piso") { return piso(&dev, &ctx, &a[1]); }
        let compilar = |f, p| { let (mut b, mut e) = (None, None); D3DCompile(HLSL.as_ptr() as *const c_void, HLSL.len(), None, None, None, f, p, 0, 0, &mut b, Some(&mut e)).expect("sombra"); let b = b.unwrap(); std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec() };
        let (mut vs, mut ps, mut sam) = (None, None, None);
        dev.CreateVertexShader(&compilar(s!("vs"), s!("vs_4_0")), None, Some(&mut vs))?;
        dev.CreatePixelShader(&compilar(s!("ps"), s!("ps_4_0")), None, Some(&mut ps))?;
        dev.CreateSamplerState(&D3D11_SAMPLER_DESC { Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR, AddressU: D3D11_TEXTURE_ADDRESS_CLAMP, AddressV: D3D11_TEXTURE_ADDRESS_CLAMP, AddressW: D3D11_TEXTURE_ADDRESS_CLAMP, MaxLOD: f32::MAX, ..Default::default() }, Some(&mut sam))?;

        let desc = |f, uso, lig: D3D11_BIND_FLAG, cpu: u32, w, h| D3D11_TEXTURE2D_DESC { Width: w, Height: h, MipLevels: 1, ArraySize: 1, Format: f, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: uso, BindFlags: lig.0 as u32, CPUAccessFlags: cpu, MiscFlags: 0 };
        let tex = |f, uso, d: Option<&[u8]>, paso: u32| { let mut t = None; let i = d.map(|d| D3D11_SUBRESOURCE_DATA { pSysMem: d.as_ptr() as *const c_void, SysMemPitch: paso, SysMemSlicePitch: 0 }); dev.CreateTexture2D(&desc(f, uso, D3D11_BIND_SHADER_RESOURCE, 0, L, L), i.as_ref().map(|i| i as *const _), Some(&mut t)).map(|_| t.unwrap()) };
        let rgba = DXGI_FORMAT_R8G8B8A8_UNORM;
        let fija = tex(rgba, D3D11_USAGE_IMMUTABLE, Some(&puntos(1)), L * 4)?;
        let subida = tex(rgba, D3D11_USAGE_DEFAULT, None, 0)?;
        ctx.UpdateSubresource(&subida, 0, None, puntos(2).as_ptr() as *const c_void, L * 4, 0);
        let copiada = tex(rgba, D3D11_USAGE_DEFAULT, None, 0)?;
        let origen = tex(rgba, D3D11_USAGE_IMMUTABLE, Some(&puntos(3)), L * 4)?;
        ctx.CopySubresourceRegion(&copiada, 0, 0, 0, 0, &origen, 0, None);
        let bloques = tex(DXGI_FORMAT_BC1_UNORM, D3D11_USAGE_IMMUTABLE, Some(&bc1()), L / 4 * 8)?;
        let srgb = tex(DXGI_FORMAT_B8G8R8A8_TYPELESS, D3D11_USAGE_IMMUTABLE, Some(&puntos(4)), L * 4)?;
        let video = tex(rgba, D3D11_USAGE_DEFAULT, None, 0)?;
        let mut vistas = vec![];
        for (i, t) in [&fija, &subida, &copiada, &bloques, &srgb, &video].into_iter().enumerate() {
            let sd = D3D11_SHADER_RESOURCE_VIEW_DESC { Format: DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, ViewDimension: D3D11_SRV_DIMENSION_TEXTURE2D, Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 1 } } };
            let mut v = None;
            dev.CreateShaderResourceView(t, (i == 4).then_some(&sd as *const _), Some(&mut v))?;
            vistas.push(v);
        }

        // Lo mismo que hace REX, sin REX: así se sabe si un fallo es suyo o del controlador.
        if modo == "probar" {
            for (que, tipo, ligero) in [("tipada", DXGI_FORMAT_BC7_UNORM, false), ("sin tipo", DXGI_FORMAT_BC7_TYPELESS, false), ("tipada, otro hilo", DXGI_FORMAT_BC7_UNORM, true), ("sin tipo, otro hilo", DXGI_FORMAT_BC7_TYPELESS, true)] {
                eprintln!("prueba: {que}");
                let d = dev.clone();
                let hacer = move || {
                    let b = vec![0x40u8; 256 * 256 * 2];
                    let ini: Vec<_> = (0..9).map(|n| D3D11_SUBRESOURCE_DATA { pSysMem: b.as_ptr() as *const c_void, SysMemPitch: (256u32 >> n).div_ceil(4) * 16, SysMemSlicePitch: 0 }).collect();
                    let td = D3D11_TEXTURE2D_DESC { Width: 256, Height: 256, MipLevels: 9, ArraySize: 1, Format: tipo, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32, CPUAccessFlags: 0, MiscFlags: 0 };
                    let (mut t, mut v) = (None, None);
                    d.CreateTexture2D(&td, Some(ini.as_ptr()), Some(&mut t)).unwrap();
                    let sd = D3D11_SHADER_RESOURCE_VIEW_DESC { Format: DXGI_FORMAT_BC7_UNORM, ViewDimension: D3D11_SRV_DIMENSION_TEXTURE2D, Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 { Texture2D: D3D11_TEX2D_SRV { MostDetailedMip: 0, MipLevels: 9 } } };
                    d.CreateShaderResourceView(&t.unwrap(), Some(&sd), Some(&mut v)).unwrap();
                };
                if ligero { std::thread::spawn(hacer).join().unwrap() } else { hacer() }
            }
            eprintln!("prueba: bien");
        }

        // Lo que se ve: 3×2 cuadros de 256 (el doble de cada imagen).
        let (w, h) = (768u32, 512u32);
        let (mut rt, mut rtv, mut lee) = (None, None, None);
        dev.CreateTexture2D(&desc(rgba, D3D11_USAGE_DEFAULT, D3D11_BIND_RENDER_TARGET, 0, w, h), None, Some(&mut rt))?;
        dev.CreateTexture2D(&desc(rgba, D3D11_USAGE_STAGING, D3D11_BIND_FLAG(0), D3D11_CPU_ACCESS_READ.0 as u32, w, h), None, Some(&mut lee))?;
        let (rt, lee) = (rt.unwrap(), lee.unwrap());
        dev.CreateRenderTargetView(&rt, None, Some(&mut rtv))?;
        let directo = ctx;
        let mut otro = None;
        if modo == "diferido" { dev.CreateDeferredContext(0, Some(&mut otro))?; }
        let ctx = otro.clone().unwrap_or_else(|| directo.clone());
        let t0 = std::time::Instant::now();
        let (mut n, mut peor) = (0u32, 0f32);
        while t0.elapsed().as_secs_f32() < seg {
            let t = std::time::Instant::now();
            ctx.UpdateSubresource(&video, 0, None, puntos(n % 5).as_ptr() as *const c_void, L * 4, 0);
            ctx.OMSetRenderTargets(Some(&[rtv.clone()]), None);
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP);
            ctx.VSSetShader(vs.as_ref(), None);
            ctx.PSSetShader(ps.as_ref(), None);
            ctx.PSSetSamplers(0, Some(&[sam.clone()]));
            for (i, v) in vistas.iter().enumerate() {
                ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: (i % 3 * 256) as f32, TopLeftY: (i / 3 * 256) as f32, Width: 256., Height: 256., MinDepth: 0., MaxDepth: 1. }]));
                ctx.PSSetShaderResources(0, Some(&[v.clone()]));
                ctx.Draw(4, 0);
            }
            if otro.is_some() {
                let mut l = None;
                ctx.FinishCommandList(false, Some(&mut l))?;
                directo.ExecuteCommandList(l.as_ref(), false);
            }
            directo.Flush();
            n += 1;
            if n > 5 { peor = peor.max(t.elapsed().as_secs_f32() * 1000.); }
            std::thread::sleep(std::time::Duration::from_millis(8));
        }
        if modo == "medir" {
            let t = std::time::Instant::now();
            for i in 0..1_000_000 { ctx.PSSetShaderResources(0, Some(std::slice::from_ref(&vistas[i % 5]))); }
            println!("poner una vista: {} ns", t.elapsed().as_nanos() / 1_000_000);
        }
        let ctx = directo;
        ctx.CopyResource(&lee, &rt);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.Map(&lee, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
        let mut b = format!("P6 {w} {h} 255\n").into_bytes();
        for y in 0..h as usize { for x in 0..w as usize { b.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize + x * 4), 3)); } }
        ctx.Unmap(&lee, 0);
        std::fs::write(&a[1], b).unwrap();
        let _ = dev.as_raw();
        println!("{n} cuadros, el peor {peor:.1} ms");
    }
    Ok(())
}
