//! Minecraft en REX: trucos en los mundos propios (y mods y texturas) — CAZU — GPL-3.0-or-later
//! - nbt.rs: el formato de los archivos del mundo.
//! - mundos.rs: buscar mundos, leerlos y cambiarlos con copia.
//! - objetos.rs: qué objetos y encantamientos existen en cada versión.
//! - tienda.rs: mods, texturas y shaders de Modrinth; fabric.rs: Fabric y el perfil del lanzador.
mod fabric;
mod mundos;
mod nbt;
mod objetos;
mod tienda;
#[cfg(test)]
mod pruebas;

use crate::historial::{self, Nueva, Reversa};
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::AppHandle;

static TURNO: Mutex<()> = Mutex::new(());

async fn en_hilo<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(move || { let _g = TURNO.lock().unwrap_or_else(|p| p.into_inner()); f() }).await.map_err(|e| format!("Fallo interno: {e}"))?
}

/// ¿Hay un Minecraft en marcha? (Java, Bedrock)
fn en_marcha() -> (bool, bool) {
    let Ok(mut s) = sysinfo::System::new() else { return (false, false) };
    s.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing().with_cmd(sysinfo::UpdateKind::Always));
    let (mut java, mut bedrock) = (false, false);
    for p in s.processes().values() {
        let n = p.name().to_string_lossy().to_lowercase();
        if matches!(n.as_str(), "java" | "javaw" | "java.exe" | "javaw.exe") {
            java |= p.cmd().is_empty() || p.cmd().iter().any(|c| c.to_string_lossy().to_lowercase().contains("minecraft"));
        }
        bedrock |= n.starts_with("minecraft.windows");
    }
    (java, bedrock)
}

/// Mundos de Java y Bedrock de este equipo, el último jugado primero.
#[tauri::command]
pub async fn mc_mundos() -> Result<Vec<mundos::Mundo>, String> {
    suelto(|| {
        let mut l = mundos::listar(&mundos::carpetas());
        for m in &mut l { m.icono = m.icono.take().and_then(|i| crate::tiendas::imagen(std::path::Path::new(&i))); }
        Ok(l)
    }).await
}

#[derive(serde::Serialize)]
pub struct Vista { #[serde(flatten)] ficha: mundos::Ficha, abierto: bool }

#[tauri::command]
pub async fn mc_mundo_ver(ruta: String) -> Result<Vista, String> {
    suelto(move || {
        let d = mundos::valido(&ruta, &mundos::carpetas())?;
        let (j, b) = en_marcha();
        Ok(Vista { ficha: mundos::ver(&d)?, abierto: mundos::en_uso(&d, j, b) })
    }).await
}

/// Cambia el mundo (cerrado) y lo anota en Actividad, con «Deshacer».
#[tauri::command]
pub async fn mc_mundo_cambiar(app: AppHandle, ruta: String, cambios: mundos::Cambios) -> Result<Vec<String>, String> {
    let r = ruta.clone();
    let (nombre, hecho, copias) = en_hilo(move || {
        let d = mundos::valido(&r, &mundos::carpetas())?;
        let (j, b) = en_marcha();
        if mundos::en_uso(&d, j, b) { return Err("Este mundo está abierto en Minecraft. Sal al menú principal (si sigue igual, cierra el juego) y prueba otra vez.".into()); }
        let nombre = mundos::ver(&d)?.mundo.nombre;
        let (h, c) = mundos::aplicar(&d, &cambios)?;
        Ok((nombre, h, c))
    }).await?;
    if !copias.is_empty() {
        historial::anotar(&app, Nueva { tipo: "cheat", carpeta: ruta, resumen: format!("Minecraft, mundo «{nombre}»: {}", hecho.join(", ")), detalles: hecho.clone(), reversa: Reversa::Archivos { copias } });
    }
    Ok(hecho)
}

/* ---------- mods, texturas y shaders (solo Java con el lanzador oficial) ---------- */

/// La red de verdad. Se usa desde un hilo aparte (spawn_blocking), por eso puede esperar.
struct Internet;
impl tienda::Red for Internet {
    fn texto(&self, url: &str) -> Result<String, String> {
        tauri::async_runtime::block_on(async {
            let c = reqwest::Client::builder().user_agent(concat!("REX-app/", env!("CARGO_PKG_VERSION"))).timeout(std::time::Duration::from_secs(30)).build().map_err(|e| e.to_string())?;
            let sin = |_| "No pude conectar con la página de mods. Revisa tu internet y prueba otra vez.".to_string();
            let r = c.get(url).send().await.map_err(sin)?;
            if r.status() == reqwest::StatusCode::TOO_MANY_REQUESTS { return Err("Pediste muchas cosas seguidas. Espera un minuto y prueba otra vez.".into()); }
            if !r.status().is_success() { return Err(format!("La página de mods no respondió bien ({}). Prueba más tarde.", r.status().as_u16())); }
            r.text().await.map_err(sin)
        })
    }
    fn bajar(&self, id: &str, nombre: &str, url: &str, destino: &std::path::Path) -> Result<(), String> {
        tauri::async_runtime::block_on(crate::descargas::a_archivo(id, nombre, url, destino)).map(|_| ())
    }
}

/// Como `en_hilo`, pero sin esperar turno: solo para leer y buscar.
async fn suelto<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| format!("Fallo interno: {e}"))?
}
fn raiz() -> Result<PathBuf, String> { mundos::raiz_java().ok_or_else(|| "No encuentro Minecraft Java. Ábrelo una vez y vuelve a probar.".into()) }
fn revisar(v: &str) -> Result<(), String> { if tienda::version_ok(v) { Ok(()) } else { Err("Los mods van desde Minecraft 1.14 en adelante".into()) } }
fn ram() -> u64 { sysinfo::System::new().map(|mut s| { s.refresh_memory(); s.total_memory() }).unwrap_or(0) }

