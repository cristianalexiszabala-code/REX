//! Pistas para traducir mejor (CAZU, v0.36):
//! - Glosario del juego: nombres de personajes, objetos, habilidades… se traducen primero y
//!   luego se usan siempre igual en los diálogos. El usuario puede fijar los suyos en
//!   `rex_glosario.txt` (una línea por término: `original = traducción`) en la carpeta del juego.
//! - Contexto: qué es cada línea (diálogo, nombre de objeto…), quién habla y la frase anterior.

use super::proteccion::Protegido;
use super::rpgmaker::{ancho_visible, Linea};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Campos de la base de datos que son nombres (van al glosario).
const NOMBRES: &[&str] = &[
    "Actors.json", "Classes.json", "Items.json", "Weapons.json", "Armors.json", "Skills.json",
    "States.json", "Enemies.json",
];

/// Archivo opcional del usuario con sus propias traducciones fijas.
pub const ARCHIVO_USUARIO: &str = "rex_glosario.txt";

fn campo(puntero: &str) -> &str {
    puntero.rsplit('/').next().unwrap_or("")
}

/// ¿Es un nombre corto que vale la pena fijar?
pub(super) fn nombre_corto(t: &str) -> bool {
    let t = t.trim();
    !t.contains('\n')
        && t.chars().filter(|c| c.is_alphabetic()).count() >= 2
        && ancho_visible(t) <= 24
        && !super::proteccion::CODIGOS.is_match(t)
}

/// Términos del glosario automático, sin repetir y en orden de aparición.
pub fn terminos(lineas: &[Linea]) -> Vec<String> {
    let mut vistos = HashSet::new();
    lineas
        .iter()
        .flat_map(|l| {
            let db = NOMBRES.contains(&l.archivo.as_str())
                && l.puntero.matches('/').count() == 2
                && matches!(campo(&l.puntero), "name" | "nickname");
            // Nombre de quien habla (MZ, comando 101).
            let hablante = l.puntero.ends_with("/parameters/4");
            let propio = ((db || hablante) && nombre_corto(&l.texto)).then_some(l.texto.as_str());
            // Quien habla, cuando va escrito en el propio diálogo (\\n<…>, 【…】).
            let quien = l.hablante.as_deref().filter(|n| nombre_corto(n));
            [propio, quien].into_iter().flatten()
        })
        .map(|t| t.trim().to_string())
        .filter(|t| vistos.insert(t.clone()))
        .collect()
}

/// Lee `rex_glosario.txt` de la carpeta del juego (si existe). Líneas con `#` son comentarios.
pub fn de_usuario(carpeta: &Path) -> Vec<(String, String)> {
    let Ok(texto) = std::fs::read_to_string(carpeta.join(ARCHIVO_USUARIO)) else {
        return Vec::new();
    };
    texto
        .trim_start_matches('\u{feff}')
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(o, t)| (o.trim().to_string(), t.trim().to_string()))
        .filter(|(o, t)| !o.is_empty() && !t.is_empty())
        .collect()
}

/// Todo lo que REX sabe de un juego para ayudar al traductor.
#[derive(Default)]
pub struct DelJuego {
    /// Nombres que se traducen primero y luego se respetan.
    pub terminos: Vec<String>,
    /// Traducciones fijas del usuario (rex_glosario.txt).
    pub usuario: Vec<(String, String)>,
    /// Texto original → qué es, quién habla, frase anterior.
    pub contexto: HashMap<String, String>,
}

impl DelJuego {
    pub fn de_lineas(lineas: &[Linea], carpeta: &Path) -> Self {
        DelJuego {
            terminos: terminos(lineas),
            usuario: de_usuario(carpeta),
            contexto: contextos(lineas),
        }
    }
}

/// Pares original → traducción, del más largo al más corto (así «Espada de fuego» gana a «Espada»).
#[derive(Default, Clone)]
pub struct Glosario {
    pares: Vec<(String, String)>,
}

