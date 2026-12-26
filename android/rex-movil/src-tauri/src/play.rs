//! PlayStation en el teléfono: la carpeta de juegos de la persona, abrirlos en PPSSPP, ARMSX2 o
//! ARMSX3 (apps aparte y libres) y ponerles la calidad elegida (PSP y PS2). PS1 va por ps1*.rs.
//! La parte de Android está en kotlin/RexPlay.kt. REX no trae ni descarga juegos ni BIOS.
//! Firmado: CAZU
use crate::play_disco::{self as disco, Disco};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Seek};

/* ---------------- ajustes de cada consola ---------------- */

/// Una sola tabla: la página la dibuja y REX escribe estos valores.
struct Ajuste {
    consola: &'static str,
    /// Nombre de la clave en el .ini.
    id: &'static str,
    seccion: &'static str,
    nombre: &'static str,
    explica: &'static str,
    /// Cuánto ayuda al rendimiento: "mucho", "algo", "poco" o "imagen" (solo se ve mejor).
    ayuda: &'static str,
    valores: &'static [(&'static str, &'static str)],
    ahorro: &'static str,
    equilibrado: &'static str,
    bonito: &'static str,
}

macro_rules! aj {
    ($c:expr, $s:expr, $id:expr, $n:expr, $e:expr, $a:expr, $v:expr, $x:expr, $y:expr, $z:expr) => {
        Ajuste { consola: $c, seccion: $s, id: $id, nombre: $n, explica: $e, ayuda: $a, valores: $v, ahorro: $x, equilibrado: $y, bonito: $z }
    };
}

const PSP_NO: &[(&str, &str)] = &[("False", "No"), ("True", "Sí")];
const PS2_NO: &[(&str, &str)] = &[("false", "No"), ("true", "Sí")];

const AJUSTES: &[Ajuste] = &[
    aj!("psp", "Graphics", "InternalResolution", "Resolución", "Con cuánto detalle se dibuja el juego. Menos detalle = va más rápido.", "mucho",
        &[("1", "Original"), ("2", "×2"), ("3", "×3"), ("0", "La de la pantalla")], "1", "2", "3"),
    aj!("psp", "Graphics", "FrameSkip", "Saltar cuadros", "Dibuja menos imágenes para que el juego no vaya lento. Se ve menos suave.", "mucho",
        &[("0", "Ninguno"), ("1", "1"), ("2", "2"), ("3", "3")], "1", "0", "0"),
    aj!("psp", "Graphics", "AutoFrameSkip", "Saltar solo cuando haga falta", "Salta cuadros únicamente si el celular no alcanza.", "algo", PSP_NO, "True", "False", "False"),
    aj!("psp", "Graphics", "SkipBufferEffects", "Quitar efectos pesados", "Acelera mucho, pero en algunos juegos la pantalla sale negra o rara. Si te pasa, ponlo en «No».", "mucho", PSP_NO, "True", "False", "False"),
    aj!("psp", "Graphics", "RenderDuplicateFrames", "Repetir cuadros", "Suaviza juegos de 30 cuadros, pero cansa más al celular.", "algo", PSP_NO, "False", "False", "False"),
    aj!("psp", "Graphics", "TexScalingLevel", "Agrandar texturas", "Redibuja las texturas más grandes. Gasta bastante.", "mucho",
        &[("1", "No"), ("2", "×2"), ("3", "×3")], "1", "1", "1"),
    aj!("psp", "Graphics", "TextureFiltering", "Suavizado de texturas", "Cómo se ven las texturas de cerca.", "imagen",
        &[("1", "Automático"), ("2", "Cuadritos"), ("3", "Suave"), ("4", "Lo mejor")], "1", "1", "4"),
    aj!("psp", "CPU", "CPUSpeed", "Velocidad de la PSP", "La velocidad que finge tener la consola. «Automático» es lo mejor casi siempre.", "poco",
        &[("0", "Automático"), ("222", "222 MHz"), ("333", "333 MHz")], "0", "0", "0"),
    // Sin cifrar, PPSSPP la abre igual y no le revisa la firma: así REX puede cambiarla.
    aj!("psp", "SystemParam", "EncryptSave", "Partida que se puede cambiar", "«Sí» guarda la partida sin candado, para cambiarla en «💾 Cambiar mi partida». «No» la guarda como una PSP de verdad.", "poco",
        &[("False", "Sí"), ("True", "No")], "False", "False", "False"),

    aj!("ps2", "EmuCore/GS", "upscale_multiplier", "Resolución", "Con cuánto detalle se dibuja el juego. Es lo que más pesa en la gráfica.", "mucho",
        &[("1", "Original"), ("1.5", "×1,5"), ("2", "×2"), ("3", "×3")], "1", "1", "2"),
    aj!("ps2", "EmuCore/Speedhacks", "EECycleRate", "Velocidad del procesador de la PS2", "Bajarla ayuda a celulares flojos. Algunos juegos se ven entrecortados.", "mucho",
        &[("-3", "Mitad"), ("-2", "60 %"), ("-1", "75 %"), ("0", "Normal"), ("1", "130 %")], "-1", "0", "0"),
    aj!("ps2", "EmuCore/Speedhacks", "EECycleSkip", "Saltar trabajo del procesador", "Acelera a la fuerza. Puede causar tirones o sonido raro.", "mucho",
        &[("0", "Nada"), ("1", "Poco"), ("2", "Medio"), ("3", "Mucho")], "1", "0", "0"),
    aj!("ps2", "EmuCore/Speedhacks", "vuThread", "Usar otro núcleo para los gráficos 3D", "Reparte el trabajo entre más núcleos del celular.", "mucho", PS2_NO, "true", "true", "true"),
    aj!("ps2", "EmuCore/GS", "HWDownloadMode", "Lecturas de la gráfica", "«Sin lecturas» acelera, pero algunos efectos o marcadores pueden fallar.", "mucho",
        &[("0", "Exactas"), ("2", "Sin lecturas")], "2", "0", "0"),
    aj!("ps2", "EmuCore/GS", "accurate_blending_unit", "Precisión de los colores", "Transparencias y brillos más fieles. Menos precisión = más rápido.", "algo",
        &[("0", "Mínima"), ("1", "Básica"), ("2", "Media"), ("3", "Alta")], "0", "1", "2"),
    aj!("ps2", "EmuCore/GS", "Renderer", "Motor gráfico", "Con qué dibuja el celular. Si un juego se ve mal, prueba el otro.", "algo",
        &[("-1", "Automático"), ("14", "Vulkan"), ("12", "OpenGL")], "-1", "-1", "-1"),
    aj!("ps2", "EmuCore/GS", "filter", "Suavizado de texturas", "Cómo se ven las texturas de cerca.", "imagen",
        &[("0", "Cuadritos"), ("2", "Como en la PS2"), ("1", "Suave")], "2", "2", "1"),

    // PS3: REX los pone por la burbuja, con «REX PS3». Solo los que ese emulador acepta con el juego abierto.
    aj!("ps3", "Video", "Resolution Scale", "Resolución", "Con cuánto detalle se dibuja el juego. Es lo que más pesa en la gráfica.", "mucho",
        &[("50", "Mitad"), ("75", "75 %"), ("100", "Original"), ("150", "×1,5"), ("200", "×2")], "50", "100", "150"),
    aj!("ps3", "Video", "Output Scaling Mode", "Reescalado inteligente", "Dibuja pequeño y agranda con nitidez, como hacen los juegos nuevos. Así la resolución baja se ve mucho mejor.", "algo",
        &[("Bilinear", "Normal"), ("Snapdragon Game Super Resolution", "SGSR (liviano)"), ("FidelityFX Super Resolution", "FSR (más nítido)")],
        "Snapdragon Game Super Resolution", "Snapdragon Game Super Resolution", "FidelityFX Super Resolution"),
    aj!("ps3", "Video", "ZeroFG Frame Generation", "Multiplicador de FPS", "El emulador inventa imágenes entre las del juego para que se vea más suave. Suma algo de retraso al control y, en un celular flojo, puede ir peor.", "imagen",
        &[("Off", "No"), ("x2", "×2"), ("x3", "×3"), ("x4", "×4")], "Off", "Off", "Off"),
    aj!("ps3", "Video", "Frame limit", "Tope de imágenes por segundo", "Ponerle un tope de 30 evita tirones y calienta menos el celular.", "algo",
        &[("Auto", "Automático"), ("30", "30"), ("60", "60"), ("Off", "Sin tope")], "30", "Auto", "Auto"),
    aj!("ps3", "Core", "Preferred SPU Threads", "Trabajos a la vez", "Cuántos trabajos pesados de la PS3 corren juntos. Con pocos núcleos rápidos, 1 o 2 suele ir mejor.", "algo",
        &[("0", "Automático"), ("1", "1"), ("2", "2"), ("3", "3")], "1", "0", "0"),
    aj!("ps3", "Video", "Anisotropic Filter Override", "Nitidez de texturas lejanas", "Pisos y canchas más nítidos a lo lejos.", "imagen",
        &[("0", "La del juego"), ("4", "×4"), ("16", "×16")], "0", "0", "16"),
];

