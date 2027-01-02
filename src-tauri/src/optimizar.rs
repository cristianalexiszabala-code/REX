//! «Optimizar para mi PC»: revisa el equipo, aplica solo ajustes seguros y reversibles,
//! y dice qué reescalado usar en cada juego. También instala y quita OptiScaler (GPL, externo).
//! Nada aquí pide administrador ni toca la BIOS, servicios o el antivirus.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const SIN_VENTANA: u32 = 0x0800_0000;

fn comando(prog: &str, args: &[&str]) -> Option<String> {
    let mut c = Command::new(prog);
    c.args(args);
    #[cfg(windows)]
    c.creation_flags(SIN_VENTANA);
    let o = c.output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Lee un valor del registro del usuario (HKCU) con reg.exe.
pub fn reg_leer(clave: &str, valor: &str) -> Option<String> {
    let s = comando("reg", &["query", clave, "/v", valor])?;
    let l = s.lines().find(|l| l.trim_start().starts_with(valor))?;
    let partes: Vec<&str> = l.split_whitespace().collect();
    Some(partes.get(2..)?.join(" "))
}
fn reg_poner(clave: &str, valor: &str, tipo: &str, dato: &str) -> bool {
    comando("reg", &["add", clave, "/v", valor, "/t", tipo, "/d", dato, "/f"]).is_some()
}
fn reg_borrar(clave: &str, valor: &str) -> bool {
    comando("reg", &["delete", clave, "/v", valor, "/f"]).is_some()
}

const DX: &str = r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences";
const DVR: &str = r"HKCU\System\GameConfigStore";
const BAR: &str = r"HKCU\Software\Microsoft\GameBar";

#[derive(Serialize, Clone, Default)]
pub struct Gpu {
    pub nombre: String,
    pub fabricante: String, // amd | nvidia | intel | otro
    pub rtx: bool,
    pub hz_actual: u32,
    pub hz_max: u32,
}

fn gpus() -> Vec<Gpu> {
    let ps = "Get-CimInstance Win32_VideoController | ForEach-Object { \"$($_.Name)|$($_.CurrentRefreshRate)|$($_.MaxRefreshRate)\" }";
    let Some(s) = comando("powershell", &["-NoProfile", "-NonInteractive", "-Command", ps]) else { return vec![] };
    s.lines()
        .filter_map(|l| {
            let p: Vec<&str> = l.trim().split('|').collect();
            let nombre = p.first()?.trim().to_string();
            if nombre.is_empty() || nombre.to_lowercase().contains("basic") || nombre.to_lowercase().contains("virtual") {
                return None;
            }
            let n = nombre.to_lowercase();
            let fabricante = if n.contains("radeon") || n.contains("amd") { "amd" } else if n.contains("nvidia") || n.contains("geforce") { "nvidia" } else if n.contains("intel") || n.contains("arc") { "intel" } else { "otro" };
            Some(Gpu {
                rtx: n.contains("rtx"),
                fabricante: fabricante.into(),
                hz_actual: p.get(1).and_then(|x| x.trim().parse().ok()).unwrap_or(0),
                hz_max: p.get(2).and_then(|x| x.trim().parse().ok()).unwrap_or(0),
                nombre,
            })
        })
        .collect()
}

#[derive(Serialize)]
pub struct Tecnologia {
    id: &'static str,
    nombre: &'static str,
    disponible: bool,
    que_hace: &'static str,
    como: String,
}

#[derive(Serialize)]
pub struct Revision {
    estado: &'static str, // ok | mejorable | info
    titulo: String,
    detalle: String,
    /// Acción que REX puede hacer solo (reversible) o ajuste de Windows que abrir.
    accion: Option<String>,
    ajuste: Option<&'static str>,
}

#[derive(Serialize)]
pub struct Analisis {
    gpus: Vec<Gpu>,
    ram_gb: f32,
    enchufado: Option<bool>,
    revisiones: Vec<Revision>,
    tecnologias: Vec<Tecnologia>,
    hay_cambios_para_deshacer: bool,
}

fn rev(estado: &'static str, titulo: impl Into<String>, detalle: impl Into<String>, accion: Option<&str>, ajuste: Option<&'static str>) -> Revision {
    Revision { estado, titulo: titulo.into(), detalle: detalle.into(), accion: accion.map(String::from), ajuste }
}

/// (velocidad admitida, velocidad a la que va) de cada módulo de RAM.
#[cfg(any(not(target_os = "linux"), test))]
fn modulos_ram(salida: &str) -> Vec<(u32, u32)> {
    salida
        .lines()
        .filter_map(|l| match l.trim().split('|').collect::<Vec<_>>().as_slice() {
            ["M", cap, vel, conf] if cap.parse::<u64>().is_ok_and(|x| x > 0) => Some((vel.parse().unwrap_or(0), conf.parse().unwrap_or(0))),
            _ => None,
        })
        .collect()
}

/// RAM y archivo de paginación, de la salida de PowerShell: líneas «M|capacidad|velocidad|configurada»
/// y «P|automático|cuántos archivos». Sin datos no dice nada.
#[cfg(any(not(target_os = "linux"), test))]
fn revisar_memoria(salida: &str, integrada: bool) -> Vec<Revision> {
    let modulos = modulos_ram(salida);
    let mut paginacion = None;
    for l in salida.lines() {
        let c: Vec<&str> = l.trim().split('|').collect();
        match c.as_slice() {
            ["P", auto, n] if !auto.is_empty() => paginacion = Some((auto.eq_ignore_ascii_case("true"), n.parse::<u32>().ok())),
            _ => {}
        }
    }
    let mut r = Vec::new();
    match modulos.len() {
        0 => {}
        1 => r.push(rev("mejorable", "Tu RAM va en un solo módulo", if integrada {
            "La gráfica integrada usa la RAM del PC: añadir otro módulo igual es lo que más sube los FPS (Notebookcheck midió casi 40 % menos con un solo módulo en la Radeon 780M). Se compra y se pone; REX no puede hacerlo."
        } else {
            "Con dos módulos iguales la RAM va al doble de ancho y algunos juegos van más fluidos. Se compra y se pone; REX no puede hacerlo."
        }, None, None)),
        n => r.push(rev("ok", format!("RAM en {n} módulos"), "La RAM puede trabajar en doble canal.", None, None)),
    }
    if let Some((vel, conf)) = modulos.iter().copied().find(|&(vel, conf)| vel > 0 && conf > 0 && u64::from(conf) * 10 < u64::from(vel) * 9) {
        r.push(rev("mejorable", "La RAM va por debajo de su velocidad", format!("Va a {conf} MT/s y admite {vel} MT/s. Se activa en la BIOS del PC (perfil XMP o EXPO). REX no lo toca."), None, None));
    }
    if paginacion == Some((false, Some(0))) {
        r.push(rev("mejorable", "Windows no tiene archivo de paginación", "Los juegos Unity se pueden cerrar de golpe al llenarse la RAM. Ponlo en automático: Configuración avanzada del sistema > Rendimiento > Opciones avanzadas > Memoria virtual.", None, None));
    }
    r
}

#[cfg(not(target_os = "linux"))]
fn leer_memoria() -> String {
    let ps = "Get-CimInstance Win32_PhysicalMemory | ForEach-Object { \"M|$($_.Capacity)|$($_.Speed)|$($_.ConfiguredClockSpeed)\" }; \
        $a = (Get-CimInstance Win32_ComputerSystem).AutomaticManagedPagefile; \
        $n = @(Get-CimInstance Win32_PageFileSetting).Count; \"P|$a|$n\"";
    comando("powershell", &["-NoProfile", "-NonInteractive", "-Command", ps]).unwrap_or_default()
}

async fn ollama_cargados() -> Vec<String> {
    let Ok(c) = reqwest::Client::builder().timeout(std::time::Duration::from_secs(2)).connect_timeout(std::time::Duration::from_millis(300)).build() else { return vec![] };
    let Ok(r) = c.get("http://127.0.0.1:11434/api/ps").send().await else { return vec![] };
    let Ok(v) = r.json::<serde_json::Value>().await else { return vec![] };
    v["models"].as_array().into_iter().flatten().filter_map(|m| m["name"].as_str().map(String::from)).collect()
}

fn antes_ruta(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_data_dir().ok()?.join("optimizar_antes.json"))
}

