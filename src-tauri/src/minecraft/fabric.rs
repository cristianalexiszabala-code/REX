//! Poner Fabric sin instalador y crear el perfil «REX <versión> con mods» del lanzador oficial — CAZU — GPL-3.0-or-later
use super::mundos::PERFILES;
use super::tienda::{Red, FABRIC};
use crate::historial::nucleo::copiar;
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

/// El primero estable; si no hay ninguno, el primero.
pub fn elegir_cargador(lista: &Value) -> Option<String> {
    let l = lista.as_array()?;
    l.iter().find(|x| x["loader"]["stable"] == true).or_else(|| l.first())?["loader"]["version"].as_str().filter(|v| limpio(v)).map(String::from)
}
fn limpio(v: &str) -> bool { !v.is_empty() && !v.contains("..") && v.chars().all(|c| c.is_ascii_alphanumeric() || ".+-_".contains(c)) }

/// GB de memoria para el juego según la del equipo. Un PC de «16 GB» suele informar algo menos.
pub fn gb(total: u64) -> u32 {
    let t = total as f64 / 1_073_741_824.0;
    if t >= 15.0 { 6 } else if t >= 7.4 { 4 } else { 2 }
}

/// La ruta de los mods es relativa a propósito: el lanzador parte los argumentos por espacios.
pub fn argumentos(mc: &str, gb: u32) -> String {
    format!("-Xmx{gb}G -XX:+UnlockExperimentalVMOptions -XX:+UseG1GC -XX:G1NewSizePercent=20 -XX:G1ReservePercent=20 -XX:MaxGCPauseMillis=50 -XX:G1HeapRegionSize=32M -Dfabric.addMods=rex/{mc}/mods")
}

/// Pone el perfil en el json del lanzador sin tocar nada más.
pub fn poner_perfil(mut j: Value, mc: &str, id: &str, args: &str, ahora: &str) -> Result<Value, String> {
    let raiz = j.as_object_mut().ok_or("El archivo de perfiles del lanzador está dañado")?;
    let perfiles = raiz.entry("profiles").or_insert_with(|| json!({})).as_object_mut().ok_or("El archivo de perfiles del lanzador está dañado")?;
    let clave = format!("rex-{mc}");
    let creado = perfiles.get(&clave).and_then(|p| p["created"].as_str()).unwrap_or(ahora).to_string();
    let mut p = perfiles.get(&clave).and_then(|p| p.as_object().cloned()).unwrap_or_default();
    for (k, v) in [("name", format!("REX {mc} con mods")), ("type", "custom".into()), ("created", creado), ("lastUsed", ahora.into()), ("icon", "Crafting_Table".into()), ("lastVersionId", id.into()), ("javaArgs", args.into())] {
        p.insert(k.into(), Value::String(v));
    }
    perfiles.insert(clave, Value::Object(p));
    Ok(j)
}

fn carga_mods(args: &str, mc: &str) -> bool { args.split_whitespace().any(|a| a == format!("-Dfabric.addMods=rex/{mc}/mods")) }

/// ¿El perfil de esa versión ya está y sirve?
fn puesto(mc_dir: &Path, j: &Value, mc: &str) -> bool {
    let p = &j["profiles"][format!("rex-{mc}")];
    p["javaArgs"].as_str().is_some_and(|a| carga_mods(a, mc)) && p["lastVersionId"].as_str().is_some_and(|id| limpio(id) && mc_dir.join("versions").join(id).join(format!("{id}.json")).is_file())
}

