// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! CAZU v0.35: ayudante con permiso de administrador para el perfil «Extremo» del acelerador.
//!
//! Es el mismo REX.exe abierto con `--rex-admin <pid> <acciones>` y el aviso UAC de Windows.
//! Vive mientras vive el juego y, al cerrarse este, lo deja todo como estaba (aunque REX
//! se haya cerrado antes). Solo hace lo de esta lista fija:
//! - servicios: pausa Windows Search y Optimización de distribución. Se PARAN, no se
//!   desactivan: al terminar se vuelven a iniciar, y si el PC se reinicia vuelven solos.
//! - ram: vacía la lista de espera de la RAM solo cuando queda poca libre (se mira cada 2 min).
//! - prioridad: prioridad «Alta» para el juego (nunca «Tiempo real», que congela el PC).
//! - cpu (v0.36): el procesador no baja de velocidad ni aparca núcleos mientras juegas
//!   (estado mínimo 100 % y núcleos mínimos 100 % en el plan activo). Se devuelve al cerrar.
//! - ram (v0.36): además vacía la RAM en espera una vez al empezar, para que el juego cargue
//!   con toda la memoria libre.
//! - cpu con gráfica integrada: lo de arriba NO se hace. Comparten los vatios, y un procesador
//!   a tope se los quita a la gráfica. Se mira cuál de los dos frena el juego y, si es la
//!   gráfica, se apaga el turbo del procesador mientras tanto (rex_monitor::reparto).
//!   Con PresentMon bajado (también en portátiles con gráfica dedicada, que comparten el calor)
//!   prueba varios repartos, mide los FPS y se queda solo con el que da más.
//!
//! No acepta comandos libres. La única ruta que recibe es la de PresentMon, y solo ejecuta una
//! copia suya en Archivos de programa si es, byte a byte, el que publicó Intel (huella). No tiene comando Tauri (el teléfono no lo puede pedir)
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
/// v0.39: «oc» = overclock suave de NVIDIA (perfil Potencia máxima, solo si el usuario lo marcó);
/// «volver» = solo deshacer lo que quedó puesto (botón «Volver a fábrica ahora»);
/// «vent» = ventiladores al máximo; «mantener» = sin juego: dura hasta que REX lo pida o se cierre;
/// «desinstalar» = lo mismo y además quita la regla del Firewall de REX y su clave de HKLM.
pub const ACCIONES: &[&str] = &["servicios", "ram", "prioridad", "cpu", "fondo", "forzar", "oc", "vent", "mantener", "volver", "desinstalar"];
/// Ajustes de energía que se ponen a tope mientras juegas: (subgrupo, alias de powercfg, valor).
/// v0.36 2ª tanda: + preferencia de energía 0 (todo rendimiento), turbo «agresivo» y sin
/// ahorro de energía en PCI Express (la gráfica dedicada no se duerme entre cuadros).
const CPU: &[(&str, &str, u32)] = &[
    ("SUB_PROCESSOR", "PROCTHROTTLEMIN", 100),
    ("SUB_PROCESSOR", "CPMINCORES", 100),
    ("SUB_PROCESSOR", "PERFEPP", 0),
    ("SUB_PROCESSOR", "PERFBOOSTMODE", 2),
    ("SUB_PCIEXPRESS", "ASPM", 0),
];
/// Lo único que se toca del procesador si la gráfica es integrada (0 = sin turbo).
const TURBO: (&str, &str) = ("SUB_PROCESSOR", "PERFBOOSTMODE");
/// Servicios de segundo plano que Windows no necesita para jugar (acción «fondo», el usuario
/// lo aceptó antes): telemetría, informes de errores, mapas, actualizadores de Edge, Google y Adobe.
const SERVICIOS_FONDO: &[&str] = &[
    "DiagTrack", "WerSvc", "PcaSvc", "MapsBroker", "WMPNetworkSvc", "Fax", "edgeupdate", "edgeupdatem",
    "gupdate", "gupdatem", "AdobeARMservice", "ClickToRunSvc",
];
/// Servicios que se pausan mientras juegas (si estaban encendidos).
// SysMain ya no se para: sin él las apps abren más lento y al volver a encenderse
// trabaja el disco varios minutos. Se sigue aceptando al volver (por si quedó de una versión vieja).
const SERVICIOS: &[&str] = &["WSearch", "DoSvc"];
const SIN_VENTANA: u32 = 0x0800_0000;
/// Hay un ayudante trabajando (uno a la vez, para que no se pisen).
static ACTIVO: AtomicBool = AtomicBool::new(false);

fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

// ───────────── Lado de REX (sin administrador) ─────────────

/// Abre el ayudante con el aviso UAC. No espera al juego: el ayudante lo vigila solo.
/// `fondo`: programas de segundo plano (exe de modo_juego::FONDO) que el usuario marcó para
/// cerrar; vacío = ninguno. `forzar`: si no se cierran por las buenas, terminarlos.
pub fn lanzar(pid: u32, fondo: &[String], forzar: bool, oc: bool, vent: bool, presentmon: Option<PathBuf>) -> Result<(), String> {
    if en_marcha() || ACTIVO.swap(true, Ordering::SeqCst) {
        return Err("el ayudante ya está trabajando para otro juego".into());
    }
    let r = abrir(pid, fondo, forzar, oc, vent, presentmon);
    if r.is_err() {
        ACTIVO.store(false, Ordering::SeqCst);
    }
    r
}

