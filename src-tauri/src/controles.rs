//! Controles a gusto en el PC (v0.49) — CAZU — GPL-3.0-or-later
//! Guarda con qué juega la persona (teclado, teclado y ratón, o mando) y sus teclas, y se las pasa a cada juego:
//! consolas de REX (rex-consola), PCSX2 (sus ajustes del mando 1) y juegos de PC (teclas_pc.rs).
//! Claves: `consola:<c>` = todos los de esa consola; `juego:<id>` = uno solo; `pc:<id>` = un juego de la biblioteca.
//! Una entrada se llama como `KeyboardEvent.code` («KeyW»), «Raton0-2», «RuedaArriba/Abajo» o «Pad0-16».
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

type R<T> = Result<T, String>;

static TURNO: Mutex<()> = Mutex::new(());
/// Las consolas clásicas abiertas releen su archivo: (consola, juego, archivo).
static CLASICAS: Mutex<Vec<(String, String, PathBuf)>> = Mutex::new(Vec::new());

fn dir(app: &AppHandle) -> R<PathBuf> { app.path().app_data_dir().map_err(|e| e.to_string()) }

fn leer_en(d: &Path) -> Map<String, Value> {
    match std::fs::read(d.join("controles.json")) {
        Ok(b) => serde_json::from_slice(&b).unwrap_or_else(|_| {
            // Dañado: se aparta para no pisarlo y se sigue con lo de siempre.
            let _ = std::fs::rename(d.join("controles.json"), d.join("controles.json.bak"));
            Map::new()
        }),
        Err(_) => Map::new(),
    }
}

pub(crate) fn todos(app: &AppHandle) -> Map<String, Value> {
    let _t = TURNO.lock().unwrap_or_else(|e| e.into_inner());
    dir(app).map(|d| leer_en(&d)).unwrap_or_default()
}

fn valida(clave: &str) -> bool {
    clave.len() < 300 && clave.split_once(':').is_some_and(|(t, id)| ["consola", "juego", "pc"].contains(&t) && !id.is_empty())
}

/// Lo que vale para ese juego: lo suyo, o lo de su consola. Null = lo de siempre.
fn efectivo(t: &Map<String, Value>, consola: &str, id: &str) -> Value {
    t.get(&format!("juego:{id}")).or_else(|| t.get(&format!("consola:{consola}"))).cloned().unwrap_or(Value::Null)
}
pub(crate) fn para(app: &AppHandle, consola: &str, id: &str) -> Value { efectivo(&todos(app), consola, id) }

#[tauri::command(async)]
pub fn controles_leer(app: AppHandle, clave: String) -> Value { todos(&app).remove(&clave).unwrap_or(Value::Null) }

#[tauri::command(async)]
pub fn controles_guardar(app: AppHandle, clave: String, perfil: Value) -> R<()> {
    if !valida(&clave) || !(perfil.is_null() || perfil.is_object()) || perfil.to_string().len() > 20_000 { return Err("Esos controles no son válidos".into()) }
    {
        let _t = TURNO.lock().unwrap_or_else(|e| e.into_inner());
        let d = dir(&app)?;
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let mut t = leer_en(&d);
        if perfil.is_null() { t.remove(&clave); } else { t.insert(clave.clone(), perfil); }
        let texto = serde_json::to_vec_pretty(&t).map_err(|e| e.to_string())?;
        crate::traduccion::escribir_seguro(&d.join("controles.json"), texto).map_err(|e| format!("No pude guardar tus controles: {e}"))?;
    }
    if clave.starts_with("pc:") { crate::teclas_pc::recargar(&app); return Ok(()) }
    // Lo que está abierto cambia al momento.
    let t = todos(&app);
    crate::emu_juego::controles(|c, id| efectivo(&t, c, id));
    for (c, id, f) in CLASICAS.lock().unwrap_or_else(|e| e.into_inner()).iter() {
        let _ = crate::traduccion::escribir_seguro(f, efectivo(&t, c, id).to_string());
    }
    Ok(())
}

/// El archivo de controles que se le da a una consola clásica (rex-consola lo relee si cambia).
pub(crate) fn archivo_clasica(app: &AppHandle, consola: &str, id: &str) -> R<PathBuf> {
    let d = dir(app)?.join("consolas").join("controles");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    let f = d.join(format!("{}.json", rex_ps1::partidas::limpio(&format!("{consola}_{id}"))));
    std::fs::write(&f, para(app, consola, id).to_string()).map_err(|e| e.to_string())?;
    let mut l = CLASICAS.lock().unwrap_or_else(|e| e.into_inner());
    l.retain(|x| x.2 != f);
    l.push((consola.into(), id.into(), f.clone()));
    Ok(f)
}

