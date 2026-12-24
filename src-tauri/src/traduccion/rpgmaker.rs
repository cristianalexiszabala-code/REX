//! Textos de RPG Maker MV y MZ (archivos JSON de la carpeta data).
//! Saca cada texto con su "dirección" (puntero JSON) para poder volver a escribirlo.

use super::literales::{self, Ficha};
use regex::Regex;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

/// Solo una parte del texto de esa dirección se traduce.
#[derive(Clone, Debug)]
pub enum Trozo {
    Rango {
        ini: usize,
        fin: usize,
        /// Va entre estas comillas en un script: hay que escaparlo.
        comilla: Option<char>,
        /// La traducción no puede llevar saltos (etiqueta de una línea, comando de plugin).
        una_linea: bool,
        /// Si el juego compara este texto en algún sitio, no se traduce.
        protegible: bool,
    },
    /// Un valor dentro de un JSON escrito como texto (argumentos de plugin de MZ).
    Json(String),
}

#[allow(dead_code)]
pub struct Linea {
    pub archivo: String,
    pub puntero: String,
    pub texto: String,
    /// Diálogo unido: punteros de los demás renglones (vacío = línea suelta).
    pub resto: Vec<String>,
    /// Ancho visible de los renglones originales, para volver a repartir el texto.
    pub ancho: usize,
    /// Quién habla en este cuadro (MZ, comando 101), para dar contexto a la IA.
    pub hablante: Option<String>,
    /// Cuadro de mensaje (401): `Some(true)` si lleva cara, que quita sitio al texto.
    pub cara: Option<bool>,
    pub trozo: Option<Trozo>,
    /// Para contar qué se encontró: «Diálogos», «Menús»…
    pub seccion: &'static str,
}

impl Linea {
    fn nueva(archivo: &str, puntero: String, texto: String) -> Self {
        Linea { archivo: archivo.into(), puntero, texto, resto: Vec::new(), ancho: 0, hablante: None, cara: None, trozo: None, seccion: "" }
    }
}

/// Orden en que se muestran las secciones.
#[allow(dead_code)] // el celular no muestra el desglose
pub const SECCIONES: [&str; 7] = ["Diálogos", "Opciones", "Objetos y habilidades", "Menús", "Plugins", "Guiones", "Otros"];

/// No tienen datos del juego o son enormes: ni se buscan ahí.
fn saltar_carpeta(n: &str) -> bool {
    matches!(n, "node_modules" | "img" | "audio" | "save" | "locales" | "rex_original") || n.ends_with("_original_rex")
}

/// Las entradas de una carpeta: (nombre en minúsculas, ruta).
fn dentro(p: &Path) -> Vec<(String, PathBuf)> {
    fs::read_dir(p).into_iter().flatten().flatten().map(|e| (e.file_name().to_string_lossy().to_lowercase(), e.path())).collect()
}

fn hijo(p: &Path, nombre: &str) -> Option<PathBuf> {
    dentro(p).into_iter().find(|(n, _)| n == nombre).map(|x| x.1)
}

/// data/ (MZ) o www/data/ (MV), también hasta tres subcarpetas más adentro (gana la más cercana).
pub fn carpeta_data(juego: &Path) -> Option<PathBuf> {
    let con_sistema = |p: PathBuf| hijo(&p, "system.json").is_some_and(|s| s.is_file()).then_some(p);
    let mut nivel = vec![juego.to_path_buf()];
    for hondo in 0..=3 {
        let mut siguiente = Vec::new();
        for b in &nivel {
            let entradas = dentro(b);
            let de = |n: &str| entradas.iter().find(|x| x.0 == n).map(|x| x.1.clone());
            if let Some(d) = de("data").and_then(con_sistema) {
                return Some(d);
            }
            if let Some(d) = de("www").and_then(|w| hijo(&w, "data")).and_then(con_sistema) {
                return Some(d);
            }
            if hondo < 3 {
                siguiente.extend(entradas.into_iter().filter(|(n, p)| !saltar_carpeta(n) && p.is_dir()).map(|x| x.1));
            }
        }
        siguiente.sort();
        nivel = siguiente;
    }
    None
}

/// ¿Vale la pena traducir? Tiene letras, no es solo una etiqueta y no parece código ni una ruta.
/// Además, solo se leen campos que se ven en pantalla (nombres, descripciones, menús y diálogos);
/// de notas, scripts y comandos de plugin, solo las partes conocidas que se ven. Nunca nombres de
/// imágenes o sonidos.
pub fn traducible(s: &str) -> bool {
    let t = s.trim();
    let solo_etiqueta = t.starts_with('<') && t.ends_with('>') && !t.contains(' ');
    t.chars().any(|c| c.is_alphabetic()) && !solo_etiqueta && !super::filtro::parece_codigo(t)
}

/// Nombres de argumento de plugin (MZ, comando 357) que suelen ser texto en pantalla.
static ARG_TEXTO: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?i)^(?:text|texto|message|msg|title|subtitle|caption|description|desc|help|label|choice\d*|line\d*|question|answer)$").unwrap()
});

/// Texto que con seguridad es para leer: varias palabras, o escrito en japonés/chino/coreano.
pub fn frase(s: &str) -> bool {
    traducible(s) && (s.trim().contains(' ') || s.chars().any(|c| ancha(c) && c.is_alphabetic()))
}

