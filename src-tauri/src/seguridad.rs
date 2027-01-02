//! Escáner de «cosas raras» en la carpeta de un juego (informe de seguridad, sección 3).
//!
//! Regla de oro: REX solo AVISA y explica. Nunca borra, nunca mueve, nunca bloquea.
//! El jugador decide si juega igual.
//!
//! - Capa 1: Microsoft Defender en modo «solo informar» (`-DisableRemediation`).
//! - Capa 2: reglas propias por motor (tabla `REGLAS_TEXTO` y comprobaciones de nombres).
//! - Anti-trampas: señales de EasyAntiCheat, BattlEye, Vanguard… para avisar antes de usar trucos.
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Hallazgo {
    /// "rojo" (peligro conocido) | "amarillo" (raro)
    pub nivel: &'static str,
    /// Qué es, en lenguaje sencillo.
    pub que: String,
    /// Por qué podría ser malo.
    pub porque: String,
    /// Ruta del archivo o carpeta.
    pub ruta: String,
}

#[derive(Serialize, Clone, Debug)]
pub struct Informe {
    /// "verde" | "amarillo" | "rojo"
    pub nivel: &'static str,
    pub hallazgos: Vec<Hallazgo>,
    /// Huella de los archivos ejecutables y scripts: si cambia, REX vuelve a avisar.
    pub huella: String,
    pub archivos: usize,
    /// true si se dejó de mirar por ser una carpeta enorme.
    pub incompleto: bool,
}

const MAX_ARCHIVOS: usize = 200_000;
const MAX_PROFUNDIDAD: usize = 10;
const MAX_TEXTO: u64 = 2 << 20;

/// Extensiones que hacen cosas al abrirlas y no pintan nada en un juego.
const EJECUTA_AL_ABRIR: &[&str] = &["bat", "cmd", "vbs", "vbe", "ps1", "hta", "scr", "lnk", "js_", "wsf", "pif"];
/// Archivos de MSBuild: truco usado por «RenPy Loader».
const MSBUILD: &[&str] = &["csproj", "targets", "props", "proj"];
/// Extensiones de «documento» que se usan para disfrazar un ejecutable.
const DISFRAZ: &[&str] = &["jpg", "jpeg", "png", "gif", "txt", "pdf", "doc", "docx", "mp3", "mp4", "avi", "zip", "rar"];
const EJECUTABLES: &[&str] = &["exe", "scr", "com", "bat", "cmd", "pif"];
/// DLL que Windows carga antes que la del sistema si están junto al .exe (las usan los mods… y el malware).
const DLL_PROXY: &[&str] = &["dbghelp.dll", "version.dll", "winmm.dll", "dxgi.dll", "winhttp.dll", "wininet.dll", "cc32290mt.dll", "dinput8.dll", "d3d9.dll", "d3d11.dll", "d3d12.dll", "dsound.dll"];

/// Reglas de texto: (nivel, extensiones donde mirar, lo que se busca, qué es, por qué).
/// Todas las piezas de `buscar` deben aparecer (minúsculas) para que salte la regla.
struct Regla {
    nivel: &'static str,
    ext: &'static [&'static str],
    buscar: &'static [&'static str],
    que: &'static str,
    porque: &'static str,
}

