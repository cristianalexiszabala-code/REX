//! Protege los códigos del juego (\N[1], \C[3], <b>, {name}, %1…) cambiándolos por
//! marcas cortas ⟦0⟧ ⟦1⟧ antes de enviar el texto a la IA, y los devuelve después.
//! Ren'Py: {i}…{/i}, {color=#f00}, {w=0.5}, [nombre], [mc.name], %(nombre)s y los escapes [[ {{.
//! Unity/C#: {0}, {1:N0}. C/Python: %s, %d, %.1f.

use regex::Regex;
use std::sync::LazyLock;

pub static CODIGOS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\[\[|\{\{|\\[A-Za-z]+(?:\[[^\]]*\])?|\\[{}.|!<>^$\\]|<[^<>]{1,40}>|\{/?[A-Za-z_][^{}\n]{0,60}\}|%\d+|%\([A-Za-z_]\w*\)[-+ #0-9.]*[sdifrx]|%[-+#0-9.]*[sdifx]\b|\{\d+(?:[:,][^{}\n]{0,20})?\}|\[[A-Za-z_][^\[\]\n]{0,120}\]").unwrap()
});
static MARCA: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"⟦(\d+)⟧").unwrap());

pub struct Protegido {
    pub texto: String,
    pub codigos: Vec<String>,
}

pub fn proteger(s: &str) -> Protegido {
    let mut codigos = Vec::new();
    let texto = CODIGOS
        .replace_all(s, |c: &regex::Captures| {
            codigos.push(c[0].to_string());
            format!("⟦{}⟧", codigos.len() - 1)
        })
        .into_owned();
    Protegido { texto, codigos }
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