fn abrir(pid: u32, fondo: &[String], forzar: bool, oc: bool, vent: bool, presentmon: Option<PathBuf>) -> Result<(), String> {
    // Los programas van como números de la lista FONDO (sin espacios ni rutas que inventar).
    let elegidos: Vec<String> = crate::modo_juego::FONDO
        .iter()
        .enumerate()
        .filter(|(_, (e, _))| fondo.iter().any(|f| f.eq_ignore_ascii_case(e)))
        .map(|(i, _)| i.to_string())
        .collect();
    let hay = !elegidos.is_empty();
    let acciones: Vec<&str> =
        ACCIONES.iter().copied().filter(|a| match *a { "fondo" => hay, "forzar" => hay && forzar, "oc" => oc, "vent" => vent, "mantener" | "volver" | "desinstalar" => false, _ => true }).collect();
    // En hexadecimal: sin espacios ni comillas que puedan colar otro argumento.
    let pm = presentmon
        .filter(|p| p.is_file())
        .and_then(|p| p.to_str().map(|t| t.bytes().map(|b| format!("{b:02x}")).collect::<String>()))
        .unwrap_or_else(|| "-".into());
    let h = ejecutar(&format!("--rex-admin {pid} {} {} {pm}", acciones.join(","), if hay { elegidos.join(",") } else { "-".into() }))?;
    std::thread::spawn(move || {
        if h != 0 {
            unsafe {
                WaitForSingleObject(h as HANDLE, INFINITE);
                CloseHandle(h as HANDLE);
            }
        }
        ACTIVO.store(false, Ordering::SeqCst);
    });
    Ok(())
}

/// Avisos entre REX y el ayudante cuando se mantiene todo al máximo sin juego.
const SOLTAR: &str = r"Local\CAZU-REX-soltar";
const LISTO: &str = r"Local\CAZU-REX-listo";

/// Ayudante que mantiene el equipo al máximo hasta `soltar` (o hasta que REX se cierre).
pub struct Mantenido {
    ayudante: HANDLE,
    soltar: HANDLE,
    listo: HANDLE,
}
// Son identificadores de Windows: se pueden usar desde cualquier hilo.
unsafe impl Send for Mantenido {}
unsafe impl Sync for Mantenido {}
impl Drop for Mantenido {
    fn drop(&mut self) {
        for h in [self.ayudante, self.soltar, self.listo] {
            if !h.is_null() {
                unsafe { CloseHandle(h) };
            }
        }
    }
}
impl Mantenido {
    /// Pide el permiso y espera a que esté puesto. `acciones`: «cpu», «oc» y «vent».
    pub fn nuevo(acciones: &[&str]) -> Result<Mantenido, String> {
        use windows_sys::Win32::System::Threading::{CreateEventW, WaitForMultipleObjects};
        if en_marcha() || ACTIVO.swap(true, Ordering::SeqCst) {
            return Err("El ayudante de REX ya está trabajando para un juego abierto".into());
        }
        let mut m = Mantenido { ayudante: std::ptr::null_mut(), soltar: std::ptr::null_mut(), listo: std::ptr::null_mut() };
        let r = (|| {
            unsafe {
                m.soltar = CreateEventW(std::ptr::null(), 1, 0, w(SOLTAR).as_ptr());
                m.listo = CreateEventW(std::ptr::null(), 1, 0, w(LISTO).as_ptr());
            }
            if m.soltar.is_null() || m.listo.is_null() {
                return Err("Windows no dejó preparar el ayudante".to_string());
            }
            m.ayudante = ejecutar(&format!("--rex-admin {} mantener,{} - -", std::process::id(), acciones.join(",")))? as HANDLE;
            if m.ayudante.is_null() {
                return Err("Windows no dejó vigilar el ayudante".into());
            }
            // 0 = listo; 1 = el ayudante se cerró sin poder hacer nada.
            match unsafe { WaitForMultipleObjects(2, [m.listo, m.ayudante].as_ptr(), 0, 60_000) } {
                0 => Ok(()),
                1 => Err("El ayudante no pudo empezar; no se cambió nada".into()),
                _ => Err("El ayudante no contestó; todo vuelve a como estaba".into()),
            }
        })();
        if let Err(e) = r {
            m.soltar();
            ACTIVO.store(false, Ordering::SeqCst);
            return Err(e);
        }
        Ok(m)
    }
    /// Pide que lo devuelva todo. No espera.
    pub fn soltar(&self) {
        if !self.soltar.is_null() {
            unsafe { windows_sys::Win32::System::Threading::SetEvent(self.soltar) };
        }
    }
    /// Espera a que el ayudante termine (ya lo devolvió todo).
    pub fn esperar(&self) {
        unsafe { WaitForSingleObject(self.ayudante, INFINITE) };
        ACTIVO.store(false, Ordering::SeqCst);
    }
}

/// v0.39: «Volver a fábrica ahora». Abre el ayudante solo para deshacer y espera a que acabe.
pub fn volver_fabrica() -> Result<(), String> {
    if ACTIVO.load(Ordering::SeqCst) || en_marcha() {
        return Err("REX tiene el equipo al máximo ahora: al cerrar el juego o tocar «Volver a lo normal», todo vuelve solo".into());
    }
    let h = ejecutar("--rex-admin 0 volver -")?;
    if h != 0 {
        unsafe {
            WaitForSingleObject(h as HANDLE, 60_000);
            CloseHandle(h as HANDLE);
        }
    }
    Ok(())
}

/// Marca con nombre que existe mientras vive un ayudante: así REX lo sabe aunque lo haya
/// abierto un REX anterior (que se cerró con el juego en marcha).
const MARCA: &str = r"Local\CAZU-REX-admin";
fn en_marcha() -> bool {
    use windows_sys::Win32::System::Threading::{OpenMutexW, SYNCHRONIZATION_SYNCHRONIZE};
    unsafe {
        let h = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, w(MARCA).as_ptr());
        if h.is_null() {
            return GetLastError() == 5; // existe, pero es del administrador
        }
        CloseHandle(h);
        true
    }
}

