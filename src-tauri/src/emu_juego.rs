//! El juego de consola que está abierto: lo lanza, le pone la calidad y le pasa lo que pide el panel (trucos en vivo,
//! momentos guardados, ajustes). PS1, PSP y PS2 (PS2REX) corren dentro de REX (rex-consola con el motor de la app del
//! celular); PS3, PS4 y, si se prefiere, PS2 y PSP, en su emulador, y REX entra a sus trucos por la puerta que ese emulador trae (PINE). Firmado: CAZU
use crate::emuladores;
use crate::play;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

type R<T> = Result<T, String>;

/// Lo que corre dentro de REX: consola, núcleo de libretro, sus archivos propios y cómo saber que ya están.
/// `zip`: de dónde se baja un motor nuestro; vacío = de libretro.
struct Motor { consola: &'static str, nucleo: &'static str, sistema: &'static str, seña: &'static str, zip: &'static str }
const MOTORES: &[Motor] = &[
    // Trae su propio arranque libre: no hace falta la BIOS.
    Motor { consola: "ps1", nucleo: "pcsx_rearmed", sistema: "", seña: "", zip: "" },
    Motor { consola: "psp", nucleo: "ppsspp", sistema: "PPSSPP", seña: "bios/PPSSPP/compat.ini", zip: "" },
    // PS2REX: Play! con los cambios de REX (android/ps2). No pide BIOS; abre menos juegos que PCSX2.
    Motor { consola: "ps2", nucleo: "rexps2", sistema: "", seña: "", zip: "https://github.com/cristianalexiszabala-code/REX/releases/download/motores/rexps2-windows-x86_64.zip" },
];
const PS1_ZIP: &str = "https://github.com/cristianalexiszabala-code/REX/releases/download/motores/rexps1-windows-x86_64.zip";
const PS2REX: &str = "PS2REX";
/// Los motores que compila REX son para Windows de 64 bits; en lo demás, PS2 se juega con PCSX2.
const WINDOWS_64: bool = cfg!(all(windows, target_arch = "x86_64"));
/// PSREX, el PSP de REX (PPSSPP con nuestros cambios, android/psp). Si está bajado, se usa en vez del de libretro.
const PSREX: &str = "rexpsp";
const PSREX_ZIP: &str = "https://github.com/cristianalexiszabala-code/REX/releases/download/motores/rexpsp-windows-x86_64.zip";
/// Se sube cuando cambia android/psp (igual que en el celular, ps1.rs): a quien tenga uno anterior se le ofrece actualizarlo.
const PSREX_V: &str = "4";
fn marca_psrex(app: &AppHandle) -> R<PathBuf> { Ok(crate::consola::ruta_nucleo(app, PSREX)?.with_extension("version")) }
fn psrex_viejo(app: &AppHandle) -> bool { esta(app, PSREX) && marca_psrex(app).is_ok_and(|p| std::fs::read_to_string(p).map_or(true, |v| v.trim() != PSREX_V)) }
/// Lo mismo para los de PS1 (android/ps1) y PS2 (android/ps2); en el celular, ps1.rs.
fn version_de(c: &str) -> Option<&'static str> { match c { "ps1" | "ps2" if WINDOWS_64 => Some("2"), _ => None } }
fn marca_de(app: &AppHandle, m: &Motor) -> R<PathBuf> { Ok(crate::consola::ruta_nucleo(app, m.nucleo)?.with_extension("version")) }
fn nuestro_viejo(app: &AppHandle, c: &str) -> bool {
    let (Some(v), Some(m)) = (version_de(c), motor(c)) else { return false };
    esta(app, m.nucleo) && marca_de(app, m).is_ok_and(|p| std::fs::read_to_string(p).map_or(true, |x| x.trim() != v))
}
fn apuntar_version(app: &AppHandle, m: &Motor) { if let (Some(v), Ok(p)) = (version_de(m.consola), marca_de(app, m)) { let _ = std::fs::write(p, v); } }
fn hay_psrex(c: &str) -> bool { c == "psp" && cfg!(all(windows, target_arch = "x86_64")) }
fn esta(app: &AppHandle, nucleo: &str) -> bool { crate::consola::ruta_nucleo(app, nucleo).is_ok_and(|p| p.is_file()) }
fn con_psrex(app: &AppHandle, c: &str) -> bool { hay_psrex(c) && esta(app, PSREX) }
fn nucleo(app: &AppHandle, m: &Motor) -> &'static str { if con_psrex(app, m.consola) { PSREX } else { m.nucleo } }
/// Las partidas rápidas de un motor de PSP no abren en el otro: cada uno guarda las suyas.
fn rapidas(app: &AppHandle, c: &str) -> &'static str { if con_psrex(app, c) { "rapidas_rex" } else { "rapidas" } }
fn motor(c: &str) -> Option<&'static Motor> { MOTORES.iter().find(|m| m.consola == c && (c != "ps2" || WINDOWS_64)) }
/// El emulador de emuladores.rs que juega esa consola.
fn externo(c: &str) -> Option<&'static str> { Some(match c { "ps2" => "pcsx2", "ps3" => "rpcs3", "ps4" => "shadps4", "ps5" => "kyty", "psp" => "ppsspp", _ => return None }) }

struct Abierto {
    consola: String, id: String, serie: String, titulo: String, desde: Instant,
    /// Dentro de REX: por dónde se le habla y las preguntas que esperan respuesta.
    voz: Option<ChildStdin>, esperan: HashMap<u64, Sender<R<Value>>>, turno: u64, pid: u32,
}
static ABIERTO: Mutex<Option<Abierto>> = Mutex::new(None);
fn abierto() -> MutexGuard<'static, Option<Abierto>> { ABIERTO.lock().unwrap_or_else(|e| e.into_inner()) }

fn datos(app: &AppHandle, c: &str) -> R<PathBuf> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?.join("consolas").join(rex_ps1::partidas::limpio(c));
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}
fn listo(app: &AppHandle, m: &Motor) -> bool {
    esta(app, nucleo(app, m)) && (m.seña.is_empty() || datos(app, m.consola).is_ok_and(|d| d.join(m.seña).is_file()))
}
async fn aparte<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

