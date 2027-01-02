//! Lanzador de juegos con modo acelerador.
//! Cada cambio se apunta en un "diario" y se deshace al cerrar el juego.
//!
//! Perfiles:
//! - normal:      solo abre el juego y cuenta el tiempo.
//! - equilibrado: + modo foco (programas de fondo en modo eficiencia, ver foco.rs)
//!                + saca el modelo de Ollama de la memoria (libera GPU y RAM compartida)
//!                + prioridad por encima de lo normal para el juego
//!                + pausa la traducción en marcha (si la hay) mientras juegas.
//! - maximo:      + plan de energía "Alto rendimiento" mientras juegas. En portátiles nuevos
//!                (Modern Standby) ese plan no existe: se usa el modo de energía
//!                «Mejor rendimiento» de Windows 11 (ver `energia`). CAZU v0.35.
//! - extremo:     + ayudante con permiso de administrador (aviso UAC, ver admin.rs): pausa
//!                servicios pesados, libera la RAM en espera si falta y prioridad alta.
//!                Solo desde el PC, nunca desde el teléfono.
//!
//! Sin el perfil extremo no toca servicios de Windows ni la RAM.

use crate::biblioteca::{self, ahora, Estado};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const SIN_VENTANA: u32 = 0x0800_0000; // CREATE_NO_WINDOW para powercfg

#[derive(Serialize, Clone)]
pub struct FinDeJuego {
    id: String,
    minutos: u64,
    diario: Vec<String>,
}

/// Juegos abiertos ahora mismo (para no abrir dos veces el mismo).
static ABIERTOS: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);

/// Marca «hay un juego abierto» para rex-fondo (el fondo del escritorio se queda quieto):
/// un mutex con nombre que existe mientras haya alguno. Si REX muere, Windows lo suelta.
#[cfg(windows)]
fn marcar_juego(hay: bool) {
    use std::sync::atomic::{AtomicIsize, Ordering};
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::CreateMutexW;
    static MARCA: AtomicIsize = AtomicIsize::new(0);
    if !hay {
        let h = MARCA.swap(0, Ordering::SeqCst);
        if h != 0 {
            unsafe { CloseHandle(h as _) };
        }
    } else if MARCA.load(Ordering::SeqCst) == 0 {
        let nombre: Vec<u16> = "Local\\CAZU-REX-juego\0".encode_utf16().collect();
        // Siempre se llama con ABIERTOS tomado: no hay dos a la vez.
        let h = unsafe { CreateMutexW(std::ptr::null(), 0, nombre.as_ptr()) };
        MARCA.store(h as isize, Ordering::SeqCst);
    }
}
#[cfg(not(windows))]
fn marcar_juego(_: bool) {}

pub fn hay_juego_abierto() -> bool {
    ABIERTOS.lock().map(|a| !a.is_empty()).unwrap_or(false)
}
/// Juegos en "máximo" y el plan de energía de antes. Solo el primero cambia el plan
/// y solo el último lo devuelve.
/// (juegos, plan anterior, modo de energía anterior).
static MAXIMO: LazyLock<Mutex<(usize, Option<String>, Option<String>)>> = LazyLock::new(Default::default);

/// Archivo con el plan de energía a devolver: si REX se cierra a mitad de partida,
/// al volver a abrirlo se restaura.
fn pendiente(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|d| d.join("acelerador_pendiente.json"))
}

/// Al abrir REX: si quedó un plan de energía cambiado de una sesión anterior, devolverlo.
pub fn recuperar(app: &AppHandle) {
    if let Ok(d) = app.path().app_data_dir() {
        recuperar_en(&d);
    }
}

/// Lo mismo con la carpeta de datos a mano (al desinstalar no hay ventana: desinstalar.rs).
pub fn recuperar_en(datos: &std::path::Path) {
    // v0.39: si REX se cerró con la Radeon ajustada, volverla a como estaba.
    crate::potencia::amd::recuperar(&datos.join("amd_respaldo.json"));
    crate::unity_resolucion::recuperar(datos);
    let ruta = datos.join("acelerador_pendiente.json");
    let Ok(t) = std::fs::read_to_string(&ruta) else {
        return;
    };
    let v = serde_json::from_str::<Value>(&t).unwrap_or_default();
    let mut ok = true;
    if let Some(plan) = v["plan_anterior"].as_str() {
        ok &= powercfg(&["/setactive", plan]).is_some();
    }
    if let Some(modo) = v["overlay_anterior"].as_str() {
        ok &= energia::poner(modo);
    }
    if ok {
        let _ = std::fs::remove_file(&ruta);
    }
}

/// Devuelve qué se cambió: "plan" (Alto rendimiento) o "modo" (modo de energía de Windows 11).
pub(crate) fn subir_a_maximo(app: &AppHandle) -> Option<&'static str> {
    let mut m = MAXIMO.lock().ok()?;
    if m.0 == 0 {
        let anterior = plan_activo();
        if let (Some(a), Some(r)) = (&anterior, pendiente(app)) {
            std::fs::write(r, json!({ "plan_anterior": a }).to_string()).ok()?;
        }
        // SCHEME_MIN = alias de Windows para "Alto rendimiento". En portátiles con
        // Modern Standby no existe: entonces se sube el modo de energía (overlay).
        if anterior.is_some() && powercfg(&["/setactive", "SCHEME_MIN"]).is_some() {
            m.1 = anterior;
        } else {
            let Some(modo) = energia::subir() else {
                // No se cambió nada: sin esto, al abrir REX volvería a un plan viejo.
                if let Some(r) = pendiente(app) {
                    let _ = std::fs::remove_file(r);
                }
                return None;
            };
            if let Some(r) = pendiente(app) {
                std::fs::write(r, json!({ "overlay_anterior": modo }).to_string()).ok()?;
            }
            m.2 = Some(modo);
        }
    }
    m.0 += 1;
    Some(if m.2.is_some() { "modo" } else { "plan" })
}