/// Quedó algo sin devolver (el PC se apagó a mitad de partida) y ningún ayudante lo cuida.
pub fn pendiente() -> bool {
    !en_marcha() && cargar().is_some()
}

/// Al desinstalar: pide permiso solo si hay algo que quitar que lo necesite. Espera a que acabe.
pub fn al_desinstalar() {
    if cargar().is_none() && !crate::red_pc::hay_regla() {
        return;
    }
    if let Ok(h @ 1..) = ejecutar("--rex-admin 0 desinstalar -") {
        unsafe {
            WaitForSingleObject(h as HANDLE, 60_000);
            CloseHandle(h as HANDLE);
        }
    }
}

/// Abre REX.exe como ayudante con el aviso UAC y devuelve el proceso (como número).
fn ejecutar(parametros: &str) -> Result<usize, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (verbo, archivo) = (w("runas"), w(&exe.to_string_lossy()));
    let params = w(parametros);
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
        Ok(info.hProcess as usize)
    }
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
    /// v10 #1: programas de segundo plano que el ayudante cerró (ruta del .exe), para abrirlos otra vez.
    #[serde(default)]
    reabrir: Vec<String>,
    /// v0.39: relojes y potencia de cada NVIDIA antes del overclock.
    #[serde(default)]
    oc: Vec<crate::potencia::nvidia::Antes>,
    /// Ventiladores del portátil antes de ponerlos al máximo.
    #[serde(default)]
    vent: Option<rex_monitor::ventilador::Antes>,
    /// Ventiladores de NVIDIA puestos al máximo: (gráfica, ventilador).
    #[serde(default)]
    vent_nvidia: Vec<(u32, u32)>,
}

// v10 #2: lo que hay que devolver si el ayudante muere a mitad ya no va en un archivo de
// %ProgramData%\REX (cualquier usuario puede crear esa carpeta antes, o hacerla un enlace),
// sino en el registro HKLM\SOFTWARE\CAZU\REX, donde solo los administradores escriben.
const CLAVE: &str = r"SOFTWARE\CAZU\REX";
const VALOR: &str = "admin_antes";

fn guardar(a: &Antes) {
    use windows_sys::Win32::System::Registry::{RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, REG_SZ};
    let datos: Vec<u16> = w(&serde_json::to_string(a).unwrap_or_default());
    unsafe {
        let mut k: HKEY = std::ptr::null_mut();
        if RegCreateKeyExW(HKEY_LOCAL_MACHINE, w(CLAVE).as_ptr(), 0, std::ptr::null(), 0, KEY_SET_VALUE, std::ptr::null(), &mut k, std::ptr::null_mut()) == 0 {
            RegSetValueExW(k, w(VALOR).as_ptr(), 0, REG_SZ, datos.as_ptr().cast(), (datos.len() * 2) as u32);
            RegCloseKey(k);
        }
    }
}

fn cargar() -> Option<Antes> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    unsafe {
        let mut n: u32 = 0;
        let (clave, valor) = (w(CLAVE), w(VALOR));
        if RegGetValueW(HKEY_LOCAL_MACHINE, clave.as_ptr(), valor.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), std::ptr::null_mut(), &mut n) != 0 {
            return None;
        }
        let mut b = vec![0u16; (n as usize).div_ceil(2)];
        if RegGetValueW(HKEY_LOCAL_MACHINE, clave.as_ptr(), valor.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), b.as_mut_ptr().cast(), &mut n) != 0 {
            return None;
        }
        let t = String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]);
        serde_json::from_str(&t).ok()
    }
}

fn borrar() {
    use windows_sys::Win32::System::Registry::{RegDeleteKeyValueW, HKEY_LOCAL_MACHINE};
    unsafe {
        RegDeleteKeyValueW(HKEY_LOCAL_MACHINE, w(CLAVE).as_ptr(), w(VALOR).as_ptr());
    }
    // Versiones anteriores lo guardaban en %ProgramData%\REX: se devuelve una vez y se olvida,
    // pero solo si la carpeta es de verdad una carpeta (no un enlace a otro sitio).
    if let Some(d) = std::env::var_os("ProgramData").map(|p| PathBuf::from(p).join("REX")) {
        if std::fs::symlink_metadata(&d).is_ok_and(|m| m.is_dir() && !es_enlace(&m)) {
            let _ = std::fs::remove_file(d.join("admin_antes.json"));
        }
    }
}

fn es_enlace(m: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    m.file_type().is_symlink() || m.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
}