/* ---------------- PCSX2 ---------------- */

/// Acción de REX, nombre en PCSX2 y cómo se llama en un mando corriente.
const PAD: [(&str, &str, &str); 24] = [
    ("arriba", "Up", "DPadUp"), ("abajo", "Down", "DPadDown"), ("izquierda", "Left", "DPadLeft"), ("derecha", "Right", "DPadRight"),
    ("equis", "Cross", "FaceSouth"), ("circulo", "Circle", "FaceEast"), ("cuadrado", "Square", "FaceWest"), ("triangulo", "Triangle", "FaceNorth"),
    ("l1", "L1", "LeftShoulder"), ("r1", "R1", "RightShoulder"), ("l2", "L2", "+LeftTrigger"), ("r2", "R2", "+RightTrigger"),
    ("l3", "L3", "LeftStick"), ("r3", "R3", "RightStick"), ("select", "Select", "Back"), ("start", "Start", "Start"),
    ("li_arriba", "LUp", "-LeftY"), ("li_abajo", "LDown", "+LeftY"), ("li_izquierda", "LLeft", "-LeftX"), ("li_derecha", "LRight", "+LeftX"),
    ("ld_arriba", "RUp", "-RightY"), ("ld_abajo", "RDown", "+RightY"), ("ld_izquierda", "RLeft", "-RightX"), ("ld_derecha", "RRight", "+RightX"),
];
/// Pad0…Pad16, en el orden «standard» de los navegadores.
const BOTONES: [&str; 17] = ["FaceSouth", "FaceEast", "FaceWest", "FaceNorth", "LeftShoulder", "RightShoulder", "+LeftTrigger", "+RightTrigger",
    "Back", "Start", "LeftStick", "RightStick", "DPadUp", "DPadDown", "DPadLeft", "DPadRight", "Guide"];

/// Una entrada, como la escribe PCSX2 (sus nombres salen de Qt: no distingue el Shift izquierdo del derecho).
fn en_pcsx2(e: &str) -> Option<String> {
    let tecla = |t: &str| Some(format!("Keyboard/{t}"));
    if let Some(n) = e.strip_prefix("Pad") { return BOTONES.get(n.parse::<usize>().ok()?).map(|b| format!("SDL-0/{b}")) }
    if let Some(l) = e.strip_prefix("Key").filter(|l| l.len() == 1) { return tecla(l) }
    if let Some(l) = e.strip_prefix("Digit").filter(|l| l.len() == 1) { return tecla(l) }
    if let Some(l) = e.strip_prefix("Numpad") { return if l == "Enter" { tecla("NumpadEnter") } else if l.len() == 1 { tecla(&format!("Numpad{l}")) } else { None } }
    if let Some(l) = e.strip_prefix("Arrow") { return tecla(l) }
    match e {
        "Raton0" => Some("Pointer-0/LeftButton".into()),
        "Raton2" => Some("Pointer-0/RightButton".into()),
        "Raton1" => Some("Pointer-0/MiddleButton".into()),
        "RuedaArriba" => Some("Pointer-0/WheelY+".into()),
        "RuedaAbajo" => Some("Pointer-0/WheelY-".into()),
        "ShiftLeft" | "ShiftRight" => tecla("Shift"),
        "ControlLeft" | "ControlRight" => tecla("Control"),
        "AltLeft" | "AltRight" => tecla("Alt"),
        "Enter" => tecla("Return"),
        "Backquote" => tecla("QuoteLeft"),
        "Quote" => tecla("Apostrophe"),
        "Space" | "Tab" | "Backspace" | "CapsLock" | "Delete" | "Home" | "End" | "PageUp" | "PageDown" | "Comma" | "Period" | "Minus" | "Equal"
        | "Slash" | "Semicolon" | "BracketLeft" | "BracketRight" | "Backslash" => tecla(e),
        _ => None,
    }
}

fn entradas<'a>(m: &'a Value, accion: &str) -> impl Iterator<Item = String> + 'a {
    m[accion].as_array().into_iter().flatten().filter_map(|x| en_pcsx2(x.as_str()?))
}