#[tauri::command]
pub fn play_opciones(consola: String) -> Value {
    Value::Array(AJUSTES.iter().filter(|a| a.consola == consola).map(|a| json!({
        "id": a.id, "nombre": a.nombre, "explica": a.explica, "ayuda": a.ayuda,
        "valores": a.valores.iter().map(|(v, t)| json!({ "v": v, "t": t })).collect::<Vec<_>>(),
        "ahorro": a.ahorro, "equilibrado": a.equilibrado, "bonito": a.bonito,
    })).collect())
}

/// Solo claves y valores de la tabla: nada que venga de la página se escribe tal cual.
pub(crate) fn cambios(consola: &str, elegidos: &BTreeMap<String, String>) -> Vec<(&'static str, &'static str, &'static str)> {
    AJUSTES.iter().filter(|a| a.consola == consola).filter_map(|a| {
        let v = elegidos.get(a.id)?;
        let (v, _) = a.valores.iter().find(|x| x.0 == v)?;
        Some((a.seccion, a.id, *v))
    }).collect()
}

pub(crate) fn seccion(consola: &str, id: &str) -> &'static str { AJUSTES.iter().find(|a| a.consola == consola && a.id == id).map_or("", |a| a.seccion) }

/* ---------------- .ini ---------------- */

fn seccion_de(l: &str) -> Option<&str> {
    l.trim().strip_prefix('[')?.strip_suffix(']')
}

