//! Filtro común para todos los motores: solo se traduce texto que se ve en pantalla.
//! Nunca rutas de archivos, nombres de recursos, direcciones web, identificadores ni código.

use regex::Regex;
use std::sync::LazyLock;

static RUTA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^[\w\-. /\\:]*[\w\-]\.(png|jpe?g|webp|gif|bmp|ogg|m4a|mp3|wav|webm|mp4|json|js|txt|rpy|rpyc|ks|tjs|ttf|otf|woff2?|exe|dll|csv|xml|ya?ml|ini|dat|rvdata2?|rxdata|efkefc|efk)$").unwrap()
});
static WEB: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^(https?://|www\.|[a-z]:\\|\\\\|/[\w.-]+/)").unwrap());
static CODIGO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(=>|\(\)\s*;|;\s*$|\bfunction\s*\(|\bthis\.|\$game[A-Z]|\bvar\s+\w+\s*=|\bif\s*\(|==|!=|&&|\|\||\bwindow\.|\bdocument\.)").unwrap()
});
// Identificador suelto: sin espacios y con guion bajo, camelCase o mezcla rara de letras y números.
static IDENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(?:[A-Za-z]+_[\w]*|[a-z]+[A-Z]\w*|[A-Za-z]+\d+[A-Za-z_]\w*|[\w]+(?:\.[\w]+){2,})$",
    )
    .unwrap()
});

/// ¿Parece código, ruta o nombre interno (y por tanto NO se debe traducir)?
pub fn parece_codigo(s: &str) -> bool {
    let t = s.trim();
    RUTA.is_match(t)
        || WEB.is_match(t)
        || CODIGO.is_match(t)
        || (!t.contains(' ') && IDENT.is_match(t))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn separa_texto_de_codigo() {
        for no in [
            "img/pictures/Actor1.png",
            "audio\\se\\Bell1.ogg",
            "Actor1_3",
            "https://ejemplo.com",
            "this._value = 3;",
            "$gameVariables.setValue(1, 2)",
            "isSwitchOn",
            "data.Map001.json",
            "C:\\Juegos\\x",
            "BGM_Battle01",
            "Map001.json",
        ] {
            assert!(parece_codigo(no), "debería ser código: {no}");
        }
        for si in [
            "Potion",
            "HP",
            "Welcome back, \\N[1].",
            "The door is locked.",
            "Lv.5",
            "Open it",
            "Game End",
            "¿Guardar partida?",
            "Restores 500 HP to one ally.",
            "You found 5 potions!",
        ] {
            assert!(!parece_codigo(si), "debería ser texto: {si}");
        }
    }
}