static SE_VE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)text|message|\bmsg|title|label|caption|desc|help|vocab|command ?name|menu ?name|display ?name|テキスト|メッセージ|表示名|表示名称|説明|タイトル|ヘルプ|用語|文言").unwrap()
});
static NO_SE_VE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)file|image|img|picture|font|symbol|switch|variable|sound|\bse\b|bgm|folder|path|script|code|eval|tag|\bkey|class|colou?r|align|position|style|size|width|height|speed|mode|type|plugin|ファイル|画像|フォント|シンボル|スイッチ|変数|タグ|色|揃え|位置|サイズ|幅|速度|スクリプト").unwrap()
});

/// ¿Este parámetro de plugin se ve en pantalla? (por el nombre y por lo que trae)
pub(super) fn visible(clave: &str, s: &str) -> bool {
    SE_VE.is_match(clave) && !NO_SE_VE.is_match(clave) && frase(s) && !s.contains(['{', '}', '=', '$', ';'])
}

/// Archivos de datos que ponen los plugins (Quests.json, Books.json…): solo campos con nombre
/// de texto («title», «description»…) y que parecen una frase.
fn datos_de_plugin(v: &mut Vec<Linea>, archivo: &str, puntero: &str, clave: &str, valor: &Value) {
    match valor {
        Value::String(s) if ARG_TEXTO.is_match(clave) && frase(s) => agregar(v, archivo, puntero.into(), valor),
        Value::Array(a) => a.iter().enumerate().for_each(|(i, x)| datos_de_plugin(v, archivo, &format!("{puntero}/{i}"), clave, x)),
        Value::Object(o) => o.iter().for_each(|(k, x)| datos_de_plugin(v, archivo, &format!("{puntero}/{}", esc(k)), k, x)),
        _ => {}
    }
}

fn esc(p: &str) -> String {
    p.replace('~', "~0").replace('/', "~1")
}

fn agregar(v: &mut Vec<Linea>, archivo: &str, puntero: String, valor: &Value) {
    if let Some(s) = valor.as_str() {
        if traducible(s) {
            v.push(Linea::nueva(archivo, puntero, s.into()));
        }
    }
}

/// Un trozo `ini..fin` de la cadena que hay en `puntero`.
fn agregar_rango(v: &mut Vec<Linea>, archivo: &str, puntero: String, texto: &str, ini: usize, fin: usize, comilla: Option<char>, una_linea: bool, protegible: bool) {
    if traducible(texto) {
        let mut l = Linea::nueva(archivo, puntero, texto.into());
        l.trozo = Some(Trozo::Rango { ini, fin, comilla, una_linea, protegible });
        v.push(l);
    }
}

// ---------- scripts (355/655 y 122) ----------

/// Fin del paréntesis (o corchete) que se abre en `i`.
fn pareja(f: &[Ficha], i: usize) -> Option<usize> {
    let mut hondo = 0;
    for (k, x) in f.iter().enumerate().skip(i) {
        if x.es("(") || x.es("[") || x.es("{") {
            hondo += 1;
        } else if x.es(")") || x.es("]") || x.es("}") {
            hondo -= 1;
            if hondo == 0 {
                return Some(k);
            }
        }
    }
    None
}

/// Textos de las llamadas conocidas: (ficha de la cadena, ¿protegible?).
fn llamadas(f: &[Ficha]) -> Vec<(usize, bool)> {
    let es = |k: usize, s: &str| f.get(k).is_some_and(|x| x.es(s));
    let entera = |k: usize, fines: &[&str]| matches!(f.get(k), Some(Ficha::Cadena { valor: Some(_), .. })) && fines.iter().any(|s| es(k + 1, s));
    let mut v = Vec::new();
    for i in 0..f.len() {
        if !es(i + 1, ".") {
            continue;
        }
        if es(i, "$gameMessage") && es(i + 3, "(") {
            if (es(i + 2, "add") || es(i + 2, "setSpeakerName")) && entera(i + 4, &[")", ","]) {
                v.push((i + 4, false));
            } else if es(i + 2, "setChoices") && es(i + 4, "[") {
                let Some(fin) = pareja(f, i + 4) else { continue };
                v.extend((i + 5..fin).filter(|&k| (es(k - 1, "[") || es(k - 1, ",")) && entera(k, &[",", "]"])).map(|k| (k, false)));
            }
        } else if es(i, "$gameActors") && es(i + 2, "actor") && es(i + 3, "(") {
            let Some(p) = pareja(f, i + 3) else { continue };
            if es(p + 1, ".") && ["setName", "setNickname", "setProfile"].iter().any(|m| es(p + 2, m)) && es(p + 3, "(") && entera(p + 4, &[")"]) {
                v.push((p + 4, false));
            }
        } else if es(i, "$gameVariables") && es(i + 2, "setValue") && es(i + 3, "(") {
            let mut hondo = 0;
            for k in i + 4..f.len() {
                if es(k, "(") || es(k, "[") {
                    hondo += 1;
                } else if es(k, ")") || es(k, "]") {
                    hondo -= 1;
                } else if es(k, ",") && hondo == 0 {
                    if entera(k + 1, &[")"]) {
                        v.push((k + 1, true));
                    }
                    break;
                }
            }
        }
    }
    v
}

