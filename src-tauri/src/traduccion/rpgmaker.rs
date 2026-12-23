//! Textos de RPG Maker MV y MZ (archivos JSON de la carpeta data).
//! Saca cada texto con su "dirección" (puntero JSON) para poder volver a escribirlo.

use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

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
}

/// data/ (MZ) o www/data/ (MV), también si el juego está en una subcarpeta.
pub fn carpeta_data(juego: &Path) -> Option<PathBuf> {
    let mut bases = vec![juego.to_path_buf()];
    if let Ok(rd) = fs::read_dir(juego) {
        bases.extend(rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()));
    }
    for b in bases {
        for d in ["data", "www/data"] {
            let p = b.join(d);
            if p.join("System.json").is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// ¿Vale la pena traducir? Tiene letras, no es solo una etiqueta y no parece código ni una ruta.
/// Además, solo se leen campos que se ven en pantalla (nombres, descripciones, menús y diálogos):
/// nunca notas, scripts (355/356), comandos de plugin, nombres de imágenes o sonidos.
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
            v.push(Linea {
                archivo: archivo.into(),
                puntero,
                texto: s.into(),
                resto: Vec::new(),
                ancho: 0,
                hablante: None,
                cara: None,
            });
        }
    }
}

/// Comandos de evento con texto: 401 (diálogo), 405 (texto que sube), 102 (opciones),
/// 402 (rama de opción), 101 (nombre de quien habla, en MZ).
fn comandos(v: &mut Vec<Linea>, archivo: &str, base: &str, lista: &Value) {
    let mut hablante: Option<String> = None;
    let mut cara = false;
    for (i, c) in lista.as_array().into_iter().flatten().enumerate() {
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
                dialogo(v, archivo, renglones, hablante.clone(), caja);
            }
            Some(102) => {
                for (k, o) in p[0].as_array().into_iter().flatten().enumerate() {
                    agregar(v, archivo, format!("{b}/0/{k}"), o);
                }
            }
            Some(402) => agregar(v, archivo, format!("{b}/1"), &p[1]),
            // Cambiar nombre (320), apodo (324) y perfil (325) de un personaje.
            Some(320) | Some(324) | Some(325) => agregar(v, archivo, format!("{b}/1"), &p[1]),
            // MZ: comando de plugin con argumentos de texto que se ven (texto, mensaje, título…).
            Some(357) => {
                for (k, val) in p[3].as_object().into_iter().flatten() {
                    if ARG_TEXTO.is_match(k) {
                        agregar(v, archivo, format!("{b}/3/{}", esc(k)), val);
                    }
                }
            }
            Some(101) => {
                cara = p[0].as_str().is_some_and(|s| !s.trim().is_empty());
                hablante = p[4].as_str().map(str::trim).filter(|n| !n.is_empty()).map(String::from);
                agregar(v, archivo, format!("{b}/4"), &p[4]);
            }
            _ => {}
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
fn dialogo(v: &mut Vec<Linea>, archivo: &str, renglones: Vec<(String, String)>, hablante: Option<String>, cara: Option<bool>) {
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
            v.push(Linea {
                archivo: archivo.into(),
                puntero: renglones[i].0.clone(),
                texto: if i == j { renglones[i].1.clone() } else { texto },
                resto: renglones[i + 1..=j].iter().map(|(p, _)| p.clone()).collect(),
                ancho,
                hablante: hablante.clone(),
                cara,
            });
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
    v
}

/// Todos los textos del juego.
pub fn extraer(data: &Path) -> Result<Vec<Linea>, String> {
    let mut todo = Vec::new();
    let mut nombres: Vec<String> = fs::read_dir(data)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".json"))
        .collect();
    nombres.sort();
    for n in nombres {
        let texto = fs::read_to_string(data.join(&n)).map_err(|e| format!("{n}: {e}"))?;
        let json: Value = serde_json::from_str(texto.trim_start_matches('\u{feff}'))
            .map_err(|e| format!("{n} no es JSON válido: {e}"))?;
        todo.extend(extraer_archivo(&n, &json));
    }
    Ok(todo)
}

/// Escribe las traducciones en un archivo. `buscar` devuelve la traducción de un texto.
pub fn reescribir(
    ruta: &Path,
    nombre: &str,
    buscar: &dyn Fn(&str) -> Option<String>,
) -> Result<usize, String> {
    let texto = fs::read_to_string(ruta).map_err(|e| e.to_string())?;
    let mut json: Value =
        serde_json::from_str(texto.trim_start_matches('\u{feff}')).map_err(|e| e.to_string())?;
    let lineas = extraer_archivo(nombre, &json);
    let caja = caja(ruta.parent().unwrap_or(Path::new(".")));
    let mut n = 0;
    for l in lineas {
        if let Some(t) = buscar(&l.texto) {
            let cuantos = l.resto.len() + 1;
            let partes = match l.cara {
                // Diálogo: al ancho real del cuadro, para que nada se salga por la derecha.
                Some(c) => repartir(&t, cuantos, if c { caja.con_cara } else { caja.sin_cara }),
                None if l.resto.is_empty() => vec![t],
                None => repartir(&t, cuantos, l.ancho.clamp(30, 70)),
            };
            let punteros = std::iter::once(&l.puntero).chain(&l.resto);
            for (p, t) in punteros.zip(partes) {
                if let Some(v) = json.pointer_mut(p) {
                    *v = Value::String(t);
                    n += 1;
                }
            }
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
        reescribir(&ruta, "Map001.json", &|_| Some(largo.into())).unwrap();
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
