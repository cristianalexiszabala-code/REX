//! La sinopsis de la ficha: la que trae el propio juego, la que escribió la persona o, si ella lo
//! permite, la de Steam, Wikipedia o VNDB. De internet solo se acepta un juego con el MISMO nombre:
//! es mejor quedarse sin sinopsis que mostrar la de otro. Firmado: CAZU
use crate::juegos::{self, JuegoLocal};
use crate::play::aparte;
use crate::sinopsis_red::{en_internet, idioma_de, limpiar, poner, re, todas, Sinopsis, TOPE};
use regex::Regex;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::Duration;
use tauri::{AppHandle, Manager};

/* ---------------- la que trae el juego ---------------- */

/// `gui.about` de Ren'Py: `_p("""…""")` o una cadena normal.
fn acerca_de(guion: &str) -> Option<String> {
    static LARGA: LazyLock<Regex> = LazyLock::new(|| re(r#"(?ms)^\s*define\s+gui\.about\s*=\s*_?p?\(?\s*(?:"""(.*?)"""|'''(.*?)''')"#));
    static CORTA: LazyLock<Regex> = LazyLock::new(|| re(r#"(?m)^\s*define\s+gui\.about\s*=\s*_?p?\(?\s*"((?:[^"\\\n]|\\.)*)""#));
    static MARCAS: LazyLock<Regex> = LazyLock::new(|| re(r"\{[^{}\n]*\}"));
    let t = match LARGA.captures(guion) {
        // Como _p(): los renglones seguidos son un párrafo; una línea vacía lo separa.
        Some(c) => c.get(1).or(c.get(2))?.as_str().replace('\r', "").split("\n\n").map(|p| p.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("\n\n"),
        None => CORTA.captures(guion)?[1].to_string(),
    };
    Some(MARCAS.replace_all(&t.replace("\\n", "\n").replace("\\\"", "\"").replace("\\'", "'"), "").into_owned())
}

fn descripcion_html(html: &str) -> Option<String> {
    static META: LazyLock<Regex> = LazyLock::new(|| re(r"(?is)<meta\s[^>]*>"));
    static QUE: LazyLock<Regex> = LazyLock::new(|| re(r#"(?i)(?:name|property)\s*=\s*["'](?:og:)?description["']"#));
    static TEXTO: LazyLock<Regex> = LazyLock::new(|| re(r#"(?is)content\s*=\s*(?:"([^"]*)"|'([^']*)')"#));
    let m = META.find_iter(html).find(|m| QUE.is_match(m.as_str()))?;
    let c = TEXTO.captures(m.as_str())?;
    Some(c.get(1).or(c.get(2))?.as_str().to_string())
}

/// Lee un texto suelto sin tragarse un archivo enorme.
fn texto_de(p: &Path) -> Option<String> {
    (fs::metadata(p).ok()?.len() < 2 << 20).then(|| fs::read(p).ok()).flatten().map(|b| String::from_utf8_lossy(&b).into_owned())
}

pub fn del_juego(j: &JuegoLocal) -> Option<Sinopsis> {
    let (raiz, web) = (Path::new(&j.carpeta), Path::new(&j.web));
    let t = match j.motor.as_str() {
        "renpy" => ["game/options.rpy", "game/gui.rpy"].iter().find_map(|a| acerca_de(&texto_de(&web.join(a)).or_else(|| texto_de(&raiz.join(a)))?)).or_else(|| {
            let m = crate::renpy::en_rpa(web).0;
            ["options.rpy", "gui.rpy"].iter().find_map(|a| {
                let f = m.get(*a).filter(|f| f.tam() < 2 << 20)?;
                acerca_de(&String::from_utf8_lossy(&f.todo().ok()?))
            })
        }),
        "rpgmaker-mv" | "rpgmaker-mz" | "tyrano" | "html" | "unity" => [web, raiz].iter().find_map(|d| {
            let v: Value = serde_json::from_str(texto_de(&d.join("package.json"))?.trim_start_matches('\u{feff}')).ok()?;
            v["description"].as_str().map(str::to_string).filter(|t| t.chars().count() >= 40)
        }).or_else(|| descripcion_html(&texto_de(&web.join("index.html"))?)),
        _ => None,
    }?;
    // Una frase suelta («Hecho por X») o la descripción de fábrica no es una sinopsis.
    let t = limpiar(&t);
    (t.chars().count() >= 40 && !t.contains("NW.js")).then(|| Sinopsis::nueva(t, "juego", String::new()))
}

/* ---------------- guardado y comandos ---------------- */

fn archivo(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("sinopsis.json"))
}

/// La guardada o la que trae el juego. `id`: el del juego importado (nada en consolas).
#[tauri::command]
pub async fn sinopsis_leer(app: AppHandle, clave: String, id: Option<String>) -> Result<Option<Sinopsis>, String> {
    let p = archivo(&app)?;
    let j = id.map(|id| juegos::leer_meta(&juegos::dir_juegos(&app)?, &id)).transpose()?;
    aparte(move || Ok(todas(&p).remove(&clave).or_else(|| del_juego(&j?)).map(|mut s| {
        s.idioma = idioma_de(&s.texto).into();
        s
    }))).await
}

/// Busca en internet por el nombre y la guarda. null = ningún sitio tiene un juego con ese nombre.
#[tauri::command]
pub async fn sinopsis_buscar(app: AppHandle, clave: String, nombre: String, consola: String, idioma: String, solo_suyo: Option<bool>) -> Result<Option<Sinopsis>, String> {
    let p = archivo(&app)?;
    let Some((s, firme)) = en_internet(&nombre, &consola, &idioma).await? else { return Ok(None) };
    // El juego ya trae una en otro idioma: solo interesa si esta está en el de la persona.
    if solo_suyo == Some(true) && s.idioma != idioma {
        return Ok(None);
    }
    if !firme {
        return Ok(Some(s));
    }
    aparte(move || poner(&p, &clave, Some(s), false, rex_ps1::partidas::escribir)).await
}

/// La que escribe la persona. Vacía = se quita.
#[tauri::command]
pub async fn sinopsis_guardar(app: AppHandle, clave: String, texto: String) -> Result<Option<Sinopsis>, String> {
    let p = archivo(&app)?;
    let t: String = texto.trim().chars().take(TOPE).collect();
    let s = (!t.is_empty()).then(|| Sinopsis::nueva(t, "mia", String::new()));
    aparte(move || poner(&p, &clave, s, true, rex_ps1::partidas::escribir)).await
}

/// Traduce los trozos con el traductor que la persona ya configuró en «Traducir».
#[tauri::command]
pub async fn sinopsis_trozos(cfg: crate::traduccion::proveedores::Config, origen: String, destino: String, textos: Vec<String>) -> Result<Vec<String>, String> {
    use crate::traduccion::proveedores::{traducir, Fallo};
    if textos.len() > 60 || textos.iter().map(String::len).sum::<usize>() > 4 * TOPE {
        return Err("Demasiado texto".into());
    }
    let c = reqwest::Client::builder().timeout(Duration::from_secs(60)).build().map_err(|e| e.to_string())?;
    let m: BTreeMap<String, String> = textos.iter().enumerate().map(|(i, t)| (format!("{i:03}"), t.clone())).collect();
    match traducir(&c, &cfg, &origen, &destino, &m).await {
        // Si falta un trozo no se guarda una mezcla de dos idiomas.
        Ok(r) => m.keys().map(|k| r.get(k).filter(|t| !t.trim().is_empty()).cloned().ok_or_else(|| "La traducción llegó incompleta".to_string())).collect(),
        Err(Fallo::Grave(e) | Fallo::Leve(e) | Fallo::Rota(e)) => Err(e),
        Err(_) => Err("El traductor está ocupado; inténtalo en un momento".into()),
    }
}

/// Guarda la sinopsis ya traducida, con su fuente de siempre.
#[tauri::command]
pub async fn sinopsis_traducida(app: AppHandle, clave: String, mut sinopsis: Sinopsis) -> Result<Option<Sinopsis>, String> {
    let p = archivo(&app)?;
    sinopsis.texto = sinopsis.texto.trim().chars().take(2 * TOPE).collect();
    if sinopsis.texto.is_empty() || !["juego", "Steam", "Wikipedia", "VNDB"].contains(&sinopsis.fuente.as_str()) {
        return Err("Sinopsis no válida".into());
    }
    sinopsis.traducida = true;
    sinopsis.idioma = idioma_de(&sinopsis.texto).into();
    aparte(move || poner(&p, &clave, Some(sinopsis), false, rex_ps1::partidas::escribir)).await
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_del_juego() {
        let t = "define config.name = _(\"X\")\ndefine gui.about = _p(\"\"\"\nUna chica {b}despierta{/b} en una\nciudad vacía y busca a su hermano.\n\nHecho en Ren'Py.\n\"\"\")\n";
        assert_eq!(acerca_de(t).unwrap(), "Una chica despierta en una ciudad vacía y busca a su hermano.\n\nHecho en Ren'Py.");
        assert_eq!(acerca_de("define gui.about = _p(\"\"\"\n\"\"\")\n").unwrap(), "");
        assert_eq!(acerca_de("define gui.about = _(\"Hola \\\"tú\\\"\")").unwrap(), "Hola \"tú\"");
        assert_eq!(descripcion_html("<meta charset=x><meta content='Un juego de l\u{f3}gica' name=\"description\">").unwrap(), "Un juego de lógica");
        assert_eq!(limpiar("a &amp;lt; b<br>  c   d\n\n\n\ne < 3"), "a &lt; b\nc d\n\ne < 3");
        assert!(limpiar(&"ñandú. ".repeat(900)).chars().count() <= TOPE + 1);
    }
}
