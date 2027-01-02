//! Un cuarto en 3D con DirectX 11 para probar los rayos (rex-gancho/src/luz.rs): cajas, bolas, una lámpara y unos
//! marcadores planos que no deben cambiar. Uso: escena3d.exe salida.ppm [segundos] [modo]
//! modos: directo, copia (dibuja aparte y luego lo pasa a la pantalla), reves (profundidad al revés), muestras (MSAA),
//! arma (borra la profundidad a mitad del cuadro), sinmarcas, diferido (graba y luego ejecuta), plano (nada en 3D). CAZU
#![cfg(windows)]
use std::ffi::c_void;
use windows::core::{s, w, Interface, BOOL};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::UI::WindowsAndMessaging::*;

const HLSL: &str = "cbuffer U:register(b0){float4 cam;float4 pro;};Texture2D t:register(t0);SamplerState m:register(s0);
struct V{float3 p:POSITION;float3 n:NORMAL;float4 c:COLOR;};struct P{float4 p:SV_Position;float3 w:TEXCOORD0;float3 n:TEXCOORD1;float4 c:COLOR;};
P vs(V v){P o;float3 q=v.p-float3(0,cam.z,cam.w);float y=q.y*cam.x+q.z*cam.y,z=q.z*cam.x-q.y*cam.y;o.p=float4(q.x*pro.x,y*pro.y,z*pro.z+pro.w,z);o.w=v.p;o.n=v.n;o.c=v.c;return o;}
float4 ps(P i):SV_Target{float3 c=i.c.rgb;if(i.c.a<0.5){float3 a=abs(i.n);float2 u=a.y>0.5?i.w.xz:a.x>0.5?i.w.zy:i.w.xy;u*=float2(1.2,2.4);float r=floor(u.y);u.x+=fmod(abs(r),2)*0.5;float2 f=frac(u);
c*=(f.x<0.04||f.y<0.08)?0.35:0.85+0.15*frac(sin(floor(u.x)*12.9+r*78.2)*43758.5);}return float4(c*(0.75+0.25*i.n.y*0.5),1);}
P vp(V v){P o;o.p=float4(v.p,1);o.w=v.p;o.n=v.n;o.c=v.c;return o;}float4 pp(P i):SV_Target{return i.c;}
float4 pc(P i):SV_Target{return t.Load(int3(i.p.xy,0));}";

type Vert = [f32; 10];
fn cuadro(v: &mut Vec<Vert>, p: [[f32; 3]; 4], n: [f32; 3], c: [f32; 4]) { for i in [0, 1, 2, 0, 2, 3] { let q = p[i]; v.push([q[0], q[1], q[2], n[0], n[1], n[2], c[0], c[1], c[2], c[3]]); } }
fn caja(v: &mut Vec<Vert>, a: [f32; 3], b: [f32; 3], c: [f32; 4]) {
    let p = |i: usize| [if i & 1 == 0 { a[0] } else { b[0] }, if i & 2 == 0 { a[1] } else { b[1] }, if i & 4 == 0 { a[2] } else { b[2] }];
    for (q, n) in [([0, 1, 3, 2], [0., 0., -1.]), ([4, 5, 7, 6], [0., 0., 1.]), ([0, 4, 6, 2], [-1., 0., 0.]), ([1, 5, 7, 3], [1., 0., 0.]), ([2, 3, 7, 6], [0., 1., 0.]), ([0, 1, 5, 4], [0., -1., 0.])] { cuadro(v, q.map(p), n, c); }
}
fn bola(v: &mut Vec<Vert>, o: [f32; 3], r: f32, c: [f32; 4]) {
    let p = |i: u32, j: u32| { let (a, b) = (i as f32 / 24. * 6.28318, j as f32 / 16. * 3.14159); [a.cos() * b.sin(), b.cos(), a.sin() * b.sin()] };
    for i in 0..24 { for j in 0..16 { for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] { let n = p(i + a, j + b); v.push([o[0] + n[0] * r, o[1] + n[1] * r, o[2] + n[2] * r, n[0], n[1], n[2], c[0], c[1], c[2], c[3]]); } } }
}

