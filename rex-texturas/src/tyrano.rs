//! TyranoScript: qué imágenes tiene, y la línea de index.html que carga las mejoradas.
use crate::imagen::Modo;
use crate::juego::{suelto, Textura};
use crate::rpa::recorrer;
use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::path::Path;

const PLUGIN: &str = include_str!("../../src-tauri/recursos/REX_Texturas_tyrano.js");
const JS: &str = "data/others/REX_Texturas_tyrano.js";
const LINEA: &str = "<script src=\"./data/others/REX_Texturas_tyrano.js\"></script><!--REX-TEXTURAS-->";

/// Las animadas (APNG, WebP) se dejan: al redibujarlas se quedarían quietas.
fn animada(p: &Path) -> bool {
    let mut b = vec![];
    let _ = fs::File::open(p).and_then(|f| f.take(64 << 10).read_to_end(&mut b));
    let trae = |m: &[u8]| b.windows(m.len()).any(|w| w == m);
    (b.starts_with(b"\x89PNG") && trae(b"acTL")) || (b.starts_with(b"RIFF") && trae(b"ANIM"))
}

pub(crate) fn texturas(raiz: &Path) -> Vec<Textura> {
    let mut v = vec![];
    for c in ["bgimage", "fgimage", "image"] {
        recorrer(raiz, &raiz.join("data").join(c), &mut |rel, p| {
            let m = rel.to_lowercase();
            if [".png", ".jpg", ".jpeg", ".webp"].iter().any(|e| m.ends_with(e)) && !animada(p) {
                v.push(Textura { clave: rel.to_string(), modo: Modo::Entera, fuente: suelto(p), tapada: false });
            }
        });
    }
    v
}

pub(crate) fn puesto(raiz: &Path) -> bool {
    fs::read_to_string(raiz.join("index.html")).is_ok_and(|t| t.contains(LINEA))
}

fn escribir_html(raiz: &Path, t: &str) -> Result<(), String> {
    let (html, tmp) = (raiz.join("index.html"), raiz.join("index.html.rextmp"));
    fs::write(&tmp, t).and_then(|_| fs::rename(&tmp, &html)).map_err(|e| e.to_string())
}

/// `hechas`: (clave, archivo hd).
pub(crate) fn poner(raiz: &Path, hechas: &[(&str, std::path::PathBuf)]) -> Result<(), String> {
    let t = fs::read_to_string(raiz.join("index.html")).map_err(|e| e.to_string())?;
    let fin = t.rfind("</body>").ok_or("No encuentro dónde poner las texturas en index.html")?;
    let lista: serde_json::Map<String, Value> = hechas.iter().filter_map(|(clave, hd)| {
        let (w, h) = image::image_dimensions(hd).ok()?;
        Some((clave.to_lowercase(), json!([format!("{clave}.webp"), w / 2, h / 2])))
    }).collect();
    let (a, b) = (PLUGIN.find("/*REX_LISTA*/").ok_or("plantilla")?, PLUGIN.find("/*FIN*/").ok_or("plantilla")?);
    fs::create_dir_all(raiz.join("data/others")).map_err(|e| e.to_string())?;
    fs::write(raiz.join(JS), format!("{}{}{}", &PLUGIN[..a], Value::Object(lista), &PLUGIN[b + 7..])).map_err(|e| e.to_string())?;
    if t.contains(LINEA) { return Ok(()); }
    escribir_html(raiz, &format!("{}{LINEA}\n{}", &t[..fin], &t[fin..]))
}

pub(crate) fn quitar(raiz: &Path) -> Result<(), String> {
    let t = fs::read_to_string(raiz.join("index.html")).map_err(|e| e.to_string())?;
    if t.contains(LINEA) {
        escribir_html(raiz, &t.replace(&format!("{LINEA}\n"), "").replace(LINEA, ""))?;
    }
    let js = raiz.join(JS);
    match fs::remove_file(&js) {
        Err(e) if js.exists() => return Err(format!("No pude quitar {}: {e}. Cierra el juego e inténtalo de nuevo.", js.display())),
        _ => {}
    }
    // Solo se va si quedó vacía.
    let _ = fs::remove_dir(raiz.join("data/others"));
    Ok(())
}