/// Deja listo Fabric y el perfil. `tocar`: poner además el perfil como el último usado si se puede.
/// `renovar`: pasar a la versión más nueva de Fabric (un mod actualizado puede pedirla), si el lanzador está cerrado.
pub fn preparar(mc_dir: &Path, mc: &str, red: &dyn Red, ram: u64, abierto: bool, tocar: bool, renovar: bool) -> Result<(), String> {
    let mut archivos = Vec::new();
    for n in PERFILES {
        let ruta = mc_dir.join(n);
        if !ruta.is_file() { continue; }
        let j: Value = serde_json::from_slice(&fs::read(&ruta).map_err(|e| format!("No pude leer los perfiles del lanzador: {e}"))?).map_err(|_| "No entiendo el archivo de perfiles del lanzador; no lo toqué")?;
        archivos.push((ruta, j));
    }
    if archivos.is_empty() { return Err("Abre el lanzador de Minecraft una vez, ciérralo y vuelve a probar.".into()); }
    fs::create_dir_all(mc_dir.join("rex").join(mc).join("mods")).map_err(|e| format!("No pude crear la carpeta de mods: {e}"))?;
    let args = argumentos(mc, gb(ram));
    let listo = archivos.iter().all(|(_, j)| puesto(mc_dir, j, mc));
    if listo && (abierto || !(tocar || renovar)) { return Ok(()); }
    if abierto { return Err("Cierra el lanzador de Minecraft y prueba otra vez: si está abierto, borra el cambio al cerrarse.".into()); }
    let id = match archivos.iter().find(|(_, j)| !renovar && puesto(mc_dir, j, mc)) {
        Some((_, j)) => j["profiles"][format!("rex-{mc}")]["lastVersionId"].as_str().unwrap_or_default().to_string(),
        None => {
            let sin = || format!("Todavía no se pueden poner mods en Minecraft {mc}.");
            let cargador = elegir_cargador(&red.json(&format!("{FABRIC}/versions/loader/{mc}"))?).ok_or_else(sin)?;
            let id = format!("fabric-loader-{cargador}-{mc}");
            let dir = mc_dir.join("versions").join(&id);
            let destino = dir.join(format!("{id}.json"));
            if !destino.is_file() {
                let perfil = red.texto(&format!("{FABRIC}/versions/loader/{mc}/{cargador}/profile/json"))?;
                if serde_json::from_str::<Value>(&perfil).map_or(true, |p| p["id"] != id.as_str()) { return Err(sin()); }
                fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                escribir(&destino, perfil.as_bytes())?;
            }
            id
        }
    };
    let ahora = iso(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64));
    for (ruta, j) in archivos {
        // Si el jugador cambió la memoria u otra opción del perfil, se respeta.
        let suyos = j["profiles"][format!("rex-{mc}")]["javaArgs"].as_str().filter(|a| carga_mods(a, mc)).map(String::from);
        let nuevo = poner_perfil(j, mc, &id, suyos.as_deref().unwrap_or(&args), &ahora)?;
        copiar(&ruta)?;
        escribir(&ruta, serde_json::to_string_pretty(&nuevo).map_err(|e| e.to_string())?.as_bytes())?;
    }
    Ok(())
}

/// Escribe por un temporal, para no dejar nunca un archivo a medias.
pub fn escribir(ruta: &Path, datos: &[u8]) -> Result<(), String> {
    let mut t = ruta.as_os_str().to_owned();
    t.push(".rextmp");
    fs::write(&t, datos).and_then(|_| fs::rename(&t, ruta)).map_err(|e| { let _ = fs::remove_file(&t); format!("No pude guardar {}: {e}", ruta.file_name().unwrap_or_default().to_string_lossy()) })
}

/// Fecha como la escribe el lanzador: 2027-01-01T21:00:00.000Z.
pub fn iso(ms: u64) -> String {
    let (dias, dia) = ((ms / 86_400_000) as i64 + 719_468, ms % 86_400_000);
    let era = dias / 146_097;
    let d = dias - era * 146_097;
    let a = (d - d / 1460 + d / 36_524 - d / 146_096) / 365;
    let y = d - (365 * a + a / 4 - a / 100);
    let m = (5 * y + 2) / 153;
    let mes = if m < 10 { m + 3 } else { m - 9 };
    format!("{:04}-{mes:02}-{:02}T{:02}:{:02}:{:02}.{:03}Z", a + era * 400 + i64::from(mes <= 2), y - (153 * m + 2) / 5 + 1, dia / 3_600_000, dia / 60_000 % 60, dia / 1000 % 60, ms % 1000)
}