/// Devuelve true si este era el último juego en máximo y el plan volvió a la normalidad.
pub(crate) fn bajar_de_maximo(app: &AppHandle) -> Option<bool> {
    let mut m = MAXIMO.lock().ok()?;
    m.0 = m.0.saturating_sub(1);
    if m.0 > 0 {
        return Some(false);
    }
    let (plan, modo) = (m.1.take(), m.2.take());
    if plan.is_none() && modo.is_none() {
        return None;
    }
    if let Some(p) = plan {
        powercfg(&["/setactive", &p])?;
    }
    if let Some(o) = modo {
        energia::poner(&o).then_some(())?;
    }
    if let Some(r) = pendiente(app) {
        let _ = std::fs::remove_file(r);
    }
    Some(true)
}

/// CAZU v0.35: modo de energía de Windows 11 (el deslizador de Configuración > Energía).
/// En portátiles nuevos es lo único que cambia el rendimiento: no hay plan «Alto rendimiento».
/// Las funciones de powrprof.dll no vienen en las cabeceras, así que se cargan a mano.
#[cfg(windows)]
mod energia {
    use windows_sys::core::GUID;
    use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    const MEJOR: &str = "ded574b5-45a0-4f42-8737-46345c09c238"; // «Mejor rendimiento»
    type Leer = unsafe extern "system" fn(*mut GUID) -> u32;
    type Poner = unsafe extern "system" fn(*const GUID) -> u32;

    fn funcion(nombre: &[u8]) -> Option<unsafe extern "system" fn() -> isize> {
        let dll: Vec<u16> = "powrprof.dll\0".encode_utf16().collect();
        unsafe {
            let h = LoadLibraryW(dll.as_ptr());
            if h.is_null() {
                return None;
            }
            GetProcAddress(h, nombre.as_ptr())
        }
    }
    fn a_texto(g: &GUID) -> String {
        let d = g.data4;
        format!(
            "{:08x}-{:04x}-{:04x}-{:02x}{:02x}-{:02x}{:02x}{:02x}{:02x}{:02x}{:02x}",
            g.data1, g.data2, g.data3, d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]
        )
    }
    fn de_texto(s: &str) -> Option<GUID> {
        let h: String = s.chars().filter(|c| *c != '-').collect();
        if h.len() != 32 {
            return None;
        }
        let n = |i: usize, l: usize| u64::from_str_radix(h.get(i..i + l)?, 16).ok();
        let mut data4 = [0u8; 8];
        for (k, b) in data4.iter_mut().enumerate() {
            *b = n(16 + 2 * k, 2)? as u8;
        }
        Some(GUID { data1: n(0, 8)? as u32, data2: n(8, 4)? as u16, data3: n(12, 4)? as u16, data4 })
    }
    pub fn actual() -> Option<String> {
        let f: Leer = unsafe { std::mem::transmute(funcion(b"PowerGetEffectiveOverlayScheme\0")?) };
        let mut g = GUID { data1: 0, data2: 0, data3: 0, data4: [0; 8] };
        (unsafe { f(&mut g) } == 0).then(|| a_texto(&g))
    }
    pub fn poner(modo: &str) -> bool {
        let (Some(g), Some(f)) = (de_texto(modo), funcion(b"PowerSetActiveOverlayScheme\0")) else { return false };
        let f: Poner = unsafe { std::mem::transmute(f) };
        unsafe { f(&g) == 0 }
    }
    /// Pone «Mejor rendimiento» y devuelve el modo de antes (para volver a él).
    pub fn subir() -> Option<String> {
        let antes = actual()?;
        poner(MEJOR).then_some(antes)
    }
    #[cfg(test)]
    #[test]
    fn guid_ida_y_vuelta() {
        assert_eq!(a_texto(&de_texto(MEJOR).unwrap()), MEJOR);
    }
}
#[cfg(not(windows))]
mod energia {
    pub fn poner(_: &str) -> bool {
        false
    }
    pub fn subir() -> Option<String> {
        None
    }
}

/// Descarga los modelos cargados en Ollama (keep_alive = 0). Devuelve sus nombres.
async fn descargar_ollama() -> Vec<String> {
    let Ok(cliente) = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        // En Windows, un puerto local cerrado tarda ~2 s en fallar y retrasaba cada juego.
        .connect_timeout(Duration::from_millis(300))
        .build()
    else {
        return vec![];
    };
    let Ok(r) = cliente.get("http://127.0.0.1:11434/api/ps").send().await else {
        return vec![];
    };
    let Ok(v) = r.json::<Value>().await else {
        return vec![];
    };
    let mut hechos = Vec::new();
    for m in v["models"].as_array().into_iter().flatten() {
        if let Some(nombre) = m["name"].as_str() {
            let cuerpo = json!({ "model": nombre, "keep_alive": 0 });
            if cliente
                .post("http://127.0.0.1:11434/api/generate")
                .json(&cuerpo)
                .send()
                .await
                .is_ok()
            {
                hechos.push(nombre.to_string());
            }
        }
    }
    hechos
}