/// Lo que lleva cada control del mando 1 de PCSX2. `antes` = lo que tenía.
fn ps2(perfil: &Value, accion: &str, sdl: &str, antes: &[String]) -> Vec<String> {
    let del_mando = |x: &&String| !x.starts_with("Keyboard/") && !x.starts_with("Pointer-");
    let mut v: Vec<String> = if perfil["mando"].is_object() { entradas(&perfil["mando"], accion).collect() } else { antes.iter().filter(del_mando).cloned().collect() };
    // Las palancas no se cambian con botones: si el mando no tenía nada puesto, lo normal.
    if v.is_empty() && (perfil["con"] == "mando" && !perfil["mando"].is_object() || accion.starts_with('l') && accion.contains('_')) { v.push(format!("SDL-0/{sdl}")) }
    if perfil["teclas"].is_object() { v.extend(entradas(&perfil["teclas"], accion)) } else { v.extend(antes.iter().filter(|x| !del_mando(x)).cloned()) }
    let r = &perfil["raton"];
    let prefijo = match r["mueve"].as_str() { Some("der") => "ld_", Some("izq") => "li_", Some("cruz") => "", _ => "-" };
    if perfil["con"] == "raton" {
        let vuelta = r["invertir"] == true;
        let eje = match accion.strip_prefix(prefijo) {
            Some("arriba") => Some(if vuelta { "Y+" } else { "Y-" }),
            Some("abajo") => Some(if vuelta { "Y-" } else { "Y+" }),
            Some("izquierda") => Some("X-"),
            Some("derecha") => Some("X+"),
            _ => None,
        };
        if let Some(e) = eje { v.push(format!("Pointer-0/{e}")) }
    }
    let mut unicas = Vec::new();
    for x in v { if !unicas.contains(&x) { unicas.push(x) } }
    unicas
}

/// Las líneas `clave = valor` de una sección (una clave puede repetirse).
fn seccion(texto: &str, cual: &str) -> Vec<(String, String)> {
    let mut dentro = false;
    let mut v = Vec::new();
    for l in texto.trim_start_matches('\u{feff}').lines() {
        let l = l.trim();
        if l.starts_with('[') { dentro = l.trim_matches(['[', ']']) == cual; continue }
        if let Some((a, b)) = l.split_once('=').filter(|_| dentro) { v.push((a.trim().to_string(), b.trim().to_string())) }
    }
    v
}

/// Cambia solo las claves de `nuevas` en esa sección; lo demás queda igual.
fn cambiar_seccion(texto: &str, cual: &str, claves: &[&str], nuevas: &[(String, String)]) -> String {
    let fin = if texto.contains("\r\n") { "\r\n" } else { "\n" };
    let mut dentro = false;
    let mut puestas = false;
    let mut l: Vec<String> = Vec::new();
    let lineas = || nuevas.iter().map(|(a, b)| format!("{a} = {b}"));
    for x in texto.lines() {
        let t = x.trim_start_matches('\u{feff}').trim();
        if t.starts_with('[') {
            dentro = t.trim_matches(['[', ']']) == cual;
            l.push(x.into());
            if dentro && !puestas { l.extend(lineas()); puestas = true; }
            continue;
        }
        if dentro && t.split_once('=').is_some_and(|(a, _)| claves.contains(&a.trim())) { continue }
        l.push(x.into());
    }
    if !puestas { l.push(format!("[{cual}]")); l.extend(lineas()); }
    l.join(fin) + fin
}