const REGLAS_TEXTO: &[Regla] = &[
    // Ren'Py
    Regla { nivel: "rojo", ext: &["py", "rpy"], buscar: &["is_sandboxed"], que: "Script que comprueba si está en una máquina de pruebas", porque: "Es típico del cargador «RenEngine»: el malware se esconde si cree que lo están analizando." },
    Regla { nivel: "rojo", ext: &["py", "rpy"], buscar: &["xor_decrypt_file"], que: "Script que descifra archivos ocultos", porque: "Función usada por cargadores de malware en juegos falsos de Ren'Py." },
    Regla { nivel: "amarillo", ext: &["py", "rpy"], buscar: &["subprocess", "b64decode"], que: "Script que abre programas y usa texto codificado", porque: "Un juego normal casi nunca necesita abrir programas con código escondido en base64." },
    Regla { nivel: "amarillo", ext: &["py", "rpy"], buscar: &["os.startfile"], que: "Script que abre archivos del sistema", porque: "Puede abrir un programa al iniciar el juego." },
    Regla { nivel: "amarillo", ext: &["py", "rpy"], buscar: &["ctypes", "exec("], que: "Script que usa funciones de Windows y ejecuta código", porque: "Combinación rara en un juego: se usa para cargar código escondido." },
    Regla { nivel: "amarillo", ext: &["py", "rpy"], buscar: &["urllib", "exec("], que: "Script que baja algo de internet y lo ejecuta", porque: "Así se descargan programas maliciosos después de instalar el juego." },
    Regla { nivel: "amarillo", ext: &["py", "rpy"], buscar: &["requests.", "exec("], que: "Script que baja algo de internet y lo ejecuta", porque: "Así se descargan programas maliciosos después de instalar el juego." },
    // RPG Maker MV/MZ (NW.js)
    Regla { nivel: "amarillo", ext: &["js"], buscar: &["child_process", "https.get(", ".exe"], que: "Plugin que baja un programa de internet y lo abre", porque: "Un plugin de RPG Maker normal no descarga ni abre programas." },
    Regla { nivel: "amarillo", ext: &["js"], buscar: &["eval(atob("], que: "Plugin con código escondido", porque: "Ejecuta texto codificado en base64: así se esconde código malicioso." },
    Regla { nivel: "amarillo", ext: &["js"], buscar: &["new function(", "atob("], que: "Plugin con código escondido", porque: "Crea código a partir de texto codificado." },
    // Cualquier motor con scripts: PowerShell escondido que baja o ejecuta algo.
    Regla { nivel: "rojo", ext: &["py", "rpy", "js"], buscar: &["powershell", "-enc"], que: "Script que abre PowerShell con una orden codificada", porque: "Un juego no necesita PowerShell; «-enc» esconde lo que hace. Es típico de malware." },
    Regla { nivel: "rojo", ext: &["py", "rpy", "js"], buscar: &["powershell", "downloadstring"], que: "Script que abre PowerShell para bajar algo de internet", porque: "Así se instalan programas maliciosos sin que lo veas." },
    Regla { nivel: "amarillo", ext: &["js"], buscar: &["child_process", "powershell"], que: "Plugin que abre PowerShell", porque: "Un plugin de RPG Maker normal no abre PowerShell." },
    Regla { nivel: "amarillo", ext: &["json"], buscar: &["node-remote"], que: "Configuración que deja a páginas de internet usar el PC", porque: "«node-remote» da a una web acceso a tus archivos a través del juego." },
];

/// Carpetas de mods conocidos: sus DLL «proxy» son normales y no se avisa de ellas.
fn mod_conocido(dir: &Path) -> Option<&'static str> {
    let hay = |n: &str| dir.join(n).exists();
    if hay("OptiScaler.ini") || hay("OptiScaler.log") { return Some("OptiScaler"); }
    if hay("ReShade.ini") || hay("ReShade.log") || hay("reshade-shaders") { return Some("ReShade"); }
    if hay("BepInEx") || hay("doorstop_config.ini") { return Some("BepInEx"); }
    if hay("MelonLoader") { return Some("MelonLoader"); }
    if hay("UE4SS-settings.ini") || hay("UE4SS.dll") || hay("ue4ss") { return Some("UE4SS"); }
    if fs::read_dir(dir).ok()?.flatten().any(|e| e.file_name().to_string_lossy().to_lowercase().starts_with("specialk")) { return Some("Special K"); }
    None
}

/// ¿Es una DLL que puso el propio REX (KirikiriTools, huella fija)? Entonces no se avisa.
fn es_de_rex(p: &Path) -> bool {
    // Las de texturas: iguales, byte por byte, a las que trae REX.
    let trae = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    let pesa = fs::metadata(p).map_or(0, |m| m.len());
    if ["rex-gancho64.dll", "rex-gancho32.dll", "rex-gancho9-64.dll", "rex-gancho9-32.dll"].iter().filter_map(|n| Some(trae.as_ref()?.join(n)))
        .any(|n| fs::metadata(&n).is_ok_and(|m| m.len() == pesa) && fs::read(&n).ok() == fs::read(p).ok()) { return true; }
    fs::metadata(p).is_ok_and(|m| m.len() < 8 << 20)
        && fs::read(p).is_ok_and(|b| Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect::<String>() == crate::traduccion::novelas::KIRIKIRI_DLL.1)
}

