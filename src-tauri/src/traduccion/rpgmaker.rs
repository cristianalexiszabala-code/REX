//! Textos de RPG Maker MV y MZ (archivos JSON de la carpeta data).
//! Saca cada texto con su "dirección" (puntero JSON) para poder volver a escribirlo.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[allow(dead_code)]
pub struct Linea {
    pub archivo: String,
    pub puntero: String,
    pub texto: String,
}

/// data/ (MZ) o www/data/ (MV), también si el juego está en una subcarpeta.
pub fn carpeta_data(juego: &Path) -> Option<PathBuf> {
    let mut bases = vec![juego.to_path_buf()];
    if let Ok(rd) = fs::read_dir(juego) {
        bases.extend(rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()));
    }
    for b in bases {
        for d in ["data", "www/data"] {
            let p = b.join(d);
            if p.join("System.json").is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// ¿Vale la pena traducir? Tiene letras, no es solo una etiqueta y no parece código ni una ruta.
/// Además, solo se leen campos que se ven en pantalla (nombres, descripciones, menús y diálogos):
/// nunca notas, scripts (355/356), comandos de plugin, nombres de imágenes o sonidos.
pub fn traducible(s: &str) -> bool {
    let t = s.trim();
    let solo_etiqueta = t.starts_with('<') && t.ends_with('>') && !t.contains(' ');
    t.chars().any(|c| c.is_alphabetic()) && !solo_etiqueta && !super::filtro::parece_codigo(t)
}

fn esc(p: &str) -> String {
    p.replace('~', "~0").replace('/', "~1")
}

fn agregar(v: &mut Vec<Linea>, archivo: &str, puntero: String, valor: &Value) {
    if let Some(s) = valor.as_str() {
        if traducible(s) {
            v.push(Linea {
                archivo: archivo.into(),
                puntero,
                texto: s.into(),
            });
        }
    }
}

/// Comandos de evento con texto: 401 (diálogo), 405 (texto que sube), 102 (opciones),
/// 402 (rama de opción), 101 (nombre de quien habla, en MZ).
fn comandos(v: &mut Vec<Linea>, archivo: &str, base: &str, lista: &Value) {
    for (i, c) in lista.as_array().into_iter().flatten().enumerate() {
        let p = &c["parameters"];
        let b = format!("{base}/{i}/parameters");
        match c["code"].as_i64() {
            Some(401) | Some(405) => agregar(v, archivo, format!("{b}/0"), &p[0]),
            Some(102) => {
                for (k, o) in p[0].as_array().into_iter().flatten().enumerate() {
                    agregar(v, archivo, format!("{b}/0/{k}"), o);
                }
            }
            Some(402) => agregar(v, archivo, format!("{b}/1"), &p[1]),
            Some(101) => agregar(v, archivo, format!("{b}/4"), &p[4]),
            _ => {}
        }
    }
}

const CAMPOS_BD: &[(&str, &[&str])] = &[
    ("Actors.json", &["name", "nickname", "profile"]),
    ("Classes.json", &["name"]),
    ("Items.json", &["name", "description"]),
    ("Weapons.json", &["name", "description"]),
    ("Armors.json", &["name", "description"]),
    (
        "Skills.json",
        &["name", "description", "message1", "message2"],
    ),
    (
        "States.json",
        &["name", "message1", "message2", "message3", "message4"],
    ),
    ("Enemies.json", &["name"]),
];

pub fn extraer_archivo(nombre: &str, json: &Value) -> Vec<Linea> {
    let mut v = Vec::new();
    if let Some((_, campos)) = CAMPOS_BD.iter().find(|(n, _)| *n == nombre) {
        for (i, obj) in json.as_array().into_iter().flatten().enumerate() {
            for c in campos.iter() {
                agregar(&mut v, nombre, format!("/{i}/{c}"), &obj[*c]);
            }
        }
    } else if nombre == "System.json" {
        agregar(&mut v, nombre, "/gameTitle".into(), &json["gameTitle"]);
        for lista in [
            "elements",
            "skillTypes",
            "weaponTypes",
            "armorTypes",
            "equipTypes",
        ] {
            for (i, s) in json[lista].as_array().into_iter().flatten().enumerate() {
                agregar(&mut v, nombre, format!("/{lista}/{i}"), s);
            }
        }
        for grupo in ["basic", "commands", "params"] {
            for (i, s) in json["terms"][grupo]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                agregar(&mut v, nombre, format!("/terms/{grupo}/{i}"), s);
            }
        }
        if let Some(m) = json["terms"]["messages"].as_object() {
            for (k, s) in m {
                agregar(&mut v, nombre, format!("/terms/messages/{}", esc(k)), s);
            }
        }
    } else if nombre == "CommonEvents.json" {
        for (i, ev) in json.as_array().into_iter().flatten().enumerate() {
            comandos(&mut v, nombre, &format!("/{i}/list"), &ev["list"]);
        }
    } else if nombre == "Troops.json" {
        for (i, t) in json.as_array().into_iter().flatten().enumerate() {
            for (k, pg) in t["pages"].as_array().into_iter().flatten().enumerate() {
                comandos(&mut v, nombre, &format!("/{i}/pages/{k}/list"), &pg["list"]);
            }
        }
    } else if nombre.starts_with("Map") && nombre != "MapInfos.json" {
        agregar(&mut v, nombre, "/displayName".into(), &json["displayName"]);
        for (i, ev) in json["events"].as_array().into_iter().flatten().enumerate() {
            for (k, pg) in ev["pages"].as_array().into_iter().flatten().enumerate() {
                comandos(
                    &mut v,
                    nombre,
                    &format!("/events/{i}/pages/{k}/list"),
                    &pg["list"],
                );
            }
        }
    }
    v
}

/// Todos los textos del juego.
pub fn extraer(data: &Path) -> Result<Vec<Linea>, String> {
    let mut todo = Vec::new();
    let mut nombres: Vec<String> = fs::read_dir(data)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".json"))
        .collect();
    nombres.sort();
    for n in nombres {
        let texto = fs::read_to_string(data.join(&n)).map_err(|e| format!("{n}: {e}"))?;
        let json: Value = serde_json::from_str(texto.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("{n} no es JSON válido: {e}"))?;
        todo.extend(extraer_archivo(&n, &json));
    }
    Ok(todo)
}