/// Un script repartido en renglones (comandos 355 y 655): `renglones` = (puntero, código).
fn script(v: &mut Vec<Linea>, archivo: &str, renglones: &[(String, String)]) {
    let todo = renglones.iter().map(|r| r.1.as_str()).collect::<Vec<_>>().join("\n");
    let Some(f) = literales::fichas(&todo, false) else { return };
    for (k, protegible) in llamadas(&f) {
        let Ficha::Cadena { ini, fin, comilla, valor: Some(t) } = &f[k] else { continue };
        let mut base = 0;
        for (puntero, r) in renglones {
            if *ini >= base && *fin <= base + r.len() {
                agregar_rango(v, archivo, puntero.clone(), t, ini - base, fin - base, Some(*comilla), false, protegible);
                break;
            }
            base += r.len() + 1;
        }
    }
}

/// Operando «script» de cambiar variable (122) que es solo un texto.
fn variable(v: &mut Vec<Linea>, archivo: &str, puntero: String, codigo: &str) {
    let Some(f) = literales::fichas(codigo, false) else { return };
    let solo = f.len() == 1 || (f.len() == 2 && f[1].es(";"));
    if let Some(Ficha::Cadena { ini, fin, comilla, valor: Some(t) }) = f.first().filter(|_| solo) {
        if frase(t) {
            agregar_rango(v, archivo, puntero, t, *ini, *fin, Some(*comilla), false, true);
        }
    }
}

// ---------- comandos de plugin ----------

/// Comandos de plugin de MV (356) que muestran texto: (nombre, ¿acaba en un número de tamaño?).
const COMANDOS_MV: &[(&str, bool)] = &[("D_TEXT", true), ("GabText", false)];

fn comando_mv(v: &mut Vec<Linea>, archivo: &str, puntero: String, s: &str) {
    let Some((nombre, resto)) = s.split_once(' ') else { return };
    let Some(&(_, numero)) = COMANDOS_MV.iter().find(|c| c.0 == nombre) else { return };
    let mut texto = resto.trim();
    if numero {
        if let Some((antes, n)) = texto.rsplit_once(' ') {
            if n.parse::<u32>().is_ok() {
                texto = antes.trim_end();
            }
        }
    }
    let ini = nombre.len() + 1 + (resto.len() - resto.trim_start().len());
    agregar_rango(v, archivo, puntero, texto, ini, ini + texto.len(), None, true, false);
}

/// Argumentos de un comando de MZ (357). Los que son listas o fichas vienen como JSON en un texto.
fn argumento_mz(v: &mut Vec<Linea>, archivo: &str, puntero: String, clave: &str, val: &Value) {
    let json = val.as_str().filter(|s| s.starts_with(['[', '{', '"'])).and_then(|s| serde_json::from_str::<Value>(s).ok());
    match json {
        Some(mut dentro) => {
            rex_parche_nucleo::plugin::recorrer(&mut dentro, clave, "", &mut |k, ruta, s| {
                if visible(k, s) {
                    let mut l = Linea::nueva(archivo, puntero.clone(), s.into());
                    l.trozo = Some(Trozo::Json(ruta.into()));
                    v.push(l);
                }
                None
            });
        }
        None if ARG_TEXTO.is_match(clave) => agregar(v, archivo, puntero, val),
        None => {}
    }
}

// ---------- notas ----------

/// Etiquetas de nota cuyo contenido se ve en pantalla (plugins conocidos).
static NOTAS: LazyLock<Vec<(Regex, bool)>> = LazyLock::new(|| {
    let bloque = |t: &str| (Regex::new(&format!(r"(?is)<{t}>(.*?)</{t}>")).unwrap(), false);
    vec![
        bloque("Help Description"),
        bloque("Extended Description"),
        bloque("Description"),
        (Regex::new(r"(?i)<(?:description|desc|SGDescription|SG説明):([^<>\n]*)>").unwrap(), true),
    ]
});

fn nota(v: &mut Vec<Linea>, archivo: &str, puntero: String, valor: &Value) {
    let Some(s) = valor.as_str() else { return };
    for (re, una_linea) in NOTAS.iter() {
        for c in re.captures_iter(s) {
            let m = c.get(1).unwrap();
            let t = m.as_str().trim();
            let ini = m.start() + (m.as_str().len() - m.as_str().trim_start().len());
            agregar_rango(v, archivo, puntero.clone(), t, ini, ini + t.len(), None, *una_linea, false);
        }
    }
}

// ---------- quién habla ----------

/// `\n<Nombre>` (Yanfly y parecidos) al principio del cuadro.
static CAJA_NOMBRE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^\\n[clrs]?<([^<>]*)>").unwrap());
/// «【Nombre】» o «Nombre:» solos en el primer renglón.
static NOMBRE_SOLO: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(?:【([^【】]{1,24})】|([^:：。.!?！？\\]{1,20})[:：])\s*$").unwrap());

fn es_nombre(n: &str) -> bool {
    super::proteccion::CODIGOS.replace_all(n, "").chars().any(|c| c.is_alphabetic())
}

/// El nombre escrito solo en un renglón, si lo es.
pub fn nombre_solo(r: &str) -> Option<&str> {
    let c = NOMBRE_SOLO.captures(r)?;
    Some(c.get(1).or_else(|| c.get(2))?.as_str().trim()).filter(|n| es_nombre(n))
}

/// El nombre de `\n<Nombre>` al principio: (nombre, dónde empieza, dónde acaba, dónde sigue el texto).
pub fn caja_nombre(r: &str) -> Option<(&str, usize, usize, usize)> {
    let c = CAJA_NOMBRE.captures(r)?;
    let n = c.get(1)?;
    Some((n.as_str(), n.start(), n.end(), c.get(0)?.end()))
}