/// La tarjeta «Tu equipo» de Mi PC: si el procesador y la gráfica comparten energía o no.
#[derive(Serialize, Default)]
pub struct Equipo {
    /// "apu", "dedicada" o "" si no se sabe (entonces no hay tarjeta).
    tipo: &'static str,
    portatil: bool,
    procesador: String,
    graficas: Vec<rex_monitor::reparto::Grafica>,
    ram_gb: f32,
    modulos: usize,
    mhz: u32,
    fps_listo: bool,
    repartos: Vec<Repartido>,
}

#[derive(Serialize)]
pub struct Repartido {
    juego: String,
    nivel: u8,
    antes: f32,
    ahora: f32,
}

fn tipo_equipo(graficas: &[rex_monitor::reparto::Grafica]) -> &'static str {
    if graficas.is_empty() {
        ""
    } else if graficas.iter().all(|g| g.integrada) {
        "apu"
    } else {
        "dedicada"
    }
}

#[tauri::command]
pub async fn equipo_energia(app: AppHandle) -> Result<Equipo, String> {
    #[cfg(not(windows))]
    {
        let _ = (app, tipo_equipo);
        Ok(Equipo::default())
    }
    #[cfg(windows)]
    tauri::async_runtime::spawn_blocking(move || {
        let graficas = rex_monitor::reparto::graficas().to_vec();
        let tipo = tipo_equipo(&graficas);
        if tipo.is_empty() {
            return Equipo::default();
        }
        let modulos = modulos_ram(&leer_memoria());
        let (procesador, ram_gb) = sysinfo::System::new()
            .map(|mut s| {
                s.refresh_memory();
                s.refresh_cpu_all();
                (s.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default(), s.total_memory() as f32 / 1_073_741_824.0)
            })
            .unwrap_or_default();
        let juegos = crate::biblioteca::leer(&app).unwrap_or_default();
        let repartos = crate::acelerador::repartos(&app)
            .into_iter()
            .filter_map(|(id, r)| {
                let juego = juegos.iter().find(|j| j.id == id)?.nombre.clone();
                Some(Repartido { juego, nivel: r.nivel, antes: r.antes, ahora: r.ahora })
            })
            .collect();
        Equipo {
            tipo,
            portatil: !crate::potencia::energia_equipo().0,
            procesador,
            graficas,
            ram_gb,
            modulos: modulos.len(),
            mhz: modulos.iter().map(|m| m.1).filter(|v| *v > 0).min().unwrap_or(0),
            fps_listo: crate::monitor::presentmon(&app).is_file(),
            repartos,
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pc_analizar(app: AppHandle) -> Result<Analisis, String> {
    #[cfg(target_os = "linux")]
    return linux_pc::analizar(app).await;
    #[cfg(not(target_os = "linux"))]
    {
    let gpus = tauri::async_runtime::spawn_blocking(gpus).await.map_err(|e| e.to_string())?;
    let ram_gb = sysinfo::System::new().map(|mut s| { s.refresh_memory(); s.total_memory() as f32 / 1_073_741_824.0 }).unwrap_or(0.0);
    let enchufado = rex_monitor::Monitor::new().ok().and_then(|mut m| m.sample(None).battery).map(|b| b.plugged_in);
    let mut r = Vec::new();
    let memoria = tauri::async_runtime::spawn_blocking(leer_memoria).await.unwrap_or_default();
    r.extend(revisar_memoria(&memoria, rex_monitor::reparto::solo_integrada()));

    match enchufado {
        Some(false) => r.push(rev("mejorable", "Estás con batería", "En un portátil, la gráfica rinde mucho menos sin cargador. Enchúfalo para jugar.", None, None)),
        Some(true) => r.push(rev("ok", "Cargador conectado", "El equipo puede usar toda su potencia.", None, None)),
        None => {}
    }
    let modelos = ollama_cargados().await;
    if modelos.is_empty() {
        r.push(rev("ok", "La IA local no ocupa memoria", "Ollama no tiene modelos cargados ahora.", None, None));
    } else {
        r.push(rev("mejorable", format!("Ollama ocupa memoria ({})", modelos.join(", ")), "La gráfica integrada usa la misma RAM. Descargar el modelo libera varios GB para el juego; se vuelve a cargar solo al traducir.", Some("ollama"), None));
    }
    let ventana = reg_leer(DX, "DirectXUserGlobalSettings").unwrap_or_default();
    if ventana.contains("SwapEffectUpgradeEnable=1") {
        r.push(rev("ok", "Optimizaciones para juegos en ventana: activas", "Menos retraso y mejor ritmo de imagen en juegos DX10/DX11 en ventana.", None, None));
    } else {
        r.push(rev("mejorable", "Optimizaciones para juegos en ventana: apagadas", "Windows 11 puede dar menos retraso y mejor ritmo de imagen a los juegos en ventana. REX lo activa y puedes deshacerlo.", Some("ventana"), Some("ms-settings:display-advancedgraphics")));
    }
    if reg_leer(DVR, "GameDVR_Enabled").map(|v| v.ends_with('1')).unwrap_or(false) {
        r.push(rev("mejorable", "Grabación en segundo plano encendida", "La Xbox Game Bar graba mientras juegas y causa tirones periódicos. REX la apaga y puedes deshacerlo.", Some("dvr"), Some("ms-settings:gaming-captures")));
    } else {
        r.push(rev("ok", "Sin grabación en segundo plano", "La Xbox Game Bar no está grabando mientras juegas.", None, None));
    }
    if reg_leer(BAR, "AutoGameModeEnabled").map(|v| v.ends_with('0')).unwrap_or(false) {
        r.push(rev("mejorable", "Modo Juego apagado", "Con el Modo Juego, Windows no instala actualizaciones ni molesta mientras juegas.", None, Some("ms-settings:gaming-gamemode")));
    } else {
        r.push(rev("ok", "Modo Juego activo", "Windows prioriza el juego y no lo interrumpe.", None, None));
    }
    if let Some(g) = gpus.iter().find(|g| g.hz_max > 0 && g.hz_actual > 0 && g.hz_actual + 5 < g.hz_max) {
        r.push(rev("mejorable", format!("Pantalla a {} Hz de {} Hz posibles", g.hz_actual, g.hz_max), "Sube la frecuencia de la pantalla al máximo para que el juego se vea más fluido.", None, Some("ms-settings:display-advanced")));
    }
    // CAZU v0.35: cosas que solo se avisan. Cambian la seguridad o piden reiniciar: decide el usuario.
    let dg = r"HKLM\SYSTEM\CurrentControlSet\Control\DeviceGuard\Scenarios\HypervisorEnforcedCodeIntegrity";
    if reg_leer(dg, "Enabled").is_some_and(|v| v.ends_with('1')) {
        r.push(rev("info", "Integridad de memoria encendida", "Protege Windows contra drivers dañinos, pero en algunos juegos baja los FPS. Microsoft dice que se puede apagar para jugar y volver a encender después: Seguridad de Windows > Seguridad del dispositivo > Aislamiento del núcleo (pide reiniciar). REX no la toca: tú decides.", None, None));
    }
    if reg_leer(r"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode").is_some_and(|v| v.ends_with('1')) {
        r.push(rev("mejorable", "Programación de GPU acelerada por hardware: apagada", "La necesitan los cuadros generados (DLSS y otros) y suele dar menos retraso. Actívala en Configuración > Pantalla > Gráficos y reinicia el PC.", None, Some("ms-settings:display-advancedgraphics")));
    }
    r.push(rev("info", "Antivirus y juegos", "Si un juego da tirones al cargar, puedes añadir solo su carpeta a las exclusiones de Seguridad de Windows. Esa carpeta queda menos protegida; REX no lo hace solo.", None, None));
    r.push(rev("info", "No molestar al jugar", "Windows 11 puede silenciar las notificaciones mientras juegas. Revisa que «Activar No molestar automáticamente al jugar» esté encendido.", None, Some("ms-settings:notifications")));

    let amd = gpus.iter().any(|g| g.fabricante == "amd");
    let rtx = gpus.iter().any(|g| g.rtx);
    let intel = gpus.iter().any(|g| g.fabricante == "intel");
    let tecnologias = vec![
        Tecnologia { id: "hypr", nombre: "HYPR-RX (AMD)", disponible: amd, que_hace: "Un clic que activa RSR, AFMF, Anti-Lag y Boost en el panel de AMD.", como: if amd { "Abre AMD Software: Adrenalin > Gaming > Gráficos y elige HYPR-RX (o HYPR-RX Eco con batería).".into() } else { "Necesita una gráfica AMD.".into() } },
        Tecnologia { id: "rsr", nombre: "Radeon Super Resolution", disponible: amd, que_hace: "Reescala cualquier juego en pantalla completa: baja la resolución dentro del juego y RSR la sube.", como: if amd { "En Adrenalin activa «Radeon Super Resolution» y en el juego elige una resolución menor, por ejemplo 1280×720.".into() } else { "Necesita una gráfica AMD.".into() } },
        Tecnologia { id: "afmf", nombre: "AMD Fluid Motion Frames", disponible: amd, que_hace: "Genera cuadros intermedios en juegos DX11/DX12; se siente el doble de fluido.", como: if amd { "Actívalo en Adrenalin solo si el juego ya va a 50–60 FPS; con menos añade retraso.".into() } else { "Necesita una gráfica AMD.".into() } },
        Tecnologia { id: "dlss", nombre: "DLSS 4 / 4.5 / 5", disponible: rtx, que_hace: "Reescalado y cuadros generados con IA de NVIDIA.", como: if rtx { "Actívalo en las opciones gráficas del juego o en la app de NVIDIA.".into() } else { "DLSS necesita una tarjeta NVIDIA RTX; en tu equipo usa FSR o XeSS.".into() } },
        Tecnologia { id: "xess", nombre: "XeSS", disponible: true, que_hace: "Reescalado de Intel; también funciona en AMD y NVIDIA.", como: if intel { "Úsalo en las opciones del juego si lo trae.".into() } else { "Úsalo si el juego lo trae, o cámbialo por DLSS con OptiScaler.".into() } },
        Tecnologia { id: "fsr", nombre: "FSR 3.1 con OptiScaler", disponible: true, que_hace: "En juegos que traen DLSS, XeSS o FSR 2+, los cambia por FSR 3.1 y añade cuadros generados.", como: "Ábrelo desde la ficha del juego en la Biblioteca: REX detecta si se puede y lo instala con copia.".into() },
        Tecnologia { id: "fsr4", nombre: "FSR 4", disponible: false, que_hace: "El reescalado con IA más nuevo de AMD.", como: "Aún no llega a las gráficas integradas RDNA 3 como la 780M; REX lo ofrecerá cuando el driver lo traiga.".into() },
        Tecnologia { id: "magpie", nombre: "Magpie", disponible: true, que_hace: "Pone a pantalla completa juegos en ventana (RPG Maker, novelas visuales) con FSR 1 o escalado de píxel perfecto.", como: "Instálalo (gratis) desde aquí y REX lo activa solo sobre el juego.".into() },
        Tecnologia { id: "lossless", nombre: "Lossless Scaling", disponible: true, que_hace: "Reescalado y cuadros generados en cualquier ventana.", como: "Es de pago en Steam; si lo tienes, REX lo abre junto al juego.".into() },
    ];
    let hay = antes_ruta(&app).is_some_and(|p| p.exists());
    Ok(Analisis { gpus, ram_gb, enchufado, revisiones: r, tecnologias, hay_cambios_para_deshacer: hay })
    }
}

/// CAZU (Linux): la misma revisión, pero con lo que existe en Linux. Nada pide
/// administrador: REX solo mira y explica; lo único que hace solo es liberar Ollama.
#[cfg(target_os = "linux")]
mod linux_pc {
    use super::*;

    fn hay(prog: &str) -> bool {
        std::env::var_os("PATH").is_some_and(|ps| std::env::split_paths(&ps).any(|d| d.join(prog).is_file()))
    }

    pub fn gpus() -> Vec<Gpu> {
        let mut v = Vec::new();
        if let Some(s) = comando("lspci", &[]) {
            for l in s.lines().filter(|l| l.contains("VGA") || l.contains("3D controller") || l.contains("Display controller")) {
                let nombre = l.splitn(2, ": ").nth(1).unwrap_or(l).trim().to_string();
                let n = nombre.to_lowercase();
                let fabricante = if n.contains("amd") || n.contains("ati ") || n.contains("radeon") { "amd" } else if n.contains("nvidia") { "nvidia" } else if n.contains("intel") { "intel" } else { "otro" };
                v.push(Gpu { rtx: n.contains("rtx"), fabricante: fabricante.into(), hz_actual: 0, hz_max: 0, nombre });
            }
        }
        if v.is_empty() {
            // Sin lspci: el fabricante sale del número de /sys/class/drm.
            for e in std::fs::read_dir("/sys/class/drm").into_iter().flatten().flatten() {
                let n = e.file_name().to_string_lossy().to_string();
                if !n.starts_with("card") || n.contains('-') {
                    continue;
                }
                let id = std::fs::read_to_string(e.path().join("device/vendor")).unwrap_or_default();
                let (f, nombre) = match id.trim() {
                    "0x1002" => ("amd", "Gráfica AMD"),
                    "0x10de" => ("nvidia", "Gráfica NVIDIA"),
                    "0x8086" => ("intel", "Gráfica Intel"),
                    _ => continue,
                };
                v.push(Gpu { nombre: nombre.into(), fabricante: f.into(), ..Default::default() });
            }
        }
        v
    }

    pub async fn analizar(app: AppHandle) -> Result<Analisis, String> {
        let gpus = tauri::async_runtime::spawn_blocking(gpus).await.map_err(|e| e.to_string())?;
        let ram_gb = sysinfo::System::new().map(|mut s| { s.refresh_memory(); s.total_memory() as f32 / 1_073_741_824.0 }).unwrap_or(0.0);
        let enchufado = rex_monitor::Monitor::new().ok().and_then(|mut m| m.sample(None).battery).map(|b| b.plugged_in);
        let mut r = Vec::new();
        match enchufado {
            Some(false) => r.push(rev("mejorable", "Estás con batería", "En un portátil, la gráfica rinde mucho menos sin cargador. Enchúfalo para jugar.", None, None)),
            Some(true) => r.push(rev("ok", "Cargador conectado", "El equipo puede usar toda su potencia.", None, None)),
            None => {}
        }
        let modelos = ollama_cargados().await;
        if modelos.is_empty() {
            r.push(rev("ok", "La IA local no ocupa memoria", "Ollama no tiene modelos cargados ahora.", None, None));
        } else {
            r.push(rev("mejorable", format!("Ollama ocupa memoria ({})", modelos.join(", ")), "Descargar el modelo libera varios GB para el juego; se vuelve a cargar solo al traducir.", Some("ollama"), None));
        }
        if hay("gamemoded") || hay("gamemoderun") {
            r.push(rev("ok", "GameMode instalado", "Para usarlo en Steam pon en las opciones de lanzamiento del juego: gamemoderun %command%", None, None));
        } else {
            r.push(rev("mejorable", "GameMode no está instalado", "GameMode (de Feral) sube el rendimiento de la CPU mientras juegas. Instálalo con: sudo apt install gamemode", None, None));
        }
        match comando("powerprofilesctl", &["get"]).map(|s| s.trim().to_string()) {
            Some(p) if p == "power-saver" => r.push(rev("mejorable", "Perfil de energía: ahorro", "Con el perfil de ahorro los juegos van más lentos. El acelerador «Máximo» de REX pone «performance» mientras juegas y luego lo devuelve.", None, None)),
            Some(p) => r.push(rev("ok", format!("Perfil de energía: {p}"), "El acelerador «Máximo» de REX pone «performance» mientras juegas y luego lo devuelve.", None, None)),
            None => r.push(rev("info", "Sin perfiles de energía", "Instala power-profiles-daemon para que el acelerador «Máximo» pueda subir la potencia mientras juegas.", None, None)),
        }
        if hay("mangohud") {
            r.push(rev("ok", "MangoHud instalado", "Para ver FPS y temperaturas en el juego: mangohud %command% en Steam.", None, None));
        } else {
            r.push(rev("info", "Contador de FPS (MangoHud)", "Si quieres ver FPS dentro del juego: sudo apt install mangohud", None, None));
        }
        if !hay("wine") && !hay("umu-run") {
            r.push(rev("info", "Juegos de Windows", "Para abrir .exe desde la biblioteca de REX instala Wine (sudo apt install wine) o usa Steam con Proton.", None, None));
        }
        let amd = gpus.iter().any(|g| g.fabricante == "amd");
        let rtx = gpus.iter().any(|g| g.rtx);
        let tecnologias = vec![
            Tecnologia { id: "fsr", nombre: "FSR con Proton", disponible: true, que_hace: "Reescala cualquier juego de Windows en Steam: eliges una resolución menor y se ve nítido.", como: "En las opciones de lanzamiento del juego en Steam: WINE_FULLSCREEN_FSR=1 %command% (con Proton GE o Proton Experimental).".into() },
            Tecnologia { id: "gamescope", nombre: "Gamescope", disponible: hay("gamescope"), que_hace: "Ventana especial de Valve que reescala con FSR o píxel perfecto (como Magpie en Windows).", como: if hay("gamescope") { "Opciones de lanzamiento: gamescope -F fsr -w 1280 -h 720 -f -- %command%".into() } else { "Instálalo: sudo apt install gamescope".into() } },
            Tecnologia { id: "dlss", nombre: "DLSS", disponible: rtx, que_hace: "Reescalado con IA de NVIDIA; funciona en Proton.", como: if rtx { "Opciones de lanzamiento: PROTON_ENABLE_NVAPI=1 %command% y actívalo dentro del juego.".into() } else { "Necesita una NVIDIA RTX; usa FSR.".into() } },
            Tecnologia { id: "lossless", nombre: "Cuadros generados (lsfg-vk)", disponible: true, que_hace: "Lleva los cuadros generados de Lossless Scaling a Linux.", como: "Necesita Lossless Scaling comprado en Steam y lsfg-vk (github.com/PancakeTAS/lsfg-vk).".into() },
            Tecnologia { id: "afmf", nombre: "AMD Adrenalin (RSR, AFMF, HYPR-RX)", disponible: false, que_hace: "El panel de AMD solo existe en Windows.", como: if amd { "En Linux usa FSR con Proton o Gamescope, arriba.".into() } else { "Solo en Windows.".into() } },
            Tecnologia { id: "magpie", nombre: "Magpie", disponible: false, que_hace: "Solo existe en Windows.", como: "En Linux usa Gamescope, arriba.".into() },
        ];
        let hay_cambios = antes_ruta(&app).is_some_and(|p| p.exists());
        Ok(Analisis { gpus, ram_gb, enchufado, revisiones: r, tecnologias, hay_cambios_para_deshacer: hay_cambios })
    }
}

/// Valores anteriores, para deshacer.
/// Fuera: None = REX no lo tocó. Dentro: None = el valor no existía (al deshacer se borra).
#[derive(Serialize, Deserialize, Default)]
struct Antes {
    #[serde(default)]
    v: u8,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "tocado")]
    ventana: Option<Option<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "tocado")]
    dvr: Option<Option<String>>,
}