impl Glosario {
    /// El primero que aparece gana (pon primero los del usuario).
    pub fn nuevo(pares: impl IntoIterator<Item = (String, String)>) -> Self {
        let mut vistos = HashSet::new();
        let mut pares: Vec<(String, String)> =
            pares.into_iter().filter(|(o, _)| vistos.insert(o.clone())).collect();
        pares.sort_by_key(|(o, _)| std::cmp::Reverse(o.chars().count()));
        Glosario { pares }
    }

    pub fn exacto(&self, texto: &str) -> Option<&str> {
        let t = texto.trim();
        self.pares.iter().find(|(o, _)| o == t).map(|(_, d)| d.as_str())
    }

    /// Términos que aparecen dentro de `texto` (no cuenta si el texto ES el término).
    pub fn para<'a>(&'a self, texto: &str) -> Vec<(&'a str, &'a str)> {
        self.pares
            .iter()
            .filter(|(o, _)| o != texto.trim() && !posiciones(texto, o).is_empty())
            .map(|(o, d)| (o.as_str(), d.as_str()))
            .collect()
    }

    /// Para traductores sin IA: cambia cada término por una marca ⟦n⟧ que vuelve ya traducida.
    pub fn marcar(&self, pr: &mut Protegido) {
        for (o, d) in &self.pares {
            if o == pr.texto.trim() {
                continue;
            }
            let pos = posiciones(&pr.texto, o);
            for (a, b) in pos.into_iter().rev() {
                pr.texto.replace_range(a..b, &format!("⟦{}⟧", pr.codigos.len()));
                pr.codigos.push(d.clone());
            }
        }
    }
}

/// Letras que se escriben sin espacios (japonés, chino): ahí no se exige borde de palabra.
fn sin_espacios(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x9FFF | 0xAC00..=0xD7A3 | 0xFF66..=0xFF9F)
}

/// Dónde aparece `t` en `s` como palabra entera (o en cualquier sitio si es japonés/chino).
fn posiciones(s: &str, t: &str) -> Vec<(usize, usize)> {
    if t.chars().count() < 2 {
        return Vec::new();
    }
    let cjk = t.chars().any(sin_espacios);
    let mut v = Vec::new();
    let mut desde = 0;
    while let Some(i) = s[desde..].find(t) {
        let (a, b) = (desde + i, desde + i + t.len());
        let antes = s[..a].chars().last();
        let despues = s[b..].chars().next();
        let borde = |c: Option<char>| c.map_or(true, |c| !c.is_alphanumeric());
        if cjk || (borde(antes) && borde(despues)) {
            v.push((a, b));
        }
        desde = b;
    }
    v
}

/// Qué es una línea, según su archivo y su dirección en el JSON.
fn tipo(l: &Linea) -> Option<String> {
    let c = campo(&l.puntero);
    if l.trozo.is_some() && l.hablante.as_deref() == Some(l.texto.as_str()) {
        return Some("speaker name".into());
    }
    if let Some(i) = l.puntero.rfind("/list/") {
        let resto = &l.puntero[i + 6..];
        let p = resto.split_once("/parameters").map(|(_, p)| p).unwrap_or("");
        return Some(
            match p {
                "/0" => "dialogue",
                "/4" => "speaker name",
                _ => "menu choice",
            }
            .into(),
        );
    }
    let cosa = match l.archivo.as_str() {
        "Actors.json" => "character",
        "Classes.json" => "class",
        "Items.json" => "item",
        "Weapons.json" => "weapon",
        "Armors.json" => "armor",
        "Skills.json" => "skill",
        "States.json" => "status effect",
        "Enemies.json" => "enemy",
        "System.json" => return Some("game menu/system term".into()),
        a if a.starts_with("Map") && c == "displayName" => return Some("map name".into()),
        _ => return None,
    };
    let que = match c {
        "name" => "name",
        "nickname" => "title",
        "profile" => "biography",
        "description" | "note" => "description",
        _ => "battle message",
    };
    Some(format!("{cosa} {que}"))
}

/// Índice del comando de evento en su lista: «…/list/12/parameters/0» → («…/list», 12).
fn en_lista(p: &str) -> Option<(&str, usize)> {
    let i = p.rfind("/list/")?;
    let n = p[i + 6..].split('/').next()?.parse().ok()?;
    Some((&p[..i + 5], n))
}