/// Comandos de evento con texto: 401 (diálogo), 405 (texto que sube), 102 (opciones),
/// 402 (rama de opción), 101 (nombre de quien habla, en MZ).
fn comandos(v: &mut Vec<Linea>, archivo: &str, base: &str, lista: &Value) {
    let mut hablante: Option<String> = None;
    let mut cara = false;
    for (i, c) in lista.as_array().into_iter().flatten().enumerate() {
        let antes = v.len();
        let mut seccion = "Otros";
        let p = &c["parameters"];
        let b = format!("{base}/{i}/parameters");
        let codigo = c["code"].as_i64();
        let previo = i.checked_sub(1).and_then(|k| lista[k]["code"].as_i64());
        match codigo {
            // Renglones seguidos de un mismo cuadro: se juntan las frases partidas.
            Some(401) | Some(405) if previo == codigo => {}
            Some(401) | Some(405) => {
                let mut renglones = Vec::new();
                for (k, c2) in lista.as_array().into_iter().flatten().enumerate().skip(i) {
                    if c2["code"].as_i64() != codigo {
                        break;
                    }
                    let t = c2["parameters"][0].as_str().unwrap_or("").to_string();
                    renglones.push((format!("{base}/{k}/parameters/0"), t));
                }
                let caja = (codigo == Some(401)).then_some(cara);
                seccion = "Diálogos";
                dialogo(v, archivo, renglones, hablante.clone(), caja);
            }
            Some(102) => {
                seccion = "Opciones";
                for (k, o) in p[0].as_array().into_iter().flatten().enumerate() {
                    agregar(v, archivo, format!("{b}/0/{k}"), o);
                }
            }
            Some(402) => {
                seccion = "Opciones";
                agregar(v, archivo, format!("{b}/1"), &p[1]);
            }
            // Cambiar nombre (320), apodo (324) y perfil (325) de un personaje.
            Some(320) | Some(324) | Some(325) => agregar(v, archivo, format!("{b}/1"), &p[1]),
            Some(355) => {
                seccion = "Guiones";
                let renglones: Vec<(String, String)> = lista
                    .as_array()
                    .into_iter()
                    .flatten()
                    .enumerate()
                    .skip(i)
                    .take_while(|(k, c2)| *k == i || c2["code"] == 655)
                    .map(|(k, c2)| (format!("{base}/{k}/parameters/0"), c2["parameters"][0].as_str().unwrap_or("").to_string()))
                    .collect();
                script(v, archivo, &renglones);
            }
            Some(122) if p[3] == 4 => {
                seccion = "Guiones";
                variable(v, archivo, format!("{b}/4"), p[4].as_str().unwrap_or(""));
            }
            Some(356) => {
                seccion = "Plugins";
                comando_mv(v, archivo, format!("{b}/0"), p[0].as_str().unwrap_or(""));
            }
            // MZ: comando de plugin con argumentos de texto que se ven (texto, mensaje, título…).
            Some(357) => {
                seccion = "Plugins";
                for (k, val) in p[3].as_object().into_iter().flatten() {
                    argumento_mz(v, archivo, format!("{b}/3/{}", esc(k)), k, val);
                }
            }
            Some(101) => {
                seccion = "Diálogos";
                cara = p[0].as_str().is_some_and(|s| !s.trim().is_empty());
                hablante = p[4].as_str().map(str::trim).filter(|n| !n.is_empty()).map(String::from);
                agregar(v, archivo, format!("{b}/4"), &p[4]);
            }
            _ => {}
        }
        for l in &mut v[antes..] {
            l.seccion = seccion;
        }
    }
}

/// ¿El renglón termina una frase (o es corto, como un nombre)? Entonces no se une al siguiente.
fn cierra_frase(t: &str) -> bool {
    let limpio = super::proteccion::CODIGOS.replace_all(t, "");
    let limpio = limpio.trim_end();
    let fin = limpio.chars().last();
    // Un renglón corto suele ser el final de la frase, salvo si acaba en coma (「、」): sigue abajo.
    (ancho_visible(t) < 20 && !matches!(fin, Some('、' | ',' | '，')))
        || matches!(
            fin,
            None | Some(
                '.' | '!' | '?' | '。' | '！' | '？' | '…' | '」' | '』' | ')' | '）' | '】' | ']'
                    | ':' | '：' | '♪' | '"' | '”' | '~' | '～' | '♥' | '♡'
            )
        )
}

/// Letras anchas (japonés, chino, coreano) ocupan el doble en pantalla.
fn ancha(c: char) -> bool {
    matches!(c as u32, 0x1100..=0x115F | 0x2E80..=0xA4CF | 0xAC00..=0xD7A3 | 0xF900..=0xFAFF | 0xFE30..=0xFE4F | 0xFF00..=0xFF60 | 0xFFE0..=0xFFE6)
}

/// Ancho en pantalla, sin contar los códigos de color (\C[1]…).
/// \N[2] y \P[1] se vuelven un nombre (unas 8 letras), \V[3] un número y \I[5] un icono.
pub fn ancho_visible(t: &str) -> usize {
    let extra: usize = super::proteccion::CODIGOS
        .find_iter(t)
        .map(|m| {
            let c = m.as_str().as_bytes();
            match (c.first(), c.get(1).map(u8::to_ascii_uppercase), c.get(2)) {
                (Some(b'\\'), Some(b'N' | b'P'), Some(b'[')) => 8,
                (Some(b'\\'), Some(b'V'), Some(b'[')) => 4,
                (Some(b'\\'), Some(b'I'), Some(b'[')) => 3,
                _ => 0,
            }
        })
        .sum();
    extra
        + super::proteccion::CODIGOS
            .replace_all(t, "")
            .chars()
            .map(|c| if ancha(c) { 2 } else { 1 })
            .sum::<usize>()
}

