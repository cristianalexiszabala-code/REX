//! Los archivos que comparten el gancho y REX. Una vista («.rxt») es la imagen como la tiene la
//! gráfica: cabecera de 20 bytes (RXT1, ancho, alto, niveles, formato DXGI) y los datos en LZ4.
use std::io::{Read, Write};
use std::path::Path;

pub const MARCA: &[u8; 4] = b"RXT1";
/// Nada sano pasa de aquí (8192×8192 sin comprimir).
const TOPE: usize = 300 << 20;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cabeza { pub ancho: u32, pub alto: u32, pub niveles: u32, pub formato: u32 }

/// (bytes por bloque, lado del bloque) de los formatos que sirven. None = no se toca.
pub fn bloque(formato: u32) -> Option<(u32, u32)> {
    match formato {
        27..=29 | 87 | 88 | 90..=93 => Some((4, 1)),
        70..=72 => Some((8, 4)),
        73..=78 | 97..=99 => Some((16, 4)),
        _ => None,
    }
}

/// El formato «sin tipo», el normal y el «sRGB» guardan los mismos puntos: cuentan como uno.
pub fn clase(formato: u32) -> u32 {
    match formato { 27..=29 => 28, 87 | 90 | 91 => 87, 88 | 92 | 93 => 88, 70..=72 => 71, 73..=75 => 74, 76..=78 => 77, 97..=99 => 98, f => f }
}

/// (bytes por fila, filas) de una imagen ya sin relleno.
pub fn fila(ancho: u32, alto: u32, formato: u32) -> Option<(usize, usize)> {
    let (b, l) = bloque(formato)?;
    Some(((ancho.div_ceil(l) * b) as usize, alto.div_ceil(l) as usize))
}

pub fn largo(c: &Cabeza) -> Option<usize> {
    if c.ancho == 0 || c.alto == 0 || c.ancho > 16384 || c.alto > 16384 || c.niveles == 0 || c.niveles > 15 { return None; }
    let mut n = 0;
    for i in 0..c.niveles {
        let (f, a) = fila((c.ancho >> i).max(1), (c.alto >> i).max(1), c.formato)?;
        n += f * a;
    }
    (n <= TOPE).then_some(n)
}

pub fn cabeza(b: &[u8]) -> Option<Cabeza> {
    if b.len() < 20 || &b[..4] != MARCA { return None; }
    let u = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    Some(Cabeza { ancho: u(4), alto: u(8), niveles: u(12), formato: u(16) })
}

pub fn leer(p: &Path) -> Option<(Cabeza, Vec<u8>)> {
    let mut f = std::fs::File::open(p).ok()?;
    let mut b = [0u8; 20];
    f.read_exact(&mut b).ok()?;
    let c = cabeza(&b)?;
    let n = largo(&c)?;
    let mut d = Vec::with_capacity(n);
    lz4_flex::frame::FrameDecoder::new(std::io::BufReader::new(f)).take(n as u64 + 1).read_to_end(&mut d).ok()?;
    (d.len() == n).then_some((c, d))
}

/// Queda entero o no queda: se escribe al lado y se renombra.
pub fn guardar(p: &Path, c: &Cabeza, datos: &[u8]) -> std::io::Result<()> {
    let tmp = p.with_extension("rextmp");
    let mut f = std::fs::File::create(&tmp)?;
    f.write_all(MARCA)?;
    for v in [c.ancho, c.alto, c.niveles, c.formato] { f.write_all(&v.to_le_bytes())?; }
    let mut z = lz4_flex::frame::FrameEncoder::new(f);
    z.write_all(datos)?;
    z.finish().map_err(std::io::Error::other)?;
    std::fs::rename(&tmp, p)
}

/// El nombre de una imagen sale de lo que contiene: es el mismo cada vez que se abre el juego.
pub fn nombre(c: &Cabeza, datos: &[u8]) -> String {
    let semilla = (c.ancho as u64) << 32 | (c.alto as u64) << 8 | clase(c.formato) as u64;
    format!("{:032x}", xxhash_rust::xxh3::xxh3_128_with_seed(datos, semilla))
}
