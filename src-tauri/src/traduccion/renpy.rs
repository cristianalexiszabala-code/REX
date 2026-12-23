//! Ren'Py: diálogos y opciones de menú.
//! Los textos salen de rex_textos.json, que escribe el PROPIO juego la primera vez que se abre
//! con el traductor de REX puesto (así sirve aunque el juego solo traiga .rpyc o .rpa).
//! Si aún no existe, se leen los .rpy que traiga el juego.
//! Aplicar = game/rex_traduccion.json + game/zzz_rex_traductor.rpy. No se toca ningún archivo
//! del juego: Deshacer solo borra lo que puso REX.

use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

pub const SCRIPT: &str = include_str!("../../recursos/zzz_rex_traductor.rpy");
const TEXTOS: &str = "rex_textos.json";
const TRADUCCION: &str = "rex_traduccion.json";
const ARCHIVO_RPY: &str = "zzz_rex_traductor.rpy";
/// Textos de pantallas (botones, menús, nombres) que el juego anota mientras se juega.
const PANTALLAS: &str = "rex_pantallas.txt";

pub struct Juego {
    /// La carpeta game/ del juego.
    pub game: PathBuf,
}

fn tiene_scripts(game: &Path) -> bool {
    fs::read_dir(game).ok().is_some_and(|d| {
        d.flatten().any(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n.ends_with(".rpa") || n.ends_with(".rpyc") || n.ends_with(".rpy")
        })
    })
}

/// Carpeta del juego (o su carpeta game/) con renpy/ o con scripts de Ren'Py.
pub fn detectar(carpeta: &Path) -> Option<Juego> {
    let es_game = carpeta.file_name().is_some_and(|n| n.eq_ignore_ascii_case("game"));
    let (raiz, game) = if es_game { (carpeta.parent()?.to_path_buf(), carpeta.to_path_buf()) } else { (carpeta.to_path_buf(), carpeta.join("game")) };
    (game.is_dir() && (raiz.join("renpy").is_dir() || tiene_scripts(&game))).then_some(Juego { game })
}

