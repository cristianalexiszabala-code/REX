//! Archivos con clave. Añadido por REX a rar-reader; escrito desde cero a partir de la nota pública de RARLAB
//! «RAR 5.0 archive format» y del esquema conocido de RAR 3/4 (AES-128 con clave por SHA-1 repetido).
//! No sale de UnRAR. Firmado: CAZU
use aes::cipher::{generic_array::GenericArray, BlockDecrypt, KeyInit};
use hmac::{Hmac, Mac};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use std::collections::HashMap;

use crate::{Error, Result};

/// Lo que guarda el .rar junto a cada archivo cifrado.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cifra {
    Rar4 { sal: [u8; 8] },
    Rar5 { sal: [u8; 16], vueltas: u8, iv: [u8; 16], huella: bool, prueba: Option<[u8; 12]> },
}
impl Cifra {
    /// Las partes de un archivo partido siguen el mismo cifrado de corrido, pero solo la última trae la huella buena.
    pub(crate) fn sigue(&self, otra: &Cifra) -> bool {
        match (*self, *otra) {
            (Cifra::Rar4 { sal: a }, Cifra::Rar4 { sal: b }) => a == b,
            (Cifra::Rar5 { sal: a, vueltas: v, iv: i, .. }, Cifra::Rar5 { sal: b, vueltas: w, iv: j, .. }) => (a, v, i) == (b, w, j),
            _ => false,
        }
    }
}
impl std::fmt::Debug for Cifra {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("Cifra") }
}

#[derive(Clone)]
struct Clave5 { clave: [u8; 32], huella: [u8; 32], prueba: [u8; 8] }

/// La clave que escribió la persona y lo ya calculado con ella: cada cálculo son miles de vueltas.
pub(crate) struct Llave {
    texto: String,
    r4: HashMap<[u8; 8], ([u8; 16], [u8; 16])>,
    r5: HashMap<([u8; 16], u8), Clave5>,
}

/// Un archivo pide hasta 2^24 vueltas en RAR; más sería para dejar el celular pegado.
const MAX_VUELTAS: u8 = 24;

impl Llave {
    pub(crate) fn nueva(texto: &str) -> Self { Llave { texto: texto.chars().take(127).collect(), r4: HashMap::new(), r5: HashMap::new() } }

    fn rar4(&mut self, sal: [u8; 8]) -> ([u8; 16], [u8; 16]) {
        *self.r4.entry(sal).or_insert_with(|| {
            let mut base: Vec<u8> = self.texto.encode_utf16().flat_map(u16::to_le_bytes).collect();
            base.extend(sal);
            if base.len() >= 64 { return rar4_larga(base) }
            let (mut h, mut iv) = (Sha1::new(), [0u8; 16]);
            for i in 0..0x40000u32 {
                h.update(&base);
                h.update(&i.to_le_bytes()[..3]);
                if i % 0x4000 == 0 { iv[(i / 0x4000) as usize] = h.clone().finalize()[19] }
            }
            let d = h.finalize();
            let mut k = [0u8; 16];
            for (k, d) in k.chunks_exact_mut(4).zip(d.chunks_exact(4)) { k.copy_from_slice(&[d[3], d[2], d[1], d[0]]) }
            (k, iv)
        })
    }

    fn rar5(&mut self, sal: [u8; 16], vueltas: u8, prueba: Option<[u8; 12]>) -> Result<Clave5> {
        if vueltas > MAX_VUELTAS { return Err(Error::Corrupt("too many key derivation rounds")) }
        let k = self.r5.entry((sal, vueltas)).or_insert_with(|| {
            // PBKDF2-HMAC-SHA256 seguido: a las 2^n vueltas sale la clave, 16 después la de la huella y 16 después la de prueba.
            let base = <Hmac<Sha256> as Mac>::new_from_slice(self.texto.as_bytes()).expect("HMAC admite cualquier largo");
            let vuelta = |d: &[&[u8]]| -> [u8; 32] { let mut h = base.clone(); d.iter().for_each(|x| h.update(x)); h.finalize().into_bytes().into() };
            let mut u = vuelta(&[&sal, &[0, 0, 0, 1]]);
            let mut t = u;
            let mut sale = [[0u8; 32]; 3];
            for (k, n) in [(1u32 << vueltas) - 1, 16, 16].into_iter().enumerate() {
                for _ in 0..n {
                    u = vuelta(&[&u]);
                    t.iter_mut().zip(u).for_each(|(t, u)| *t ^= u);
                }
                sale[k] = t;
            }
            let mut p = [0u8; 8];
            sale[2].iter().enumerate().for_each(|(i, b)| p[i % 8] ^= b);
            Clave5 { clave: sale[0], huella: sale[1], prueba: p }
        }).clone();
        // La comprobación trae su propia suma: si está dañada, no sirve para decir que la clave es mala.
        if let Some(p) = prueba {
            if Sha256::digest(&p[..8])[..4] == p[8..] && p[..8] != k.prueba { return Err(Error::WrongPassword) }
        }
        Ok(k)
    }