/// CAZU (Linux): el «plan de energía» es el perfil de power-profiles-daemon
/// (powerprofilesctl: power-saver / balanced / performance). Si no está instalado,
/// el modo máximo avisa y deja todo como estaba.
#[cfg(target_os = "linux")]
fn powercfg(args: &[&str]) -> Option<String> {
    let mut c = Command::new("powerprofilesctl");
    match args {
        ["/getactivescheme"] => c.arg("get"),
        ["/setactive", "SCHEME_MIN"] => c.args(["set", "performance"]),
        ["/setactive", plan] => c.args(["set", plan]),
        _ => return None,
    };
    let out = c.output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(target_os = "linux")]
fn plan_activo() -> Option<String> {
    powercfg(&["/getactivescheme"]).filter(|p| !p.is_empty())
}

/// CAZU (Linux): cómo abrir el juego. Los nativos se abren tal cual; los .exe de
/// Windows con Wine (o umu-run de Proton si está instalado).
#[cfg(target_os = "linux")]
fn comando_juego(exe: &str) -> Result<Command, String> {
    let bajo = exe.to_lowercase();
    if bajo.ends_with(".exe") {
        let hay = |p: &str| std::env::var_os("PATH").is_some_and(|ps| std::env::split_paths(&ps).any(|d| d.join(p).is_file()));
        for lanzador in ["umu-run", "wine"] {
            if hay(lanzador) {
                let mut c = Command::new(lanzador);
                c.arg(exe);
                return Ok(c);
            }
        }
        return Err("Este juego es de Windows. Para abrirlo en Linux instala Wine \
            (sudo apt install wine) o agrégalo a Steam como «juego ajeno» con Proton.".into());
    }
    if bajo.ends_with(".sh") {
        let mut c = Command::new("sh");
        c.arg(exe);
        return Ok(c);
    }
    // Asegura el permiso de ejecución (al descomprimir a veces se pierde).
    use std::os::unix::fs::PermissionsExt;
    if let Ok(m) = std::fs::metadata(exe) {
        let mut p = m.permissions();
        if p.mode() & 0o100 == 0 {
            p.set_mode(p.mode() | 0o755);
            let _ = std::fs::set_permissions(exe, p);
        }
    }
    Ok(Command::new(exe))
}
#[cfg(not(target_os = "linux"))]
fn comando_juego(exe: &str) -> Result<Command, String> {
    Ok(Command::new(exe))
}

#[cfg(not(target_os = "linux"))]
fn powercfg(args: &[&str]) -> Option<String> {
    let mut c = Command::new("powercfg");
    c.args(args);
    #[cfg(windows)]
    c.creation_flags(SIN_VENTANA);
    let out = c.output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// GUID del plan de energía activo (para poder volver a él).
#[cfg(not(target_os = "linux"))]
fn plan_activo() -> Option<String> {
    let texto = powercfg(&["/getactivescheme"])?;
    texto
        .split_whitespace()
        .find(|p| p.len() == 36 && p.matches('-').count() == 4)
        .map(String::from)
}

/// v0.39: por número de proceso, para poder dársela también al proceso real de los juegos
/// que se vuelven a abrir (Unreal, Steam con DRM).
#[cfg(windows)]
fn prioridad_alta(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, SetPriorityClass, ABOVE_NORMAL_PRIORITY_CLASS, PROCESS_SET_INFORMATION};
    // "Por encima de lo normal" y no "alta": así no le quita CPU al audio ni a Windows.
    unsafe {
        let h = OpenProcess(PROCESS_SET_INFORMATION, 0, pid);
        if h.is_null() {
            return false;
        }
        let ok = SetPriorityClass(h, ABOVE_NORMAL_PRIORITY_CLASS) != 0;
        CloseHandle(h);
        ok
    }
}
#[cfg(not(windows))]
fn prioridad_alta(_: u32) -> bool {
    false
}

/// v0.39: núcleos rápidos para el juego (perfil Potencia máxima, si el usuario lo marcó).
fn nucleos_rapidos(pid: u32) -> Option<usize> {
    #[cfg(windows)]
    return crate::potencia::nucleos::aplicar(pid);
    #[cfg(not(windows))]
    {
        let _ = pid;
        None
    }
}