fn trabajar(args: &[String]) -> Option<i32> {
    let pid: u32 = args.first()?.parse().ok()?;
    let acciones: Vec<&str> = args.get(1)?.split(',').filter(|x| ACCIONES.contains(x)).collect();
    // Programas elegidos: números de la lista FONDO (cualquier otra cosa se ignora).
    let elegidos: Vec<&str> = args
        .get(2)
        .map(|t| t.split(',').filter_map(|i| crate::modo_juego::FONDO.get(i.parse::<usize>().ok()?).map(|f| f.0)).collect())
        .unwrap_or_default();
    // Se suelta sola al terminar el ayudante.
    unsafe { windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, w(MARCA).as_ptr()) };
    volver(false); // restos de una vez anterior que no terminó bien (sin reabrir nada a destiempo)
    if acciones.contains(&"desinstalar") {
        let _ = Command::new("netsh.exe")
            .args(["advfirewall", "firewall", "delete", "rule", &format!("name={}", crate::red_pc::REGLA)])
            .creation_flags(SIN_VENTANA)
            .output();
        unsafe {
            use windows_sys::Win32::System::Registry::{RegDeleteKeyW, HKEY_LOCAL_MACHINE};
            RegDeleteKeyW(HKEY_LOCAL_MACHINE, w(CLAVE).as_ptr());
        }
        drop(archivos_de_programa().map(|d| Copia(d.join(CARPETA_PM).join("PresentMon.exe")))); // por si quedó de un corte
        return Some(0);
    }
    if acciones.contains(&"volver") {
        return Some(0); // «Volver a fábrica ahora»: solo deshacer
    }
    let carpeta = carpeta_de(pid);
    let mut juego = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
    if juego.is_null() {
        return Some(1); // el juego ya se cerró
    }
    let mantener = acciones.contains(&"mantener");
    let mut vigilar = vec![juego];
    if mantener {
        // Sin forma de que REX lo apague no se toca nada (p. ej. permiso con otra cuenta).
        let h = abrir_aviso(SOLTAR);
        if h.is_null() {
            return Some(1);
        }
        vigilar.push(h);
    }
    let mut antes = Antes::default();
    let integrada = rex_monitor::reparto::solo_integrada();
    // En un portátil con gráfica dedicada también se reparten la energía y el calor.
    let presentmon = (integrada || !crate::potencia::energia_equipo().0)
        .then(|| args.get(3).and_then(|h| copia_presentmon(h)))
        .flatten();
    let compartida = integrada || presentmon.is_some();
    if acciones.contains(&"servicios") {
        parar(SERVICIOS, &mut antes);
    }
    if acciones.contains(&"fondo") {
        parar(SERVICIOS_FONDO, &mut antes);
        antes.reabrir = cerrar_fondo(pid, &elegidos, acciones.contains(&"forzar"));
    }
    if acciones.contains(&"cpu") {
        // Lo de antes queda guardado ANTES de cambiarlo, por si el PC se apaga a mitad.
        antes.cpu = cpu_actual(compartida);
        guardar(&antes);
        if !compartida {
            cpu_a_tope(&antes);
        }
    }
    let mut energia = (!mantener && compartida && antes.cpu.is_some()).then(|| Energia::nueva(presentmon)).flatten();
    let mut informe = Vec::new();
    // v0.39: overclock suave solo si el usuario lo marcó y el equipo cumple (torre o enchufado).
    if acciones.contains(&"oc") {
        match crate::potencia::equipo().oc_permitido() {
            Ok(()) => {
                // Lo demás queda guardado antes de tocar la gráfica.
                guardar(&antes);
                let (oc, texto) = crate::potencia::nvidia::subir();
                antes.oc = oc;
                informe.push(texto);
            }
            Err(e) => informe.push(format!("Overclock: no se puso. {e}")),
        }
        avisar(pid, &informe);
    }
    if acciones.contains(&"vent") {
        ventiladores(&mut antes, &mut informe);
    }
    guardar(&antes);
    if mantener || !informe.is_empty() {
        avisar(pid, &informe);
    }
    if mantener {
        let h = abrir_aviso(LISTO);
        if !h.is_null() {
            unsafe {
                windows_sys::Win32::System::Threading::SetEvent(h);
                CloseHandle(h);
            }
        }
    }
    if acciones.contains(&"prioridad") {
        prioridad_alta(pid);
    }
    let ram = acciones.contains(&"ram") && privilegio("SeProfileSingleProcessPrivilege");
    // Ya no se purga la caché al empezar: borraba también los archivos que el juego acababa de
    // leer y lo que Windows tenía listo para abrir apps rápido. Solo si de verdad falta RAM.
    let inicio = std::time::Instant::now();
    let mut vueltas: u32 = 0;
    let mut cambiado = false;
    let mut pid_juego = pid;
    // Midiendo FPS se mira cada 5 s; si no, cada 10.
    let espera: u32 = if energia.as_ref().is_some_and(|e| e.presentmon.is_some()) { 5_000 } else { 10_000 };
    loop {
        // Cada 2 minutos mira la RAM; en cada vuelta, la temperatura si hay overclock.
        if ram && vueltas % (120_000 / espera) == 0 && poca_ram() {
            purgar_espera();
        }
        vueltas = vueltas.wrapping_add(1);
        if let Some(e) = energia.as_mut().filter(|_| vueltas > 1) {
            if let Some(linea) = e.paso(pid_juego, &antes) {
                // Lo último manda: así el diario no se llena de cambios.
                informe.retain(|l: &String| !l.starts_with("Energía:") && !l.starts_with('@'));
                informe.extend(linea);
                avisar(pid, &informe);
            }
        }
        if !antes.oc.is_empty() {
            let quitar = match crate::potencia::nvidia::vigilar() {
                Err(()) => Some("el controlador de la gráfica se reinició".to_string()),
                Ok(Some(t)) if t >= 85 => Some(format!("la gráfica llegó a {t} °C")),
                _ => None,
            };
            if let Some(por_que) = quitar {
                crate::potencia::nvidia::volver(&antes.oc);
                antes.oc.clear();
                guardar(&antes);
                informe.push(format!("Overclock quitado a mitad de partida: {por_que}. Tu gráfica volvió a fábrica."));
                avisar(pid, &informe);
            }
        }
        if mantener && crate::potencia::energia_equipo().1 == Some(false) {
            informe.push("Desenchufaste el cargador: todo volvió a lo normal para cuidar la batería".into());
            avisar(pid, &informe);
            break;
        }
        vigilar[0] = juego;
        let r = unsafe { windows_sys::Win32::System::Threading::WaitForMultipleObjects(vigilar.len() as u32, vigilar.as_ptr(), 0, espera) };
        if r != WAIT_TIMEOUT {
            if mantener {
                break;
            }
            // v0.39: juegos que se vuelven a abrir (Unreal, Steam con DRM, lanzadores): el
            // primer proceso se cierra enseguida. Se sigue al proceso real de la misma carpeta
            // en vez de deshacerlo todo a los pocos segundos.
            let real = (!cambiado && inicio.elapsed() < std::time::Duration::from_secs(40))
                .then_some(carpeta.as_deref())
                .flatten()
                .and_then(|c| {
                    (0..30).find_map(|_| {
                        let r = crate::acelerador::pid_en_carpeta(c, pid);
                        if r.is_none() {
                            std::thread::sleep(std::time::Duration::from_secs(2));
                        }
                        r
                    })
                });
            let Some(nuevo) = real else { break };
            let h = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, nuevo) };
            if h.is_null() {
                break;
            }
            unsafe { CloseHandle(juego) };
            juego = h;
            cambiado = true;
            pid_juego = nuevo;
            if acciones.contains(&"prioridad") {
                prioridad_alta(nuevo);
            }
        }
    }
    unsafe { CloseHandle(juego) };
    drop(energia); // cierra PresentMon y borra su copia
    volver(true);
    Some(0)
}

