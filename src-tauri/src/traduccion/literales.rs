//! Textos entre comillas dentro de código JavaScript (RPG Maker MV/MZ) y Ruby (XP/VX/Ace):
//! encontrarlos, saber si el juego los compara y volver a escribirlos sin romper el código.
//! Ante cualquier duda, no se traduce. · CAZU

use std::collections::HashSet;

#[derive(Debug, PartialEq)]
pub enum Ficha {
    Id(String),
    Signo(&'static str),
    /// `ini..fin` es lo de dentro de las comillas. `valor` es None si lleva `${}`, `#{}` o
    /// escapes que no se saben volver a escribir igual.
    Cadena { ini: usize, fin: usize, comilla: char, valor: Option<String> },
    Otro,
}

impl Ficha {
    pub fn es(&self, s: &str) -> bool {
        match self {
            Ficha::Id(x) => x == s,
            Ficha::Signo(x) => *x == s,
            _ => false,
        }
    }
}

const SIGNOS: &[&str] = &[
    "===", "!==", "==", "!=", "=>", "<=", ">=", "=~", "&&", "||", "(", ")", "[", "]", "{", "}", ",", ".", ";", ":", "=", "+", "-", "*", "/", "<", ">", "!", "?", "&", "|", "%", "^", "~", "@", "\n",
];

const ANTES_DE_EXPRESION: &[&str] = &["return", "typeof", "case", "when", "if", "unless", "and", "or", "not", "while", "until", "elsif", "else", "then"];

/// ¿Aquí puede empezar una expresión regular (y no es una división)?
fn pide_valor(v: &[Ficha]) -> bool {
    match v.last() {
        None => true,
        Some(Ficha::Signo(s)) => !matches!(*s, ")" | "]" | "}"),
        Some(Ficha::Id(i)) => ANTES_DE_EXPRESION.contains(&i.as_str()),
        _ => false,
    }
}

/// Final (la posición de la comilla de cierre) de una cadena que empieza en `i` (tras abrir).
/// Devuelve también si lleva interpolación. None: no se cierra.
fn cerrar(b: &[u8], mut i: usize, abre: u8, cierra: u8, interpola: Option<u8>) -> Option<(usize, bool)> {
    let (mut hondo, mut hay) = (0u32, false);
    while i < b.len() {
        let c = b[i];
        if c == b'\\' {
            i += 2;
            continue;
        }
        if interpola.is_some_and(|m| c == m) && b.get(i + 1) == Some(&b'{') {
            hay = true;
            let mut llaves = 1u32;
            i += 2;
            while i < b.len() && llaves > 0 {
                match b[i] {
                    b'{' => llaves += 1,
                    b'}' => llaves -= 1,
                    q @ (b'"' | b'\'' | b'`') => i = cerrar(b, i + 1, q, q, None)?.0,
                    b'\\' => i += 1,
                    _ => {}
                }
                i += 1;
            }
            continue;
        }
        if abre != cierra && c == abre {
            hondo += 1;
        } else if c == cierra {
            if hondo == 0 {
                return Some((i, hay));
            }
            hondo -= 1;
        }
        i += 1;
    }
    None
}

/// El texto tal como lo verá el juego.
fn leer(dentro: &str, comilla: char, ruby: bool) -> Option<String> {
    let mut v = String::with_capacity(dentro.len());
    let mut it = dentro.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            v.push(c);
            continue;
        }
        let e = it.next()?;
        if ruby && comilla == '\'' {
            if !matches!(e, '\\' | '\'') {
                v.push('\\');
            }
            v.push(e);
            continue;
        }
        match e {
            'n' => v.push('\n'),
            '\\' | '"' | '\'' => v.push(e),
            '`' | '$' if !ruby => v.push(e),
            '#' if ruby => v.push(e),
            _ => return None,
        }
    }
    Some(v)
}

/// El texto listo para ir entre esas comillas.
pub fn escapar(t: &str, comilla: char, ruby: bool) -> String {
    let mut v = String::with_capacity(t.len() + 8);
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\r' => {}
            '\\' => v.push_str("\\\\"),
            c if c == comilla => {
                v.push('\\');
                v.push(c);
            }
            // En Ruby con comillas simples «\n» no es un salto.
            '\n' if ruby && comilla == '\'' => v.push(' '),
            '\n' => v.push_str("\\n"),
            '\u{2028}' | '\u{2029}' if !ruby => v.push(' '),
            '$' if comilla == '`' && it.peek() == Some(&'{') => v.push_str("\\$"),
            '#' if ruby && comilla == '"' && matches!(it.peek(), Some('{' | '@' | '$')) => v.push_str("\\#"),
            c => v.push(c),
        }
    }
    v
}

