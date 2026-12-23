// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! v0.39: «Puntaje de tu PC». Mide CPU, gráfica, RAM y pantalla, les da un puntaje y,
//! con los requisitos de Steam de cada juego, calcula los FPS aproximados que tendrás.
//! Datos de gráficas: recursos/gpus.tsv (Jr23xd23/gpu-database, Apache-2.0). Todo es
//! solo lectura: no cambia nada del PC. Sin internet solo se ven el puntaje y los juegos 2D.
pub mod calculo;

use crate::biblioteca;
use calculo::{Equipo, Estimacion, Requisito, TablaGpu};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::process::Command;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

static TABLA: LazyLock<TablaGpu> = LazyLock::new(|| TablaGpu::cargar(include_str!("../../recursos/gpus.tsv")));
static PC: Mutex<Option<Pc>> = Mutex::new(None);

#[derive(Serialize, Clone, Debug)]
pub struct Pc {
    pub equipo: Equipo,
    pub cpu_nombre: String,
    pub hilos: u32,
    pub gpu_nombre: String,
    /// false si la gráfica no está en la tabla y el puntaje es una suposición.
    pub gpu_reconocida: bool,
    pub puntaje: u32,
    pub gama: &'static str,
    pub portatil: bool,
    /// Some(true) si el disco principal es SSD.
    pub ssd: Option<bool>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Fila {
    pub id: String,
    pub nombre: String,
    /// steam | ligero | sin_datos
    pub fuente: &'static str,
    pub appid: Option<String>,
    pub estimacion: Option<Estimacion>,
    pub minimos: Option<Requisito>,
    pub recomendados: Option<Requisito>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
struct Guardado {
    nombre: String,
    min: Option<Requisito>,
    rec: Option<Requisito>,
    t: u64,
}

fn comando(prog: &str, args: &[&str]) -> Option<String> {
    let mut c = Command::new(prog);
    c.args(args);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let o = c.output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

/// Lo que se lee del sistema, antes de puntuar.
#[derive(Default)]
struct Bruto {
    cpu: String,
    hilos: u32,
    gpus: Vec<(String, f32)>,
    ancho: u32,
    alto: u32,
    hz: u32,
    portatil: bool,
    ssd: Option<bool>,
}

#[cfg(windows)]
fn leer_sistema() -> Bruto {
    // Una sola llamada a PowerShell (~1 s). La VRAM real sale del registro (AdapterRAM se queda en 4 GB).
    let ps = r#"$c=Get-CimInstance Win32_Processor|Select -First 1; "CPU|$($c.Name)|$($c.NumberOfLogicalProcessors)"
Get-CimInstance Win32_VideoController|%{ "GPU|$($_.Name)|$($_.CurrentHorizontalResolution)|$($_.CurrentVerticalResolution)|$($_.CurrentRefreshRate)" }
Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*' -ErrorAction SilentlyContinue|%{ "VRAM|$($_.DriverDesc)|$($_.'HardwareInformation.qwMemorySize')" }
"TIPO|$((Get-CimInstance Win32_ComputerSystem).PCSystemType)"
try { $d=Get-Partition -DriveLetter ($env:SystemDrive[0]) | Get-Disk | Get-PhysicalDisk; "DISCO|$($d.MediaType)" } catch {}"#;
    let s = comando("powershell", &["-NoProfile", "-NonInteractive", "-Command", ps]).unwrap_or_default();
    let mut b = Bruto::default();
    let mut vram: HashMap<String, f32> = HashMap::new();
    for l in s.lines() {
        let p: Vec<&str> = l.trim().split('|').map(str::trim).collect();
        let n = |i: usize| p.get(i).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
        match p[0] {
            "CPU" => { b.cpu = p.get(1).unwrap_or(&"").to_string(); b.hilos = n(2) as u32; }
            "GPU" => {
                let nom = p.get(1).unwrap_or(&"").to_string();
                let l = nom.to_lowercase();
                if nom.is_empty() || l.contains("basic") || l.contains("virtual") || l.contains("remote") || l.contains("parsec") { continue; }
                if n(2) > 0 && b.ancho == 0 { b.ancho = n(2) as u32; b.alto = n(3) as u32; b.hz = n(4) as u32; }
                b.gpus.push((nom, 0.0));
            }
            "VRAM" => { vram.insert(p.get(1).unwrap_or(&"").to_string(), n(2) as f32 / 1_073_741_824.0); }
            "TIPO" => b.portatil = n(1) == 2,
            "DISCO" => b.ssd = match p.get(1).copied() { Some("SSD") => Some(true), Some("HDD") => Some(false), _ => None },
            _ => {}
        }
    }
    for g in &mut b.gpus { g.1 = vram.get(&g.0).copied().unwrap_or(0.0); }
    b
}

#[cfg(not(windows))]
fn leer_sistema() -> Bruto {
    let mut b = Bruto::default();
    let info = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    b.cpu = info.lines().find(|l| l.starts_with("model name")).and_then(|l| l.split_once(':')).map(|x| x.1.trim().to_string()).unwrap_or_default();
    b.hilos = info.lines().filter(|l| l.starts_with("processor")).count() as u32;
    if let Some(s) = comando("lspci", &[]) {
        for l in s.lines().filter(|l| l.contains("VGA") || l.contains("3D controller")) {
            // "... NVIDIA Corporation AD107M [GeForce RTX 4060 Max-Q / Mobile] (rev a1)" -> lo de los corchetes.
            let nom = l.rsplit_once('[').and_then(|(_, r)| r.split_once(']')).map(|x| x.0.to_string()).unwrap_or_else(|| l.splitn(2, ": ").nth(1).unwrap_or(l).to_string());
            b.gpus.push((nom, 0.0));
        }
    }
    b.portatil = std::path::Path::new("/sys/class/power_supply/BAT0").exists();
    b
}

/// "AMD Radeon(TM) Graphics" no dice el modelo: se saca del procesador.
fn integrada_amd(cpu: &str) -> Option<&'static str> {
    let c = cpu.to_lowercase();
    let num: String = c.split_whitespace().find(|w| w.len() >= 4 && w.chars().take(4).all(|x| x.is_ascii_digit())).unwrap_or("").chars().take(4).collect();
    let r7 = c.contains("ryzen 7") || c.contains("ryzen 9");
    Some(if c.contains("ryzen ai") || c.contains("z2") { "radeon 890m" }
    else if (num.starts_with('7') || num.starts_with('8')) && num.ends_with('0') && num.chars().nth(2) == Some('4') { if r7 { "radeon 780m" } else { "radeon 760m" } }
    else if num.starts_with('6') || c.contains("z1") { if r7 { "radeon 680m" } else { "radeon 660m" } }
    else if num.starts_with('5') || num.starts_with('4') || num.starts_with('3') { if r7 { "radeon vega 8" } else { "radeon vega 6" } }
    else { return None })
}

fn medir() -> Pc {
    let b = leer_sistema();
    let ram_gb = sysinfo::System::new().map(|mut s| { s.refresh_memory(); s.total_memory() as f32 / 1_073_741_824.0 }).unwrap_or(8.0);
    let hilos = if b.hilos > 0 { b.hilos } else { std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(4) };
    // La gráfica más fuerte manda (en portátiles con dos, el juego usa la dedicada).
    let mut mejor: Option<(String, u32, f32, bool)> = None;
    for (nom, vram) in &b.gpus {
        let r = TABLA.buscar(nom).or_else(|| integrada_amd(&b.cpu).filter(|_| nom.to_lowercase().contains("radeon")).and_then(|k| TABLA.buscar(k)));
        let (pts, v, ok) = match r { Some((p, v)) => (p, if *vram > 0.0 { *vram } else { v }, true), None => (30, *vram, false) };
        if mejor.as_ref().is_none_or(|m| pts > m.1) { mejor = Some((nom.clone(), pts, v, ok)); }
    }
    let (gpu_nombre, gpu, vram_gb, gpu_reconocida) = mejor.unwrap_or(("Gráfica desconocida".into(), 30, 0.0, false));
    let cpu = calculo::cpu_puntaje(&b.cpu, Some(hilos)).unwrap_or(60);
    let equipo = Equipo { gpu, cpu, ram_gb, vram_gb, ancho: if b.ancho > 0 { b.ancho } else { 1920 }, alto: if b.alto > 0 { b.alto } else { 1080 }, hz: if b.hz > 0 { b.hz } else { 60 } };
    let (puntaje, gama) = calculo::puntaje_total(&equipo);
    Pc { equipo, cpu_nombre: b.cpu.trim().to_string(), hilos, gpu_nombre, gpu_reconocida, puntaje, gama, portatil: b.portatil, ssd: b.ssd }
}

async fn pc() -> Result<Pc, String> {
    if let Some(p) = PC.lock().unwrap().clone() { return Ok(p); }
    let p = tauri::async_runtime::spawn_blocking(medir).await.map_err(|e| e.to_string())?;
    *PC.lock().unwrap() = Some(p.clone());
    Ok(p)
}

/// Mide el PC (la primera vez; luego lo recuerda). `otra_vez` vuelve a medir.
#[tauri::command]
pub async fn rendimiento_pc(otra_vez: Option<bool>) -> Result<Pc, String> {
    if otra_vez == Some(true) { *PC.lock().unwrap() = None; }
    pc().await
}

/* ---------- Requisitos de Steam (con copia local de 30 días) ---------- */

fn ruta_cache(app: &AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_data_dir().ok().map(|d| d.join("rendimiento_steam.json"))
}
fn leer_cache(app: &AppHandle) -> HashMap<String, Guardado> {
    ruta_cache(app).and_then(|r| std::fs::read_to_string(r).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
fn guardar_cache(app: &AppHandle, c: &HashMap<String, Guardado>) {
    if let (Some(r), Ok(t)) = (ruta_cache(app), serde_json::to_string(c)) { let _ = std::fs::write(r, t); }
}

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().timeout(Duration::from_secs(12)).user_agent("REX").build().map_err(|e| e.to_string())
}

async fn steam(c: &reqwest::Client, appid: &str) -> Result<Guardado, String> {
    let url = format!("https://store.steampowered.com/api/appdetails?appids={appid}&l=english");
    let v: serde_json::Value = c.get(&url).send().await.and_then(|r| r.error_for_status()).map_err(|e| format!("Sin conexión con Steam: {e}"))?.json().await.map_err(|e| e.to_string())?;
    // Con muchas consultas seguidas Steam contesta «null»: no es que el juego no tenga datos.
    if v[appid]["success"].is_null() { return Err("Steam no contestó".into()); }
    let d = &v[appid]["data"];
    let req = &d["pc_requirements"];
    let leer = |k: &str| req[k].as_str().and_then(|h| calculo::leer_requisito(h, &TABLA));
    Ok(Guardado { nombre: d["name"].as_str().unwrap_or("").to_string(), min: leer("minimum"), rec: leer("recommended"), t: biblioteca::ahora() })
}

/// Busca en Steam por nombre: [(appid, nombre)]. None = Steam no contestó.
async fn buscar_steam(c: &reqwest::Client, nombre: &str) -> Option<Vec<(String, String)>> {
    let Ok(r) = c.get("https://store.steampowered.com/api/storesearch/").query(&[("term", nombre), ("l", "english"), ("cc", "US")]).send().await else { return None };
    let v: serde_json::Value = r.error_for_status().ok()?.json().await.ok()?;
    v["items"].as_array().map(|a| a.iter().filter_map(|i| Some((i["id"].as_u64()?.to_string(), i["name"].as_str()?.to_string()))).collect())
}

fn simple(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

/// Juegos 2D que van perfecto en cualquier PC.
fn motor_ligero(m: &str) -> bool {
    let m = m.to_lowercase();
    ["rpg maker", "ren'py", "renpy", "tyrano", "kirikiri", "wolf", "alicesoft", "siglus", "catsystem", "nscripter", "2k"].iter().any(|x| m.contains(x))
}

fn ligero(pc: &Equipo) -> Estimacion {
    Estimacion { fps_bajo: pc.hz, fps_alto: pc.hz, calidad: "Ultra", nivel: "sobrado", limita: "", avisos: vec!["Juego 2D liviano: va perfecto en casi cualquier PC.".into()] }
}

async fn fila(app: &AppHandle, c: &reqwest::Client, cache: &mut HashMap<String, Guardado>, eq: &Equipo, id: String, nombre: String, appid: Option<String>) -> Fila {
    let mut g = None;
    if let Some(a) = &appid {
        let vigente = cache.get(a).filter(|x| !x.nombre.is_empty() && biblioteca::ahora().saturating_sub(x.t) < 30 * 86_400).cloned();
        g = match vigente {
            Some(x) => Some(x),
            None => match steam(c, a).await {
                Ok(x) => { cache.insert(a.clone(), x.clone()); guardar_cache(app, cache); tokio::time::sleep(Duration::from_millis(250)).await; Some(x) }
                Err(_) => cache.get(a).cloned(),
            },
        };
    }
    let est = g.as_ref().and_then(|x| calculo::estimar(eq, x.min.as_ref(), x.rec.as_ref()));
    let nombre = if nombre.is_empty() { g.as_ref().map(|x| x.nombre.clone()).unwrap_or_default() } else { nombre };
    Fila { id, nombre, fuente: if est.is_some() { "steam" } else { "sin_datos" }, appid, estimacion: est, minimos: g.as_ref().and_then(|x| x.min.clone()), recomendados: g.and_then(|x| x.rec) }
}

/// Cuántos juegos van, para que la espera se vea.
fn avance(app: &AppHandle, van: usize, total: usize) {
    let _ = app.emit("rendimiento-avance", serde_json::json!({ "van": van, "total": total }));
}

/// FPS aproximados de cada juego de la biblioteca.
#[tauri::command]
pub async fn rendimiento_biblioteca(app: AppHandle) -> Result<Vec<Fila>, String> {
    let eq = pc().await?.equipo;
    let juegos = biblioteca::leer(&app)?;
    let c = cliente()?;
    let mut cache = leer_cache(&app);
    let mut out = Vec::new();
    let total = juegos.len();
    for (i, j) in juegos.into_iter().enumerate() {
        avance(&app, i, total);
        let mut appid = j.tienda.as_deref().and_then(|t| t.strip_prefix("steam:")).map(str::to_string)
            .or(j.ficha.as_ref().filter(|f| f.tienda == "steam" && !f.id.is_empty()).map(|f| f.id.clone()));
        if appid.is_none() {
            let dir = std::path::PathBuf::from(&j.carpeta);
            appid = tauri::async_runtime::spawn_blocking(move || crate::identificar::appid_steam(&dir)).await.ok().flatten();
        }
        if appid.is_none() && j.motor.as_deref().is_some_and(motor_ligero) {
            out.push(Fila { id: j.id, nombre: j.nombre, fuente: "ligero", appid: None, estimacion: Some(ligero(&eq)), minimos: None, recomendados: None });
            continue;
        }
        if appid.is_none() {
            // Último intento: buscarlo en Steam por su nombre exacto (y recordar la respuesta 30 días; 3 si no salió).
            let k = format!("nombre:{}", simple(&j.nombre));
            appid = match cache.get(&k).filter(|x| biblioteca::ahora().saturating_sub(x.t) < if x.nombre.is_empty() { 3 } else { 30 } * 86_400) {
                Some(x) => Some(x.nombre.clone()).filter(|n| !n.is_empty()),
                None => {
                    let hallado = buscar_steam(&c, &j.nombre).await.map(|l| l.into_iter().find(|(_, n)| simple(n) == simple(&j.nombre)).map(|x| x.0));
                    if let Some(h) = &hallado {
                        cache.insert(k, Guardado { nombre: h.clone().unwrap_or_default(), t: biblioteca::ahora(), ..Default::default() });
                        guardar_cache(&app, &cache);
                    }
                    hallado.flatten()
                }
            };
        }
        let mut f = fila(&app, &c, &mut cache, &eq, j.id, j.nombre, appid).await;
        if f.estimacion.is_none() && j.motor.as_deref().is_some_and(motor_ligero) {
            f.fuente = "ligero";
            f.estimacion = Some(ligero(&eq));
        }
        out.push(f);
    }
    Ok(out)
}

/// «¿Me corre este juego?»: busca en Steam y estima los 3 primeros.
#[tauri::command]
pub async fn rendimiento_buscar(app: AppHandle, nombre: String) -> Result<Vec<Fila>, String> {
    let nombre = nombre.trim();
    if nombre.len() < 2 { return Err("Escribe el nombre del juego".into()); }
    let eq = pc().await?.equipo;
    let c = cliente()?;
    let hallados = buscar_steam(&c, nombre).await.unwrap_or_default();
    if hallados.is_empty() { return Err("No encontré ese juego en Steam (o no hay internet)".into()); }
    let mut cache = leer_cache(&app);
    let mut out = Vec::new();
    for (id, n) in hallados.into_iter().take(3) {
        out.push(fila(&app, &c, &mut cache, &eq, format!("steam:{id}"), n, Some(id)).await);
    }
    Ok(out)
}

/// Juegos conocidos de Steam para recomendar según el puntaje (sus requisitos se leen de Steam).
const SUGERENCIAS: &[&str] = &[
    "1091500", "1245620", "1174180", "271590", "292030", "1086940", "413150", "367520", "1145360", "105600",
    "1593500", "2050650", "1817070", "814380", "374320", "2358720", "730", "570", "892970", "1145350",
    "2379780", "588650", "1794680", "504230", "1687950", "2215430", "1551360", "2183900", "1888930", "2420110",
];

/// Juegos que tu PC mueve bien (de mejor a peor).
#[tauri::command]
pub async fn rendimiento_sugerencias(app: AppHandle) -> Result<Vec<Fila>, String> {
    let eq = pc().await?.equipo;
    let c = cliente()?;
    let mut cache = leer_cache(&app);
    let mut out = Vec::new();
    for (i, id) in SUGERENCIAS.iter().enumerate() {
        avance(&app, i, SUGERENCIAS.len());
        let f = fila(&app, &c, &mut cache, &eq, format!("steam:{id}"), String::new(), Some(id.to_string())).await;
        if f.estimacion.is_some() && !f.nombre.is_empty() { out.push(f); }
    }
    // Los más exigentes que aún van bien primero: es lo que más luce en tu PC.
    out.sort_by_key(|f| {
        let e = f.estimacion.as_ref().unwrap();
        let exige = f.recomendados.as_ref().and_then(|r| r.gpu).unwrap_or(0);
        (e.nivel == "no", e.nivel == "justo", std::cmp::Reverse(exige))
    });
    Ok(out)
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn integradas_amd() {
        assert_eq!(super::integrada_amd("AMD Ryzen 7 7840HS w/ Radeon 780M Graphics"), Some("radeon 780m"));
        assert_eq!(super::integrada_amd("AMD Ryzen 5 5500U with Radeon Graphics"), Some("radeon vega 6"));
        assert!(super::motor_ligero("RPG Maker MV") && !super::motor_ligero("Unity (Mono)"));
    }
}
