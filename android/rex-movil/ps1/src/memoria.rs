//! Trucos en vivo de PS1: buscar valores en la memoria del juego, cambiarlos, dejarlos fijos y guardarlos
//! con nombre. Todo trabaja sobre los 2 MB de la consola emulada, nunca sobre la memoria del teléfono.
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
fn cabe(v: u32, n: usize) -> bool { n >= 4 || v < 1 << (8 * n) }

#[derive(Default)]
pub struct Buscador { foto: Vec<u8>, sitios: Vec<u32>, ancho: usize, empezada: bool }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pide { Igual(u32), Subio, Bajo, Cambio, Igualito }

impl Buscador {
    pub fn reiniciar(&mut self) { *self = Default::default() }
    pub fn cuantos(&self) -> usize { self.sitios.len() }
    pub fn empezada(&self) -> bool { self.empezada }
    pub fn ancho(&self) -> usize { self.ancho }

    /// Primera vez: todos los sitios (de `ancho` bytes, alineados). Después: solo entre los que quedan.
    pub fn buscar(&mut self, ram: &[u8], ancho: usize, pide: Pide) -> usize {
        if !self.empezada {
            self.ancho = if matches!(ancho, 1 | 2 | 4) { ancho } else { 2 };
            let a = self.ancho;
            self.sitios = (0..ram.len() / a).map(|i| (i * a) as u32)
                .filter(|d| match pide { Pide::Igual(v) => leer(ram, *d as usize, a) == Some(v), _ => true }).collect();
            self.empezada = true;
        } else {
            let (a, foto) = (self.ancho, &self.foto);
            self.sitios.retain(|d| {
                let d = *d as usize;
                let (Some(hoy), Some(antes)) = (leer(ram, d, a), leer(foto, d, a)) else { return false };
                match pide { Pide::Igual(v) => hoy == v, Pide::Subio => hoy > antes, Pide::Bajo => hoy < antes, Pide::Cambio => hoy != antes, Pide::Igualito => hoy == antes }
            });
        }
        self.foto = ram.to_vec();
        self.sitios.len()
    }
    /// Los primeros resultados: (dirección, valor de ahora).
    pub fn ver(&self, ram: &[u8], n: usize) -> Vec<(u32, u32)> {
        self.sitios.iter().take(n).filter_map(|d| Some((*d, leer(ram, *d as usize, self.ancho)?))).collect()
    }
}

/// Una ficha (las estadísticas de un jugador): valores seguidos en el mismo orden en que se ven en pantalla.
/// Devuelve (dirección del primero, separación entre valores, ancho). Prueba 1, 2 y 4 bytes por valor.
pub fn buscar_ficha(ram: &[u8], valores: &[u32], max: usize) -> Vec<(u32, u32, usize)> {
    let mut r = vec![];
    if valores.len() < 3 { return r }
    for ancho in [1usize, 2, 4] {
        if valores.iter().any(|v| !cabe(*v, ancho)) { continue }
        for d in (0..ram.len()).step_by(ancho) {
            if valores.iter().enumerate().all(|(i, v)| leer(ram, d + i * ancho, ancho) == Some(*v)) {
                r.push((d as u32, ancho as u32, ancho));
                if r.len() >= max { return r }
            }
        }
    }
    r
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

/// Cambia un valor una sola vez.
pub fn poner(ram: &mut [u8], d: u32, ancho: usize, v: u32) -> Result<(), String> {
    if !cabe(v, ancho) { return Err(format!("Ese número no cabe: el máximo es {}", (1u64 << (8 * ancho)) - 1)) }
    if escribir(ram, d as usize, ancho, v) { Ok(()) } else { Err("Ese sitio está fuera de la memoria".into()) }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn busca_filtra_y_cambia() {
        let mut ram = vec![0u8; 4096];
        poner(&mut ram, 100, 2, 500).unwrap();
        poner(&mut ram, 200, 2, 500).unwrap();
        let mut b = Buscador::default();
        assert_eq!(b.buscar(&ram, 2, Pide::Igual(500)), 2);
        poner(&mut ram, 200, 2, 450).unwrap();
        assert_eq!(b.buscar(&ram, 2, Pide::Bajo), 1);
        assert_eq!(b.ver(&ram, 10), vec![(200, 450)]);
        assert!(poner(&mut ram, 200, 1, 300).is_err());
        assert!(poner(&mut ram, 4095, 2, 3).is_err());
    }
    #[test]
    fn valor_desconocido() {
        let mut ram = vec![7u8; 64];
        let mut b = Buscador::default();
        assert_eq!(b.buscar(&ram, 1, Pide::Cambio), 64);
        ram[9] = 8;
        assert_eq!(b.buscar(&ram, 1, Pide::Subio), 1);
        assert_eq!(b.buscar(&ram, 1, Pide::Igualito), 1);
    }
    #[test]
    fn ficha_de_jugador() {
        let mut ram = vec![0u8; 4096];
        ram[301..305].copy_from_slice(&[78, 82, 65, 90]);
        for (i, v) in [78u32, 82, 65, 90].iter().enumerate() { poner(&mut ram, 1000 + 2 * i as u32, 2, *v).unwrap() }
        assert_eq!(buscar_ficha(&ram, &[78, 82, 65, 90], 9), vec![(301, 1, 1), (1000, 2, 2)]);
        assert!(buscar_ficha(&ram, &[78, 82], 9).is_empty());
    }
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
