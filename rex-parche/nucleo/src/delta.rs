//! Diferencia entre dos archivos: «copia este trozo del original» o «pon estos bytes».
//! Sirve igual para un .json de 10 KB que para un package.nw de 2 GB (el original no se carga en memoria).
use crate::Huella;
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Read, Seek, SeekFrom, Write};

const PRIMO: u64 = 0x100_0000_01b3;
const TROZOS_MAX: usize = 4 << 20;

fn malo(t: &str) -> io::Error { io::Error::new(io::ErrorKind::InvalidData, t) }

fn numero(s: &mut impl Write, mut n: u64) -> io::Result<()> {
    while n >= 0x80 { s.write_all(&[n as u8 | 0x80])?; n >>= 7; }
    s.write_all(&[n as u8])
}
fn leer_numero(e: &mut impl BufRead) -> io::Result<Option<u64>> {
    let (mut n, mut i) = (0u64, 0);
    loop {
        let mut b = [0u8];
        if e.read(&mut b)? == 0 { return if i == 0 { Ok(None) } else { Err(malo("cortado")) }; }
        if i > 63 { return Err(malo("número")); }
        n |= ((b[0] & 0x7f) as u64) << i;
        if b[0] < 0x80 { return Ok(Some(n)); }
        i += 7;
    }
}

/// Trozos del original, para encontrarlos en el nuevo.
pub struct Indice<'a> { base: &'a [u8], bloque: usize, tabla: HashMap<u64, usize> }

fn sumar(b: &[u8]) -> u64 { b.iter().fold(0u64, |h, x| h.wrapping_mul(PRIMO).wrapping_add(*x as u64 + 1)) }

impl<'a> Indice<'a> {
    pub fn nuevo(base: &'a [u8]) -> Self {
        let mut bloque = 16;
        while base.len() / bloque > TROZOS_MAX { bloque *= 2; }
        let mut tabla = HashMap::with_capacity(base.len() / bloque);
        for (i, b) in base.chunks_exact(bloque).enumerate() { tabla.entry(sumar(b)).or_insert(i * bloque); }
        Indice { base, bloque, tabla }
    }
}

/// Escribe en `salida` cómo pasar de la base a `nuevo`. Devuelve cuántos bytes ocupó.
pub fn crear(ind: &Indice, nuevo: &[u8], salida: &mut impl Write) -> io::Result<u64> {
    struct Contar<'w, W: Write>(&'w mut W, u64);
    impl<W: Write> Write for Contar<'_, W> {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> { let n = self.0.write(b)?; self.1 += n as u64; Ok(n) }
        fn flush(&mut self) -> io::Result<()> { self.0.flush() }
    }
    let mut z = ZlibEncoder::new(Contar(salida, 0), Compression::best());
    let (base, b) = (ind.base, ind.bloque);
    let quita = (1..b).fold(1u64, |p, _| p.wrapping_mul(PRIMO));
    // `suelto`: desde dónde hay bytes nuevos sin escribir; `sigue`: dónde terminó la última copia.
    let (mut i, mut suelto, mut sigue) = (0usize, 0usize, 0usize);
    let mut h: Option<u64> = None;
    while i + b <= nuevo.len() && !ind.tabla.is_empty() {
        let v = h.unwrap_or_else(|| sumar(&nuevo[i..i + b]));
        // Primero lo que viene justo después de la última copia (cambio del mismo largo) y luego la tabla.
        let candidato = Some(sigue + (i - suelto)).filter(|&p| p + b <= base.len() && base[p..p + b] == nuevo[i..i + b])
            .or_else(|| ind.tabla.get(&v).copied().filter(|&p| base[p..p + b] == nuevo[i..i + b]));
        let Some(mut p) = candidato else {
            if i + b < nuevo.len() {
                h = Some(v.wrapping_sub((nuevo[i] as u64 + 1).wrapping_mul(quita)).wrapping_mul(PRIMO).wrapping_add(nuevo[i + b] as u64 + 1));
            }
            i += 1;
            continue;
        };
        let mut fin = p + b;
        let mut j = i + b;
        while p > 0 && i > suelto && base[p - 1] == nuevo[i - 1] { p -= 1; i -= 1; }
        while fin < base.len() && j < nuevo.len() && base[fin] == nuevo[j] { fin += 1; j += 1; }
        if i > suelto {
            numero(&mut z, ((i - suelto) as u64) << 1 | 1)?;
            z.write_all(&nuevo[suelto..i])?;
        }
        numero(&mut z, ((j - i) as u64) << 1)?;
        numero(&mut z, p as u64)?;
        (i, suelto, sigue, h) = (j, j, fin, None);
    }
    if suelto < nuevo.len() {
        numero(&mut z, ((nuevo.len() - suelto) as u64) << 1 | 1)?;
        z.write_all(&nuevo[suelto..])?;
    }
    Ok(z.finish()?.1)
}

