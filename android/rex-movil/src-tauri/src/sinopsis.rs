//! La sinopsis de la ficha: la que trae el propio juego, la que escribió la persona o, si ella lo
//! permite, la de Steam, Wikipedia o VNDB. De internet solo se acepta un juego con el MISMO nombre:
//! es mejor quedarse sin sinopsis que mostrar la de otro. Firmado: CAZU
use crate::juegos::{self, JuegoLocal};
use crate::play::aparte;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Sinopsis {
    pub texto: String,
    /// "juego", "mia", "Steam", "Wikipedia" o "VNDB".
    pub fuente: String,
    #[serde(default)]
    pub enlace: String,
    /// En qué idioma está («» = no se sabe). Se calcula al leer: no hace falta que venga guardado.
    #[serde(default)]
    pub idioma: String,
    #[serde(default)]
    pub traducida: bool,
}

impl Sinopsis {
    fn nueva(texto: String, fuente: &str, enlace: String) -> Self {
        Sinopsis { idioma: idioma_de(&texto).into(), texto, fuente: fuente.into(), enlace, traducida: false }
    }
}

/// El idioma de un párrafo por sus palabras más comunes. Con poco texto o empate no se atreve.
fn idioma_de(t: &str) -> &'static str {
    let hay = |a: char, b: char| t.chars().filter(|c| (a..=b).contains(c)).count();
    if hay('\u{3040}', '\u{30ff}') > 3 { return "ja"; }
    if hay('\u{ac00}', '\u{d7a3}') > 5 { return "ko"; }
    if hay('\u{4e00}', '\u{9fff}') > 8 { return "zh"; }
    const COMUNES: [(&str, &str); 6] = [
        ("es", " el la los las un una de del que y en con por para su es se al lo más como "),
        ("en", " the a an of and to in is with for your you on this that his her as by from "),
        ("pt", " o os as um uma de do da dos que e em com por para seu sua não é se no na "),
        ("fr", " le la les un une de des du et en est avec pour dans que qui son sa ce il "),
        ("de", " der die das ein eine und in ist mit für von zu den dem im auf sich des nicht "),
        ("it", " il lo la gli un una di del della che e in con per è si nel sono suo da "),
    ];
    let mut v = COMUNES.map(|(i, _)| (0, i));
    for w in t.to_lowercase().split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()) {
        let w = format!(" {w} ");
        for (n, (_, l)) in v.iter_mut().zip(COMUNES) {
            n.0 += l.contains(&w) as usize;
        }
    }
    v.sort_by(|a, b| b.0.cmp(&a.0));
    if v[0].0 >= 4 && v[0].0 > v[1].0 { v[0].1 } else { "" }
}

const TOPE: usize = 2500;

fn re(s: &'static str) -> Regex {
    Regex::new(s).unwrap()
}

/// Quita etiquetas, deja párrafos y corta en una frase si es larguísima.
fn limpiar(t: &str) -> String {
    static ETIQUETA: LazyLock<Regex> = LazyLock::new(|| re(r"(?is)<br\s*/?>|</p>"));
    static HTML: LazyLock<Regex> = LazyLock::new(|| re(r"(?s)</?[a-zA-Z][^>]*>"));
    static HUECO: LazyLock<Regex> = LazyLock::new(|| re(r"\n\s*\n\s*"));
    let t = ETIQUETA.replace_all(t, "\n");
    let mut t = HTML.replace_all(&t, "").into_owned();
    for (a, b) in [("&quot;", "\""), ("&#39;", "'"), ("&apos;", "'"), ("&lt;", "<"), ("&gt;", ">"), ("&nbsp;", " "), ("&amp;", "&")] {
        t = t.replace(a, b);
    }
    let t = t.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n");
    let t = t.replace("\u{200b}", "");
    let t = HUECO.replace_all(t.trim(), "\n\n").into_owned();
    if t.chars().count() <= TOPE {
        return t;
    }
    let corto: String = t.chars().take(TOPE).collect();
    match corto.rfind(['.', '。', '!', '?']) {
        Some(i) if i > TOPE / 2 => corto[..i].to_string() + ".",
        _ => corto + "…",
    }
}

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

/* ---------------- internet ---------------- */