    /// El descifrador de un archivo y, si su huella también va protegida, la clave de la huella.
    pub(crate) fn abrir(&mut self, c: &Cifra) -> Result<(Cbc, Option<[u8; 32]>)> {
        Ok(match *c {
            Cifra::Rar4 { sal } => { let (k, iv) = self.rar4(sal); (Cbc::nuevo(&k, iv), None) }
            Cifra::Rar5 { sal, vueltas, iv, huella, prueba } => { let k = self.rar5(sal, vueltas, prueba)?; (Cbc::nuevo(&k.clave, iv), huella.then_some(k.huella)) }
        })
    }
}

/// Claves de 28 letras o más en RAR 3/4: el SHA-1 de ese programa dejaba sus cuentas escritas encima de la clave cada vez que
/// tomaba de ella un bloque entero, y así quedaron cifrados los archivos.
fn rar4_larga(mut base: Vec<u8>) -> ([u8; 16], [u8; 16]) {
    #[derive(Clone)]
    struct S { h: [u32; 5], buf: Vec<u8>, van: u64 }
    impl S {
        fn bloque(h: &mut [u32; 5], b: &[u8]) -> [u32; 16] {
            let mut w = [0u32; 16];
            w.iter_mut().zip(b.chunks_exact(4)).for_each(|(w, b)| *w = u32::from_be_bytes([b[0], b[1], b[2], b[3]]));
            let [mut a, mut b, mut c, mut d, mut e] = *h;
            for i in 0..80 {
                if i >= 16 { w[i & 15] = (w[(i + 13) & 15] ^ w[(i + 8) & 15] ^ w[(i + 2) & 15] ^ w[i & 15]).rotate_left(1) }
                let (f, k) = match i / 20 { 0 => (b & c | !b & d, 0x5A827999), 1 => (b ^ c ^ d, 0x6ED9EBA1), 2 => (b & c | b & d | c & d, 0x8F1BBCDC), _ => (b ^ c ^ d, 0xCA62C1D6u32) };
                let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(w[i & 15]);
                (a, b, c, d, e) = (t, a, b.rotate_left(30), c, d);
            }
            h.iter_mut().zip([a, b, c, d, e]).for_each(|(h, x)| *h = h.wrapping_add(x));
            w
        }
        fn poner(&mut self, d: &mut [u8]) {
            self.van += d.len() as u64;
            let mut i = 0;
            if self.buf.len() + d.len() >= 64 {
                i = 64 - self.buf.len();
                self.buf.extend(&d[..i]);
                Self::bloque(&mut self.h, &self.buf);
                self.buf.clear();
                while i + 64 <= d.len() {
                    let w = Self::bloque(&mut self.h, &d[i..i + 64]);
                    d[i..i + 64].chunks_exact_mut(4).zip(w).for_each(|(d, w)| d.copy_from_slice(&w.to_le_bytes()));
                    i += 64;
                }
            }
            self.buf.extend(&d[i..]);
        }
        fn fin(mut self) -> [u32; 5] {
            let bits = self.van * 8;
            self.buf.push(0x80);
            while self.buf.len() % 64 != 56 { self.buf.push(0) }
            self.buf.extend(bits.to_be_bytes());
            for b in self.buf.chunks_exact(64) { Self::bloque(&mut self.h, b); }
            self.h
        }
    }
    let (mut s, mut iv) = (S { h: [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0], buf: Vec::with_capacity(128), van: 0 }, [0u8; 16]);
    for i in 0..0x40000u32 {
        s.poner(&mut base);
        s.poner(&mut i.to_le_bytes()[..3]);
        if i % 0x4000 == 0 { iv[(i / 0x4000) as usize] = s.clone().fin()[4] as u8 }
    }
    let mut k = [0u8; 16];
    k.chunks_exact_mut(4).zip(s.fin()).for_each(|(k, h)| k.copy_from_slice(&h.to_le_bytes()));
    (k, iv)
}