/// Sin esto, serde lee `null` como «no lo tocó» y deshacer no hacía nada.
fn tocado<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Option<String>>, D::Error> {
    Option::<String>::deserialize(d).map(Some)
}

fn leer_antes(b: &[u8]) -> Option<Antes> {
    let mut a: Antes = serde_json::from_slice(b).ok()?;
    // Hasta la v0.41 se escribían siempre los dos: `null` en «dvr» era «no lo tocó» (solo se apaga
    // si estaba encendido) y en «ventana» solo es seguro que no existía si no hubo otro cambio.
    if a.v < 2 {
        if a.dvr == Some(None) {
            a.dvr = None;
        } else if a.ventana == Some(None) {
            a.ventana = None;
        }
        a.v = 2;
    }
    Some(a)
}

#[tauri::command]
pub async fn pc_optimizar(app: AppHandle, acciones: Vec<String>) -> Result<Vec<String>, String> {
    let pedidas: Vec<String> = acciones.iter().filter(|a| *a == "ventana" || *a == "dvr").cloned().collect();
    let ruta = antes_ruta(&app).ok_or("Sin carpeta de datos")?;
    let mut antes: Antes = std::fs::read(&ruta).ok().and_then(|b| leer_antes(&b)).unwrap_or_default();
    let mut hecho = Vec::new();
    for a in acciones {
        match a.as_str() {
            "ollama" => {
                let m = ollama_cargados().await;
                let c = reqwest::Client::new();
                for n in &m {
                    let _ = c.post("http://127.0.0.1:11434/api/generate").json(&serde_json::json!({ "model": n, "keep_alive": 0 })).send().await;
                }
                hecho.push(format!("Ollama: memoria liberada ({})", m.join(", ")));
            }
            "ventana" => {
                let actual = reg_leer(DX, "DirectXUserGlobalSettings");
                if antes.ventana.is_none() {
                    antes.ventana = Some(actual.clone());
                }
                let base = actual.unwrap_or_default().split(';').filter(|p| !p.is_empty() && !p.starts_with("SwapEffectUpgradeEnable")).map(String::from).collect::<Vec<_>>();
                let nuevo = base.into_iter().chain(["SwapEffectUpgradeEnable=1".to_string()]).collect::<Vec<_>>().join(";") + ";";
                if reg_poner(DX, "DirectXUserGlobalSettings", "REG_SZ", &nuevo) {
                    hecho.push("Optimizaciones para juegos en ventana: activadas".into());
                }
            }
            "dvr" => {
                if antes.dvr.is_none() {
                    antes.dvr = Some(reg_leer(DVR, "GameDVR_Enabled"));
                }
                if reg_poner(DVR, "GameDVR_Enabled", "REG_DWORD", "0") {
                    hecho.push("Grabación en segundo plano: apagada".into());
                }
            }
            otra => return Err(format!("Acción desconocida: {otra}")),
        }
    }
    if antes.ventana.is_some() || antes.dvr.is_some() {
        antes.v = 2;
        let _ = std::fs::create_dir_all(ruta.parent().unwrap());
        std::fs::write(&ruta, serde_json::to_vec(&antes).unwrap()).map_err(|e| e.to_string())?;
    }
    if !pedidas.is_empty() && !hecho.is_empty() {
        let mut detalles = hecho.clone();
        detalles.push(format!("acciones:{}", pedidas.join(",")));
        crate::historial::anotar(
            &app,
            crate::historial::Nueva {
                tipo: "pc",
                carpeta: String::new(),
                resumen: "Optimizar para mi PC (ajustes de Windows)".into(),
                detalles,
                reversa: crate::historial::Reversa::PcVolver,
            },
        );
    }
    Ok(hecho)
}