fn ext_de(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn rel(base: &Path, p: &Path) -> String {
    p.strip_prefix(base).unwrap_or(p).to_string_lossy().into_owned()
}

/// Recorre la carpeta (a lo ancho, con límites) y aplica las reglas. Sin red y sin tocar nada.
pub fn analizar(carpeta: &Path, mut avance: impl FnMut(usize)) -> Informe {
    let mut h: Vec<Hallazgo> = Vec::new();
    let mut huella = Sha256::new();
    let mut n = 0usize;
    let mut incompleto = false;
    let mut cola: VecDeque<(PathBuf, usize)> = VecDeque::from([(carpeta.to_path_buf(), 0)]);
    let mut dirs_exe: Vec<PathBuf> = Vec::new();
    let nuevo = |h: &mut Vec<Hallazgo>, nivel, que: &str, porque: &str, ruta: String| {
        if h.len() < 300 && !h.iter().any(|x| x.ruta == ruta && x.que == que) {
            h.push(Hallazgo { nivel, que: que.into(), porque: porque.into(), ruta });
        }
    };

    while let Some((dir, prof)) = cola.pop_front() {
        let Ok(rd) = fs::read_dir(&dir) else { continue };
        let mut entradas: Vec<_> = rd.flatten().collect();
        entradas.sort_by_key(|e| e.file_name());
        let mut tiene_exe = false;
        for e in entradas {
            let p = e.path();
            let nombre = e.file_name().to_string_lossy().to_lowercase();
            let Ok(meta) = e.metadata() else { continue };
            if meta.is_dir() {
                // Ren'Py: carpeta de paquetes que no existe en Ren'Py normal.
                if nombre == "sys_config" && dir.file_name().is_some_and(|d| d.eq_ignore_ascii_case("python-packages")) {
                    nuevo(&mut h, "rojo", "Carpeta «sys_config» dentro de python-packages", "No existe en Ren'Py normal: es donde esconde su código el cargador «RenEngine».", rel(carpeta, &p));
                }
                if nombre == ".temp" && fs::read_dir(&p).map(|r| r.flatten().any(|x| matches!(ext_de(&x.path()).as_str(), "exe" | "dll"))).unwrap_or(false) {
                    nuevo(&mut h, "amarillo", "Carpeta oculta «.temp» con programas", "Los juegos no guardan programas en carpetas ocultas.", rel(carpeta, &p));
                }
                if prof < MAX_PROFUNDIDAD { cola.push_back((p, prof + 1)); }
                continue;
            }
            // Miles de texturas mejoradas de REX no gastan el tope; cualquier otra cosa ahí sí se mira.
            if (nombre.ends_with(".webp") || nombre.ends_with(".rxt")) && p.components().any(|c| c.as_os_str() == "rex_hd") { continue; }
            n += 1;
            if n % 2000 == 0 { avance(n); }
            if n > MAX_ARCHIVOS { incompleto = true; cola.clear(); break; }
            let ext = ext_de(&p);
            if crate::texturas::es_guion_de_rex(&nombre, &p) { continue; }
            if ext == "exe" { tiene_exe = true; }

            // Huella: nombre, tamaño y fecha de lo que se puede ejecutar o es código.
            if matches!(ext.as_str(), "exe" | "dll" | "py" | "rpy" | "rpa" | "js" | "bat" | "cmd" | "ps1" | "vbs") {
                huella.update(rel(carpeta, &p).to_lowercase().as_bytes());
                huella.update(meta.len().to_le_bytes());
                if let Ok(m) = meta.modified() {
                    if let Ok(d) = m.duration_since(std::time::UNIX_EPOCH) { huella.update(d.as_secs().to_le_bytes()); }
                }
            }

            // Cualquier motor.
            if EJECUTA_AL_ABRIR.contains(&ext.as_str()) {
                nuevo(&mut h, "rojo", &format!("Archivo .{ext} que hace cosas al abrirlo"), "Los juegos no necesitan scripts de Windows; un doble clic puede instalar algo.", rel(carpeta, &p));
            }
            if MSBUILD.contains(&ext.as_str()) {
                nuevo(&mut h, "rojo", "Archivo de compilación (MSBuild) dentro del juego", "Truco del cargador «RenPy Loader»: Windows lo usa para ejecutar código escondido.", rel(carpeta, &p));
            }
            if EJECUTABLES.contains(&ext.as_str()) {
                let sin = nombre.trim_end_matches(&format!(".{ext}"));
                if let Some(e2) = Path::new(sin).extension() {
                    if DISFRAZ.contains(&e2.to_string_lossy().to_lowercase().as_str()) {
                        nuevo(&mut h, "rojo", "Programa disfrazado con doble extensión", "Parece una imagen o un documento, pero es un programa.", rel(carpeta, &p));
                    }
                }
            }
            // Letras invisibles que dan la vuelta al nombre (un programa .exe se ve como .jpg).
            if nombre.contains(['\u{202e}', '\u{202d}', '\u{200f}', '\u{2066}', '\u{2067}', '\u{2068}']) {
                nuevo(&mut h, "rojo", "Nombre con letras invisibles que lo dan la vuelta", "Se usa para que un programa parezca una imagen o un documento.", rel(carpeta, &p));
            }
            // Ren'Py: archivo .rpa que no empieza como uno de verdad.
            if ext == "rpa" {
                let mut cab = [0u8; 7];
                let ok = fs::File::open(&p).and_then(|mut f| f.read_exact(&mut cab)).is_ok();
                if ok && !(cab.starts_with(b"RPA-3.") || cab.starts_with(b"RPA-2.") || cab.starts_with(b"RPA-4.")) {
                    nuevo(&mut h, "rojo", "Archivo .rpa que no es un archivo de Ren'Py", "Tiene la extensión de Ren'Py pero otro contenido: así se disfrazan programas.", rel(carpeta, &p));
                }
            }
            // Extensiones inventadas en archivos ocultos.
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                let oculto = meta.file_attributes() & 0x2 != 0;
                if oculto && !ext.is_empty() && ext.len() <= 3 && ext.chars().any(|c| c.is_ascii_digit()) && meta.len() > 100_000 {
                    nuevo(&mut h, "amarillo", "Archivo oculto con extensión inventada", "Los cargadores de malware guardan así sus piezas cifradas.", rel(carpeta, &p));
                }
            }
            // Reglas de texto.
            let aplica: Vec<&Regla> = REGLAS_TEXTO.iter().filter(|r| r.ext.contains(&ext.as_str())).collect();
            if !aplica.is_empty() && nombre != "rex_menu.js" && meta.len() <= MAX_TEXTO && (ext != "json" || nombre == "package.json") {
                if let Ok(b) = fs::read(&p) {
                    let t = String::from_utf8_lossy(&b).to_lowercase();
                    for r in aplica {
                        if r.buscar.iter().all(|x| t.contains(x)) {
                            nuevo(&mut h, r.nivel, r.que, r.porque, rel(carpeta, &p));
                        }
                    }
                }
            }
        }
        if tiene_exe { dirs_exe.push(dir); }
    }

    // DLL «proxy» junto a los .exe, salvo que sean de un mod conocido.
    for d in &dirs_exe {
        if mod_conocido(d).is_some() || d.join("REX_Menu.js").exists() { continue; }
        for dll in DLL_PROXY {
            let p = d.join(dll);
            if p.exists() && !es_de_rex(&p) {
                nuevo(&mut h, "amarillo", &format!("«{dll}» junto al juego"), "Windows la carga en lugar de la del sistema. La usan algunos mods, pero también el malware para colarse.", rel(carpeta, &p));
            }
        }
    }

    h.sort_by_key(|x| (x.nivel != "rojo", x.ruta.clone()));
    let nivel = if h.iter().any(|x| x.nivel == "rojo") { "rojo" } else if h.is_empty() { "verde" } else { "amarillo" };
    let huella = huella.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect();
    Informe { nivel, hallazgos: h, huella, archivos: n, incompleto }
}