fn lanzador_abierto() -> bool {
    let Ok(mut s) = sysinfo::System::new() else { return false };
    s.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, sysinfo::ProcessRefreshKind::nothing());
    let abierto = s.processes().values().any(|p| matches!(p.name().to_string_lossy().to_lowercase().as_str(), "minecraftlauncher.exe" | "minecraft.exe" | "minecraft-launcher"));
    abierto
}
fn hay_bedrock() -> bool {
    cfg!(windows) && (dirs::config_dir().is_some_and(|d| d.join("Minecraft Bedrock").is_dir())
        || dirs::data_local_dir().is_some_and(|d| d.join("Packages/Microsoft.MinecraftUWP_8wekyb3d8bbwe").is_dir()))
}

/// Versiones que este jugador ya usó: carpetas de `versions/`, de REX y de sus mundos.
fn versiones(mc: &std::path::Path, mundos: &[mundos::Mundo]) -> Vec<String> {
    let mut v: Vec<String> = ["versions", "rex"].iter().flat_map(|d| std::fs::read_dir(mc.join(d)).into_iter().flatten().flatten())
        .filter_map(|e| e.file_name().into_string().ok())
        .map(|n| if n.starts_with("fabric-loader-") { n.rsplit('-').next().unwrap_or("").to_string() } else { n })
        .collect();
    v.extend(mundos.iter().filter(|m| m.edicion == mundos::Edicion::Java).map(|m| m.version.clone()));
    v.retain(|x| tienda::version_ok(x));
    tienda::ordenar(&mut v);
    v
}

#[derive(serde::Serialize)]
pub struct Estado { java: bool, bedrock: bool, versiones: Vec<String>, recomendada: Option<String>, lanzador_abierto: bool, ajenos: Vec<String> }

