//! Dibuja á é í ó ú ü ñ Ñ ¿ ¡ Á É Í Ó Ú Ü en la fuente (.fnl) de un juego de AliceSoft.
//! Autor: CAZU. Las fuentes .fnl tienen cada letra como un dibujo de 1 bit; las casillas
//! 0xA1–0xB0 (katakana de media anchura) no se usan en los juegos en inglés, así que REX
//! pone allí las letras españolas, armadas a partir de las letras de la propia fuente
//! (la «a» + un acento, el «?» girado…). Así funciona en cualquier juego, sin archivos ajenos.
//!
//! Formato (libsys4/fnl.c): "FNA\0", ?, tamaño del archivo, tamaño del índice; luego el índice:
//! fuentes → tamaños → letras (ancho u16, posición u32, tamaño comprimido u32) y los dibujos
//! comprimidos con zlib, guardados de abajo hacia arriba.

use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use std::io::{Read, Write};

use super::alicesoft::MAPA;

struct Letra {
    /// Dónde está su entrada en el índice (para reescribirla).
    entrada: usize,
    ancho: u16,
    pos: u32,
    comp: u32,
}

struct Cara {
    alto: usize,
    letras: Vec<Letra>,
}

fn u32_en(b: &[u8], i: usize) -> Result<u32, String> {
    b.get(i..i + 4)
        .map(|x| u32::from_le_bytes(x.try_into().unwrap()))
        .ok_or_else(|| "La fuente .fnl está cortada".to_string())
}

fn leer_caras(b: &[u8]) -> Result<Vec<Cara>, String> {
    if !b.starts_with(b"FNA\0") {
        return Err("Este archivo no es una fuente .fnl de AliceSoft".into());
    }
    let tam_indice = u32_en(b, 12)? as usize;
    let fin = 16 + tam_indice;
    if fin > b.len() {
        return Err("La fuente .fnl está cortada".into());
    }
    let mut p = 16;
    let leer = |p: &mut usize| -> Result<u32, String> {
        if *p + 4 > fin {
            return Err("Índice de la fuente dañado".into());
        }
        let v = u32_en(b, *p)?;
        *p += 4;
        Ok(v)
    };
    let mut caras = Vec::new();
    let n_fuentes = leer(&mut p)?;
    for _ in 0..n_fuentes.min(64) {
        let n_caras = leer(&mut p)?;
        for _ in 0..n_caras.min(64) {
            let alto = leer(&mut p)? as usize;
            let _ = leer(&mut p)?;
            let n = leer(&mut p)? as usize;
            if n > 100_000 || alto > 2048 {
                return Err("Índice de la fuente dañado".into());
            }
            let mut letras = Vec::with_capacity(n);
            for _ in 0..n {
                if p + 10 > fin {
                    return Err("Índice de la fuente dañado".into());
                }
                let ancho = u16::from_le_bytes([b[p], b[p + 1]]);
                letras.push(Letra { entrada: p, ancho, pos: u32_en(b, p + 2)?, comp: u32_en(b, p + 6)? });
                p += 10;
            }
            caras.push(Cara { alto, letras });
        }
    }
    Ok(caras)
}

/// Índice de una letra (de un byte) dentro de una cara.
fn indice(codigo: u8) -> usize {
    match codigo {
        0x20..=0x7e => (codigo - 0x20) as usize,
        0xa1..=0xdf => codigo as usize - 0x42,
        _ => 0,
    }
}

/// Dibujo de una letra, de arriba hacia abajo (fila 0 = arriba).
#[derive(Clone)]
struct Dibujo {
    an: usize,
    al: usize,
    px: Vec<bool>,
}

