//! Archivos .xp3 de Kirikiri (krkr2 y krkrz): leer la lista y los archivos, y escribir
//! un patchN.xp3 nuevo sin comprimir. Hecho a mano para no depender de nada asíncrono.
//! Firmado: CAZU
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom, Write};
use std::path::Path;

const MAGIA: [u8; 11] = [0x58, 0x50, 0x33, 0x0D, 0x0A, 0x20, 0x0A, 0x1A, 0x8B, 0x67, 0x01];

pub struct Entrada {
    pub nombre: String,
    pub cifrado: bool,
    /// (comprimido con zlib, posición, tamaño original, tamaño guardado)
    trozos: Vec<(bool, u64, u64, u64)>,
}

pub struct Xp3 {
    f: BufReader<File>,
    pub entradas: Vec<Entrada>,
}

fn u16_(b: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
}
fn u32_(b: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}
fn u64_(b: &[u8], i: usize) -> Option<u64> {
    Some(u64::from_le_bytes(b.get(i..i + 8)?.try_into().ok()?))
}

fn leer_u64(f: &mut impl Read) -> std::io::Result<u64> {
    let mut b = [0; 8];
    f.read_exact(&mut b)?;
    Ok(u64::from_le_bytes(b))
}

impl Xp3 {
    pub fn abrir(ruta: &Path) -> Result<Xp3, String> {
        let error = |e: std::io::Error| format!("{}: {e}", ruta.display());
        let mut f = BufReader::new(File::open(ruta).map_err(error)?);
        let mut m = [0; 11];
        f.read_exact(&mut m).map_err(error)?;
        if m != MAGIA {
            return Err(format!("{} no es un .xp3", ruta.display()));
        }
        let mut indice = leer_u64(&mut f).map_err(error)?;
        if indice == 0x17 {
            // Cabecera nueva: versión (u32), en 0x17 el byte 0x80, 8 bytes y la posición del índice.
            f.seek(SeekFrom::Start(0x17 + 1 + 8)).map_err(error)?;
            indice = leer_u64(&mut f).map_err(error)?;
        }
        f.seek(SeekFrom::Start(indice)).map_err(error)?;
        let mut tipo = [0; 1];
        f.read_exact(&mut tipo).map_err(error)?;
        let datos = if tipo[0] & 7 == 1 {
            let comp = leer_u64(&mut f).map_err(error)?;
            let _orig = leer_u64(&mut f).map_err(error)?;
            let mut z = Vec::new();
            (&mut f).take(comp).read_to_end(&mut z).map_err(error)?;
            let mut d = Vec::new();
            flate2::read::ZlibDecoder::new(&z[..]).read_to_end(&mut d).map_err(error)?;
            d
        } else {
            let n = leer_u64(&mut f).map_err(error)?;
            let mut d = Vec::new();
            (&mut f).take(n).read_to_end(&mut d).map_err(error)?;
            d
        };
        Ok(Xp3 { f, entradas: indice_de(&datos) })
    }

    /// Contenido completo de una entrada (ya descomprimido).
    pub fn leer(&mut self, i: usize) -> Result<Vec<u8>, String> {
        let mut out = Vec::new();
        for &(z, pos, _orig, guardado) in &self.entradas[i].trozos {
            self.f.seek(SeekFrom::Start(pos)).map_err(|e| e.to_string())?;
            let mut b = Vec::new();
            (&mut self.f).take(guardado).read_to_end(&mut b).map_err(|e| e.to_string())?;
            if z {
                flate2::read::ZlibDecoder::new(&b[..]).read_to_end(&mut out).map_err(|e| e.to_string())?;
            } else {
                out.extend_from_slice(&b);
            }
        }
        Ok(out)
    }
}

/// Recorre los bloques "File" del índice (los demás bloques se saltan).
fn indice_de(d: &[u8]) -> Vec<Entrada> {
    let mut v = Vec::new();
    let mut i = 0;
    while i + 12 <= d.len() {
        let tam = u64_(d, i + 4).unwrap_or(0) as usize;
        let fin = (i + 12).saturating_add(tam).min(d.len());
        if &d[i..i + 4] == b"File" {
            let mut e = Entrada { nombre: String::new(), cifrado: false, trozos: Vec::new() };
            let mut j = i + 12;
            while j + 12 <= fin {
                let t = u64_(d, j + 4).unwrap_or(0) as usize;
                let c = j + 12;
                match &d[j..j + 4] {
                    b"info" => {
                        e.cifrado = u32_(d, c).unwrap_or(0) & 0x8000_0000 != 0;
                        let n = u16_(d, c + 20).unwrap_or(0) as usize;
                        let u: Vec<u16> = (0..n).filter_map(|k| u16_(d, c + 22 + k * 2)).collect();
                        e.nombre = String::from_utf16_lossy(&u);
                    }
                    b"segm" => {
                        let mut k = c;
                        while k + 28 <= (c + t).min(fin) {
                            let z = u32_(d, k).unwrap_or(0) & 7 == 1;
                            e.trozos.push((z, u64_(d, k + 4).unwrap_or(0), u64_(d, k + 12).unwrap_or(0), u64_(d, k + 20).unwrap_or(0)));
                            k += 28;
                        }
                    }
                    _ => {}
                }
                j = c.saturating_add(t);
            }
            if !e.nombre.is_empty() {
                v.push(e);
            }
        }
        i = fin;
    }
    v
}