fn letra(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

/// Parte el código en fichas. None: hay algo que no se entiende (mejor no tocar nada).
pub fn fichas(s: &str, ruby: bool) -> Option<Vec<Ficha>> {
    let b = s.as_bytes();
    let mut v: Vec<Ficha> = Vec::new();
    let mut heredocs: Vec<String> = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        let inicio_linea = i == 0 || b[i - 1] == b'\n';
        let resto = &s[i..];
        if ruby && inicio_linea && resto.starts_with("=begin") {
            i += resto.find("\n=end")? + 5;
            i += s[i..].find('\n').unwrap_or(s.len() - i);
            continue;
        }
        if ruby && inicio_linea && resto.starts_with("__END__") {
            break;
        }
        if c == b'\n' {
            if ruby {
                v.push(Ficha::Signo("\n"));
            }
            i += 1;
            for fin in heredocs.drain(..) {
                loop {
                    if i >= b.len() {
                        return None;
                    }
                    let f = s[i..].find('\n').map_or(b.len(), |x| i + x);
                    let listo = s[i..f].trim() == fin;
                    i = (f + 1).min(b.len());
                    if listo {
                        break;
                    }
                }
            }
            continue;
        }
        if c.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if (ruby && c == b'#') || (!ruby && resto.starts_with("//")) {
            i += resto.find('\n').unwrap_or(resto.len());
            continue;
        }
        if !ruby && resto.starts_with("/*") {
            i += resto.find("*/")? + 2;
            continue;
        }
        if c == b'"' || c == b'\'' || c == b'`' {
            let interpola = match (ruby, c) {
                (false, b'`') => Some(b'$'),
                (true, b'"' | b'`') => Some(b'#'),
                _ => None,
            };
            let (f, hay) = cerrar(b, i + 1, c, c, interpola)?;
            let dentro = &s[i + 1..f];
            let comilla = c as char;
            let valor = (!hay && !(ruby && c == b'`')).then(|| leer(dentro, comilla, ruby)).flatten();
            v.push(Ficha::Cadena { ini: i + 1, fin: f, comilla, valor });
            i = f + 1;
            continue;
        }
        if c == b'/' && pide_valor(&v) {
            let (mut k, mut clase) = (i + 1, false);
            loop {
                match b.get(k)? {
                    b'\\' => k += 1,
                    b'[' => clase = true,
                    b']' => clase = false,
                    b'/' if !clase => break,
                    b'\n' => return None,
                    _ => {}
                }
                k += 1;
            }
            v.push(Ficha::Otro);
            i = k + 1;
            continue;
        }
        if ruby {
            // %w[…], %q(…), %(…)
            if c == b'%' && pide_valor(&v) {
                let mut k = i + 1;
                if b.get(k).is_some_and(|x| b"qQwWiIrsx".contains(x)) {
                    k += 1;
                }
                if let Some(&abre) = b.get(k).filter(|x| x.is_ascii_punctuation() && **x != b'=') {
                    let cierra = match abre {
                        b'(' => b')',
                        b'[' => b']',
                        b'{' => b'}',
                        b'<' => b'>',
                        x => x,
                    };
                    let (f, _) = cerrar(b, k + 1, abre, cierra, None)?;
                    v.push(Ficha::Otro);
                    i = f + 1;
                    continue;
                }
            }
            if resto.starts_with("<<") {
                let mut k = i + 2;
                if matches!(b.get(k), Some(b'-' | b'~')) {
                    k += 1;
                }
                let q = b.get(k).copied().filter(|x| matches!(x, b'"' | b'\''));
                if q.is_some() {
                    k += 1;
                }
                let n: String = s[k..].chars().take_while(|x| x.is_alphanumeric() || *x == '_').collect();
                if n.starts_with(|x: char| x.is_uppercase() || x == '_') {
                    k += n.len() + usize::from(q.is_some());
                    heredocs.push(n);
                    v.push(Ficha::Otro);
                    i = k;
                    continue;
                }
            }
            // ?a y $" (letra suelta y variables especiales).
            if c == b'?' && pide_valor(&v) {
                let mut it = s[i + 1..].chars();
                if let Some(x) = it.next().filter(|x| !x.is_whitespace()) {
                    if x == '\\' {
                        i += 2 + it.next().map_or(0, char::len_utf8);
                        v.push(Ficha::Otro);
                        continue;
                    }
                    if !it.next().is_some_and(letra) {
                        i += 1 + x.len_utf8();
                        v.push(Ficha::Otro);
                        continue;
                    }
                }
            }
            if c == b'$' && b.get(i + 1).is_some_and(|x| x.is_ascii_punctuation() && *x != b'_') {
                v.push(Ficha::Otro);
                i += 2;
                continue;
            }
        }
        let primera = resto.chars().next()?;
        if letra(primera) {
            let mut n: String = resto.chars().take_while(|x| letra(*x)).collect();
            if ruby {
                let sig = &resto[n.len()..];
                if (sig.starts_with('?') || sig.starts_with('!')) && !sig[1..].starts_with('=') {
                    n.push_str(&sig[..1]);
                }
            }
            i += n.len();
            v.push(Ficha::Id(n));
            continue;
        }
        match SIGNOS.iter().find(|x| resto.starts_with(**x)) {
            Some(x) => {
                v.push(Ficha::Signo(x));
                i += x.len();
            }
            None => {
                v.push(Ficha::Otro);
                i += primera.len_utf8();
            }
        }
    }
    heredocs.is_empty().then_some(v)
}

