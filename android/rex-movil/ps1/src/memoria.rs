//! Códigos GameShark de PS1, que se aplican en cada cuadro (buscar y cambiar está en vivo.rs). Todo trabaja sobre los 2 MB de la consola emulada, nunca sobre la memoria del teléfono.
//! Firmado: CAZU
use serde::{Deserialize, Serialize};

const TOPE: usize = 0x20_0000;

fn leer(ram: &[u8], d: usize, n: usize) -> Option<u32> {
    let b = ram.get(d..d.checked_add(n)?)?;
    Some(b.iter().rev().fold(0, |a, x| a << 8 | *x as u32))
}
fn escribir(ram: &mut [u8], d: usize, n: usize, v: u32) -> bool {
    match d.checked_add(n).and_then(|f| ram.get_mut(d..f)) {
        Some(b) => { b.copy_from_slice(&v.to_le_bytes()[..n]); true }
        None => false,
    }
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Truco {
    pub nombre: String,
    /// Códigos estilo GameShark («800A1234 03E7»), uno por renglón. También sirven los de las páginas de trucos.
    pub codigo: String,
    pub activo: bool,
}

/// Renglones válidos: 8 cifras y 4 cifras en base 16. Error con el renglón que no se entiende.
pub fn leer_codigo(t: &str) -> Result<Vec<(u32, u16)>, String> {
    let r: Vec<_> = t.lines().map(str::trim).filter(|l| !l.is_empty()).map(|l| {
        let junto: String = l.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let mal = || format!("No entiendo este renglón: «{l}». Debe ser como 800A1234 03E7");
        if junto.len() != 12 || !junto.is_ascii() { return Err(mal()) }
        let (a, v) = (u32::from_str_radix(&junto[..8], 16).map_err(|_| mal())?, u16::from_str_radix(&junto[8..], 16).map_err(|_| mal())?);
        if !matches!(a >> 24, 0x80 | 0x30 | 0x10 | 0x11 | 0x20 | 0x21 | 0xD0..=0xD3 | 0xE0..=0xE3 | 0x50) {
            return Err(format!("REX todavía no conoce los códigos que empiezan por {:02X}", a >> 24));
        }
        if (a & 0xFF_FFFF) as usize >= TOPE && a >> 24 != 0x50 { return Err(mal()) }
        Ok((a, v))
    }).collect::<Result<_, _>>()?;
    if r.is_empty() { Err("Escribe al menos un código".into()) } else { Ok(r) }
}

/// Código para dejar fijo un valor.
pub fn hacer_codigo(d: u32, ancho: usize, v: u32) -> String {
    match ancho {
        1 => format!("30{d:06X} 00{:02X}", v & 0xFF),
        2 => format!("80{d:06X} {:04X}", v & 0xFFFF),
        _ => format!("80{d:06X} {:04X}\n80{:06X} {:04X}", v & 0xFFFF, d + 2, v >> 16),
    }
}

/// Se corre en cada cuadro. D0-D3 / E0-E3: el renglón siguiente solo se aplica si se cumple.
pub fn aplicar(ram: &mut [u8], c: &[(u32, u16)]) {
    let mut i = 0;
    while let Some(&(a, v)) = c.get(i) {
        i += 1;
        let (tipo, d, v) = (a >> 24, (a & 0xFF_FFFF) as usize, v as u32);
        match tipo {
            0x30 => { escribir(ram, d, 1, v & 0xFF); }
            0x80 => { escribir(ram, d, 2, v); }
            0x10 | 0x11 => if let Some(x) = leer(ram, d, 2) { escribir(ram, d, 2, if tipo == 0x10 { x.wrapping_add(v) } else { x.wrapping_sub(v) } & 0xFFFF); },
            0x20 | 0x21 => if let Some(x) = leer(ram, d, 1) { escribir(ram, d, 1, if tipo == 0x20 { x.wrapping_add(v) } else { x.wrapping_sub(v) } & 0xFF); },
            0xD0..=0xD3 | 0xE0..=0xE3 => {
                let (n, v) = if tipo < 0xE0 { (2, v) } else { (1, v & 0xFF) };
                let x = leer(ram, d, n).unwrap_or(0);
                if !match tipo & 0xF { 0 => x == v, 1 => x != v, 2 => x < v, _ => x > v } { i += 1 }
            }
            // 5000AABB CCCC + renglón: repite AA veces, sumando BB a la dirección y CCCC al valor.
            0x50 => if let Some(&(b, base)) = c.get(i) {
                i += 1;
                let (veces, paso) = (d >> 8 & 0xFF, d & 0xFF);
                for k in 0..veces {
                    escribir(ram, (b & 0xFF_FFFF) as usize + k * paso, if b >> 24 == 0x30 { 1 } else { 2 }, base.wrapping_add((v as u16).wrapping_mul(k as u16)) as u32);
                }
            },
            _ => {}
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn codigos() {
        let mut ram = vec![0u8; TOPE];
        aplicar(&mut ram, &leer_codigo(&hacer_codigo(0x1000, 4, 0x12345678)).unwrap());
        assert_eq!(leer(&ram, 0x1000, 4), Some(0x12345678));
        aplicar(&mut ram, &leer_codigo("D0001000 0001\n80002000 00FF\nD0001000 5678\n80003000 00FF").unwrap());
        assert_eq!((ram[0x2000], ram[0x3000]), (0, 255));
        aplicar(&mut ram, &leer_codigo("50000304 0001\n80004000 0005").unwrap());
        assert_eq!((ram[0x4000], ram[0x4004], ram[0x4008], ram[0x400C]), (5, 6, 7, 0));
        assert!(leer_codigo("hola").is_err() && leer_codigo("80FFFFFF 0001").is_err() && leer_codigo("").is_err() && leer_codigo("C1000000 0000").is_err());
        aplicar(&mut ram, &[(0x801F_FFFF, 1), (0x5000_FFFF, 1)]); // en el borde y a medias: no se cae
    }
}
