//! Tarjetas de memoria de PS2 (.ps2): sacar una partida entera (su carpeta) y meterla en otra tarjeta.
//! Todo se arma en memoria y se vuelve a leer antes de devolverlo: si algo no cuadra (una partida ajena
//! cambió, dos cosas en el mismo sitio, no cabe) sale un error y nadie escribe nada. Firmado: CAZU
use crate::guardadas::{ecc_pagina, u16_en, u32_en, Tarjeta2, CLUSTER, DANADA, PAGINA_CON, R};

pub type Archivos = Vec<(String, Vec<u8>)>;

const FIN: u32 = 0xFFFF_FFFF;
const LIBRE: u32 = 0x7FFF_FFFF;
const EXISTE: u16 = 0x8000;
const CARPETA: u16 = 0x8427;
const ARCHIVO: u16 = 0x8497;
const ENTRADA: usize = 512;
const TOPE: usize = 8 << 20;

fn nombre(e: &[u8]) -> &[u8] { e[0x40..0x60].split(|c| *c == 0).next().unwrap_or(&[]) }
fn nombre_ok(n: &str) -> bool { !n.is_empty() && n.len() < 32 && n != "." && n != ".." && n.bytes().all(|c| (0x20..0x7F).contains(&c) && !b"/*?".contains(&c)) }

/// Las 512 bytes de cada entrada de una carpeta, con «.», «..» y los huecos de lo borrado.
fn entradas(t: &Tarjeta2, primero: u32, cuantas: Option<u32>) -> R<Vec<Vec<u8>>> {
    let n = match cuantas { Some(n) => n, None => u32_en(&t.juntar(&t.trozos(primero, ENTRADA)?), 4) };
    if !(2..=4096).contains(&n) { return Err(DANADA.into()) }
    Ok(t.juntar(&t.trozos(primero, n as usize * ENTRADA)?).chunks_exact(ENTRADA).map(<[u8]>::to_vec).collect())
}
fn es(e: &[u8], tipo: u16) -> bool { u16_en(e, 0) & (EXISTE | tipo) == EXISTE | tipo }

/// La hora de la tarjeta va en horario de Japón: [_, segundo, minuto, hora, día, mes, año, año].
fn segundos(b: &[u8]) -> u64 {
    let (y, m, d) = (u16_en(b, 6) as i64, b[5] as i64, b[4] as i64);
    if !(1970..2200).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) || b[3] > 23 || b[2] > 59 || b[1] > 60 { return 0 }
    let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
    let dias = 365 * y2 + y2 / 4 - y2 / 100 + y2 / 400 + (153 * m2 + 2) / 5 + d - 1 - 719_468;
    (dias * 86_400 + b[3] as i64 * 3600 + b[2] as i64 * 60 + b[1] as i64 - 9 * 3600).max(0) as u64
}
fn hora(s: u64) -> [u8; 8] {
    let s = s as i64 + 9 * 3600;
    let z = s / 86_400 + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = (yoe + era * 400 + i64::from(m <= 2)).min(2199) as u16;
    let r = s % 86_400;
    let [a, b] = y.to_le_bytes();
    [0, (r % 60) as u8, (r / 60 % 60) as u8, (r / 3600) as u8, (doy - (153 * mp + 2) / 5 + 1) as u8, m as u8, a, b]
}

/// Las carpetas de partida de la tarjeta: (nombre, segundos desde 1970; 0 = no se sabe).
pub fn carpetas(tarjeta: &[u8]) -> R<Vec<(String, u64)>> {
    let t = Tarjeta2::abrir(tarjeta)?;
    Ok(entradas(&t, t.raiz, None)?.iter().skip(2).filter(|e| es(e, 0x20))
        .filter_map(|e| Some((std::str::from_utf8(nombre(e)).ok().filter(|n| nombre_ok(n))?.to_string(), segundos(&e[0x18..0x20])))).collect())
}