/// Cambia o agrega claves sin tocar lo demás.
fn poner_ini(texto: &str, cambios: &[(&str, &str, &str)]) -> String {
    let fin = if texto.contains("\r\n") { "\r\n" } else { "\n" };
    let mut l: Vec<String> = texto.trim_start_matches('\u{feff}').lines().map(String::from).collect();
    for &(sec, clave, valor) in cambios {
        let nueva = format!("{clave} = {valor}");
        let Some(ini) = l.iter().position(|x| seccion_de(x) == Some(sec)) else {
            l.extend([format!("[{sec}]"), nueva]);
            continue;
        };
        let fin_sec = l[ini + 1..].iter().position(|x| seccion_de(x).is_some()).map_or(l.len(), |p| ini + 1 + p);
        match l[ini + 1..fin_sec].iter().position(|x| x.split_once('=').is_some_and(|(k, _)| k.trim() == clave)) {
            Some(p) => l[ini + 1 + p] = nueva,
            None => l.insert(ini + 1, nueva),
        }
    }
    l.join(fin) + fin
}

/// Las secciones que PPSSPP puede guardar por juego, copiadas de sus ajustes generales: en algunas
/// versiones, lo que falta en el .ini del juego toma el valor de fábrica y no el de la persona.
fn base_psp(general: &str) -> String {
    let mut sirve = false;
    let mut r = String::new();
    for l in general.trim_start_matches('\u{feff}').lines() {
        if let Some(s) = seccion_de(l) {
            sirve = matches!(s, "CPU" | "Graphics" | "Sound" | "Control") || s.starts_with("DisplayLayout") || s.starts_with("PostShader");
        }
        if sirve {
            r.push_str(l);
            r.push('\n');
        }
    }
    r
}

/// Marca de la copia cuando antes no había .ini: «Dejar como estaba» lo borra.
const NO_HABIA: &str = "; REX: antes no habia ajustes para este juego\n";

/* ---------------- trucos sin la burbuja ---------------- */

/// El archivo de trucos del propio emulador, sin los que puso REX antes y con `nuevos`. Lo de la persona no se toca.
fn trucos_archivo(consola: &str, serie: &str, texto: &str, nuevos: &[rex_ps1::memoria::Truco]) -> String {
    use rex_ps1::vivo::Consola;
    const MARCA: &str = "REX: ";
    let mut r = String::new();
    let mut de_rex = false;
    for l in texto.trim_start_matches('\u{feff}').lines() {
        if consola == "ps2" {
            de_rex = l.trim_end().ends_with("// REX");
        } else if l.starts_with("_C") {
            de_rex = l.get(4..).is_some_and(|n| n.starts_with(MARCA));
        } else if l.starts_with("_S") {
            de_rex = false;
        }
        if !de_rex { r += l; r.push('\n') }
    }
    if consola == "psp" && r.trim().is_empty() && !nuevos.is_empty() {
        r = format!("_S {}-{}\n_G REX\n", serie.get(..4).unwrap_or(serie), serie.get(4..).unwrap_or(""));
    }
    let c = if consola == "psp" { Consola::Psp } else { Consola::Ps2 };
    for t in nuevos {
        let Ok(codigos) = rex_ps1::programa::renglones(c, &t.codigo) else { continue };
        if consola == "psp" { r += &format!("_C1 {MARCA}{}\n", t.nombre.replace(['\n', '\r'], " ")) }
        for (a, v) in codigos {
            r += &if consola == "psp" { format!("_L 0x{a:08X} 0x{v:08X}\n") } else { format!("patch=1,EE,{a:08X},extended,{v:08X} // REX\n") };
        }
    }
    r
}

/// Con la burbuja, los trucos los pone REX; sin ella, los que quedaron encendidos los pone el emulador.
fn trucos_al_emulador(consola: &str, serie: &str, ini: &str, burbuja: bool, datos: &std::path::Path) -> Result<bool, String> {
    let nombre = ini.rsplit('/').next().unwrap_or("").trim_end_matches(".ini");
    let (ruta, id) = if consola == "psp" { (format!("{}Cheats/{serie}.ini", ini.strip_suffix(&format!("SYSTEM/{nombre}.ini")).unwrap_or("PSP/")), serie.to_string()) }
        else { (format!("cheats/{nombre}.pnach"), nombre.to_string()) };
    // La burbuja guarda la CRC como la dice ARMSX2 (en minúsculas).
    let todos = std::fs::read_dir(datos).into_iter().flatten().flatten()
        .find(|f| f.file_name().to_string_lossy().eq_ignore_ascii_case(&format!("{consola}_{id}.json")))
        .and_then(|f| std::fs::read(f.path()).ok()).and_then(|b| serde_json::from_slice::<Vec<rex_ps1::memoria::Truco>>(&b).ok()).unwrap_or_default();
    let activos: Vec<_> = todos.into_iter().filter(|t| t.activo && !burbuja).collect();
    let antes = leer_carpeta(consola, &ruta)?;
    let nuevo = trucos_archivo(consola, serie, antes.as_deref().unwrap_or(""), &activos);
    if nuevo != antes.clone().unwrap_or_default() {
        if let Some(t) = &antes { if leer_carpeta(consola, &format!("{ruta}.bak"))?.is_none() { escribir_carpeta(consola, &format!("{ruta}.bak"), t)?; } }
        escribir_carpeta(consola, &ruta, &nuevo)?;
    }
    Ok(!activos.is_empty())
}

/* ---------------- carpeta de juegos ---------------- */

#[derive(Deserialize, Clone, Debug)]
pub struct Archivo {
    nombre: String,
    uri: String,
    bytes: u64,
    /// Carpeta donde está (para juntar un .cue con sus .bin).
    #[serde(default)]
    carpeta: String,
}

impl Archivo {
    pub(crate) fn nuevo(nombre: String, uri: String, bytes: u64, carpeta: String) -> Self {
        Archivo { nombre, uri, bytes, carpeta }
    }
}

