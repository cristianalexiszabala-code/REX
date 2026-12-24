//! Textos de TyranoBuilder / TyranoScript (archivos .ks de data/scenario).
//!
//! Se traduce:
//! - cada línea de diálogo (las etiquetas como [l] [r] [p] [font …] se protegen solas);
//! - el texto que se ve de los botones y opciones: text="…" en [glink], [button], [ptext], [mtext];
//! - el nombre que se muestra de los personajes: jname="…" en [chara_new].
//! No se toca: etiquetas, comentarios (; y /* */), etiquetas de salto (*), los nombres de
//! hablante (#nombre, que el juego usa como clave) ni lo que va en [iscript]…[endscript] o
//! [html]…[endhtml]. Firmado: CAZU
use super::rpgmaker::Linea;
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

static ATRIB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)\[(glink|button|ptext|mtext|chara_new)\b[^\]]*?\b(text|jname)\s*=\s*"([^"]*)""#).unwrap()
});
/// Quita las etiquetas [..] respetando corchetes dentro (p. ej. [button x=&tf.x[1]]) y comillas.
/// Con una expresión regular simple, "[button x=&tf.x[1] …]" dejaba restos con letras y la
/// línea entera se mandaba a traducir (el juego se rompía). Igual que kag.rs del PC.
fn sin_etiquetas(s: &str) -> String {
    let (mut out, mut hondo, mut comilla) = (String::new(), 0u32, None);
    for c in s.chars() {
        if hondo == 0 {
            if c == '[' { hondo = 1 } else { out.push(c) }
        } else if let Some(q) = comilla {
            if c == q { comilla = None }
        } else if c == '"' || c == '\'' {
            comilla = Some(c);
        } else if c == '[' {
            hondo += 1;
        } else if c == ']' {
            hondo -= 1;
        }
    }
    out
}

/// data/scenario (también si el juego está en una subcarpeta).
pub fn carpeta_scenario(juego: &Path) -> Option<PathBuf> {
    let mut bases = vec![juego.to_path_buf()];
    if let Ok(rd) = fs::read_dir(juego) {
        bases.extend(rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()));
    }
    bases.into_iter().map(|b| b.join("data").join("scenario")).find(|p| {
        fs::read_dir(p).ok().is_some_and(|d| d.flatten().any(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(".ks")))
    })
}

pub fn es_scenario(p: &Path) -> bool {
    p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("scenario"))
}

fn tiene_letras(s: &str) -> bool {
    s.chars().any(|c| c.is_alphabetic())
}

/// Qué se traduce de un archivo .ks: (número de línea, qué parte, texto).
/// La parte es "L" (la línea entera) o "A<n>" (el n-ésimo atributo text/jname de la línea).
fn partes(texto: &str) -> Vec<(usize, String, String)> {
    let mut v = vec![];
    let mut en_script = false;
    let mut en_comentario = false;
    for (i, linea) in texto.lines().enumerate() {
        let t = linea.trim();
        let baja = t.to_lowercase();
        if en_comentario {
            if t.contains("*/") {
                en_comentario = false;
            }
            continue;
        }
        if en_script {
            if baja.starts_with("[endscript") || baja.starts_with("@endscript") || baja.starts_with("[endhtml") || baja.starts_with("@endhtml") {
                en_script = false;
            }
            continue;
        }
        if baja.starts_with("[iscript") || baja.starts_with("@iscript") || baja.starts_with("[html") || baja.starts_with("@html") {
            en_script = true;
            continue;
        }
        if t.starts_with("/*") {
            en_comentario = !t.contains("*/");
            continue;
        }
        if t.is_empty() || t.starts_with(';') || t.starts_with('*') || t.starts_with('#') {
            continue;
        }
        if t.starts_with('@') || t.starts_with('[') {
            // Línea de etiquetas: solo los atributos que se ven en pantalla…
            for (k, c) in ATRIB.captures_iter(t).enumerate() {
                if tiene_letras(&c[3]) {
                    v.push((i, format!("A{k}"), c[3].to_string()));
                }
            }
            // …salvo que, además de etiquetas, tenga texto (p. ej. "[font size=30]¡Hola![l]").
            if t.starts_with('@') || !tiene_letras(&sin_etiquetas(t)) {
                continue;
            }
        }
        v.push((i, "L".into(), t.to_string()));
    }
    v
}