#[tauri::command]
pub async fn seguridad_analizar(app: AppHandle, carpeta: String) -> Result<Informe, String> {
    let p = PathBuf::from(&carpeta);
    if !p.is_dir() { return Err("No encuentro esa carpeta".into()); }
    tauri::async_runtime::spawn_blocking(move || {
        analizar(&p, |n| { let _ = app.emit("seguridad-avance", n); })
    })
    .await
    .map_err(|e| e.to_string())
}

/// Capa 1: Defender en modo «solo informar». Nunca borra ni pone en cuarentena.
#[tauri::command]
pub async fn seguridad_defender(carpeta: String) -> Result<serde_json::Value, String> {
    let p = PathBuf::from(&carpeta);
    if !p.is_dir() { return Err("No encuentro esa carpeta".into()); }
    #[cfg(target_os = "linux")]
    return clamav(p).await;
    #[allow(unreachable_code)]
    let base = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
    let mp = PathBuf::from(base).join("Windows Defender").join("MpCmdRun.exe");
    if !mp.exists() { return Ok(serde_json::json!({"estado": "sin-defender"})); }
    let salida = tauri::async_runtime::spawn_blocking(move || {
        let mut c = std::process::Command::new(&mp);
        c.args(["-Scan", "-ScanType", "3", "-File"]).arg(&p).arg("-DisableRemediation");
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000);
        }
        c.output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("No pude abrir Defender: {e}"))?;
    let texto = String::from_utf8_lossy(&salida.stdout).into_owned();
    let estado = match salida.status.code() {
        Some(0) => "limpio",
        Some(2) => "amenaza",
        _ if texto.to_lowercase().contains("disabled") || texto.contains("0x800106ba") => "defender-apagado",
        _ => "error",
    };
    let amenazas: Vec<String> = texto.lines().filter(|l| l.to_lowercase().contains("threat")).map(|l| l.trim().to_string()).take(20).collect();
    Ok(serde_json::json!({"estado": estado, "amenazas": amenazas}))
}

