//! Trucos en vivo encima de PPSSPP, ARMSX2 y «REX PS3»: abre la burbuja (kotlin/RexTrucos.kt) y atiende lo que
//! pide. La búsqueda y la entrada a cada emulador están en ps1/src/vivo.rs y ps1/src/puertas.rs.
//! Firmado: CAZU
#![cfg_attr(not(target_os = "android"), allow(dead_code))]
use rex_ps1::puertas;
use rex_ps1::vivo::{Consola, Juego};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, Once};
use std::time::Duration;

/// Los puertos de fábrica de cada emulador; el de PPSSPP lo elige él y se busca.
const PUERTO_PS2: u16 = 28011;
const PUERTO_PS3: u16 = 28012;

static JUEGO: Mutex<Option<Juego>> = Mutex::new(None);
fn juego() -> MutexGuard<'static, Option<Juego>> { JUEGO.lock().unwrap_or_else(|e| e.into_inner()) }

/// Pone la burbuja ⚡. `ajustes`: los de PS2 y PS3 que no se pudieron dejar en su carpeta; se ponen al entrar.
#[tauri::command]
pub fn vivo_abrir(consola: String, ajustes: BTreeMap<String, String>) -> Result<(), String> {
    Consola::de(&consola).ok().filter(|c| *c != Consola::Ps1).ok_or("Esa consola no usa la burbuja")?;
    let pedido = json!({ "consola": consola, "ajustes": ajustes }).to_string();
    #[cfg(target_os = "android")]
    {
        crate::capa::android::servicio_de("com.cazu.rex.movil.RexCapaTrucos", "com.cazu.rex.TRUCOS_ABRIR", &[("pedido", &pedido)], 0)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = pedido;
        Err("Solo en Android".into())
    }
}

#[tauri::command]
pub fn vivo_cerrar() -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        crate::capa::android::servicio_de("com.cazu.rex.movil.RexCapaTrucos", "com.cazu.rex.TRUCOS_CERRAR", &[], 0)
    }
    #[cfg(not(target_os = "android"))]
    {
        Ok(())
    }
}

fn conectar(v: &Value) -> Result<Value, String> {
    let c = Consola::de(v["consola"].as_str().unwrap_or(""))?;
    let datos = Path::new(v["datos"].as_str().unwrap_or("")).to_path_buf();
    let puerto = match c {
        Consola::Ps2 => PUERTO_PS2,
        Consola::Ps3 => PUERTO_PS3,
        _ => {
            let nota = datos.join("puerto_psp");
            let sabido = std::fs::read_to_string(&nota).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0);
            let p = puertas::buscar_psp(sabido).ok_or("No encontré PPSSPP con un juego abierto")?;
            if p != sabido { let _ = rex_ps1::partidas::escribir(&nota, p.to_string().as_bytes()); }
            p
        }
    };
    // Primero se suelta la entrada anterior: «REX PS3» atiende una sola.
    *juego() = None;
    let e = puertas::entrar(c, puerto)?;
    let mut j = Juego::nuevo(e.puerta, c, e.id, e.titulo, datos);
    let ajustes: BTreeMap<String, String> = serde_json::from_value(v["ajustes"].clone()).unwrap_or_default();
    let mut aviso = "";
    if c != Consola::Psp {
        for (seccion, clave, valor) in crate::play::cambios(c.id(), &ajustes) {
            if j.orden("ajuste", &json!({ "seccion": seccion, "clave": clave })).is_ok_and(|x| x["valor"] != valor) {
                let _ = j.orden("ajuste", &json!({ "seccion": seccion, "clave": clave, "valor": valor }));
                aviso = "REX puso la calidad que elegiste. Algunos cambios se notan al abrir el juego otra vez.";
            }
        }
    }
    let r = json!({ "titulo": j.titulo, "id": j.id, "aviso": aviso });
    *juego() = Some(j);
    static HILO: Once = Once::new();
    HILO.call_once(|| { std::thread::spawn(repetir); });
    Ok(r)
}