#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn pc_deshacer(app: AppHandle) -> Result<Vec<String>, String> {
    let ruta = antes_ruta(&app).ok_or("Sin carpeta de datos")?;
    let (hecho, acciones) = deshacer_en(&ruta)?;
    crate::historial::anotar(
        &app,
        crate::historial::Nueva {
            tipo: "pc",
            carpeta: String::new(),
            resumen: "Ajustes de Windows: como estaban".into(),
            detalles: hecho.clone(),
            reversa: crate::historial::Reversa::PcPoner { acciones },
        },
    );
    Ok(hecho)
}

/// Devuelve los ajustes de Windows guardados en `ruta` y la borra: (qué se hizo, acciones).
/// También la usa el desinstalador (desinstalar.rs).
pub fn deshacer_en(ruta: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    let antes = leer_antes(&std::fs::read(ruta).map_err(|_| "No hay cambios que deshacer")?).ok_or("No pude leer los ajustes guardados")?;
    let mut hecho = Vec::new();
    let volver = |clave: &str, valor: &str, tipo: &str, v: &Option<String>| match v {
        Some(x) => {
            let dato = if tipo == "REG_DWORD" { x.trim_start_matches("0x").parse::<u32>().map(|n| n.to_string()).unwrap_or_else(|_| u32::from_str_radix(x.trim_start_matches("0x"), 16).unwrap_or(0).to_string()) } else { x.clone() };
            reg_poner(clave, valor, tipo, &dato)
        }
        None => reg_borrar(clave, valor) || reg_leer(clave, valor).is_none(),
    };
    if let Some(v) = &antes.ventana {
        if volver(DX, "DirectXUserGlobalSettings", "REG_SZ", v) {
            hecho.push("Juegos en ventana: como estaba".into());
        }
    }
    if let Some(v) = &antes.dvr {
        if volver(DVR, "GameDVR_Enabled", "REG_DWORD", v) {
            hecho.push("Grabación en segundo plano: como estaba".into());
        }
    }
    if hecho.len() < antes.ventana.is_some() as usize + antes.dvr.is_some() as usize {
        return Err("Windows no me dejó devolver todos los ajustes. Guardé cómo estaban: prueba otra vez.".into());
    }
    let _ = std::fs::remove_file(ruta);
    let mut acciones = Vec::new();
    if antes.ventana.is_some() {
        acciones.push("ventana".to_string());
    }
    if antes.dvr.is_some() {
        acciones.push("dvr".to_string());
    }
    Ok((hecho, acciones))
}