/// El nombre como se busca: sin región, versión, sistema ni extensión.
fn para_buscar(n: &str) -> String {
    static EXT: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\.(iso|bin|cue|chd|cso|pbp|zip|rar|7z|exe|img|mdf|pkg)$"));
    static CORCHETES: LazyLock<Regex> = LazyLock::new(|| re(r"\([^)]*\)|\[[^\]]*\]|【[^】]*】"));
    static VERSION: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)[\s\-]+(?:v(?:er)?\.?\s*\d[\d.]*[a-z]?|\d+\.\d[\d.]*[a-z]?|(?:pc|win(?:dows)?|linux|mac|market|android|web|compressed|demo|disc \d|cd ?\d|dvd ?\d|eng|esp|jpn|usa|eur))\s*$"));
    let mut t = EXT.replace(n.trim(), "").replace('_', " ");
    t = CORCHETES.replace_all(&t, " ").into_owned();
    loop {
        let x = VERSION.replace(&t, "").into_owned();
        if x == t || x.trim().is_empty() { break; }
        t = x;
    }
    t.split_whitespace().collect::<Vec<_>>().join(" ").trim_matches(['-', ' ']).to_string()
}

/// Para comparar: solo letras y números, y los romanos como cifras (God of War II = 2).
fn huella(n: &str) -> String {
    n.to_lowercase().split(|c: char| !c.is_alphanumeric()).map(|p| match p {
        "ii" => "2", "iii" => "3", "iv" => "4", "v" => "5", "vi" => "6", "vii" => "7", "viii" => "8", "ix" => "9",
        _ => p,
    }).flat_map(str::chars).map(|c| match c { 'á' => 'a', 'é' => 'e', 'í' => 'i', 'ó' => 'o', 'ú' | 'ü' => 'u', _ => c }).collect()
}

/// El título de Wikipedia sin su aclaración: «Doom (videojuego de 1993)» → «Doom».
fn sin_aclaracion(t: &str) -> &str {
    t.find(" (").filter(|_| t.ends_with(')')).map_or(t, |i| &t[..i])
}

fn elegir_steam(v: &Value, nombre: &str) -> Option<u64> {
    v["items"].as_array()?.iter().find(|x| huella(x["name"].as_str().unwrap_or("")) == huella(nombre))?["id"].as_u64()
}

static SAGA: LazyLock<Regex> = LazyLock::new(|| re(r"\bes una (?:saga|serie|franquicia)\b|\bis an? ([\w\- ]{0,50})(?:series|franchise)\b"));

/// Entre los artículos con ese nombre, el del juego (y el de esa consola); nunca una saga ni otra cosa.
fn elegir_wiki(v: &Value, nombre: &str, consola: &str) -> Option<Sinopsis> {
    let sistema = match consola { "ps1" => "PlayStation", "ps2" => "PlayStation 2", "ps3" => "PlayStation 3", "ps4" => "PlayStation 4", "psp" => "PlayStation Portable", _ => "" };
    let mut mejor: Option<(i32, Sinopsis)> = None;
    for p in v["query"]["pages"].as_array()? {
        let (titulo, texto) = (p["title"].as_str().unwrap_or(""), p["extract"].as_str().unwrap_or(""));
        if huella(sin_aclaracion(titulo)) != huella(nombre) || !p["pageprops"]["disambiguation"].is_null() || texto.len() < 60 {
            continue;
        }
        let inicio: String = texto.to_lowercase().chars().take(350).collect();
        if !["videojuego", "video game", "videogame", " game developed", " game published", " game by ", "visual novel", "novela visual", "jogo eletr", "jeu vid", "computerspiel", "videospiel", "videogioco", "ゲーム", "게임", "游戏", "遊戲"].iter().any(|k| inicio.contains(k))
            // «FIFA 14 es la 21.ª edición de la serie FIFA…»: no dice videojuego, pero sí para qué salió.
            && !["PlayStation", "Xbox", "Nintendo"].iter().any(|k| texto.contains(k)) {
            continue;
        }
        // «Es una franquicia…», no «es un juego de la franquicia…».
        let saga = SAGA.captures(&inicio).is_some_and(|c| !c.get(1).is_some_and(|m| m.as_str().contains(" in ") || m.as_str().contains(" of ")));
        // Una saga no describe ESTE juego.
        if saga {
            continue;
        }
        let suya = !sistema.is_empty() && (texto.contains(sistema) || (consola == "psp" && texto.contains("PSP")));
        // Hay varios con ese nombre («de 2018») y este no salió en su consola: es otro.
        if !sistema.is_empty() && !suya && titulo.contains('(') {
            continue;
        }
        let puntos = if suya { 3 } else { 0 }
            - p["index"].as_i64().unwrap_or(0).min(20) as i32 / 10;
        if mejor.as_ref().is_none_or(|(m, _)| puntos > *m) {
            mejor = Some((puntos, Sinopsis::nueva(limpiar(texto), "Wikipedia", p["fullurl"].as_str().unwrap_or("").into())));
        }
    }
    mejor.map(|x| x.1)
}