impl Dibujo {
    fn get(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.an && (y as usize) < self.al && self.px[y as usize * self.an + x as usize]
    }
    fn set(&mut self, x: i64, y: i64, v: bool) {
        if x >= 0 && y >= 0 && (x as usize) < self.an && (y as usize) < self.al {
            self.px[y as usize * self.an + x as usize] = v;
        }
    }
    fn fila_con_tinta(&self, y: usize) -> bool {
        self.px[y * self.an..(y + 1) * self.an].iter().any(|&v| v)
    }
    /// Primera y última fila con tinta.
    fn alto_tinta(&self) -> Option<(usize, usize)> {
        let a = (0..self.al).find(|&y| self.fila_con_tinta(y))?;
        let b = (0..self.al).rev().find(|&y| self.fila_con_tinta(y))?;
        Some((a, b))
    }
    /// Primera y última columna con tinta entre las filas y0..=y1.
    fn ancho_tinta(&self, y0: usize, y1: usize) -> Option<(usize, usize)> {
        let col = |x: usize| (y0..=y1.min(self.al - 1)).any(|y| self.px[y * self.an + x]);
        let a = (0..self.an).find(|&x| col(x))?;
        let b = (0..self.an).rev().find(|&x| col(x))?;
        Some((a, b))
    }
    /// Trazo grueso de (x0,y0) a (x1,y1), con puntas redondas.
    fn linea(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, grosor: f64) {
        let r = grosor / 2.0;
        let (dx, dy) = (x1 - x0, y1 - y0);
        let l2 = (dx * dx + dy * dy).max(1e-9);
        for y in 0..self.al {
            for x in 0..self.an {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let t = (((px - x0) * dx + (py - y0) * dy) / l2).clamp(0.0, 1.0);
                let (qx, qy) = (x0 + t * dx - px, y0 + t * dy - py);
                if qx * qx + qy * qy <= r * r {
                    self.set(x as i64, y as i64, true);
                }
            }
        }
    }
}

fn leer_dibujo(b: &[u8], l: &Letra, alto: usize) -> Option<Dibujo> {
    if l.pos == 0 || l.ancho == 0 {
        return None;
    }
    let an = l.ancho as usize;
    let paso = an.div_ceil(32) * 4;
    let datos = b.get(l.pos as usize..(l.pos + l.comp) as usize)?;
    let mut crudo = Vec::new();
    ZlibDecoder::new(datos).read_to_end(&mut crudo).ok()?;
    crudo.resize(paso * alto, 0);
    let mut px = vec![false; an * alto];
    for fila in 0..alto {
        let y = alto - 1 - fila; // en el archivo, la fila 0 es la de abajo
        for x in 0..an {
            px[y * an + x] = crudo[fila * paso + x / 8] >> (7 - x % 8) & 1 == 1;
        }
    }
    Some(Dibujo { an, al: alto, px })
}

fn comprimir(d: &Dibujo) -> Vec<u8> {
    let paso = d.an.div_ceil(32) * 4;
    let mut crudo = vec![0u8; paso * d.al];
    for fila in 0..d.al {
        let y = d.al - 1 - fila;
        for x in 0..d.an {
            if d.px[y * d.an + x] {
                crudo[fila * paso + x / 8] |= 0x80 >> (x % 8);
            }
        }
    }
    let mut z = ZlibEncoder::new(Vec::new(), Compression::best());
    z.write_all(&crudo).unwrap();
    z.finish().unwrap()
}

#[derive(Clone, Copy)]
enum Marca {
    Aguda,
    Dieresis,
    Tilde,
    Girar,
}

fn receta(c: char) -> (char, Marca) {
    match c {
        'á' => ('a', Marca::Aguda),
        'é' => ('e', Marca::Aguda),
        'í' => ('i', Marca::Aguda),
        'ó' => ('o', Marca::Aguda),
        'ú' => ('u', Marca::Aguda),
        'ü' => ('u', Marca::Dieresis),
        'ñ' => ('n', Marca::Tilde),
        'Ñ' => ('N', Marca::Tilde),
        '¿' => ('?', Marca::Girar),
        '¡' => ('!', Marca::Girar),
        'Á' => ('A', Marca::Aguda),
        'É' => ('E', Marca::Aguda),
        'Í' => ('I', Marca::Aguda),
        'Ó' => ('O', Marca::Aguda),
        'Ú' => ('U', Marca::Aguda),
        _ => ('U', Marca::Dieresis), // Ü
    }
}

