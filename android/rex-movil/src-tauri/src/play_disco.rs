//! Leer lo justo de un disco de PlayStation (ISO/BIN/CSO) para saber de qué consola es, su serie
//! y, en PS2, el CRC del programa de arranque (así se llaman sus ajustes por juego).
//! Todo con límites: un archivo dañado da error, nunca pánico ni un bucle. Firmado: CAZU
use std::io::{Read, Seek, SeekFrom};

const SECTOR: usize = 2048;
/// Lo más grande que se lee de una vez (programa de arranque de PS2).
const MAX_ARCHIVO: u32 = 64 << 20;

#[derive(Debug, Default, PartialEq)]
pub struct Disco {
    pub consola: &'static str,
    pub serie: String,
    pub titulo: String,
}

fn mal(e: impl std::fmt::Display) -> String {
    format!("No pude leer el disco: {e}")
}

/// Disco .cso (bloques comprimidos con deflate) visto como si fuera un .iso.
pub struct Cso<R> {
    r: R,
    bloque: u64,
    total: u64,
    corre: u8,
    pos: u64,
    cache: (u64, Vec<u8>),
}

impl<R: Read + Seek> Cso<R> {
    pub fn abrir(mut r: R) -> Result<Self, String> {
        let mut c = [0u8; 24];
        r.seek(SeekFrom::Start(0)).map_err(mal)?;
        r.read_exact(&mut c).map_err(mal)?;
        let total = u64::from_le_bytes(c[8..16].try_into().unwrap());
        let bloque = u32::from_le_bytes(c[16..20].try_into().unwrap()) as u64;
        // c[20] = versión (0 o 1; la 2 usa otra compresión), c[21] = alineación.
        if &c[..4] != b"CISO" || !(2048..=1 << 16).contains(&bloque) || c[20] > 1 || c[21] > 16 {
            return Err("Ese .cso no es de un tipo que REX sepa leer".into());
        }
        Ok(Cso { r, bloque, total, corre: c[21], pos: 0, cache: (u64::MAX, Vec::new()) })
    }

    fn cargar(&mut self, n: u64) -> std::io::Result<()> {
        if self.cache.0 == n {
            return Ok(());
        }
        let mut i = [0u8; 8];
        self.r.seek(SeekFrom::Start(24 + n * 4))?;
        self.r.read_exact(&mut i)?;
        let a = u32::from_le_bytes(i[..4].try_into().unwrap());
        let b = u32::from_le_bytes(i[4..].try_into().unwrap());
        let desde = ((a & 0x7fff_ffff) as u64) << self.corre;
        let hasta = ((b & 0x7fff_ffff) as u64) << self.corre;
        let largo = hasta.checked_sub(desde).filter(|l| *l <= self.bloque * 2 + (1 << self.corre)).ok_or(std::io::ErrorKind::InvalidData)?;
        self.r.seek(SeekFrom::Start(desde))?;
        let mut crudo = Vec::new();
        (&mut self.r).take(largo).read_to_end(&mut crudo)?;
        let mut sal = Vec::new();
        if a & 0x8000_0000 != 0 {
            sal = crudo;
        } else {
            flate2::read::DeflateDecoder::new(&crudo[..]).take(self.bloque).read_to_end(&mut sal)?;
        }
        sal.resize(self.bloque as usize, 0);
        self.cache = (n, sal);
        Ok(())
    }
}

impl<R: Read + Seek> Read for Cso<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if self.pos >= self.total {
            return Ok(0);
        }
        self.cargar(self.pos / self.bloque)?;
        let en = (self.pos % self.bloque) as usize;
        let n = buf.len().min(self.cache.1.len() - en).min((self.total - self.pos).min(usize::MAX as u64) as usize);
        buf[..n].copy_from_slice(&self.cache.1[en..en + n]);
        self.pos += n as u64;
        Ok(n)
    }
}

