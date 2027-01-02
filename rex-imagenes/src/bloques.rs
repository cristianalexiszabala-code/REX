//! Junta los renglones de un mismo párrafo y quita lo que no se traduce.
use crate::lector::Renglon;
use crate::{Bloque, Caja};

fn sin_espacios(idioma: &str) -> bool { matches!(idioma.get(..2), Some("ja" | "zh")) }

fn unir(a: Caja, b: Caja) -> Caja {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));
    Caja { x, y, w: (a.x + a.w).max(b.x + b.w) - x, h: (a.y + a.h).max(b.y + b.h) - y }
}

/// ¿Es un texto del idioma del juego? Fuera números, adornos, abecedarios y lo leído con dudas.
fn sirve(r: &Renglon, origen: &str) -> bool {
    let han = |c: char| matches!(c, '\u{3400}'..='\u{9fff}' | '\u{f900}'..='\u{faff}' | '々');
    let kana = |c: char| matches!(c, '\u{3041}'..='\u{30ff}' | '\u{ff66}'..='\u{ff9f}');
    let letras: Vec<char> = r.texto.chars().filter(|c| c.is_alphabetic()).collect();
    let suyas = letras.iter().filter(|&&c| match origen.get(..2).unwrap_or(origen) {
        "ja" => han(c) || kana(c),
        "zh" => han(c),
        _ => !han(c) && !kana(c),
    }).count();
    let oriental = sin_espacios(origen);
    // Una hoja de letras («ABCDEFG…») no es un texto.
    let seguidas = letras.windows(2).filter(|p| p[1] as u32 == p[0] as u32 + 1).count();
    r.seguro >= if suyas <= 2 { 0.92 } else { 0.8 }
        && suyas >= if oriental { 1 } else { 2 }
        && suyas * 2 >= r.texto.chars().filter(|c| !c.is_whitespace()).count()
        && seguidas < 5
        && (!r.vertical || oriental)
}

/// «GAME» y «OVER» en el mismo renglón son un solo texto si los separa un espacio normal.
fn unir_partidos(v: &mut Vec<Renglon>, pegado: bool) {
    v.sort_by_key(|r| r.caja.x);
    let mut i = 0;
    while i < v.len() {
        let a = v[i].caja;
        let j = (i + 1..v.len()).find(|&j| {
            let b = v[j].caja;
            let hueco = b.x - (a.x + a.w);
            !v[i].vertical && !v[j].vertical && a.h.max(b.h) * 4 <= a.h.min(b.h) * 5
                && (a.y * 2 + a.h - b.y * 2 - b.h).abs() * 2 <= a.h && hueco * 5 <= a.h * 2 && -hueco <= a.h
        });
        let Some(j) = j else { i += 1; continue };
        let b = v.remove(j);
        if !pegado { v[i].texto.push(' '); }
        v[i].texto.push_str(&b.texto);
        v[i].caja = unir(a, b.caja);
    }
}

pub(crate) fn juntar(renglones: Vec<Renglon>, origen: &str) -> Vec<Bloque> {
    let pegado = sin_espacios(origen);
    let mut v: Vec<Renglon> = renglones.into_iter().filter(|r| sirve(r, origen)).collect();
    unir_partidos(&mut v, pegado);
    // El japonés vertical se lee por columnas, de derecha a izquierda.
    v.sort_by_key(|r| if r.vertical { (0, -r.caja.x, r.caja.y) } else { (1, r.caja.y, r.caja.x) });
    let mut g: Vec<Bloque> = vec![];
    for r in v {
        let c = r.caja;
        let sigue = g.iter().position(|b| {
            if b.vertical != r.vertical { return false; }
            // Lo vertical se mide acostado: así vale la misma regla.
            let gira = |k: Caja| if r.vertical { Caja { x: k.y, y: -k.x - k.w, w: k.h, h: k.w } } else { k };
            let (u, t, c) = (gira(b.renglones[b.renglones.len() - 1]), gira(b.caja), gira(c));
            if u.h.max(c.h) * 10 > u.h.min(c.h) * 13 { return false; }
            let pisan = (u.x + u.w).min(c.x + c.w) - u.x.max(c.x);
            let hueco = c.y - (u.y + u.h);
            let alineados = (t.x - c.x).abs() <= c.h / 2 || (t.x * 2 + t.w - c.x * 2 - c.w).abs() <= c.h;
            // Un menú también tiene renglones seguidos: solo sigue el párrafo si el de arriba iba lleno.
            let largo = b.texto.chars().filter(|c| c.is_alphabetic()).count();
            let lleno = u.w * 10 >= t.w.max(c.w) * 7;
            pisan > 0 && hueco * 2 < u.h && c.y * 2 > u.y * 2 + u.h && alineados && lleno && largo >= if pegado { 8 } else { 16 }
        });
        match sigue.map(|i| &mut g[i]) {
            Some(b) => {
                if b.texto.ends_with('-') && !pegado { b.texto.pop(); } else if !pegado { b.texto.push(' '); }
                b.texto.push_str(&r.texto);
                b.caja = unir(b.caja, c);
                b.renglones.push(c);
            }
            None => g.push(Bloque { texto: r.texto, traduccion: String::new(), caja: c, renglones: vec![c], vertical: r.vertical }),
        }
    }
    g
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn r(texto: &str, x: i32, y: i32, w: i32, h: i32) -> Renglon { Renglon { texto: texto.into(), seguro: 0.97, caja: Caja { x, y, w, h }, vertical: h > w * 3 / 2 } }
    fn t(v: Vec<Renglon>, o: &str) -> Vec<String> { juntar(v, o).into_iter().map(|b| b.texto).collect() }

    #[test]
    fn un_parrafo_se_junta_y_un_menu_no() {
        assert_eq!(t(vec![r("Press any button to", 10, 10, 200, 20), r("start the game", 15, 34, 190, 20)], "en"), ["Press any button to start the game"]);
        assert_eq!(t(vec![r("New Game", 10, 10, 90, 20), r("Continue", 10, 34, 90, 20), r("Options", 10, 58, 80, 20)], "en").len(), 3);
    }

    #[test]
    fn la_basura_no_pasa() {
        for s in ["12/50", "ABCDEFGHIJ", "★", "X", "設定"] { assert!(t(vec![r(s, 0, 0, 100, 20)], "en").is_empty(), "{s}"); }
        assert!(t(vec![r("START", 0, 0, 100, 20)], "ja").is_empty());
        assert_eq!(t(vec![r("設定", 0, 0, 60, 30)], "ja"), ["設定"]);
        let mut d = r("Stort", 0, 0, 60, 30);
        d.seguro = 0.6;
        assert!(t(vec![d], "en").is_empty());
    }
}