/// Qué hay para esa consola: `{dentro, listo, propio, nombre, emulador, opciones}`. `propio`: ¿está puesto PSREX? (null si aquí no se puede); `viejo`: hay uno más nuevo. `opciones` = todos los ajustes, con su explicación; con `aparte`, los del emulador aparte.
#[tauri::command(async)]
pub fn emu_motor(app: AppHandle, consola: String, aparte: Option<bool>) -> Value {
    let m = motor(&consola);
    let opciones = match rex_ps1::vivo::Consola::de(&consola) { Ok(c) if m.is_some() && aparte != Some(true) => json!(rex_ps1::opciones::de(c)), _ => play::opciones(&consola) };
    // Los textos son los mismos de la app del celular. Vulkan, dentro de REX, solo está en el celular.
    let mut opciones: Value = serde_json::from_str(&opciones.to_string().replace("celulares", "equipos").replace("celular", "PC")).unwrap_or(opciones);
    if let Some(l) = opciones.as_array_mut() { l.retain(|o| o["id"] != "rex_grafica" && !rex_ps1::opciones::solo_vulkan(o["id"].as_str().unwrap_or(""))) }
    json!({ "dentro": m.is_some(), "listo": m.is_some_and(|m| listo(&app, m)), "propio": hay_psrex(&consola).then(|| esta(&app, PSREX)), "viejo": (hay_psrex(&consola) && psrex_viejo(&app)) || nuestro_viejo(&app, &consola), "nombre": (consola == "ps2" && m.is_some()).then_some(PS2REX), "emulador": externo(&consola), "opciones": opciones })
}