/// Abre una página de Configuración de Windows (solo ms-settings:).
#[tauri::command]
pub fn abrir_ajuste(uri: String) -> Result<(), String> {
    const PERMITIDOS: &[&str] = &[
        "ms-settings:display-advancedgraphics",
        "ms-settings:gaming-captures",
        "ms-settings:gaming-gamemode",
        "ms-settings:display-advanced",
        "ms-settings:notifications",
    ];
    if !PERMITIDOS.contains(&uri.as_str()) {
        return Err("Ajuste no permitido".into());
    }
    if cfg!(target_os = "linux") {
        return Err("Ese es un ajuste de Windows; en Linux no existe".into());
    }
    Command::new("explorer.exe").arg(&uri).spawn().map(|_| ()).map_err(|e| format!("No pude abrir Configuración: {e}"))
}

/* ---------------- reescalado por juego ---------------- */

#[derive(Serialize, Default)]
pub struct Reescalado {
    api: Vec<&'static str>,
    trae: Vec<&'static str>,
    optiscaler: Option<String>, // nombre con el que está instalado
    se_puede_optiscaler: bool,
    recomendacion: String,
    carpeta_exe: String,
}

const MARCAS: &[(&str, &str)] = &[("nvngx_dlss.dll", "DLSS"), ("libxess.dll", "XeSS"), ("ffx_fsr2_api", "FSR 2"), ("amd_fidelityfx", "FSR 3"), ("ffx_backend", "FSR 3"), ("sl.interposer.dll", "DLSS (Streamline)")];
const PROXIES: &[&str] = &["dxgi.dll", "winmm.dll", "version.dll", "dbghelp.dll", "wininet.dll", "winhttp.dll"];
const MANIFIESTO: &str = "rex_optiscaler.json";

fn contiene(datos: &[u8], aguja: &[u8]) -> bool {
    datos.windows(aguja.len()).any(|w| w.eq_ignore_ascii_case(aguja))
}

const GRAFICAS: [(&[u8], &str); 5] = [(b"d3d12.dll", "DirectX 12"), (b"d3d11.dll", "DirectX 11"), (b"vulkan-1.dll", "Vulkan"), (b"d3d9.dll", "DirectX 9"), (b"opengl32.dll", "OpenGL")];

/// Qué API gráficas usa un .exe o .dll, sin leerlo entero (A6).
/// 1) Tabla de importaciones normal y diferida (lo que Windows carga al abrirlo).
/// 2) Si ahí no hay ninguna (Unity y Unreal suelen cargarlas con LoadLibrary), busca el nombre
///    solo en las secciones de datos (.rdata/.data), en ASCII y en UTF-16.
/// 3) Si no es un PE válido, búsqueda por trozos en los primeros 96 MB, como antes, pero sin
///    cargarlos todos en memoria.
pub fn apis_graficas(binario: &Path) -> Vec<&'static str> {
    let Ok(f) = std::fs::File::open(binario) else { return Vec::new() };
    let cache = object::ReadCache::new(f);
    let por_pe = match object::FileKind::parse(&cache) {
        Ok(object::FileKind::Pe32) => apis_pe::<object::pe::ImageNtHeaders32>(&cache),
        Ok(object::FileKind::Pe64) => apis_pe::<object::pe::ImageNtHeaders64>(&cache),
        _ => None,
    };
    por_pe.unwrap_or_else(|| apis_por_trozos(binario, 96 << 20))
}

fn apis_en_nombres<'a>(nombres: impl Iterator<Item = &'a [u8]>) -> Vec<&'static str> {
    let nombres: Vec<&[u8]> = nombres.collect();
    GRAFICAS.iter().filter(|(dll, _)| nombres.iter().any(|n| n.eq_ignore_ascii_case(dll))).map(|(_, api)| *api).collect()
}

fn apis_en_bytes(b: &[u8]) -> Vec<&'static str> {
    GRAFICAS.iter().filter(|(dll, _)| contiene(b, dll) || contiene(b, &utf16(dll))).map(|(_, api)| *api).collect()
}

fn utf16(ascii: &[u8]) -> Vec<u8> {
    ascii.iter().flat_map(|&c| [c, 0]).collect()
}

fn apis_pe<Pe: object::read::pe::ImageNtHeaders>(cache: &object::ReadCache<std::fs::File>) -> Option<Vec<&'static str>> {
    use object::LittleEndian as LE;
    let pe = object::read::pe::PeFile::<Pe, _>::parse(cache).ok()?;
    let mut nombres: Vec<&[u8]> = Vec::new();
    if let Ok(Some(t)) = pe.import_table() {
        if let Ok(mut it) = t.descriptors() {
            while let Ok(Some(d)) = it.next() {
                if let Ok(n) = t.name(d.name.get(LE)) {
                    nombres.push(n);
                }
            }
        }
    }
    if let Ok(Some(t)) = pe.delay_load_import_table() {
        if let Ok(mut it) = t.descriptors() {
            while let Ok(Some(d)) = it.next() {
                if let Ok(n) = t.name(d.dll_name_rva.get(LE)) {
                    nombres.push(n);
                }
            }
        }
    }
    let mut apis = apis_en_nombres(nombres.into_iter());
    if apis.is_empty() {
        // Carga dinámica: el nombre de la DLL solo aparece como texto en las secciones de datos.
        for s in pe.section_table().iter() {
            let nombre = s.name.split(|&c| c == 0).next().unwrap_or(&[]);
            if nombre == b".rdata" || nombre == b".data" {
                if let Ok(b) = s.pe_data(cache) {
                    for a in apis_en_bytes(b) {
                        if !apis.contains(&a) {
                            apis.push(a);
                        }
                    }
                }
            }
        }
        apis.sort_by_key(|a| GRAFICAS.iter().position(|(_, x)| x == a));
    }
    Some(apis)
}

/// Búsqueda por trozos de 4 MB (con solape) para archivos que no son PE.
fn apis_por_trozos(p: &Path, max: u64) -> Vec<&'static str> {
    use std::io::Read;
    let Ok(f) = std::fs::File::open(p) else { return Vec::new() };
    let mut f = f.take(max);
    let solape = 2 * GRAFICAS.iter().map(|(d, _)| d.len()).max().unwrap_or(0);
    let (mut buf, mut previo) = (vec![0u8; 4 << 20], Vec::<u8>::new());
    let mut vistas = Vec::new();
    loop {
        let n = match f.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        previo.extend_from_slice(&buf[..n]);
        for a in apis_en_bytes(&previo) {
            if !vistas.contains(&a) {
                vistas.push(a);
            }
        }
        if vistas.len() == GRAFICAS.len() {
            break;
        }
        let corte = previo.len().saturating_sub(solape);
        previo.drain(..corte);
    }
    vistas.sort_by_key(|a| GRAFICAS.iter().position(|(_, x)| x == a));
    vistas
}

