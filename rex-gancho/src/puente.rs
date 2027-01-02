//! Las funciones que exporta la d3d11.dll de Windows. Todas van a la verdadera; en las dos que
//! crean el dispositivo se aprovecha para poner el gancho.
use crate::{gancho, luz};
use std::ffi::{c_char, c_void};
use std::sync::OnceLock;
use windows::core::{s, HRESULT, PCSTR, PCWSTR};
use windows::Win32::Foundation::HMODULE;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;

fn verdadera() -> HMODULE {
    static M: OnceLock<usize> = OnceLock::new();
    HMODULE(*M.get_or_init(|| unsafe {
        let mut b = [0u16; 300];
        let n = GetSystemDirectoryW(Some(&mut b[..260])) as usize;
        for (i, c) in "\\d3d11.dll".encode_utf16().enumerate() { b[n + i] = c; }
        LoadLibraryW(PCWSTR(b.as_ptr())).map(|m| m.0 as usize).unwrap_or(0)
    }) as *mut c_void)
}

fn buscar(n: PCSTR) -> *const c_void {
    let m = verdadera();
    if m.0.is_null() { return std::ptr::null(); }
    unsafe { GetProcAddress(m, n).map_or(std::ptr::null(), |f| f as *const c_void) }
}

const E_FAIL: HRESULT = HRESULT(0x80004005u32 as i32);
/// D3D11_CREATE_DEVICE_SINGLETHREADED: se quita, porque REX crea las imágenes en otro hilo.
const UN_HILO: u32 = 1;

type Crear = unsafe extern "system" fn(*mut c_void, i32, *mut c_void, u32, *const i32, u32, u32, *mut *mut c_void, *mut i32, *mut *mut c_void) -> HRESULT;
type CrearCadena = unsafe extern "system" fn(*mut c_void, i32, *mut c_void, u32, *const i32, u32, u32, *const c_void, *mut *mut c_void, *mut *mut c_void, *mut i32, *mut *mut c_void) -> HRESULT;

#[no_mangle]
pub unsafe extern "system" fn D3D11CreateDevice(a: *mut c_void, tipo: i32, soft: *mut c_void, flags: u32, fl: *const i32, nfl: u32, sdk: u32, dev: *mut *mut c_void, nivel: *mut i32, ctx: *mut *mut c_void) -> HRESULT {
    let f = buscar(s!("D3D11CreateDevice"));
    if f.is_null() { return E_FAIL; }
    let f: Crear = std::mem::transmute(f);
    let flags = if gancho::activo() { flags & !UN_HILO } else { flags };
    let r = f(a, tipo, soft, flags, fl, nfl, sdk, dev, nivel, ctx);
    if r.is_ok() && !dev.is_null() { luz::poner(*dev); gancho::poner(*dev); }
    r
}

#[no_mangle]
pub unsafe extern "system" fn D3D11CreateDeviceAndSwapChain(a: *mut c_void, tipo: i32, soft: *mut c_void, flags: u32, fl: *const i32, nfl: u32, sdk: u32, desc: *const c_void, sc: *mut *mut c_void, dev: *mut *mut c_void, nivel: *mut i32, ctx: *mut *mut c_void) -> HRESULT {
    let f = buscar(s!("D3D11CreateDeviceAndSwapChain"));
    if f.is_null() { return E_FAIL; }
    let f: CrearCadena = std::mem::transmute(f);
    let flags = if gancho::activo() { flags & !UN_HILO } else { flags };
    let r = f(a, tipo, soft, flags, fl, nfl, sdk, desc, sc, dev, nivel, ctx);
    if r.is_ok() && !dev.is_null() { luz::poner(*dev); gancho::poner(*dev); }
    if r.is_ok() && !sc.is_null() && !(*sc).is_null() { luz::mirar_cadena(*sc); }
    r
}

/// Las demás no se miran: un salto directo a la de Windows, sin saber qué reciben.
#[no_mangle]
unsafe extern "C" fn rex_gancho_buscar(n: *const c_char) -> *const c_void {
    let p = buscar(PCSTR(n as *const u8));
    if p.is_null() { no_esta as *const c_void } else { p }
}
unsafe extern "C" fn no_esta() -> i32 { E_FAIL.0 }

macro_rules! pasar {
    ($($f:ident)*) => { $(
        #[cfg(target_arch = "x86_64")]
        #[unsafe(naked)]
        #[no_mangle]
        pub unsafe extern "system" fn $f() {
            core::arch::naked_asm!(
                "push rcx", "push rdx", "push r8", "push r9", "sub rsp, 40",
                "lea rcx, [rip + {n}]", "call {b}",
                "add rsp, 40", "pop r9", "pop r8", "pop rdx", "pop rcx", "jmp rax",
                n = sym nombres::$f, b = sym rex_gancho_buscar)
        }
        #[cfg(target_arch = "x86")]
        #[unsafe(naked)]
        #[no_mangle]
        pub unsafe extern "C" fn $f() {
            core::arch::naked_asm!("pushl ${n}", "calll {b}", "addl $4, %esp", "jmpl *%eax",
                n = sym nombres::$f, b = sym rex_gancho_buscar, options(att_syntax))
        }
    )*
        #[allow(non_upper_case_globals)]
        mod nombres { $( pub static $f: [u8; stringify!($f).len() + 1] = {
            let (mut r, s, mut i) = ([0u8; stringify!($f).len() + 1], stringify!($f).as_bytes(), 0);
            while i < s.len() { r[i] = s[i]; i += 1; }
            r
        }; )* }
    };
}
pasar! {
    D3D11CoreCreateDevice D3D11CoreCreateLayeredDevice D3D11CoreGetLayeredDeviceSize D3D11CoreRegisterLayers
    D3D11On12CreateDevice CreateDirect3D11DeviceFromDXGIDevice CreateDirect3D11SurfaceFromDXGISurface
    D3DPerformance_BeginEvent D3DPerformance_EndEvent D3DPerformance_GetStatus D3DPerformance_SetMarker
    EnableFeatureLevelUpgrade OpenAdapter10 OpenAdapter10_2
}
