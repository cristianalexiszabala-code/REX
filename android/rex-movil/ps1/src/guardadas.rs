//! La partida guardada, sin abrir el juego: saca los datos de cada partida de una tarjeta de PS1 (.mcr),
//! de una de PS2 (.ps2, con o sin los bytes de repuesto) o de un archivo suelto (PSP y tarjetas tipo
//! carpeta), y vuelve a ponerlos en su sitio. El archivo puede venir dañado: todo índice se revisa y
//! toda cadena tiene tope. Firmado: CAZU
use crate::partidas;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub type R<T> = Result<T, String>;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Tipo { Ps1, Ps2, Archivo }

/// Los datos de UNA partida (o de un archivo de ella), ya limpios.
#[derive(Debug)]
pub struct Zona {
    pub nombre: String,
    pub titulo: String,
    pub bytes: Vec<u8>,
    /// Dónde está cada trozo dentro del archivo: (posición, largo).
    trozos: Vec<(usize, usize)>,
}

pub(crate) const DANADA: &str = "Esa tarjeta de memoria está dañada o no es de las que REX sabe leer";

pub fn leer(tipo: Tipo, archivo: &[u8]) -> R<Vec<Zona>> {
    match tipo {
        Tipo::Ps1 => ps1(archivo),
        Tipo::Ps2 => Tarjeta2::abrir(archivo)?.zonas(),
        Tipo::Archivo => Ok(vec![Zona { nombre: String::new(), titulo: String::new(), bytes: archivo.to_vec(), trozos: vec![(0, archivo.len())] }]),
    }
}

/// El archivo entero con los datos nuevos de la partida `cual` (mismo tamaño). En PS2 rehace el ECC.
pub fn poner(tipo: Tipo, archivo: &[u8], cual: &str, nuevos: &[u8]) -> R<Vec<u8>> {
    let z = leer(tipo, archivo)?.into_iter().find(|z| z.nombre == cual).ok_or("No encuentro esa partida")?;
    if z.bytes.len() != nuevos.len() { return Err("La partida cambió de tamaño: REX no la escribe".into()) }
    let mut r = archivo.to_vec();
    let repuesto = tipo == Tipo::Ps2 && Tarjeta2::abrir(archivo)?.pagina == PAGINA_CON;
    let mut o = 0;
    for (pos, n) in z.trozos {
        let viejo = &z.bytes[o..o + n];
        let nuevo = &nuevos[o..o + n];
        if viejo != nuevo {
            r[pos..pos + n].copy_from_slice(nuevo);
            if repuesto {
                let pagina = pos / PAGINA_CON * PAGINA_CON;
                let (datos, resto) = archivo[pagina..pagina + PAGINA_CON].split_at(512);
                // Si el ECC que trae no es el que REX calcula, no se entiende la tarjeta: no se toca.
                if ecc_pagina(datos) != resto[..12] {
                    return Err("Esta tarjeta guarda su comprobación de otra forma: REX no la escribe para no dañarla".into());
                }
                let e = ecc_pagina(&r[pagina..pagina + 512]);
                r[pagina + 512..pagina + 524].copy_from_slice(&e);
            }
        }
        o += n;
    }
    Ok(r)
}

/* ---------------- nombres ---------------- */

/// Shift-JIS a letras normales (las de ancho completo pasan a las de siempre).
pub fn texto_jis(b: &[u8]) -> String {
    let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())];
    encoding_rs::SHIFT_JIS.decode(b).0.chars().filter_map(|c| match c {
        '\u{ff01}'..='\u{ff5e}' => char::from_u32(c as u32 - 0xfee0),
        '\u{3000}' => Some(' '),
        c if c.is_control() || c == '\u{fffd}' => None,
        c => Some(c),
    }).collect::<String>().trim().to_string()
}

fn letras(b: &[u8]) -> String {
    let b = &b[..b.iter().position(|&c| c == 0).unwrap_or(b.len())];
    String::from_utf8_lossy(b).into_owned()
}