/// El archivo que de verdad carga DirectX/Vulkan, y donde debe ir OptiScaler.
pub fn motor_binario(exe: &Path) -> PathBuf {
    let carpeta = exe.parent().unwrap_or(Path::new("."));
    let unity = carpeta.join("UnityPlayer.dll");
    if unity.is_file() {
        return unity;
    }
    // Unreal: <Juego>/Binaries/Win64/<Juego>-Win64-Shipping.exe
    if let Ok(rd) = std::fs::read_dir(carpeta) {
        for e in rd.flatten() {
            let w = e.path().join("Binaries").join("Win64");
            if let Ok(rd2) = std::fs::read_dir(&w) {
                for f in rd2.flatten() {
                    let n = f.file_name().to_string_lossy().to_lowercase();
                    if n.ends_with("-shipping.exe") {
                        return f.path();
                    }
                }
            }
        }
    }
    exe.to_path_buf()
}

pub fn analizar_juego(exe: &Path) -> Reescalado {
    let carpeta = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    let mut r = Reescalado { carpeta_exe: carpeta.display().to_string(), ..Default::default() };
    // En Unity las importaciones gráficas están en UnityPlayer.dll; en Unreal, en el -Shipping.exe.
    let binario = motor_binario(exe);
    r.carpeta_exe = binario.parent().map(|p| p.display().to_string()).unwrap_or(r.carpeta_exe);
    r.api = apis_graficas(&binario);
    // Busca reescaladores en la carpeta del juego (dos niveles, como Unreal: Binaries/Win64 y Plugins).
    let mut pila = vec![(carpeta.clone(), 0)];
    while let Some((d, n)) = pila.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let nombre = e.file_name().to_string_lossy().to_lowercase();
            if e.path().is_dir() {
                if n < 3 {
                    pila.push((e.path(), n + 1));
                }
            } else if let Some((_, que)) = MARCAS.iter().find(|(m, _)| nombre.starts_with(m)) {
                if !r.trae.contains(que) {
                    r.trae.push(que);
                }
            }
        }
    }
    if let Ok(b) = std::fs::read(binario.parent().unwrap_or(&carpeta).join(MANIFIESTO)) {
        r.optiscaler = serde_json::from_slice::<Manifiesto>(&b).ok().map(|m| m.proxy);
    }
    let dx = r.api.iter().any(|a| a.starts_with("DirectX 1"));
    r.se_puede_optiscaler = dx && !r.trae.is_empty();
    r.recomendacion = if !r.trae.is_empty() && dx {
        format!("Trae {}: activa FSR en el juego si lo tiene; si solo trae DLSS o XeSS, instala OptiScaler para cambiarlo por FSR 3.1.", r.trae.join(", "))
    } else if r.api.contains(&"DirectX 12") {
        "DX12 sin reescalador propio: usa RSR (pantalla completa) o Magpie/Lossless Scaling (ventana). OptiScaler solo podría añadir cuadros generados (experimental).".into()
    } else if r.api.is_empty() || r.api.contains(&"OpenGL") || r.api.contains(&"DirectX 9") {
        "Juego ligero o 2D: usa Magpie para verlo a pantalla completa nítido. Con RSR, si va en pantalla completa.".into()
    } else {
        "Sin reescalador propio: usa RSR en pantalla completa, o Magpie/Lossless Scaling si va en ventana.".into()
    };
    // Vía universal: cualquier juego puede tener reescalado y cuadros generados.
    r.recomendacion.push_str(if dx {
        " Cuadros generados: AFMF (AMD, gratis) en DX11/DX12, o Lossless Scaling en cualquier juego. Con OptiScaler también puedes activar los de FSR 3 en su menú (tecla Inicio)."
    } else {
        " Cuadros generados: Lossless Scaling funciona en cualquier juego, incluso en ventana; AFMF de AMD solo en DX11/DX12."
    });
    r
}

pub fn juego_reescalado_sync(exe: String) -> Result<Reescalado, String> {
    let p = PathBuf::from(&exe);
    if !p.is_file() {
        return Err("No encuentro el .exe del juego".into());
    }
    Ok(analizar_juego(&p))
}

#[derive(Serialize, Deserialize)]
struct Manifiesto {
    proxy: String,
    version: String,
    /// Archivos que REX puso (relativos a la carpeta del .exe).
    puestos: Vec<String>,
    /// Archivos que ya existían y se guardaron como .rexbak.
    respaldos: Vec<String>,
}

#[derive(Serialize, Clone)]
struct AvanceOpti {
    hechos: u64,
    total: Option<u64>,
    fase: &'static str,
}

/// Versión probada de OptiScaler y la huella de su archivo: nunca se instala otra cosa.
const OPTI_VERSION: &str = "v0.9.5";
const OPTI_URL: &str = "https://github.com/optiscaler/OptiScaler/releases/download/v0.9.5/Optiscaler_0.9.5-final.20261116.7z";
const OPTI_SHA256: &str = "77e3ed76bed04e1fb32bacb5a72799ff172f3da22ed5231c0cf3e84fe6761662";

async fn bajar_optiscaler(app: &AppHandle) -> Result<(PathBuf, String), String> {
    let base = app.path().app_data_dir().map_err(|e| e.to_string())?.join("herramientas").join("optiscaler");
    let c = reqwest::Client::builder().user_agent("REX").build().map_err(|e| e.to_string())?;
    let version = OPTI_VERSION.to_string();
    let dir = base.join(&version);
    if dir.join("OptiScaler.dll").exists() {
        return Ok((dir, version));
    }
    let url = OPTI_URL.to_string();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let arch = dir.join(if url.ends_with(".zip") { "o.zip" } else { "o.7z" });
    let mut resp = c.get(&url).send().await.map_err(|e| e.to_string())?.error_for_status().map_err(|e| e.to_string())?;
    let total = resp.content_length();
    let mut f = std::fs::File::create(&arch).map_err(|e| e.to_string())?;
    let (mut hechos, mut ultimo) = (0u64, 0u64);
    while let Some(t) = resp.chunk().await.map_err(|e| e.to_string())? {
        std::io::Write::write_all(&mut f, &t).map_err(|e| e.to_string())?;
        hechos += t.len() as u64;
        if hechos - ultimo > 1 << 20 {
            ultimo = hechos;
            let _ = app.emit("optiscaler-descarga", AvanceOpti { hechos, total, fase: "bajando" });
        }
    }
    drop(f);
    let huella = {
        use sha2::{Digest, Sha256};
        let datos = std::fs::read(&arch).map_err(|e| e.to_string())?;
        Sha256::digest(&datos).iter().map(|b| format!("{b:02x}")).collect::<String>()
    };
    if huella != OPTI_SHA256 {
        let _ = std::fs::remove_dir_all(&dir);
        return Err("El archivo de OptiScaler no es el que REX conoce (la huella no coincide); no lo instalo por seguridad.".into());
    }
    let _ = app.emit("optiscaler-descarga", AvanceOpti { hechos, total, fase: "descomprimiendo" });
    // Dentro de REX: el tar de Windows 10 no abre .7z.
    let (a, d) = (arch.clone(), dir.clone());
    let ok = tauri::async_runtime::spawn_blocking(move || sevenz_rust2::decompress_file(&a, &d).is_ok()).await.unwrap_or(false);
    let _ = std::fs::remove_file(&arch);
    if !ok || !dir.join("OptiScaler.dll").exists() {
        let _ = std::fs::remove_dir_all(&dir);
        return Err("No pude descomprimir OptiScaler".into());
    }
    Ok((dir, version))
}

