//! Juegos de AliceSoft (System 4: Evenicle, Rance 01/02/VI…) en el teléfono con xsystem4 (GPL-2.0+)
//! compilado para el navegador. Igual que Kirikiri: la página pide el juego a trozos.
//! - Rance 03, Rance X y los posteriores usan otra versión del motor que xsystem4 aún no corre.
//! Firmado: CAZU
use serde_json::{json, Value};
use std::fs;
use std::path::Path;

pub const MOTOR: &str = "alicesoft";

/// El .ini con el que arranca el juego (System40.ini o AliceStart.ini).
pub fn ini(raiz: &Path) -> Option<String> {
    let nombres: Vec<String> = fs::read_dir(raiz).ok()?.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    ["system40.ini", "alicestart.ini"].iter().find_map(|n| nombres.iter().find(|x| x.eq_ignore_ascii_case(n)).cloned())
}

/// Versión del .ain: xsystem4 corre hasta la 11; de ahí en adelante no.
fn version_ain(raiz: &Path) -> Option<i32> {
    let j = crate::traduccion::alicesoft::detectar(raiz)?;
    crate::traduccion::alicesoft::Ain::leer(&j.raiz.join(&j.ain)).ok().map(|a| a.version())
}

/// Aviso para los juegos que el motor todavía no puede correr.
pub fn no_corre(raiz: &Path) -> Option<String> {
    version_ain(raiz).filter(|v| *v > 11).map(|_| "Este juego de AliceSoft es de los nuevos (como Rance 03 o Rance X) y el motor libre del teléfono todavía no los corre. Juégalo desde tu PC con «Jugar aquí».".into())
}

/// Lo que ve el motor en /juego: todo menos las partidas (van aparte) y lo de REX.
pub fn datos(raiz: &Path) -> Value {
    json!({ "archivos": crate::kirikiri::archivos(raiz), "ini": ini(raiz).unwrap_or_default() })
}

/// La página va dentro de la app (así se arregla sin bajar el módulo otra vez).
pub fn propio(rel: &str) -> Option<&'static str> {
    Some(match rel {
        "index.html" => include_str!("../../../modulos/alicesoft/index.html"),
        "rex/perezoso.js" => crate::kirikiri::PEREZOSO,
        _ => return None,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn se_reconoce_y_no_ofrece_las_partidas() {
        let d = std::env::temp_dir().join(format!("rex_alice_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("SaveData/rex_copias")).unwrap();
        fs::write(d.join("AliceStart.ini"), "CodeName = \"J.ain\"\n").unwrap();
        fs::write(d.join("J.ain"), "x").unwrap();
        fs::write(d.join("Alice.exe"), "MZ").unwrap();
        fs::write(d.join("SaveData/Save001.asd"), "x").unwrap();
        assert_eq!(crate::juegos::detectar(&d).unwrap().0, MOTOR);
        let v = datos(&d);
        assert_eq!(v["ini"], "AliceStart.ini");
        assert_eq!(v["archivos"].as_array().unwrap().len(), 2);
        assert!(crate::intercambio::es_partida(MOTOR, "SaveData/Save001.asd"));
        assert!(!crate::intercambio::es_partida(MOTOR, "SaveData/rex_copias/Save001.asd") && !crate::intercambio::es_partida(MOTOR, "J.ain"));
        let _ = fs::remove_dir_all(&d);
    }
}