/// ¿`archivo` de una partida de PSP va cifrado? Lo dice su PARAM.SFO: PPSSPP deja en 0 el primer byte de
/// SAVEDATA_PARAMS cuando no cifra, y SAVEDATA_FILE_LIST nombra los archivos (32 bytes cada uno).
pub fn protegida(sfo: &[u8], archivo: &str) -> bool {
    let campo = |nombre: &str| -> Option<&[u8]> {
        let u32_en = |p: usize| sfo.get(p..p + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
        if !sfo.starts_with(b"\0PSF") { return None }
        let (claves, datos, n) = (u32_en(8)?, u32_en(12)?, u32_en(16)?);
        (0..n.min(128)).find_map(|i| {
            let e = 20 + i * 16;
            let k = claves.checked_add(sfo.get(e..e + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize)?)?;
            if sfo.get(k..)?.split(|c| *c == 0).next()? != nombre.as_bytes() { return None }
            let desde = datos.checked_add(u32_en(e + 12)?)?;
            sfo.get(desde..desde.checked_add(u32_en(e + 4)?)?)
        })
    };
    campo("SAVEDATA_PARAMS").is_some_and(|p| p.first().is_some_and(|&x| x != 0))
        && campo("SAVEDATA_FILE_LIST").is_some_and(|l| l.chunks_exact(32).any(|e| e[..13].split(|c| *c == 0).next().is_some_and(|x| x.eq_ignore_ascii_case(archivo.as_bytes()))))
}

/* ---------------- PS1 ---------------- */

fn ps1(a: &[u8]) -> R<Vec<Zona>> {
    if !partidas::tarjeta_buena(a) { return Err(DANADA.into()) }
    let mut r = vec![];
    for primero in 1..16usize {
        let cuadro = &a[primero * 128..(primero + 1) * 128];
        if cuadro[0] != 0x51 { continue }
        let (mut bloque, mut vistos, mut trozos) = (primero, 0u16, vec![]);
        loop {
            if vistos >> bloque & 1 == 1 { break }
            vistos |= 1 << bloque;
            trozos.push((bloque * 8192, 8192));
            // El siguiente va de 0 a 14 y nombra los bloques 1 a 15.
            let s = u16::from_le_bytes([a[bloque * 128 + 8], a[bloque * 128 + 9]]);
            if s > 14 { break }
            bloque = s as usize + 1;
        }
        let bytes: Vec<u8> = trozos.iter().flat_map(|&(p, n)| a[p..p + n].iter().copied()).collect();
        let nombre = letras(&cuadro[10..30]);
        let titulo = if bytes.starts_with(b"SC") { texto_jis(&bytes[4..68]) } else { String::new() };
        r.push(Zona { titulo: if titulo.is_empty() { nombre.clone() } else { titulo }, nombre, bytes, trozos });
    }
    Ok(r)
}

/* ---------------- PS2 ---------------- */

pub(crate) const PAGINA_CON: usize = 528;
pub(crate) const CLUSTER: usize = 1024;

/// ECC de 128 bytes, como lo calcula la tarjeta de PS2 (algoritmo de mymc, ps2mc_ecc.py, dominio público).
fn ecc(b: &[u8]) -> [u8; 3] {
    let paridad = |x: u8| (x.count_ones() & 1) as u8;
    let (mut columna, mut l0, mut l1) = (0x77u8, 0x7Fu8, 0x7Fu8);
    for (i, &x) in b.iter().enumerate() {
        for (k, m) in [0x55u8, 0x33, 0x0F, 0, 0xAA, 0xCC, 0xF0].iter().enumerate() {
            columna ^= paridad(x & m) << k;
        }
        if paridad(x) == 1 {
            l0 ^= !(i as u8);
            l1 ^= i as u8;
        }
    }
    [columna, l0 & 0x7F, l1]
}

pub(crate) fn ecc_pagina(datos: &[u8]) -> [u8; 12] {
    let mut r = [0u8; 12];
    for (i, t) in datos.chunks(128).take(4).enumerate() {
        r[i * 3..i * 3 + 3].copy_from_slice(&ecc(t));
    }
    r
}

pub(crate) struct Tarjeta2<'a> {
    pub a: &'a [u8],
    pub pagina: usize,
    pub clusters: u32,
    pub datos: u32,
    pub raiz: u32,
}