/// Abre un aviso que creó REX (nulo si no existe o no deja).
fn abrir_aviso(nombre: &str) -> HANDLE {
    use windows_sys::Win32::System::Threading::{OpenEventW, EVENT_MODIFY_STATE, SYNCHRONIZATION_SYNCHRONIZE};
    unsafe { OpenEventW(EVENT_MODIFY_STATE | SYNCHRONIZATION_SYNCHRONIZE, 0, w(nombre).as_ptr()) }
}

/// Ventiladores al máximo: los del portátil (control de la marca) y los de la gráfica NVIDIA.
/// Lo de antes se guarda ANTES de tocarlos. Los de AMD van por ADLX, sin este ayudante.
fn ventiladores(antes: &mut Antes, informe: &mut Vec<String>) {
    use rex_monitor::ventilador;
    if let Some(via) = ventilador::revisar().via {
        match ventilador::leer(via) {
            Ok(a) => {
                antes.vent = Some(a.clone());
                guardar(antes);
                match ventilador::poner(&a) {
                    Ok(t) => informe.push(t),
                    Err(e) => {
                        antes.vent = None;
                        informe.push(e);
                    }
                }
            }
            Err(e) => informe.push(e),
        }
    }
    antes.vent_nvidia = crate::potencia::nvidia::ventiladores_libres();
    if !antes.vent_nvidia.is_empty() {
        guardar(antes);
        antes.vent_nvidia = crate::potencia::nvidia::ventiladores_maximo(&antes.vent_nvidia);
        informe.push(match antes.vent_nvidia.len() {
            0 => "Ventiladores de la gráfica: el controlador no aceptó el cambio; siguen en automático".into(),
            n => format!("Ventiladores de la gráfica: {n} al 100 %"),
        });
    }
}

/// Pausa los servicios que estén encendidos y anota cada uno antes de tocarlo.
fn parar(lista: &[&str], antes: &mut Antes) {
    for s in lista {
        if corriendo(s) {
            antes.servicios.push(s.to_string());
            guardar(antes);
            if sc(&["stop", s]).is_none() {
                antes.servicios.pop();
            }
        }
    }
}

/// Vuelve a iniciar los servicios que se pausaron y borra lo guardado. Con `reabrir`, abre
/// otra vez los programas de segundo plano que se cerraron.
fn volver(reabrir: bool) {
    let viejo = std::env::var_os("ProgramData")
        .map(|p| PathBuf::from(p).join("REX"))
        .filter(|d| std::fs::symlink_metadata(d).is_ok_and(|m| m.is_dir() && !es_enlace(&m)))
        .and_then(|d| std::fs::read(d.join("admin_antes.json")).ok())
        .and_then(|b| serde_json::from_slice::<Antes>(&b).ok())
        .map(|a| Antes { reabrir: vec![], ..a }); // de ese archivo nunca se abre nada
    let Some(antes) = cargar().or(viejo) else { return };
    for s in antes.servicios.iter().filter(|s| s.as_str() == "SysMain" || SERVICIOS.contains(&s.as_str()) || SERVICIOS_FONDO.contains(&s.as_str())) {
        let _ = sc(&["start", s]);
    }
    crate::potencia::nvidia::volver(&antes.oc);
    crate::potencia::nvidia::ventiladores_auto(&antes.vent_nvidia);
    // El control de la marca a veces tarda: tres intentos.
    let sin_volver = antes.vent.clone().filter(|v| {
        !(0..3).any(|i| {
            std::thread::sleep(std::time::Duration::from_secs(i));
            rex_monitor::ventilador::volver(v)
        })
    });
    if let Some((plan, ajustes)) = &antes.cpu {
        for (a, ac, dc) in ajustes {
            if let Some((sub, alias, _)) = ajuste(a) {
                poner_cpu(plan, sub, alias, *ac, *dc);
            }
        }
        // Para que Windows lea los valores hay que activar otra vez el plan, pero solo si sigue
        // siendo el activo: REX ya pudo volver a tu plan de siempre, y esto lo dejaba para
        // siempre en «Alto rendimiento».
        if plan_activo().as_deref() == Some(plan) {
            let _ = powercfg(&["/setactive", plan]);
        }
    }
    if reabrir {
        for exe in &antes.reabrir {
            // Solo programas de la lista; se abren con explorer.exe para que vayan SIN
            // administrador, como el usuario (el ayudante sí lo tiene).
            let nombre = std::path::Path::new(exe).file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            if crate::modo_juego::FONDO.iter().any(|(e, _)| *e == nombre) && std::path::Path::new(exe).is_file() {
                let _ = Command::new("explorer.exe").arg(exe).creation_flags(SIN_VENTANA).spawn();
            }
        }
    }
    borrar();
    if sin_volver.is_some() {
        // Queda anotado: REX lo dirá al abrirse y se puede volver a intentar.
        guardar(&Antes { vent: sin_volver, ..Default::default() });
    }
}