impl<R: Read + Seek> Seek for Cso<R> {
    fn seek(&mut self, a: SeekFrom) -> std::io::Result<u64> {
        let p = match a {
            SeekFrom::Start(p) => Some(p),
            SeekFrom::Current(d) => self.pos.checked_add_signed(d),
            SeekFrom::End(d) => self.total.checked_add_signed(d),
        };
        self.pos = p.ok_or(std::io::ErrorKind::InvalidInput)?;
        Ok(self.pos)
    }
}

/// Imagen ISO9660: sectores de 2048, o de 2352 (.bin de CD) con los datos en +16 o +24.
struct Iso<'a, R> {
    r: &'a mut R,
    paso: u64,
    salto: u64,
}

#[derive(Clone, Copy)]
struct Entrada {
    lba: u32,
    largo: u32,
    carpeta: bool,
}

impl<'a, R: Read + Seek> Iso<'a, R> {
    fn abrir(r: &'a mut R) -> Result<(Self, Entrada), String> {
        for (paso, salto) in [(2048, 0), (2352, 24), (2352, 16)] {
            let mut iso = Iso { r: &mut *r, paso, salto };
            let Ok(s) = iso.sector(16) else { continue };
            if &s[1..6] == b"CD001" {
                let raiz = entrada(&s[156..190]).ok_or("Disco dañado")?;
                // El préstamo de `iso` termina aquí; se vuelve a armar con el mismo lector.
                return Ok((Iso { r, paso, salto }, raiz));
            }
        }
        Err("Ese archivo no parece un disco de PlayStation".into())
    }

    fn sector(&mut self, lba: u32) -> Result<[u8; SECTOR], String> {
        let mut s = [0u8; SECTOR];
        self.r.seek(SeekFrom::Start(lba as u64 * self.paso + self.salto)).map_err(mal)?;
        self.r.read_exact(&mut s).map_err(mal)?;
        Ok(s)
    }

    /// Busca `nombre` (sin «;1») dentro de una carpeta.
    fn buscar(&mut self, en: Entrada, nombre: &str) -> Option<Entrada> {
        if !en.carpeta {
            return None;
        }
        for i in 0..en.largo.div_ceil(SECTOR as u32).min(64) {
            let s = self.sector(en.lba.checked_add(i)?).ok()?;
            let mut p = 0;
            while p + 34 <= SECTOR {
                let largo = s[p] as usize;
                if largo < 34 || p + largo > SECTOR {
                    break;
                }
                let n = (s[p + 32] as usize).min(largo - 33);
                let n = String::from_utf8_lossy(&s[p + 33..p + 33 + n]).into_owned();
                if n.split(';').next().unwrap_or("").trim_end_matches('.').eq_ignore_ascii_case(nombre) {
                    return entrada(&s[p..p + largo]);
                }
                p += largo;
            }
        }
        None
    }

    fn ruta(&mut self, raiz: Entrada, ruta: &str) -> Option<Entrada> {
        ruta.split(['/', '\\']).filter(|p| !p.is_empty()).take(8).try_fold(raiz, |d, p| self.buscar(d, p))
    }

    fn leer(&mut self, e: Entrada, max: u32) -> Result<Vec<u8>, String> {
        if e.largo > max {
            return Err("Archivo del disco demasiado grande".into());
        }
        let mut v = Vec::with_capacity(e.largo as usize);
        for i in 0..e.largo.div_ceil(SECTOR as u32) {
            v.extend_from_slice(&self.sector(e.lba.checked_add(i).ok_or("Disco dañado")?)?);
        }
        v.truncate(e.largo as usize);
        Ok(v)
    }
}

fn entrada(d: &[u8]) -> Option<Entrada> {
    Some(Entrada {
        lba: u32::from_le_bytes(d.get(2..6)?.try_into().ok()?),
        largo: u32::from_le_bytes(d.get(10..14)?.try_into().ok()?),
        carpeta: d.get(25)? & 2 != 0,
    })
}