struct Entrada { modo: u16, largo: u32, cluster: u32, nombre: String }

pub(crate) fn u16_en(b: &[u8], p: usize) -> u16 { u16::from_le_bytes([b[p], b[p + 1]]) }
pub(crate) fn u32_en(b: &[u8], p: usize) -> u32 { u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]) }

impl<'a> Tarjeta2<'a> {
    pub fn abrir(a: &'a [u8]) -> R<Self> {
        if a.len() < 512 * 1024 || !a.starts_with(b"Sony PS2 Memory Card Format ") || u16_en(a, 0x28) != 512 || u16_en(a, 0x2A) != 2 {
            return Err(DANADA.into());
        }
        let clusters = u32_en(a, 0x30);
        if clusters == 0 || clusters > 1 << 20 { return Err(DANADA.into()) }
        let paginas = clusters as usize * 2;
        let pagina = if a.len() == paginas * PAGINA_CON { PAGINA_CON } else if a.len() == paginas * 512 { 512 } else { return Err(DANADA.into()) };
        Ok(Tarjeta2 { a, pagina, clusters, datos: u32_en(a, 0x34), raiz: u32_en(a, 0x3C) })
    }

    /// Posición en el archivo de las dos páginas de un cluster (número absoluto).
    pub fn sitios(&self, n: u32) -> R<[usize; 2]> {
        if n >= self.clusters { return Err(DANADA.into()) }
        let p = n as usize * 2 * self.pagina;
        Ok([p, p + self.pagina])
    }

    pub fn cluster(&self, n: u32) -> R<Vec<u8>> {
        Ok(self.sitios(n)?.iter().flat_map(|&p| self.a[p..p + 512].iter().copied()).collect())
    }

    /// Siguiente cluster de la cadena (números relativos a los datos); None = fin.
    fn siguiente(&self, n: u32) -> R<Option<u32>> {
        let por = CLUSTER / 4;
        let indirecto = n as usize / por;
        if indirecto / por >= 32 { return Err(DANADA.into()) }
        let tabla = self.cluster(u32_en(self.a, 0x50 + indirecto / por * 4))?;
        let fat = self.cluster(u32_en(&tabla, indirecto % por * 4))?;
        let e = u32_en(&fat, n as usize % por * 4);
        if e & 0x8000_0000 == 0 { return Err(DANADA.into()) }
        Ok(Some(e & 0x7FFF_FFFF).filter(|&s| s != 0x7FFF_FFFF))
    }

    /// Los clusters (absolutos) de algo de `largo` bytes que empieza en `primero`.
    pub fn cadena(&self, primero: u32, largo: usize) -> R<Vec<u32>> {
        let hacen = largo.div_ceil(CLUSTER);
        if hacen > self.clusters as usize { return Err(DANADA.into()) }
        let mut r = Vec::with_capacity(hacen);
        let mut n = Some(primero);
        for _ in 0..hacen {
            let c = n.ok_or(DANADA)?;
            r.push(self.datos.checked_add(c).filter(|&x| x < self.clusters).ok_or(DANADA)?);
            if r.len() < hacen { n = self.siguiente(c)? }
        }
        Ok(r)
    }

    pub fn trozos(&self, primero: u32, largo: usize) -> R<Vec<(usize, usize)>> {
        let mut r = vec![];
        let mut queda = largo;
        for c in self.cadena(primero, largo)? {
            for p in self.sitios(c)? {
                let n = queda.min(512);
                if n > 0 { r.push((p, n)); queda -= n }
            }
        }
        Ok(r)
    }

    pub fn juntar(&self, t: &[(usize, usize)]) -> Vec<u8> { t.iter().flat_map(|&(p, n)| self.a[p..p + n].iter().copied()).collect() }