/// Abre el juego con el perfil elegido. Avisa con el evento "juego-cerrado" al terminar.
#[tauri::command]
/// `cerrar_fondo` (v0.36): el usuario aceptó cerrar los programas de segundo plano (Extremo).
/// v10 #1: `fondo_elegidos` = .exe de segundo plano que el usuario marcó (si no llega, los de
/// la lista menos Discord, mensajería, música y torrents); `forzar` = terminarlos si no cierran.
pub async fn juego_lanzar(
    app: AppHandle,
    id: String,
    cerrar_fondo: Option<bool>,
    fondo_elegidos: Option<Vec<String>>,
    forzar: Option<bool>,
    extras: Option<Vec<String>>,
) -> Result<Vec<String>, String> {
    let fondo = match (cerrar_fondo.unwrap_or(false), fondo_elegidos) {
        (false, _) => vec![],
        (true, Some(v)) => v,
        (true, None) => crate::modo_juego::FONDO
            .iter()
            .map(|(e, _)| e.to_string())
            .filter(|e| !crate::modo_juego::NO_POR_DEFECTO.contains(&e.as_str()))
            .collect(),
    };
    let extras = extras.unwrap_or_default();
    let marcado = |x: &str| extras.iter().any(|e| e == x);
    let amd = crate::potencia::amd::OpcionesAmd {
        limitar_fps: marcado("amd_fps").then(|| {
            if marcado("amd_afmf") {
                crate::potencia::amd::fps_para_pantalla_afmf()
            } else {
                crate::potencia::amd::fps_para_pantalla()
            }
        }),
        anti_lag: marcado("amd_antilag"),
        undervolt: marcado("amd_uv"),
        overclock: marcado("amd_oc"),
        boost: marcado("amd_boost"),
        afmf: marcado("amd_afmf"),
        rsr: marcado("amd_rsr"),
        ventiladores: marcado("vent"),
    };
    let f = Fondo { exes: fondo, forzar: forzar.unwrap_or(false), oc: marcado("oc"), vent: marcado("vent"), nucleos: marcado("nucleos"), amd };
    lanzar_con(app, id, true, f).await
}

/// Programas de segundo plano que cerrar para jugar (Extremo).
#[derive(Default)]
#[cfg_attr(not(windows), allow(dead_code))]
struct Fondo {
    exes: Vec<String>,
    forzar: bool,
    /// v0.39 (Potencia máxima): extras que el usuario marcó en el aviso.
    oc: bool,
    vent: bool,
    nucleos: bool,
    /// v0.39: extras de Radeon (amd.rs, ADLX, sin admin).
    amd: crate::potencia::amd::OpcionesAmd,
}

/// Un juego abierto ya ajustó la Radeon.
static AMD_EN_USO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Respaldo de lo que REX cambió en la Radeon (para deshacerlo).
fn amd_respaldo(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join("amd_respaldo.json"))
}

/// Desde el teléfono: igual, pero el perfil «extremo» no pide administrador (va como «máximo»).
pub async fn juego_lanzar_movil(app: AppHandle, id: String) -> Result<Vec<String>, String> {
    lanzar_con(app, id, false, Fondo::default()).await
}

async fn lanzar_con(app: AppHandle, id: String, admin_permitido: bool, cerrar_fondo: Fondo) -> Result<Vec<String>, String> {
    let juego = biblioteca::leer(&app)?
        .into_iter()
        .find(|j| j.id == id)
        .ok_or("Ese juego ya no está en la biblioteca")?;
    let exe = juego.exe.clone().ok_or("No encontré el .exe de este juego. Quítalo y agrégalo de nuevo eligiendo la carpeta del .exe")?;
    if !Path::new(&exe).is_file() {
        return Err(format!(
            "El juego ya no está en {exe}. ¿Lo moviste o borraste?"
        ));
    }
    {
        let mut a = ABIERTOS.lock().map_err(|e| e.to_string())?;
        if !a.insert(id.clone()) {
            return Err("Ese juego ya está abierto".into());
        }
        marcar_juego(true);
    }
    let r = lanzar(app, id.clone(), juego, exe, admin_permitido, cerrar_fondo).await;
    if r.is_err() {
        if let Ok(mut a) = ABIERTOS.lock() {
            a.remove(&id);
            marcar_juego(!a.is_empty());
        }
    }
    r
}

/// Ayudantes que viven en la carpeta del juego y no son el juego (Unity trae
/// UnityCrashHandler64.exe): a ellos no se les da prioridad ni se les mide.
fn es_acompanante(nombre: &str) -> bool {
    let n = nombre.to_lowercase();
    ["crashhandler", "crashpad", "crashreport", "crashsender"].iter().any(|x| n.contains(x)) || n.starts_with("unins")
}

/// Proceso (que no sea `salvo` ni REX) cuyo .exe está dentro de la carpeta del juego. Si hay
/// varios, el que más memoria usa.
pub(crate) fn pid_en_carpeta(carpeta: &Path, salvo: u32) -> Option<u32> {
    let raiz = carpeta.canonicalize().ok()?;
    let Ok(mut s) = sysinfo::System::new() else { return None };
    s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let propio = std::process::id();
    s.processes()
        .iter()
        .filter(|(pid, p)| {
            let n = pid.as_u32();
            n != propio
                && n != salvo
                && !es_acompanante(&p.name().to_string_lossy())
                && p.exe().and_then(|e| e.canonicalize().ok()).is_some_and(|e| e.starts_with(&raiz))
        })
        .max_by_key(|(_, p)| p.memory())
        .map(|(pid, _)| pid.as_u32())
}

fn proceso_vivo(pid: u32) -> bool {
    let Ok(mut s) = sysinfo::System::new() else { return false };
    let p = sysinfo::Pid::from_u32(pid);
    s.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[p]), true);
    s.process(p).is_some()
}

/// Espera a que se cierre un proceso que no es hijo de REX. En Windows sin gastar nada
/// (lo avisa el sistema); si no deja, o en Linux, mirando cada 3 s.
fn esperar_proceso(pid: u32) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
        use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE};
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if !h.is_null() {
            let r = WaitForSingleObject(h, INFINITE);
            CloseHandle(h);
            if r == WAIT_OBJECT_0 {
                return;
            }
        }
    }
    while proceso_vivo(pid) {
        std::thread::sleep(Duration::from_secs(3));
    }
}