fn main() -> windows::core::Result<()> {
    let a: Vec<String> = std::env::args().collect();
    let seg: f32 = a.get(2).and_then(|s| s.parse().ok()).unwrap_or(2.0);
    let modo = a.get(3).map_or("directo", |m| m.as_str());
    let (w_, h_) = (960u32, 540u32);
    unsafe extern "system" fn ventana(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT { DefWindowProcW(h, m, a, b) }
    unsafe {
        let wc = WNDCLASSW { lpfnWndProc: Some(ventana), lpszClassName: w!("rex3d"), ..Default::default() };
        RegisterClassW(&wc);
        let hwnd = CreateWindowExW(WINDOW_EX_STYLE(0), w!("rex3d"), w!("rex3d"), WS_POPUP | WS_VISIBLE, 0, 0, w_ as i32, h_ as i32, None, None, None, None)?;
        let sd = DXGI_SWAP_CHAIN_DESC { BufferDesc: DXGI_MODE_DESC { Width: w_, Height: h_, Format: DXGI_FORMAT_R8G8B8A8_UNORM, ..Default::default() }, SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 }, BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT, BufferCount: 1, OutputWindow: hwnd, Windowed: BOOL(1), SwapEffect: DXGI_SWAP_EFFECT_SEQUENTIAL, Flags: 0 };
        let (mut sc, mut dev, mut ctx) = (None, None, None);
        // Como los motores: el dispositivo primero y la ventana después; «directo» usa la función que hace las dos.
        if modo == "directo" {
            let mut r = Err(E_FAIL.into());
            for t in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] { r = D3D11CreateDeviceAndSwapChain(None, t, HMODULE::default(), D3D11_CREATE_DEVICE_FLAG(0), None, D3D11_SDK_VERSION, Some(&sd), Some(&mut sc), Some(&mut dev), None, Some(&mut ctx)); if r.is_ok() { break; } }
            r?;
        } else {
            for t in [D3D_DRIVER_TYPE_HARDWARE, D3D_DRIVER_TYPE_WARP] { if D3D11CreateDevice(None, t, HMODULE::default(), D3D11_CREATE_DEVICE_FLAG(0), None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut ctx)).is_ok() { break; } }
            let f: IDXGIFactory = dev.as_ref().unwrap().cast::<IDXGIDevice>()?.GetAdapter()?.GetParent()?;
            f.CreateSwapChain(dev.as_ref().unwrap(), &sd, &mut sc).ok()?;
        }
        let (sc, dev, ctx) = (sc.unwrap(), dev.unwrap(), ctx.unwrap());
        let compilar = |f, p| { let (mut b, mut e) = (None, None); D3DCompile(HLSL.as_ptr() as *const c_void, HLSL.len(), None, None, None, f, p, 0, 0, &mut b, Some(&mut e)).expect("sombra"); let b = b.unwrap(); std::slice::from_raw_parts(b.GetBufferPointer() as *const u8, b.GetBufferSize()).to_vec() };
        let (bvs, bvp) = (compilar(s!("vs"), s!("vs_4_0")), compilar(s!("vp"), s!("vs_4_0")));
        let (mut vs, mut vp, mut ps, mut pp, mut pc, mut capa) = (None, None, None, None, None, None);
        dev.CreateVertexShader(&bvs, None, Some(&mut vs))?; dev.CreateVertexShader(&bvp, None, Some(&mut vp))?;
        dev.CreatePixelShader(&compilar(s!("ps"), s!("ps_4_0")), None, Some(&mut ps))?; dev.CreatePixelShader(&compilar(s!("pp"), s!("ps_4_0")), None, Some(&mut pp))?; dev.CreatePixelShader(&compilar(s!("pc"), s!("ps_4_0")), None, Some(&mut pc))?;
        let e = |n, f, o| D3D11_INPUT_ELEMENT_DESC { SemanticName: n, Format: f, AlignedByteOffset: o, InputSlotClass: D3D11_INPUT_PER_VERTEX_DATA, ..Default::default() };
        dev.CreateInputLayout(&[e(s!("POSITION"), DXGI_FORMAT_R32G32B32_FLOAT, 0), e(s!("NORMAL"), DXGI_FORMAT_R32G32B32_FLOAT, 12), e(s!("COLOR"), DXGI_FORMAT_R32G32B32A32_FLOAT, 24)], &bvs, Some(&mut capa))?;

        let (g, r, ve) = ([0.8, 0.78, 0.74, 0.0], [0.75, 0.16, 0.12, 1.0], [0.14, 0.6, 0.2, 1.0]);
        let (mut v, mut trozos) = (vec![], vec![0]);
        cuadro(&mut v, [[-4., 0., -1.], [4., 0., -1.], [4., 0., 8.], [-4., 0., 8.]], [0., 1., 0.], g); trozos.push(v.len());
        cuadro(&mut v, [[-4., 0., 8.], [4., 0., 8.], [4., 5., 8.], [-4., 5., 8.]], [0., 0., -1.], g); trozos.push(v.len());
        cuadro(&mut v, [[-4., 0., -1.], [-4., 0., 8.], [-4., 5., 8.], [-4., 5., -1.]], [1., 0., 0.], r); cuadro(&mut v, [[4., 0., -1.], [4., 0., 8.], [4., 5., 8.], [4., 5., -1.]], [-1., 0., 0.], ve); trozos.push(v.len());
        caja(&mut v, [-2.6, 0., 5.0], [-0.8, 2.8, 6.4], [0.8, 0.8, 0.78, 1.0]); trozos.push(v.len());
        caja(&mut v, [1.0, 0., 4.0], [2.4, 1.2, 5.2], [0.2, 0.35, 0.9, 1.0]); trozos.push(v.len());
        bola(&mut v, [1.7, 1.75, 4.6], 0.55, [0.95, 0.55, 0.15, 1.0]); bola(&mut v, [-0.1, 0.5, 3.6], 0.5, [0.85, 0.85, 0.82, 1.0]); trozos.push(v.len());
        bola(&mut v, [-3.2, 1.6, 4.2], 0.35, [1.3, 1.25, 0.9, 1.0]); trozos.push(v.len());
        let arma = v.len(); caja(&mut v, [0.5, 0.9, 0.4], [0.7, 1.05, 1.0], [0.3, 0.3, 0.3, 1.0]);
        let plano = v.len();
        cuadro(&mut v, [[-1., -1., 0.], [1., -1., 0.], [1., 1., 0.], [-1., 1., 0.]], [0.; 3], [1.; 4]);
        for (x, c) in [(-0.95, [0.1, 0.1, 0.1, 1.0]), (-0.94, [0.2, 0.8, 0.2, 1.0])] { let k = if c[1] > 0.5 { 0.01 } else { 0.0 }; cuadro(&mut v, [[x, 0.84 + k, 0.], [-0.5 - k, 0.84 + k, 0.], [-0.5 - k, 0.94 - k, 0.], [x, 0.94 - k, 0.]], [0.; 3], c); }
        cuadro(&mut v, [[0.55, -0.9, 0.], [0.95, -0.9, 0.], [0.95, -0.7, 0.], [0.55, -0.7, 0.]], [0.; 3], [0.88, 0.88, 0.88, 1.0]);
        let (mut vb, mut cb) = (None, None);
        dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: (v.len() * 40) as u32, Usage: D3D11_USAGE_IMMUTABLE, BindFlags: D3D11_BIND_VERTEX_BUFFER.0 as u32, ..Default::default() }, Some(&D3D11_SUBRESOURCE_DATA { pSysMem: v.as_ptr() as *const c_void, ..Default::default() }), Some(&mut vb))?;
        dev.CreateBuffer(&D3D11_BUFFER_DESC { ByteWidth: 32, Usage: D3D11_USAGE_DEFAULT, BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32, ..Default::default() }, None, Some(&mut cb))?;

        let ms = if modo == "muestras" { 4 } else { 1 };
        let reves = modo == "reves";
        let td = |f, b: D3D11_BIND_FLAG, c| D3D11_TEXTURE2D_DESC { Width: w_, Height: h_, MipLevels: 1, ArraySize: 1, Format: f, SampleDesc: DXGI_SAMPLE_DESC { Count: c, Quality: 0 }, Usage: D3D11_USAGE_DEFAULT, BindFlags: b.0 as u32, CPUAccessFlags: 0, MiscFlags: 0 };
        let tex = |d: D3D11_TEXTURE2D_DESC| { let mut t = None; dev.CreateTexture2D(&d, None, Some(&mut t)).map(|_| t.unwrap()) };
        let bb: ID3D11Texture2D = sc.GetBuffer(0)?;
        let (rgba, pinta) = (DXGI_FORMAT_R8G8B8A8_UNORM, D3D11_BIND_FLAG(D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0));
        let (zt, aparte, res) = (tex(td(if reves { DXGI_FORMAT_D32_FLOAT } else { DXGI_FORMAT_D24_UNORM_S8_UINT }, D3D11_BIND_DEPTH_STENCIL, ms))?, tex(td(rgba, D3D11_BIND_RENDER_TARGET, ms))?, tex(td(rgba, pinta, 1))?);
        let rtv = |t: &ID3D11Texture2D| { let mut r = None; dev.CreateRenderTargetView(t, None, Some(&mut r)).map(|_| r) };
        let (rb, ra) = (rtv(&bb)?, rtv(&aparte)?);
        let (mut dsv, mut srv) = (None, None);
        dev.CreateDepthStencilView(&zt, None, Some(&mut dsv))?; dev.CreateShaderResourceView(&res, None, Some(&mut srv))?;
        let ds = |si: bool| { let mut s = None; dev.CreateDepthStencilState(&D3D11_DEPTH_STENCIL_DESC { DepthEnable: BOOL(si as i32), DepthWriteMask: D3D11_DEPTH_WRITE_MASK_ALL, DepthFunc: if reves { D3D11_COMPARISON_GREATER_EQUAL } else { D3D11_COMPARISON_LESS_EQUAL }, ..Default::default() }, Some(&mut s)).map(|_| s) };
        let mut rs = None; dev.CreateRasterizerState(&D3D11_RASTERIZER_DESC { FillMode: D3D11_FILL_SOLID, CullMode: D3D11_CULL_NONE, DepthClipEnable: BOOL(1), MultisampleEnable: BOOL(1), ..Default::default() }, Some(&mut rs))?;
        let (con, sin) = (ds(true)?, ds(false)?);
        let directo = ctx;
        let mut otro = None;
        if modo == "diferido" { dev.CreateDeferredContext(0, Some(&mut otro))?; }
        let ctx = otro.clone().unwrap_or_else(|| directo.clone());
        // Cerca 0,1 y lejos 100.
        let (nz, fz) = (0.1f32, 100f32);
        let (pz, pw) = if reves { (0.0, nz) } else { (fz / (fz - nz), -nz * fz / (fz - nz)) };
        let ang = 0.22f32;
        let u: [f32; 8] = [ang.cos(), ang.sin(), 2.3, -1.6, 1.0 / 0.5625 * 9.0 / 16.0, 1.0 / 0.5625, pz, pw];
        let t0 = std::time::Instant::now();
        let mut n = 0u32;
        while t0.elapsed().as_secs_f32() < seg {
            let mut ms_ = MSG::default();
            while PeekMessageW(&mut ms_, None, 0, 0, PM_REMOVE).as_bool() { let _ = TranslateMessage(&ms_); DispatchMessageW(&ms_); }
            ctx.UpdateSubresource(cb.as_ref().unwrap(), 0, None, u.as_ptr() as *const c_void, 0, 0);
            let fuera = matches!(modo, "copia" | "muestras");
            let blanco = if fuera { &ra } else { &rb };
            // «unavez»: hay motores que solo la ponen al empezar.
            if modo != "unavez" || n == 0 { ctx.OMSetRenderTargets(Some(&[blanco.clone()]), dsv.as_ref()); }
            ctx.ClearRenderTargetView(blanco.as_ref().unwrap(), &[0.45, 0.65, 0.9, 1.0]);
            ctx.ClearDepthStencilView(dsv.as_ref().unwrap(), D3D11_CLEAR_DEPTH.0 as u32, if reves { 0.0 } else { 1.0 }, 0);
            ctx.RSSetViewports(Some(&[D3D11_VIEWPORT { TopLeftX: 0., TopLeftY: 0., Width: w_ as f32, Height: h_ as f32, MinDepth: 0., MaxDepth: 1. }]));
            ctx.RSSetState(rs.as_ref());
            ctx.IASetInputLayout(capa.as_ref());
            ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
            ctx.IASetVertexBuffers(0, 1, Some(&vb), Some(&40), Some(&0));
            ctx.VSSetConstantBuffers(0, Some(&[cb.clone()]));
            ctx.VSSetShader(vs.as_ref(), None); ctx.PSSetShader(ps.as_ref(), None);
            // «cielo»: lo primero que dibujan muchos juegos es plano y no es la escena.
            if modo == "cielo" { ctx.OMSetDepthStencilState(sin.as_ref(), 0); for _ in 0..6 { ctx.Draw((trozos[1] - trozos[0]) as u32, trozos[0] as u32); } }
            ctx.OMSetDepthStencilState(con.as_ref(), 0);
            if modo != "plano" { for t in trozos.windows(2) { ctx.Draw((t[1] - t[0]) as u32, t[0] as u32); } }
            if modo == "arma" { ctx.ClearDepthStencilView(dsv.as_ref().unwrap(), D3D11_CLEAR_DEPTH.0 as u32, 1.0, 0); ctx.Draw((plano - arma) as u32, arma as u32); }
            ctx.VSSetShader(vp.as_ref(), None);
            ctx.OMSetDepthStencilState(sin.as_ref(), 0);
            if fuera {
                if ms > 1 { ctx.ResolveSubresource(&res, 0, &aparte, 0, rgba) } else { ctx.CopyResource(&res, &aparte) }
                ctx.OMSetRenderTargets(Some(&[rb.clone()]), None);
                ctx.PSSetShaderResources(0, Some(&[srv.clone()]));
                ctx.PSSetShader(pc.as_ref(), None);
                ctx.Draw(6, plano as u32);
                ctx.PSSetShaderResources(0, Some(&[None]));
            }
            if modo != "sinmarcas" { ctx.PSSetShader(pp.as_ref(), None); for i in 1..4 { ctx.Draw(6, (plano + i * 6) as u32); } }
            if otro.is_some() { let mut l = None; ctx.FinishCommandList(false, Some(&mut l))?; directo.ExecuteCommandList(l.as_ref(), false); }
            sc.Present(0, DXGI_PRESENT(0)).ok()?;
            n += 1;
        }
        let ctx = directo;
        let lee = tex(D3D11_TEXTURE2D_DESC { Usage: D3D11_USAGE_STAGING, CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32, ..td(rgba, D3D11_BIND_FLAG(0), 1) })?;
        ctx.CopyResource(&lee, &bb);
        let mut m = D3D11_MAPPED_SUBRESOURCE::default();
        ctx.Map(&lee, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
        let mut b = format!("P6 {w_} {h_} 255\n").into_bytes();
        for y in 0..h_ as usize { for x in 0..w_ as usize { b.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add(y * m.RowPitch as usize + x * 4), 3)); } }
        ctx.Unmap(&lee, 0);
        std::fs::write(&a[1], b).unwrap();
        println!("{modo}: {n} cuadros en {seg} s");
    }
    Ok(())
}