    /// Entradas de una carpeta; `cuantas` = None para la raíz (lo dice su primera entrada, «.»).
    fn carpeta(&self, primero: u32, cuantas: Option<u32>) -> R<Vec<Entrada>> {
        let n = match cuantas { Some(n) => n, None => u32_en(&self.juntar(&self.trozos(primero, 512)?), 4) };
        if n > 4096 { return Err(DANADA.into()) }
        let b = self.juntar(&self.trozos(primero, n as usize * 512)?);
        Ok(b.chunks_exact(512).skip(2).map(|e| Entrada { modo: u16_en(e, 0), largo: u32_en(e, 4), cluster: u32_en(e, 0x10), nombre: letras(&e[0x40..0x60]) })
            .filter(|e| e.modo & 0x8000 != 0).collect())
    }

    fn zonas(&self) -> R<Vec<Zona>> {
        let mut r: Vec<Zona> = vec![];
        for d in self.carpeta(self.raiz, None)?.into_iter().filter(|d| d.modo & 0x20 != 0).take(200) {
            let Ok(dentro) = self.carpeta(d.cluster, Some(d.largo)) else { continue };
            // El título bonito viene en icon.sys.
            let titulo = dentro.iter().find(|e| e.nombre.eq_ignore_ascii_case("icon.sys"))
                .and_then(|e| self.trozos(e.cluster, (e.largo as usize).min(964)).ok())
                .map(|t| self.juntar(&t)).filter(|b| b.len() >= 0xC0 + 68).map(|b| texto_jis(&b[0xC0..0xC0 + 68]))
                .filter(|t| !t.is_empty()).unwrap_or_else(|| d.nombre.clone());
            for f in dentro.iter().filter(|f| f.modo & 0x10 != 0 && es_de_partida(&f.nombre) && f.largo > 0 && f.largo <= 8 << 20) {
                let Ok(trozos) = self.trozos(f.cluster, f.largo as usize) else { continue };
                r.push(Zona { nombre: format!("{}/{}", d.nombre, f.nombre), titulo: titulo.clone(), bytes: self.juntar(&trozos), trozos });
                if r.len() >= 200 { return Ok(r) }
            }
        }
        Ok(r)
    }
}

/// Fuera los dibujos, iconos, videos y sonidos que acompañan a una partida.
pub fn es_de_partida(n: &str) -> bool {
    let n = n.to_ascii_lowercase();
    !["icon.sys", "param.sfo"].contains(&n.as_str()) && !["ico", "icn", "png", "pmf", "at3"].iter().any(|e| n.rsplit('.').next() == Some(*e) && n.contains('.'))
}

/* ---------------- copias ---------------- */

/// Copias fechadas, de la más nueva a la más vieja: (nombre, segundos desde 1970).
pub fn copias(dir: &Path) -> Vec<(String, u64)> {
    let mut r: Vec<(String, u64)> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        let t: u128 = n.split('.').next()?.parse().ok()?;
        Some((n, (t / 1_000_000_000) as u64))
    }).collect();
    r.sort();
    r.reverse();
    r
}

/// La ruta de una copia de la lista (nunca una que venga inventada).
pub fn copia(dir: &Path, nombre: &str) -> R<PathBuf> {
    copias(dir).iter().any(|c| c.0 == nombre).then(|| dir.join(nombre)).ok_or_else(|| "Esa copia ya no está".into())
}

