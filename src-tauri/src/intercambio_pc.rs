//! Pasar juegos y partidas con el celular, lado del PC (v0.39). Las reglas están en intercambio.rs.
//! - El celular se lleva juegos de la biblioteca (nunca otra carpeta) y pone partidas con copia.
//! - Para RECIBIR un juego del celular el PC pregunta primero, y no acepta programas (.exe, .dll…):
//!   el programa que abre el juego se copia de otro juego del mismo motor que ya esté en la biblioteca.
//! Firmado: CAZU

use crate::intercambio as inter;
use crate::{biblioteca, puente_rex};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::oneshot;

/// Mientras un juego llega del celular, su carpeta tiene este archivo (si se corta, se retoma).
const A_MEDIAS: &str = ".rex_recibiendo";

struct Recibo {
    carpeta: PathBuf,
    nombre: String,
    motor: String,
    archivos: usize,
}
static PREGUNTA: Mutex<Option<(u64, oneshot::Sender<bool>)>> = Mutex::new(None);
static RECIBOS: Mutex<Option<HashMap<String, Recibo>>> = Mutex::new(None);

fn t(v: &Value, k: &str) -> Result<String, String> {
    v[k].as_str().map(String::from).ok_or_else(|| format!("Falta «{k}»"))
}

fn juego(app: &AppHandle, v: &Value) -> Result<(biblioteca::Juego, PathBuf), String> {
    let id = t(v, "id")?;
    let g = biblioteca::leer(app)?.into_iter().find(|g| g.id == id).ok_or("Ese juego ya no está en la biblioteca del PC")?;
    let raiz = Path::new(&g.carpeta).canonicalize().map_err(|_| "No encontré la carpeta de ese juego en el PC".to_string())?;
    if raiz.components().count() < 3 {
        return Err("La carpeta de ese juego es una unidad entera: agrégalo otra vez en REX del PC.".into());
    }
    Ok((g, raiz))
}

fn motor_de(raiz: &Path) -> Result<(&'static str, PathBuf, &'static str), String> {
    let (m, w) = inter::motor(raiz).ok_or("Ese juego no es de un motor que corra dentro del celular. Puedes jugarlo con Moonlight.")?;
    Ok((m, if w.is_empty() { raiz.to_path_buf() } else { raiz.join(w) }, w))
}

/// Un archivo dentro de la carpeta (resuelto: un enlace no puede sacar de ella).
fn dentro(raiz: &Path, r: &str) -> Result<PathBuf, String> {
    if !inter::ruta_ok(r) {
        return Err("Ruta no válida".into());
    }
    let p = raiz.join(r).canonicalize().map_err(|_| "Ese archivo no está".to_string())?;
    if p.starts_with(raiz) && p.is_file() {
        Ok(p)
    } else {
        Err("Ruta no válida".into())
    }
}

/// Lo que piden puente.rs y el celular. None = no es de aquí.
pub async fn ejecutar(app: &AppHandle, cmd: &str, v: &Value) -> Option<Result<Value, String>> {
    let (app, v) = (app.clone(), v.clone());
    let (a2, v2) = (app.clone(), v.clone());
    let disco = |f: fn(&AppHandle, &Value) -> Result<Value, String>| async move {
        let (app, v) = (a2, v2);
        tauri::async_runtime::spawn_blocking(move || f(&app, &v)).await.unwrap_or_else(|e| Err(e.to_string()))
    };
    Some(match cmd {
        "inter_info" => disco(info).await,
        "inter_ruta" => disco(ruta).await,
        "inter_partidas" => disco(partidas).await,
        "inter_partida_ruta" => disco(partida_ruta).await,
        "inter_partida_poner" => disco(partida_poner).await,
        "inter_psp_lista" => disco(crate::psp_partidas::lista).await,
        "inter_psp_leer" => disco(crate::psp_partidas::leer).await,
        "inter_psp_poner" => disco(crate::psp_partidas::poner).await,
        "inter_consolas" => disco(crate::consola_partidas::lista_juegos).await,
        "inter_consola_lista" => disco(crate::consola_partidas::lista).await,
        "inter_consola_leer" => disco(crate::consola_partidas::leer).await,
        "inter_consola_poner" => disco(crate::consola_partidas::poner).await,
        "inter_recibir_ruta" => disco(recibir_ruta).await,
        "inter_recibir_fin" => disco(recibir_fin).await,
        "inter_recibir_pedir" => recibir_pedir(app, v).await,
        "inter_pase" => validar_pase(&v).map(|p| {
            let _ = app.emit("puente-pase", p);
            Value::Null
        }),
        _ => return None,
    })
}