/// Campos de texto de un PARAM.SFO.
pub fn sfo(d: &[u8]) -> Vec<(String, String)> {
    let u32_en = |p: usize| d.get(p..p + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize);
    let cadena = |p: usize, max: usize| {
        let t = d.get(p..).unwrap_or(&[]);
        let t = &t[..t.len().min(max)];
        String::from_utf8_lossy(&t[..t.iter().position(|&c| c == 0).unwrap_or(t.len())]).into_owned()
    };
    let (Some(b"\0PSF"), Some(claves), Some(datos), Some(n)) = (d.get(..4), u32_en(8), u32_en(12), u32_en(16)) else {
        return Vec::new();
    };
    (0..n.min(128))
        .filter_map(|i| {
            let p = 20 + i * 16;
            let k = d.get(p..p + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize)?;
            let (largo, desde) = (u32_en(p + 4)?, u32_en(p + 12)?);
            Some((cadena(claves.checked_add(k)?, 64), cadena(datos.checked_add(desde)?, largo.min(512))))
        })
        .collect()
}

/// Un .pbp no es un disco: su PARAM.SFO (la cabecera dice dónde) trae la serie y el nombre.
pub fn pbp<R: Read + Seek>(r: &mut R) -> Result<Disco, String> {
    let mut c = [0u8; 16];
    r.rewind().map_err(mal)?;
    r.read_exact(&mut c).map_err(mal)?;
    let en = |p: usize| u32::from_le_bytes([c[p], c[p + 1], c[p + 2], c[p + 3]]);
    let (desde, hasta) = (en(8), en(12));
    if !c.starts_with(b"\0PBP") || hasta <= desde || hasta - desde > 1 << 20 { return Err("No es un .pbp".into()) }
    let mut b = vec![0u8; (hasta - desde) as usize];
    r.seek(SeekFrom::Start(desde as u64)).map_err(mal)?;
    r.read_exact(&mut b).map_err(mal)?;
    let campos = sfo(&b);
    let de = |k: &str| campos.iter().find(|x| x.0 == k).map_or("", |x| x.1.as_str());
    // «ME» = juego de PS1. UCJS10041 lo usan casi todos los caseros: no sirve de serie.
    let ps1 = de("CATEGORY") == "ME";
    let id = de("DISC_ID");
    let serie = match (ps1, serie_de(id)) {
        (true, s) => s,
        _ if serie_valida(id) && id != "UCJS10041" => id.to_string(),
        _ => String::new(),
    };
    Ok(Disco { consola: if ps1 { "ps1" } else { "psp" }, serie, titulo: de("TITLE").to_string() })
}

/// Las imágenes que trae el propio juego: (ícono ICON0, fondo PIC1). Vacío = no trae. Solo PSP y PS3.
pub fn arte<R: Read + Seek>(r: &mut R) -> (Vec<u8>, Vec<u8>) {
    let Ok((mut iso, raiz)) = Iso::abrir(r) else { return Default::default() };
    let mut una = |n: &str| {
        ["PSP_GAME", "PS3_GAME"].iter().find_map(|c| {
            let e = iso.ruta(raiz, &format!("{c}/{n}"))?;
            iso.leer(e, 6 << 20).ok().filter(|b| b.starts_with(PNG))
        })
    };
    let icono = una("ICON0.PNG").unwrap_or_default();
    (icono, una("PIC1.PNG").or_else(|| una("PIC0.PNG")).unwrap_or_default())
}

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Lo mismo en un .pbp: la cabecera dice dónde empieza cada parte.
pub fn arte_pbp<R: Read + Seek>(r: &mut R) -> (Vec<u8>, Vec<u8>) {
    let mut c = [0u8; 40];
    if r.rewind().and_then(|_| r.read_exact(&mut c)).is_err() || !c.starts_with(b"\0PBP") {
        return Default::default();
    }
    let en = |i: usize| u32::from_le_bytes([c[8 + i * 4], c[9 + i * 4], c[10 + i * 4], c[11 + i * 4]]);
    // 0 PARAM.SFO · 1 ICON0 · 2 ICON1 · 3 PIC0 · 4 PIC1 · 5 SND0
    let mut parte = |i: usize| {
        let largo = en(i + 1).checked_sub(en(i)).filter(|n| (8..6 << 20).contains(n))?;
        let mut v = vec![0u8; largo as usize];
        r.seek(SeekFrom::Start(en(i) as u64)).ok()?;
        r.read_exact(&mut v).ok()?;
        v.starts_with(PNG).then_some(v)
    };
    let icono = parte(1).unwrap_or_default();
    (icono, parte(4).or_else(|| parte(3)).unwrap_or_default())
}