impl Juego {
    /// Las rutas de sus archivos propios.
    pub(crate) fn rutas(&self) -> Vec<std::path::PathBuf> {
        self.archivos.iter().filter_map(|a| ruta_de(a["uri"].as_str()?)).collect()
    }
    pub(crate) fn tiene(&self, uri: &str) -> bool {
        self.uri == uri || self.archivos.iter().any(|a| a["uri"] == uri)
    }
}

/// «file://» de un archivo propio. Solo se escapan los signos que romperían la dirección.
pub(crate) fn uri_de(p: &std::path::Path) -> String {
    format!("file://{}", p.to_string_lossy().replace('%', "%25").replace('#', "%23").replace('?', "%3F"))
}

pub(crate) fn ruta_de(uri: &str) -> Option<std::path::PathBuf> {
    Some(uri.strip_prefix("file://")?.replace("%3F", "?").replace("%23", "#").replace("%25", "%").into())
}

/// Los juegos que hay en esos archivos (para lo que se acaba de abrir).
pub(crate) fn juegos_de(todos: &[Archivo]) -> Vec<Juego> {
    let cue = |a: &Archivo| {
        let mut t = Vec::new();
        abrir_uri(&a.uri).ok()?.take(64 << 10).read_to_end(&mut t).ok()?;
        Some(String::from_utf8_lossy(&t).into_owned())
    };
    armar(todos, cue, |a, ext| ver_disco(abrir_uri(&a.uri).ok()?, ext))
}

#[derive(Serialize, Debug)]
pub struct Juego {
    nombre: String,
    uri: String,
    bytes: u64,
    consola: String,
    serie: String,
    titulo: String,
    archivos: Vec<Value>,
}

fn partes(n: &str) -> (&str, String) {
    n.rsplit_once('.').map_or((n, String::new()), |(a, e)| (a, e.to_ascii_lowercase()))
}

/// Nombres de los .bin que dice un .cue.
fn pistas(cue: &str) -> Vec<String> {
    cue.lines().filter_map(|l| {
        let r = l.trim().strip_prefix("FILE ")?.trim();
        let n = match r.strip_prefix('"') {
            Some(r) => r.split('"').next()?,
            None => r.rsplit_once(' ')?.0,
        };
        Some(n.rsplit(['/', '\\']).next()?.to_string())
    }).collect()
}

/// De los archivos de la carpeta a la lista de juegos. `leer_cue` y `mirar` leen el contenido.
/// El archivo y, si es un .rar partido, las demás partes de su carpeta, en orden desde la primera.
fn juntar<'a>(todos: &'a [Archivo], a: &'a Archivo) -> Vec<&'a Archivo> {
    let Some((base, _)) = crate::rar::parte(&a.nombre) else { return vec![a] };
    let mut l: Vec<(u32, &Archivo)> = todos.iter().filter(|x| x.carpeta == a.carpeta)
        .filter_map(|x| crate::rar::parte(&x.nombre).filter(|p| p.0 == base).map(|p| (p.1, x))).collect();
    l.sort_by_key(|x| x.0);
    let l: Vec<&Archivo> = l.into_iter().enumerate().take_while(|(i, x)| *i as u32 == x.0).map(|(_, x)| x.1).collect();
    if l.is_empty() { vec![a] } else { l }
}

/// Lo mismo, buscando en la carpeta de juegos el que cumpla `cual(uri, nombre)`. Vacío = no está ahí.
pub(crate) fn juntos(cual: impl Fn(&str, &str) -> bool) -> Vec<String> {
    let todos: Vec<Archivo> = orden(json!({ "que": "archivos" })).ok().and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default();
    todos.iter().find(|a| cual(&a.uri, &a.nombre)).map(|a| juntar(&todos, a).iter().map(|x| x.uri.clone()).collect()).unwrap_or_default()
}

fn armar(todos: &[Archivo], mut leer_cue: impl FnMut(&Archivo) -> Option<String>, mut mirar: impl FnMut(&Archivo, &str) -> Option<Disco>) -> Vec<Juego> {
    let mut de_un_cue: Vec<String> = Vec::new();
    let mut grupos: Vec<(&Archivo, Vec<&Archivo>)> = Vec::new();
    for c in todos.iter().filter(|a| partes(&a.nombre).1 == "cue") {
        let nombres = leer_cue(c).map(|t| pistas(&t)).unwrap_or_default();
        let mut suyos: Vec<&Archivo> = nombres.iter()
            .filter_map(|n| todos.iter().find(|a| a.carpeta == c.carpeta && a.nombre.eq_ignore_ascii_case(n)))
            .collect();
        de_un_cue.extend(suyos.iter().map(|a| a.uri.clone()));
        suyos.insert(0, c);
        grupos.push((c, suyos));
    }
    for a in todos {
        let ext = partes(&a.nombre).1;
        if matches!(ext.as_str(), "iso" | "bin" | "img" | "cso" | "isz" | "chd" | "pbp" | "elf") && !de_un_cue.contains(&a.uri) {
            grupos.push((a, vec![a]));
        }
    }
    let mut r: Vec<Juego> = grupos.into_iter().map(|(principal, suyos)| {
        let (base, ext) = partes(&principal.nombre);
        // En un .cue se mira la primera pista; los .chd no se abren por dentro.
        let donde = if ext == "cue" { suyos.get(1).copied() } else { Some(principal) };
        let d = donde.filter(|_| ext.as_str() != "chd").and_then(|a| mirar(a, &partes(&a.nombre).1)).unwrap_or_default();
        Juego {
            nombre: principal.nombre.clone(),
            uri: principal.uri.clone(),
            bytes: suyos.iter().map(|a| a.bytes).sum(),
            consola: d.consola.into(),
            serie: d.serie,
            titulo: if d.titulo.is_empty() { base.replace('_', " ") } else { d.titulo },
            archivos: suyos.iter().map(|a| json!({ "nombre": a.nombre, "uri": a.uri })).collect(),
        }
    }).collect();
    r.sort_by_key(|j| j.titulo.to_lowercase());
    r
}