/// El avance que cuenta el celular. Viene de otro equipo: solo pasa lo que tiene la forma esperada.
fn validar_pase(v: &Value) -> Result<Value, String> {
    let de = |k: &str, lista: &[&str]| t(v, k).ok().filter(|x| lista.contains(&x.as_str())).ok_or_else(|| format!("«{k}» no válido"));
    let limpio = |k: &str, n: usize| t(v, k).map(|x| x.chars().filter(|c| !c.is_control()).take(n).collect::<String>());
    let num = |k: &str| v[k].as_u64().ok_or_else(|| format!("«{k}» no válido"));
    let (hechos, total, id) = (num("hechos")?, num("total")?, limpio("id", 40)?);
    if hechos > total || id.is_empty() {
        return Err("Avance no válido".into());
    }
    Ok(json!({ "id": id, "sentido": de("sentido", &["al-pc", "al-celular"])?, "fase": de("fase", &["pasando", "listo", "error"])?,
        "nombre": limpio("nombre", 80)?, "hechos": hechos, "total": total }))
}

#[cfg(test)]
mod pruebas_pase {
    use super::*;

    #[test]
    fn solo_pasa_un_avance_bien_formado() {
        let base = json!({ "id": "a1", "sentido": "al-pc", "fase": "pasando", "nombre": "Juego\n\u{7}".to_string() + &"x".repeat(200), "hechos": 5, "total": 10, "otra": 1 });
        let p = validar_pase(&base).unwrap();
        assert_eq!(p["nombre"].as_str().unwrap(), "Juego".to_string() + &"x".repeat(75));
        assert!(p.get("otra").is_none());
        for (k, mal) in [("sentido", json!("arriba")), ("fase", json!("x")), ("hechos", json!(11)), ("total", json!(-1)), ("id", json!("")), ("nombre", json!(3))] {
            let mut v = base.clone();
            v[k] = mal;
            assert!(validar_pase(&v).is_err(), "{k}");
        }
    }
}

/* ---------- PC → celular ---------- */

/// Juegos que el jugador envió con la casilla «Llevar también las texturas mejoradas».
static CON_TEXTURAS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

fn con_texturas(id: &str) -> bool {
    CON_TEXTURAS.lock().is_ok_and(|v| v.iter().any(|x| x == id))
}

fn info(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (g, raiz) = juego(app, v)?;
    let (motor, _, web) = motor_de(&raiz)?;
    if motor == "rpgmaker-mv" && raiz.join("package.nw").is_file() {
        return Err("Ese juego viene empaquetado (package.nw): pásalo al celular como .zip.".into());
    }
    let l = inter::listar_juego_con(&raiz, motor, web, con_texturas(&g.id));
    if l.is_empty() {
        return Err("La carpeta de ese juego está vacía".into());
    }
    Ok(json!({ "nombre": g.nombre, "motor": motor, "bytes": l.iter().map(|a| a.b).sum::<u64>(), "archivos": l }))
}

fn ruta(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (g, raiz) = juego(app, v)?;
    let (motor, _, web) = motor_de(&raiz)?;
    let r = t(v, "r")?;
    if !inter::viaja_con(motor, web, &r, con_texturas(&g.id)) {
        return Err("Ese archivo no se comparte".into());
    }
    Ok(json!(dentro(&raiz, &r)?))
}

/* ---------- partidas ---------- */