/// Baja lo que falta para jugar esa consola dentro de REX (1 a 17 MB). El avance sale en Descargas.
/// `propio` (PSP): true pone PSREX, false vuelve al de siempre. Sin decirlo se prefiere PSREX, y si no baja, el de siempre.
#[tauri::command]
pub async fn emu_motor_bajar(app: AppHandle, consola: String, propio: Option<bool>) -> R<()> {
    let m = motor(&consola).ok_or("Esa consola se juega con su propio emulador")?;
    if propio.is_some() && jugando(&consola) { return Err("Cierra primero el juego de PSP".into()) }
    let viejo = nuestro_viejo(&app, &consola);
    if viejo && jugando(&consola) { return Err("Cierra primero el juego".into()) }
    let mut falta = !esta(&app, nucleo(&app, m)) || viejo;
    if hay_psrex(&consola) && (!esta(&app, PSREX) || psrex_viejo(&app)) && (propio == Some(true) || (propio.is_none() && falta)) {
        match crate::consola::bajar_nucleo_de(&app, PSREX, PSREX_ZIP).await { Ok(()) => { falta = false; let _ = std::fs::write(marca_psrex(&app)?, PSREX_V); } Err(e) if propio.is_some() => return Err(e), Err(_) => {} }
    }
    if propio == Some(false) { falta = !esta(&app, m.nucleo) }
    // PS1: el mismo motor en la versión que REX compila y prueba (android/ps1); si no está, el de libretro.
    if falta && consola == "ps1" && WINDOWS_64 {
        match crate::consola::bajar_nucleo_de(&app, m.nucleo, PS1_ZIP).await { Ok(()) => { falta = false; apuntar_version(&app, m) } Err(e) if viejo => return Err(e), Err(_) => {} }
    }
    if falta && m.zip.is_empty() { crate::consola::bajar_nucleo(&app, m.nucleo).await?; }
    if falta && !m.zip.is_empty() {
        crate::consola::bajar_nucleo_de(&app, m.nucleo, m.zip).await.map_err(|e| format!("No pude bajar {PS2REX}. Mientras tanto puedes usar PCSX2. ({e})"))?;
        apuntar_version(&app, m);
    }
    if propio == Some(false) && con_psrex(&app, &consola) {
        std::fs::remove_file(crate::consola::ruta_nucleo(&app, PSREX)?).map_err(|e| format!("No pude quitar PSREX: {e}"))?;
    }
    if !listo(&app, m) {
        let url = format!("https://buildbot.libretro.com/assets/system/{}.zip", m.sistema);
        let zip = crate::descargas::a_memoria(&format!("sistema-{}", m.consola), &format!("archivos de {}", m.sistema), &url).await?;
        let d = datos(&app, m.consola)?;
        aparte(move || sistema_del_zip(&zip, m, &d)).await?;
    }
    Ok(())
}
/// Los archivos propios del emulador, todos bajo su carpeta. La seña va de última: si algo falla, se repite.
fn sistema_del_zip(zip: &[u8], m: &Motor, a: &Path) -> R<()> {
    let mal = |e: std::io::Error| format!("No pude guardar el emulador: {e}");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip)).map_err(|_| "El emulador se bajó dañado. Prueba otra vez.")?;
    let (mut ultimo, mut queda) = (None, 128u64 << 20);
    for i in 0..z.len() {
        let f = z.by_index(i).map_err(|e| e.to_string())?;
        let Some(r) = f.enclosed_name().filter(|r| r.starts_with(m.sistema)) else { return Err("La descarga trae archivos de más; no la uso".into()) };
        if f.is_dir() { continue }
        let mut b = Vec::new();
        f.take(queda).read_to_end(&mut b).map_err(mal)?;
        queda -= b.len() as u64;
        let r = Path::new("bios").join(r);
        if r == Path::new(m.seña) { ultimo = Some(b); continue }
        let r = a.join(r);
        if let Some(d) = r.parent() { std::fs::create_dir_all(d).map_err(mal)? }
        std::fs::write(r, b).map_err(mal)?;
    }
    rex_ps1::partidas::escribir(&a.join(m.seña), &ultimo.ok_or("La descarga vino incompleta. Prueba otra vez.")?)
}

/// Lo que la persona cambió jugando: `{calidad, ajustes}` o null. Si REX guardó el momento al salir, `seguir`.
#[tauri::command(async)]
pub fn emu_recuerdo(app: AppHandle, consola: String, id: String) -> R<Value> {
    let (d, id) = (datos(&app, &consola)?, rex_ps1::partidas::limpio(&id));
    let v: Value = std::fs::read(d.join("ajustes").join(format!("{id}.json"))).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(json!({}));
    Ok(json!({ "calidad": v["calidad"], "ajustes": v["ajustes"], "seguir": d.join(rapidas(&app, &consola)).join(id).join("0.estado").is_file() }))
}

