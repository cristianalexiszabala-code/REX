//! Guardados de otros motores con el editor genérico de unity.rs (autor CAZU).
//! Busca dónde guarda cada motor y deja que el editor abra lo que sea JSON, XML, .ini,
//! JSON por líneas o el escape() de Tyrano. Lo cifrado o binario solo se lista y se explica.
//! - Godot: %APPDATA%\Godot\app_userdata\<juego> o %APPDATA%\<juego> (carpeta propia).
//! - GameMaker: %LOCALAPPDATA%\<juego>.
//! - TyranoScript: archivos .sav junto al .exe.
//! - Cualquier otro motor reconocido: carpeta save(s) junto al juego, %LOCALAPPDATA%\<juego>,
//!   %APPDATA%\<juego>, Documentos\My Games\<juego> y Unreal (<juego>\Saved\SaveGames).

use super::unity::Juego;
use std::fs;
use std::path::{Path, PathBuf};

/// Solo letras y números en minúsculas: "Mi_Juego 2" → "mijuego2".
fn normal(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Nombres con los que el juego puede llamar a su carpeta: la carpeta del juego y sus .exe.
fn nombres(carpeta: &Path) -> Vec<String> {
    let mut v: Vec<String> = carpeta.file_name().map(|n| normal(&n.to_string_lossy())).into_iter().collect();
    if let Ok(d) = fs::read_dir(carpeta) {
        for e in d.flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if let Some(stem) = n.strip_suffix(".exe") {
                if !["unins000", "uninstall", "unitycrashhandler64", "unitycrashhandler32", "notification_helper", "crashpad_handler"].contains(&stem) {
                    v.push(normal(stem));
                }
            }
        }
    }
    v.retain(|n| n.len() >= 3);
    v.dedup();
    v
}

/// Subcarpeta de `base` cuyo nombre (normalizado) es uno de `nombres`.
fn buscar_en(base: &Path, nombres: &[String]) -> Option<PathBuf> {
    fs::read_dir(base)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.is_dir() && p.file_name().is_some_and(|n| nombres.contains(&normal(&n.to_string_lossy()))))
}

fn con_archivos(p: &Path) -> bool {
    fs::read_dir(p).is_ok_and(|mut d| d.next().is_some())
}

fn var(n: &str) -> Option<PathBuf> {
    std::env::var_os(n).map(PathBuf::from)
}

/// Motor y familia de la carpeta (detector completo de motores.rs).
fn motor_de(carpeta: &Path) -> Option<(String, &'static str)> {
    let r = crate::motores::detectar(carpeta).ok()?.resultados.into_iter().next()?;
    let f = crate::memoria::paquetes::familia(&r.motor);
    Some((r.motor, f))
}

pub fn detectar(carpeta: &Path) -> Option<Juego> {
    let (motor, familia) = motor_de(carpeta)?;
    // RPG Maker MV/MZ y Unity ya tienen su editor; Ren'Py guarda pickles de Python (no editables).
    if matches!(familia, "unity" | "rpgmv" | "renpy") {
        return None;
    }
    let producto = carpeta.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    let mut j = Juego { empresa: String::new(), producto, raices: Vec::new(), motor: motor.clone(), familia, solo_ext: None };
    if familia == "tyrano" {
        // $.setStorageFile: <carpeta del .exe>/<clave>.sav con escape(JSON)
        j.raices.push(("jg", carpeta.to_path_buf()));
        j.solo_ext = Some(".sav");
        return Some(j);
    }
    j.raices = raices(carpeta, &nombres(carpeta), familia);
    Some(j)
}

fn raices(carpeta: &Path, nombres: &[String], familia: &str) -> Vec<(&'static str, PathBuf)> {
    let mut r: Vec<(&'static str, PathBuf)> = Vec::new();
    let mut poner = |etq: &'static str, p: Option<PathBuf>| {
        if let Some(p) = p.filter(|p| con_archivos(p)) {
            if !r.iter().any(|x| x.1 == p) && !r.iter().any(|x| x.0 == etq) {
                r.push((etq, p));
            }
        }
    };
    let appdata = var("APPDATA");
    let local = var("LOCALAPPDATA");
    if familia == "godot" {
        poner("gd", appdata.as_ref().and_then(|a| buscar_en(&a.join("Godot").join("app_userdata"), nombres)));
    }
    if familia == "unreal" {
        // Unreal: %LOCALAPPDATA%\<Proyecto>\Saved\SaveGames (el proyecto es la carpeta con Content/).
        let mut proy: Vec<String> = nombres.to_vec();
        if let Ok(d) = fs::read_dir(carpeta) {
            proy.extend(d.flatten().filter(|e| e.path().join("Content").is_dir()).map(|e| normal(&e.file_name().to_string_lossy())));
        }
        poner("ue", local.as_ref().and_then(|l| buscar_en(l, &proy)).map(|p| p.join("Saved").join("SaveGames")));
    }
    poner("lo", local.as_ref().and_then(|l| buscar_en(l, nombres)));
    poner("ap", appdata.as_ref().and_then(|a| buscar_en(a, nombres)));
    poner("mg", var("USERPROFILE").and_then(|u| buscar_en(&u.join("Documents").join("My Games"), nombres)));
    // Carpeta de partidas junto al juego.
    poner(
        "jg",
        fs::read_dir(carpeta).ok().and_then(|d| {
            d.flatten().map(|e| e.path()).find(|p| {
                p.is_dir()
                    && p.file_name().is_some_and(|n| {
                        matches!(n.to_string_lossy().to_lowercase().as_str(), "save" | "saves" | "savedata" | "savegames" | "saved" | "userdata")
                    })
            })
        }),
    );
    r
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn nombres_y_carpetas() {
        assert_eq!(normal("Mi_Juego 2"), "mijuego2");
        let d = std::env::temp_dir().join("rex_prueba_otros");
        let _ = fs::remove_dir_all(&d);
        let juego = d.join("Hollow Night");
        fs::create_dir_all(juego.join("Saves")).unwrap();
        fs::write(juego.join("Saves/partida.json"), "{}").unwrap();
        fs::write(juego.join("HollowNight.exe"), "").unwrap();
        fs::create_dir_all(d.join("local").join("hollow_night")).unwrap();
        fs::write(d.join("local/hollow_night/a.ini"), "x=1").unwrap();
        let n = nombres(&juego);
        assert!(n.contains(&"hollownight".to_string()));
        assert_eq!(buscar_en(&d.join("local"), &n), Some(d.join("local").join("hollow_night")));
        let r = raices(&juego, &n, "gamemaker");
        assert!(r.iter().any(|x| x.0 == "jg" && x.1 == juego.join("Saves")));
        let _ = fs::remove_dir_all(&d);
    }
}