/// Medidas de una cara, sacadas de sus propias letras.
struct Medidas {
    /// Arriba de la «x» (altura de las minúsculas).
    x_arriba: usize,
    /// Zona del punto de la «i»: ahí van los acentos de las minúsculas.
    punto: (usize, usize),
    grosor: f64,
}

fn medir(ver: &dyn Fn(char) -> Option<Dibujo>) -> Option<Medidas> {
    let x = ver('x')?;
    let i = ver('i')?;
    let l = ver('l')?;
    let (x_arriba, base) = x.alto_tinta()?;
    // Punto de la «i»: filas con tinta por encima de la altura de la x, separadas del palo.
    let (i_arriba, _) = i.alto_tinta()?;
    let mut fin_punto = i_arriba;
    while fin_punto + 1 < x_arriba && i.fila_con_tinta(fin_punto + 1) {
        fin_punto += 1;
    }
    let medio = (x_arriba + base) / 2;
    let grosor = l.ancho_tinta(medio, medio).map(|(a, b)| (b - a + 1) as f64)?;
    Some(Medidas { x_arriba, punto: (i_arriba, fin_punto), grosor })
}

fn armar(c: char, ver: &dyn Fn(char) -> Option<Dibujo>, m: &Medidas) -> Option<Dibujo> {
    let (base, marca) = receta(c);
    let mut d = ver(base)?;
    let mayus = base.is_uppercase();
    let (arriba, abajo) = d.alto_tinta()?;
    // Centro de la letra (en la parte de abajo, sin contar el punto de la i).
    let (x0, x1) = d.ancho_tinta(if mayus { arriba } else { m.x_arriba }, abajo)?;
    let cx = (x0 + x1 + 1) as f64 / 2.0;
    let (p0, p1) = m.punto;
    let alto_punto = (p1 - p0 + 1) as f64;
    // Zona del acento: en minúsculas, donde va el punto de la i (un poco más alta);
    // en mayúsculas, justo encima de la letra, con el mismo hueco.
    let hueco = (m.x_arriba as f64 - p1 as f64 - 1.0).max(1.0);
    let alto_acento = (alto_punto * 1.6).max(m.grosor * 1.6);
    let g = (m.grosor * 0.85).max(1.0);
    // Siempre un hueco entre la letra y el acento (la «a» o la «o» suben un poco más que la x).
    let separacion = hueco.max(g * 0.5).max(2.0);
    let tope = if base == 'i' { m.x_arriba } else { arriba } as f64;
    let yb = if mayus { tope - separacion } else { (p1 as f64 + 1.0).min(tope - separacion) };
    let (ya, yb) = ((yb - alto_acento).max(0.5), yb);
    match marca {
        Marca::Girar => {
            // Girar 180° y bajarlo: en español «¿» y «¡» empiezan a la altura de la x
            // y bajan un poco por debajo de la línea.
            let (gx0, gx1) = d.ancho_tinta(arriba, abajo)?;
            let bajar = (m.x_arriba.saturating_sub(arriba)).min(d.al - 1 - abajo) as i64;
            let mut n = d.clone();
            n.px.iter_mut().for_each(|p| *p = false);
            for y in arriba..=abajo {
                for x in gx0..=gx1 {
                    if d.get(x as i64, y as i64) {
                        n.set((gx0 + gx1 - x) as i64, (arriba + abajo - y) as i64 + bajar, true);
                    }
                }
            }
            return Some(n);
        }
        Marca::Aguda => {
            if base == 'i' {
                // Quitar el punto de la i.
                for y in 0..m.x_arriba.saturating_sub(1).min(d.al) {
                    for x in 0..d.an {
                        d.set(x as i64, y as i64, false);
                    }
                }
            }
            let ancho = (yb - ya) * 0.75;
            // Que no se salga por la derecha (la «í» es estrecha).
            let derecha = cx + ancho / 2.0 + g;
            let cx = if derecha > d.an as f64 { cx - (derecha - d.an as f64) } else { cx };
            d.linea(cx - ancho / 2.0 + g / 2.0, yb - g / 2.0, cx + ancho / 2.0 + g / 2.0, ya + g / 2.0, g);
        }
        Marca::Dieresis => {
            let r = (alto_punto / 2.0).max(g / 2.0);
            let sep = r * 1.6;
            let cy = (ya + yb) / 2.0;
            for dx in [-sep, sep] {
                d.linea(cx + dx, cy, cx + dx, cy, r * 2.0);
            }
        }
        Marca::Tilde => {
            let ancho = ((x1 - x0) as f64 * 0.8).max(g * 3.0);
            let amp = ((yb - ya) / 2.0 - g / 2.0).max(1.0);
            let cy = (ya + yb) / 2.0;
            let pasos = 24;
            let mut prev = None;
            for k in 0..=pasos {
                let u = k as f64 / pasos as f64;
                let p = (cx - ancho / 2.0 + u * ancho, cy - amp * (std::f64::consts::TAU * u).sin());
                if let Some((px, py)) = prev {
                    d.linea(px, py, p.0, p.1, g);
                }
                prev = Some(p);
            }
        }
    }
    Some(d)
}