fn adler32(b: &[u8]) -> u32 {
    let (mut a, mut s) = (1u32, 0u32);
    for c in b.chunks(5552) {
        for &x in c {
            a += x as u32;
            s += a;
        }
        a %= 65521;
        s %= 65521;
    }
    (s << 16) | a
}

/// Escribe un .xp3 (formato clásico, sin comprimir) con estos archivos.
#[cfg(test)]
pub fn escribir(ruta: &Path, archivos: &[(String, Vec<u8>)]) -> Result<(), String> {
    escribir_con(ruta, archivos, true)
}

/// Igual, pero con las huellas (adlr) en 0: así lo marca Xp3Pack de KirikiriTools para que
/// su version.dll no pase esos archivos por el descifrado del juego (juegos cifrados).
pub fn escribir_con(ruta: &Path, archivos: &[(String, Vec<u8>)], huella: bool) -> Result<(), String> {
    let mut datos = Vec::new();
    let mut indice = Vec::new();
    let base = 11 + 8;
    for (nombre, b) in archivos {
        let pos = (base + datos.len()) as u64;
        datos.extend_from_slice(b);
        let n: Vec<u16> = nombre.encode_utf16().collect();
        let mut info = Vec::new();
        info.extend_from_slice(&0u32.to_le_bytes());
        info.extend_from_slice(&(b.len() as u64).to_le_bytes());
        info.extend_from_slice(&(b.len() as u64).to_le_bytes());
        info.extend_from_slice(&(n.len() as u16).to_le_bytes());
        for u in &n {
            info.extend_from_slice(&u.to_le_bytes());
        }
        let mut segm = Vec::new();
        segm.extend_from_slice(&0u32.to_le_bytes());
        segm.extend_from_slice(&pos.to_le_bytes());
        segm.extend_from_slice(&(b.len() as u64).to_le_bytes());
        segm.extend_from_slice(&(b.len() as u64).to_le_bytes());
        let adlr = if huella { adler32(b) } else { 0 }.to_le_bytes();
        let mut file = Vec::new();
        for (id, c) in [(b"info", &info[..]), (b"segm", &segm[..]), (b"adlr", &adlr[..])] {
            file.extend_from_slice(id);
            file.extend_from_slice(&(c.len() as u64).to_le_bytes());
            file.extend_from_slice(c);
        }
        indice.extend_from_slice(b"File");
        indice.extend_from_slice(&(file.len() as u64).to_le_bytes());
        indice.extend_from_slice(&file);
    }
    let mut out = Vec::with_capacity(base + datos.len() + indice.len() + 9);
    out.extend_from_slice(&MAGIA);
    out.extend_from_slice(&((base + datos.len()) as u64).to_le_bytes());
    out.extend_from_slice(&datos);
    out.push(0);
    out.extend_from_slice(&(indice.len() as u64).to_le_bytes());
    out.extend_from_slice(&indice);
    let tmp = ruta.with_extension("xp3.rextmp");
    File::create(&tmp).and_then(|mut f| f.write_all(&out)).map_err(|e| format!("No pude escribir {}: {e}", ruta.display()))?;
    std::fs::rename(&tmp, ruta).map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let dir = std::env::temp_dir().join(format!("rex_xp3_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let r = dir.join("patch2.xp3");
        escribir(&r, &[("first.ks".into(), b"Hola[p]".to_vec()), ("scenario/b.ks".into(), vec![1, 2, 3])]).unwrap();
        let mut x = Xp3::abrir(&r).unwrap();
        assert_eq!(x.entradas.len(), 2);
        assert_eq!(x.entradas[1].nombre, "scenario/b.ks");
        assert_eq!(x.leer(0).unwrap(), b"Hola[p]");
        assert_eq!(x.leer(1).unwrap(), [1, 2, 3]);
        assert_eq!(adler32(b"Wikipedia"), 0x11E6_0398);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