/// Trucos ya hechos para este juego. Se bajan de su proyecto (libretro, CWCheat, PCSX2 y Cheat Device) y quedan guardados.
fn listas(v: &Value) -> Result<Value, String> {
    use rex_ps1::listas as l;
    let t = |k: &str| v[k].as_str().unwrap_or("").to_string();
    let (c, dir) = (Consola::de(&t("consola"))?, Path::new(&t("datos")).join("listas"));
    let (id, titulo) = match juego().as_ref() { Some(j) if c != Consola::Ps1 => (j.id.clone(), j.titulo.clone()), _ => (t("serie"), t("titulo")) };
    let mut de = vec![];
    let r = match c {
        Consola::Ps1 => {
            let mut r = vec![];
            for a in l::archivos_ps1(&id) {
                r.extend(l::cht(&bajar(&dir, &format!("https://raw.githubusercontent.com/libretro/libretro-database/master/cht/Sony%20-%20PlayStation/{}", enlace(a)), a)?.unwrap_or_default()));
            }
            de.push("libretro-database (CC BY-SA 4.0)");
            r
        }
        Consola::Psp => { de.push("CWCheat Database Plus"); l::cwcheat(&bajar(&dir, "https://raw.githubusercontent.com/Saramagrean/CWCheat-Database-Plus-/master/cheat.db", "cwcheat.db")?.unwrap_or_default(), &id) }
        Consola::Ps2 => {
            // «SLUS-21441_fe961d28» → el archivo lleva la CRC en mayúsculas.
            let (serie, crc) = id.split_once('_').unwrap_or((&id, ""));
            let a = format!("{}_{}.pnach", serie.to_uppercase(), crc.to_uppercase());
            de.push("PCSX2");
            let mut r = l::pnach(&bajar(&dir, &format!("https://raw.githubusercontent.com/PCSX2/pcsx2_patches/main/patches/{}", enlace(&a)), &a)?.unwrap_or_default());
            // Esta lista es de los juegos de América: con otra versión los códigos caen en otro sitio.
            if serie.to_uppercase().starts_with("SLUS") || serie.to_uppercase().starts_with("SCUS") {
                de.push("Cheat Device (GPL-3.0)");
                r.extend(l::cheat_device(&bajar(&dir, "https://raw.githubusercontent.com/israpps/CheatDevicePS2/master/CheatDatabase.txt", "cheat_device.txt")?.unwrap_or_default(), &titulo));
            }
            r
        }
        Consola::Ps3 => return Err("Todavía no hay una lista libre de trucos para PS3. Usa «Vida», «Dinero» o «Balas» y REX los busca contigo.".into()),
    };
    Ok(json!({ "lista": r, "de": de.join(" y ") }))
}