pub fn extraer(dir: &Path) -> Result<Vec<Linea>, String> {
    let mut nombres: Vec<String> = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.to_lowercase().ends_with(".ks"))
        .collect();
    nombres.sort();
    let mut todo = vec![];
    for n in nombres {
        // Los .ks viejos en Shift-JIS se saltan (no se tocan) en vez de estropearlos.
        let Ok(texto) = fs::read_to_string(dir.join(&n)) else { continue };
        for (i, parte, t) in partes(texto.trim_start_matches('\u{feff}')) {
            todo.push(Linea { archivo: n.clone(), puntero: format!("{i}:{parte}"), texto: t, resto: Vec::new(), ancho: 0, hablante: None, cara: None, trozo: None, seccion: "" });
        }
    }
    Ok(todo)
}

pub fn reescribir(ruta: &Path, _nombre: &str, buscar: &dyn Fn(&str) -> Option<String>) -> Result<usize, String> {
    let Ok(original) = fs::read_to_string(ruta) else { return Ok(0) };
    let bom = original.starts_with('\u{feff}');
    let cuerpo = original.trim_start_matches('\u{feff}');
    let fin = if cuerpo.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lineas: Vec<String> = cuerpo.lines().map(String::from).collect();
    let mut n = 0;
    for (i, parte, texto) in partes(cuerpo) {
        let Some(nuevo) = buscar(&texto) else { continue };
        let linea = &lineas[i];
        let sangria = &linea[..linea.len() - linea.trim_start().len()];
        if parte == "L" {
            lineas[i] = format!("{sangria}{}", nuevo.replace('\n', " "));
            n += 1;
        } else if let Ok(k) = parte[1..].parse::<usize>() {
            // Cambia solo el valor del atributo k-ésimo; las comillas del texto nuevo se cambian por ' '.
            let limpio = nuevo.replace('"', "'").replace(['\n', ']'], " ");
            if let Some(c) = ATRIB.captures_iter(linea).nth(k) {
                let m = c.get(3).unwrap();
                let mut s = linea.clone();
                s.replace_range(m.range(), &limpio);
                lineas[i] = s;
                n += 1;
            }
        }
    }
    if n > 0 {
        let mut salida = lineas.join(fin);
        if cuerpo.ends_with('\n') {
            salida.push_str(fin);
        }
        if bom {
            salida.insert(0, '\u{feff}');
        }
        let tmp = ruta.with_extension("ks.rextmp");
        fs::write(&tmp, salida).map_err(|e| e.to_string())?;
        fs::rename(&tmp, ruta).map_err(|e| e.to_string())?;
    }
    Ok(n)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const KS: &str = "*start\n[cm]\n; comentario\n#akane\nHello there![l][r]\nHow are you?[p]\n[glink color=\"blue\" text=\"Go left\" target=*a]\n[chara_new name=\"akane\" jname=\"Akane\" storage=\"a.png\"]\n[iscript]\nf.x = \"no traducir\";\n[endscript]\n[font size=30]Big words[resetfont]\n@jump target=*b\n";

    #[test]
    fn corchetes_dentro_de_etiqueta() {
        let v: Vec<_> = partes("[button x=&tf.x[1] graphic=\"a.png\" target=*b]\n[font color=\"[x]\"]Hi[l]\n").into_iter().map(|p| p.2).collect();
        assert_eq!(v, ["[font color=\"[x]\"]Hi[l]"]);
    }

    #[test]
    fn saca_lo_que_se_ve() {
        let v: Vec<String> = partes(KS).into_iter().map(|x| x.2).collect();
        assert_eq!(v, ["Hello there![l][r]", "How are you?[p]", "Go left", "Akane", "[font size=30]Big words[resetfont]"]);
    }

    #[test]
    fn reescribe_sin_romper() {
        let d = std::env::temp_dir().join(format!("rex_ks_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let p = d.join("first.ks");
        fs::write(&p, KS).unwrap();
        let n = reescribir(&p, "first.ks", &|t| match t {
            "Hello there![l][r]" => Some("¡Hola![l][r]".into()),
            "Go left" => Some("Ir a la \"izquierda\"".into()),
            "Akane" => Some("Akane-chan".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(n, 3);
        let s = fs::read_to_string(&p).unwrap();
        assert!(s.contains("#akane\n¡Hola![l][r]\n"));
        assert!(s.contains("text=\"Ir a la 'izquierda'\" target=*a]"));
        assert!(s.contains("name=\"akane\" jname=\"Akane-chan\""));
        assert!(s.contains("f.x = \"no traducir\";"));
        assert_eq!(extraer(&d).unwrap().len(), 5);
        let _ = fs::remove_dir_all(&d);
    }
}