fn de_entrada(t: &Tarjeta2, e: &[u8]) -> R<Archivos> {
    let (mut r, mut pesa) = (vec![], 0);
    for f in entradas(t, u32_en(e, 0x10), Some(u32_en(e, 4)))?.iter().skip(2).filter(|f| u16_en(f, 0) & EXISTE != 0) {
        let n = std::str::from_utf8(nombre(f)).ok().filter(|n| nombre_ok(n)).ok_or("Esa partida trae un nombre que REX no sabe pasar")?;
        if !es(f, 0x10) { return Err("Esa partida trae carpetas por dentro: REX no sabe pasarla".into()) }
        let largo = u32_en(f, 4) as usize;
        pesa += largo;
        if pesa > TOPE { return Err("Esa partida pesa demasiado".into()) }
        r.push((n.to_string(), if largo == 0 { vec![] } else { t.juntar(&t.trozos(u32_en(f, 0x10), largo)?) }));
    }
    r.sort();
    Ok(r)
}

/// Todos los archivos de una carpeta, con sus dibujos.
pub fn sacar(tarjeta: &[u8], carpeta: &str) -> R<Archivos> {
    let t = Tarjeta2::abrir(tarjeta)?;
    let e = entradas(&t, t.raiz, None)?.into_iter().skip(2).find(|e| es(e, 0x20) && nombre(e) == carpeta.as_bytes()).ok_or("Esa partida no está en la tarjeta")?;
    de_entrada(&t, &e)
}

/* ---------------- escribir ---------------- */

struct Mesa { a: Vec<u8>, pagina: usize, datos: u32, fin: u32 }

impl Mesa {
    fn ver(&self) -> R<Tarjeta2<'_>> { Tarjeta2::abrir(&self.a) }

    /// Un cluster entero (número absoluto), con su comprobación si la tarjeta la lleva.
    fn escribir(&mut self, n: u32, b: &[u8]) -> R<()> {
        let sitios = self.ver()?.sitios(n)?;
        for (p, d) in sitios.into_iter().zip(b.chunks_exact(512)) {
            if self.a[p..p + 512] == *d { continue }
            if self.pagina == PAGINA_CON {
                let resto = &self.a[p + 512..p + PAGINA_CON];
                // Página sin usar: todo FF o todo 0. En las demás, el ECC debe ser el que REX calcula.
                let virgen = resto.iter().all(|x| *x == 0xFF) || resto.iter().all(|x| *x == 0);
                if !virgen && ecc_pagina(&self.a[p..p + 512]) != resto[..12] {
                    return Err("Esta tarjeta guarda su comprobación de otra forma: REX no la escribe para no dañarla".into());
                }
                self.a[p + 512..p + 524].copy_from_slice(&ecc_pagina(d));
                self.a[p + 524..p + PAGINA_CON].fill(0);
            }
            self.a[p..p + 512].copy_from_slice(d);
        }
        Ok(())
    }

    /// El cluster de la FAT que lleva la casilla `n` y su posición dentro.
    fn casilla(&self, n: u32) -> R<(u32, usize)> {
        let por = CLUSTER / 4;
        let i = n as usize / por;
        if n >= self.fin || i / por >= 32 { return Err(DANADA.into()) }
        let t = self.ver()?;
        let tabla = t.cluster(u32_en(&self.a, 0x50 + i / por * 4))?;
        Ok((u32_en(&tabla, i % por * 4), n as usize % por * 4))
    }
    fn fat(&self, n: u32) -> R<u32> { let (c, p) = self.casilla(n)?; Ok(u32_en(&self.ver()?.cluster(c)?, p)) }
    fn poner_fat(&mut self, n: u32, v: u32) -> R<()> {
        let (c, p) = self.casilla(n)?;
        let mut b = self.ver()?.cluster(c)?;
        b[p..p + 4].copy_from_slice(&v.to_le_bytes());
        self.escribir(c, &b)
    }