fn ver_disco<R: Read + Seek>(mut r: R, ext: &str) -> Option<Disco> {
    match ext {
        "pbp" => disco::pbp(&mut r).ok(),
        "cso" => disco::identificar(&mut disco::Cso::abrir(r).ok()?).ok(),
        _ => disco::identificar(&mut r).ok(),
    }
}

/* ---------------- emuladores ---------------- */

/// (paquete, actividad que acepta el juego), en orden de preferencia.
fn emuladores(consola: &str) -> &'static [(&'static str, &'static str)] {
    const PPSSPP: &str = "org.ppsspp.ppsspp.PpssppActivity";
    match consola {
        "psp" => &[("org.ppsspp.ppssppgold", PPSSPP), ("org.ppsspp.ppsspp", PPSSPP)],
        "ps2" => &[("com.armsx2", "com.armsx2.Main"), ("come.nanodata.armsx2", "com.armsx2.Main")],
        // «REX PS3» es ARMSX3 con la entrada de trucos abierta (android/ps3). Usan el nombre de actividad de ARMSX2.
        "ps3" => &[("com.cazu.rex.ps3", "com.armsx2.Main"), ("com.armsx3", "com.armsx2.Main"), ("com.armsx3.play", "com.armsx2.Main")],
        _ => &[],
    }
}

/* ---------------- comandos ---------------- */

pub(crate) async fn aparte<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

/// Una orden a kotlin/RexPlay.kt; responde JSON ({"error": …} si falló).
pub(crate) fn orden(o: Value) -> Result<Value, String> {
    let v: Value = serde_json::from_str(&puente::orden(&o.to_string())?).map_err(|e| e.to_string())?;
    match v["error"].as_str() {
        Some(e) if v["crudo"] == true => Err(crate::capa::en_claro(e)),
        Some(e) => Err(e.to_string()),
        None => Ok(v["r"].clone()),
    }
}

pub(crate) fn abrir_uri(uri: &str) -> Result<std::fs::File, String> {
    if let Some(p) = ruta_de(uri) {
        return std::fs::File::open(p).map_err(|e| e.to_string());
    }
    fd(json!({ "que": "fd", "uri": uri }))
}

pub(crate) fn fd(o: Value) -> Result<std::fs::File, String> {
    puente::archivo(orden(o)?.as_i64().ok_or("No pude abrir el archivo")? as i32)
}

#[tauri::command]
pub async fn play_elegir_carpeta(para: String) -> Result<(), String> {
    if !["juegos", "psp", "ps2", "archivo"].contains(&para.as_str()) {
        return Err("Carpeta no válida".into());
    }
    aparte(move || orden(json!({ "que": "elegir", "para": para })).map(|_| ())).await
}

/// {juegos, psp, ps2: nombre de la carpeta o "", eligiendo}
#[tauri::command]
pub async fn play_estado() -> Result<Value, String> {
    aparte(|| orden(json!({ "que": "estado" }))).await
}

#[derive(Serialize, Deserialize, Clone)]
struct Visto {
    consola: String,
    serie: String,
    titulo: String,
}