/// PCSX2.ini con los controles puestos. `antes` guarda cómo tenía la persona su mando 1, para poder volver.
fn ini_ps2(texto: &str, perfil: &Value, antes: &Path) -> String {
    let claves: Vec<&str> = PAD.iter().map(|p| p.1).collect();
    let hoy = || -> Vec<(String, String)> { seccion(texto, "Pad1").into_iter().filter(|(a, _)| claves.contains(&a.as_str())).collect() };
    let suyo: Option<Vec<(String, String)>> = std::fs::read(antes).ok().and_then(|b| serde_json::from_slice(&b).ok());
    if perfil.is_null() {
        let Some(s) = suyo else { return texto.into() };
        return cambiar_seccion(texto, "Pad1", &claves, &s);
    }
    let base = match suyo {
        Some(s) => s,
        None => {
            let h = hoy();
            // Sin copia de lo suyo no se toca nada.
            if std::fs::write(antes, json!(h).to_string()).is_err() { return texto.into() }
            h
        }
    };
    let nuevas: Vec<(String, String)> = PAD.iter().flat_map(|(accion, clave, sdl)| {
        let a: Vec<String> = base.iter().filter(|x| x.0 == *clave).map(|x| x.1.clone()).collect();
        ps2(perfil, accion, sdl, &a).into_iter().map(|v| (clave.to_string(), v)).collect::<Vec<_>>()
    }).collect();
    let t = cambiar_seccion(texto, "Pad1", &claves, &nuevas);
    // Un mando 1 que no existe o está desconectado no recibe nada.
    let sin_mando = seccion(&t, "Pad1").iter().find(|x| x.0 == "Type").is_none_or(|x| x.1 == "None");
    if sin_mando { cambiar_seccion(&t, "Pad1", &["Type"], &[("Type".into(), "DualShock2".into())]) } else { t }
}
pub(crate) fn para_pcsx2(app: &AppHandle, id: &str, texto: &str) -> String {
    let Ok(d) = dir(app) else { return texto.into() };
    let (p, antes) = (para(app, "ps2", id), d.join("controles_pcsx2_antes.json"));
    ini_ps2(texto, &p, &antes)
}
/// Su mando 1 ya volvió a como lo tenía: la copia sobra.
pub(crate) fn devuelto_pcsx2(app: &AppHandle, id: &str) {
    if let (Ok(d), true) = (dir(app), para(app, "ps2", id).is_null()) { let _ = std::fs::remove_file(d.join("controles_pcsx2_antes.json")); }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn manda_el_juego_y_luego_la_consola() {
        let t: Map<String, Value> = serde_json::from_value(json!({ "consola:psp": { "con": "raton" }, "juego:a": { "con": "mando" } })).unwrap();
        assert_eq!(efectivo(&t, "psp", "a")["con"], "mando");
        assert_eq!(efectivo(&t, "psp", "b")["con"], "raton");
        assert!(efectivo(&t, "ps1", "b").is_null());
        assert!(valida("pc:x") && !valida("otra:x") && !valida("pc:") && !valida("pc"));
    }

    #[test]
    fn pcsx2_ida_y_vuelta() {
        let antes = std::env::temp_dir().join(format!("rex_controles_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&antes);
        let ini = "[UI]\nA = 1\n[Pad1]\nType = DualShock2\nCross = SDL-0/FaceSouth\nCross = Keyboard/K\nLUp = Keyboard/W\nDeadzone = 0\n[Pad2]\nCross = Keyboard/P\n";
        let p = json!({ "con": "raton", "teclas": { "equis": ["Space"], "cuadrado": ["Raton0"], "li_arriba": ["KeyW"], "l1": ["ShiftLeft", "ShiftRight"] }, "raton": { "mueve": "der" } });
        let t = ini_ps2(ini, &p, &antes);
        let pad = seccion(&t, "Pad1");
        let de = |c: &str| pad.iter().filter(|x| x.0 == c).map(|x| x.1.as_str()).collect::<Vec<_>>();
        assert_eq!(de("Cross"), ["SDL-0/FaceSouth", "Keyboard/Space"]);
        assert_eq!(de("Square"), ["Pointer-0/LeftButton"]);
        assert_eq!(de("RUp"), ["SDL-0/-RightY", "Pointer-0/Y-"]);
        assert_eq!(de("L1"), ["Keyboard/Shift"]);
        assert_eq!(de("Deadzone"), ["0"]);
        assert_eq!(seccion(&t, "Pad2"), [("Cross".to_string(), "Keyboard/P".to_string())]);
        // Con otro perfil encima se parte siempre de lo suyo, y al quitarlo vuelve.
        let t = ini_ps2(&t, &json!({ "con": "mando" }), &antes);
        let t = ini_ps2(&t, &Value::Null, &antes);
        let (mut a, mut b) = (seccion(&t, "Pad1"), seccion(ini, "Pad1"));
        a.sort(); b.sort();
        assert_eq!(a, b);
        std::fs::remove_file(antes).unwrap();
        assert_eq!(ini_ps2(ini, &Value::Null, Path::new("/no/existe")), ini);
        assert!(seccion(&ini_ps2("[UI]\n", &p, &std::env::temp_dir().join("rex_c2.json")), "Pad1").contains(&("Type".into(), "DualShock2".into())));
        let _ = std::fs::remove_file(std::env::temp_dir().join("rex_c2.json"));
    }
}