fn partidas(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (g, raiz) = juego(app, v)?;
    let (motor, web, _) = motor_de(&raiz)?;
    if inter::carpeta_partidas(motor).is_none() {
        return Err("REX no sabe dónde guarda este juego sus partidas.".into());
    }
    if motor == "tyrano" {
        let c = fs::read_to_string(web.join("data/system/Config.tjs")).unwrap_or_default();
        if !c.lines().any(|l| l.split_whitespace().collect::<String>().trim_start_matches(';').starts_with("configSave=file")) {
            return Err("Este juego guarda sus partidas dentro de su propio navegador en el PC, no en archivos: no se pueden pasar.".into());
        }
    }
    let global = ["save/global.rpgsave", "save/global.rmmzsave"].into_iter().find(|r| web.join(r).is_file());
    Ok(json!({ "nombre": g.nombre, "motor": motor, "abierto": crate::cheats::juego_abierto(&raiz), "partidas": inter::partidas(&web, motor), "global": global, "huella": inter::huella(&raiz, &web, motor) }))
}

fn partida_ruta(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (_, raiz) = juego(app, v)?;
    let (motor, web, _) = motor_de(&raiz)?;
    let r = t(v, "r")?;
    if !inter::es_partida(motor, &r) && !inter::es_global(&r) {
        return Err("Eso no es una partida".into());
    }
    Ok(json!(dentro(&web, &r)?))
}

/// `tmp` lo escribe puente.rs con lo que llegó del celular.
fn partida_poner(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (g, raiz) = juego(app, v)?;
    let (motor, web, _) = motor_de(&raiz)?;
    let r = t(v, "r")?;
    let datos = inter::leer_tope(Path::new(&t(v, "tmp")?), inter::PARTIDA_MAX + 1)?;
    let p = web.join(&r);
    // Con el juego abierto, él pisaría la partida al guardar.
    if crate::cheats::juego_abierto(&raiz) {
        return Err("El juego está abierto en el PC: ciérralo para poner al día sus partidas.".into());
    }
    let antes = inter::ruta_ok(&r).then(|| fs::read(&p).ok()).flatten();
    // `espera` = lo que el celular vio aquí al comparar («-» = nada). Los celulares viejos no la mandan.
    if v["espera"].as_str().is_some_and(|e| e != antes.as_deref().map(inter::firma).as_deref().unwrap_or("-")) {
        return Err(crate::intercambio_consola::CAMBIO.into());
    }
    let h = inter::poner_partida(&web, motor, &r, &datos, v["m"].as_u64().unwrap_or(0))?;
    if !inter::es_global(&r) && antes.as_deref().map(inter::firma).as_deref() != Some(&h) {
        // La copia de antes queda en rex_copias/ y se puede deshacer desde Historial.
        let copia = p.parent().and_then(|d| crate::cheats::rpgmaker::ultima_copia(d, &p.file_name()?.to_string_lossy()));
        let copias = match (antes.is_some(), copia) {
            (true, Some(c)) => vec![crate::historial::Copia { archivo: p.display().to_string(), copia: c.display().to_string() }],
            _ => vec![],
        };
        if !copias.is_empty() {
            crate::historial::anotar(
                app,
                crate::historial::Nueva {
                    tipo: "cheat",
                    carpeta: g.carpeta,
                    resumen: format!("Partida {r} traída del celular"),
                    detalles: vec![],
                    reversa: crate::historial::Reversa::Archivos { copias },
                },
            );
        }
    }
    Ok(json!(h))
}

/* ---------- celular → PC ---------- */

/// Carpeta donde se guardan los juegos que llegan del celular.
fn carpeta_llegada(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().document_dir().map_err(|e| e.to_string())?.join("REX").join("Juegos del celular"))
}

fn nombre_carpeta(n: &str) -> String {
    let s: String = n.chars().map(|c| if c.is_control() || "\\/:*?\"<>|".contains(c) { ' ' } else { c }).take(80).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    let s = s.trim_matches(['.', ' ']);
    if inter::ruta_ok(s) { s.to_string() } else { "Juego del celular".into() }
}

