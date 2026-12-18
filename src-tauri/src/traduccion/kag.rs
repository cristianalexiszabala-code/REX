//! Guiones KAG: los .ks de TyranoScript/TyranoBuilder y de Kirikiri (KAG3).
//! Ambos motores escriben igual: etiquetas [r] [l] [p] o líneas @tag, *etiquetas de salto,
//! ; comentarios y [iscript]…[endscript]. Aquí se decide qué se ve en pantalla y se
//! reescribe solo eso. Mismas reglas que el traductor del celular (tyrano.rs). Firmado: CAZU
use regex::Regex;
use std::io::Read;
use std::sync::LazyLock;

static ATRIB: LazyLock<Regex> = LazyLock::new(|| {
    // [tag …] o @tag …; valor con comillas dobles, simples o sin comillas; salta x=&f.a[1].
    Regex::new(r#"(?i)(?:\[|^\s*@)(glink|button|ptext|mtext|chara_new)\b(?:[^\]\["']|"[^"]*"|'[^']*'|\[[^\]]*\])*?\b(text|jname)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s\]"']+))"#).unwrap()
});

/// Valor del atributo (grupo 3 = "…", 4 = '…', 5 = sin comillas).
fn valor<'a>(c: &regex::Captures<'a>) -> (regex::Match<'a>, usize) {
    (3..=5).find_map(|g| c.get(g).map(|m| (m, g))).unwrap()
}