#[derive(Deserialize)]
pub struct Pedido {
    consola: String, ruta: String, id: String,
    #[serde(default)] serie: String,
    titulo: String,
    #[serde(default)] calidad: String,
    #[serde(default)] ajustes: BTreeMap<String, String>,
    /// Seguir donde quedó (dentro de REX).
    #[serde(default)] seguir: bool,
    #[serde(default)] llena: bool,
    /// PSP y PS2: abrirlo en PPSSPP o PCSX2 y no dentro de REX.
    #[serde(default)] aparte: bool,
}

#[tauri::command]
pub async fn emu_jugar(app: AppHandle, juego: Pedido) -> R<()> {
    aparte(move || {
        // De a uno: dos toques seguidos no abren dos juegos.
        static ABRIENDO: Mutex<()> = Mutex::new(());
        let _uno = ABRIENDO.lock().unwrap_or_else(|e| e.into_inner());
        if abierto().is_some() { return Err("Ya hay un juego de consola abierto. Ciérralo primero.".into()) }
        if !Path::new(&juego.ruta).exists() { return Err("Ese juego ya no está ahí. ¿Lo moviste o desconectaste el disco?".into()) }
        match motor(&juego.consola).filter(|_| !juego.aparte) { Some(m) => dentro(app, juego, m), None => fuera(app, juego) }
    }).await
}

fn anotar(j: &Pedido, voz: Option<ChildStdin>, pid: u32) {
    *abierto() = Some(Abierto { consola: j.consola.clone(), id: j.id.clone(), serie: j.serie.clone(), titulo: j.titulo.clone(), desde: Instant::now(), voz, esperan: HashMap::new(), turno: 0, pid });
}
/// Todo lo que se le cuenta a las ventanas de REX pasa por aquí.
fn contar(app: &AppHandle, v: &Value) {
    // Los FPS de cada segundo solo le sirven al panel, y si se está viendo.
    if v["evento"] == "marcha" && !app.get_webview_window("emu").is_some_and(|w| w.is_visible().unwrap_or(false)) { return }
    // Con un juego tapando REX, su página puede estar suspendida: lo importante la despierta.
    if v["evento"] != "marcha" { crate::webview_ram::despertar(app); }
    let _ = app.emit("emu", v);
}
/// El juego se cerró: se le dice a la página cuánto se jugó, y si algo salió mal.
fn termino(app: &AppHandle, error: Option<String>, abrio: bool) {
    let Some(a) = abierto().take() else { return };
    let _ = crate::vivo::orden("soltar", &json!({}));
    if let Some(w) = app.get_webview_window("emu") { let _ = w.close(); }
    contar(app, &json!({ "evento": "fin", "consola": a.consola, "id": a.id, "segundos": a.desde.elapsed().as_secs(), "error": error, "abrio": abrio }));
    let _ = app.emit("partidas-cambiaron", json!({ "consola": a.consola }));
}