/// «BOOT2 = cdrom0:\SLUS_216.78;1» → (true si es PS2, ruta del programa).
fn arranque(cnf: &str) -> Option<(bool, String)> {
    cnf.lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        let ps2 = match k.trim().to_ascii_uppercase().as_str() {
            "BOOT2" => true,
            "BOOT" => false,
            _ => return None,
        };
        let v = v.trim().split_once(':').map_or(v.trim(), |x| x.1);
        let v = v.split(';').next()?.trim().trim_start_matches(['\\', '/']);
        Some((ps2, v.to_string()))
    })
}

/// «SLUS_216.78» → «SLUS-21678». Vacío si no tiene forma de serie.
pub fn serie_de(ruta: &str) -> String {
    let n = ruta.rsplit(['\\', '/']).next().unwrap_or("").to_ascii_uppercase();
    let s: String = n.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    let forma = s.len() == 9 && s[..4].chars().all(|c| c.is_ascii_alphabetic()) && s[4..].chars().all(|c| c.is_ascii_digit());
    if forma { format!("{}-{}", &s[..4], &s[4..]) } else { String::new() }
}

/// Una serie o un ID seguro para usar como nombre de archivo.
pub fn serie_valida(s: &str) -> bool {
    !s.is_empty() && s.len() <= 16 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
}

pub fn identificar<R: Read + Seek>(r: &mut R) -> Result<Disco, String> {
    let (mut iso, raiz) = Iso::abrir(r)?;
    let mut d = Disco::default();
    for (ruta, consola) in [("PS3_GAME/PARAM.SFO", "ps3"), ("PSP_GAME/PARAM.SFO", "psp")] {
        if let Some(e) = iso.ruta(raiz, ruta) {
            d.consola = consola;
            for (k, v) in sfo(&iso.leer(e, 1 << 20)?) {
                match k.as_str() {
                    "TITLE" => d.titulo = v,
                    "TITLE_ID" | "DISC_ID" => d.serie = v,
                    _ => {}
                }
            }
            if !serie_valida(&d.serie) {
                d.serie.clear();
            }
            return Ok(d);
        }
    }
    if let Some(e) = iso.ruta(raiz, "UMD_DATA.BIN") {
        let t = iso.leer(e, 4096)?;
        let id: String = String::from_utf8_lossy(&t).split('|').next().unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        d.consola = "psp";
        d.serie = if serie_valida(&id) { id } else { String::new() };
        return Ok(d);
    }
    if let Some(e) = iso.ruta(raiz, "SYSTEM.CNF") {
        let t = iso.leer(e, 64 << 10)?;
        if let Some((ps2, prog)) = arranque(&String::from_utf8_lossy(&t)) {
            d.consola = if ps2 { "ps2" } else { "ps1" };
            d.serie = serie_de(&prog);
            return Ok(d);
        }
    }
    if iso.ruta(raiz, "PSX.EXE").is_some() {
        d.consola = "ps1";
        return Ok(d);
    }
    Err("No reconocí de qué consola es".into())
}

