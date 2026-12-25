//! Códigos de trucos con condiciones, punteros y repeticiones de PSP (CWCheat) y PS2 (CodeBreaker), aplicados desde REX
//! en el juego abierto. Siguen lo que hacen PPSSPP (CwCheat.cpp) y PCSX2 (Patch.cpp). Firmado: CAZU
use crate::vivo::{Consola, Puerta, PSP_BASE, R};

const TOPE: u32 = 0x1_0000;
pub type Renglon = (u32, u32);

/// Los renglones tal cual, en el formato de 8+8 cifras. Error si alguno no se entiende.
pub fn renglones(c: Consola, texto: &str) -> R<Vec<Renglon>> {
    let hex = |t: &str| u32::from_str_radix(t.trim().trim_start_matches("0x").trim_start_matches("0X"), 16).ok();
    let mut r = vec![];
    for l in texto.lines().map(|l| l.split("//").next().unwrap_or("").trim()) {
        let bajo = l.to_ascii_lowercase();
        if l.is_empty() || l.starts_with(['#', ';', '[']) || ["_s", "_g", "_c", "gametitle", "comment", "author", "description", "gsaspectratio", "gsinterlacemode"].iter().any(|x| bajo.starts_with(x)) { continue }
        let mal = || format!("No entiendo este renglón: «{l}»");
        let resto = bajo.strip_prefix("_l").unwrap_or(&bajo);
        r.push(if let Some(x) = resto.strip_prefix("patch=") {
            let p: Vec<_> = x.split(',').map(str::trim).collect();
            let [_, "ee", a, t, v] = p[..] else { return Err(mal()) };
            let (a, v) = (hex(a).ok_or_else(mal)?, hex(v).ok_or_else(mal)?);
            match t { "byte" => (a & 0x0FFF_FFFF, v & 0xFF), "short" => (a & 0x0FFF_FFFF | 1 << 28, v & 0xFFFF), "word" => (a & 0x0FFF_FFFF | 2 << 28, v), "extended" => (a, v), _ => return Err(mal()) }
        } else {
            let p: Vec<_> = resto.split_whitespace().collect();
            let [a, v] = p[..] else { return Err(mal() + if c == Consola::Psp { ". Debe ser como _L 0x20123456 0x000003E7" } else { ". Debe ser como 20123456 000003E7" }) };
            (hex(a).ok_or_else(mal)?, hex(v).ok_or_else(mal)?)
        });
    }
    // Los de PS2 traen a veces el código de «encendido» de su aparato (9 y F): en un emulador no hace falta.
    if c == Consola::Ps2 { r.retain(|(a, _)| !matches!(a >> 28, 9 | 0xF)) }
    if r.is_empty() { return Err("Escribe al menos un código".into()) }
    if r.len() > 600 { return Err("Ese código es demasiado largo".into()) }
    revisar(c, &r)?;
    Ok(r)
}

/// Renglones que ocupa cada orden (la primera letra manda).
fn ocupa(l: &[Renglon]) -> usize {
    let (a, v) = l[0];
    match a >> 28 {
        4 | 5 | 8 => 2,
        3 if matches!(a >> 20 & 0xF, 4 | 5 | 6) => 2,
        6 => l.get(1).map_or(2, |x| 1 + (x.0 & 0xFFFF).max(1) as usize),
        0xD if matches!(v >> 28, 4..=7) => 2,
        _ => 1,
    }
}

fn revisar(c: Consola, l: &[Renglon]) -> R<()> {
    let mut i = 0;
    while i < l.len() {
        let (a, v) = l[i];
        let psp = c == Consola::Psp;
        let bien = match a >> 28 {
            0..=2 | 4 | 5 | 0xE => true,
            3 => (if psp { 1..=6 } else { 0..=5 }).contains(&(a >> 20 & 0xF)),
            6 => l.get(i + 1).is_some_and(|x| x.0 >> 16 & 0xF <= if psp { 5 } else { 2 }) && (!psp || l[i + 2..].iter().take((l[i + 1].0 & 0xFFFF).max(1) as usize - 1).all(|x| matches!(x.0 >> 28, 2 | 3 | 9))),
            7 => v >> 16 & 0xF <= 5,
            8 | 0xC => psp,
            0xD => if psp { matches!(v >> 28, 0 | 2 | 4..=7) } else { v >> 16 & 0xF <= 1 && v >> 20 & 0xF <= 7 },
            _ => false,
        };
        if !bien { return Err(format!("REX todavía no puede con el renglón «{a:08X} {v:08X}»")) }
        i += ocupa(&l[i..]);
    }
    if i == l.len() { Ok(()) } else { Err("Al código le falta un renglón".into()) }
}