/// Liberar RAM solo ayuda si falta: queda libre menos del 35 %.
fn falta_ram(disponible: u64, total: u64) -> bool {
    total > 0 && (disponible as u128) * 100 < (total as u128) * 35
}

async fn lanzar(
    app: AppHandle,
    id: String,
    juego: biblioteca::Juego,
    exe: String,
    admin_permitido: bool,
    cerrar_fondo: Fondo,
) -> Result<Vec<String>, String> {
    let perfil = juego.acelerador.as_str();
    let mut diario = vec![format!("Perfil del acelerador: {perfil}")];
    let control = app.state::<crate::traduccion::Control>();
    let pause_traduccion = perfil != "normal"
        && control.corriendo.load(std::sync::atomic::Ordering::SeqCst)
        && !control
            .pausa
            .swap(true, std::sync::atomic::Ordering::SeqCst);
    if pause_traduccion {
        diario.push("Traducción: en pausa mientras juegas".into());
    }

    if perfil != "normal" {
        let modelos = descargar_ollama().await;
        if modelos.is_empty() {
            diario.push("Ollama: no había ningún modelo ocupando la GPU".into());
        } else {
            diario.push(format!(
                "Ollama: saqué {} de la GPU (se vuelve a cargar solo al traducir)",
                modelos.join(", ")
            ));
        }
    }
    // v0.39: «potencia» = Extremo + los extras marcados (núcleos rápidos, overclock suave).
    let es_extremo = perfil == "extremo" || perfil == "potencia";
    let es_maximo = perfil == "maximo" || es_extremo;
    let nucleos = perfil == "potencia" && cerrar_fondo.nucleos;
    let amd_op = cerrar_fondo.amd.clone();
    let amd_quiere = perfil == "potencia"
        && (amd_op.limitar_fps.is_some()
            || amd_op.anti_lag
            || amd_op.undervolt
            || amd_op.overclock
            || amd_op.boost
            || amd_op.afmf
            || amd_op.rsr
            || (amd_op.ventiladores && tauri::async_runtime::spawn_blocking(|| crate::potencia::equipo().amd.gpus.iter().any(|g| g.ventiladores)).await.unwrap_or(false)));
    if es_extremo && crate::potencia::mantener::soltar_para_jugar().await {
        diario.push("Potencia y refrigeración: apagué «Mantener al máximo»; ahora manda el perfil de este juego".into());
    }
    let cambio = if es_maximo { subir_a_maximo(&app) } else { None };
    let en_maximo = cambio.is_some();
    if es_maximo {
        diario.push(if cambio == Some("modo") {
            "Energía: modo «Mejor rendimiento» activado (tu equipo no tiene plan «Alto rendimiento»)".into()
        } else if en_maximo {
            "Energía: plan «Alto rendimiento» activado".into()
        } else {
            if cfg!(target_os = "linux") {
                "Energía: no pude poner el perfil «performance» (instala power-profiles-daemon); se deja como estaba".into()
            } else {
                "Energía: Windows no dejó cambiar el plan (se deja como estaba)".into()
            }
        });
    }
    // CAZU v0.36: gráfica de alto rendimiento para el juego, antes de abrirlo (se lee al arrancar).
    let gpu_puesta = es_maximo && crate::modo_juego::gpu_potente(&exe);
    if gpu_puesta {
        diario.push("Gráfica: este juego usa la de alto rendimiento".into());
    }
    let exe_gpu = exe.clone();
    let deshacer_tr = move |app: &AppHandle| {
        if pause_traduccion {
            app.state::<crate::traduccion::Control>()
                .pausa
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
    };

    let carpeta = Path::new(&exe)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let mut cmd = match comando_juego(&exe) {
        Ok(c) => c,
        Err(e) => {
            if en_maximo {
                bajar_de_maximo(&app);
            }
            if gpu_puesta {
                crate::modo_juego::gpu_volver(&exe_gpu);
            }
            deshacer_tr(&app);
            return Err(e);
        }
    };
    if juego.tecnologias.iter().any(|t| t == crate::herramientas::japones::MARCA) {
        diario.push(crate::herramientas::japones::vestir(&app, &exe, &mut cmd).map_or_else(|e| format!("Modo japonés: no se pudo usar. {e}"), String::from));
    }
    // Unity a menor resolución (si el jugador lo marcó): argumentos oficiales de Unity.
    let unity = match crate::unity_resolucion::pedida(juego.motor.as_deref(), &juego.tecnologias) {
        Some((w, h)) => {
            let pantalla = app.primary_monitor().ok().flatten().map(|m| (m.size().width, m.size().height));
            if pantalla.is_some_and(|p| crate::unity_resolucion::cabe(p, (w, h))) {
                let puesta = app.path().app_data_dir().ok().map(|d| crate::unity_resolucion::preparar(&d, Path::new(&exe), (w, h)));
                cmd.args(crate::unity_resolucion::argumentos((w, h)));
                diario.push(format!("Unity: abierto a {w}×{h} (si el juego pone su propia resolución, no hace caso)"));
                puesta.flatten()
            } else {
                diario.push(format!("Unity: tu pantalla no es más grande que {w}×{h}, se abre como siempre"));
                None
            }
        }
        None => None,
    };
    // Texturas mejoradas en juegos que usan DirectX 12: se les pide el 11 (lo marca la ficha).
    for a in juego.tecnologias.iter().filter_map(|t| rex_texturas::directx::argumento_dx11(t)) {
        cmd.arg(a);
        diario.push(format!("Abierto con DirectX 11 ({a}) para las texturas mejoradas"));
    }
    let devolver_unity = move |app: &AppHandle, clave: Option<String>| {
        if let (Some(c), Ok(d)) = (clave, app.path().app_data_dir()) {
            crate::unity_resolucion::devolver(&d, &c);
        }
    };
    crate::modmenu::poner_al_dia(&carpeta); // si el juego estaba en un disco desconectado al cambiar los ajustes
    let mut hijo = match cmd.current_dir(&carpeta).spawn() {
        Ok(h) => h,
        Err(e) => {
            if en_maximo {
                bajar_de_maximo(&app);
            }
            if gpu_puesta {
                crate::modo_juego::gpu_volver(&exe_gpu);
            }
            deshacer_tr(&app);
            devolver_unity(&app, unity);
            return Err(format!("No se pudo abrir el juego: {e}"));
        }
    };
    if perfil != "normal" {
        diario.push(if prioridad_alta(hijo.id()) {
            "Prioridad del juego: por encima de lo normal".into()
        } else {
            if cfg!(target_os = "linux") {
                "Prioridad: en Linux no se cambia sin permisos de administrador (se deja normal)".into()
            } else {
                "Prioridad: Windows no la dejó cambiar".into()
            }
        });
    }
    let foco = perfil != "normal";
    // CAZU v0.36: Windows nunca le baja la velocidad al juego, y en máximo/extremo usa la
    // gráfica potente (portátiles con dos gráficas; se quita al cerrar si la puso REX).
    if foco && crate::foco::sin_ahorro(hijo.id()) {
        diario.push("Juego: Windows no le bajará la velocidad aunque pierda el foco".into());
    }
    if foco {
        let n = crate::foco::activar(hijo.id());
        diario.push(if n.is_empty() {
            "Modo foco: no había programas pesados de fondo".into()
        } else {
            format!("Modo foco: {} en modo eficiencia mientras juegas", n.join(", "))
        });
    }
    if nucleos {
        diario.push(match nucleos_rapidos(hijo.id()) {
            Some(n) => format!("Núcleos rápidos: el juego usa primero {n} hilos rápidos del procesador"),
            None => "Núcleos rápidos: Windows no dejó elegirlos (se deja como estaba)".into(),
        });
    }
    // v0.39: Radeon (ADLX). Si otro juego ya la tiene ajustada, no se toca dos veces.
    let mut amd_puesto = false;
    if amd_quiere {
        match amd_respaldo(&app) {
            Some(_) if AMD_EN_USO.swap(true, std::sync::atomic::Ordering::SeqCst) => diario.push("Radeon: ya está ajustada por otro juego abierto".into()),
            Some(r) => {
                let inf = tauri::async_runtime::spawn_blocking(move || crate::potencia::amd::aplicar(&amd_op, &r))
                    .await
                    .unwrap_or_default();
                amd_puesto = true;
                diario.extend(inf.hecho.into_iter().map(|t| format!("Radeon: {t}")));
                diario.extend(inf.omitido.into_iter().map(|t| format!("Radeon (no se hizo): {t}")));
            }
            None => diario.push("Radeon: no hay carpeta de datos para el respaldo; no se toca".into()),
        }
    }
    let mut admin_pid = hijo.id();
    let mut admin_usado = false;
    if es_extremo {
        // CAZU v0.36: primero los programas de fondo sueltan la RAM que no usan (sin admin).
        let juego_pid = hijo.id();
        // Sacar de la RAM a otros programas cuesta tirones después: solo si hace falta.
        let (disponible, total) = sysinfo::System::new()
            .map(|mut s| {
                s.refresh_memory();
                (s.available_memory(), s.total_memory())
            })
            .unwrap_or((0, 0));
        let (n, mb) = if total == 0 || falta_ram(disponible, total) {
            tauri::async_runtime::spawn_blocking(move || crate::modo_juego::liberar_ram(&[juego_pid]))
                .await
                .unwrap_or((0, 0))
        } else {
            diario.push(format!("RAM: tienes {:.1} GB libres, no hizo falta liberar nada", disponible as f64 / 1_073_741_824.0));
            (0, 0)
        };
        if n > 0 {
            diario.push(format!("RAM: {n} programas de fondo soltaron unos {mb} MB que no usaban"));
        }
        admin_usado = admin_permitido && cfg!(windows);
        // Steam con DRM y lanzadores: si el primer proceso ya se cerró, el ayudante cuida al de verdad.
        if matches!(hijo.try_wait(), Ok(Some(_))) {
            admin_pid = pid_en_carpeta(&carpeta, juego_pid).unwrap_or(juego_pid);
        }
        diario.push(ayudante_admin(&app, admin_pid, admin_permitido, cerrar_fondo).await);
    }
    diario.extend(crate::optimizar::tecnologias_al_jugar(&juego.tecnologias, &carpeta));
    if juego.tecnologias.iter().any(|t| t == "magpie") && !juego.tecnologias.iter().any(|t| t == "lossless") {
        crate::reescalado::magpie_al_jugar(&app, hijo.id(), &carpeta);
    }
    crate::teclas_pc::recargar(&app);
    diario.extend(crate::ventana_juego::al_jugar(&app, &id, hijo.id(), &carpeta, &juego.tecnologias));
    let diario_inicio = diario.clone();
    crate::monitor::juego_abierto(&app, hijo.id());
    let _ = app.emit("juego-abierto", serde_json::json!({ "id": id, "nombre": juego.nombre })); // para el teléfono y la ventana
    // La voz (~410-480 MB) no hace falta mientras juegas: se suelta y vuelve sola al hablar.
    crate::voz::soltar();
    crate::traduccion::proveedores::soltar_local();
    crate::webview_ram::poca_ram(&app, true);

    // Esperar a que el juego se cierre en otro hilo, y deshacer los cambios.
    std::thread::spawn(move || {
        let inicio = Instant::now();
        let _ = hijo.wait();
        // Muchos juegos abren otro proceso y cierran el primero (Unreal con su .exe pequeño,
        // Steam con DRM, lanzadores con botón «Jugar»). Si se cerró muy pronto, se busca el
        // proceso real dentro de la carpeta del juego y se espera a ese.
        if inicio.elapsed() < Duration::from_secs(30) {
            let propio = hijo.id();
            let mut real = None;
            // Si duró poco (lanzador, Steam con DRM), hasta 1 minuto; si ya llevaba un rato, lo
            // más seguro es que lo cerraste tú: 10 s, para poder volver a abrirlo enseguida.
            // El Launcher de Rockstar tarda más: se conecta y a veces se actualiza antes de abrir el juego.
            let vueltas = if crate::rockstar::exe_de(&carpeta).is_some() {
                120
            } else if inicio.elapsed() < Duration::from_secs(8) {
                30
            } else {
                5
            };
            for _ in 0..vueltas {
                real = pid_en_carpeta(&carpeta, propio);
                if real.is_some() {
                    break;
                }
                std::thread::sleep(Duration::from_secs(2));
            }
            if let Some(pid) = real {
                crate::monitor::juego_abierto(&app, pid);
                // v0.39: lo que se le dio al primer proceso, también al juego de verdad.
                if foco {
                    prioridad_alta(pid);
                    crate::foco::sin_ahorro(pid);
                }
                if nucleos {
                    nucleos_rapidos(pid);
                }
                esperar_proceso(pid);
            }
        }
        crate::ventana_juego::al_cerrar(&id);
        let minutos = (inicio.elapsed().as_secs() + 30) / 60;
        let mut diario = diario;
        devolver_unity(&app, unity);
        let resumen = crate::monitor::juego_cerrado();
        crate::webview_ram::despertar(&app); // antes de avisarle que el juego terminó
        if let Some(r) = resumen {
            let temp = r.temp_max.map(|t| format!(", temperatura máx. {t:.0} °C")).unwrap_or_default();
            diario.push(format!(
                "Rendimiento: CPU media {:.0} % (máx. {:.0} %), GPU media {:.0} % (máx. {:.0} %), RAM máx. {:.1} GB{temp}",
                r.cpu_media, r.cpu_max, r.gpu_media, r.gpu_max, r.ram_max_gb
            ));
            diario.extend(r.freno());
        }
        #[cfg(windows)]
        {
            if admin_usado {
                let (datos, lineas): (Vec<_>, Vec<_>) = crate::admin::aviso(admin_pid).into_iter().partition(|l| l.starts_with('@'));
                diario.extend(lineas);
                if let Some(r) = datos.iter().find_map(|d| leer_reparto(d)) {
                    guardar_reparto(&app, &id, r);
                }
            }
        }
        #[cfg(not(windows))]
        let _ = (admin_usado, admin_pid);
        if amd_puesto {
            if let Some(r) = amd_respaldo(&app) {
                let inf = crate::potencia::amd::restaurar(&r);
                diario.extend(inf.hecho.into_iter().map(|t| format!("Radeon: {t}")));
                diario.extend(inf.omitido.into_iter().map(|t| format!("Radeon: {t}")));
            }
            AMD_EN_USO.store(false, std::sync::atomic::Ordering::SeqCst);
        }
        if en_maximo {
            diario.push(match bajar_de_maximo(&app) {
                Some(true) => "Energía: volví a tu plan de siempre".into(),
                Some(false) => {
                    "Energía: sigue en «Alto rendimiento» porque hay otro juego en máximo".into()
                }
                None => {
                    "Energía: no pude volver al plan anterior; revísalo en Configuración > Energía"
                        .into()
                }
            });
        }
        if gpu_puesta {
            crate::modo_juego::gpu_volver(&exe_gpu);
        }
        if foco {
            let n = crate::foco::desactivar();
            if n > 0 {
                diario.push(format!("Modo foco: {n} programa(s) de fondo volvieron a la normalidad"));
            }
        }
        if pause_traduccion {
            deshacer_tr(&app);
            diario.push("Traducción: sigue donde iba".into());
        }
        if let Ok(mut a) = ABIERTOS.lock() {
            a.remove(&id);
            marcar_juego(!a.is_empty());
            if a.is_empty() {
                crate::webview_ram::poca_ram(&app, false);
                // v10 #1: lo que cerraste para jugar (y pediste reabrir) vuelve a abrirse.
                let n = crate::modo_juego::reabrir();
                if !n.is_empty() {
                    diario.push(format!("Volví a abrir: {}", n.join(", ")));
                }
            }
        }
        let estado = app.state::<Estado>();
        if let Ok(_g) = estado.0.lock() {
            if let Ok(mut juegos) = biblioteca::leer(&app) {
                if let Some(j) = juegos.iter_mut().find(|j| j.id == id) {
                    j.minutos_jugados += minutos;
                    j.ultima_vez = Some(ahora());
                }
                let _ = biblioteca::escribir(&app, &juegos);
            }
        }
        crate::cofre::al_cerrar(&app, &id);
        let _ = app.emit(
            "juego-cerrado",
            FinDeJuego {
                id,
                minutos,
                diario,
            },
        );
        crate::actualizador::quizas_al_terminar(&app);
    });
    Ok(diario_inicio)
}

/// Resultado de las pruebas de reparto de energía de un juego (última partida medida).
#[derive(Clone, Debug, PartialEq, Serialize, serde::Deserialize)]
pub struct RepartoJuego {
    /// 0 = como lo tiene el usuario, 1 = turbo suave, 2 = sin turbo.
    pub nivel: u8,
    pub antes: f32,
    pub ahora: f32,
}

/// «@reparto|nivel|antes|ahora», como lo escribe el ayudante (admin.rs).
#[cfg_attr(not(windows), allow(dead_code))]
fn leer_reparto(l: &str) -> Option<RepartoJuego> {
    let mut p = l.strip_prefix("@reparto|")?.split('|');
    Some(RepartoJuego { nivel: p.next()?.parse().ok()?, antes: p.next()?.parse().ok()?, ahora: p.next()?.parse().ok()? })
}

fn archivo_reparto(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join("reparto.json"))
}