/// CRC con el que PCSX2/ARMSX2 nombra los ajustes: XOR de todos los u32 del programa de arranque.
pub fn crc_ps2<R: Read + Seek>(r: &mut R) -> Result<u32, String> {
    let (mut iso, raiz) = Iso::abrir(r)?;
    let cnf = iso.ruta(raiz, "SYSTEM.CNF").ok_or("No es un disco de PS2")?;
    let t = iso.leer(cnf, 64 << 10)?;
    let (_, prog) = arranque(&String::from_utf8_lossy(&t)).filter(|x| x.0).ok_or("No es un disco de PS2")?;
    let e = iso.ruta(raiz, &prog).ok_or("Falta el programa de arranque")?;
    let elf = iso.leer(e, MAX_ARCHIVO)?;
    Ok(elf.chunks_exact(4).fold(0, |a, c| a ^ u32::from_le_bytes(c.try_into().unwrap())))
}

/// ¿Arranca este disco de PS2? Si no, por qué: el motor de REX se cierra de golpe con un disco así.
pub fn arranca_ps2<R: Read + Seek>(r: &mut R) -> Result<(), String> {
    const INCOMPLETO: &str = "A este juego le falta una parte: la descarga quedó incompleta o se dañó. Bájalo otra vez.";
    let tam = r.seek(SeekFrom::End(0)).map_err(mal)?;
    let (mut iso, raiz) = Iso::abrir(r).map_err(|_| INCOMPLETO)?;
    let cnf = iso.ruta(raiz, "SYSTEM.CNF").ok_or("Este archivo no es un disco de PS2 que arranque, o está dañado. Bájalo otra vez.")?;
    let t = iso.leer(cnf, 64 << 10).map_err(|_| INCOMPLETO)?;
    let (ps2, prog) = arranque(&String::from_utf8_lossy(&t)).ok_or("A este disco le falta decir qué programa abrir: está dañado. Bájalo otra vez.")?;
    if !ps2 { return Err("Este juego es de PlayStation 1, no de PS2. En su ficha toca «¿Otra consola?» y elige PS1.".into()) }
    let e = iso.ruta(raiz, &prog).ok_or("A este disco le falta su programa principal: está dañado. Bájalo otra vez.")?;
    if (e.lba as u64 * SECTOR as u64).saturating_add(e.largo as u64) > tam { return Err(INCOMPLETO.into()) }
    Ok(())
}

#[cfg(test)]
pub mod pruebas {
    use super::*;
    use std::io::{Cursor, Write};

    fn registro(n: &str, lba: u32, largo: u32, dir: bool) -> Vec<u8> {
        let mut r = vec![0u8; 33];
        r[2..6].copy_from_slice(&lba.to_le_bytes());
        r[10..14].copy_from_slice(&largo.to_le_bytes());
        r[25] = if dir { 2 } else { 0 };
        r[32] = n.len() as u8;
        r.extend_from_slice(n.as_bytes());
        if r.len() % 2 == 1 {
            r.push(0);
        }
        r[0] = r.len() as u8;
        r
    }

    /// Disco de mentira: archivos en la raíz o en una sola carpeta.
    pub fn disco(archivos: &[(&str, &[u8])]) -> Vec<u8> {
        let mut s = vec![[0u8; 2048]; 40];
        s[16][1..6].copy_from_slice(b"CD001");
        s[16][156..156 + 34].copy_from_slice(&registro("\0", 18, 2048, true)[..34]);
        let (mut raiz, mut dir, mut nombre_dir, mut libre) = (vec![], vec![], "", 20);
        for &(n, d) in archivos {
            let (c, n) = n.split_once('/').map_or(("", n), |(c, n)| (c, n));
            let reg = registro(&format!("{n};1"), libre, d.len() as u32, false);
            if c.is_empty() { raiz.extend(reg) } else { nombre_dir = c; dir.extend(reg) }
            for t in d.chunks(2048) {
                s[libre as usize][..t.len()].copy_from_slice(t);
                libre += 1;
            }
        }
        if !nombre_dir.is_empty() {
            raiz.extend(registro(nombre_dir, 19, 2048, true));
            s[19][..dir.len()].copy_from_slice(&dir);
        }
        s[18][..raiz.len()].copy_from_slice(&raiz);
        s.concat()
    }