/// Carpeta del .exe del juego (para seguirlo si se vuelve a abrir). Solo se lee del proceso,
/// nunca de los argumentos: el ayudante no acepta rutas.
fn carpeta_de(pid: u32) -> Option<PathBuf> {
    use windows_sys::Win32::System::Threading::{QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return None;
        }
        let mut b = [0u16; 1024];
        let mut n = b.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, b.as_mut_ptr(), &mut n) != 0;
        CloseHandle(h);
        ok.then(|| PathBuf::from(String::from_utf16_lossy(&b[..n as usize])))?.parent().map(PathBuf::from)
    }
}

/// v0.39: lo que el ayudante hizo o tuvo que quitar, para el diario del juego
/// (HKLM\SOFTWARE\CAZU\REX «admin_aviso» = "pid|texto"; REX solo lo lee).
fn avisar(pid: u32, lineas: &[String]) {
    use windows_sys::Win32::System::Registry::{RegCloseKey, RegCreateKeyExW, RegSetValueExW, HKEY, HKEY_LOCAL_MACHINE, KEY_SET_VALUE, REG_SZ};
    let datos = w(&format!("{pid}|{}", lineas.join("\n")));
    unsafe {
        let mut k: HKEY = std::ptr::null_mut();
        if RegCreateKeyExW(HKEY_LOCAL_MACHINE, w(CLAVE).as_ptr(), 0, std::ptr::null(), 0, KEY_SET_VALUE, std::ptr::null(), &mut k, std::ptr::null_mut()) == 0 {
            RegSetValueExW(k, w("admin_aviso").as_ptr(), 0, REG_SZ, datos.as_ptr().cast(), (datos.len() * 2) as u32);
            RegCloseKey(k);
        }
    }
}

/// Lado de REX (sin admin): lo que el ayudante avisó para el juego `pid`.
pub fn aviso(pid: u32) -> Vec<String> {
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
    let mut b = vec![0u16; 4096];
    let mut n = (b.len() * 2) as u32;
    let r = unsafe {
        RegGetValueW(HKEY_LOCAL_MACHINE, w(CLAVE).as_ptr(), w("admin_aviso").as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), b.as_mut_ptr().cast(), &mut n)
    };
    if r != 0 {
        return vec![];
    }
    let t = String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]);
    match t.split_once('|') {
        Some((p, texto)) if p == pid.to_string() => texto.split('\n').map(String::from).collect(),
        _ => vec![],
    }
}

fn powercfg(args: &[&str]) -> Option<String> {
    let o = Command::new("powercfg.exe").args(args).creation_flags(SIN_VENTANA).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}
/// Valor actual (con cargador, con batería). `/qh` también muestra los ajustes ocultos;
/// los dos últimos «0x…» de la salida son esos valores, en cualquier idioma de Windows.
fn valor_cpu(plan: &str, sub: &str, ajuste: &str) -> Option<(u32, u32)> {
    let t = powercfg(&["/qh", plan, sub, ajuste])?;
    let v: Vec<u32> = t
        .split_whitespace()
        .filter_map(|w| u32::from_str_radix(w.strip_prefix("0x")?, 16).ok())
        .collect();
    (v.len() >= 2).then(|| (v[v.len() - 2], v[v.len() - 1]))
}
fn poner_cpu(plan: &str, sub: &str, ajuste: &str, ac: u32, dc: u32) -> bool {
    let ac_ok = powercfg(&["/setacvalueindex", plan, sub, ajuste, &ac.to_string()]).is_some();
    let dc_ok = powercfg(&["/setdcvalueindex", plan, sub, ajuste, &dc.to_string()]).is_some();
    ac_ok && dc_ok
}
/// «SUBGRUPO/ALIAS» guardado → la entrada de CPU (solo esas se pueden tocar). Acepta el
/// formato de la 1ª tanda («ALIAS» solo, del procesador).
fn ajuste(clave: &str) -> Option<&'static (&'static str, &'static str, u32)> {
    let (sub, alias) = clave.split_once('/').unwrap_or(("SUB_PROCESSOR", clave));
    CPU.iter().find(|(s, a, _)| *s == sub && *a == alias)
}
fn plan_activo() -> Option<String> {
    let texto = powercfg(&["/getactivescheme"])?;
    texto.split_whitespace().find(|p| p.len() == 36 && p.matches('-').count() == 4).map(String::from)
}
/// El plan activo y lo que vale ahora cada ajuste de energía de la lista.
/// Con `solo_turbo` (gráfica integrada), solo el turbo.
fn cpu_actual(solo_turbo: bool) -> Option<(String, Vec<(String, u32, u32)>)> {
    let plan = plan_activo()?;
    let v: Vec<_> = CPU
        .iter()
        .filter(|(s, a, _)| !solo_turbo || (*s, *a) == TURBO)
        .filter_map(|(sub, a, _)| valor_cpu(&plan, sub, a).map(|(ac, dc)| (format!("{sub}/{a}"), ac, dc)))
        .collect();
    (!v.is_empty()).then_some((plan, v))
}
/// Pone a tope los ajustes que se pudieron leer.
fn cpu_a_tope(antes: &Antes) {
    let Some((plan, ajustes)) = &antes.cpu else { return };
    for (clave, _, _) in ajustes {
        if let Some((sub, a, v)) = ajuste(clave) {
            poner_cpu(plan, sub, a, *v, *v);
        }
    }
    let _ = powercfg(&["/setactive", plan]); // aplica los valores nuevos
}