#[tauri::command]
pub async fn mc_estado() -> Result<Estado, String> {
    suelto(|| {
        let mc = mundos::raiz_java();
        let mut e = Estado { java: mc.is_some(), bedrock: hay_bedrock(), versiones: vec![], recomendada: None, lanzador_abierto: lanzador_abierto(), ajenos: vec![] };
        if let Some(mc) = mc {
            let m = mundos::listar(&mundos::carpetas());
            e.versiones = versiones(&mc, &m);
            // La del último mundo jugado; si no, la más nueva.
            e.recomendada = m.iter().filter(|m| m.edicion == mundos::Edicion::Java).map(|m| m.version.clone()).find(|v| tienda::version_ok(v)).or_else(|| e.versiones.first().cloned());
            // Sin nada jugado todavía: las últimas que admiten mods.
            if e.versiones.is_empty() {
                if let Ok(l) = tienda::Red::json(&Internet, &format!("{}/versions/game", tienda::FABRIC)) {
                    e.versiones = l.as_array().into_iter().flatten().filter(|x| x["stable"] == true).filter_map(|x| x["version"].as_str()).filter(|v| tienda::version_ok(v)).take(6).map(String::from).collect();
                    e.recomendada = e.versiones.first().cloned();
                }
            }
            e.ajenos = std::fs::read_dir(mc.join("mods")).into_iter().flatten().flatten().filter_map(|x| x.file_name().into_string().ok()).filter(|n| n.to_ascii_lowercase().ends_with(".jar")).collect();
        }
        Ok(e)
    }).await
}

#[tauri::command]
pub async fn mc_buscar(version: String, tipo: String, texto: String, desde: u32) -> Result<serde_json::Value, String> {
    suelto(move || { revisar(&version)?; tienda::buscar(&Internet, texto.trim(), tienda::Tipo::de(&tipo), &version, desde) }).await
}

#[derive(serde::Serialize)]
pub struct Instalado { puestos: Vec<String>, avisos: Vec<String> }

/// Fabric primero (así, si hay que cerrar el lanzador, se dice antes de bajar nada) y luego los archivos.
fn poner(version: &str, pedidos: &[(String, tienda::Tipo)], actualizar: bool) -> Result<Instalado, String> {
    let mc = raiz()?;
    revisar(version)?;
    if en_marcha().0 { return Err("Cierra Minecraft y prueba otra vez.".into()); }
    let mut pedidos = pedidos.to_vec();
    // Los shaders necesitan Iris (y Sodium) para verse.
    let shaders = pedidos.iter().any(|p| p.1 == tienda::Tipo::Shader);
    if shaders { pedidos.extend(["iris", "sodium"].map(|p| (p.to_string(), tienda::Tipo::Mod))); }
    if pedidos.iter().any(|p| p.1 == tienda::Tipo::Mod) { fabric::preparar(&mc, version, &Internet, ram(), lanzador_abierto(), false, actualizar)?; }
    let h = tienda::instalar(&Internet, &mc, version, &pedidos, actualizar)?;
    let mut avisos = Vec::new();
    if shaders && h.faltan.iter().any(|x| x == "iris") { avisos.push(format!("Los shaders todavía no se pueden ver en Minecraft {version}.")); }
    let otros: Vec<&str> = h.faltan.iter().map(String::as_str).filter(|x| !shaders || *x != "iris").collect();
    if !otros.is_empty() { avisos.push(format!("Todavía no hay para Minecraft {version}: {}.", otros.join(", "))); }
    Ok(Instalado { puestos: h.puestos, avisos })
}

#[tauri::command]
pub async fn mc_instalar(version: String, proyecto: String, tipo: String) -> Result<Instalado, String> {
    en_hilo(move || poner(&version, &[(proyecto, tienda::Tipo::de(&tipo))], false)).await
}

#[tauri::command]
pub async fn mc_fps(version: String) -> Result<Instalado, String> {
    en_hilo(move || poner(&version, &tienda::FPS.map(|p| (p.to_string(), tienda::Tipo::Mod)), false)).await
}

#[tauri::command]
pub async fn mc_actualizar(version: String) -> Result<Instalado, String> {
    en_hilo(move || {
        let l = tienda::para_actualizar(&raiz()?, &version)?;
        if l.is_empty() { return Ok(Instalado { puestos: vec![], avisos: vec![] }); }
        poner(&version, &l, true)
    }).await
}

#[tauri::command]
pub async fn mc_lista(version: String) -> Result<Vec<tienda::Fila>, String> {
    en_hilo(move || { revisar(&version)?; tienda::filas(&raiz()?, &version) }).await
}

#[tauri::command]
pub async fn mc_encender(version: String, proyecto: String, si: bool) -> Result<Option<String>, String> {
    en_hilo(move || { revisar(&version)?; tienda::encender(&raiz()?, &version, &proyecto, si, en_marcha().0) }).await
}