/// Instala OptiScaler junto al .exe: copia sus archivos, guarda los que ya había como .rexbak,
/// cambia su tecla de menú a Inicio (Home) para que Insert quede libre para REX.
#[tauri::command]
pub async fn optiscaler_instalar(app: AppHandle, exe: String) -> Result<String, String> {
    let exe = PathBuf::from(&exe);
    let r = analizar_juego(&exe);
    if r.optiscaler.is_some() {
        return Err("OptiScaler ya está instalado en este juego".into());
    }
    if !r.api.iter().any(|a| a.starts_with("DirectX 1")) {
        return Err("OptiScaler funciona en juegos DirectX 11/12; este juego no lo es".into());
    }
    let carpeta = motor_binario(&exe).parent().ok_or("Carpeta del juego no válida")?.to_path_buf();
    let (origen, version) = bajar_optiscaler(&app).await?;
    let proxy = PROXIES.iter().find(|p| !carpeta.join(p).exists()).ok_or("El juego ya usa todos los nombres que necesita OptiScaler")?.to_string();
    let mut m = Manifiesto { proxy: proxy.clone(), version: version.clone(), puestos: vec![], respaldos: vec![] };
    let mut pila = vec![origen.clone()];
    let resultado = (|| -> Result<(), String> {
        while let Some(d) = pila.pop() {
            for e in std::fs::read_dir(&d).map_err(|e| e.to_string())?.flatten() {
                let p = e.path();
                let rel = p.strip_prefix(&origen).unwrap().to_path_buf();
                let nombre = rel.to_string_lossy().to_lowercase();
                if p.is_dir() {
                    if !nombre.starts_with("licenses") {
                        pila.push(p);
                    }
                    continue;
                }
                if [".txt", ".md", ".bat", ".sh"].iter().any(|x| nombre.ends_with(x)) {
                    continue;
                }
                let rel = if nombre == "optiscaler.dll" { PathBuf::from(&proxy) } else { rel };
                let destino = carpeta.join(&rel);
                if let Some(pa) = destino.parent() {
                    std::fs::create_dir_all(pa).map_err(|e| e.to_string())?;
                }
                let rs = rel.to_string_lossy().into_owned();
                if destino.exists() {
                    let bak = carpeta.join(format!("{rs}.rexbak"));
                    if bak.exists() {
                        return Err(format!("Ya hay una copia {rs}.rexbak de una instalación anterior; pulsa «Quitar OptiScaler» o revisa la carpeta antes de reinstalar."));
                    }
                    std::fs::rename(&destino, bak).map_err(|e| e.to_string())?;
                    m.respaldos.push(rs.clone());
                }
                if nombre == "optiscaler.ini" {
                    let ini = std::fs::read_to_string(&p).map_err(|e| e.to_string())?;
                    std::fs::write(&destino, ini.replace("\nShortcutKey=auto", "\nShortcutKey=0x24")).map_err(|e| e.to_string())?;
                } else {
                    std::fs::copy(&p, &destino).map_err(|e| e.to_string())?;
                }
                m.puestos.push(rs);
            }
        }
        Ok(())
    })();
    // El manifiesto se escribe siempre, así «Quitar» puede deshacer incluso una instalación a medias.
    std::fs::write(carpeta.join(MANIFIESTO), serde_json::to_vec_pretty(&m).unwrap()).map_err(|e| e.to_string())?;
    resultado?;
    crate::historial::anotar(
        &app,
        crate::historial::Nueva {
            tipo: "optiscaler",
            carpeta: exe.parent().map(|p| p.display().to_string()).unwrap_or_default(),
            resumen: format!("OptiScaler {version} instalado"),
            detalles: vec![exe.display().to_string()],
            reversa: crate::historial::Reversa::OptiQuitar { exe: exe.display().to_string() },
        },
    );
    Ok(format!("OptiScaler {version} instalado como {proxy}. En el juego elige DLSS, XeSS o FSR y pulsa Inicio (Home) para abrir su menú y escoger FSR 3.1."))
}

pub fn optiscaler_quitar_sync(exe: String) -> Result<String, String> {
    let carpeta = motor_binario(&PathBuf::from(&exe)).parent().ok_or("Carpeta no válida")?.to_path_buf();
    let man = carpeta.join(MANIFIESTO);
    let m: Manifiesto = serde_json::from_slice(&std::fs::read(&man).map_err(|_| "OptiScaler no está instalado por REX aquí")?).map_err(|e| e.to_string())?;
    for rel in &m.puestos {
        if rel.contains("..") {
            continue;
        }
        let _ = std::fs::remove_file(carpeta.join(rel));
    }
    for rel in &m.respaldos {
        let _ = std::fs::rename(carpeta.join(format!("{rel}.rexbak")), carpeta.join(rel));
    }
    let _ = std::fs::remove_dir(carpeta.join("D3D12_Optiscaler"));
    std::fs::remove_file(&man).map_err(|e| e.to_string())?;
    Ok("OptiScaler quitado; el juego quedó como estaba".into())
}

/* ---------------- Magpie y Lossless Scaling ---------------- */

pub fn buscar_magpie() -> Option<PathBuf> {
    crate::reescalado::buscar("magpie")
}

pub fn buscar_lossless() -> Option<PathBuf> {
    crate::reescalado::buscar("lossless")
}

#[derive(Serialize)]
pub struct Herramientas {
    magpie: Option<String>,
    lossless: Option<String>,
}

#[tauri::command(async)]
pub fn herramientas_estado() -> Herramientas {
    Herramientas { magpie: buscar_magpie().map(|p| p.display().to_string()), lossless: buscar_lossless().map(|p| p.display().to_string()) }
}

#[tauri::command]
pub fn herramienta_abrir(cual: String) -> Result<(), String> {
    let p = match cual.as_str() {
        "magpie" | "lossless" | "adrenalin" | "nvidia" => crate::reescalado::buscar(&cual).ok_or("No la encuentro instalada")?,
        _ => return Err("Herramienta desconocida".into()),
    };
    crate::reescalado::abrir(&cual, &p, false).map_err(|e| e.to_string())
}

/* ---------------- tecnologías elegidas por juego ---------------- */

pub fn nombre_tecnologia(id: &str) -> &'static str {
    match id {
        "magpie" => "Magpie",
        "lossless" => "Lossless Scaling",
        "optiscaler" => "FSR 3.1 (OptiScaler)",
        "rsr" => "Radeon Super Resolution",
        "afmf" => "AMD Fluid Motion Frames",
        "hypr" => "HYPR-RX",
        "antilag" => "Radeon Anti-Lag",
        "chill" => "Radeon Chill (límite de FPS)",
        "unity_900" => "Unity a 1600×900",
        "unity_720" => "Unity a 1280×720",
        _ => "Desconocida",
    }
}

/// Al abrir un juego: abre los programas elegidos (Magpie, Lossless Scaling) y recuerda
/// las opciones del panel de AMD, que solo se cambian desde Adrenalin.
/// También deja la lista para el menú de trucos del juego (si está instalado).
pub fn tecnologias_al_jugar(lista: &[String], carpeta: &Path) -> Vec<String> {
    let mut d = Vec::new();
    for t in lista {
        match t.as_str() {
            "magpie" | "lossless" => {
                let ruta = if t == "magpie" { buscar_magpie() } else { buscar_lossless() };
                let nombre = nombre_tecnologia(t);
                d.push(match ruta {
                    Some(r) if is_running(&r) => format!("{nombre}: ya estaba abierto"),
                    Some(r) => match crate::reescalado::abrir(t, &r, true) {
                        Ok(_) => format!("{nombre}: abierto{}", if t == "magpie" { "; se activa solo cuando el juego esté delante" } else { "" }),
                        Err(e) => format!("{nombre}: no se pudo abrir ({e})"),
                    },
                    None => format!("{nombre}: no está instalado"),
                });
            }
            "optiscaler" => {
                let instalado = std::fs::read_dir(carpeta).ok().into_iter().flatten().flatten().any(|e| e.path().join(MANIFIESTO).is_file())
                    || carpeta.join(MANIFIESTO).is_file();
                d.push(if instalado { "FSR 3.1 (OptiScaler): activo; su menú va con la tecla Inicio".into() } else { "FSR 3.1 (OptiScaler): aún no está instalado en este juego (ficha del juego > Inyectar FSR)".into() });
            }
            crate::herramientas::japones::MARCA => {} // se pone al abrir (acelerador.rs)
            "unity_900" | "unity_720" | "dx11_unity" | "dx11_unreal" => {} // también al abrir (acelerador.rs)
            v if crate::ventana_juego::MARCAS.contains(&v) => {} // con el juego abierto (ventana_juego.rs)
            otro => d.push(format!("{}: actívalo en AMD Adrenalin (Alt+R) si no lo tienes en el perfil del juego", nombre_tecnologia(otro))),
        }
    }
    if lista.iter().any(|t| t == "magpie") && lista.iter().any(|t| t == "lossless") {
        d.push("Magpie y Lossless Scaling a la vez se estorban: deja solo uno en la ficha del juego".into());
    }
    // Para el menú de trucos de RPG Maker: qué tecnologías tiene y dónde están los programas.
    for base in [carpeta.to_path_buf(), carpeta.join("www")] {
        let dir = base.join("js").join("plugins");
        if dir.join("REX_Menu.js").is_file() {
            let datos = serde_json::json!({
                "tecnologias": lista.iter().filter(|t| !crate::ventana_juego::MARCAS.contains(&t.as_str())).map(|t| serde_json::json!({ "id": t, "nombre": nombre_tecnologia(t) })).collect::<Vec<_>>(),
                "magpie": buscar_magpie(),
                "lossless": buscar_lossless(),
            });
            let _ = std::fs::write(dir.join("REX_Menu_tec.json"), datos.to_string());
        }
    }
    d
}