    /// Toda la cadena desde `primero`, hasta su fin (números relativos a los datos).
    fn cadena(&self, primero: u32) -> R<Vec<u32>> {
        let (mut r, mut n) = (vec![], primero);
        loop {
            if r.len() > self.fin as usize { return Err(DANADA.into()) }
            r.push(n);
            match self.fat(n)? { FIN => return Ok(r), x if x & 0x8000_0000 != 0 => n = x & LIBRE, _ => return Err(DANADA.into()) }
        }
    }
    fn soltar(&mut self, primero: u32) -> R<()> {
        for n in self.cadena(primero)? { self.poner_fat(n, LIBRE)? }
        Ok(())
    }

    fn libres(&self, cuantos: usize) -> R<Vec<u32>> {
        let (por, t) = (CLUSTER / 4, self.ver()?);
        let (mut r, mut de, mut b) = (vec![], FIN, vec![]);
        for n in 0..self.fin {
            if r.len() == cuantos { break }
            if n as usize % por == 0 || de == FIN { de = self.casilla(n)?.0; b = t.cluster(de)? }
            if u32_en(&b, n as usize % por * 4) & 0x8000_0000 == 0 { r.push(n) }
        }
        if r.len() < cuantos { return Err("No hay espacio en la tarjeta de memoria de PS2. Borra una partida que no uses y prueba otra vez.".into()) }
        Ok(r)
    }

    /// Guarda `b` en clusters libres, encadenados. Devuelve el primero (FIN si está vacío).
    fn guardar(&mut self, b: &[u8]) -> R<u32> {
        if b.is_empty() { return Ok(FIN) }
        let v = self.libres(b.len().div_ceil(CLUSTER))?;
        for (i, (&n, d)) in v.iter().zip(b.chunks(CLUSTER)).enumerate() {
            let mut c = d.to_vec();
            c.resize(CLUSTER, 0);
            self.escribir(self.datos.checked_add(n).ok_or(DANADA)?, &c)?;
            self.poner_fat(n, v.get(i + 1).map_or(FIN, |s| s | 0x8000_0000))?;
        }
        Ok(v[0])
    }

    /// Cambia la entrada `i` de la carpeta raíz (su cadena ya tiene que alcanzar).
    fn poner_entrada(&mut self, raiz: u32, i: usize, e: &[u8]) -> R<()> {
        let n = *self.cadena(raiz)?.get(i / 2).ok_or(DANADA)? + self.datos;
        let mut c = self.ver()?.cluster(n)?;
        c[i % 2 * ENTRADA..][..ENTRADA].copy_from_slice(e);
        self.escribir(n, &c)
    }
}

fn entrada(modo: u16, largo: u32, primero: u32, en_padre: u32, cuando: &[u8; 8], n: &str) -> Vec<u8> {
    let mut e = vec![0u8; ENTRADA];
    e[..2].copy_from_slice(&modo.to_le_bytes());
    e[4..8].copy_from_slice(&largo.to_le_bytes());
    e[8..16].copy_from_slice(cuando);
    e[0x10..0x14].copy_from_slice(&primero.to_le_bytes());
    e[0x14..0x18].copy_from_slice(&en_padre.to_le_bytes());
    e[0x18..0x20].copy_from_slice(cuando);
    e[0x40..0x40 + n.len()].copy_from_slice(n.as_bytes());
    e
}