fn dentro(app: AppHandle, j: Pedido, m: &Motor) -> R<()> {
    if !listo(&app, m) { return Err("FALTA_MOTOR".into()) }
    let d = datos(&app, m.consola)?;
    let pedido = d.join("pedido.json");
    let ruta = Path::new(&j.ruta);
    let p = json!({ "nucleo": crate::consola::ruta_nucleo(&app, nucleo(&app, m))?, "rapidas": rapidas(&app, m.consola), "datos": d, "id": j.id, "consola": m.consola, "titulo": j.titulo, "ruta": ruta,
        "principal": ruta.file_name().map(|n| n.to_string_lossy()), "calidad": j.calidad, "ajustes": j.ajustes, "seguir": j.seguir, "llena": j.llena, "controles": crate::controles::para(&app, m.consola, &j.id) });
    std::fs::write(&pedido, p.to_string()).map_err(|e| e.to_string())?;
    let mut hijo = Command::new(crate::consola::programa(&app)?).arg("--pedido").arg(&pedido).current_dir(&d)
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(std::fs::File::create(d.join("ultimo.txt")).map_or_else(|_| Stdio::null(), Stdio::from))
        .spawn().map_err(|e| format!("No pude abrir REX Consola: {e}"))?;
    let (voz, oye) = (hijo.stdin.take(), hijo.stdout.take().ok_or("REX Consola no contesta")?);
    anotar(&j, voz, hijo.id());
    std::thread::spawn(move || {
        let (mut fin, mut abrio) = (None, false);
        // Los núcleos también escriben ahí sus cosas: solo valen los renglones que son de REX.
        for l in std::io::BufReader::new(oye).lines().map_while(Result::ok) {
            let Ok(v) = serde_json::from_str::<Value>(&l) else { continue };
            if let Some(n) = v["n"].as_u64() {
                let quien = abierto().as_mut().and_then(|a| a.esperan.remove(&n));
                if let Some(q) = quien { let _ = q.send(match v["error"].as_str() { Some(e) => Err(e.into()), None => Ok(v["ok"].clone()) }); }
                continue;
            }
            match v["evento"].as_str() {
                Some("fin") => fin = Some(v["error"].as_str().map(String::from)),
                Some("menu") => { let _ = panel(&app, Some(&v)); }
                Some(e) => { abrio |= e == "listo"; contar(&app, &v); }
                None => {}
            }
        }
        let _ = hijo.wait();
        termino(&app, fin.unwrap_or_else(|| Some("El juego se cerró solo. Prueba otra vez con «Modo seguro».".into())), abrio);
    });
    Ok(())
}

/* ---------------- los emuladores aparte ---------------- */

/// Carpeta de ajustes de PCSX2: junto al programa si es portátil; si no, en Documentos.
pub(crate) fn carpeta_pcsx2(exe: &Path) -> Option<PathBuf> {
    let d = exe.parent()?;
    if ["portable.ini", "portable.txt"].iter().any(|x| d.join(x).is_file()) { return Some(d.into()) }
    if cfg!(windows) { Some(dirs::document_dir()?.join("PCSX2")) } else { Some(dirs::config_dir()?.join("PCSX2")) }
}
/// Carpeta «config» de RPCS3 y la de los ajustes por juego.
fn carpeta_rpcs3(exe: &Path) -> Option<PathBuf> {
    if !cfg!(windows) { return Some(dirs::config_dir()?.join("rpcs3")) }
    let d = exe.parent()?;
    Some(if d.join("portable").is_dir() { d.join("portable/config") } else { d.join("config") })
}
/// Guarda una vez cómo estaba (.rexbak) antes de tocar un archivo de la persona.
fn cambiar(f: &Path, nuevo: &str) -> R<()> {
    let antes = std::fs::read_to_string(f).unwrap_or_default();
    if antes == nuevo { return Ok(()) }
    let copia = PathBuf::from(format!("{}.rexbak", f.display()));
    if !antes.is_empty() && !copia.exists() { std::fs::copy(f, &copia).map_err(|e| e.to_string())?; }
    if let Some(d) = f.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())? }
    crate::traduccion::escribir_seguro(f, nuevo.as_bytes().to_vec()).map_err(|e| e.to_string())
}
const DE_REX: &str = "# Lo puso REX. Bórralo y RPCS3 usará sus ajustes generales.\n";
/// Los ajustes de un juego de PS3, solo con lo que cambia: lo demás lo toma RPCS3 de los generales.
fn yaml_rpcs3(c: &[(&str, &str, &str)]) -> String {
    let mut t = String::from(DE_REX);
    let mut secciones: Vec<&str> = c.iter().map(|x| x.0).collect();
    secciones.dedup();
    for s in secciones { t += &format!("{s}:\n"); for x in c.iter().filter(|x| x.0 == s) { t += &format!("  {}: {}\n", x.1, x.2) } }
    t
}
/// Le abre la puerta de los trucos y le pone la calidad elegida. Lo que falle aquí no impide jugar.
fn preparar(app: Option<&AppHandle>, exe: &Path, j: &Pedido) -> R<()> {
    let c = play::cambios(&j.consola, &j.ajustes);
    match j.consola.as_str() {
        "ps2" => {
            let f = carpeta_pcsx2(exe).ok_or("No encontré los ajustes de PCSX2")?.join("inis/PCSX2.ini");
            // Si no existe, PCSX2 todavía no se ha abierto: su primera vez la lleva él.
            let Ok(t) = std::fs::read_to_string(&f) else { return Ok(()) };
            let mut c = c;
            c.extend([("EmuCore", "EnablePINE", "true"), ("EmuCore", "PINESlot", "28011")]);
            let t = play::poner_ini(&t, &c);
            let Some(app) = app else { return cambiar(&f, &t) };
            cambiar(&f, &crate::controles::para_pcsx2(app, &j.id, &t))?;
            crate::controles::devuelto_pcsx2(app, &j.id);
            Ok(())
        }
        // PPSSPP aparte: su puerta para los trucos es el depurador remoto.
        "psp" => {
            let d = exe.parent().filter(|d| !d.join("installed.txt").is_file()).map(|d| d.join("memstick"));
            let f = d.into_iter().chain(dirs::document_dir().map(|d| d.join("PPSSPP"))).chain(dirs::config_dir().map(|d| d.join("ppsspp")))
                .map(|d| d.join("PSP/SYSTEM/ppsspp.ini")).find(|f| f.is_file());
            let Some(f) = f else { return Ok(()) };
            let t = std::fs::read_to_string(&f).map_err(|e| e.to_string())?;
            cambiar(&f, &play::poner_ini(&t, &[("General", "RemoteDebuggerOnStartup", "True"), ("General", "RemoteISOPort", &rex_ps1::puertas::PUERTO_PSP.to_string())]))
        }
        "ps3" => {
            let d = carpeta_rpcs3(exe).ok_or("No encontré los ajustes de RPCS3")?;
            cambiar(&d.join("ipc.yml"), "IPC Server enabled: true\nIPC Port: 28012\n")?;
            if c.is_empty() || !j.serie.chars().all(|c| c.is_ascii_alphanumeric()) || j.serie.is_empty() { return Ok(()) }
            // Un ajuste por juego que hizo la persona manda siempre.
            let f = d.join("custom_configs").join(format!("config_{}.yml", j.serie));
            if std::fs::read_to_string(&f).is_ok_and(|t| !t.starts_with(DE_REX)) { return Ok(()) }
            if let Some(d) = f.parent() { std::fs::create_dir_all(d).map_err(|e| e.to_string())? }
            std::fs::write(&f, yaml_rpcs3(&c)).map_err(|e| e.to_string())
        }
        _ => Ok(()),
    }
}

