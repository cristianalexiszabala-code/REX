//! Protege los códigos del juego (\N[1], \C[3], <b>, {name}, %1…) cambiándolos por
//! marcas cortas ⟦0⟧ ⟦1⟧ antes de enviar el texto a la IA, y los devuelve después.
//! Ren'Py: {i}…{/i}, {color=#f00}, {w=0.5}, [nombre], [mc.name], %(nombre)s y los escapes [[ {{.
//! Unity/C#: {0}, {1:N0}. C/Python: %s, %d, %.1f.

use regex::Regex;
use std::sync::LazyLock;

pub static CODIGOS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[\[|\{\{|\[/[A-Za-z_]+\]|\\[A-Za-z]+(?:\[[^\]]*\])?|\\[{}.|!<>^$\\]|</?[A-Za-z][\w\-]*(?:[=:][^<>\n]{0,60}|\s+[^<>\n]{0,60}=[^<>\n]{0,60})?\s*/?>|<#[0-9A-Fa-f]{3,8}>|</?\d+>|\{/?[A-Za-z_][^{}\n]{0,60}\}|%\d+|%\([A-Za-z_]\w*\)[-+ #0-9.]*[sdifrx]|%[-+#0-9.]*[sdifx]\b|\{\d+(?:[:,][^{}\n]{0,20})?\}|\[[A-Za-z_](?:[^\[\]\s]|\[[^\[\]\s]*\]){0,120}\]|\[[A-Za-z_][^\[\]\n]{0,120}(?:=| [+*/%-] | if )[^\[\]\n]{0,120}\]").unwrap()
});
static MARCA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"⟦(\d+)⟧").unwrap());

/// Códigos de apariencia al borde del texto (color, tamaño, pausa, negrita, espacios). No dicen
/// nada al traductor: se guardan aparte y se vuelven a pegar tal cual. Un nombre (\\N[1], [mc])
/// o un número (\\V[2]) sí se quedan, porque son parte de la frase.
static BORDE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\\[CIci]\[[^\]]*\]|\\(?:FS|PX|PY|fs|px|py)\[\d+\]|\\[{}.|!<>^$]|<[^<>]+>|\{/?(?:b|i|u|s|color|size|font|alpha|outlinecolor|w|p|nw|fast|cps|k|plain|center)\b[^{}]*\}|\s+").unwrap()
});

pub struct Protegido {
    pub texto: String,
    pub codigos: Vec<String>,
    /// Lo que se quitó del principio y del final (solo con `proteger_bordes`).
    pub antes: String,
    pub despues: String,
}

impl Protegido {
    /// La traducción con sus códigos y sus bordes, o Err si se perdió alguno.
    pub fn restaurar(&self, traducido: &str) -> Result<String, String> {
        let t = restaurar(traducido, &self.codigos)?;
        let t = if self.antes.is_empty() && self.despues.is_empty() { t.as_str() } else { t.trim() };
        Ok(format!("{}{t}{}", self.antes, self.despues))
    }
}

/// Como `proteger`, pero sin mandar los códigos de apariencia de los bordes: menos texto que
/// enviar y menos marcas que el traductor pueda perder.
pub fn proteger_bordes(s: &str) -> Protegido {
    let (mut a, mut b) = (0, s.len());
    while let Some(m) = BORDE.find_at(s, a).filter(|m| m.start() == a && m.end() > a) {
        a = m.end();
    }
    if a >= b {
        return proteger(s);
    }
    // Desde el final: el último código que termine justo en `b`.
    let codigos: Vec<(usize, usize)> = BORDE.find_iter(&s[a..]).map(|m| (a + m.start(), a + m.end())).collect();
    for (x, y) in codigos.into_iter().rev() {
        if y != b {
            break;
        }
        b = x;
    }
    let mut p = proteger(&s[a..b]);
    p.antes = s[..a].into();
    p.despues = s[b..].into();
    p
}

pub fn proteger(s: &str) -> Protegido {
    let mut codigos = Vec::new();
    let texto = CODIGOS
        .replace_all(s, |c: &regex::Captures| {
            codigos.push(c[0].to_string());
            format!("⟦{}⟧", codigos.len() - 1)
        })
        .into_owned();
    Protegido { texto, codigos, antes: String::new(), despues: String::new() }
}