/// Cadena de Ren'Py entre comillas dobles o simples (con escapes).
macro_rules! cadena {
    () => {
        r#"("(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*')"#
    };
}
static DECIR: LazyLock<Regex> = LazyLock::new(|| {
    // [quien] "texto" [(args)] [with x] [id x]   ·   "Quien" "texto"   (comillas dobles o simples)
    Regex::new(concat!(r#"^(?:([A-Za-z_][\w.]*)\s+(?:[A-Za-z_][\w.]*\s+)*|("[^"\\]*"|'[^'\\]*')\s+)?"#, cadena!(), r#"\s*(?:\([^()]*\)\s*)?(?:(?:with|id)\s+[\w.()]+\s*|nointeract\s*)*$"#)).unwrap()
});
/// Textos de pantallas: text/textbutton/label/tooltip "…", _("…"), __("…"), _p("…"),
/// renpy.notify("…") y Character("Nombre").
static PANTALLA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"^(?:text|textbutton|label|tooltip|show\s+text)\s+(?:_\(\s*)?"#, cadena!(),
        r#"|_p?\(\s*"#, cadena!(), r#"\s*\)"#,
        r#"|(?:Character\(|renpy\.(?:notify|input)\(|renpy\.say\(\s*\w+\s*,)\s*(?:_\(\s*)?"#, cadena!()
    ))
    .unwrap()
});
/// [variable] y {etiqueta}: si solo hay eso, no hay nada que traducir.
static SUSTITUCION: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\[[^\[\]]*\]|\{[^{}]*\}").unwrap());
/// [quien] """ al empezar un monólogo.
static TRIPLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^(?:([A-Za-z_][\w.]*)\s+)?("""|''')"#).unwrap());
static OPCION: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(concat!("^", cadena!(), r#"\s*(?:\([^()]*\)\s*)?(?:if\s+.+)?:\s*$"#)).unwrap());

/// Quita las comillas de una cadena capturada por cadena!().
fn sin_comillas(q: &str) -> &str {
    q.get(1..q.len().saturating_sub(1)).unwrap_or("")
}
/// Primeras palabras que no son quien habla (audio, imágenes, pantallas…).
const NO_HABLA: &[&str] = &[
    "play", "queue", "voice", "stop", "sound", "music", "show", "scene", "hide", "image", "define", "default", "jump", "call",
    "label", "screen", "style", "transform", "init", "python", "translate", "old", "new", "text", "textbutton", "imagebutton",
    "add", "use", "key", "action", "font", "background", "idle", "hover", "tooltip", "renpy", "config", "gui", "at", "as",
    "window", "nvl", "pause", "return", "menu", "camera", "layeredimage", "attribute", "group", "always",
];

/// Igual que Ren'Py al leer una cadena: espacios seguidos cuentan como uno y se quitan los escapes.
fn sin_escapes(s: &str) -> String {
    let mut out = String::new();
    let mut esp = false;
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == ' ' {
            if !esp {
                out.push(' ');
            }
            esp = true;
            continue;
        }
        esp = false;
        if c == '\\' {
            match it.next() {
                Some('n') => out.push('\n'),
                Some(x) => out.push(x),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn se_traduce(s: &str) -> bool {
    SUSTITUCION.replace_all(s, "").chars().any(char::is_alphabetic) && !super::filtro::parece_codigo(s.trim())
}

/// Textos de diálogo, opciones, pantallas y nombres de personajes de un .rpy.
pub fn textos_rpy(fuente: &str) -> Vec<String> {
    let mut v = Vec::new();
    // Monólogos entre comillas triples: cada párrafo es un diálogo aparte, como en Ren'Py.
    let mut triple: Option<(&str, String)> = None;
    for l in fuente.lines() {
        let t = l.trim();
        let abre = triple.is_none().then(|| TRIPLE.captures(t)).flatten();
        if let Some(c) = &abre {
            triple = Some((if c[2].starts_with('"') { "\"\"\"" } else { "'''" }, String::new()));
        }
        if let Some((fin, parrafo)) = &mut triple {
            let cuerpo = abre.map_or(t, |c| &t[c[0].len()..]);
            let (cuerpo, cierra) = cuerpo.split_once(*fin).map_or((cuerpo, false), |(a, _)| (a, true));
            if !cuerpo.trim().is_empty() {
                if !parrafo.is_empty() {
                    parrafo.push(' ');
                }
                parrafo.push_str(cuerpo.trim());
            }
            if cierra || cuerpo.trim().is_empty() {
                let s = sin_escapes(&std::mem::take(parrafo));
                if se_traduce(&s) {
                    v.push(s);
                }
            }
            if cierra {
                triple = None;
            }
            continue;
        }
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let pantalla: Vec<String> = PANTALLA
            .captures_iter(t)
            .filter_map(|c| c.get(1).or(c.get(2)).or(c.get(3)).map(|m| sin_escapes(sin_comillas(m.as_str()))))
            .filter(|s| se_traduce(s))
            .collect();
        if !pantalla.is_empty() || t.starts_with('$') {
            v.extend(pantalla);
            continue;
        }
        let crudo = if let Some(c) = OPCION.captures(t) {
            sin_comillas(&c[1]).to_string()
        } else if let Some(c) = DECIR.captures(t) {
            if c.get(1).is_some_and(|q| NO_HABLA.contains(&q.as_str())) {
                continue;
            }
            // "Quien" "texto": el nombre también se ve en pantalla.
            if let Some(q) = c.get(2) {
                let n = sin_escapes(sin_comillas(q.as_str()));
                if se_traduce(&n) {
                    v.push(n);
                }
            }
            sin_comillas(&c[3]).to_string()
        } else {
            continue;
        };
        let s = sin_escapes(&crudo);
        if s.chars().any(char::is_alphabetic) && !super::filtro::parece_codigo(s.trim()) {
            v.push(s);
        }
    }
    v
}

fn rpy_del_juego(dir: &Path, v: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        let n = e.file_name().to_string_lossy().to_lowercase();
        if p.is_dir() {
            // tl/ = traducciones que ya trae el juego (otro idioma): no son el original.
            if n != "tl" && n != "saves" && n != "cache" {
                rpy_del_juego(&p, v);
            }
        } else if n.ends_with(".rpy") && !n.starts_with("zzz_rex_") {
            v.push(p);
        }
    }
}

impl Juego {
    /// Textos del juego en orden (con repetidos). Vacío = hay que abrir el juego una vez.
    pub fn textos(&self) -> Result<Vec<String>, String> {
        let mut v = self.dialogos()?;
        // Lo que el juego anotó de sus pantallas al jugar (una cadena JSON por línea).
        if !v.is_empty() {
            if let Ok(t) = fs::read_to_string(self.game.join(PANTALLAS)) {
                v.extend(t.lines().filter_map(|l| serde_json::from_str::<String>(l).ok()).filter(|s| se_traduce(s) && s.chars().count() <= 400));
            }
        }
        Ok(v)
    }

    fn dialogos(&self) -> Result<Vec<String>, String> {
        let volcado = self.game.join(TEXTOS);
        if volcado.is_file() {
            let t = fs::read_to_string(&volcado).map_err(|e| e.to_string())?;
            let v: Vec<String> = serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| format!("{TEXTOS} dañado: {e}"))?;
            let mut v: Vec<String> = v.into_iter().filter(|s| se_traduce(s)).collect();
            // El volcado solo trae diálogos, opciones y nombres: las pantallas, botones y
            // _("…") de los .rpy (si el juego los trae) se suman para no esperar a jugarlas.
            let vistos: HashSet<String> = v.iter().cloned().collect();
            let extra: Vec<String> = self.de_rpy().into_iter().filter(|s| !vistos.contains(s)).collect();
            v.extend(extra);
            return Ok(v);
        }
        Ok(self.de_rpy())
    }

    /// Textos sacados de los .rpy del juego (vacío si solo trae .rpyc/.rpa).
    fn de_rpy(&self) -> Vec<String> {
        let mut archivos = Vec::new();
        rpy_del_juego(&self.game, &mut archivos);
        archivos.sort();
        let mut v = Vec::new();
        for a in archivos {
            if let Ok(b) = fs::read(&a) {
                v.extend(textos_rpy(String::from_utf8_lossy(&b).trim_start_matches('\u{feff}')));
            }
        }
        v
    }

    /// Pone el traductor de REX en el juego (al abrirlo, escribe rex_textos.json).
    pub fn instalar(&self) -> Result<(), String> {
        super::escribir_seguro(&self.game.join(ARCHIVO_RPY), SCRIPT).map_err(|e| format!("No pude escribir en la carpeta del juego: {}", super::por_que(&e)))?;
        // Un .rpyc viejo del traductor podría tener prioridad.
        let _ = fs::remove_file(self.game.join("zzz_rex_traductor.rpyc"));
        Ok(())
    }

    pub fn traducido(&self) -> bool {
        self.game.join(TRADUCCION).is_file()
    }

    /// Escribe las traducciones que haya en la memoria. Devuelve cuántas.
    pub fn aplicar(&self, buscar: &dyn Fn(&str) -> Option<String>) -> Result<usize, String> {
        let mut mapa = BTreeMap::new();
        let mut vistos = HashSet::new();
        for t in self.textos()? {
            if vistos.insert(t.clone()) {
                if let Some(tr) = buscar(&t).filter(|tr| tr != &t) {
                    mapa.insert(t, tr);
                }
            }
        }
        if mapa.is_empty() {
            return Err("No hay textos traducidos en la memoria para este juego: primero pulsa Traducir.".into());
        }
        let json = serde_json::to_string(&mapa).map_err(|e| e.to_string())?;
        super::escribir_seguro(&self.game.join(TRADUCCION), json).map_err(|e| format!("No pude escribir en la carpeta del juego: {}", super::por_que(&e)))?;
        self.instalar()?;
        Ok(mapa.len())
    }

    /// Quita todo lo que puso REX (el juego no se había tocado).
    pub fn deshacer(&self) -> Result<(), String> {
        if !self.traducido() && !self.game.join(ARCHIVO_RPY).exists() {
            return Err("Este juego no tiene la traducción de REX puesta.".into());
        }
        for f in [TRADUCCION, ARCHIVO_RPY, "zzz_rex_traductor.rpyc", PANTALLAS] {
            let p = self.game.join(f);
            if p.exists() {
                fs::remove_file(&p).map_err(|e| format!("No pude borrar {f}: {e} (¿el juego está abierto?)"))?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monologos_y_mas_pantallas() {
        let rpy = "e \"\"\"\n    First part of\n    the speech.\n\n    Second one.\"\"\"\n    show text \"Chapter one\"\n    $ n = renpy.input(\"Your name?\")\n    $ renpy.say(e, \"Hi there\")\n    e \"Bye.\"\n";
        assert_eq!(textos_rpy(rpy), ["First part of the speech.", "Second one.", "Chapter one", "Your name?", "Hi there", "Bye."]);
    }

    #[test]
    fn lee_dialogos_y_opciones() {
        let rpy = r#"
define e = Character("Eileen", image="eileen")
define m = Character(_("Mysterious Man"))
label start:
    scene bg room
    play music "audio/tema.ogg"
    e "Hello, {i}world{/i}! I'm [player_name]."
    "It was a quiet night...   really."
    e happy "Line with \"quotes\"\nand a break." with dissolve
    "Mysterious Man" "Who are you?"
    $ x = "not this"
    menu:
        "Go left" if x:
            jump izq
        "Go right":
            pass
    textbutton "Start" action Start()
    text "[score]"
    e 'Single quoted line.'
    e "With arguments." (multiple=2)
    $ renpy.notify(_("Game saved"))
    textbutton _p("Load") action ShowMenu("load")
"#;
        let t = textos_rpy(rpy);
        assert_eq!(
            t,
            vec![
                "Eileen",
                "Mysterious Man",
                "Hello, {i}world{/i}! I'm [player_name].",
                "It was a quiet night... really.",
                "Line with \"quotes\"\nand a break.",
                "Mysterious Man",
                "Who are you?",
                "Go left",
                "Go right",
                "Start",
                "Single quoted line.",
                "With arguments.",
                "Game saved",
                "Load",
            ]
        );
    }

    #[test]
    fn protege_etiquetas_de_renpy() {
        let p = super::super::proteccion::proteger("Hi {i}you{/i}, [mc.name]! {color=#f00}Run{/color}{w=0.5}");
        assert_eq!(p.codigos, vec!["{i}", "{/i}", "[mc.name]", "{color=#f00}", "{/color}", "{w=0.5}"]);
    }

    #[test]
    fn aplicar_y_deshacer() {
        let raiz = std::env::temp_dir().join(format!("rex_renpy_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(raiz.join("renpy")).unwrap();
        fs::create_dir_all(raiz.join("game/tl/french")).unwrap();
        fs::write(raiz.join("game/script.rpy"), "label start:\n    \"Hi there.\"\n    \"Bye now.\"\n").unwrap();
        fs::write(raiz.join("game/tl/french/script.rpy"), "    \"Salut.\"\n").unwrap();
        let j = detectar(&raiz).unwrap();
        assert!(detectar(&raiz.join("game")).is_some());
        assert_eq!(j.textos().unwrap(), vec!["Hi there.", "Bye now."]);
        let n = j.aplicar(&|t| (t == "Hi there.").then(|| "Hola.".to_string())).unwrap();
        assert_eq!(n, 1);
        assert!(j.traducido() && raiz.join("game/zzz_rex_traductor.rpy").is_file());
        let m: BTreeMap<String, String> = serde_json::from_str(&fs::read_to_string(raiz.join("game/rex_traduccion.json")).unwrap()).unwrap();
        assert_eq!(m["Hi there."], "Hola.");
        // Lo que vuelca el juego va primero; los .rpy suman lo que falte (sin repetir).
        fs::write(raiz.join("game/rex_textos.json"), r#"["Desde el juego.", "x.png", "Bye now."]"#).unwrap();
        assert_eq!(j.textos().unwrap(), vec!["Desde el juego.", "Bye now.", "Hi there."]);
        // Y lo que anotó de sus pantallas al jugar.
        fs::write(raiz.join("game/rex_pantallas.txt"), "\"New Game\"\n\"[hp]\"\nroto\n").unwrap();
        assert_eq!(j.textos().unwrap(), vec!["Desde el juego.", "Bye now.", "Hi there.", "New Game"]);
        j.deshacer().unwrap();
        assert!(!j.traducido() && !raiz.join("game/zzz_rex_traductor.rpy").exists());
        assert!(raiz.join("game/script.rpy").is_file());
        let _ = fs::remove_dir_all(&raiz);
    }
}