fn elegir_vndb(v: &Value, nombre: &str) -> Option<Sinopsis> {
    static CODIGO: LazyLock<Regex> = LazyLock::new(|| re(r"(?is)\[spoiler\].*?\[/spoiler\]|\[/?(?:url|b|i|u|s|raw|quote|code)(?:=[^\]]*)?\]"));
    static ORIGEN: LazyLock<Regex> = LazyLock::new(|| re(r"(?is)\s*\[(?:from|edited from|based on|translated)[^\]]*\]\s*$"));
    let h = huella(nombre);
    let x = v["results"].as_array()?.iter().find(|x| {
        [&x["title"], &x["alttitle"]].into_iter().chain(x["titles"].as_array().into_iter().flatten().map(|t| &t["title"])).chain(x["aliases"].as_array().into_iter().flatten()).any(|t| t.as_str().is_some_and(|t| huella(t) == h))
    })?;
    let t = CODIGO.replace_all(x["description"].as_str()?, "").into_owned();
    let t = limpiar(&ORIGEN.replace(&t, ""));
    (!t.is_empty()).then(|| Sinopsis::nueva(t, "VNDB", format!("https://vndb.org/{}", x["id"].as_str().unwrap_or(""))))
}

async fn pedir(r: reqwest::RequestBuilder) -> Result<Value, String> {
    r.send().await.and_then(|r| r.error_for_status()).map_err(|e| e.without_url().to_string())?.json().await.map_err(|e| e.without_url().to_string())
}

/// La de Steam y si de verdad está en ese idioma: sin traducción, Steam contesta en inglés.
async fn steam(c: &reqwest::Client, n: &str, idioma: &str) -> Result<Option<(Sinopsis, bool)>, String> {
    let l = match idioma { "es" => "spanish", "pt" => "brazilian", "fr" => "french", "de" => "german", "it" => "italian", "ja" => "japanese", "ko" => "koreana", "zh" => "schinese", _ => "english" };
    let v = pedir(c.get("https://store.steampowered.com/api/storesearch/").query(&[("term", n), ("l", "english"), ("cc", "US")])).await?;
    let Some(id) = elegir_steam(&v, n) else { return Ok(None) };
    let id = id.to_string();
    let en = async |l: &str| {
        let v = pedir(c.get("https://store.steampowered.com/api/appdetails").query(&[("appids", id.as_str()), ("l", l), ("cc", "US")])).await?;
        Ok::<_, String>(limpiar(v[&id]["data"]["short_description"].as_str().unwrap_or("")))
    };
    let t = en(l).await?;
    let suyo = l == "english" || en("english").await.is_ok_and(|i| i != t);
    Ok((!t.is_empty()).then(|| (Sinopsis::nueva(t, "Steam", format!("https://store.steampowered.com/app/{id}/")), suyo)))
}

const CAMPOS_WIKI: [(&str, &str); 8] = [
    ("action", "query"), ("format", "json"), ("formatversion", "2"), ("inprop", "url"),
    ("ppprop", "disambiguation"), ("exintro", "1"), ("explaintext", "1"), ("exlimit", "10"),
];