/// Letras que caben en un renglón del cuadro de mensajes, sin cara y con cara.
/// MV y MZ usan por defecto la letra M+ 1m, de ancho fijo: cada letra mide medio tamaño de fuente.
/// Si el juego cambió la letra o el tamaño de pantalla, el plugin REX_Ajuste mide de verdad al jugar.
pub struct Caja {
    pub sin_cara: usize,
    pub con_cara: usize,
}

pub fn caja(data: &Path) -> Caja {
    let sys: Value = fs::read_to_string(data.join("System.json"))
        .ok()
        .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or(Value::Null);
    let adv = &sys["advanced"];
    // MZ guarda el ancho y la letra en "advanced"; MV no (816 px, letra 28, cara de 168 px).
    let (dentro, cara, letra) = if adv.is_object() {
        let ui = adv["uiAreaWidth"].as_u64().unwrap_or(816) as usize;
        (ui.saturating_sub(36), 160, adv["fontSize"].as_u64().unwrap_or(26) as usize)
    } else {
        (780, 168, 28)
    };
    let letra = (letra / 2).max(1);
    // Una letra de margen por si acaso.
    let cabe = |px: usize| (px / letra).saturating_sub(1).max(20);
    Caja { sin_cara: cabe(dentro), con_cara: cabe(dentro.saturating_sub(cara)) }
}

/// Une dos trozos: sin espacio entre letras anchas, con espacio en lo demás.
fn unir(a: &str, b: &str) -> String {
    let (a, b) = (a.trim_end(), b.trim_start());
    match (a.chars().last(), b.chars().next()) {
        (Some(x), Some(y)) if ancha(x) && ancha(y) => format!("{a}{b}"),
        (None, _) => b.to_string(),
        (_, None) => a.to_string(),
        _ => format!("{a} {b}"),
    }
}

/// Renglones de un cuadro de diálogo: las frases partidas en varios renglones se traducen juntas.
fn dialogo(v: &mut Vec<Linea>, archivo: &str, mut renglones: Vec<(String, String)>, mut hablante: Option<String>, cara: Option<bool>) {
    // El nombre en `\n<…>` es un texto aparte; el diálogo es lo que sigue.
    let mut quitado = None;
    if cara.is_some() {
        let primero = renglones.first().map(|r| r.1.clone()).unwrap_or_default();
        if let Some((n, ini, fin, sigue)) = caja_nombre(&primero) {
            if es_nombre(n) {
                agregar_rango(v, archivo, renglones[0].0.clone(), n, ini, fin, None, true, false);
                if let Some(l) = v.last_mut().filter(|l| l.texto == n) {
                    l.hablante = Some(n.into());
                }
                hablante = Some(n.into());
            }
            quitado = Some((sigue, primero.len()));
            renglones[0].1 = primero[sigue..].to_string();
        } else if let Some(n) = nombre_solo(&primero).filter(|_| renglones.len() > 1) {
            hablante.get_or_insert_with(|| n.into());
        }
    }
    let ancho = renglones.iter().map(|(_, t)| ancho_visible(t)).max().unwrap_or(0);
    let mut i = 0;
    while i < renglones.len() {
        let mut j = i;
        while j + 1 < renglones.len()
            && !cierra_frase(&renglones[j].1)
            && !renglones[j + 1].1.trim().is_empty()
        {
            j += 1;
        }
        let texto = renglones[i..=j].iter().fold(String::new(), |a, (_, t)| unir(&a, t));
        if traducible(&texto) {
            let mut l = Linea::nueva(archivo, renglones[i].0.clone(), if i == j { renglones[i].1.clone() } else { texto });
            l.resto = renglones[i + 1..=j].iter().map(|(p, _)| p.clone()).collect();
            l.ancho = ancho;
            l.hablante = hablante.clone();
            l.cara = cara;
            if let Some((ini, fin)) = quitado.filter(|_| i == 0) {
                l.trozo = Some(Trozo::Rango { ini, fin, comilla: None, una_linea: false, protegible: false });
            }
            v.push(l);
        }
        i = j + 1;
    }
}

/// Reparte un texto traducido en `n` renglones de unos `ancho` caracteres.
/// Si no cabe, el último renglón lleva saltos de línea: MV y MZ pasan solos a otra caja
/// de mensaje cuando se llenan los 4 renglones.
pub fn repartir(t: &str, n: usize, ancho: usize) -> Vec<String> {
    let mut lineas = envolver(t, ancho);
    let n = n.max(1);
    if lineas.len() > n {
        let resto = lineas.split_off(n - 1).join("\n");
        lineas.push(resto);
    }
    lineas.resize(n, String::new());
    lineas
}

