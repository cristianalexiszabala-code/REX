//! Novelas visuales Kirikiri / KAG en el teléfono con Kirikiri SDL2 (MIT) compilado para el navegador.
//!
//! - El motor (unos 5 MB comprimido, con fuente japonesa) es un módulo que se baja una vez.
//! - El juego no se copia ni se empaqueta: la página (modulos/kirikiri/index.html) pide a trozos
//!   lo que el motor lee, así un data.xp3 de 2 GB no pasa por la memoria.
//! - `rex/` es la capa que corre antes del juego y pone lo que Kirikiri 2 traía y Z/SDL2 no.
//! - Los .xp3 cifrados por la empresa (cada juego tiene su llave) no se pueden abrir aquí.
//! Firmado: CAZU
use crate::traduccion::{kag, xp3};
use serde_json::{json, Value};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

pub const MOTOR: &str = "kirikiri";

/// Lo que se le pasa al motor para arrancar: "data.xp3", otro .xp3, "data/" o "" (guiones sueltos).
pub fn inicio(raiz: &Path) -> Option<String> {
    let nombres: Vec<String> = fs::read_dir(raiz).ok()?.flatten().filter(|e| e.path().is_file()).map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    let ci = |n: &str| nombres.iter().find(|x| x.eq_ignore_ascii_case(n)).cloned();
    if let Some(d) = ci("data.xp3") {
        return Some(d);
    }
    if raiz.join("data/startup.tjs").is_file() {
        return Some("data/".into());
    }
    if ci("startup.tjs").is_some() {
        return Some(String::new());
    }
    let mut xp3: Vec<String> = nombres.into_iter().filter(|n| n.to_lowercase().ends_with(".xp3")).collect();
    xp3.sort();
    // Sin data.xp3: el que trae startup.tjs; si ninguno, el primero (el motor dirá qué falta).
    let con = xp3.iter().find(|n| arranque(&raiz.join(n)).is_some()).cloned();
    con.or_else(|| xp3.into_iter().next())
}

/// startup.tjs tal como está dentro del .xp3.
fn arranque(xp3: &Path) -> Option<Vec<u8>> {
    let mut x = xp3::Xp3::abrir(xp3).ok()?;
    let i = x.entradas.iter().position(|e| e.nombre.replace('\\', "/").eq_ignore_ascii_case("startup.tjs"))?;
    Some(x.leer(i).unwrap_or_default())
}

/// ¿El juego viene cifrado? Se mira su primer guion: si no es texto ni TJS compilado, sí.
/// (La marca «protegido» del .xp3 no sirve: muchos la ponen sin cifrar nada.)
pub fn cifrado(raiz: &Path) -> bool {
    let Some(i) = inicio(raiz).filter(|i| i.to_lowercase().ends_with(".xp3")) else { return false };
    let Some(b) = arranque(&raiz.join(i)) else { return false };
    if b.is_empty() || b.starts_with(b"TJS2") {
        return b.is_empty();
    }
    !kag::decodificar(&b).is_some_and(|t| t.chars().filter(|c| c.is_control() && !c.is_whitespace()).count() * 50 <= t.chars().count() && t.contains(['(', '{', ';']))
}

pub const CIFRADO: &str = "Este juego Kirikiri trae sus archivos cifrados con una llave propia y no puede abrirse en el teléfono. Juégalo desde tu PC con «Jugar aquí».";

/// Lo que ve el motor en /juego: todo menos las partidas (van aparte) y lo de REX.
pub fn datos(raiz: &Path) -> Value {
    json!({ "archivos": archivos(raiz), "inicio": inicio(raiz).unwrap_or_default() })
}

/// Archivos del juego para el motor (también los de AliceSoft): sin partidas, programas ni cosas de REX.
pub fn archivos(raiz: &Path) -> Vec<Value> {
    crate::intercambio::listar_todo(raiz)
        .into_iter()
        .filter(|a| {
            let b = a.r.to_lowercase();
            !b.starts_with("savedata/") && !b.starts_with("rex_") && !b.split('/').any(|p| p.starts_with(".rex")) && !b.ends_with(".exe") && !b.ends_with(".dll")
        })
        .map(|a| json!({ "r": a.r, "b": a.b }))
        .collect()
}

/// Bytes `ini-fin` de un archivo con un 0 delante: el navegador los lee como texto y, si el trozo
/// empezara por una marca UTF-8/UTF-16, se la comería.
pub fn trozo(p: &Path, rango: &str) -> Option<Vec<u8>> {
    let (a, b) = rango.split_once('-')?;
    let (a, b): (u64, u64) = (a.parse().ok()?, b.parse().ok()?);
    let n = b.checked_sub(a)?.checked_add(1).filter(|n| *n <= 4 << 20)?;
    let mut f = fs::File::open(p).ok()?;
    f.seek(SeekFrom::Start(a)).ok()?;
    let mut v = Vec::with_capacity(n as usize + 1);
    v.push(0);
    f.take(n).read_to_end(&mut v).ok()?;
    Some(v)
}

/// Lectura por trozos y toque de dos dedos, comunes a los motores compilados.
pub const PEREZOSO: &str = include_str!("../../../modulos/comun/perezoso.js");

/// Archivos de la capa de REX que van dentro de la app (así se arreglan sin bajar el módulo otra vez).
pub fn propio(rel: &str) -> Option<&'static str> {
    Some(match rel {
        "index.html" => include_str!("../../../modulos/kirikiri/index.html"),
        "rex/perezoso.js" => PEREZOSO,
        "rex/antes.tjs" => include_str!("../../../modulos/kirikiri/rex/antes.tjs"),
        "rex/tras/yesnodialog.tjs" => include_str!("../../../modulos/kirikiri/rex/tras/yesnodialog.tjs"),
        _ => return None,
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn arranque_cifrado_y_trozos() {
        let d = std::env::temp_dir().join(format!("rex_krkr_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let guion = b"Scripts.execStorage(\"system/Initialize.tjs\");\r\n".to_vec();
        xp3::escribir(&d.join("data.xp3"), &[("startup.tjs".into(), guion.clone())]).unwrap();
        fs::create_dir_all(d.join("savedata")).unwrap();
        fs::write(d.join("savedata/data1.kdt"), "x").unwrap();
        fs::write(d.join("juego.exe"), "MZ").unwrap();
        assert_eq!(inicio(&d).as_deref(), Some("data.xp3"));
        assert!(!cifrado(&d));
        assert_eq!(datos(&d)["archivos"].as_array().unwrap().len(), 1);
        xp3::escribir(&d.join("data.xp3"), &[("startup.tjs".into(), guion.iter().map(|b| b ^ 0x9D).collect())]).unwrap();
        assert!(cifrado(&d));
        fs::remove_file(d.join("data.xp3")).unwrap();
        fs::create_dir_all(d.join("data")).unwrap();
        fs::write(d.join("data/startup.tjs"), b"\xef\xbb\xbfhola").unwrap();
        assert_eq!(inicio(&d).as_deref(), Some("data/"));
        assert_eq!(trozo(&d.join("data/startup.tjs"), "0-3").unwrap(), b"\0\xef\xbb\xbfh");
        assert!(trozo(&d.join("data/startup.tjs"), "5-1").is_none());
        let _ = fs::remove_dir_all(&d);
    }
}
