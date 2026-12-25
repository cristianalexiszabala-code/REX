//! An entry's packed data as one stream, across the volumes it is split over.

use std::io::{self, Read, Seek, SeekFrom};

use crate::cripto::Cbc;
use crate::entry::Segment;

/// Reads the segments of one entry in order, seeking into each volume as needed. Ends (returns
/// 0) after the last byte of the last segment; a volume that ends early is an error.
pub(crate) struct Packed<'a, R> {
    volumes: &'a mut [R],
    segments: &'a [Segment],
    next: usize,
    current: Option<usize>,
    left: u64,
    total_left: u64,
    cifra: Option<Descifra>,
}

/// Lo ya descifrado que falta por entregar.
struct Descifra {
    /// Uno por parte, o uno solo si el cifrado sigue de corrido entre las partes.
    cbc: Vec<Cbc>,
    buf: Vec<u8>,
    en: usize,
}

impl<'a, R: Read + Seek> Packed<'a, R> {
    pub(crate) fn new(volumes: &'a mut [R], segments: &'a [Segment]) -> Self {
        let total_left = segments
            .iter()
            .fold(0u64, |a, s| a.saturating_add(s.length));
        Self {
            volumes,
            segments,
            next: 0,
            current: None,
            left: 0,
            total_left,
            cifra: None,
        }
    }

    pub(crate) fn con_cifra(mut self, cbc: Vec<Cbc>) -> Self {
        if !cbc.is_empty() {
            self.cifra = Some(Descifra { cbc, buf: Vec::new(), en: 0 });
        }
        self
    }

    /// Nothing left but the padding of the last encrypted block.
    pub(crate) fn acabado(&self) -> bool {
        self.total_left < if self.cifra.is_some() { 16 } else { 1 }
    }

    /// Packed bytes not read yet.
    pub(crate) fn remaining(&self) -> u64 {
        self.total_left
    }
}

impl<R: Read + Seek> Read for Packed<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let Some(mut c) = self.cifra.take() else {
            let n = self.crudo(buf)?;
            self.total_left = self.total_left.saturating_sub(n as u64);
            return Ok(n);
        };
        let r = self.claro(&mut c, buf);
        self.cifra = Some(c);
        r
    }
}

impl<R: Read + Seek> Packed<'_, R> {
    fn claro(&mut self, c: &mut Descifra, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if c.en == c.buf.len() {
            c.buf.resize(64 * 1024, 0);
            let (mut n, mut parte) = (0, None);
            while n < c.buf.len() {
                // Con un cifrado por parte, un bloque nunca mezcla dos.
                if self.left == 0 && parte.is_some() && c.cbc.len() > 1 {
                    break;
                }
                match self.crudo(&mut c.buf[n..])? {
                    0 => break,
                    k => n += k,
                }
                parte = Some(self.next - 1);
            }
            c.buf.truncate(n / 16 * 16);
            c.en = 0;
            if n % 16 != 0 {
                return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "encrypted data ends inside a block"));
            }
            let Some(parte) = parte else { return Ok(0) };
            let cual = parte.min(c.cbc.len() - 1);
            c.cbc[cual].descifrar(&mut c.buf);
        }
        let n = buf.len().min(c.buf.len() - c.en);
        buf[..n].copy_from_slice(&c.buf[c.en..c.en + n]);
        c.en += n;
        self.total_left = self.total_left.saturating_sub(n as u64);
        Ok(n)
    }

    /// Los bytes tal como están en el archivo.
    fn crudo(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        while self.left == 0 {
            let Some(seg) = self.segments.get(self.next) else {
                return Ok(0);
            };
            self.next += 1;
            if seg.length == 0 {
                continue;
            }
            let v = seg.volume as usize;
            let vol = self
                .volumes
                .get_mut(v)
                .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing volume"))?;
            vol.seek(SeekFrom::Start(seg.offset))?;
            self.current = Some(v);
            self.left = seg.length;
        }
        let v = self.current.unwrap_or(0);
        let want = buf
            .len()
            .min(usize::try_from(self.left).unwrap_or(usize::MAX));
        let n = self.volumes[v].read(&mut buf[..want])?;
        if n == 0 {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "volume ends inside packed data",
            ));
        }
        self.left -= n as u64;
        Ok(n)
    }
}
