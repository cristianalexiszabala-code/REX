//! js/plugins.js de RPG Maker MV/MZ: sumar el ajuste de REX y cambiar los textos de los plugins.
use crate::{Plugin, TextoPlugin};
use serde_json::Value;

/// Recorre un parámetro. Los de tipo lista o estructura vienen como JSON dentro de un texto.
pub fn recorrer(v: &mut Value, clave: &str, ruta: &str, f: &mut dyn FnMut(&str, &str, &str) -> Option<String>) -> bool {
    match v {
        Value::String(s) => {
            if s.starts_with(['[', '{', '"']) {
                if let Ok(mut dentro) = serde_json::from_str::<Value>(s) {
                    if recorrer(&mut dentro, clave, ruta, f) {
                        *s = dentro.to_string();
                        return true;
                    }
                    return false;
                }
            }
            match f(clave, ruta, s) {
                Some(t) if &t != s => {
                    *s = t;
                    true
                }
                _ => false,
            }
        }
        Value::Array(a) => a.iter_mut().enumerate().fold(false, |c, (i, x)| recorrer(x, clave, &format!("{ruta}/{i}"), f) | c),
        Value::Object(o) => o.iter_mut().fold(false, |c, (k, x)| recorrer(x, k, &format!("{ruta}/{k}"), f) | c),
        _ => false,
    }
}

pub(crate) fn lista(t: &str) -> Option<(usize, usize, Vec<Value>)> {
    let (i, f) = (t.find('[')?, t.rfind(']')?);
    Some((i, f, serde_json::from_str(t.get(i..=f)?).ok()?))
}

/// Cambia cada texto por su pareja (`volver`: del traducido al original). Lo que no coincida no se toca.
fn cambiar(l: &mut [Value], textos: &[TextoPlugin], volver: bool) -> bool {
    let mut hubo = false;
    for p in l {
        let nombre = p["name"].as_str().unwrap_or("").to_string();
        let suyos: Vec<_> = textos.iter().filter(|c| c.plugin == nombre).collect();
        if suyos.is_empty() { continue; }
        hubo |= recorrer(&mut p["parameters"], "", "", &mut |_, ruta, s| {
            suyos.iter().find_map(|c| {
                let (de, a) = if volver { (&c.nuevo, &c.original) } else { (&c.original, &c.nuevo) };
                (c.ruta == ruta && de == s).then(|| a.clone())
            })
        });
    }
    hubo
}

fn escribir(t: &str, i: usize, f: usize, l: &[Value]) -> String {
    let cuerpo = l.iter().map(|v| v.to_string()).collect::<Vec<_>>().join(",\n");
    format!("{}[\n{cuerpo}\n{}", &t[..i], &t[f..])
}

pub fn poner(t: &str, p: &Plugin) -> Option<String> {
    let (i, f, mut l) = lista(t)?;
    let hubo = cambiar(&mut l, &p.textos, false);
    let esta = l.iter().any(|v| v["name"] == p.nombre.as_str());
    if !hubo && esta { return None; }
    if !esta { l.push(p.entrada.clone()); }
    if hubo { return Some(escribir(t, i, f, &l)); }
    // Sin textos que cambiar, el resto del archivo queda tal cual.
    let antes = t[..f].trim_end();
    let coma = if l.len() == 1 { "" } else { "," };
    let n = format!("{antes}{coma}\n{}\n{}", serde_json::to_string(&p.entrada).ok()?, &t[f..]);
    lista(&n).filter(|x| x.2.len() == l.len()).map(|_| n)
}

/// Quita solo lo del parche de un plugins.js que otro cambió después.
pub fn quitar(t: &str, p: &Plugin) -> Option<String> {
    let (i, f, mut l) = lista(t)?;
    let n = l.len();
    l.retain(|v| v["name"] != p.nombre.as_str());
    let hubo = cambiar(&mut l, &p.textos, true);
    (hubo || l.len() != n).then(|| escribir(t, i, f, &l))
}