/// `suyo`: el idioma de la persona. Si el artículo hallado en otro idioma tiene su versión en ese, se
/// trae esa: a veces el juego se llama distinto y por nombre no sale.
async fn wikipedia(c: &reqwest::Client, n: &str, consola: &str, idioma: &str, suyo: &str) -> Result<Option<Sinopsis>, String> {
    let busca = format!("{n} {}", match idioma { "es" => "videojuego", "en" => "video game", _ => "" });
    let v = pedir(c.get(format!("https://{idioma}.wikipedia.org/w/api.php")).query(&CAMPOS_WIKI).query(&[
        ("prop", "extracts|info|pageprops|langlinks"), ("lllang", suyo), ("lllimit", "20"), ("generator", "search"), ("gsrsearch", busca.trim()), ("gsrlimit", "10"),
    ])).await?;
    let Some(x) = elegir_wiki(&v, n, consola) else { return Ok(None) };
    if idioma != suyo {
        if let Some(t) = titulo_en(&v, &x.enlace) {
            let v = pedir(c.get(format!("https://{suyo}.wikipedia.org/w/api.php")).query(&CAMPOS_WIKI).query(&[("prop", "extracts|info"), ("titles", t)])).await;
            let suya = v.ok().and_then(|v| {
                let p = &v["query"]["pages"][0];
                let t = limpiar(p["extract"].as_str()?);
                (t.len() >= 60).then(|| Sinopsis::nueva(t, "Wikipedia", p["fullurl"].as_str().unwrap_or("").into()))
            });
            return Ok(Some(suya.unwrap_or(x)));
        }
    }
    Ok(Some(x))
}

/// El título, en el otro idioma, del artículo con esa dirección.
fn titulo_en<'a>(v: &'a Value, enlace: &str) -> Option<&'a str> {
    v["query"]["pages"].as_array()?.iter().find(|p| p["fullurl"] == enlace)?["langlinks"][0]["title"].as_str()
}

async fn vndb(c: &reqwest::Client, n: &str) -> Result<Option<Sinopsis>, String> {
    let v = pedir(c.post("https://api.vndb.org/kana/vn").json(&json!({ "filters": ["search", "=", n], "fields": "title,alttitle,titles.title,aliases,description", "results": 10 }))).await?;
    Ok(elegir_vndb(&v, n))
}

/// La sinopsis y si es la definitiva: si un sitio falló, quizá otro día haya una mejor y no se guarda.
pub async fn en_internet(nombre: &str, consola: &str, idioma: &str) -> Result<Option<(Sinopsis, bool)>, String> {
    let n = para_buscar(nombre);
    if huella(&n).chars().count() < 2 {
        return Ok(None);
    }
    let idioma = if ["es", "pt", "fr", "de", "it", "ja", "ko", "zh"].contains(&idioma) { idioma } else { "en" };
    let c = reqwest::Client::builder().connect_timeout(Duration::from_secs(6)).timeout(Duration::from_secs(9))
        .user_agent(concat!("REX-movil/", env!("CARGO_PKG_VERSION"))).build().map_err(|e| e.to_string())?;
    let (mut fallo, mut contesto, mut en_ingles) = (None, false, None);
    // En consola no se mira Steam: allá «God of War» es el de 2018, no el de PS2.
    let sitios: &[&str] = if consola.is_empty() { &["steam", "wiki", "vndb", "wiki-en"] } else { &["wiki", "wiki-en"] };
    for s in sitios {
        // Con la de Steam en inglés solo sirve otra si está en el idioma de la persona.
        if en_ingles.is_some() && *s == "vndb" {
            continue;
        }
        let r = match *s {
            "steam" => match steam(&c, &n, idioma).await {
                Ok(Some((x, false))) => { en_ingles = Some(x); Ok(None) }
                r => r.map(|x| x.map(|x| x.0)),
            },
            "wiki" => wikipedia(&c, &n, consola, idioma, idioma).await,
            "wiki-en" if idioma != "en" => wikipedia(&c, &n, consola, "en", idioma).await,
            "vndb" => vndb(&c, &n).await,
            _ => continue,
        };
        match r {
            Ok(Some(x)) if en_ingles.is_some() && x.idioma != idioma => contesto = true,
            Ok(Some(x)) => return Ok(Some((x, fallo.is_none()))),
            Ok(None) => contesto = true,
            Err(e) => fallo = Some(e),
        }
    }
    match fallo {
        f if en_ingles.is_some() => Ok(en_ingles.map(|x| (x, f.is_none()))),
        Some(e) if !contesto => Err(format!("No pude buscar la sinopsis: {e}")),
        _ => Ok(None),
    }
}

/* ---------------- guardado y comandos ---------------- */

static GUARDA: Mutex<()> = Mutex::new(());

