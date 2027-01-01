//! Revisor de calidad: marca traducciones que casi seguro salieron mal para reintentarlas.
//! No cambia nada por su cuenta: solo dice el motivo.

fn es_cjk(c: char) -> bool {
    matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x9FFF | 0xAC00..=0xD7A3 | 0xFF66..=0xFF9F)
}

/// ¿La línea está en japonés? (tiene hiragana o katakana y casi todo son letras japonesas)
pub fn en_japones(t: &str) -> bool {
    let l = letras(t);
    let j = l.iter().filter(|c| es_cjk(**c)).count();
    l.iter().any(|c| matches!(*c as u32, 0x3040..=0x30FF)) && j * 2 > l.len()
}

/// Motivo de `revisar` cuando no se tradujo nada.
pub const SIGUE_IGUAL: &str = "sigue en el idioma original";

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

/// El trozo que más se repite seguido: (inicio, largo del trozo, veces), entre los que cumplen
/// `vale(largo, veces)`. Mira trozos de hasta 160 letras.
fn repetido(c: &[char], vale: impl Fn(usize, usize) -> bool) -> Option<(usize, usize, usize)> {
    let mut mejor: Option<(usize, usize, usize)> = None;
    for p in 1..=(c.len() / 2).min(160) {
        let mut seguidas = 0;
        for i in p..=c.len() {
            if i < c.len() && c[i] == c[i - p] {
                seguidas += 1;
                continue;
            }
            let veces = seguidas / p + 1;
            if veces > mejor.map_or(1, |m| m.2) && vale(p, veces) {
                mejor = Some((i - seguidas - p, p, veces));
            }
            seguidas = 0;
        }
    }
    mejor
}

/// ¿El traductor se quedó dando vueltas? El trozo repetido de más: (inicio, largo, veces, normales).
/// Un grito o una risa que ya venían repetidos en el original no cuentan.
fn vuelta(original: &str, traducido: &str) -> Option<(usize, usize, usize, usize)> {
    let t: Vec<char> = traducido.chars().collect();
    if t.len() < 12 {
        return None;
    }
    let minimo = |p: usize| match p { 1 => 8, 2..=3 => 6, 4..=19 => 4, _ => 3 };
    // Casi todas las líneas acaban aquí, sin mirar el original.
    repetido(&t, |p, v| v >= minimo(p))?;
    let o: Vec<char> = original.chars().collect();
    let normales = repetido(&o, |_, _| true).map_or(1, |r| r.2);
    let (i, p, v) = repetido(&t, |p, v| v >= minimo(p) && if p < 20 { v > normales * 3 / 2 + 2 } else { v > normales + 1 })?;
    Some((i, p, v, normales))
}

/// La traducción repite lo mismo una y otra vez y el original no.
pub fn en_bucle(original: &str, traducido: &str) -> bool {
    vuelta(original, traducido).is_some()
}

/// Deja las repeticiones cortas («no, no, no, no…») en las que traía el original. Las de frases
/// enteras no se tocan: ahí la traducción salió mal y el revisor la rechaza.
#[cfg_attr(not(feature = "local"), allow(dead_code))]
pub fn recortar(original: &str, traducido: &str) -> String {
    let Some((i, p, v, normales)) = vuelta(original, traducido).filter(|x| x.1 < 20) else {
        return traducido.into();
    };
    let c: Vec<char> = traducido.chars().collect();
    let r: String = c[..i + p * normales.clamp(3, v)].iter().chain(&c[i + p * v..]).collect();
    let r = r.trim_end_matches([',', ' ', '-', '、']);
    match original.trim_end_matches(['♥', '♡', ' ']).chars().last() {
        Some('!' | '！') if !r.ends_with('!') => format!("{r}!"),
        Some('?' | '？') if !r.ends_with('?') => format!("{r}?"),
        Some('…') if !r.ends_with(['.', '…']) => format!("{r}…"),
        _ => r.into(),
    }
}

/// Acorta gritos, gemidos y risas («Nooooooo», «あああああ», «ja ja ja ja ja») a tres repeticiones:
/// los modelos pequeños se quedan repitiendo sin fin cuando los ven.
pub fn acortar(texto: &str) -> String {
    let mut c: Vec<char> = texto.chars().collect();
    for p in 1..=8 {
        let mut i = 0;
        while i + p * 4 <= c.len() {
            let u = &c[i..i + p];
            if u.iter().any(|x| x.is_alphabetic() || *x == 'ー') && !u.iter().any(|x| matches!(x, '⟦' | '⟧' | '\n')) {
                let veces = c[i..].chunks_exact(p).take_while(|x| *x == u).count();
                if veces > 3 {
                    c.drain(i + p * 3..i + p * veces);
                    i += p * 3;
                    continue;
                }
            }
            i += 1;
        }
    }
    c.into_iter().collect()
}