fn recortar(t: &str, n: usize) -> String {
    let t = t.replace('\n', " ");
    if t.chars().count() <= n {
        t
    } else {
        format!("{}…", t.chars().take(n).collect::<String>())
    }
}

/// Contexto de cada texto (la primera vez que aparece): tipo, quién habla y frase anterior.
pub fn contextos(lineas: &[Linea]) -> HashMap<String, String> {
    let mut v: HashMap<String, String> = HashMap::new();
    let mut anterior: Option<&Linea> = None;
    for l in lineas {
        let Some(mut c) = tipo(l) else {
            anterior = None;
            continue;
        };
        if c == "dialogue" {
            if let Some(q) = &l.hablante {
                c.push_str(&format!("; speaker: {q}"));
            }
            if let Some((lista, _)) = en_lista(&l.puntero) {
                let misma = anterior.filter(|a| {
                    a.archivo == l.archivo && en_lista(&a.puntero).map(|x| x.0) == Some(lista)
                });
                if let Some(a) = misma {
                    c.push_str(&format!("; previous line: «{}»", recortar(&a.texto, 90)));
                }
            }
            anterior = Some(l);
        }
        v.entry(l.texto.clone()).or_insert(c);
    }
    v
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use super::super::{proteccion, rpgmaker};
    use serde_json::json;

    fn lineas() -> Vec<Linea> {
        let mut v = rpgmaker::extraer_archivo(
            "Actors.json",
            &json!([null, {"name": "Harold", "nickname": "", "profile": "A brave knight."}]),
        );
        v.extend(rpgmaker::extraer_archivo(
            "Items.json",
            &json!([null, {"name": "Potion", "description": "Restores 50 HP."}]),
        ));
        v.extend(rpgmaker::extraer_archivo(
            "Map001.json",
            &json!({"displayName": "", "events": [null, {"pages": [{"list": [
                {"code": 101, "parameters": ["", 0, 0, 2, "Harold"]},
                {"code": 401, "parameters": ["Take this Potion."]},
                {"code": 101, "parameters": ["", 0, 0, 2, "Harold"]},
                {"code": 401, "parameters": ["Potions are rare, Harold knows."]}
            ]}]}]}),
        ));
        v
    }

    #[test]
    fn saca_terminos_y_contexto() {
        let l = lineas();
        assert_eq!(terminos(&l), vec!["Harold", "Potion"]);
        let c = contextos(&l);
        assert_eq!(c["Potion"], "item name");
        assert_eq!(c["Take this Potion."], "dialogue; speaker: Harold");
        assert!(c["Potions are rare, Harold knows."].contains("previous line: «Take this Potion.»"));
    }

    #[test]
    fn glosario_marca_palabras_enteras() {
        let g = Glosario::nuevo([
            ("Potion".to_string(), "Poción".to_string()),
            ("Harold".into(), "Haroldo".into()),
        ]);
        let t = "Potions are rare, \\C[2]Harold\\C[0]: use a Potion.";
        assert_eq!(g.para(t).len(), 2);
        assert!(g.para("Potion").is_empty());
        let mut pr = proteccion::proteger(t);
        g.marcar(&mut pr);
        // «Potions» no se toca (no es la palabra entera).
        assert!(pr.texto.starts_with("Potions are rare"));
        let vuelta = proteccion::restaurar(&pr.texto, &pr.codigos).unwrap();
        assert_eq!(vuelta, "Potions are rare, \\C[2]Haroldo\\C[0]: use a Poción.");
        let ja = Glosario::nuevo([("ポーション".to_string(), "Poción".to_string())]);
        assert_eq!(ja.para("ポーションを使った").len(), 1);
    }

    #[test]
    fn lee_glosario_del_usuario() {
        let d = std::env::temp_dir().join(format!("rex_glos_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(ARCHIVO_USUARIO), "# mío\nHarold = Haroldo\nmal\n = x\n").unwrap();
        assert_eq!(de_usuario(&d), vec![("Harold".into(), "Haroldo".into())]);
        let _ = std::fs::remove_dir_all(&d);
    }
}