fn archivo(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("sinopsis.json"))
}

fn todas(p: &Path) -> BTreeMap<String, Sinopsis> {
    fs::read(p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Guarda (o quita, con None). Lo que escribió la persona solo lo cambia ella (`suya`).
fn poner(p: &Path, clave: &str, s: Option<Sinopsis>, suya: bool) -> Result<Option<Sinopsis>, String> {
    if clave.is_empty() || clave.len() > 2000 {
        return Err("Clave de juego no válida".into());
    }
    let _uno = GUARDA.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = todas(p);
    if let Some(x) = m.get(clave).filter(|x| x.fuente == "mia" && !suya) {
        return Ok(Some(x.clone()));
    }
    match &s {
        Some(x) => m.insert(clave.into(), x.clone()),
        None => m.remove(clave),
    };
    if let Some(d) = p.parent() {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    rex_ps1::partidas::escribir(p, &serde_json::to_vec(&m).map_err(|e| e.to_string())?)?;
    Ok(s)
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
    aparte(move || poner(&p, &clave, Some(s), false)).await
}

/// La que escribe la persona. Vacía = se quita.
#[tauri::command]
pub async fn sinopsis_guardar(app: AppHandle, clave: String, texto: String) -> Result<Option<Sinopsis>, String> {
    let p = archivo(&app)?;
    let t: String = texto.trim().chars().take(TOPE).collect();
    let s = (!t.is_empty()).then(|| Sinopsis::nueva(t, "mia", String::new()));
    aparte(move || poner(&p, &clave, s, true)).await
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
    aparte(move || poner(&p, &clave, Some(sinopsis), false)).await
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

    #[test]
    fn idiomas() {
        assert_eq!(idioma_de("Forge your own path in Hollow Knight! An epic action adventure through a vast ruined kingdom of insects and heroes."), "en");
        assert_eq!(idioma_de("Una aventura épica a través de un vasto reino de insectos y héroes que se encuentra en ruinas."), "es");
        assert_eq!(idioma_de("Uma aventura em um reino que não é o seu, com os amigos e as armas do rei."), "pt");
        assert_eq!((idioma_de("プレイヤーは学園で少女と出会う"), idioma_de("RPG 2003"), idioma_de("Hecho por X")), ("ja", "", ""));
        // Lo guardado por la v0.45 no trae estos campos.
        let s: Sinopsis = serde_json::from_str(r#"{"texto":"a","fuente":"Steam","enlace":""}"#).unwrap();
        assert!(!s.traducida && s.idioma.is_empty());
        let v = json!({ "query": { "pages": [{ "fullurl": "a" }, { "fullurl": "b", "langlinks": [{ "lang": "es", "title": "Otro nombre" }] }] } });
        assert_eq!((titulo_en(&v, "b"), titulo_en(&v, "a")), (Some("Otro nombre"), None));
    }

    #[test]
    fn nombres() {
        for (a, b) in [("FIFA 14 (Europe) [En,Es].iso", "FIFA 14"), ("MyGame-1.0-pc", "MyGame"), ("Summer_Days v0.8b", "Summer Days"), ("Persona 5", "Persona 5"), ("Half-Life 2", "Half-Life 2"), ("1.0", "1.0")] {
            assert_eq!(para_buscar(a), b);
        }
        assert_eq!(huella("God of War II"), huella("God of War 2"));
        assert_eq!(huella("Dragon Ball Z: Budokai Tenkaichi 3"), huella("Dragon Ball Z Budokai Tenkaichi 3"));
        assert_ne!(huella("FIFA 14"), huella("FIFA 15"));
    }

    #[test]
    fn nunca_la_de_otro_juego() {
        let largo = " Texto de relleno para que el artículo tenga largo suficiente.";
        let pag = |i: i64, t: &str, x: &str| json!({ "index": i, "title": t, "extract": format!("{x}{largo}"), "fullurl": format!("u{i}") });
        let v = json!({ "query": { "pages": [
            pag(1, "God of War", "God of War es una franquicia de videojuegos para PlayStation 2."),
            pag(2, "God of War (videojuego de 2018)", "God of War es un videojuego para PlayStation 4."),
            pag(3, "God of War (videojuego de 2005)", "God of War es un videojuego para PlayStation 2."),
            pag(4, "God of War II", "Es un videojuego para PlayStation 2."),
            pag(5, "Clannad", "Clannad es un grupo musical irlandés."),
        ] } });
        assert_eq!(elegir_wiki(&v, "God of War", "ps2").unwrap().enlace, "u3");
        assert_eq!(elegir_wiki(&v, "God of War 2", "ps2").unwrap().enlace, "u4");
        assert!(elegir_wiki(&v, "Clannad", "").is_none() && elegir_wiki(&v, "God of War III", "ps3").is_none());
        assert!(elegir_wiki(&json!({}), "x", "").is_none());
        let solo = json!({ "query": { "pages": [pag(1, "God of War (videojuego de 2018)", "Es un videojuego para PlayStation 4.")] } });
        assert!(elegir_wiki(&solo, "God of War", "ps2").is_none() && elegir_wiki(&solo, "God of War", "").is_some());
        let v = json!({ "query": { "pages": [
            pag(1, "FIFA 14", "FIFA 14 es la 21.ª edición de la serie FIFA de EA Sports. Salió en PlayStation 2."),
            pag(2, "God of War III", "God of War III is a 2010 action-adventure game developed by Santa Monica Studio, the fifth game in the God of War franchise."),
            pag(3, "Halo", "Halo is a military science fiction video game series and franchise."),
        ] } });
        assert!(elegir_wiki(&v, "FIFA 14", "ps2").is_some() && elegir_wiki(&v, "God of War 3", "ps3").is_some() && elegir_wiki(&v, "Halo", "").is_none());
        let s = json!({ "items": [{ "id": 1, "name": "Portal 2" }, { "id": 400, "name": "Portal™" }] });
        assert_eq!((elegir_steam(&s, "Portal"), elegir_steam(&s, "Porta")), (Some(400), None));
        let n = json!({ "results": [{ "id": "v4", "title": "Clannad", "alttitle": null, "titles": [], "aliases": [], "description": "Tomoya [url=/c1]meets[/url] Nagisa.\n\n[From [url=x]Wiki[/url]]" }] });
        assert_eq!(elegir_vndb(&n, "CLANNAD").unwrap().texto, "Tomoya meets Nagisa.");
    }

    #[test]
    fn la_escrita_a_mano_manda() {
        let d = std::env::temp_dir().join(format!("rex_sinopsis_{}", std::process::id()));
        let p = d.join("s.json");
        let s = |f: &str| Some(Sinopsis::nueva(f.into(), f, String::new()));
        poner(&p, "a", s("mia"), true).unwrap();
        assert_eq!(poner(&p, "a", s("Steam"), false).unwrap(), s("mia"));
        poner(&p, "a", None, true).unwrap();
        assert!(todas(&p).is_empty());
        let _ = fs::remove_dir_all(d);
    }

    /// Respuestas reales guardadas: REX_WIKI=carpeta con 1.json (God of War) y 2.json (FIFA 14).
    #[test]
    #[ignore]
    fn respuestas_reales() {
        let d = PathBuf::from(std::env::var("REX_WIKI").unwrap());
        let v = |n: &str| serde_json::from_slice::<Value>(&fs::read(d.join(n)).unwrap()).unwrap();
        println!("{:?}", [elegir_wiki(&v("1.json"), "God of War", "ps2"), elegir_wiki(&v("1.json"), "God of War 2", "ps2"), elegir_wiki(&v("2.json"), "FIFA 14", "ps2"), elegir_wiki(&v("4.json"), "God of War Chains of Olympus", "psp")].map(|x| x.map(|x| (x.enlace, x.texto.chars().take(60).collect::<String>()))));
    }

    /// Con internet de verdad: cargo test sinopsis -- --ignored --nocapture
    #[tokio::test]
    #[ignore]
    async fn en_los_sitios() {
        for (n, c) in [("God of War", "ps2"), ("FIFA 14", "ps2"), ("Dragon Ball Z Budokai Tenkaichi 3", "ps2"), ("God of War Chains of Olympus", "psp"), ("Final Fantasy VII", "ps1"), ("Hollow Knight", ""), ("Clannad", ""), ("Evenicle", ""), ("Doki Doki Literature Club!", ""), ("Zzqx inventado", "")] {
            println!("== {n} [{c}] {:?}", en_internet(n, c, "es").await);
        }
    }
}