/// Vuelve a repartir un texto traducido en renglones de `ancho`: junta los renglones partidos a
/// media frase y respeta los que terminan frase o son cortos (como el nombre de quien habla).
pub fn reajustar(t: &str, ancho: usize) -> Vec<String> {
    let mut bloques: Vec<String> = Vec::new();
    let mut seguir = false;
    for r in t.lines() {
        match bloques.last_mut() {
            Some(b) if seguir => *b = unir(b, r),
            _ => bloques.push(r.to_string()),
        }
        seguir = !r.trim().is_empty() && !cierra_frase(r);
    }
    bloques.iter().flat_map(|b| envolver(b, ancho)).collect()
}

/// Parte un texto en renglones de `ancho` letras como mucho, sin cortar palabras
/// (salvo las que no tienen espacios, como el japonés).
pub fn envolver(t: &str, ancho: usize) -> Vec<String> {
    let ancho = ancho.max(10);
    let mut lineas: Vec<String> = Vec::new();
    let mut actual = String::new();
    for palabra in t.split_whitespace() {
        let mut trozos = vec![palabra.to_string()];
        // Palabras sin espacios más largas que el renglón (japonés, chino): partir por letras.
        if ancho_visible(palabra) > ancho {
            trozos.clear();
            let mut t2 = String::new();
            for c in palabra.chars() {
                if ancho_visible(&t2) + ancho_visible(&c.to_string()) > ancho && !t2.is_empty() {
                    trozos.push(std::mem::take(&mut t2));
                }
                t2.push(c);
            }
            trozos.push(t2);
        }
        for tr in trozos {
            let sep = if actual.is_empty() { 0 } else { 1 };
            if !actual.is_empty() && ancho_visible(&actual) + sep + ancho_visible(&tr) > ancho {
                lineas.push(std::mem::take(&mut actual));
            }
            actual = unir(&actual, &tr);
        }
    }
    lineas.push(actual);
    lineas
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
            nota(&mut v, nombre, format!("/{i}/note"), &obj["note"]);
        }
    } else if nombre == "System.json" {
        agregar(&mut v, nombre, "/gameTitle".into(), &json["gameTitle"]);
        agregar(&mut v, nombre, "/currencyUnit".into(), &json["currencyUnit"]);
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
    } else if !matches!(nombre, "MapInfos.json" | "Animations.json" | "Tilesets.json") {
        datos_de_plugin(&mut v, nombre, "", "", json);
    }
    let seccion = if CAMPOS_BD.iter().any(|(n, _)| *n == nombre) {
        "Objetos y habilidades"
    } else if nombre == "System.json" {
        "Menús"
    } else if nombre.starts_with("Map") || matches!(nombre, "CommonEvents.json" | "Troops.json") {
        "Otros"
    } else {
        "Plugins"
    };
    for l in v.iter_mut().filter(|l| l.seccion.is_empty()) {
        l.seccion = seccion;
    }
    v
}

fn nombres_json(data: &Path) -> Result<Vec<String>, String> {
    let mut v: Vec<String> = fs::read_dir(data)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".json") && n != "rex_respaldo.json")
        .collect();
    v.sort();
    Ok(v)
}

fn leer_json(ruta: &Path) -> Result<Value, String> {
    let t = fs::read_to_string(ruta).map_err(|e| e.to_string())?;
    serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())
}

/// Textos que los scripts y las condiciones del juego comparan: traducirlos rompería el juego.
/// Se reúnen una vez, de todos los mapas, eventos comunes y tropas.
pub fn comparados(data: &Path) -> HashSet<String> {
    fn listas(v: &Value, f: &mut dyn FnMut(&Vec<Value>)) {
        match v {
            Value::Array(a) => a.iter().for_each(|x| listas(x, f)),
            Value::Object(o) => o.iter().for_each(|(k, x)| match x.as_array() {
                Some(a) if k == "list" => f(a),
                _ => listas(x, f),
            }),
            _ => {}
        }
    }
    let mut v = HashSet::new();
    for n in nombres_json(data).unwrap_or_default() {
        if !(n.starts_with("Map") || n == "CommonEvents.json" || n == "Troops.json") {
            continue;
        }
        let Ok(json) = leer_json(&data.join(&n)) else { continue };
        listas(&json, &mut |lista| {
            let mut guion = String::new();
            let mirar = |codigo: &str, v: &mut HashSet<String>, todo: bool| {
                let Some(f) = literales::fichas(codigo, false) else { return };
                literales::comparados(&f, v);
                // En una condición, cualquier texto cuenta como comparado.
                if todo {
                    v.extend(f.into_iter().filter_map(|x| match x {
                        Ficha::Cadena { valor, .. } => valor,
                        _ => None,
                    }));
                }
            };
            for c in lista {
                let p = &c["parameters"];
                let texto = |i: usize| p[i].as_str().unwrap_or("");
                if c["code"] != 655 && !guion.is_empty() {
                    mirar(&std::mem::take(&mut guion), &mut v, false);
                }
                match c["code"].as_i64() {
                    Some(355 | 655) => {
                        guion.push_str(texto(0));
                        guion.push('\n');
                    }
                    Some(111) if p[0] == 12 => mirar(texto(1), &mut v, true),
                    Some(122) if p[3] == 4 => mirar(texto(4), &mut v, false),
                    _ => {}
                }
            }
            if !guion.is_empty() {
                mirar(&guion, &mut v, false);
            }
        });
    }
    v
}

fn protegida(l: &Linea, comparados: &HashSet<String>) -> bool {
    matches!(l.trozo, Some(Trozo::Rango { protegible: true, .. })) && comparados.contains(&l.texto)
}