/// La huella que guarda el .rar no es la del archivo a secas, sino mezclada con la clave.
pub(crate) fn mezclar(clave: &[u8; 32], huella: &[u8]) -> [u8; 32] {
    let mut h = <Hmac<Sha256> as Mac>::new_from_slice(clave).expect("HMAC admite cualquier largo");
    h.update(huella);
    h.finalize().into_bytes().into()
}
pub(crate) fn mezclar_crc(clave: &[u8; 32], crc: u32) -> u32 {
    mezclar(clave, &crc.to_le_bytes()).chunks_exact(4).fold(0, |a, b| a ^ u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

enum Motor { A128(Box<aes::Aes128Dec>), A256(Box<aes::Aes256Dec>) }
/// AES en modo CBC, solo para leer.
pub(crate) struct Cbc { motor: Motor, antes: [u8; 16] }
impl Cbc {
    fn nuevo(clave: &[u8], iv: [u8; 16]) -> Self {
        let motor = if clave.len() == 16 { Motor::A128(Box::new(aes::Aes128Dec::new(GenericArray::from_slice(clave)))) } else { Motor::A256(Box::new(aes::Aes256Dec::new(GenericArray::from_slice(clave)))) };
        Cbc { motor, antes: iv }
    }
    /// `d` va en bloques completos de 16.
    pub(crate) fn descifrar(&mut self, d: &mut [u8]) {
        for grupo in d.chunks_mut(16 * 64) {
            let mut cifrado = [0u8; 16 * 64];
            cifrado[..grupo.len()].copy_from_slice(grupo);
            let mut b: Vec<_> = grupo.chunks_exact(16).map(GenericArray::clone_from_slice).collect();
            match &self.motor { Motor::A128(m) => m.decrypt_blocks(&mut b), Motor::A256(m) => m.decrypt_blocks(&mut b) }
            for (i, (sale, b)) in grupo.chunks_exact_mut(16).zip(&b).enumerate() {
                let previo = if i == 0 { &self.antes[..] } else { &cifrado[(i - 1) * 16..i * 16] };
                for k in 0..16 { sale[k] = b[k] ^ previo[k] }
            }
            let n = grupo.len() / 16 * 16;
            if n > 0 { self.antes.copy_from_slice(&cifrado[n - 16..n]) }
        }
    }
}

/// Lee en `pos` una cabecera cifrada: `medir` dice cuánto mide a partir de su primer bloque. Devuelve la cabecera sin el relleno
/// y cuánto ocupa en el archivo. `probada` = ya se sabe que la clave es buena.
pub(crate) fn cabecera<R: std::io::Read>(src: &mut R, cbc: &mut Cbc, probada: bool, medir: impl FnOnce(&[u8; 16]) -> Option<usize>) -> Result<(Vec<u8>, u64)> {
    let mal = |e: std::io::Error| if e.kind() == std::io::ErrorKind::UnexpectedEof { Error::Truncated } else { Error::Io(e) };
    let mut uno = [0u8; 16];
    src.read_exact(&mut uno).map_err(mal)?;
    cbc.descifrar(&mut uno);
    // Con la clave mala sale basura: casi nunca da un tamaño posible, y si lo da falla la suma.
    let mide = medir(&uno).filter(|n| (7..=(2 << 20) + 16).contains(n)).ok_or(if probada { Error::Corrupt("encrypted header size") } else { Error::WrongPassword })?;
    let ocupa = mide.div_ceil(16) * 16;
    let mut d = vec![0u8; ocupa];
    src.read_exact(&mut d[16..]).map_err(|e| match mal(e) { Error::Truncated if !probada => Error::WrongPassword, e => e })?;
    cbc.descifrar(&mut d[16..]);
    d[..16].copy_from_slice(&uno);
    d.truncate(mide);
    Ok((d, ocupa as u64))
}