/// Turbo del procesador según el reparto elegido (reparto::NIVELES): 0 = como lo tenía el
/// usuario, 1 = suave («eficiente»), 2 = apagado.
fn turbo(antes: &Antes, nivel: u8) {
    let Some((plan, ajustes)) = &antes.cpu else { return };
    let Some((_, ac, dc)) = ajustes.iter().find(|(c, _, _)| ajuste(c).is_some_and(|(s, a, _)| (*s, *a) == TURBO)) else { return };
    let (ac, dc) = match nivel {
        0 => (*ac, *dc),
        1 => (3, 3),
        _ => (0, 0),
    };
    poner_cpu(plan, TURBO.0, TURBO.1, ac, dc);
    // Solo si sigue siendo el plan activo (el usuario pudo cambiarlo a mitad de partida).
    if plan_activo().as_deref() == Some(plan) {
        let _ = powercfg(&["/setactive", plan]);
    }
}

const CARPETA_PM: &str = "CAZU REX ayudante";
/// Copia de PresentMon que solo un administrador puede cambiar. Se borra al soltarla.
struct Copia(PathBuf);
impl Drop for Copia {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
        if let Some(d) = self.0.parent() {
            let _ = std::fs::remove_dir(d); // solo si quedó vacía
        }
    }
}

/// El PresentMon que bajó REX está en una carpeta que cualquier programa del usuario puede
/// cambiar: se lee una vez, se comprueba la huella de ESO que se leyó y se ejecuta una copia en
/// Archivos de programa (ahí tampoco pueden dejarle una DLL al lado).
fn copia_presentmon(hex: &str) -> Option<Copia> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let ruta: Option<Vec<u8>> = hex.as_bytes().chunks(2).map(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok()).collect();
    let mut datos = Vec::new();
    std::fs::File::open(String::from_utf8(ruta?).ok()?).ok()?.take(32 << 20).read_to_end(&mut datos).ok()?;
    let huella: String = Sha256::digest(&datos).iter().map(|b| format!("{b:02x}")).collect();
    if huella != crate::monitor::PM_HUELLA {
        return None;
    }
    let carpeta = archivos_de_programa()?.join(CARPETA_PM);
    let _ = std::fs::create_dir(&carpeta);
    if es_enlace(&std::fs::symlink_metadata(&carpeta).ok()?) {
        return None;
    }
    let copia = Copia(carpeta.join("PresentMon.exe"));
    std::fs::write(&copia.0, &datos).ok()?;
    Some(copia)
}

/// Por la API y no por %ProgramFiles%: esa variable la puede cambiar el usuario.
fn archivos_de_programa() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::UI::Shell::{FOLDERID_ProgramFiles, SHGetKnownFolderPath};
    let mut p: *mut u16 = std::ptr::null_mut();
    unsafe {
        if SHGetKnownFolderPath(&FOLDERID_ProgramFiles, 0, std::ptr::null_mut(), &mut p) != 0 || p.is_null() {
            return None;
        }
        // La cadena (unos bytes, una vez) la suelta Windows al cerrarse el ayudante.
        let n = (0..).take_while(|i| *p.add(*i) != 0).count();
        Some(PathBuf::from(std::ffi::OsString::from_wide(std::slice::from_raw_parts(p, n))))
    }
}

/// Reparto de la energía durante la partida: con PresentMon prueba y mide; sin él, decide por el uso.
struct Energia {
    monitor: rex_monitor::Monitor,
    simple: rex_monitor::reparto::Reparto,
    afinador: rex_monitor::reparto::Afinador,
    // Antes que la copia: al soltarlo se cierra el proceso y ya se puede borrar el archivo.
    medidor: Option<rex_monitor::fps::Medidor>,
    presentmon: Option<Copia>,
    contado: bool,
}

impl Energia {
    fn nueva(presentmon: Option<Copia>) -> Option<Self> {
        Some(Self { monitor: rex_monitor::Monitor::new().ok()?, simple: Default::default(), afinador: Default::default(), medidor: None, presentmon, contado: false })
    }