/// Archivos que ya se avisó que no se pueden leer (para decirlo una sola vez).
static AVISADOS: LazyLock<Mutex<HashSet<PathBuf>>> = LazyLock::new(Default::default);

/// Todos los textos del juego y los archivos que no se pudieron leer.
pub fn extraer_todo(data: &Path) -> Result<(Vec<Linea>, Vec<String>), String> {
    let mut todo = Vec::new();
    let mut saltados = Vec::new();
    let mut leidos = 0;
    let mut ultimo = String::new();
    for n in nombres_json(data)? {
        match leer_json(&data.join(&n)) {
            Ok(json) => {
                leidos += 1;
                todo.extend(extraer_archivo(&n, &json));
            }
            Err(e) => {
                ultimo = format!("{n}: {e}");
                if AVISADOS.lock().unwrap().insert(data.join(&n)) {
                    super::consola(format!("⚠ Me salté «{n}»: no es un JSON que se pueda leer."));
                }
                saltados.push(n);
            }
        }
    }
    if leidos == 0 && !saltados.is_empty() {
        return Err(format!("No pude leer los datos del juego ({ultimo})"));
    }
    let comparados = comparados(data);
    todo.retain(|l| !protegida(l, &comparados));
    Ok((todo, saltados))
}

/// Todos los textos del juego.
pub fn extraer(data: &Path) -> Result<Vec<Linea>, String> {
    Ok(extraer_todo(data)?.0)
}

/// Pone los cambios de una misma dirección. Devuelve cuántos.
fn cambiar(valor: &mut Value, cambios: Vec<(Option<Trozo>, String)>) -> usize {
    let mut n = 0;
    let mut rangos = Vec::new();
    let mut dentro: HashMap<String, String> = HashMap::new();
    for (trozo, t) in cambios {
        match trozo {
            None => {
                *valor = Value::String(t);
                n += 1;
            }
            Some(Trozo::Rango { ini, fin, comilla, una_linea, .. }) => rangos.push((ini, fin, comilla, una_linea, t)),
            Some(Trozo::Json(ruta)) => {
                dentro.insert(ruta, t);
            }
        }
    }
    let Some(s) = valor.as_str() else { return n };
    let mut s = s.to_string();
    // De derecha a izquierda, para que los de antes no se muevan.
    rangos.sort_by_key(|r| std::cmp::Reverse(r.0));
    for (ini, fin, comilla, una_linea, mut t) in rangos {
        if s.get(ini..fin).is_none() {
            continue;
        }
        if una_linea {
            t = t.replace('\r', "").replace('\n', " ");
        }
        if let Some(q) = comilla {
            t = literales::escapar(&t, q, false);
        }
        // Un «>» nuevo cerraría antes de tiempo la etiqueta o la caja del nombre.
        if una_linea && s[fin..].starts_with('>') && t.contains(['<', '>']) {
            continue;
        }
        s.replace_range(ini..fin, &t);
        n += 1;
    }
    if !dentro.is_empty() {
        if let Ok(mut json) = serde_json::from_str::<Value>(&s) {
            let mut puestos = 0;
            rex_parche_nucleo::plugin::recorrer(&mut json, "", "", &mut |_, ruta, _| {
                let t = dentro.get(ruta).cloned();
                puestos += usize::from(t.is_some());
                t
            });
            if puestos > 0 {
                s = json.to_string();
                n += puestos;
            }
        }
    }
    *valor = Value::String(s);
    n
}