/// Guarda una copia y deja las 8 más nuevas.
pub fn copiar(dir: &Path, datos: &[u8], ext: &str) -> R<()> {
    let ahora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    partidas::escribir(&dir.join(format!("{ahora:020}.{ext}")), datos)?;
    for (n, _) in copias(dir).into_iter().skip(partidas::COPIAS) { let _ = std::fs::remove_file(dir.join(n)); }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn protegida_por_su_sfo() {
        let sfo = |marca: u8| {
            let claves = b"SAVEDATA_FILE_LIST\0SAVEDATA_PARAMS\0";
            let mut v = b"\0PSF\x01\x01\0\0".to_vec();
            for n in [52u32, 88, 2] { v.extend(n.to_le_bytes()) }
            for (k, largo, d) in [(0u16, 32u32, 0u32), (19, 4, 32)] {
                v.extend(k.to_le_bytes());
                v.extend(4u16.to_le_bytes());
                for n in [largo, largo, d] { v.extend(n.to_le_bytes()) }
            }
            v.extend(claves);
            v.resize(88, 0);
            v.extend(b"DATA.BIN\0\0\0\0\0");
            v.resize(120, 1);
            v.extend([marca, 0, 0, 0]);
            v
        };
        assert!(protegida(&sfo(0x41), "data.bin"));
        assert!(!protegida(&sfo(0), "DATA.BIN") && !protegida(&sfo(0x41), "OTRO.BIN") && !protegida(b"basura", "DATA.BIN"));
    }

    #[test]
    fn mcr_de_varias_partes() {
        let mut a = vec![0u8; 0x20000];
        a[..2].copy_from_slice(b"MC");
        // Bloques 2 → 5 (siguiente = 4).
        a[2 * 128] = 0x51;
        a[2 * 128 + 8..2 * 128 + 10].copy_from_slice(&4u16.to_le_bytes());
        a[2 * 128 + 10..2 * 128 + 22].copy_from_slice(b"BASLUS-00000");
        a[5 * 128] = 0x53;
        a[5 * 128 + 8..5 * 128 + 10].copy_from_slice(&0xFFFFu16.to_le_bytes());
        a[2 * 8192..2 * 8192 + 2].copy_from_slice(b"SC");
        // «ＦＩＦＡ　９９» en Shift-JIS de ancho completo.
        a[2 * 8192 + 4..2 * 8192 + 18].copy_from_slice(&[0x82, 0x65, 0x82, 0x68, 0x82, 0x65, 0x82, 0x60, 0x81, 0x40, 0x82, 0x58, 0x82, 0x58]);
        a[5 * 8192 + 100] = 7;
        let z = &leer(Tipo::Ps1, &a).unwrap()[0];
        assert_eq!((z.titulo.as_str(), z.nombre.as_str(), z.bytes.len(), z.bytes[8192 + 100]), ("FIFA 99", "BASLUS-00000", 16384, 7));
        let mut n = z.bytes.clone();
        n[8192 + 100] = 99;
        let r = poner(Tipo::Ps1, &a, "BASLUS-00000", &n).unwrap();
        assert_eq!(r[5 * 8192 + 100], 99);
        assert_eq!(r.iter().zip(&a).filter(|(x, y)| x != y).count(), 1);
        // Cadena en círculo o fuera de rango: termina igual.
        a[5 * 128 + 8..5 * 128 + 10].copy_from_slice(&1u16.to_le_bytes());
        assert_eq!(leer(Tipo::Ps1, &a).unwrap()[0].bytes.len(), 16384);
        assert!(leer(Tipo::Ps1, b"MC").is_err());
    }

    /// Tarjeta de 1 MB: cluster 8 = tabla indirecta, 9 = FAT, datos desde el 10.
    fn tarjeta(con_repuesto: bool) -> Vec<u8> {
        let mut c = vec![0u8; 1024 * CLUSTER];
        c[..28].copy_from_slice(b"Sony PS2 Memory Card Format ");
        for (p, v) in [(0x28, 512u16), (0x2A, 2)] { c[p..p + 2].copy_from_slice(&v.to_le_bytes()) }
        for (p, v) in [(0x30, 1024u32), (0x34, 10), (0x3C, 0), (0x50, 8), (8 * CLUSTER, 9)] { c[p..p + 4].copy_from_slice(&v.to_le_bytes()) }
        // Cadenas: raíz 0→1, carpeta 2→3, archivo 4→6 (salteado).
        for (n, s) in [(0u32, 1u32), (1, 0x7FFF_FFFF), (2, 3), (3, 0x7FFF_FFFF), (4, 6), (6, 0x7FFF_FFFF)] {
            c[9 * CLUSTER + n as usize * 4..][..4].copy_from_slice(&(s | 0x8000_0000).to_le_bytes());
        }
        let mut entrada = |cluster: usize, i: usize, modo: u16, largo: u32, primero: u32, nombre: &str| {
            let e = &mut c[(10 + cluster) * CLUSTER + i * 512..][..512];
            e[..2].copy_from_slice(&modo.to_le_bytes());
            e[4..8].copy_from_slice(&largo.to_le_bytes());
            e[0x10..0x14].copy_from_slice(&primero.to_le_bytes());
            e[0x40..0x40 + nombre.len()].copy_from_slice(nombre.as_bytes());
        };
        entrada(0, 0, 0x8427, 3, 0, ".");
        entrada(0, 1, 0x8427, 0, 0, "..");
        entrada(1, 0, 0x8427, 3, 2, "BASLUS-21328");
        entrada(2, 0, 0x8427, 0, 0, ".");
        entrada(2, 1, 0x8427, 0, 0, "..");
        entrada(3, 0, 0x8497, 1500, 4, "datos.bin");
        c[(10 + 4) * CLUSTER] = 1;
        c[(10 + 6) * CLUSTER + 475] = 2;
        if !con_repuesto { return c }
        c.chunks(512).flat_map(|p| [p, &ecc_pagina(p), &[0u8; 4]].concat()).collect()
    }

    #[test]
    fn ecc_de_mymc() {
        // A mano desde ps2mc_ecc.py: 128 ceros, y un solo bit en el primer byte.
        assert_eq!(ecc(&[0; 128]), [0x77, 0x7F, 0x7F]);
        let mut b = [0u8; 128];
        b[0] = 1;
        assert_eq!(ecc(&b), [0x70, 0x00, 0x7F]);
    }

    #[test]
    fn ps2_con_y_sin_repuesto() {
        for con in [false, true] {
            let a = tarjeta(con);
            assert_eq!(a.len(), if con { 2048 * 528 } else { 2048 * 512 });
            let z = &leer(Tipo::Ps2, &a).unwrap()[0];
            assert_eq!((z.nombre.as_str(), z.bytes.len(), z.bytes[0], z.bytes[1499]), ("BASLUS-21328/datos.bin", 1500, 1, 2));
            let mut n = z.bytes.clone();
            n[1499] = 9;
            let r = poner(Tipo::Ps2, &a, "BASLUS-21328/datos.bin", &n).unwrap();
            assert_eq!(leer(Tipo::Ps2, &r).unwrap()[0].bytes, n);
            if con {
                let p = (10 + 6) * 2 * 528;
                assert_eq!(r[p + 512..p + 524], ecc_pagina(&r[p..p + 512]));
                let mut mala = a.clone();
                mala[p + 512] ^= 1;
                assert!(poner(Tipo::Ps2, &mala, "BASLUS-21328/datos.bin", &n).is_err());
            }
        }
    }

    #[test]
    fn danada_no_se_cae() {
        let a = tarjeta(false);
        for (p, v) in [(0x34usize, u32::MAX), (0x3C, 900_000), (0x50, u32::MAX), (8 * CLUSTER, 5000), (10 * CLUSTER + 4, u32::MAX), (9 * CLUSTER, 0x8000_0000)] {
            let mut m = a.clone();
            m[p..p + 4].copy_from_slice(&v.to_le_bytes());
            let _ = leer(Tipo::Ps2, &m);
        }
        for p in (0..a.len()).step_by(997).take(400) {
            let mut m = a.clone();
            m[p] = 0xFF;
            let _ = leer(Tipo::Ps2, &m);
        }
        assert!(leer(Tipo::Ps2, &a[..4096]).is_err());
    }

    #[test]
    fn copias_y_vuelta_atras() {
        let d = std::env::temp_dir().join(format!("rex_guard_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for n in 0..11u8 { copiar(&d, &[n], "bak").unwrap() }
        let l = copias(&d);
        assert_eq!(l.len(), partidas::COPIAS);
        assert_eq!(std::fs::read(copia(&d, &l[0].0).unwrap()).unwrap(), [10]);
        assert!(copia(&d, "../x").is_err());
        let _ = std::fs::remove_dir_all(&d);
        assert!(es_de_partida("DATA.BIN") && !es_de_partida("ICON0.PNG") && !es_de_partida("view.ico"));
    }
}