/// La tarjeta con esa carpeta puesta (reemplaza la que hubiera). Error si no cabe o la tarjeta no se entiende.
pub fn meter(tarjeta: &[u8], carpeta: &str, archivos: &Archivos, cuando: u64) -> R<Vec<u8>> {
    let mut repetidos = std::collections::HashSet::new();
    if archivos.is_empty() || !nombre_ok(carpeta) || archivos.iter().any(|a| !nombre_ok(&a.0) || !repetidos.insert(a.0.as_str())) {
        return Err("Esa partida trae un nombre que la tarjeta de PS2 no acepta".into());
    }
    if archivos.iter().map(|a| a.1.len()).sum::<usize>() > TOPE { return Err("Esa partida pesa demasiado".into()) }
    let t = Tarjeta2::abrir(tarjeta)?;
    let fin = match u32_en(tarjeta, 0x38) { 0 => t.clusters.saturating_sub(t.datos), n => n.min(t.clusters.saturating_sub(t.datos)) };
    let raiz = t.raiz;
    let dentro = entradas(&t, raiz, None)?;
    let vieja = dentro.iter().skip(2).position(|e| u16_en(e, 0) & EXISTE != 0 && nombre(e) == carpeta.as_bytes()).map(|i| i + 2);
    let mut m = Mesa { a: tarjeta.to_vec(), pagina: t.pagina, datos: t.datos, fin };
    let antes = ocupados(&m)?;

    if let Some(i) = vieja {
        let e = &dentro[i];
        if !es(e, 0x20) { return Err(DANADA.into()) }
        de_entrada(&t, e)?; // con carpetas por dentro o ilegible: no se toca
        for f in entradas(&t, u32_en(e, 0x10), Some(u32_en(e, 4)))?.iter().skip(2).filter(|f| es(f, 0x10) && u32_en(f, 4) > 0) { m.soltar(u32_en(f, 0x10))? }
        m.soltar(u32_en(e, 0x10))?;
    }
    // En la raíz: su mismo sitio, el de una borrada o uno nuevo al final.
    let i = vieja.or_else(|| dentro.iter().skip(2).position(|e| u16_en(e, 0) & EXISTE == 0).map(|i| i + 2)).unwrap_or(dentro.len());
    let h = hora(cuando);
    let mut lista = vec![entrada(CARPETA, 0, raiz, i as u32, &h, "."), entrada(CARPETA, 0, 0, 0, &h, "..")];
    for (n, b) in archivos {
        let primero = m.guardar(b)?;
        lista.push(entrada(ARCHIVO, b.len() as u32, primero, 0, &h, n));
    }
    let suya = m.guardar(&lista.concat())?;
    let mut e = entrada(CARPETA, lista.len() as u32, suya, 0, &h, carpeta);
    if let Some(v) = vieja { e[..2].copy_from_slice(&dentro[v][..2]); e[8..16].copy_from_slice(&dentro[v][8..16]) }
    if i == dentro.len() {
        let cadena = m.cadena(raiz)?;
        if i / 2 >= cadena.len() {
            let n = m.guardar(&[0u8; CLUSTER])?;
            m.poner_fat(cadena[cadena.len() - 1], n | 0x8000_0000)?;
        }
        let mut punto = dentro[0].clone();
        punto[4..8].copy_from_slice(&(i as u32 + 1).to_le_bytes());
        m.poner_entrada(raiz, 0, &punto)?;
    }
    m.poner_entrada(raiz, i, &e)?;
    comprobar(&t, &m, carpeta, archivos, antes)?;
    Ok(m.a)
}

/// Los clusters en uso por carpetas y archivos. Error si dos cosas están en el mismo sitio o algo no se lee.
fn ocupados(m: &Mesa) -> R<usize> {
    let t = m.ver()?;
    let mut vistos = std::collections::HashSet::new();
    let mut sumar = |n: u32| -> R<()> { for c in m.cadena(n)? { if !vistos.insert(c) { return Err(DANADA.into()) } } Ok(()) };
    sumar(t.raiz)?;
    let mut faltan: Vec<(Vec<u8>, u8)> = entradas(&t, t.raiz, None)?.into_iter().skip(2).map(|e| (e, 0)).collect();
    while let Some((e, hondo)) = faltan.pop() {
        if hondo > 8 { return Err(DANADA.into()) }
        if es(&e, 0x20) {
            sumar(u32_en(&e, 0x10))?;
            faltan.extend(entradas(&t, u32_en(&e, 0x10), Some(u32_en(&e, 4)))?.into_iter().skip(2).map(|x| (x, hondo + 1)));
        } else if es(&e, 0x10) && u32_en(&e, 4) > 0 { sumar(u32_en(&e, 0x10))? }
    }
    Ok(vistos.len())
}

