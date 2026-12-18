// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! CAZU v0.35: ayudante con permiso de administrador para el perfil «Extremo» del acelerador.
//!
//! Es el mismo REX.exe abierto con `--rex-admin <pid> <acciones>` y el aviso UAC de Windows.
//! Vive mientras vive el juego y, al cerrarse este, lo deja todo como estaba (aunque REX
//! se haya cerrado antes). Solo hace lo de esta lista fija:
//! - servicios: pausa Windows Search, SysMain y Optimización de distribución. Se PARAN, no se
//!   desactivan: al terminar se vuelven a iniciar, y si el PC se reinicia vuelven solos.
//! - ram: vacía la lista de espera de la RAM solo cuando queda poca libre (al empezar y cada 2 min).
//! - prioridad: prioridad «Alta» para el juego (nunca «Tiempo real», que congela el PC).
//! - cpu (v0.36): el procesador no baja de velocidad ni aparca núcleos mientras juegas
//!   (estado mínimo 100 % y núcleos mínimos 100 % en el plan activo). Se devuelve al cerrar.
//! - ram (v0.36): además vacía la RAM en espera una vez al empezar, para que el juego cargue
//!   con toda la memoria libre.
//!
//! No acepta rutas ni comandos libres, no tiene comando Tauri (el teléfono no lo puede pedir)
//! y no toca el antivirus ni la integridad de memoria: eso solo se avisa (optimizar.rs).

use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use std::os::windows::process::CommandExt;
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, LUID, WAIT_TIMEOUT};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcess, OpenProcessToken, SetPriorityClass, WaitForSingleObject, HIGH_PRIORITY_CLASS, INFINITE,
    PROCESS_SET_INFORMATION, PROCESS_SYNCHRONIZE,
};
use windows_sys::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

/// Lo único que el ayudante sabe hacer.
pub const ACCIONES: &[&str] = &["servicios", "ram", "prioridad", "cpu"];
/// Ajustes del procesador que se suben a 100 (alias de powercfg).
const CPU: &[&str] = &["PROCTHROTTLEMIN", "CPMINCORES"];
/// Servicios que se pausan mientras juegas (si estaban encendidos).
const SERVICIOS: &[&str] = &["WSearch", "SysMain", "DoSvc"];
const SIN_VENTANA: u32 = 0x0800_0000;
/// Hay un ayudante trabajando (uno a la vez, para que no se pisen).
static ACTIVO: AtomicBool = AtomicBool::new(false);

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

// ───────────── Lado de REX (sin administrador) ─────────────

/// Abre el ayudante con el aviso UAC. No espera al juego: el ayudante lo vigila solo.
pub fn lanzar(pid: u32) -> Result<(), String> {
    if ACTIVO.swap(true, Ordering::SeqCst) {
        return Err("el ayudante ya está trabajando para otro juego".into());
    }
    let r = abrir(pid);
    if r.is_err() {
        ACTIVO.store(false, Ordering::SeqCst);
    }
    r
}

fn abrir(pid: u32) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (verbo, archivo) = (w("runas"), w(&exe.to_string_lossy()));
    let params = w(&format!("--rex-admin {pid} {}", ACCIONES.join(",")));
    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS;
        info.lpVerb = verbo.as_ptr();
        info.lpFile = archivo.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_HIDE;
        if ShellExecuteExW(&mut info) == 0 {
            return Err(match GetLastError() {
                1223 => "no diste el permiso de administrador".into(), // ERROR_CANCELLED
                e => format!("Windows no dejó abrir el ayudante (error {e})"),
            });
        }
        let h = info.hProcess as usize;
        std::thread::spawn(move || {
            if h != 0 {
                WaitForSingleObject(h as HANDLE, INFINITE);
                CloseHandle(h as HANDLE);
            }
            ACTIVO.store(false, Ordering::SeqCst);
        });
    }
    Ok(())
}

// ───────────── Lado del ayudante (con administrador) ─────────────