/// Reconstruye el archivo nuevo. Nunca escribe más de lo que dice la ficha y comprueba la huella final.
pub fn aplicar<B: Read + Seek>(mut base: Option<B>, delta: impl Read, salida: &mut impl Write, espera: &Huella) -> io::Result<()> {
    let mut e = BufReader::new(ZlibDecoder::new(delta));
    let mut h = Sha256::new();
    let mut quedan = espera.tam;
    let mut buf = vec![0u8; 1 << 16];
    while let Some(n) = leer_numero(&mut e)? {
        let mut largo = n >> 1;
        if largo > quedan { return Err(malo("largo")); }
        quedan -= largo;
        if n & 1 == 0 {
            let p = leer_numero(&mut e)?.ok_or_else(|| malo("cortado"))?;
            base.as_mut().ok_or_else(|| malo("sin base"))?.seek(SeekFrom::Start(p))?;
        }
        while largo > 0 {
            let t = largo.min(buf.len() as u64) as usize;
            if n & 1 == 1 { e.read_exact(&mut buf[..t])?; } else { base.as_mut().unwrap().read_exact(&mut buf[..t])?; }
            h.update(&buf[..t]);
            salida.write_all(&buf[..t])?;
            largo -= t as u64;
        }
    }
    if quedan != 0 || crate::hex(h.finalize()) != espera.sha { return Err(malo("huella")); }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Cursor;

    fn ida_y_vuelta(a: &[u8], b: &[u8]) -> usize {
        let mut d = vec![];
        let n = crear(&Indice::nuevo(a), b, &mut d).unwrap();
        assert_eq!(n as usize, d.len());
        let mut s = vec![];
        let h = Huella { tam: b.len() as u64, sha: crate::hex(Sha256::digest(b)) };
        aplicar(Some(Cursor::new(a)), &d[..], &mut s, &h).unwrap();
        assert_eq!(s, b);
        assert!(aplicar(Some(Cursor::new(a)), &d[..], &mut vec![], &Huella { tam: h.tam, sha: "0".repeat(64) }).is_err());
        d.len()
    }
    fn azar(n: usize, mut x: u64) -> Vec<u8> {
        (0..n).map(|_| { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x as u8 }).collect()
    }

    #[test]
    fn reconstruye_de_todo() {
        ida_y_vuelta(b"", b"");
        ida_y_vuelta(b"", b"nuevo");
        ida_y_vuelta(b"viejo y largo, bastante largo", b"");
        ida_y_vuelta(b"corto", b"corta");
        ida_y_vuelta(&[7; 5000], &[7; 9000]);
        for s in 1..60u64 {
            // Cortes, inserciones y cambios al azar.
            let a = azar(3000 + s as usize * 37, s);
            let mut b = a.clone();
            for k in 0..s as usize % 9 {
                let p = (k * 911 + s as usize * 13) % b.len();
                match k % 3 { 0 => { b.remove(p); } 1 => { b.splice(p..p, *b"ny"); } _ => b[p] ^= 1 }
            }
            if s % 4 == 0 { b.rotate_left(1000); }
            ida_y_vuelta(&a, &b);
        }
    }

    #[test]
    fn solo_guarda_lo_que_cambia() {
        let a = azar(3_000_000, 5);
        let mut b = a.clone();
        b.splice(1_000_000..1_000_010, *b"Hola, aventurero");
        assert!(ida_y_vuelta(&a, &b) < 200);
    }

    #[test]
    fn un_parche_malo_no_se_sale() {
        let mut z = ZlibEncoder::new(vec![], Compression::fast());
        numero(&mut z, 1 << 40 << 1 | 1).unwrap();
        let d = z.finish().unwrap();
        let h = Huella { tam: 10, sha: String::new() };
        assert!(aplicar(None::<Cursor<&[u8]>>, &d[..], &mut vec![], &h).is_err());
    }
}