    /// Una vuelta. Devuelve lo que hay que contar en el diario, si cambió algo.
    fn paso(&mut self, pid: u32, antes: &Antes) -> Option<Vec<String>> {
        let s = self.monitor.sample(None);
        let nucleo = s.cpu_per_core.iter().copied().fold(0.0, f32::max);
        let gpu = s.gpu_percent.unwrap_or(0.0);
        let uso = format!("gráfica al {gpu:.0} %, procesador al {:.0} %", s.cpu_percent);
        let Some(exe) = &self.presentmon else {
            let ceder = self.simple.paso(s.cpu_percent, nucleo, gpu)?;
            turbo(antes, if ceder { 2 } else { 0 });
            return Some(vec![if ceder {
                format!("Energía: frenaba la gráfica ({uso}); apagué el turbo del procesador para dejarle más energía")
            } else {
                format!("Energía: pasó a frenar el procesador ({uso}); le devolví el turbo")
            }]);
        };
        // PresentMon solo está abierto mientras se prueba: después no hace falta medir.
        if self.afinador.listo() {
            self.medidor = None;
        } else if self.medidor.as_ref().is_none_or(|m| m.pid != pid) {
            self.medidor = None; // primero cierra el de antes: usan la misma sesión
            self.medidor = rex_monitor::fps::Medidor::arrancar_en(&exe.0, pid, "REX_ayudante").ok();
            if self.medidor.is_none() {
                self.presentmon = None; // no se dejó abrir: se decide por el uso
            }
            return None;
        } else if self.medidor.as_mut().is_some_and(|m| matches!(m.estado(), rex_monitor::fps::Estado::Fallo | rex_monitor::fps::Estado::SinPermiso)) {
            self.medidor = None;
            self.presentmon = None;
            turbo(antes, 0);
            return None;
        }
        let f = self.medidor.as_mut().map(|m| m.tomar());
        let habia = self.afinador.nivel();
        let cambio = self.afinador.paso(rex_monitor::reparto::Muestra {
            cpu: s.cpu_percent,
            nucleo,
            gpu,
            // Los cuadros inventados (AFMF, XeSS) no cuentan: importa lo que dibuja el juego.
            fps: f.map_or(1.0, |f| f.fps - f.generados),
            bajo1: f.map_or(0.0, |f| f.bajo1),
        });
        if let Some(nivel) = cambio {
            turbo(antes, nivel);
            if let Some(m) = self.medidor.as_mut() {
                m.vaciar();
            }
        }
        let a = &self.afinador;
        if habia > 0 && a.nivel() == 0 {
            self.contado = false;
            return Some(vec![format!("Energía: pasó a frenar el procesador ({uso}); le devolví el turbo")]);
        }
        if !a.listo() || self.contado {
            return None;
        }
        self.contado = true;
        if a.medidos == 0 {
            return None;
        }
        // La línea con @ no se enseña: REX la guarda como resultado de este juego.
        let dato = format!("@reparto|{}|{:.1}|{:.1}", a.nivel(), a.antes, a.ahora);
        Some(if a.nivel() == 0 {
            vec!["Energía: probé a darle más a la gráfica y no salían más FPS; dejé el procesador como lo tienes".into(), dato]
        } else {
            let como = if a.nivel() == 1 { "el turbo del procesador suave" } else { "el procesador sin turbo" };
            vec![format!("Energía: con {como} la gráfica rinde más: {:.0} → {:.0} FPS ({:+.0} %), medido en esta partida", a.antes, a.ahora, a.mejora()), dato]
        })
    }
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
        let h = OpenProcess(PROCESS_SET_INFORMATION | windows_sys::Win32::System::Threading::PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = SetPriorityClass(h, HIGH_PRIORITY_CLASS) != 0;
        // v0.36 2ª tanda: la gráfica también atiende antes al juego (prioridad de GPU «alta»;
        // nunca «tiempo real»). La función está en gdi32 sin cabecera: se busca a mano.
        type Gpu = unsafe extern "system" fn(HANDLE, i32) -> i32;
        let gdi = windows_sys::Win32::System::LibraryLoader::LoadLibraryW(w("gdi32.dll").as_ptr());
        if !gdi.is_null() {
            if let Some(f) = GetProcAddress(gdi, b"D3DKMTSetProcessSchedulingPriorityClass\0".as_ptr()) {
                let f: Gpu = std::mem::transmute(f);
                f(h, 4); // D3DKMT_SCHEDULINGPRIORITYCLASS_HIGH
            }
        }
        CloseHandle(h);
        ok
    }
}

/// Cierra los programas de segundo plano que el usuario marcó (solo de la lista
/// modo_juego::FONDO, de cualquier usuario, por eso aquí con administrador), menos los que
/// tengan ventana abierta o sean el juego. v10 #1: primero por las buenas (WM_CLOSE, como la
/// X); a la fuerza solo con `forzar`. Devuelve la ruta de los que se cerraron.
fn cerrar_fondo(juego: u32, elegidos: &[&str], forzar: bool) -> Vec<String> {
    use sysinfo::{ProcessesToUpdate, System};
    use windows_sys::Win32::System::Threading::{TerminateProcess, PROCESS_TERMINATE};
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};
    let Ok(mut sys) = System::new() else { return vec![] };
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let con_ventana: std::collections::HashSet<String> =
        crate::modo_juego::apps_abiertas().into_iter().filter(|a| !a.es_fondo()).map(|a| a.exe()).collect();
    let mut objetivo: Vec<(u32, String)> = Vec::new();
    for (pid, p) in sys.processes() {
        let exe = p.name().to_string_lossy().to_lowercase();
        if pid.as_u32() == juego || con_ventana.contains(&exe) || !elegidos.contains(&exe.as_str()) {
            continue;
        }
        objetivo.push((pid.as_u32(), p.exe().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()));
    }
    let pids: std::collections::HashSet<u32> = objetivo.iter().map(|(p, _)| *p).collect();
    for h in crate::modo_juego::ventanas_de(&pids) {
        unsafe { PostMessageW(h as _, WM_CLOSE, 0, 0) };
    }
    // Hasta 3 s para que se cierren solos (los de la bandeja casi nunca lo hacen con WM_CLOSE).
    let vivos = |sys: &mut System| -> Vec<u32> {
        sys.refresh_processes(ProcessesToUpdate::All, true);
        pids.iter().copied().filter(|p| sys.process(sysinfo::Pid::from_u32(*p)).is_some()).collect()
    };
    let mut quedan = vivos(&mut sys);
    for _ in 0..12 {
        if quedan.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(250));
        quedan = vivos(&mut sys);
    }
    if forzar {
        for p in &quedan {
            unsafe {
                let h = OpenProcess(PROCESS_TERMINATE, 0, *p);
                if !h.is_null() {
                    TerminateProcess(h, 1);
                    CloseHandle(h);
                }
            }
        }
        quedan = vivos(&mut sys);
    }
    let mut rutas: Vec<String> =
        objetivo.into_iter().filter(|(p, r)| !quedan.contains(p) && !r.is_empty()).map(|(_, r)| r).collect();
    rutas.sort();
    rutas.dedup();
    rutas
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