/// La lista de la última vez: sale al momento mientras `play_lista` la revisa.
#[tauri::command]
pub fn play_guardada(app: tauri::AppHandle) -> Vec<Value> {
    use tauri::Manager;
    app.path().app_data_dir().ok().and_then(|d| std::fs::read(d.join("play_lista.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

#[tauri::command]
pub async fn play_lista(app: tauri::AppHandle) -> Result<Vec<Juego>, String> {
    use tauri::Manager;
    let cache = app.path().app_data_dir().map_err(|e| e.to_string())?.join("play_vistos.json");
    aparte(move || {
        // La carpeta elegida, más lo abierto suelto con «Abrir un juego».
        let sueltos: Vec<Archivo> = crate::play_abrir::sueltos(&app).into_iter().filter_map(|x| serde_json::from_value(x).ok()).collect();
        let carpeta = orden(json!({ "que": "archivos" }));
        let propios = crate::play_abrir::propios();
        let mut todos: Vec<Archivo> = match carpeta {
            Ok(v) => serde_json::from_value(v).map_err(|e| e.to_string())?,
            Err(e) if sueltos.is_empty() && propios.is_empty() => return Err(e),
            Err(_) => vec![],
        };
        todos.extend(propios);
        todos.extend(sueltos.into_iter().filter(|s| !todos.iter().any(|t| t.nombre == s.nombre && t.bytes == s.bytes)).collect::<Vec<_>>());
        let antes: HashMap<String, Visto> = std::fs::read(&cache).ok().and_then(|d| serde_json::from_slice(&d).ok()).unwrap_or_default();
        let mut ahora = HashMap::new();
        let cue = |a: &Archivo| {
            let mut t = Vec::new();
            abrir_uri(&a.uri).ok()?.take(64 << 10).read_to_end(&mut t).ok()?;
            Some(String::from_utf8_lossy(&t).into_owned())
        };
        let mut r = armar(&todos, cue, |a, ext| {
            let k = format!("{}|{}", a.uri, a.bytes);
            let v = match antes.get(&k) {
                Some(v) => v.clone(),
                None => {
                    let d = ver_disco(abrir_uri(&a.uri).ok()?, ext)?;
                    Visto { consola: d.consola.into(), serie: d.serie, titulo: d.titulo }
                }
            };
            ahora.insert(k, v.clone());
            let consola = ["ps1", "ps2", "ps3", "psp"].into_iter().find(|c| *c == v.consola)?;
            Some(Disco { consola, serie: v.serie, titulo: v.titulo })
        });
        // Comprimidos con un juego de PlayStation dentro (solo se mira su índice). De un .rar partido sale solo la primera parte.
        for a in todos.iter().filter(|a| matches!(partes(&a.nombre).1.as_str(), "zip" | "7z") || crate::rar::parte(&a.nombre).is_some_and(|p| p.1 == 0)) {
            let otras = juntar(&todos, a).split_off(1);
            let k = format!("{}|{}", a.uri, a.bytes) + &if otras.is_empty() { String::new() } else { format!("|{}", otras.len()) };
            let v = antes.get(&k).cloned().or_else(|| {
                let es = crate::play_abrir::es_play_partido(abrir_uri(&a.uri).ok()?, otras.iter().map(|o| abrir_uri(&o.uri).ok()).collect::<Option<_>>()?);
                Some(Visto { consola: if es { "zip".into() } else { String::new() }, serie: String::new(), titulo: String::new() })
            });
            let Some(v) = v else { continue };
            if v.consola == "zip" {
                r.push(Juego { nombre: a.nombre.clone(), uri: a.uri.clone(), bytes: a.bytes, consola: "zip".into(), serie: String::new(),
                    titulo: format!("📦 {}", partes(&crate::rar::sin_parte(&a.nombre)).0.replace('_', " ")), archivos: vec![] });
            }
            ahora.insert(k, v);
        }
        if let Some(d) = cache.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&cache, serde_json::to_vec(&ahora).unwrap_or_default());
        let _ = std::fs::write(cache.with_file_name("play_lista.json"), serde_json::to_vec(&r).unwrap_or_default());
        Ok(r)
    })
    .await
}

/// true = se abrió; false = no está instalado el emulador.
#[tauri::command]
pub async fn play_abrir(uri: String, consola: String) -> Result<bool, String> {
    aparte(move || {
        let lista: Vec<Value> = emuladores(&consola).iter().map(|(p, a)| json!([p, a])).collect();
        if lista.is_empty() || !(uri.starts_with("content://") || uri.starts_with("file://")) {
            return Err("No sé abrir ese juego".into());
        }
        Ok(orden(json!({ "que": "abrir", "uri": uri, "apps": lista }))?.as_bool().unwrap_or(false))
    })
    .await
}

/// Ruta del .ini del juego dentro de la carpeta elegida, y (PSP) la de los ajustes generales.
fn ruta_ini(consola: &str, serie: &str, uri: &str) -> Result<(String, Option<String>), String> {
    if !disco::serie_valida(serie) {
        return Err("REX no pudo leer la serie de este juego (pasa con .chd y .pbp): cambia los ajustes dentro del emulador.".into());
    }
    let hay = |ruta: &str| orden(json!({ "que": "hay", "para": consola, "ruta": ruta })).map(|v| v.as_bool().unwrap_or(false));
    if consola == "psp" {
        let sistema = if hay("PSP")? { "PSP/SYSTEM" } else if hay("SYSTEM")? { "SYSTEM" } else {
            return Err("Esa no parece la carpeta de PPSSPP: dentro debe estar la carpeta PSP. Elígela otra vez.".into());
        };
        return Ok((format!("{sistema}/{serie}_ppsspp.ini"), Some(format!("{sistema}/ppsspp.ini"))));
    }
    if !(hay("gamesettings")? || hay("memcards")? || hay("bios")? || hay("inis")?) {
        return Err("Esa no parece la carpeta de ARMSX2 (no veo memcards ni bios). Elígela otra vez.".into());
    }
    let f = abrir_uri(uri)?;
    let crc = if uri.to_ascii_lowercase().ends_with(".cso") { disco::crc_ps2(&mut disco::Cso::abrir(f)?)? } else { disco::crc_ps2(&mut { f })? };
    Ok((format!("gamesettings/{serie}_{crc:08X}.ini"), None))
}

fn leer_carpeta(consola: &str, ruta: &str) -> Result<Option<String>, String> {
    Ok(orden(json!({ "que": "leer", "para": consola, "ruta": ruta }))?.as_str().map(String::from))
}

fn escribir_carpeta(consola: &str, ruta: &str, texto: &str) -> Result<(), String> {
    orden(json!({ "que": "escribir", "para": consola, "ruta": ruta, "texto": texto })).map(|_| ())
}

/// Escribe los ajustes del juego (PSP y PS2). Antes del primer cambio guarda una copia.
/// `uri` es el archivo del disco (en PS2 se necesita para el nombre del .ini).
#[tauri::command]
pub async fn play_aplicar(app: tauri::AppHandle, consola: String, serie: String, uri: String, ajustes: BTreeMap<String, String>, trucos: bool) -> Result<(), String> {
    use tauri::Manager;
    let datos = app.path().app_data_dir().map_err(|e| e.to_string())?.join("vivo");
    aparte(move || {
        let c = cambios(&consola, &ajustes);
        if c.is_empty() {
            return Err("No hay ajustes para poner".into());
        }
        let (ruta, general) = ruta_ini(&consola, &serie, &uri)?;
        let general2 = general.clone();
        let actual = leer_carpeta(&consola, &ruta)?;
        let copia = format!("{ruta}.bak");
        if leer_carpeta(&consola, &copia)?.is_none() {
            escribir_carpeta(&consola, &copia, actual.as_deref().unwrap_or(NO_HABIA))?;
        }
        let base = match (actual, general) {
            (Some(t), _) => t,
            (None, Some(g)) => base_psp(&leer_carpeta(&consola, &g)?.unwrap_or_default()),
            (None, None) => String::new(),
        };
        let mut texto = poner_ini(&base, &c);
        if trucos_al_emulador(&consola, &serie, &ruta, trucos, &datos)? {
            texto = poner_ini(&texto, &[if consola == "psp" { ("General", "EnableCheats", "True") } else { ("EmuCore", "EnableCheats", "true") }]);
        }
        escribir_carpeta(&consola, &ruta, &texto)?;
        // PPSSPP enciende su depurador al abrir: por ahí entran los trucos en vivo.
        // Y la pantalla siempre acostada (5 = horizontal automático; es un ajuste general de PPSSPP).
        if let (true, Some(g)) = (consola == "psp", general2) {
            if let Some(t) = leer_carpeta(&consola, &g)? {
                let mut n = poner_ini(&t, &[("General", "ScreenRotation", "5")]);
                if trucos { n = poner_ini(&n, &[("General", "RemoteDebuggerOnStartup", "True"), ("General", "RemoteISOPort", &rex_ps1::puertas::PUERTO_PSP.to_string())]); }
                if n != t {
                    if leer_carpeta(&consola, &format!("{g}.bak"))?.is_none() { escribir_carpeta(&consola, &format!("{g}.bak"), &t)?; }
                    escribir_carpeta(&consola, &g, &n)?;
                }
            }
        }
        Ok(())
    })
    .await
}

/// «Dejar como estaba»; false = REX no había cambiado nada.
#[tauri::command]
pub async fn play_deshacer(consola: String, serie: String, uri: String) -> Result<bool, String> {
    aparte(move || {
        let (ruta, _) = ruta_ini(&consola, &serie, &uri)?;
        let copia = format!("{ruta}.bak");
        let Some(antes) = leer_carpeta(&consola, &copia)? else { return Ok(false) };
        if antes == NO_HABIA {
            orden(json!({ "que": "borrar", "para": consola, "ruta": ruta }))?;
        } else {
            escribir_carpeta(&consola, &ruta, &antes)?;
        }
        orden(json!({ "que": "borrar", "para": consola, "ruta": copia }))?;
        Ok(true)
    })
    .await
}

/// {bateria_ahorro, libre_mb, caliente}
#[tauri::command]
pub async fn play_telefono() -> Result<Value, String> {
    aparte(|| orden(json!({ "que": "telefono" }))).await
}

/// Cierra las otras apps: {manual, antes_mb, despues_mb}.
#[tauri::command]
pub async fn play_liberar() -> Result<Value, String> {
    aparte(|| orden(json!({ "que": "liberar" }))).await
}

fn con_apps(que: &str, consola: &str) -> Result<bool, String> {
    let lista: Vec<Value> = emuladores(consola).iter().map(|(p, a)| json!([p, a])).collect();
    Ok(orden(json!({ "que": que, "apps": lista }))?.as_bool().unwrap_or(false))
}

#[tauri::command]
pub async fn play_instalado(consola: String) -> Result<bool, String> {
    aparte(move || con_apps("instalado", &consola)).await
}

/// Abre el emulador sin juego (la primera vez crea ahí su carpeta).
#[tauri::command]
pub async fn play_lanzar(consola: String) -> Result<bool, String> {
    aparte(move || con_apps("lanzar", &consola)).await
}

/// «Modo liviano»: cierra la ventana de REX para soltar memoria mientras se juega.
#[tauri::command]
pub async fn play_cerrar_rex() -> Result<(), String> {
    aparte(|| orden(json!({ "que": "cerrar" })).map(|_| ())).await
}

/// Como el modo liviano, para los juegos que van dentro de REX: se cierra solo la página, no el juego.
/// Android la vuelve a abrir al salir del juego.
#[tauri::command]
pub async fn play_apartar() -> Result<bool, String> {
    aparte(|| Ok(orden(json!({ "que": "apartar" }))?.as_bool().unwrap_or(false))).await
}

#[cfg(not(target_os = "android"))]
mod puente {
    const NO: &str = "Solo en Android";
    pub fn orden(_: &str) -> Result<String, String> { Err(NO.into()) }
    pub fn archivo(_: i32) -> Result<std::fs::File, String> { Err(NO.into()) }
}

#[cfg(target_os = "android")]
mod puente {
    use jni::objects::{JClass, JString, JValue};
    use std::os::fd::FromRawFd;

    /// El descriptor viene suelto (detachFd): el File lo cierra al terminar.
    pub fn archivo(fd: i32) -> Result<std::fs::File, String> {
        if fd < 0 {
            return Err("No pude abrir el archivo".into());
        }
        Ok(unsafe { std::fs::File::from_raw_fd(fd) })
    }

    pub fn orden(texto: &str) -> Result<String, String> {
        crate::capa::android::con_env(|env, ctx| {
            // La clase de la app se pide a su cargador (como en apk.rs).
            let cl = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
            let n = env.new_string("com.cazu.rex.movil.RexPlay")?;
            let c: JClass = env.call_method(&cl, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&n)])?.l()?.into();
            let a = env.new_string(texto)?;
            let o = env.call_static_method(&c, "orden", "(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;", &[JValue::Object(ctx), JValue::Object(&a)])?.l()?;
            let s = JString::from(o);
            let t = env.get_string(&s)?;
            Ok(t.into())
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn junta_las_partes_de_un_rar() {
        let a = |n: &str, c: &str| Archivo::nuevo(n.into(), format!("{c}/{n}"), 1, c.into());
        let t = [a("F.r01", "x"), a("F.rar", "x"), a("F.r00", "x"), a("F.r05", "x"), a("F.r00", "y"), a("G.part2.rar", "x"), a("G.part1.rar", "x")];
        let n = |i: usize| juntar(&t, &t[i]).iter().map(|x| x.nombre.as_str()).collect::<Vec<_>>();
        assert_eq!(n(1), ["F.rar", "F.r00", "F.r01"]);
        assert_eq!(n(5), ["G.part1.rar", "G.part2.rar"]);
        assert_eq!(n(4), ["F.r00"]);
    }

    #[test]
    fn tabla_coherente() {
        for a in AJUSTES {
            for v in [a.ahorro, a.equilibrado, a.bonito] {
                assert!(a.valores.iter().any(|x| x.0 == v), "{} {v}", a.id);
            }
            assert!(["mucho", "algo", "poco", "imagen"].contains(&a.ayuda));
        }
        assert_eq!(play_opciones("psp".into()).as_array().unwrap().len(), 9);
        assert_eq!(play_opciones("ps3".into()).as_array().unwrap().len(), 6);
        let e = BTreeMap::from([("FrameSkip".to_string(), "2".to_string()), ("CPUSpeed".into(), "0\n[x]".into()), ("otra".into(), "1".into())]);
        assert_eq!(cambios("psp", &e), [("Graphics", "FrameSkip", "2")]);
    }

    #[test]
    fn ini_solo_cambia_lo_suyo() {
        let t = "\u{feff}[CPU]\r\nCPUSpeed = 222\r\n[Graphics]\r\nFrameSkip = 0\r\nOtra = x\r\n";
        let r = poner_ini(t, &[("Graphics", "FrameSkip", "2"), ("Graphics", "Nueva", "1"), ("Audio", "A", "b")]);
        assert_eq!(r, "[CPU]\r\nCPUSpeed = 222\r\n[Graphics]\r\nNueva = 1\r\nFrameSkip = 2\r\nOtra = x\r\n[Audio]\r\nA = b\r\n");
        assert_eq!(base_psp("[General]\nIdioma = es\n[Graphics]\nA = 1\n[Recent]\nF = x\n[CPU]\nB = 2\n"), "[Graphics]\nA = 1\n[CPU]\nB = 2\n");
    }

    #[test]
    fn trucos_sin_burbuja() {
        let t = |n: &str, c: &str| rex_ps1::memoria::Truco { nombre: n.into(), codigo: c.into(), activo: true };
        let a = "_S ULUS-10285\n_G FIFA\n_C0 Mio\n_L 0x20000010 0x00000001\n";
        let b = trucos_archivo("psp", "ULUS10285", a, &[t("Vida", "_L 0x20123456 0x0000270F")]);
        assert_eq!(b, format!("{a}_C1 REX: Vida\n_L 0x20123456 0x0000270F\n"));
        assert_eq!(trucos_archivo("psp", "ULUS10285", &b, &[]), a);
        assert!(trucos_archivo("psp", "ULUS10285", "", &[t("V", "_L 0x20123456 0x1")]).starts_with("_S ULUS-10285\n_G REX\n_C1 REX: V\n"));
        let a = "gametitle=X\npatch=1,EE,20100000,extended,00000001\n";
        let b = trucos_archivo("ps2", "SLUS-21678", a, &[t("Vida", "2032CF10 0000270F")]);
        assert_eq!(b, format!("{a}patch=1,EE,2032CF10,extended,0000270F // REX\n"));
        assert_eq!(trucos_archivo("ps2", "SLUS-21678", &b, &[]), a);
    }

    #[test]
    fn junta_cue_con_sus_bin() {
        let a = |n: &str, c: &str| Archivo { nombre: n.into(), uri: format!("content://{c}/{n}"), bytes: 10, carpeta: c.into() };
        let todos = [a("Juego.cue", "a"), a("Juego (Track 1).bin", "a"), a("juego (Track 2).bin", "a"), a("Juego (Track 1).bin", "b"), a("FIFA_14.chd", "a"), a("foto.jpg", "a")];
        let r = armar(&todos, |_| Some("FILE \"Juego (Track 1).bin\" BINARY\n TRACK 01\nFILE \"Juego (Track 2).bin\" BINARY\n".into()),
            |x, _| (x.carpeta == "a").then(|| Disco { consola: "ps1", serie: "SLUS-00001".into(), titulo: String::new() }));
        assert_eq!(r.len(), 3);
        let j = r.iter().find(|j| j.nombre == "Juego.cue").unwrap();
        assert_eq!((j.consola.as_str(), j.bytes, j.archivos.len()), ("ps1", 30, 3));
        let chd = r.iter().find(|j| j.nombre == "FIFA_14.chd").unwrap();
        assert_eq!((chd.consola.as_str(), chd.titulo.as_str()), ("", "FIFA 14"));
    }
}