/// Llamada desde main.rs antes de abrir la ventana. `None` = no es el ayudante.
pub fn desde_args() -> Option<i32> {
    let a: Vec<String> = std::env::args().collect();
    (a.get(1).map(String::as_str) == Some("--rex-admin")).then(|| trabajar(&a[2..]).unwrap_or(2))
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Antes {
    servicios: Vec<String>,
    /// (plan de energía, [(ajuste, valor con cargador, valor con batería)])
    #[serde(default)]
    cpu: Option<(String, Vec<(String, u32, u32)>)>,
}

/// %ProgramData%\REX\admin_antes.json: lo que hay que devolver si el ayudante muere a mitad.
fn ruta_antes() -> Option<PathBuf> {
    let d = PathBuf::from(std::env::var_os("ProgramData")?).join("REX");
    std::fs::create_dir_all(&d).ok()?;
    Some(d.join("admin_antes.json"))
}

fn trabajar(args: &[String]) -> Option<i32> {
    let pid: u32 = args.first()?.parse().ok()?;
    let acciones: Vec<&str> = args.get(1)?.split(',').filter(|x| ACCIONES.contains(x)).collect();
    let ruta = ruta_antes()?;
    volver(&ruta); // restos de una vez anterior que no terminó bien
    let juego = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    if juego.is_null() {
        return Some(1); // el juego ya se cerró
    }
    let mut antes = Antes::default();
    if acciones.contains(&"servicios") {
        for s in SERVICIOS {
            if corriendo(s) && sc(&["stop", s]).is_some() {
                antes.servicios.push(s.to_string());
            }
        }
    }
    if acciones.contains(&"cpu") {
        antes.cpu = cpu_a_tope();
    }
    let _ = std::fs::write(&ruta, serde_json::to_vec(&antes).unwrap_or_default());
    if acciones.contains(&"prioridad") {
        prioridad_alta(pid);
    }
    let ram = acciones.contains(&"ram") && privilegio("SeProfileSingleProcessPrivilege");
    if ram {
        purgar_espera(); // una vez al empezar: el juego carga con toda la RAM libre
    }
    loop {
        if ram && poca_ram() {
            purgar_espera();
        }
        // Cada 2 minutos mira la RAM; termina en cuanto se cierra el juego.
        if unsafe { WaitForSingleObject(juego, 120_000) } != WAIT_TIMEOUT {
            break;
        }
    }
    unsafe { CloseHandle(juego) };
    volver(&ruta);
    Some(0)
}

/// Vuelve a iniciar los servicios que se pausaron y borra el archivo.
fn volver(ruta: &PathBuf) {
    let Ok(b) = std::fs::read(ruta) else { return };
    let antes: Antes = serde_json::from_slice(&b).unwrap_or_default();
    for s in antes.servicios.iter().filter(|s| SERVICIOS.contains(&s.as_str())) {
        let _ = sc(&["start", s]);
    }
    if let Some((plan, ajustes)) = &antes.cpu {
        for (a, ac, dc) in ajustes.iter().filter(|(a, ..)| CPU.contains(&a.as_str())) {
            poner_cpu(plan, a, *ac, *dc);
        }
        let _ = powercfg(&["/setactive", plan]);
    }
    let _ = std::fs::remove_file(ruta);
}

fn powercfg(args: &[&str]) -> Option<String> {
    let o = Command::new("powercfg.exe").args(args).creation_flags(SIN_VENTANA).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}
/// Valor actual (con cargador, con batería). `/qh` también muestra los ajustes ocultos;
/// los dos últimos «0x…» de la salida son esos valores, en cualquier idioma de Windows.
fn valor_cpu(plan: &str, ajuste: &str) -> Option<(u32, u32)> {
    let t = powercfg(&["/qh", plan, "SUB_PROCESSOR", ajuste])?;
    let v: Vec<u32> = t
        .split_whitespace()
        .filter_map(|w| u32::from_str_radix(w.strip_prefix("0x")?, 16).ok())
        .collect();
    (v.len() >= 2).then(|| (v[v.len() - 2], v[v.len() - 1]))
}
fn poner_cpu(plan: &str, ajuste: &str, ac: u32, dc: u32) -> bool {
    let ac_ok = powercfg(&["/setacvalueindex", plan, "SUB_PROCESSOR", ajuste, &ac.to_string()]).is_some();
    let dc_ok = powercfg(&["/setdcvalueindex", plan, "SUB_PROCESSOR", ajuste, &dc.to_string()]).is_some();
    ac_ok && dc_ok
}
/// Sube los ajustes del procesador a 100 en el plan activo y devuelve lo de antes.
fn cpu_a_tope() -> Option<(String, Vec<(String, u32, u32)>)> {
    let texto = powercfg(&["/getactivescheme"])?;
    let plan = texto.split_whitespace().find(|p| p.len() == 36 && p.matches('-').count() == 4)?.to_string();
    let mut hecho = Vec::new();
    for a in CPU {
        if let Some((ac, dc)) = valor_cpu(&plan, a) {
            if poner_cpu(&plan, a, 100, 100) {
                hecho.push((a.to_string(), ac, dc));
            }
        }
    }
    let _ = powercfg(&["/setactive", &plan]); // aplica los valores nuevos
    (!hecho.is_empty()).then_some((plan, hecho))
}

fn sc(args: &[&str]) -> Option<String> {
    let o = Command::new("sc.exe").args(args).creation_flags(SIN_VENTANA).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}
/// `sc query` escribe «STATE : 4 RUNNING» (el número sale igual en Windows en español).
fn corriendo(servicio: &str) -> bool {
    sc(&["query", servicio]).is_some_and(|t| t.contains("RUNNING") || t.contains(": 4 "))
}

fn prioridad_alta(pid: u32) -> bool {
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = SetPriorityClass(h, HIGH_PRIORITY_CLASS) != 0;
        CloseHandle(h);
        ok
    }
}