fn fuera(app: AppHandle, j: Pedido) -> R<()> {
    let cual = externo(&j.consola).ok_or("No sé con qué abrir ese juego")?;
    let exe = emuladores::ruta_programa(&app, cual).ok_or("FALTA_EMULADOR")?;
    if let Err(e) = preparar(Some(&app), &exe, &j) { contar(&app, &json!({ "evento": "aviso", "texto": format!("El juego abre igual, pero no pude ponerle tus ajustes: {e}") })); }
    let mut hijo: Child = emuladores::abrir(&app, cual, Some(j.ruta.clone()))?;
    anotar(&j, None, hijo.id());
    contar(&app, &json!({ "evento": "listo", "consola": j.consola, "id": j.id }));
    std::thread::spawn(move || {
        let r = hijo.wait();
        termino(&app, r.err().map(|e| e.to_string()), true);
    });
    Ok(())
}

/* ---------------- el panel ---------------- */

#[tauri::command]
pub fn emu_abierto() -> Value {
    abierto().as_ref().map_or(Value::Null, |a| json!({ "consola": a.consola, "id": a.id, "serie": a.serie, "titulo": a.titulo, "dentro": a.voz.is_some(), "segundos": a.desde.elapsed().as_secs() }))
}

/// Lo que pide el panel. «listas» baja los trucos ya hechos; lo demás lo contesta el juego.
#[tauri::command]
pub async fn emu_orden(app: AppHandle, que: String, v: Value) -> R<Value> {
    aparte(move || {
        let (consola, serie, titulo, dentro) = abierto().as_ref().map(|a| (a.consola.clone(), a.serie.clone(), a.titulo.clone(), a.voz.is_some())).ok_or("SIN_JUEGO")?;
        if que == "listas" || !dentro {
            let d = if dentro { datos(&app, &consola)? } else { datos(&app, "vivo")? };
            let base = json!({ "consola": consola, "serie": serie, "titulo": titulo, "datos": d });
            if que == "listas" || que == "conectar" { return crate::vivo::orden(&que, &base) }
            // La primera pregunta entra sola: la persona no tiene que «conectar» nada.
            return match crate::vivo::orden(&que, &v) { Err(e) if e == "SIN_JUEGO" => { crate::vivo::orden("conectar", &base)?; crate::vivo::orden(&que, &v) } r => r };
        }
        pedir(&que, &v)
    }).await
}
/// Cambiaron los controles: si el juego abierto corre dentro de REX, le llegan ya. No espera la respuesta.
pub(crate) fn controles(cuales: impl FnOnce(&str, &str) -> Value) {
    let mut g = abierto();
    let Some(a) = g.as_mut() else { return };
    let v = cuales(&a.consola, &a.id);
    if let Some(voz) = a.voz.as_mut() { let _ = writeln!(voz, "{}", json!({ "que": "controles", "v": v })).and_then(|_| voz.flush()); }
}
fn pedir(que: &str, v: &Value) -> R<Value> {
    let (tx, rx) = channel();
    {
        let mut g = abierto();
        let a = g.as_mut().ok_or("SIN_JUEGO")?;
        a.turno += 1;
        let n = a.turno;
        a.esperan.insert(n, tx);
        let voz = a.voz.as_mut().ok_or("SIN_JUEGO")?;
        writeln!(voz, "{}", json!({ "n": n, "que": que, "v": v })).and_then(|_| voz.flush()).map_err(|_| "El juego ya se cerró")?;
    }
    rx.recv_timeout(Duration::from_secs(30)).map_err(|_| "El juego no contestó. Prueba otra vez.".to_string())?
}