fn is_running(exe: &Path) -> bool {
    let Some(n) = exe.file_name().map(|n| n.to_string_lossy().to_lowercase()) else { return false };
    comando("tasklist", &["/FI", &format!("IMAGENAME eq {n}"), "/NH"]).is_some_and(|s| s.to_lowercase().contains(&n))
}

#[cfg(test)]
mod pruebas_memoria {
    use super::*;

    fn titulos(s: &str) -> Vec<String> {
        revisar_memoria(s, true).into_iter().map(|r| r.titulo).collect()
    }

    #[test]
    fn memoria_y_paginacion() {
        assert!(titulos("").is_empty());
        assert_eq!(titulos("M|17179869184|5600|5600\r\nP|True|0\r\n"), ["Tu RAM va en un solo módulo"]);
        assert_eq!(titulos("M|8589934592|6000|4800\nM|8589934592|6000|4800\nP|False|0\n"),
            ["RAM en 2 módulos", "La RAM va por debajo de su velocidad", "Windows no tiene archivo de paginación"]);
        assert_eq!(titulos("M|8589934592||\nM|8589934592|3200|3200\nP|False|1\n"), ["RAM en 2 módulos"]);
        assert!(titulos("P||0\n").is_empty());
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    #[ignore]
    fn equipo_real() {
        for g in gpus() { println!("GPU {} {} rtx={} {}/{} Hz", g.nombre, g.fabricante, g.rtx, g.hz_actual, g.hz_max); }
        println!("ventana={:?} dvr={:?} modo={:?}", reg_leer(DX, "DirectXUserGlobalSettings"), reg_leer(DVR, "GameDVR_Enabled"), reg_leer(BAR, "AutoGameModeEnabled"));
        println!("magpie={:?} lossless={:?}", buscar_magpie(), buscar_lossless());
    }
    #[test]
    fn deshacer_recuerda_lo_que_no_existia() {
        let nuevo = Antes { v: 2, ventana: Some(None), dvr: None };
        let l = leer_antes(&serde_json::to_vec(&nuevo).unwrap()).unwrap();
        assert_eq!((l.ventana, l.dvr), (Some(None), None));
        // Archivos de versiones anteriores.
        let l = leer_antes(br#"{"ventana":null,"dvr":null}"#).unwrap();
        assert_eq!((l.ventana, l.dvr), (Some(None), None));
        let l = leer_antes(br#"{"ventana":null,"dvr":"0x1"}"#).unwrap();
        assert_eq!((l.ventana, l.dvr), (None, Some(Some("0x1".into()))));
    }
    #[test]
    fn detecta_api_y_reescaladores() {
        let d = std::env::temp_dir().join("rex_prueba_reescalado");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("Engine")).unwrap();
        std::fs::write(d.join("juego.exe"), b"MZ....D3D12.dll....").unwrap();
        std::fs::write(d.join("Engine").join("nvngx_dlss.dll"), b"x").unwrap();
        let r = analizar_juego(&d.join("juego.exe"));
        assert_eq!(r.api, vec!["DirectX 12"]);
        assert_eq!(r.trae, vec!["DLSS"]);
        assert!(r.se_puede_optiscaler);
        let _ = std::fs::remove_dir_all(&d);
    }

    // ---------- A6: tabla de importaciones (ejecutables mínimos en pruebas/pe, fuente en fuentes.c) ----------
    fn pe_prueba(nombre: &str, bytes: &[u8], relleno: &[u8]) -> PathBuf {
        let d = std::env::temp_dir().join("rex_prueba_pe");
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join(nombre);
        let mut v = bytes.to_vec();
        v.extend_from_slice(relleno);
        std::fs::write(&p, v).unwrap();
        p
    }

    #[test]
    fn api_por_importacion_normal_32_y_64_bits() {
        let p = pe_prueba("d3d11.exe", include_bytes!("../pruebas/pe/importa_d3d11.exe"), b"");
        assert_eq!(apis_graficas(&p), vec!["DirectX 11"]);
        let p = pe_prueba("d3d9_32.exe", include_bytes!("../pruebas/pe/importa_d3d9_32.exe"), b"");
        assert_eq!(apis_graficas(&p), vec!["DirectX 9"]);
    }

    #[test]
    fn api_por_importacion_diferida() {
        let p = pe_prueba("vk.exe", include_bytes!("../pruebas/pe/diferida_vulkan.exe"), b"");
        assert_eq!(apis_graficas(&p), vec!["Vulkan"]);
    }

    #[test]
    fn api_cargada_con_loadlibrary_se_encuentra_en_rdata() {
        // L"D3D12.dll" en UTF-16 y en mayúsculas, como hacen Unity y Unreal.
        let p = pe_prueba("d3d12.exe", include_bytes!("../pruebas/pe/carga_d3d12.exe"), b"");
        assert_eq!(apis_graficas(&p), vec!["DirectX 12"]);
    }

    #[test]
    fn no_lee_datos_pegados_al_final_ni_el_archivo_entero() {
        // 150 MB de datos añadidos (como un instalador o un juego empaquetado) con nombres falsos al final.
        let mut relleno = vec![0u8; 150 << 20];
        relleno.extend_from_slice(b"d3d12.dll vulkan-1.dll opengl32.dll");
        let p = pe_prueba("grande.exe", include_bytes!("../pruebas/pe/importa_d3d11.exe"), &relleno);
        let t = std::time::Instant::now();
        assert_eq!(apis_graficas(&p), vec!["DirectX 11"]);
        let ms = t.elapsed().as_millis();
        println!("PE de 150 MB analizado en {ms} ms");
        assert!(ms < 100, "tardó {ms} ms");
        let _ = std::fs::remove_file(&p);
    }

    #[test]
    fn archivo_que_no_es_pe_usa_la_busqueda_por_trozos() {
        // El nombre queda partido entre dos trozos de 4 MB: el solape debe encontrarlo.
        let mut v = vec![b'x'; (4 << 20) - 4];
        v.extend_from_slice(b"OPENGL32.DLL");
        let p = pe_prueba("raro.bin", b"", &v);
        assert_eq!(apis_graficas(&p), vec!["OpenGL"]);
        assert!(apis_graficas(Path::new("/no/existe.exe")).is_empty());
    }
}

#[tauri::command]
pub async fn juego_reescalado(exe: String) -> Result<Reescalado, String> {
    tauri::async_runtime::spawn_blocking(move || juego_reescalado_sync(exe))
        .await
        .map_err(|e| format!("Fallo interno: {e}"))?
}

#[tauri::command]
pub async fn optiscaler_quitar(app: AppHandle, exe: String) -> Result<String, String> {
    let x = exe.clone();
    let m = tauri::async_runtime::spawn_blocking(move || optiscaler_quitar_sync(x))
        .await
        .map_err(|e| format!("Fallo interno: {e}"))??;
    crate::historial::anotar(
        &app,
        crate::historial::Nueva {
            tipo: "optiscaler",
            carpeta: std::path::Path::new(&exe).parent().map(|p| p.display().to_string()).unwrap_or_default(),
            resumen: "OptiScaler quitado".into(),
            detalles: vec![exe.clone()],
            reversa: crate::historial::Reversa::OptiPoner { exe },
        },
    );
    Ok(m)
}