fn compara(f: Option<&Ficha>) -> bool {
    matches!(f, Some(Ficha::Signo("==" | "===" | "!=" | "!==")))
}

const BUSCA: &[&str] = &["includes", "indexOf", "include?"];

fn metodo_que_busca(f: &[Ficha], i: usize) -> bool {
    f.get(i).is_some_and(|x| x.es(".")) && f.get(i + 1).is_some_and(|x| BUSCA.iter().any(|b| x.es(b)))
}

/// Anota los textos que el código compara (`== "x"`, `case "x"`, `includes("x")`, `h["x"]`…).
pub fn comparados(f: &[Ficha], v: &mut HashSet<String>) {
    for (i, x) in f.iter().enumerate() {
        let Ficha::Cadena { valor: Some(t), .. } = x else { continue };
        let antes = |n: usize| i.checked_sub(n).and_then(|k| f.get(k));
        let es = |n: usize, s: &str| antes(n).is_some_and(|x| x.es(s));
        // Hacia atrás por una lista «"a", "b", …» hasta donde empieza.
        let mut k = i;
        while k >= 2 && f[k - 1].es(",") && matches!(f[k - 2], Ficha::Cadena { .. }) {
            k -= 2;
        }
        let abre = k.checked_sub(1).map(|k| &f[k]);
        let en_lista_buscada = abre.is_some_and(|a| a.es("["))
            && f[i..].iter().position(|x| x.es("]")).is_some_and(|p| metodo_que_busca(f, i + p + 1));
        if compara(antes(1))
            || compara(f.get(i + 1))
            || abre.is_some_and(|a| a.es("case") || a.es("when"))
            || (es(1, "(") && BUSCA.iter().any(|b| es(2, b)))
            || es(1, "include?")
            || metodo_que_busca(f, i + 1)
            || en_lista_buscada
            || (es(1, "[") && f.get(i + 1).is_some_and(|x| x.es("]")) && matches!(antes(2), Some(Ficha::Id(_) | Ficha::Signo("]" | ")"))))
        {
            v.insert(t.clone());
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn comp(s: &str, ruby: bool) -> Vec<String> {
        let mut v = HashSet::new();
        comparados(&fichas(s, ruby).unwrap(), &mut v);
        let mut v: Vec<String> = v.into_iter().collect();
        v.sort();
        v
    }

    #[test]
    fn encuentra_comparaciones() {
        let js = "a == \"b\"; 'c' !== d; switch (x) { case 'e': } f.includes('g'); h.indexOf(\"i\"); ['j','k'].includes(l); m['n']; o('no', 'p')";
        assert_eq!(comp(js, false), ["b", "c", "e", "g", "i", "j", "k", "n"]);
        let rb = "case x\nwhen \"a\", 'b' then 1\nend\nif y.include? \"c\"\n h[\"d\"] = e\n draw(\"no\")\nend # == \"no\"";
        assert_eq!(comp(rb, true), ["a", "b", "c", "d"]);
    }

    #[test]
    fn lee_y_escapa() {
        let t = "Di \"sí\" \\C[1]\n#{x} ${y}";
        for (q, ruby) in [('"', false), ('\'', false), ('`', false), ('"', true)] {
            let s = format!("{q}{}{q}", escapar(t, q, ruby));
            let f = fichas(&s, ruby).unwrap();
            assert!(matches!(&f[..], [Ficha::Cadena { valor: Some(v), .. }] if v == t), "{s}: {f:?}");
        }
        // Escapes raros o interpolación: no se traduce.
        for (s, ruby) in [(r#""\C[1] hi""#, false), ("`a ${b}`", false), ("\"a #{b}\"", true)] {
            assert!(matches!(fichas(s, ruby).unwrap()[0], Ficha::Cadena { valor: None, .. }), "{s}");
        }
        // Comentarios, expresiones regulares y heredocs no confunden.
        assert_eq!(fichas("x = /\"/; // \"no\"\n/* \"no\" */", false).unwrap().iter().filter(|f| matches!(f, Ficha::Cadena { .. })).count(), 0);
        let rb = "a = <<-EOS\n \"no\"\n EOS\nb = %w[\" x]\nc = ?\"\nd = $\"\ne = 'sí'";
        assert_eq!(fichas(rb, true).unwrap().iter().filter(|f| matches!(f, Ficha::Cadena { .. })).count(), 1);
        assert!(fichas("a = \"sin cerrar", true).is_none());
    }
}