struct M<'a> { p: &'a mut dyn Puerta, sale: Vec<(u32, Vec<u8>)> }
impl M<'_> {
    fn lee(&mut self, d: u32, n: u32) -> R<u32> {
        // Lo escrito en esta misma vuelta manda sobre la memoria.
        if !self.sale.is_empty() { self.p.escribir(&std::mem::take(&mut self.sale))? }
        Ok(self.p.leer(d, n)?.iter().rev().fold(0, |a, x| a << 8 | *x as u32))
    }
    fn pon(&mut self, d: u32, n: u32, v: u32) { self.sale.push((d, v.to_le_bytes()[..n as usize].to_vec())) }
}

/// Aplica el código una vez. Un sitio que ya no existe (el nivel cambió) solo detiene este código.
pub fn aplicar(c: Consola, p: &mut dyn Puerta, l: &[Renglon]) -> R<()> {
    let psp = c == Consola::Psp;
    let dir = |a: u32| { let a = a & 0x0FFF_FFFF; if psp { a.wrapping_add(PSP_BASE) & 0x3FFF_FFFF } else { a } };
    let mut m = M { p, sale: vec![] };
    let mut i = 0;
    while i < l.len() {
        let (a, v) = l[i];
        let d = dir(a);
        let (b, w) = l.get(i + 1).copied().unwrap_or((0, 0));
        let desde = i;
        i += ocupa(&l[i..]);
        match a >> 28 {
            0 => m.pon(d, if !psp || v < 0x100 { 1 } else if v < 0x1_0000 { 2 } else { 4 }, v),
            1 => m.pon(d, 2, v),
            2 => m.pon(d, 4, v),
            3 => {
                let k = (a >> 20 & 0xF) - psp as u32;
                let (d, n) = (dir(v), [1, 2, 4][k as usize / 2]);
                let suma = if n == 4 { b } else { a & if n == 1 { 0xFF } else { 0xFFFF } };
                let hoy = m.lee(d, n)?;
                m.pon(d, n, if k & 1 == 0 { hoy.wrapping_add(suma) } else { hoy.wrapping_sub(suma) });
            }
            4 | 8 => {
                let n = if a >> 28 == 4 { 4 } else if b >> 16 == 0 { 1 } else { 2 };
                for k in 0..(v >> 16).min(TOPE) { m.pon(d.wrapping_add(k * (v & 0xFFFF) * n), n, b.wrapping_add(w.wrapping_mul(k))) }
            }
            5 => { let x = m.p.leer(d, v.min(TOPE))?; m.sale.push((dir(b), x)) }
            6 => {
                let cuantos = (b & 0xFFFF).max(1) as usize;
                let (tipo, mut valor) = (b >> 16 & 0xF, v);
                let mut base = m.lee(d.wrapping_add(if psp { ((b as i32) >> 20).wrapping_mul(4) as u32 } else { 0 }), 4)?;
                let vacio = |x: u32| x & 0x0FFF_FFFC == 0;
                let mut roto = vacio(base);
                let fin = if psp {
                    for (x, y) in &l[desde + 2..desde + 1 + cuantos] {
                        if x >> 28 == 9 { base = base.wrapping_add(x & 0x0FFF_FFFF); valor = valor.wrapping_add(*y); continue }
                        for z in [*x, *y] {
                            if roto || !matches!(z >> 28, 2 | 3) { continue }
                            let paso = z & 0x0FFF_FFFF;
                            base = m.lee(if z >> 28 == 2 { base.wrapping_add(paso) } else { base.wrapping_sub(paso) }, 4)?;
                            roto = vacio(base);
                        }
                    }
                    if tipo < 3 { base.wrapping_add(w) } else { base.wrapping_sub(w) }
                } else {
                    // PS2: cada número más es otro puntero que se sigue.
                    base = base.wrapping_add(w);
                    for z in l[desde + 2..desde + 1 + cuantos].iter().flat_map(|x| [x.0, x.1]).take(cuantos - 1) {
                        if roto { break }
                        let sig = m.lee(base & 0x0FFF_FFFF, 4)?;
                        roto = vacio(sig);
                        base = sig.wrapping_add(z);
                    }
                    base & 0x0FFF_FFFF
                };
                if !roto { m.pon(fin, 1 << (tipo % 3), valor) }
            }
            7 => {
                let k = v >> 16 & 0xF;
                let n = 1 + (k & 1);
                let hoy = m.lee(d, n)?;
                let v = v & 0xFFFF;
                m.pon(d, n, match k / 2 { 0 => hoy | v, 1 => hoy & v, _ => hoy ^ v });
            }
            0xC => if m.lee(d, 4)? != v { break },
            0xD if psp && v >> 28 >= 4 => {
                let n = 1 << (w & 0xF).min(2);
                let (x, y) = (m.lee(d, n)?, m.lee(dir(v), n)?);
                if !compara(v >> 28 & 3, x, y) { i = salta(l, i, b) }
            }
            _ => {
                // D y E son la misma pregunta escrita de dos formas.
                let (d, n, cond, x, saltos) = if a >> 28 == 0xE { let uno = a >> 24 & 0xF == 1; (dir(v), 2 - uno as u32, v >> 28, a & 0xFFFF, a >> 16 & 0xFF) }
                    else if psp { (d, if v >> 28 == 2 { 1 } else { 2 }, v >> 20 & 0xF, v & 0xFFFF, 1) }
                    else { (d, 2 - (v >> 16 & 0xF), v >> 20 & 0xF, v & 0xFFFF, (v >> 24).max(1)) };
                let hoy = m.lee(d, n)?;
                if !compara(cond, hoy, x & if n == 1 { 0xFF } else { 0xFFFF }) { i = salta(l, i, saltos) }
            }
        }
    }
    if m.sale.is_empty() { Ok(()) } else { m.p.escribir(&m.sale) }
}
/// Se saltan renglones, no órdenes; si cae a mitad de una orden, el código termina.
fn salta(l: &[Renglon], i: usize, n: u32) -> usize { i.saturating_add(n as usize).min(l.len()) }
fn compara(c: u32, a: u32, b: u32) -> bool {
    match c { 0 => a == b, 1 => a != b, 2 => a < b, 3 => a > b, 4 => a & b == 0, 5 => a & b != 0, 6 => a | b == 0, _ => a | b != 0 }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::vivo::Ram;

    struct Psp(Vec<u8>);
    impl Puerta for Psp {
        fn zonas(&mut self) -> R<Vec<(u32, u32)>> { Ok(vec![(PSP_BASE, self.0.len() as u32)]) }
        fn leer(&mut self, d: u32, n: u32) -> R<Vec<u8>> { Ram(&mut self.0).leer(d.wrapping_sub(PSP_BASE), n) }
        fn escribir(&mut self, c: &[(u32, Vec<u8>)]) -> R<()> { Ram(&mut self.0).escribir(&c.iter().map(|(d, b)| (d.wrapping_sub(PSP_BASE), b.clone())).collect::<Vec<_>>()) }
    }
    fn n(b: &[u8], d: usize) -> u32 { u32::from_le_bytes(b[d..d + 4].try_into().unwrap()) }

    #[test]
    fn cwcheat() {
        let mut p = Psp(vec![0; 0x10000]);
        let mut va = |t: &str| aplicar(Consola::Psp, &mut p, &renglones(Consola::Psp, t).unwrap()).map(|_| p.0.clone()).unwrap();
        // Repetir, condición de un renglón (no se cumple) y de varios (se cumple).
        let m = va("_L 0x40001000 0x00030002\n_L 0x00000005 0x00000001\n_L 0xD0001000 0x00000009\n_L 0x20002000 0x00000001\n_L 0xE0020005 0x00001000\n_L 0x20002004 0x00000002\n_L 0x10002008 0x00000003");
        assert_eq!([n(&m, 0x1000), n(&m, 0x1008), n(&m, 0x1010), n(&m, 0x2000), n(&m, 0x2004), n(&m, 0x2008)], [5, 6, 7, 0, 2, 3]);
        // Puntero: 0x3000 guarda 0x08804000; +0x10 = 0x63.
        let m = va("_L 0x20003000 0x08804000\n_L 0x60003000 0x00000063\n_L 0x00010001 0x00000010\n_L 0x30100001 0x00001000\n_L 0x80005000 0x00020004\n_L 0x10010007 0x00000000");
        assert_eq!([n(&m, 0x4010), n(&m, 0x1000), n(&m, 0x5000), n(&m, 0x5008)], [0x63, 6, 7, 7]);
        // Puntero vacío: no escribe en ninguna parte.
        assert_eq!(va("_L 0x60006000 0x00000063\n_L 0x00010001 0x00000010"), m);
        for x in ["_L 0x60006000 0x1", "_L 0xF0000000 0x0", "_L 0xD0000000 0x10000001", "hola"] { assert!(renglones(Consola::Psp, x).is_err(), "{x}") }
    }
    #[test]
    fn ps2() {
        let mut m = vec![0u8; 0x10000];
        let mut va = |t: &str| aplicar(Consola::Ps2, &mut Ram(&mut m), &renglones(Consola::Ps2, t).unwrap()).map(|_| m.clone()).unwrap();
        // El código de encendido (9) se ignora; «E» manda sobre 2 renglones; punteros de dos pasos.
        let r = va("9034539C 0C04EC72\nE0020000 00001000\n20002000 00000007\npatch=1,EE,00002004,word,00000008\nD0002000 00100007\n20002008 00000001\n20003000 00004000\n20004008 00005000\n60003000 0000270F\n00020002 00000008\n00000004 00000000");
        assert_eq!([n(&r, 0x2000), n(&r, 0x2004), n(&r, 0x2008), n(&r, 0x5004)], [7, 8, 0, 9999]);
    }
}