/// Devuelve la fuente con las letras españolas. Las casillas que ya tenían algo se reemplazan;
/// las caras a las que les faltan letras base se dejan como están.
pub fn agregar_letras(original: &[u8]) -> Result<Vec<u8>, String> {
    let caras = leer_caras(original)?;
    let mut out = original.to_vec();
    let mut cambios = 0;
    for cara in &caras {
        let ver = |c: char| -> Option<Dibujo> {
            let l = cara.letras.get(indice(c as u8))?;
            leer_dibujo(original, l, cara.alto)
        };
        let Some(m) = medir(&ver) else { continue };
        for &(c, codigo) in MAPA {
            let Some(entrada) = cara.letras.get(indice(codigo)) else { continue };
            let Some(d) = armar(c, &ver, &m) else { continue };
            let datos = comprimir(&d);
            let pos = out.len() as u32;
            out.extend_from_slice(&datos);
            let e = entrada.entrada;
            out[e..e + 2].copy_from_slice(&(d.an as u16).to_le_bytes());
            out[e + 2..e + 6].copy_from_slice(&pos.to_le_bytes());
            out[e + 6..e + 10].copy_from_slice(&(datos.len() as u32).to_le_bytes());
            cambios += 1;
        }
    }
    if cambios == 0 {
        return Err("No pude dibujar las letras con acento en esta fuente".into());
    }
    let tam = out.len() as u32;
    out[8..12].copy_from_slice(&tam.to_le_bytes());
    Ok(out)
}