/// Pregunta en el PC y, si dices que sí, prepara la carpeta. Devuelve lo que ya había llegado antes.
async fn recibir_pedir(app: AppHandle, v: Value) -> Result<Value, String> {
    let nombre = nombre_carpeta(&t(&v, "nombre")?);
    let motor = t(&v, "motor")?;
    let (bytes, archivos) = (v["bytes"].as_u64().unwrap_or(0), v["archivos"].as_u64().unwrap_or(0) as usize);
    let turno = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
    let (tx, rx) = oneshot::channel();
    {
        let mut g = PREGUNTA.lock().unwrap();
        if g.as_ref().is_some_and(|(_, t)| !t.is_closed()) {
            return Err("El PC ya está preguntando por otro juego.".into());
        }
        *g = Some((turno, tx));
    }
    let destino = carpeta_llegada(&app)?;
    puente_rex::mostrar_ventana(&app);
    let _ = app.emit("puente-pide-juego", json!({ "turno": turno.to_string(), "nombre": nombre, "bytes": bytes, "carpeta": destino.join(&nombre), "programa": motor == "rpgmaker-2k" }));
    let si = matches!(tokio::time::timeout(Duration::from_secs(90), rx).await, Ok(Ok(true)));
    PREGUNTA.lock().unwrap().take_if(|(t, _)| *t == turno);
    if !si {
        let _ = app.emit("puente-pide-juego-fin", json!({}));
        return Err("El PC no aceptó el juego (o nadie contestó allí). Acércate al PC y prueba otra vez.".into());
    }
    let mut carpeta = destino.join(&nombre);
    // Si ya hay otro juego con ese nombre no se toca: va al lado. Si es este mismo a medias, se retoma.
    let mut n = 2;
    while carpeta.exists() && fs::read_to_string(carpeta.join(A_MEDIAS)).ok().as_deref() != Some(motor.as_str()) {
        carpeta = destino.join(format!("{nombre} {n}"));
        n += 1;
    }
    fs::create_dir_all(&carpeta).map_err(|e| format!("No pude crear la carpeta en el PC: {e}"))?;
    fs::write(carpeta.join(A_MEDIAS), &motor).map_err(|e| e.to_string())?;
    let carpeta = carpeta.canonicalize().map_err(|e| e.to_string())?;
    let c2 = carpeta.clone();
    let tengo = tauri::async_runtime::spawn_blocking(move || inter::listar_juego(&c2, "", "")).await.map_err(|e| e.to_string())?;
    let token = format!("{turno:x}");
    RECIBOS.lock().unwrap().get_or_insert_default().insert(token.clone(), Recibo { carpeta, nombre, motor, archivos });
    Ok(json!({ "token": token, "tengo": tengo }))
}

#[tauri::command]
pub fn puente_juego_responder(turno: String, si: bool) {
    let mut g = PREGUNTA.lock().unwrap();
    if g.as_ref().is_some_and(|(t, _)| t.to_string() == turno) {
        if let Some((_, tx)) = g.take() {
            let _ = tx.send(si);
        }
    }
}

/// Dónde escribe puente.rs un archivo que llega (solo dentro de la carpeta aceptada).
fn recibir_ruta(_: &AppHandle, v: &Value) -> Result<Value, String> {
    let r = t(v, "r")?;
    if !inter::ruta_ok(&r) || inter::es_programa(&r) || r.split('/').any(|p| p.eq_ignore_ascii_case(A_MEDIAS)) {
        return Err(format!("El PC no acepta ese archivo: {r}"));
    }
    let g = RECIBOS.lock().unwrap();
    let c = &g.as_ref().and_then(|m| m.get(v["token"].as_str().unwrap_or(""))).ok_or("Ese envío ya terminó")?.carpeta;
    let p = c.join(&r);
    fs::create_dir_all(p.parent().unwrap_or(c)).map_err(|e| e.to_string())?;
    Ok(json!(p))
}