    #[test]
    fn saca_icono_y_fondo() {
        let png = |t: &str| [PNG, t.as_bytes()].concat();
        let (i, p) = (png("icono"), png("fondo"));
        let mut d = Cursor::new(disco(&[("PSP_GAME/ICON0.PNG", &i), ("PSP_GAME/PIC1.PNG", &p)]));
        assert_eq!(arte(&mut d), (i.clone(), p.clone()));
        // Sin imágenes, con algo que no es un PNG o sin ser un disco: nada.
        assert_eq!(arte(&mut Cursor::new(disco(&[("PSP_GAME/ICON0.PNG", b"no")]))), (vec![], vec![]));
        assert_eq!(arte(&mut Cursor::new(vec![0u8; 100])), (vec![], vec![]));
        let mut b = b"\0PBP\0\0\x01\0".to_vec();
        let (a0, a1) = (40u32, 40 + i.len() as u32);
        for x in [40, a0, a1, a1, a1, a1 + p.len() as u32, 999, 999] { b.extend(x.to_le_bytes()) }
        b.extend(&i);
        b.extend(&p);
        assert_eq!(arte_pbp(&mut Cursor::new(b)), (i, p));
        assert_eq!(arte_pbp(&mut Cursor::new(b"\0PBP".to_vec())), (vec![], vec![]));
    }

    fn sfo_de(campos: &[(&str, &str)]) -> Vec<u8> {
        let (mut claves, mut datos, mut tabla) = (vec![], vec![], vec![]);
        for (k, v) in campos {
            tabla.extend((claves.len() as u16).to_le_bytes());
            tabla.extend([4, 2]);
            tabla.extend((v.len() as u32 + 1).to_le_bytes());
            tabla.extend((v.len() as u32 + 1).to_le_bytes());
            tabla.extend((datos.len() as u32).to_le_bytes());
            claves.extend(k.bytes().chain([0]));
            datos.extend(v.bytes().chain([0]));
        }
        let ini = 20 + tabla.len();
        let mut r = b"\0PSF\x01\x01\0\0".to_vec();
        r.extend((ini as u32).to_le_bytes());
        r.extend(((ini + claves.len()) as u32).to_le_bytes());
        r.extend((campos.len() as u32).to_le_bytes());
        [r, tabla, claves, datos].concat()
    }

    fn ver(d: Vec<u8>) -> Disco {
        identificar(&mut Cursor::new(d)).unwrap()
    }

    #[test]
    fn serie_de_un_pbp() {
        let sfo = |cat: &str, id: &str| {
            let (claves, datos) = (b"CATEGORY\0DISC_ID\0", format!("{cat:\0<8}{id:\0<16}"));
            let mut v = b"\0PSF\x01\x01\0\0".to_vec();
            for n in [52u32, 72, 2] { v.extend(n.to_le_bytes()) }
            for (k, largo, d) in [(0u16, 3u32, 0u32), (9, (id.len() + 1) as u32, 8)] {
                v.extend(k.to_le_bytes());
                v.extend(0x0204u16.to_le_bytes());
                for n in [largo, largo, d] { v.extend(n.to_le_bytes()) }
            }
            v.extend(claves);
            v.resize(72, 0);
            v.extend(datos.into_bytes());
            let mut p = b"\0PBP\0\0\x01\0".to_vec();
            for n in [40u32, 40 + v.len() as u32, 0, 0, 0, 0, 0, 0] { p.extend(n.to_le_bytes()) }
            p.extend(v);
            std::io::Cursor::new(p)
        };
        let d = pbp(&mut sfo("ME", "SLUS00594")).unwrap();
        assert_eq!((d.consola, d.serie.as_str()), ("ps1", "SLUS-00594"));
        let d = pbp(&mut sfo("MG", "UCJS10041")).unwrap();
        assert_eq!((d.consola, d.serie.as_str()), ("psp", ""));
    }