/// Escribe las traducciones en un archivo. `buscar` devuelve la traducción de un texto.
pub fn reescribir(
    ruta: &Path,
    nombre: &str,
    buscar: &dyn Fn(&str) -> Option<String>,
) -> Result<usize, String> {
    let texto = fs::read_to_string(ruta).map_err(|e| e.to_string())?;
    let mut json: Value =
        serde_json::from_str(texto.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let lineas = extraer_archivo(nombre, &json);
    let mut n = 0;
    for l in lineas {
        if let Some(t) = buscar(&l.texto) {
            if let Some(v) = json.pointer_mut(&l.puntero) {
                *v = Value::String(t);
                n += 1;
            }
        }
    }
    if n > 0 {
        let tmp = ruta.with_extension("json.rextmp");
        fs::write(
            &tmp,
            serde_json::to_string(&json).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        fs::rename(&tmp, ruta).map_err(|e| e.to_string())?;
    }
    Ok(n)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn saca_dialogos_y_opciones() {
        let mapa = json!({"displayName": "Forest", "events": [null, {"pages": [{"list": [
            {"code": 101, "parameters": ["", 0, 0, 2, "Alice"]},
            {"code": 401, "parameters": ["Hello \\N[1]!"]},
            {"code": 102, "parameters": [["Yes", "No"], 1]},
            {"code": 401, "parameters": [""]},
            {"code": 0, "parameters": []}
        ]}]}]});
        let v = extraer_archivo("Map001.json", &mapa);
        let textos: Vec<&str> = v.iter().map(|l| l.texto.as_str()).collect();
        assert_eq!(textos, ["Forest", "Alice", "Hello \\N[1]!", "Yes", "No"]);
        assert_eq!(v[2].puntero, "/events/1/pages/0/list/1/parameters/0");
    }

    #[test]
    fn base_de_datos() {
        let items = json!([null, {"name": "Potion", "description": "Heals 50 HP"}]);
        assert_eq!(extraer_archivo("Items.json", &items).len(), 2);
    }
}