/// Escribe las traducciones en un archivo. `buscar` devuelve la traducción de un texto;
/// `comparados` son los textos que no se pueden tocar (ver `comparados`).
pub fn reescribir(
    ruta: &Path,
    nombre: &str,
    comparados: &HashSet<String>,
    buscar: &dyn Fn(&str) -> Option<String>,
) -> Result<usize, String> {
    // Un archivo que no se entiende (plugins con comentarios, vacíos…) se queda como está.
    let Ok(mut json) = leer_json(ruta) else { return Ok(0) };
    let lineas = extraer_archivo(nombre, &json);
    let caja = caja(ruta.parent().unwrap_or(Path::new(".")));
    let mut cambios: Vec<(String, Vec<(Option<Trozo>, String)>)> = Vec::new();
    let mut donde: HashMap<String, usize> = HashMap::new();
    let mut anotar = |p: String, trozo: Option<Trozo>, t: String| {
        let i = *donde.entry(p.clone()).or_insert_with(|| {
            cambios.push((p, Vec::new()));
            cambios.len() - 1
        });
        cambios[i].1.push((trozo, t));
    };
    for l in lineas {
        if protegida(&l, comparados) {
            continue;
        }
        if let Some(t) = buscar(&l.texto) {
            let cuantos = l.resto.len() + 1;
            let partes = match l.cara {
                // Diálogo: al ancho real del cuadro, para que nada se salga por la derecha.
                Some(c) => repartir(&t, cuantos, if c { caja.con_cara } else { caja.sin_cara }),
                None if l.resto.is_empty() => vec![t],
                None => repartir(&t, cuantos, l.ancho.clamp(30, 70)),
            };
            let mut trozo = l.trozo;
            for (p, t) in std::iter::once(l.puntero).chain(l.resto).zip(partes) {
                anotar(p, trozo.take(), t);
            }
        }
    }
    let mut n = 0;
    for (p, c) in cambios {
        if let Some(v) = json.pointer_mut(&p) {
            n += cambiar(v, c);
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
    fn nombres_y_comandos_de_plugin() {
        let ev = json!([null, {"list": [
            {"code": 320, "parameters": [1, "Harold the Brave"]},
            {"code": 357, "parameters": ["Quest", "Add", "", {"title": "Find the lost ring", "questId": "q_ring01", "picture": "Actor1"}]},
            {"code": 0, "parameters": []}
        ]}]);
        let v = extraer_archivo("CommonEvents.json", &ev);
        let textos: Vec<&str> = v.iter().map(|l| l.texto.as_str()).collect();
        assert_eq!(textos, ["Harold the Brave", "Find the lost ring"]);
        assert_eq!(v[1].puntero, "/1/list/1/parameters/3/title");
    }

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
    fn une_frases_partidas() {
        let mapa = json!({"events": [null, {"pages": [{"list": [
            {"code": 401, "parameters": ["Alice"]},
            {"code": 401, "parameters": ["I think we should go to the old castle"]},
            {"code": 401, "parameters": ["before the sun goes down."]},
            {"code": 401, "parameters": ["Are you ready?"]},
            {"code": 0, "parameters": []}
        ]}]}]});
        let v = extraer_archivo("Map001.json", &mapa);
        let textos: Vec<&str> = v.iter().map(|l| l.texto.as_str()).collect();
        assert_eq!(textos, ["Alice", "I think we should go to the old castle before the sun goes down.", "Are you ready?"]);
        assert_eq!(v[1].resto, ["/events/1/pages/0/list/2/parameters/0"]);
        // Japonés: sin espacio al unir.
        let ja = json!([null, {"list": [
            {"code": 401, "parameters": ["明日の朝、私たちは古い城へ向かうことに"]},
            {"code": 401, "parameters": ["なりました。"]}
        ]}]);
        let v = extraer_archivo("CommonEvents.json", &ja);
        assert_eq!(v[0].texto, "明日の朝、私たちは古い城へ向かうことになりました。");
    }

    #[test]
    fn reparte_en_renglones() {
        let t = "Creo que deberíamos ir al viejo castillo antes de que se ponga el sol, \\C[2]rápido\\C[0].";
        let r = repartir(t, 2, 40);
        assert_eq!(r.len(), 2);
        assert!(r.iter().all(|l| l.lines().all(|x| ancho_visible(x) <= 40)));
        assert_eq!(r.join(" ").replace('\n', " "), t);
        // Más texto que renglones: el último lleva saltos de línea.
        let r = repartir(&"palabra ".repeat(30), 2, 30);
        assert!(r[1].contains('\n'));
        // Menos texto: renglones vacíos al final.
        assert_eq!(repartir("Hola.", 3, 40), ["Hola.", "", ""]);
    }

    #[test]
    fn cabe_en_el_cuadro() {
        // MV por defecto: 54 letras sin cara, 42 con cara.
        let c = caja(Path::new("/no/existe"));
        assert_eq!((c.sin_cara, c.con_cara), (54, 42));
        // \N[1] cuenta como un nombre.
        assert_eq!(ancho_visible("\\N[1]: hola"), 14);
        // Un diálogo con cara se reparte a 42 letras; lo que pasa de 4 renglones sigue abajo.
        let dir = std::env::temp_dir().join("rex_prueba_caja");
        let _ = fs::create_dir_all(&dir);
        let ev = json!({"events": [null, {"pages": [{"list": [
            {"code": 101, "parameters": ["Actor1", 0, 0, 2]},
            {"code": 401, "parameters": ["こんにちは。"]},
            {"code": 0, "parameters": []}
        ]}]}]});
        let ruta = dir.join("Map001.json");
        fs::write(&ruta, ev.to_string()).unwrap();
        let largo = "Hola, viajero. Hace mucho que nadie pasaba por este pueblo tan pequeño y olvidado.";
        reescribir(&ruta, "Map001.json", &Default::default(), &|_| Some(largo.into())).unwrap();
        let v: Value = serde_json::from_str(&fs::read_to_string(&ruta).unwrap()).unwrap();
        let t = v.pointer("/events/1/pages/0/list/1/parameters/0").unwrap().as_str().unwrap();
        assert!(t.lines().count() == 2 && t.lines().all(|l| ancho_visible(l) <= 42), "{t}");
    }

    #[test]
    fn reajusta_sin_juntar_nombres() {
        let r = reajustar("Alex\nNo sé si de verdad deberíamos\nseguir por aquí.", 40);
        assert_eq!(r, ["Alex", "No sé si de verdad deberíamos seguir por", "aquí."]);
    }

    #[test]
    fn datos_de_plugins_en_data() {
        let q = json!({"quests": [{"id": "ring01", "title": "Find the ring", "text": ["It is near the lake.", "ring"], "icon": "ring big icon"}]});
        let v = extraer_archivo("Quests.json", &q);
        let t: Vec<&str> = v.iter().map(|l| l.puntero.as_str()).collect();
        assert_eq!(t, ["/quests/0/title", "/quests/0/text/0"]);
        assert!(extraer_archivo("MapInfos.json", &json!([null, {"title": "Dark forest map"}])).is_empty());
    }

    #[test]
    fn base_de_datos() {
        let items = json!([null, {"name": "Potion", "description": "Heals 50 HP"}]);
        assert_eq!(extraer_archivo("Items.json", &items).len(), 2);
    }
}

#[cfg(test)]
#[path = "rpgmaker_pruebas.rs"]
mod mas;