fn recibir_fin(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let token = t(v, "token")?;
    let (carpeta, nombre, motor, esperados) = {
        let g = RECIBOS.lock().unwrap();
        let r = g.as_ref().and_then(|m| m.get(&token)).ok_or("Ese envío ya terminó")?;
        (r.carpeta.clone(), r.nombre.clone(), r.motor.clone(), r.archivos)
    };
    let llegaron = inter::listar_juego(&carpeta, "", "").len();
    if llegaron < esperados {
        return Err(format!("Faltan archivos por llegar ({llegaron} de {esperados}). Vuelve a enviarlo: sigue donde quedó."));
    }
    // Un .apk se guarda tal cual: lo abre el emulador de Android del PC (apk_pc.rs), no la biblioteca.
    if motor == "apk" {
        let apk = lista(&carpeta).into_iter().find(|(n, _)| [".apk", ".apks", ".xapk"].iter().any(|x| n.ends_with(x))).ok_or("No llegó ningún .apk")?.1;
        let _ = fs::remove_file(carpeta.join(A_MEDIAS));
        RECIBOS.lock().unwrap().get_or_insert_default().remove(&token);
        let r = json!({ "nombre": nombre, "ruta": sin_prefijo(&apk), "aviso": "Listo en el PC." });
        let _ = app.emit("puente-llego-apk", r.clone());
        return Ok(r);
    }
    if inter::motor(&carpeta).is_none() {
        return Err("Lo que llegó no parece un juego completo".into());
    }
    let lib = biblioteca::leer(app)?;
    let prestado = prestar_motor(&carpeta, &motor, &lib)?;
    let aviso = match &prestado {
        Some(n) => format!("Listo en el PC. Usa el programa de «{n}», que es del mismo motor."),
        None if buscar_exe_de(&carpeta, &motor) => "Listo en el PC.".into(),
        None => format!("Los archivos ya están en el PC, pero falta el programa (.exe) que lo abre: el celular no lo guarda. Agrega a REX otro juego de {} y envíalo de nuevo, o copia el .exe a la carpeta.", nombre_motor(&motor)),
    };
    let mut j = biblioteca::crear_juego(Path::new(&sin_prefijo(&carpeta)))?;
    j.nombre = nombre;
    let estado = app.state::<biblioteca::Estado>();
    {
        let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
        let mut juegos = biblioteca::leer(app)?;
        juegos.push(j.clone());
        biblioteca::escribir(app, &juegos)?;
    }
    let _ = fs::remove_file(carpeta.join(A_MEDIAS));
    RECIBOS.lock().unwrap().get_or_insert_default().remove(&token);
    let _ = app.emit("puente-llego-juego", json!({ "id": j.id, "nombre": j.nombre, "aviso": aviso }));
    Ok(json!({ "id": j.id, "nombre": j.nombre, "aviso": aviso }))
}

/// canonicalize() en Windows pone «\\?\» delante: no va en la biblioteca.
fn sin_prefijo(p: &Path) -> String {
    let s = p.to_string_lossy();
    s.strip_prefix(r"\\?\").filter(|x| !x.starts_with("UNC")).unwrap_or(&s).to_string()
}

fn nombre_motor(m: &str) -> &'static str {
    match m {
        "rpgmaker-mv" => "RPG Maker MV",
        "rpgmaker-mz" => "RPG Maker MZ",
        "rpgmaker-xp" => "RPG Maker XP",
        "rpgmaker-vx" => "RPG Maker VX",
        "rpgmaker-vxace" => "RPG Maker VX Ace",
        "rpgmaker-2k" => "RPG Maker 2000/2003",
        "renpy" => "Ren'Py de la misma versión",
        "alicesoft" => "AliceSoft (con su .exe original)",
        "kirikiri" => "Kirikiri (con su .exe original)",
        _ => "RPG Maker MV/MZ",
    }
}

fn lista(d: &Path) -> Vec<(String, PathBuf)> {
    fs::read_dir(d).map(|d| d.flatten().map(|e| (e.file_name().to_string_lossy().to_lowercase(), e.path())).collect()).unwrap_or_default()
}

fn buscar_exe_de(raiz: &Path, motor: &str) -> bool {
    let l = lista(raiz);
    l.iter().any(|(n, _)| if motor == "rpgmaker-2k" { n == "rpg_rt.exe" } else { n.ends_with(".exe") })
}

fn copiar_todo(de: &Path, a: &Path) -> std::io::Result<()> {
    if de.is_dir() {
        fs::create_dir_all(a)?;
        for e in fs::read_dir(de)?.flatten() {
            copiar_todo(&e.path(), &a.join(e.file_name()))?;
        }
        Ok(())
    } else {
        fs::copy(de, a).map(|_| ())
    }
}

/// Un .exe que lleva un juego pegado dentro (zip) abriría ESE juego, no este.
fn exe_limpio(p: &Path) -> bool {
    p.is_file() && fs::File::open(p).is_ok_and(|f| zip::ZipArchive::new(f).is_err())
}