/* ---------------- texturas HD de PSP ---------------- */

#[tauri::command(async)]
pub fn emu_texturas(app: AppHandle, serie: String) -> bool { datos(&app, "psp").is_ok_and(|d| crate::play_texturas::hay(&d, &serie)) }

#[tauri::command]
pub async fn emu_texturas_poner(app: AppHandle, ruta: PathBuf, serie: String, reemplazar: bool) -> R<usize> {
    if jugando("psp") { return Err("Cierra el juego de PSP antes de cambiar sus texturas".into()) }
    let d = datos(&app, "psp")?;
    aparte(move || {
        let f = std::fs::File::open(&ruta).map_err(|_| "No pude abrir ese archivo")?;
        let mut visto = 0;
        crate::play_texturas::poner(f.into(), &d, &serie, reemplazar, crate::emu_abrir::libre(&d), &mut |hechos, total| {
            let va = hechos * 100 / total.max(1);
            if va != visto { visto = va; let _ = app.emit("texturas-avance", va); }
        })
    }).await
}

#[tauri::command(async)]
pub fn emu_texturas_quitar(app: AppHandle, serie: String) -> R<()> {
    if jugando("psp") { return Err("Cierra el juego de PSP antes de cambiar sus texturas".into()) }
    crate::play_texturas::quitar(&datos(&app, "psp")?, &serie)
}

