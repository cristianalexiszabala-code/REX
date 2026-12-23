//! El archivo .rexparche: marca, ficha (JSON), diferencias y, al final, su huella y su largo.
//! El .exe para compartir es el programa genérico con estos mismos bytes pegados detrás.
use crate::{disco, fallo, Ficha, Fallo, R};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const MARCA: &[u8; 8] = b"REXPAR01";
const FIN: &[u8; 8] = b"REXFIN01";
const COLA: u64 = 32 + 8 + 8;
const FICHA_MAX: u32 = 64 << 20;
pub const FORMATO: u32 = 1;

pub struct Parche {
    pub ficha: Ficha,
    archivo: PathBuf,
    /// Dónde empiezan las diferencias y cuánto miden.
    datos: u64,
    largo: u64,
}

/// `delante`: el programa genérico (None = .rexparche suelto). `trozos`: las diferencias seguidas.
pub fn escribir(salida: &Path, delante: Option<&Path>, ficha: &Ficha, trozos: &Path) -> R<()> {
    let nombre = salida.display().to_string();
    let e = disco(&nombre);
    let mut tmp = salida.as_os_str().to_owned();
    tmp.push(".rextmp");
    let tmp = PathBuf::from(tmp);
    let hacer = || -> io::Result<()> {
        let mut s = io::BufWriter::new(File::create(&tmp)?);
        if let Some(d) = delante { io::copy(&mut File::open(d)?, &mut s)?; }
        let json = serde_json::to_vec(ficha)?;
        let mut h = Sha256::new();
        let mut largo = 0u64;
        let mut poner = |b: &[u8]| -> io::Result<()> { h.update(b); largo += b.len() as u64; s.write_all(b) };
        poner(MARCA)?;
        poner(&(json.len() as u32).to_le_bytes())?;
        poner(&json)?;
        let (mut t, mut b) = (File::open(trozos)?, vec![0u8; 1 << 16]);
        loop { let n = t.read(&mut b)?; if n == 0 { break; } poner(&b[..n])?; }
        s.write_all(&h.finalize())?;
        s.write_all(&largo.to_le_bytes())?;
        s.write_all(FIN)?;
        s.into_inner().map_err(|e| e.into_error())?.sync_all()?;
        std::fs::rename(&tmp, salida)
    };
    hacer().map_err(|x| { let _ = std::fs::remove_file(&tmp); e(x) })
}

/// Lee y comprueba un parche (.rexparche o .exe). No toca ningún juego.
pub fn abrir(p: &Path) -> R<Parche> {
    let nombre = p.display().to_string();
    let e = disco(&nombre);
    let mut f = File::open(p).map_err(&e)?;
    let total = f.metadata().map_err(&e)?.len();
    if total < COLA + 12 { return fallo("no_parche", ""); }
    let mut cola = [0u8; COLA as usize];
    f.seek(SeekFrom::End(-(COLA as i64))).and_then(|_| f.read_exact(&mut cola)).map_err(&e)?;
    f.seek(SeekFrom::Start(0)).map_err(&e)?;
    let mut m = [0u8; 8];
    f.read_exact(&mut m).map_err(&e)?;
    if &cola[40..] != FIN { return fallo(if &m == MARCA { "danado" } else { "no_parche" }, ""); }
    let largo = u64::from_le_bytes(cola[32..40].try_into().unwrap());
    if largo < 12 || largo > total - COLA { return fallo("danado", ""); }
    let ini = total - COLA - largo;
    f.seek(SeekFrom::Start(ini)).map_err(&e)?;
    let (mut h, mut b, mut quedan) = (Sha256::new(), vec![0u8; 1 << 17], largo);
    while quedan > 0 {
        let n = quedan.min(b.len() as u64) as usize;
        f.read_exact(&mut b[..n]).map_err(&e)?;
        h.update(&b[..n]);
        quedan -= n as u64;
    }
    if h.finalize()[..] != cola[..32] { return fallo("danado", ""); }
    f.seek(SeekFrom::Start(ini)).map_err(&e)?;
    let mut cab = [0u8; 12];
    f.read_exact(&mut cab).map_err(&e)?;
    if &cab[..8] != MARCA { return fallo("danado", ""); }
    let n = u32::from_le_bytes(cab[8..].try_into().unwrap());
    if n > FICHA_MAX || n as u64 + 12 > largo { return fallo("danado", ""); }
    let mut json = vec![0u8; n as usize];
    f.read_exact(&mut json).map_err(&e)?;
    // El formato se mira antes: una ficha futura puede no parecerse a esta.
    let v: serde_json::Value = serde_json::from_slice(&json).map_err(|_| Fallo { clave: "danado", dato: String::new() })?;
    if v["formato"].as_u64().unwrap_or(0) > FORMATO as u64 { return fallo("nuevo", ""); }
    let ficha: Ficha = serde_json::from_value(v).map_err(|_| Fallo { clave: "danado", dato: String::new() })?;
    ficha.revisar()?;
    let (datos, largo) = (ini + 12 + n as u64, largo - 12 - n as u64);
    let cabe = |d: u64, l: u64| d.checked_add(l).is_some_and(|x| x <= largo);
    if !ficha.archivos.iter().all(|a| cabe(a.desde, a.largo)) || !ficha.wolf.iter().all(|w| cabe(w.desde, w.largo)) { return fallo("danado", ""); }
    Ok(Parche { ficha, archivo: p.to_path_buf(), datos, largo })
}

impl Parche {
    pub fn trozo(&self, desde: u64, largo: u64) -> io::Result<impl Read> {
        debug_assert!(desde + largo <= self.largo);
        let mut f = File::open(&self.archivo)?;
        f.seek(SeekFrom::Start(self.datos + desde))?;
        Ok(io::BufReader::new(f.take(largo)))
    }
}