/// Para revisar a ojo: dibuja una letra como texto (# = tinta).
#[cfg(test)]
pub fn ver_letra(fnl: &[u8], cara: usize, codigo: u8) -> Option<String> {
    let caras = leer_caras(fnl).ok()?;
    let c = caras.get(cara)?;
    let d = leer_dibujo(fnl, c.letras.get(indice(codigo))?, c.alto)?;
    let mut s = String::new();
    for y in 0..d.al {
        if d.fila_con_tinta(y) {
            s.extend((0..d.an).map(|x| if d.px[y * d.an + x] { '#' } else { '.' }));
            s.push('\n');
        }
    }
    Some(s)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Fuente mínima con una cara de 20 px: letras hechas con rectángulos.
    fn fuente_falsa() -> Vec<u8> {
        let alto = 20;
        let an = 10;
        let mut dibujos: Vec<Option<Dibujo>> = vec![None; 158];
        let rect = |y0: usize, y1: usize, x0: usize, x1: usize, d: &mut Dibujo| {
            for y in y0..=y1 {
                for x in x0..=x1 {
                    d.set(x as i64, y as i64, true);
                }
            }
        };
        for c in ['a', 'e', 'i', 'o', 'u', 'n', 'x', 'l', 'H', 'A', 'E', 'I', 'O', 'U', 'N', '?', '!'] {
            let mut d = Dibujo { an, al: alto, px: vec![false; an * alto] };
            let mayus = c.is_uppercase() || c == 'l' || c == '?' || c == '!';
            rect(if mayus { 5 } else { 9 }, 16, 3, 5, &mut d);
            if c == 'i' {
                rect(5, 6, 3, 5, &mut d);
            }
            if c == '?' {
                rect(5, 6, 3, 8, &mut d);
            }
            dibujos[indice(c as u8)] = Some(d);
        }
        let mut datos = Vec::new();
        let mut indice_b = Vec::new();
        indice_b.extend_from_slice(&1u32.to_le_bytes());
        indice_b.extend_from_slice(&1u32.to_le_bytes());
        indice_b.extend_from_slice(&(alto as u32).to_le_bytes());
        indice_b.extend_from_slice(&0u32.to_le_bytes());
        indice_b.extend_from_slice(&158u32.to_le_bytes());
        let inicio_datos = 16 + indice_b.len() + 158 * 10;
        for d in &dibujos {
            match d {
                Some(d) => {
                    let z = comprimir(d);
                    indice_b.extend_from_slice(&(an as u16).to_le_bytes());
                    indice_b.extend_from_slice(&((inicio_datos + datos.len()) as u32).to_le_bytes());
                    indice_b.extend_from_slice(&(z.len() as u32).to_le_bytes());
                    datos.extend_from_slice(&z);
                }
                None => indice_b.extend_from_slice(&[10, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            }
        }
        let mut f = b"FNA\0".to_vec();
        f.extend_from_slice(&0u32.to_le_bytes());
        f.extend_from_slice(&((16 + indice_b.len() + datos.len()) as u32).to_le_bytes());
        f.extend_from_slice(&(indice_b.len() as u32).to_le_bytes());
        f.extend_from_slice(&indice_b);
        f.extend_from_slice(&datos);
        f
    }

    #[test]
    fn dibuja_las_letras() {
        let f = fuente_falsa();
        let n = agregar_letras(&f).unwrap();
        assert_eq!(u32_en(&n, 8).unwrap() as usize, n.len());
        // Todas las casillas quedan con dibujo y lo original no cambia.
        for &(_, c) in MAPA {
            assert!(ver_letra(&n, 0, c).is_some(), "falta {c:x}");
        }
        assert_eq!(ver_letra(&n, 0, b'a'), ver_letra(&f, 0, b'a'));
        // La «á» tiene tinta más arriba que la «a».
        let a = ver_letra(&f, 0, b'a').unwrap().lines().count();
        let aa = ver_letra(&n, 0, 0xA1).unwrap().lines().count();
        assert!(aa > a);
        // La «í» no conserva el punto pegado: su tinta de arriba es el acento.
        assert!(ver_letra(&n, 0, 0xA3).is_some());
    }

    /// Con la fuente real de Evenicle (REX_EVENICLE=carpeta con EvenicleFont.fnl), guarda una
    /// muestra de las letras nuevas en la carpeta temporal para mirarlas.
    #[test]
    fn evenicle_real() {
        let Ok(dir) = std::env::var("REX_EVENICLE") else { return };
        let f = std::fs::read(std::path::Path::new(&dir).join("EvenicleFont.fnl")).unwrap();
        let n = agregar_letras(&f).unwrap();
        let mut s = String::new();
        for &(c, cod) in MAPA {
            s.push_str(&format!("── {c}\n{}", ver_letra(&n, 8, cod).unwrap_or_default()));
        }
        std::fs::write(std::env::temp_dir().join("rex_letras.txt"), s).unwrap();
        std::fs::write(std::env::temp_dir().join("rex_fuente.fnl"), n).unwrap();
    }
}