/// Biblioteca que pide Game.ini («Library=System\RGSS301.dll»).
fn rgss_dll(raiz: &Path) -> Option<String> {
    let ini = lista(raiz).into_iter().find(|(n, _)| n == "game.ini")?.1;
    let t = String::from_utf8_lossy(&fs::read(ini).ok()?).to_string();
    t.lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim().eq_ignore_ascii_case("library")).map(|(_, v)| v.trim().replace('\\', "/"))).filter(|r| inter::ruta_ok(r) && r.to_lowercase().ends_with(".dll"))
}

/// Copia el programa (no los datos) de otro juego del mismo motor. Devuelve el nombre de ese juego.
fn prestar_motor(nuevo: &Path, motor: &str, lib: &[biblioteca::Juego]) -> Result<Option<String>, String> {
    if buscar_exe_de(nuevo, motor) {
        return Ok(None);
    }
    let error = |e: std::io::Error| format!("No pude copiar el programa del juego: {e}");
    let nwjs = matches!(motor, "rpgmaker-mv" | "rpgmaker-mz" | "tyrano" | "html");
    // MZ trae un NW.js más nuevo que MV: primero el mismo motor, luego cualquiera de la familia.
    let mut donantes: Vec<(&biblioteca::Juego, PathBuf, &str)> = lib
        .iter()
        .filter_map(|g| {
            let r = PathBuf::from(&g.carpeta);
            let (m, _) = inter::motor(&r)?;
            (r != nuevo && (m == motor || (nwjs && matches!(m, "rpgmaker-mv" | "rpgmaker-mz")))).then_some((g, r, m))
        })
        .collect();
    donantes.sort_by_key(|(_, _, m)| (*m != motor, *m != "rpgmaker-mz"));
    for (g, de, _) in donantes {
        let l = lista(&de);
        let exe = |n: &str| l.iter().find(|(x, _)| x == n).map(|(_, p)| p.clone()).filter(|p| exe_limpio(p));
        match motor {
            "rpgmaker-2k" => {
                if let Some(p) = exe("rpg_rt.exe") {
                    fs::copy(p, nuevo.join("RPG_RT.exe")).map_err(error)?;
                    return Ok(Some(g.nombre.clone()));
                }
            }
            "rpgmaker-xp" | "rpgmaker-vx" | "rpgmaker-vxace" => {
                let (Some(p), Some(dll)) = (exe("game.exe"), rgss_dll(nuevo)) else { continue };
                if rgss_dll(&de).is_some_and(|d| d.eq_ignore_ascii_case(&dll)) && de.join(&dll).is_file() {
                    let a = nuevo.join(&dll);
                    fs::create_dir_all(a.parent().unwrap_or(nuevo)).map_err(error)?;
                    fs::copy(de.join(&dll), a).map_err(error)?;
                    fs::copy(p, nuevo.join("Game.exe")).map_err(error)?;
                    return Ok(Some(g.nombre.clone()));
                }
            }
            "renpy" => {
                let v = |r: &Path| fs::read_to_string(r.join("renpy/vc_version.py")).ok().or_else(|| fs::read_to_string(r.join("renpy/__init__.py")).ok());
                let Some((_, p)) = l.iter().find(|(n, p)| n.ends_with(".exe") && exe_limpio(p)) else { continue };
                if v(nuevo).is_some() && v(nuevo) == v(&de) && de.join("lib").is_dir() {
                    copiar_todo(&de.join("lib"), &nuevo.join("lib")).map_err(error)?;
                    // Ren'Py busca «nombre.py» junto a «nombre.exe».
                    let py = lista(nuevo).into_iter().find(|(n, _)| n.ends_with(".py")).map(|(_, p)| p);
                    let base = py.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Juego".into());
                    if py.is_none() {
                        let suyo = p.with_extension("py");
                        fs::copy(suyo, nuevo.join("Juego.py")).map_err(error)?;
                    }
                    fs::copy(p, nuevo.join(format!("{base}.exe"))).map_err(error)?;
                    return Ok(Some(g.nombre.clone()));
                }
            }
            _ if nwjs => {
                let Some(p) = exe("game.exe").or_else(|| exe("nw.exe")) else { continue };
                if !l.iter().any(|(n, _)| n == "nw.dll" || n == "nw.pak" || n == "icudtl.dat") {
                    continue;
                }
                for (n, x) in &l {
                    let util = inter::sobra(Path::new(n)) && !n.ends_with(".exe") || matches!(n.as_str(), "locales" | "swiftshader");
                    if util {
                        copiar_todo(x, &nuevo.join(x.file_name().unwrap_or_default())).map_err(error)?;
                    }
                }
                fs::copy(p, nuevo.join("Game.exe")).map_err(error)?;
                if !nuevo.join("package.json").is_file() {
                    let web = inter::motor(nuevo).map(|(_, w)| w).unwrap_or("");
                    let main = if web.is_empty() { "index.html".into() } else { format!("{web}/index.html") };
                    fs::write(nuevo.join("package.json"), json!({ "name": "rex-juego", "main": main, "window": { "width": 816, "height": 624 } }).to_string()).map_err(error)?;
                }
                return Ok(Some(g.nombre.clone()));
            }
            _ => {}
        }
    }
    Ok(None)
}

