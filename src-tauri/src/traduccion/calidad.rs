//! Revisor de calidad: marca traducciones que casi seguro salieron mal para reintentarlas.
//! No cambia nada por su cuenta: solo dice el motivo.

fn es_cjk(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x9FFF | 0xAC00..=0xD7A3 | 0xFF66..=0xFF9F)
}

/// Letras "de verdad", sin los códigos del juego.
fn letras(t: &str) -> Vec<char> {
    super::proteccion::CODIGOS
        .replace_all(t, "")
        .chars()
        .filter(|c| c.is_alphabetic())
        .collect()
}

const CHARLA: &[&str] = &[
    "here is", "here's the", "translation:", "traducción:", "translated:", "sure,", "claro,",
    "aquí está", "aqui esta", "as an ai", "como ia", "i cannot", "no puedo traducir",
];

/// `Some(motivo)` si la traducción parece mala.
pub fn revisar(original: &str, traducido: &str, origen: &str, destino: &str) -> Option<String> {
    let (o, t) = (original.trim(), traducido.trim());
    let lo = letras(o);
    let lt = letras(t);
    if lt.is_empty() && !lo.is_empty() {
        return Some("quedó sin letras".into());
    }
    let bajo = t.to_lowercase();
    if CHARLA.iter().any(|c| bajo.starts_with(c)) && !o.to_lowercase().starts_with(&bajo.chars().take(8).collect::<String>()) {
        return Some("la IA agregó comentarios".into());
    }
    let destino_cjk = matches!(destino.split('-').next(), Some("ja" | "zh" | "ko"));
    if !destino_cjk && lo.iter().any(|c| es_cjk(*c)) {
        let quedan = lt.iter().filter(|c| es_cjk(**c)).count();
        if quedan * 3 > lt.len() {
            return Some("sigue en el idioma original".into());
        }
    }
    if origen != destino && o == t && o.split_whitespace().count() >= 3 {
        return Some("quedó igual que el original".into());
    }
    let origen_cjk = lo.iter().any(|c| es_cjk(*c));
    if !origen_cjk && !destino_cjk && lo.len() >= 20 {
        let r = lt.len() as f64 / lo.len() as f64;
        if r > 3.0 {
            return Some("salió mucho más larga".into());
        }
        if r < 0.3 {
            return Some("salió mucho más corta".into());
        }
    }
    None
}

#[cfg(test)]
mod pruebas {
    use super::revisar;

    #[test]
    fn detecta_fallos() {
        assert!(revisar("こんにちは、勇者よ。", "こんにちは、勇者よ。", "ja", "es").is_some());
        assert!(revisar("The door is locked.", "Here is the translation: La puerta está cerrada.", "en", "es").is_some());
        assert!(revisar("The door is locked now.", "The door is locked now.", "en", "es").is_some());
        assert!(revisar("You found five potions in the old chest!", "¡Sí!", "en", "es").is_some());
        assert!(revisar("\\C[3]???\\C[0]", "\\C[3]???\\C[0]", "en", "es").is_none());
    }

    #[test]
    fn deja_pasar_lo_bueno() {
        assert!(revisar("The door is locked.", "La puerta está cerrada.", "en", "es").is_none());
        assert!(revisar("Alice", "Alice", "en", "es").is_none());
        assert!(revisar("勇者よ、目覚めなさい。", "Héroe, despierta.", "ja", "es").is_none());
        assert!(revisar("Hello", "こんにちは", "en", "ja").is_none());
    }
}