/// Quita las etiquetas [..] aunque lleven corchetes dentro (x=&tf.x[1]) o comillas.
fn sin_etiquetas(s: &str) -> String {
    let (mut out, mut hondo, mut comilla) = (String::new(), 0u32, None);
    for c in s.chars() {
        if hondo == 0 {
            if c == '[' {
                hondo = 1;
            } else {
                out.push(c);
            }
        } else if let Some(q) = comilla {
            if c == q {
                comilla = None;
            }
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

fn tiene_letras(s: &str) -> bool {
    s.chars().any(|c| c.is_alphabetic())
}

pub fn partes(texto: &str) -> Vec<(usize, String, String)> {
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
                let m = valor(&c).0.as_str();
                if tiene_letras(m) {
                    v.push((i, format!("A{k}"), m.to_string()));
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


/// Textos que se ven en un guion .ks (en orden, con repetidos).
pub fn textos(cuerpo: &str) -> Vec<String> {
    partes(cuerpo).into_iter().map(|p| p.2).collect()
}

/// Devuelve el guion con lo traducido puesto y cuántos textos cambió.
pub fn reescribir(cuerpo: &str, buscar: &dyn Fn(&str) -> Option<String>) -> (String, usize) {
    let fin = if cuerpo.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lineas: Vec<String> = cuerpo.lines().map(String::from).collect();
    let mut n = 0;
    // Primero la línea entera y luego sus atributos, para que la línea no pise lo traducido.
    let mut todas = partes(cuerpo);
    todas.sort_by_key(|p| (p.0, p.1 != "L"));
    for (i, parte, texto) in todas {
        let Some(nuevo) = buscar(&texto).filter(|t| t != &texto) else { continue };
        let linea = &lineas[i];
        let sangria = &linea[..linea.len() - linea.trim_start().len()];
        if parte == "L" {
            lineas[i] = format!("{sangria}{}", nuevo.replace('\n', " "));
            n += 1;
        } else if let Ok(k) = parte[1..].parse::<usize>() {
            // Solo el valor del atributo; las comillas del texto nuevo pasan a ' .
            let limpio = nuevo.replace(['\n', ']'], " ");
            if let Some(c) = ATRIB.captures_iter(linea).nth(k) {
                let (m, g) = valor(&c);
                let limpio = match g {
                    3 => limpio.replace('"', "'"),
                    4 => limpio.replace('\'', "’"),
                    _ => format!("\"{}\"", limpio.replace('"', "'")),
                };
                let mut s = linea.clone();
                s.replace_range(m.range(), &limpio);
                lineas[i] = s;
                n += 1;
            }
        }
    }
    let mut salida = lineas.join(fin);
    if cuerpo.ends_with('\n') {
        salida.push_str(fin);
    }
    (salida, n)
}

/// Lee un .ks como texto: UTF-8 (con o sin BOM), UTF-16 con BOM, Shift-JIS, o el cifrado
/// simple de Kirikiri (cabecera FE FE modo FF FE). None = no es texto (archivo cifrado).
pub fn decodificar(b: &[u8]) -> Option<String> {
    if b.len() >= 5 && b[0] == 0xFE && b[1] == 0xFE && b[3] == 0xFF && b[4] == 0xFE {
        return descifrar_krkr(b[2], &b[5..]);
    }
    if let Some(r) = b.strip_prefix(&[0xFF, 0xFE]) {
        return utf16(r);
    }
    let b = b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(b);
    if let Ok(s) = std::str::from_utf8(b) {
        return Some(s.to_string());
    }
    let (s, _, malo) = encoding_rs::SHIFT_JIS.decode(b);
    (!malo).then(|| s.into_owned())
}

fn utf16(b: &[u8]) -> Option<String> {
    let v: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16(&v).ok()
}

fn descifrar_krkr(modo: u8, d: &[u8]) -> Option<String> {
    let mut v: Vec<u16> = match modo {
        0 | 1 => d.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect(),
        2 => {
            if d.len() < 16 {
                return None;
            }
            let mut out = Vec::new();
            // Tope de 64 MB: un .ks real pesa KB; así un archivo dañado no llena la RAM.
            flate2::read::ZlibDecoder::new(&d[16..]).take(64 << 20).read_to_end(&mut out).ok()?;
            let s = utf16(out.strip_prefix(&[0xFF, 0xFE]).unwrap_or(&out))?;
            return Some(s);
        }
        _ => return None,
    };
    for c in v.iter_mut() {
        if modo == 0 {
            if *c >= 0x20 {
                *c ^= ((*c & 0xFE) << 8) ^ 1;
            }
        } else {
            *c = ((*c & 0xAAAA) >> 1) | ((*c & 0x5555) << 1);
        }
    }
    String::from_utf16(&v).ok()
}

/// Un .ks en UTF-16 con BOM: Kirikiri lo lee siempre y caben las tildes y la ñ.
pub fn utf16_bom(s: &str) -> Vec<u8> {
    let mut b = vec![0xFF, 0xFE];
    for u in s.encode_utf16() {
        b.extend_from_slice(&u.to_le_bytes());
    }
    b
}

/// Que el texto sea de verdad un guion (no basura de un archivo cifrado).
pub fn parece_guion(s: &str) -> bool {
    let total = s.chars().count().max(1);
    let raros = s.chars().filter(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t')).count();
    raros * 50 < total
}

#[cfg(test)]
mod pruebas {
    use super::*;
    const KS: &str = "*start\n[cm]\n; comentario\n#akane\nHello there![l][r]\nHow are you?[p]\n[glink color=\"blue\" text=\"Go left\" target=*a]\n[chara_new name=\"akane\" jname=\"Akane\" storage=\"a.png\"]\n[iscript]\nf.x = \"no traducir\";\n[endscript]\n[font size=30]Big words[resetfont]\n@jump target=*b\n";

    #[test]
    fn etiquetas_con_corchetes_dentro() {
        let ks = "[button graphic=&mp.g[0] x=&tf.x[1] exp=\"a = 'b]'\" target=*c]\n\t[image storage=&tf.cg[tf.i] folder=\"bg\" ]\n[emb exp=\"f.n[0]\"]Hola[p]\n";
        assert_eq!(textos(ks), ["[emb exp=\"f.n[0]\"]Hola[p]"]);
    }

    #[test]
    fn saca_lo_que_se_ve() {
        assert_eq!(textos(KS), ["Hello there![l][r]", "How are you?[p]", "Go left", "Akane", "[font size=30]Big words[resetfont]"]);
    }

    #[test]
    fn reescribe_solo_lo_traducido() {
        let (s, n) = reescribir(KS, &|t| match t {
            "Hello there![l][r]" => Some("¡Hola![l][r]".into()),
            "Go left" => Some("Ve a la \"izquierda\"".into()),
            _ => None,
        });
        assert_eq!(n, 2);
        assert!(s.contains("\n¡Hola![l][r]\n") && s.contains("text=\"Ve a la 'izquierda'\""));
        assert!(s.contains("f.x = \"no traducir\";") && s.ends_with("@jump target=*b\n"));
    }

    #[test]
    fn opciones_con_arroba_comillas_simples_y_sin_comillas() {
        let ks = "@glink text=\"Yes\" target=*a\n[glink x=&f.a[1] text='No way' target=*b]\n[glink text=Run target=*c]\n[ptext text=\"Title\"]Hello[p]\n";
        assert_eq!(textos(ks), ["Yes", "No way", "Run", "Title", "[ptext text=\"Title\"]Hello[p]"]);
        let (s, n) = reescribir(ks, &|t| match t {
            "Yes" => Some("Sí".into()),
            "No way" => Some("Ni de 'broma'".into()),
            "Run" => Some("Corre ya".into()),
            "Title" => Some("Título".into()),
            "[ptext text=\"Title\"]Hello[p]" => Some("[ptext text=\"Title\"]Hola[p]".into()),
            _ => None,
        });
        assert_eq!(n, 5);
        assert_eq!(s, "@glink text=\"Sí\" target=*a\n[glink x=&f.a[1] text='Ni de ’broma’' target=*b]\n[glink text=\"Corre ya\" target=*c]\n[ptext text=\"Título\"]Hola[p]\n");
    }

    /// Con guiones reales: REX_KS_DIR=<carpeta con .ks> cargo test --lib kag -- --ignored --nocapture
    #[test]
    #[ignore]
    fn guiones_reales() {
        let dir = std::env::var("REX_KS_DIR").unwrap();
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let s = decodificar(&std::fs::read(e.path()).unwrap()).unwrap();
            let t = textos(&s);
            println!("== {} ({} textos)", e.file_name().to_string_lossy(), t.len());
            for x in t.iter().take(8) {
                println!("   {x}");
            }
            let (otra, n) = reescribir(&s, &|_| Some("X".into()));
            assert_eq!(n, t.len());
            assert_eq!(otra.lines().count(), s.lines().count());
        }
    }

    #[test]
    fn lee_codificaciones_y_cifrado_simple() {
        let (sjis, _, _) = encoding_rs::SHIFT_JIS.encode("こんにちは[p]");
        assert_eq!(decodificar(&sjis).unwrap(), "こんにちは[p]");
        assert_eq!(decodificar(&utf16_bom("Hola ñ")).unwrap(), "Hola ñ");
        // Modo 1 de Kirikiri: bits pares e impares intercambiados.
        let mut c = vec![0xFE, 0xFE, 1, 0xFF, 0xFE];
        for u in "Hi[p]".encode_utf16() {
            let x = ((u & 0xAAAA) >> 1) | ((u & 0x5555) << 1);
            c.extend_from_slice(&x.to_le_bytes());
        }
        assert_eq!(decodificar(&c).unwrap(), "Hi[p]");
    }
}