/// CAZU (Linux): en vez de Defender usa ClamAV (clamscan) si está instalado, también
/// en modo «solo informar»: nunca borra ni mueve nada.
#[cfg(target_os = "linux")]
async fn clamav(p: PathBuf) -> Result<serde_json::Value, String> {
    let hay = std::env::var_os("PATH").is_some_and(|ps| std::env::split_paths(&ps).any(|d| d.join("clamscan").is_file()));
    if !hay {
        return Ok(serde_json::json!({"estado": "sin-defender", "nota": "En Linux REX usa ClamAV: sudo apt install clamav"}));
    }
    let salida = tauri::async_runtime::spawn_blocking(move || {
        std::process::Command::new("clamscan").args(["-r", "--infected", "--no-summary"]).arg(&p).output()
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| format!("No pude abrir ClamAV: {e}"))?;
    let texto = String::from_utf8_lossy(&salida.stdout).into_owned();
    let estado = match salida.status.code() { Some(0) => "limpio", Some(1) => "amenaza", _ => "error" };
    let amenazas: Vec<String> = texto.lines().filter(|l| l.ends_with("FOUND")).map(|l| l.trim().to_string()).take(20).collect();
    Ok(serde_json::json!({"estado": estado, "amenazas": amenazas}))
}

/// «Abrir carpeta»: muestra el archivo en el Explorador (solo dentro de la carpeta del juego).
#[tauri::command]
pub fn seguridad_mostrar(carpeta: String, ruta: String) -> Result<(), String> {
    let base = fs::canonicalize(&carpeta).map_err(|_| "No encuentro la carpeta del juego")?;
    let p = fs::canonicalize(base.join(&ruta)).map_err(|_| "Ese archivo ya no está")?;
    if !p.starts_with(&base) { return Err("Ruta fuera del juego".into()); }
    #[cfg(target_os = "linux")]
    {
        // CAZU (Linux): abre la carpeta que contiene el archivo con el gestor de archivos.
        let dir = if p.is_dir() { p.clone() } else { p.parent().map(Path::to_path_buf).unwrap_or(base) };
        std::process::Command::new("xdg-open").arg(dir).spawn().map_err(|e| e.to_string())?;
        return Ok(());
    }
    #[allow(unreachable_code)]
    let win = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let limpio = p.to_string_lossy().trim_start_matches(r"\\?\").to_string();
    std::process::Command::new(PathBuf::from(win).join("explorer.exe"))
        .arg(format!("/select,{limpio}"))
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Señales de anti-trampas: en la carpeta del juego y en los procesos abiertos.
pub fn antitrampas_en(carpeta: Option<&Path>, procesos: &[String]) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut poner = |s: &str| if !v.iter().any(|x| x == s) { v.push(s.to_string()) };
    if let Some(c) = carpeta {
        let mut cola: VecDeque<(PathBuf, usize)> = VecDeque::from([(c.to_path_buf(), 0)]);
        let mut vistos = 0;
        while let Some((d, prof)) = cola.pop_front() {
            let Ok(rd) = fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                vistos += 1;
                if vistos > 50_000 { break; }
                let n = e.file_name().to_string_lossy().to_lowercase();
                if n.starts_with("easyanticheat") { poner("Easy Anti-Cheat"); }
                if n == "battleye" || n.starts_with("beservice") { poner("BattlEye"); }
                if n == "start_protected_game.exe" { poner("Easy Anti-Cheat"); }
                if n.starts_with("xigncode") { poner("XIGNCODE3"); }
                if n.starts_with("nprotect") || n.starts_with("gameguard") { poner("nProtect GameGuard"); }
                if n.starts_with("mhyprot") { poner("mhyprot"); }
                if n.starts_with("ace-base") || n.starts_with("sguard") { poner("ACE (Tencent)"); }
                if n.starts_with("vanguard") { poner("Riot Vanguard"); }
                if prof < 3 && e.path().is_dir() { cola.push_back((e.path(), prof + 1)); }
            }
        }
    }
    for p in procesos {
        let n = p.to_lowercase();
        if n.starts_with("easyanticheat") { poner("Easy Anti-Cheat"); }
        if n.starts_with("beservice") || n.starts_with("bedaisy") { poner("BattlEye"); }
        if n == "vgc.exe" || n == "vgtray.exe" { poner("Riot Vanguard"); }
        if n.starts_with("faceit") { poner("FACEIT"); }
    }
    v
}

#[tauri::command]
pub async fn seguridad_antitrampas(carpeta: Option<String>) -> Vec<String> {
    tauri::async_runtime::spawn_blocking(move || {
        let procesos: Vec<String> = match sysinfo::System::new() {
            Ok(mut s) => {
                s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
                s.processes().values().map(|p| p.name().to_string_lossy().into_owned()).collect()
            }
            Err(_) => vec![],
        };
        antitrampas_en(carpeta.as_deref().map(Path::new), &procesos)
    })
    .await
    .unwrap_or_default()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn carpeta(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_seg_{nombre}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn juego_limpio_sale_verde() {
        let d = carpeta("limpio");
        fs::write(d.join("Game.exe"), b"MZ").unwrap();
        fs::create_dir_all(d.join("www/js/plugins")).unwrap();
        fs::write(d.join("www/js/plugins/Menu.js"), b"var x = 1;").unwrap();
        let i = analizar(&d, |_| {});
        assert_eq!(i.nivel, "verde", "{:?}", i.hallazgos);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn bat_y_doble_extension_salen_rojo_sin_tocar_nada() {
        let d = carpeta("rojo");
        fs::write(d.join("Game.exe"), b"MZ").unwrap();
        fs::write(d.join("prueba.bat"), b"").unwrap();
        fs::write(d.join("foto.jpg.exe"), b"hola").unwrap();
        let i = analizar(&d, |_| {});
        assert_eq!(i.nivel, "rojo");
        assert_eq!(i.hallazgos.iter().filter(|h| h.nivel == "rojo").count(), 2, "{:?}", i.hallazgos);
        // Solo avisa: los archivos siguen ahí.
        assert!(d.join("prueba.bat").exists() && d.join("foto.jpg.exe").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn nombre_al_reves_y_powershell_escondido() {
        let d = carpeta("rtlo");
        fs::write(d.join("foto\u{202e}gpj.exe"), b"MZ").unwrap();
        fs::write(d.join("inicio.py"), b"import os\nos.system('powershell -enc AAAA')").unwrap();
        let i = analizar(&d, |_| {});
        let ques: Vec<&str> = i.hallazgos.iter().map(|h| h.que.as_str()).collect();
        assert!(ques.iter().any(|q| q.contains("letras invisibles")), "{ques:?}");
        assert!(ques.iter().any(|q| q.contains("PowerShell")), "{ques:?}");
        assert_eq!(i.nivel, "rojo");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn renpy_falso_y_plugin_raro() {
        let d = carpeta("renpy");
        fs::create_dir_all(d.join("game/python-packages/sys_config")).unwrap();
        fs::write(d.join("game/archive.rpa"), b"PK\x03\x04trampa").unwrap();
        fs::write(d.join("game/script.rpy"), b"import subprocess, base64\nbase64.b64decode('x')").unwrap();
        fs::create_dir_all(d.join("js/plugins")).unwrap();
        fs::write(d.join("js/plugins/Raro.js"), b"require('child_process').exec('x'); const https = require('https'); https.get('h'); 'a.exe'").unwrap();
        let i = analizar(&d, |_| {});
        let ques: Vec<&str> = i.hallazgos.iter().map(|h| h.que.as_str()).collect();
        assert!(ques.iter().any(|q| q.contains("sys_config")), "{ques:?}");
        assert!(ques.iter().any(|q| q.contains(".rpa")), "{ques:?}");
        assert!(ques.iter().any(|q| q.contains("codificado")), "{ques:?}");
        assert!(ques.iter().any(|q| q.contains("baja un programa")), "{ques:?}");
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn dll_proxy_avisa_salvo_mod_conocido_y_huella_cambia() {
        let d = carpeta("proxy");
        fs::write(d.join("Game.exe"), b"MZ").unwrap();
        fs::write(d.join("version.dll"), b"MZ").unwrap();
        let a = analizar(&d, |_| {});
        assert_eq!(a.nivel, "amarillo");
        fs::write(d.join("ReShade.ini"), b"").unwrap();
        fs::write(d.join("otra.dll"), b"MZ").unwrap();
        let b = analizar(&d, |_| {});
        assert_eq!(b.nivel, "verde", "{:?}", b.hallazgos);
        assert_ne!(a.huella, b.huella);
        let _ = fs::remove_dir_all(&d);
    }

    /// REX_JUEGO=<carpeta> cargo test seguridad_real -- --ignored --nocapture
    #[test]
    #[ignore]
    fn seguridad_real() {
        let d = std::env::var("REX_JUEGO").expect("REX_JUEGO");
        let i = analizar(Path::new(&d), |_| {});
        println!("{} archivos, nivel {}", i.archivos, i.nivel);
        for h in &i.hallazgos { println!("{} | {} | {}", h.nivel, h.que, h.ruta); }
    }

    #[test]
    fn detecta_antitrampas() {
        let d = carpeta("eac");
        fs::create_dir_all(d.join("EasyAntiCheat")).unwrap();
        assert_eq!(antitrampas_en(Some(&d), &[]), vec!["Easy Anti-Cheat"]);
        assert_eq!(antitrampas_en(None, &["vgc.exe".into()]), vec!["Riot Vanguard"]);
        assert!(antitrampas_en(None, &["notepad.exe".into()]).is_empty());
        let _ = fs::remove_dir_all(&d);
    }
}