/// Muestra u oculta el panel. Al ocultarlo, el juego sigue solo.
#[tauri::command]
pub async fn emu_panel(app: AppHandle, mostrar: bool) -> R<()> {
    if mostrar { return panel(&app, None) }
    if let Some(w) = app.get_webview_window("emu") { let _ = w.hide(); }
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        extern "system" { fn AllowSetForegroundWindow(pid: u32) -> i32; }
        // Sin este permiso, Windows deja el juego detrás de REX.
        if let Some(a) = abierto().as_ref() { unsafe { AllowSetForegroundWindow(a.pid); } }
    }
    if abierto().as_ref().is_some_and(|a| a.voz.is_some()) { aparte(|| pedir("pausa", &json!({ "si": false }))).await?; }
    Ok(())
}
/// ¿Hay un juego de consola abierto? Entonces la tecla de trucos abre este panel y no el de memoria.
pub(crate) fn hay_juego() -> bool { abierto().is_some() }
pub(crate) fn jugando(consola: &str) -> bool { abierto().as_ref().is_some_and(|a| a.consola == consola) }
/// `donde`: la ventana del juego {x, y, w, h}, en puntos de la pantalla. El panel va encima, a la derecha.
pub(crate) fn panel(app: &AppHandle, donde: Option<&Value>) -> R<()> {
    let w = match app.get_webview_window("emu") {
        Some(w) => w,
        None => tauri::WebviewWindowBuilder::new(app, "emu", tauri::WebviewUrl::App("emu-panel.html".into())).title("REX · Panel del juego")
            .inner_size(470.0, 700.0).decorations(false).transparent(true).always_on_top(true).skip_taskbar(true).resizable(false).visible(false)
            .additional_browser_args(crate::memoria::ARGS_NAVEGADOR).build().map_err(|e| e.to_string())?,
    };
    if let Some(d) = donde {
        let n = |k: &str| d[k].as_f64().unwrap_or(0.0);
        let e = w.scale_factor().unwrap_or(1.0);
        let alto = (n("h") - 24.0 * e).clamp(420.0 * e, 860.0 * e);
        let _ = w.set_size(tauri::PhysicalSize::new((470.0 * e) as u32, alto as u32));
        let _ = w.set_position(tauri::PhysicalPosition::new((n("x") + n("w") - 482.0 * e) as i32, (n("y") + (n("h") - alto) / 2.0) as i32));
    }
    let _ = w.show();
    let _ = w.set_focus();
    let _ = app.emit("emu", json!({ "evento": "panel" }));
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn ajustes_de_ps3_solo_lo_suyo() {
        let t = yaml_rpcs3(&[("Video", "Resolution Scale", "150"), ("Video", "Frame limit", "Auto"), ("Core", "Preferred SPU Threads", "2")]);
        assert_eq!(t, format!("{DE_REX}Video:\n  Resolution Scale: 150\n  Frame limit: Auto\nCore:\n  Preferred SPU Threads: 2\n"));
    }
    #[test]
    fn prepara_pcsx2_y_rpcs3_con_copia() {
        let d = std::env::temp_dir().join(format!("rex_emu_ajustes_{}", std::process::id()));
        std::fs::create_dir_all(d.join("inis")).unwrap();
        std::fs::write(d.join("portable.ini"), "").unwrap();
        std::fs::write(d.join("inis/PCSX2.ini"), "[UI]\nSettingsVersion = 1\n[EmuCore]\nEnablePINE = false\n").unwrap();
        let j: Pedido = serde_json::from_value(json!({ "consola": "ps2", "ruta": "x", "id": "x", "titulo": "x", "ajustes": { "upscale_multiplier": "3", "raro": "1" } })).unwrap();
        preparar(None, &d.join("pcsx2-qt.exe"), &j).unwrap();
        let t = std::fs::read_to_string(d.join("inis/PCSX2.ini")).unwrap();
        assert!(t.contains("EnablePINE = true") && t.contains("PINESlot = 28011") && t.contains("upscale_multiplier = 3") && t.contains("SettingsVersion = 1") && !t.contains("raro"));
        assert!(std::fs::read_to_string(d.join("inis/PCSX2.ini.rexbak")).unwrap().contains("EnablePINE = false"));
        let _ = std::fs::remove_dir_all(&d);
    }
    #[test]
    fn archivos_del_emulador_sin_salirse() {
        let zip = |n: &[&str]| {
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
            for n in n { w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); w.write_all(b"x").unwrap(); }
            w.finish().unwrap().into_inner()
        };
        let (d, m) = (std::env::temp_dir().join(format!("rex_emus_{}", std::process::id())), motor("psp").unwrap());
        assert!(sistema_del_zip(&zip(&["PPSSPP/compat.ini", "../x"]), m, &d).is_err() && !d.join(m.seña).exists());
        sistema_del_zip(&zip(&["PPSSPP/compat.ini", "PPSSPP/a/b.txt"]), m, &d).unwrap();
        assert!(d.join(m.seña).is_file() && d.join("bios/PPSSPP/a/b.txt").is_file());
        let _ = std::fs::remove_dir_all(&d);
    }
}