/* ---------- «Enviar al celular» desde el PC ---------- */

/// Avisa a los celulares conectados: allí sale «Tu PC quiere enviarte…» y lo descargan.
#[tauri::command]
pub fn puente_ofrecer_juego(app: AppHandle, estado: tauri::State<'_, puente_rex::EstadoPuente>, id: String, texturas: Option<bool>) -> Result<String, String> {
    let (g, raiz) = juego(&app, &json!({ "id": id }))?;
    motor_de(&raiz)?;
    let p = estado.0.lock().unwrap().clone().filter(|p| p.encendido()).ok_or("Enciende el teléfono en Celular y conecta tu celular.")?;
    let n = p.escuchando();
    if n == 0 {
        return Err("No hay ningún celular conectado ahora. Abre REX en el celular (conectado a este PC) y prueba otra vez.".into());
    }
    if let Ok(mut v) = CON_TEXTURAS.lock() {
        v.retain(|x| *x != g.id);
        if texturas == Some(true) { v.push(g.id.clone()); }
    }
    p.avisar("pc-ofrece-juego", json!({ "id": g.id, "nombre": g.nombre }));
    Ok(format!("Mira tu celular: ahí aparece «{}» para aceptarlo.", g.nombre))
}

/// Borra restos temporales de partidas de más de un día (si REX se cerró a mitad).
pub fn limpiar_temporales() {
    for (n, p) in lista(&std::env::temp_dir()) {
        let viejo = p.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d > Duration::from_secs(86_400));
        if viejo && n.starts_with("rex_partida_") {
            let _ = fs::remove_file(p);
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nombres_de_carpeta() {
        assert_eq!(nombre_carpeta("Mi: juego/2?"), "Mi juego 2");
        assert_eq!(nombre_carpeta("..\\..\\x"), "x");
        assert_eq!(nombre_carpeta("CON"), "Juego del celular");
        assert_eq!(nombre_carpeta("..."), "Juego del celular");
    }

    #[test]
    fn presta_el_programa_de_otro_mv() {
        let b = std::env::temp_dir().join(format!("rex_presta_{}", std::process::id()));
        let _ = fs::remove_dir_all(&b);
        let pon = |r: &str| {
            let p = b.join(r);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, r).unwrap();
        };
        for r in ["otro/Game.exe", "otro/nw.dll", "otro/icudtl.dat", "otro/locales/es.pak", "otro/unins000.exe", "otro/www/js/rpg_core.js", "otro/www/data/Map001.json", "nuevo/www/js/rpg_core.js", "nuevo/www/index.html"] {
            pon(r);
        }
        let g: biblioteca::Juego = serde_json::from_value(json!({"id":"1","nombre":"Otro","carpeta":b.join("otro"),"agregado":0,"minutos_jugados":0,"favorito":false,"acelerador":"normal"})).unwrap();
        assert_eq!(prestar_motor(&b.join("nuevo"), "rpgmaker-mv", &[g]).unwrap().as_deref(), Some("Otro"));
        for r in ["Game.exe", "nw.dll", "icudtl.dat", "locales/es.pak", "package.json"] {
            assert!(b.join("nuevo").join(r).is_file(), "{r}");
        }
        assert!(!b.join("nuevo/unins000.exe").exists() && !b.join("nuevo/www/data").exists());
        let _ = fs::remove_dir_all(b);
    }
}