#[tauri::command]
pub async fn mc_quitar(version: String, proyecto: String, dependencias: bool) -> Result<(), String> {
    en_hilo(move || { revisar(&version)?; tienda::quitar(&raiz()?, &version, &proyecto, dependencias, en_marcha().0) }).await
}

#[tauri::command]
pub async fn mc_archivo(version: String, ruta: String) -> Result<String, String> {
    en_hilo(move || {
        let mc = raiz()?;
        revisar(&version)?;
        if en_marcha().0 { return Err("Cierra Minecraft y prueba otra vez.".into()); }
        let r = std::path::Path::new(&ruta);
        if tienda::reconocer(r)? == tienda::Tipo::Mod { fabric::preparar(&mc, &version, &Internet, ram(), lanzador_abierto(), false, false)?; }
        tienda::agregar_archivo(&mc, &version, r)
    }).await
}

/// Dónde está el lanzador oficial en Windows.
#[cfg(windows)]
fn exe_lanzador() -> Option<PathBuf> {
    use std::os::windows::process::CommandExt;
    let registro = std::process::Command::new("reg").args(["query", r"HKLM\SOFTWARE\WOW6432Node\Mojang\InstalledProducts\Minecraft Launcher", "/v", "InstallLocation"]).creation_flags(0x0800_0000).output().ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).lines().find_map(|l| l.split_once("REG_SZ").map(|x| PathBuf::from(x.1.trim()).join("MinecraftLauncher.exe"))));
    registro.into_iter()
        .chain(std::env::var_os("ProgramFiles(x86)").map(|p| PathBuf::from(p).join(r"Minecraft Launcher\MinecraftLauncher.exe")))
        .find(|p| p.is_file())
}

fn abrir_lanzador() -> Result<(), String> {
    #[cfg(windows)]
    let r = match exe_lanzador() {
        Some(e) => std::process::Command::new(e).spawn(),
        None => std::process::Command::new("explorer.exe").arg(r"shell:AppsFolder\Microsoft.4297127D64EC6_8wekyb3d8bbwe!Minecraft").spawn(),
    };
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").args(["-a", "Minecraft"]).spawn();
    #[cfg(not(any(windows, target_os = "macos")))]
    let r = std::process::Command::new("minecraft-launcher").spawn();
    r.map(|_| ()).map_err(|_| "No pude abrir el lanzador. Ábrelo tú y elige el perfil de REX.".into())
}

/// Abre el lanzador oficial, con el perfil de REX de esa versión como el último usado si estaba cerrado. Sin Java, abre Bedrock.
#[tauri::command]
pub async fn mc_jugar(version: String) -> Result<(), String> {
    en_hilo(move || {
        let Some(mc) = mundos::raiz_java() else {
            if !hay_bedrock() { return Err("No encuentro Minecraft en este equipo.".into()); }
            return std::process::Command::new("explorer.exe").arg("minecraft:").spawn().map(|_| ()).map_err(|e| format!("No pude abrir Minecraft: {e}"));
        };
        if tienda::version_ok(&version) && tienda::leer(&mc, &version)?.iter().any(|p| p.tipo == Some(tienda::Tipo::Mod)) && !lanzador_abierto() {
            fabric::preparar(&mc, &version, &Internet, ram(), false, true, false)?;
        }
        abrir_lanzador()
    }).await
}

/// Un paquete o mundo de Bedrock: lo abre Minecraft, que lo importa solo.
#[tauri::command]
pub async fn mc_bedrock_abrir(ruta: String) -> Result<(), String> {
    suelto(move || {
        let p = std::path::Path::new(&ruta);
        let ext = p.extension().map(|e| e.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        if !matches!(ext.as_str(), "mcpack" | "mcaddon" | "mcworld" | "mctemplate") || !p.is_file() { return Err("Elige un archivo .mcpack, .mcaddon, .mcworld o .mctemplate".into()); }
        if !cfg!(windows) { return Err("Minecraft Bedrock solo está en Windows".into()); }
        std::process::Command::new("explorer.exe").arg(p).spawn().map(|_| ()).map_err(|e| format!("No pude abrirlo: {e}"))
    }).await
}