fn privilegio(nombre: &str) -> bool {
    unsafe {
        let mut tok: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut tok) == 0 {
            return false;
        }
        let mut luid = LUID { LowPart: 0, HighPart: 0 };
        let n = w(nombre);
        let mut ok = LookupPrivilegeValueW(std::ptr::null(), n.as_ptr(), &mut luid) != 0;
        if ok {
            let tp = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }],
            };
            ok = AdjustTokenPrivileges(tok, 0, &tp, 0, std::ptr::null_mut(), std::ptr::null_mut()) != 0
                && GetLastError() == 0;
        }
        CloseHandle(tok);
        ok
    }
}

type NtSistema = unsafe extern "system" fn(u32, *mut core::ffi::c_void, u32) -> i32;
const SYSTEM_MEMORY_LIST_INFORMATION: u32 = 80;

fn nt(nombre: &[u8]) -> Option<NtSistema> {
    unsafe {
        let h = GetModuleHandleW(w("ntdll.dll").as_ptr());
        if h.is_null() {
            return None;
        }
        GetProcAddress(h, nombre.as_ptr()).map(|f| std::mem::transmute(f))
    }
}

/// Menos del 10 % de la RAM está libre de verdad (sin contar la lista de espera), como ISLC.
fn poca_ram() -> bool {
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    if unsafe { GlobalMemoryStatusEx(&mut m) } == 0 || m.ullTotalPhys == 0 {
        return false;
    }
    // SYSTEM_MEMORY_LIST_INFORMATION: ZeroPageCount, FreePageCount, … (ULONG_PTR, páginas de 4 KB)
    let mut info = [0usize; 64];
    let libres = nt(b"NtQuerySystemInformation\0").and_then(|f| {
        let tam = std::mem::size_of_val(&info) as u32;
        (unsafe { f(SYSTEM_MEMORY_LIST_INFORMATION, info.as_mut_ptr().cast(), tam) } >= 0)
            .then(|| (info[0] + info[1]) as u64 * 4096)
    });
    match libres {
        Some(b) => b * 10 < m.ullTotalPhys,
        None => m.dwMemoryLoad >= 90,
    }
}

/// MemoryPurgeStandbyList: Windows suelta la caché de archivos en espera (no cierra nada).
fn purgar_espera() -> bool {
    let Some(f) = nt(b"NtSetSystemInformation\0") else { return false };
    let mut orden: u32 = 4; // MemoryPurgeStandbyList
    unsafe { f(SYSTEM_MEMORY_LIST_INFORMATION, (&mut orden as *mut u32).cast(), 4) >= 0 }
}