/// Gritos, gemidos y risas en hiragana («あっ…あんっ», «ふふふ», «きゃあああ»): se escriben como suenan,
/// porque ningún traductor los entiende. None si la línea dice algo más.
pub fn sonido(texto: &str, destino: &str) -> Option<String> {
    if matches!(destino.split('-').next(), Some("ja" | "zh" | "ko")) {
        return None;
    }
    let c: Vec<char> = texto.trim().chars().collect();
    let alargado = c.iter().any(|x| "っぁぃぅぇぉー".contains(*x)) || c.windows(3).any(|w| es_cjk(w[0]) && w[0] == w[1] && w[1] == w[2]);
    if !alargado {
        return None;
    }
    let mut s = String::new();
    for x in c {
        let silaba = match x {
            'あ' | 'ぁ' => "a", 'ぃ' => "i", 'う' | 'ぅ' => "u", 'え' | 'ぇ' => "e", 'お' | 'ぉ' => "o",
            'は' => "ha", 'ひ' => "hi", 'ふ' => "fu", 'へ' => "he", 'ほ' => "ho",
            'き' => "ki", 'ぎ' => "gi", 'く' => "ku", 'ぐ' => "gu", 'ん' => "n", 'っ' => "h",
            'ゃ' | 'ゅ' | 'ょ' => {
                // «きゃ» → «kya»: la vocal anterior se cambia.
                if s.pop() != Some('i') {
                    return None;
                }
                match x { 'ゃ' => "ya", 'ゅ' => "yu", _ => "yo" }
            }
            'ー' | '〜' | '～' => {
                let v = s.chars().last().filter(|l| l.is_alphabetic());
                s.extend(v);
                continue;
            }
            '！' | '!' => "!", '？' | '?' => "?", '、' | ',' => ", ", '。' => ".",
            '…' => "…", '・' => "·", '♥' => "♥", '♡' => "♡", '　' | ' ' => " ", '.' => ".",
            _ => return None,
        };
        s.push_str(silaba);
    }
    if !s.contains(char::is_alphabetic) {
        return None;
    }
    let mut l = s.chars();
    let s = l.next().map(|x| x.to_uppercase().chain(l).collect::<String>()).unwrap_or_default();
    Some(match s.trim_end_matches(['♥', '♡', ' ']).chars().last() {
        Some('!') if destino == "es" => format!("¡{s}"),
        Some('?') if destino == "es" => format!("¿{s}"),
        _ => s,
    })
}

/// `Some(motivo)` si la traducción parece mala.
pub fn revisar(original: &str, traducido: &str, origen: &str, destino: &str) -> Option<String> {
    let (o, t) = (original.trim(), traducido.trim());
    let lo = letras(o);
    let lt = letras(t);
    if lt.is_empty() && !lo.is_empty() {
        return Some("quedó sin letras".into());
    }
    if en_bucle(o, t) {
        return Some("se quedó repitiendo lo mismo".into());
    }
    let bajo = t.to_lowercase();
    if CHARLA.iter().any(|c| bajo.starts_with(c)) && !o.to_lowercase().starts_with(&bajo.chars().take(8).collect::<String>()) {
        return Some("la IA agregó comentarios".into());
    }
    let destino_cjk = matches!(destino.split('-').next(), Some("ja" | "zh" | "ko"));
    if !destino_cjk && lo.iter().any(|c| es_cjk(*c)) {
        let quedan = lt.iter().filter(|c| es_cjk(**c)).count();
        if quedan * 3 > lt.len() {
            return Some(SIGUE_IGUAL.into());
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
    use super::*;

    #[test]
    fn detecta_repeticiones() {
        let frase = "Vamos al castillo antes de que anochezca. ";
        for (o, t) in [
            ("I love you, my dear friend.", format!("Te amo, {}", "te amo, ".repeat(9))),
            ("Let's go to the castle before dusk.", frase.repeat(4)),
            ("だめ、だめ、だめぇっ", "No, ".repeat(16)),
            ("No!", format!("¡N{}", "o".repeat(200))),
        ] {
            assert!(en_bucle(o, &t) && revisar(o, &t, "en", "es").is_some(), "{o}");
        }
        for (o, t) in [
            ("Hahahahahahaha!", "¡Jajajajajajajaja!"),
            ("Nooooooooooooooo!", "¡Nooooooooooooooooo!"),
            ("No, no, no, no!", "¡No, no, no, no, no!"),
            ("Pay 1000000000 G", "Paga 1000000000 G"),
            ("----------------", "----------------"),
            ("Yes, yes, I know that.", "Sí, sí, ya lo sé."),
        ] {
            assert!(!en_bucle(o, t), "{o}");
        }
    }

    #[test]
    fn reconoce_el_japones() {
        for (t, si) in [("町に入れないので、", true), ("\\C[2]アリス\\C[0]", true), ("The door is locked.", false), ("He said ありがとう to the old man.", false), ("城門", false)] {
            assert_eq!(en_japones(t), si, "{t}");
        }
    }

    #[test]
    fn recorta_y_acorta() {
        assert_eq!(recortar("だめ、だめ、だめぇっ！", &"No, ".repeat(16)), "No, No, No!");
        assert_eq!(recortar("Hello.", "Hola."), "Hola.");
        assert_eq!(acortar("Nooooooooo! Hahahahahaha"), "Nooo! Hahahaha");
        assert_eq!(acortar("yes yes yes yes yes yes ⟦0⟧"), "yes yes yes ⟦0⟧");
        for t in ["1000000 G", "......", "⟦0⟧⟦1⟧⟦2⟧⟦3⟧⟦4⟧", "The committee agreed.", "a\na\na\na\na"] {
            assert_eq!(acortar(t), t);
        }
    }

    #[test]
    fn sonidos_como_suenan() {
        for (j, e) in [("あああああ！", "¡Aaaaa!"), ("あっ…あんっ♥", "Ah…anh♥"), ("きゃあああっ！！", "¡Kyaaaah!!"), ("ふふふ…", "Fufufu…"), ("はぁ…はぁ…", "Haa…haa…")] {
            assert_eq!(sonido(j, "es").as_deref(), Some(e));
        }
        for j in ["はい…", "いやあああ！", "ああ", "ポーション", "彼女は…", "うん", "Aaaa", "…"] {
            assert_eq!(sonido(j, "es"), None, "{j}");
        }
        assert_eq!(sonido("あああ", "zh-Hans"), None);
    }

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
