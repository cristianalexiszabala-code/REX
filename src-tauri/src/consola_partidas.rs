//! Partidas de PS1, PSP y PS2 que pide el celular, lado del PC. Las reglas de seguridad están en
//! intercambio_consola.rs. Solo se ven y se tocan las de la serie pedida. Firmado: CAZU
use crate::intercambio_consola::{self as consola, Lugar};
use crate::intercambio_psp as psp;
use base64::Engine;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

fn t<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> {
    v[k].as_str().ok_or_else(|| format!("Falta «{k}»"))
}

fn datos(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string()).map(|d| d.join("consolas"))
}

/// Los juegos de la biblioteca de emuladores que se pueden emparejar.
pub fn lista_juegos(app: &AppHandle, _: &Value) -> Result<Value, String> {
    Ok(json!(crate::juegos_consola::para_partidas(app)?.into_iter().map(|j| json!({ "consola": j.0, "serie": j.1, "nombre": j.3 })).collect::<Vec<_>>()))
}

/// Dónde están las partidas de ese juego, y si hay dos juegos distintos con la misma serie (PS1).
fn lugar(app: &AppHandle, v: &Value) -> Result<(Lugar, bool), String> {
    let (c, serie) = (t(v, "consola")?, t(v, "serie")?.to_string());
    match c {
        "ps1" => {
            let mut ids: Vec<String> = crate::juegos_consola::para_partidas(app)?.into_iter()
                .filter(|j| j.0 == "ps1" && consola::alnum(&j.1) == consola::alnum(&serie))
                .map(|j| rex_ps1::partidas::limpio(&j.2)).collect();
            ids.sort();
            ids.dedup();
            let id = ids.first().ok_or("Ese juego no está en la biblioteca de emuladores del PC")?;
            let d = datos(app)?.join("ps1/partidas");
            Ok((Lugar::Tarjeta1 { archivo: d.join(format!("{id}.mcr")), copias: d.join("copias").join(id) }, ids.len() > 1))
        }
        "psp" => {
            let d = crate::psp_partidas::de_la_serie(app, &serie)?;
            Ok((Lugar::Carpetas { dir: d.join("SAVEDATA"), temporal: d.join("rex.nueva"), copias: d.join("rex_copias"), serie, contiene: false }, false))
        }
        "ps2" => {
            if let Some((mc, preferida)) = crate::play::tarjetas_ps2() {
                return Ok((de_ps2(&mc, &preferida, serie, datos(app)?.join("partidas_copias/ps2"))?, false));
            }
            // Sin PCSX2: las que guarda PS2REX dentro de REX.
            let d = datos(app)?;
            let mc = crate::play_guardadas::raiz_rex(&d, "ps2");
            if !mc.is_dir() { return Err("No encuentro las partidas de PS2 en este PC. Abre el juego y guarda una vez.".into()) }
            let fuera = mc.parent().unwrap_or(&mc);
            Ok((Lugar::Carpetas { temporal: fuera.join("rex.nueva"), copias: d.join("partidas_copias/ps2/rex"), dir: mc.clone(), serie, contiene: true }, false))
        }
        _ => Err("De esa consola no se pasan partidas".into()),
    }
}

/// La tarjeta que ya tiene la partida más nueva; si ninguna, la de la ranura 1.
fn de_ps2(mc: &Path, preferida: &str, serie: String, copias: PathBuf) -> Result<Lugar, String> {
    let fuera = mc.parent().unwrap_or(mc);
    let de = |p: &Path| if p.is_dir() {
        // Las copias van junto a las tarjetas: mover una carpeta a otro disco no se puede.
        let nombre = p.file_name().unwrap_or_default();
        Lugar::Carpetas { dir: p.to_path_buf(), temporal: fuera.join("rex.nueva"), copias: fuera.join("rex_copias").join(nombre), serie: serie.clone(), contiene: true }
    } else {
        Lugar::Tarjeta2 { archivo: p.to_path_buf(), copias: copias.clone(), serie: serie.clone() }
    };
    let mejor = std::fs::read_dir(mc).into_iter().flatten().flatten().map(|f| f.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ps2")))
        .filter_map(|p| {
            let l = de(&p);
            let fecha = consola::nombres(&l).ok()?.iter().filter_map(|n| consola::leer(&l, n).ok().flatten()).map(|x| x.1).max()?;
            Some((fecha, l))
        })
        .max_by_key(|x| x.0);
    if let Some((_, l)) = mejor {
        return Ok(l);
    }
    let p = mc.join(preferida);
    if !p.exists() {
        return Err("PCSX2 aún no tiene tarjeta de memoria. Ábrelo y guarda una vez.".into());
    }
    Ok(de(&p))
}

/// Con el juego abierto su partida puede estar a medio guardar.
fn abierto(v: &Value) -> Result<bool, String> {
    Ok(crate::play::puede_cambiar(t(v, "consola")?).is_err())
}
fn cerrado(v: &Value) -> Result<(), String> {
    crate::play::puede_cambiar(t(v, "consola")?)
}

pub fn lista(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (l, repetida) = lugar(app, v)?;
    if abierto(v)? || repetida {
        return Ok(json!({ "abierto": abierto(v)?, "repetida": repetida, "partidas": [] }));
    }
    let mut r = Vec::new();
    for n in consola::nombres(&l)? {
        if let Some((a, fecha)) = consola::leer(&l, &n)? {
            r.push(json!({ "carpeta": n, "huella": psp::huella(&a), "fecha": fecha, "bytes": a.iter().map(|x| x.1.len()).sum::<usize>() }));
        }
    }
    Ok(json!({ "abierto": false, "repetida": false, "partidas": r }))
}

pub fn leer(app: &AppHandle, v: &Value) -> Result<Value, String> {
    cerrado(v)?;
    let (l, _) = lugar(app, v)?;
    let (a, fecha) = consola::leer(&l, t(v, "carpeta")?)?.ok_or("Esa partida ya no está en el PC")?;
    Ok(json!({ "zip": base64::engine::general_purpose::STANDARD.encode(psp::empacar(&a)?), "fecha": fecha }))
}

/// `tmp` lo escribe puente.rs con lo que llegó del celular.
pub fn poner(app: &AppHandle, v: &Value) -> Result<Value, String> {
    let (l, repetida) = lugar(app, v)?;
    if repetida {
        return Err("Hay dos juegos con la misma serie en el PC: no toco sus partidas.".into());
    }
    let tmp = std::fs::File::open(t(v, "tmp")?).map_err(|e| e.to_string())?;
    let mut paquete = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(tmp, psp::TOPE + (1 << 20)), &mut paquete).map_err(|e| e.to_string())?;
    let a = psp::desempacar(&paquete)?;
    cerrado(v)?;
    let m = v["m"].as_str().and_then(|x| x.parse().ok()).unwrap_or(0);
    Ok(json!(consola::poner(&l, t(v, "carpeta")?, &a, m, Some(t(v, "espera")?))?))
}