/// Lo medido en cada juego (por su id de la biblioteca).
pub fn repartos(app: &AppHandle) -> std::collections::BTreeMap<String, RepartoJuego> {
    archivo_reparto(app).and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

#[cfg_attr(not(windows), allow(dead_code))]
fn guardar_reparto(app: &AppHandle, id: &str, r: RepartoJuego) {
    let mut todos = repartos(app);
    todos.insert(id.into(), r);
    if let (Some(p), Ok(t)) = (archivo_reparto(app), serde_json::to_vec_pretty(&todos)) {
        let _ = std::fs::write(p, t);
    }
}

/// CAZU v0.35: perfil «extremo». Abre el ayudante de administrador (admin.rs) con el
/// aviso UAC; él solo deshace todo al cerrarse el juego, aunque REX se cierre antes.
async fn ayudante_admin(app: &AppHandle, pid: u32, permitido: bool, fondo: Fondo) -> String {
    if !permitido {
        return "Extremo: el permiso de administrador solo se pide desde el PC; este juego va en Máximo".into();
    }
    #[cfg(windows)]
    {
        let (oc, vent) = (fondo.oc, fondo.vent);
        let pm = crate::monitor::presentmon(app);
        let r = tauri::async_runtime::spawn_blocking(move || crate::admin::lanzar(pid, &fondo.exes, fondo.forzar, oc, vent, Some(pm)))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        match r {
            Ok(()) if rex_monitor::reparto::solo_integrada() => "Extremo (administrador): servicios pesados en pausa y prioridad alta de CPU y GPU. Tu gráfica es integrada y comparte la energía con el procesador: REX mira cuál frena el juego y se la reparte. Todo vuelve al cerrar el juego".into(),
            Ok(()) => format!(
                "Extremo (administrador): servicios pesados en pausa, RAM en espera liberada, procesador y gráfica a tope (turbo agresivo, sin ahorro en PCI Express) y prioridad alta de CPU y GPU{}. Todo vuelve al cerrar el juego",
                if oc { ", y overclock suave de la gráfica (se quita solo si se calienta)" } else { "" }
            ),
            Err(e) => format!("Extremo: {e}; este juego va en Máximo"),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (app, pid, fondo);
        "Extremo: el ayudante de administrador solo existe en Windows; este juego va en Máximo".into()
    }
}

#[cfg(test)]
mod pruebas_pesados {
    use super::*;

    #[test]
    fn ayudantes_no_son_el_juego() {
        for n in ["UnityCrashHandler64.exe", "crashpad_handler.exe", "CrashReportClient.exe", "unins000.exe"] {
            assert!(es_acompanante(n), "{n}");
        }
        for n in ["Juego.exe", "Crash Bandicoot.exe", "UnitedGame.exe"] {
            assert!(!es_acompanante(n), "{n}");
        }
    }

    #[test]
    fn lee_el_reparto_medido() {
        assert_eq!(leer_reparto("@reparto|2|48.0|52.3"), Some(RepartoJuego { nivel: 2, antes: 48.0, ahora: 52.3 }));
        assert_eq!(leer_reparto("Energía: algo"), None);
        assert_eq!(leer_reparto("@reparto|x"), None);
    }

    #[test]
    fn solo_libera_si_falta_ram() {
        let gb = 1u64 << 30;
        assert!(falta_ram(5 * gb, 16 * gb));
        assert!(!falta_ram(6 * gb, 16 * gb));
        assert!(!falta_ram(0, 0));
    }
}