/// Devuelve el texto con los códigos originales, o Err si la IA perdió o inventó marcas.
pub fn restaurar(traducido: &str, codigos: &[String]) -> Result<String, String> {
    let mut vistas = vec![0u32; codigos.len()];
    for m in MARCA.captures_iter(traducido) {
        let i: usize = m[1].parse().map_err(|_| "marca rara")?;
        if i >= codigos.len() {
            return Err(format!("la IA inventó la marca ⟦{i}⟧"));
        }
        vistas[i] += 1;
    }
    if let Some(i) = vistas.iter().position(|&n| n != 1) {
        return Err(format!("se perdió o duplicó el código «{}»", codigos[i]));
    }
    Ok(MARCA
        .replace_all(traducido, |c: &regex::Captures| {
            codigos[c[1].parse::<usize>().unwrap()].clone()
        })
        .into_owned())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let p = proteger("Hello \\N[1], you got \\C[3]Potion\\C[0] x%1 <b>now</b> {name}");
        assert_eq!(p.codigos.len(), 7);
        assert!(!p.texto.contains('\\'));
        let vuelta = restaurar(&p.texto, &p.codigos).unwrap();
        assert_eq!(
            vuelta,
            "Hello \\N[1], you got \\C[3]Potion\\C[0] x%1 <b>now</b> {name}"
        );
    }

    #[test]
    fn formatos_de_renpy_unity_y_c() {
        let s = "%(player)s has %d coins, {0} items {1:N0}. Use [[brackets]] and {{braces}}. 100% sure";
        let p = proteger(s);
        for c in ["%(player)s", "%d", "{0}", "{1:N0}", "[[", "{{"] {
            assert!(p.codigos.iter().any(|x| x == c), "falta {c}: {:?}", p.codigos);
        }
        assert!(p.texto.contains("100% sure"), "{}", p.texto);
        assert_eq!(restaurar(&p.texto, &p.codigos).unwrap(), s);
    }

    #[test]
    fn bordes_aparte_y_nombres_dentro() {
        let s = "\\C[3]\\N[1] found a \\C[2]Potion\\C[0]!\\C[0]\\! ";
        let p = proteger_bordes(s);
        assert_eq!((p.antes.as_str(), p.despues.as_str()), ("\\C[3]", "\\C[0]\\! "));
        assert_eq!(p.codigos, ["\\N[1]", "\\C[2]", "\\C[0]"]);
        assert_eq!(p.restaurar(&p.texto).unwrap(), s);
        let p = proteger_bordes("{b}{color=#f00}Run!{/color}{/b}{w=0.5}");
        assert_eq!((p.texto.as_str(), p.restaurar("¡Corre!").unwrap().as_str()), ("Run!", "{b}{color=#f00}¡Corre!{/color}{/b}{w=0.5}"));
        // Sin letras propias: no se rompe nada.
        assert_eq!(proteger_bordes("\\C[3]\\C[0]").restaurar("⟦0⟧⟦1⟧").unwrap(), "\\C[3]\\C[0]");
    }

    #[test]
    fn corchetes_con_frases_se_traducen() {
        for t in ["[The door is locked.]", "[Press any key]", "<Hello there!>", "<アリス>"] {
            assert!(proteger(t).codigos.is_empty(), "{t}");
        }
        for c in ["[name]", "[mc.name!t]", "[items[0]]", "[a + b]", "[x if y else z]", "[font size=30]", "<br>", "<color=#fff>", "</size>", "<sprite name=\"x\">", "<#ff0000>"] {
            assert_eq!(proteger(c).codigos, [c], "{c}");
        }
    }

    #[test]
    fn detecta_codigo_perdido() {
        let p = proteger("Hi \\N[1]!");
        assert!(restaurar("¡Hola!", &p.codigos).is_err());
        assert!(restaurar("¡Hola ⟦0⟧ ⟦0⟧!", &p.codigos).is_err());
        assert!(restaurar("¡Hola ⟦5⟧!", &p.codigos).is_err());
        assert_eq!(
            restaurar("¡Hola ⟦0⟧!", &p.codigos).unwrap(),
            "¡Hola \\N[1]!"
        );
    }
}
