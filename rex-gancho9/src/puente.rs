//! Las funciones que exporta la d3d9.dll de Windows. Todas van a la verdadera; en las dos que
//! crean el objeto de DirectX se aprovecha para poner el gancho.
use crate::gancho;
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
        for (i, c) in "\\d3d9.dll".encode_utf16().enumerate() { b[n + i] = c; }
        LoadLibraryW(PCWSTR(b.as_ptr())).map(|m| m.0 as usize).unwrap_or(0)
    }) as *mut c_void)
}

fn buscar(n: PCSTR) -> *const c_void {
    let m = verdadera();
    if m.0.is_null() { return std::ptr::null(); }
    unsafe { GetProcAddress(m, n).map_or(std::ptr::null(), |f| f as *const c_void) }
}

const E_FAIL: HRESULT = HRESULT(0x80004005u32 as i32);

#[no_mangle]
pub unsafe extern "system" fn Direct3DCreate9(sdk: u32) -> *mut c_void {
    let f = buscar(s!("Direct3DCreate9"));
    if f.is_null() { return std::ptr::null_mut(); }
    let f: unsafe extern "system" fn(u32) -> *mut c_void = std::mem::transmute(f);
    let d = f(sdk);
    if !d.is_null() { gancho::fabrica(d, false); }
    d
}

#[no_mangle]
pub unsafe extern "system" fn Direct3DCreate9Ex(sdk: u32, d: *mut *mut c_void) -> HRESULT {
    let f = buscar(s!("Direct3DCreate9Ex"));
    if f.is_null() { return E_FAIL; }
    let f: unsafe extern "system" fn(u32, *mut *mut c_void) -> HRESULT = std::mem::transmute(f);
    let r = f(sdk, d);
    if r.is_ok() && !d.is_null() && !(*d).is_null() { gancho::fabrica(*d, true); }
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
    D3DPERF_BeginEvent D3DPERF_EndEvent D3DPERF_GetStatus D3DPERF_QueryRepeatFrame D3DPERF_SetMarker
    D3DPERF_SetOptions D3DPERF_SetRegion DebugSetLevel DebugSetMute Direct3DCreate9On12 Direct3DCreate9On12Ex
    Direct3DShaderValidatorCreate9 PSGPError PSGPSampleTexture
}