/// Se lee la tarjeta nueva de cero: la partida quedó igual y las demás no cambiaron ni un byte.
fn comprobar(antes: &Tarjeta2, m: &Mesa, carpeta: &str, archivos: &Archivos, usados: usize) -> R<()> {
    let mal = "No pude guardar la partida en la tarjeta sin riesgo: la dejé como estaba";
    let mut quiero = archivos.clone();
    quiero.sort();
    if ocupados(m)? == 0 || usados == 0 || sacar(&m.a, carpeta)? != quiero { return Err(mal.into()) }
    let t = m.ver()?;
    let otras = |t: &Tarjeta2| -> R<Vec<Vec<u8>>> { Ok(entradas(t, t.raiz, None)?.into_iter().skip(2).filter(|e| u16_en(e, 0) & EXISTE != 0 && nombre(e) != carpeta.as_bytes()).collect()) };
    let (a, b) = (otras(antes)?, otras(&t)?);
    // Con carpetas raras por dentro no se comparan archivos, pero su entrada sigue igual y nadie pisa su sitio (`ocupados`).
    if a != b || a.iter().any(|e| es(e, 0x20) && de_entrada(antes, e).ok() != de_entrada(&t, e).ok()) { return Err(mal.into()) }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn horas() {
        for s in [0u64, 951_782_400, 1_709_164_800, 1_766_700_000] { assert_eq!(segundos(&hora(s)), s) }
        assert_eq!(hora(1_709_164_800), [0, 0, 0, 9, 29, 2, 0xE8, 7]); // 2024-02-29 09:00 en Japón
        assert_eq!(segundos(&[0xFF; 8]), 0);
    }

    /// REX_PS2=<tarjeta> REX_PS2_SALE=<carpeta>: mete y saca partidas; mymc revisa el resultado (pruebas/playstation/tarjeta2.py).
    #[test]
    fn tarjeta_de_verdad() {
        let (Ok(p), Ok(sale)) = (std::env::var("REX_PS2"), std::env::var("REX_PS2_SALE")) else { return };
        let a = std::fs::read(p).unwrap();
        let hay = carpetas(&a).unwrap();
        let datos = |n: usize, s: u8| (0..n).map(|i| (i as u8).wrapping_mul(31).wrapping_add(s)).collect::<Vec<u8>>();
        let mut t = a.clone();
        // Muchas, para que la raíz crezca; tamaños raros y un archivo vacío.
        for k in 0..9u8 {
            let v: Archivos = vec![("a.bin".into(), datos(1 + k as usize * 1024, k)), ("b.bin".into(), datos(300_000, k)), ("vacio".into(), vec![])];
            t = meter(&t, &format!("BASLUS-0000{k}X"), &v, 1_766_700_000).unwrap();
        }
        // Una que ya estaba: más grande, más pequeña.
        let v: Archivos = vec![("BASLUS-00003X".into(), datos(500_001, 9)), ("icon.sys".into(), datos(964, 1))];
        t = meter(&t, "BASLUS-00003X", &v, 1_766_700_100).unwrap();
        let v: Archivos = vec![("poco".into(), datos(5, 7))];
        t = meter(&t, "BASLUS-00004X", &v, 1_766_700_100).unwrap();
        assert_eq!(carpetas(&t).unwrap().len(), hay.len() + 9);
        assert_eq!(sacar(&t, "BASLUS-00004X").unwrap(), v);
        assert!(carpetas(&t).unwrap().contains(&("BASLUS-00004X".into(), 1_766_700_100)));
        // Lo que ya había sigue igual.
        for (n, _) in &hay { assert_eq!(sacar(&a, n).unwrap(), sacar(&t, n).unwrap()) }
        std::fs::write(std::path::Path::new(&sale).join("nueva.ps2"), &t).unwrap();
        // No cabe: error, y nada a medias. (8 MB por partida es el tope.)
        let grande: Archivos = vec![("g".into(), vec![1; TOPE])];
        assert!(meter(&t, "GRANDE", &grande, 0).unwrap_err().contains("espacio"));
        assert!(meter(&t, "../x", &v, 0).is_err() && meter(&t, "X", &vec![], 0).is_err());
        // Dañada al azar: nunca se cae.
        for p in (0..t.len()).step_by(40_009) { let mut d = t.clone(); d[p] ^= 0xFF; let _ = meter(&d, "BASLUS-00003X", &v, 0); }
    }
}