fn enlace(t: &str) -> String {
    t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

/// Baja un texto y lo guarda 30 días. Sin internet sirve el guardado. None = ese juego no está en la lista.
fn bajar(dir: &Path, url: &str, nombre: &str) -> Result<Option<String>, String> {
    let f = dir.join(rex_ps1::partidas::limpio(nombre));
    let viejo = std::fs::read(&f).ok().map(|b| String::from_utf8_lossy(&b).into_owned());
    if viejo.is_some() && f.metadata().ok().and_then(|m| m.modified().ok()?.elapsed().ok()).is_some_and(|e| e < Duration::from_secs(30 * 86400)) { return Ok(viejo) }
    let r = tauri::async_runtime::block_on(async {
        let c = reqwest::Client::builder().connect_timeout(Duration::from_secs(12)).timeout(Duration::from_secs(120)).build()?;
        let r = c.get(url).send().await?;
        if r.status() == reqwest::StatusCode::NOT_FOUND { return Ok(None) }
        r.error_for_status()?.bytes().await.map(Some)
    });
    match r {
        Ok(None) => Ok(None),
        Ok(Some(b)) if b.len() < 64 << 20 => {
            let _ = std::fs::create_dir_all(dir);
            let _ = rex_ps1::partidas::escribir(&f, &b);
            Ok(Some(String::from_utf8_lossy(&b).into_owned()))
        }
        _ => viejo.map(Some).ok_or_else(|| "No pude bajar la lista (¿hay internet?)".into()),
    }
}

/// Lo que hace «infinito» un valor: se vuelve a escribir varias veces por segundo.
fn repetir() {
    let (mut fallos, mut mirado) = (0, std::time::Instant::now());
    loop {
        std::thread::sleep(Duration::from_millis(if fallos == 0 { 100 } else { 1000 }));
        let mut g = juego();
        let Some(j) = g.as_mut() else { fallos = 0; continue };
        if mirado.elapsed() > Duration::from_secs(3) {
            mirado = std::time::Instant::now();
            if let Ok(false) = j.es_el_mismo() { *g = None; continue }
        }
        match j.repetir() {
            Ok(()) => fallos = 0,
            Err(_) => { fallos += 1; if fallos > 5 { *g = None; fallos = 0 } }
        }
    }
}

pub fn orden(que: &str, v: &Value) -> Result<Value, String> {
    if que == "conectar" { return conectar(v) }
    if que == "listas" { return listas(v) }
    let mut g = juego();
    if que == "soltar" { *g = None; return Ok(json!({})) }
    let j = g.as_mut().ok_or("SIN_JUEGO")?;
    match que {
        "opciones" => {
            let mut l = crate::play::play_opciones(j.consola.id().into());
            for o in l.as_array_mut().into_iter().flatten() {
                let (seccion, clave) = (crate::play::seccion(j.consola.id(), o["id"].as_str().unwrap_or("")), o["id"].clone());
                o["hoy"] = j.orden("ajuste", &json!({ "seccion": seccion, "clave": clave }))?["valor"].clone();
            }
            Ok(l)
        }
        "opcion" => {
            let e = BTreeMap::from([(v["id"].as_str().unwrap_or("").to_string(), v["valor"].as_str().unwrap_or("").to_string())]);
            let &(seccion, clave, valor) = crate::play::cambios(j.consola.id(), &e).first().ok_or("Ajuste desconocido")?;
            let queda = j.orden("ajuste", &json!({ "seccion": seccion, "clave": clave, "valor": valor }))?;
            Ok(json!({ "aviso": if queda["valor"] == valor { "" } else { "Este ajuste no cambió con el juego abierto: cámbialo antes de abrirlo." } }))
        }
        _ => j.orden(que, v),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Con internet: cargo test listas_de_verdad -- --ignored --nocapture
    #[test]
    #[ignore]
    fn listas_de_verdad() {
        let d = std::env::temp_dir().join("rex_listas");
        for (c, serie, titulo) in [("ps1", "SLUS-00782", ""), ("psp", "ULUS10537", ""), ("ps2", "SLES-53552_686b786e", ""), ("ps2", "SLUS-20998_0", "Dragon Ball Z: Budokai 3")] {
            let r = listas(&json!({ "consola": c, "serie": serie, "titulo": titulo, "datos": d })).unwrap();
            println!("{serie}: {} de {}", r["lista"].as_array().unwrap().len(), r["de"]);
            assert!(!r["lista"].as_array().unwrap().is_empty());
        }
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_com_cazu_rex_movil_VivoNativo_orden(mut env: jni::JNIEnv, _: jni::objects::JClass, que: jni::objects::JString, datos: jni::objects::JString) -> jni::sys::jstring {
    let mut t = |s: &jni::objects::JString| env.get_string(s).map(String::from).unwrap_or_default();
    let (que, datos) = (t(&que), t(&datos));
    let v = serde_json::from_str(&datos).unwrap_or(Value::Null);
    // Un pánico no puede salir a Java: cerraría REX.
    let r = std::panic::catch_unwind(|| orden(&que, &v)).unwrap_or_else(|_| Err("Algo falló. Prueba otra vez".into()));
    let r = r.unwrap_or_else(|e| json!({ "error": e })).to_string();
    env.new_string(r).map(|s| s.into_raw()).unwrap_or(std::ptr::null_mut())
}