    #[test]
    fn reconoce_cada_consola() {
        let elf = [1u8, 0, 0, 0, 2, 0, 0, 0, 9];
        let ps2 = disco(&[("SYSTEM.CNF", b"BOOT2 = cdrom0:\\SLUS_216.78;1\r\nVER = 1.00\r\n"), ("SLUS_216.78", &elf)]);
        assert_eq!(ver(ps2.clone()), Disco { consola: "ps2", serie: "SLUS-21678".into(), titulo: String::new() });
        assert_eq!(crc_ps2(&mut Cursor::new(ps2.clone())).unwrap(), 3);
        let ps1 = disco(&[("SYSTEM.CNF", b"BOOT=cdrom:\\SCUS_944.26;1")]);
        let arranca = |b: &[u8]| arranca_ps2(&mut Cursor::new(b)).map_err(|e| e[..22].to_string());
        assert_eq!(arranca(&ps2), Ok(()));
        for (b, dice) in [(&ps1[..], "Este juego es de PlayS"), (&ps2[..34 << 10], "Este archivo no es un "), (&[0; 90_000][..], "A este juego le falta "), (&disco(&[("OTRO", b"x")])[..], "Este archivo no es un ")] {
            assert_eq!(arranca(b), Err(dice.to_string()));
        }
        assert_eq!(ver(ps1).serie, "SCUS-94426");
        let s = sfo_de(&[("DISC_ID", "ULUS10537"), ("TITLE", "FIFA 14")]);
        let psp = disco(&[("PSP_GAME/PARAM.SFO", &s)]);
        assert_eq!(ver(psp), Disco { consola: "psp", serie: "ULUS10537".into(), titulo: "FIFA 14".into() });
        let s = sfo_de(&[("TITLE", "FIFA 19"), ("TITLE_ID", "BLES02250")]);
        assert_eq!(ver(disco(&[("PS3_GAME/PARAM.SFO", &s)])).consola, "ps3");
    }

    #[test]
    fn bin_de_cd_y_cso() {
        let iso = disco(&[("SYSTEM.CNF", b"BOOT = cdrom:\\SLES_012.34;1")]);
        let bin: Vec<u8> = iso.chunks(2048).flat_map(|s| [&[0u8; 24][..], s, &[0u8; 280]].concat()).collect();
        assert_eq!(ver(bin).serie, "SLES-01234");
        let n = iso.len() / 2048;
        let (mut indice, mut cuerpo) = (vec![], vec![]);
        let base = 24 + 4 * (n + 1);
        for s in iso.chunks(2048) {
            indice.extend(((base + cuerpo.len()) as u32).to_le_bytes());
            let mut z = flate2::write::DeflateEncoder::new(Vec::new(), Default::default());
            z.write_all(s).unwrap();
            cuerpo.extend(z.finish().unwrap());
        }
        indice.extend(((base + cuerpo.len()) as u32).to_le_bytes());
        let mut c = b"CISO\x18\0\0\0".to_vec();
        c.extend((iso.len() as u64).to_le_bytes());
        c.extend(2048u32.to_le_bytes());
        c.extend([1, 0, 0, 0]);
        let cso = [c, indice, cuerpo].concat();
        let mut r = Cso::abrir(Cursor::new(cso)).unwrap();
        assert_eq!(identificar(&mut r).unwrap().serie, "SLES-01234");
    }

    #[test]
    fn danado_es_error() {
        for d in [vec![], vec![7u8; 100_000], disco(&[])] {
            assert!(identificar(&mut Cursor::new(d)).is_err());
        }
        // Una carpeta que dice ser enorme o apunta fuera no cuelga.
        let mut d = disco(&[]);
        d[16 * 2048 + 158..16 * 2048 + 162].copy_from_slice(&u32::MAX.to_le_bytes());
        d[16 * 2048 + 166..16 * 2048 + 170].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(identificar(&mut Cursor::new(d)).is_err());
        assert!(sfo(b"\0PSF\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff").is_empty());
        assert!(Cso::abrir(Cursor::new(vec![0u8; 30])).is_err());
        assert_eq!(serie_de("cdrom0:\\MAIN.ELF"), "");
    }
}
