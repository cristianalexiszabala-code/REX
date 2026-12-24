//! Lector de Marshal de Ruby 4.8 (partidas y datos de RPG Maker XP, VX y VX Ace) que recuerda
//! dónde está cada dato, para cambiar un número reemplazando solo sus bytes.
//! Los enteros, sí/no y nulos no entran en la tabla de objetos de Ruby: cambiarlos, ponerlos o
//! quitarlos no mueve los enlaces («@n») del resto del archivo. Autor: CAZU.

use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

pub type Tramo = (usize, usize);

#[derive(Debug, Clone)]
pub enum Nodo {
    Nada,
    Si(bool),
    Ent(i64),
    Dec(f64),
    Txt(Vec<u8>),
    /// Dónde está la cuenta, y los elementos.
    Lista(Tramo, Vec<usize>),
    /// Dónde está la cuenta, los pares y dónde acaban (ahí se añaden más).
    Mapa(Tramo, Vec<(usize, usize)>, usize),
    Obj(String, Vec<(String, usize)>),
    Otro,
}

#[derive(Default)]
pub struct Arbol {
    pub nodos: Vec<Nodo>,
    /// De qué byte a qué byte va cada nodo.
    pub tramos: Vec<Tramo>,
    /// Un archivo puede traer varios datos seguidos (cada uno con su cabecera).
    pub raices: Vec<usize>,
}

impl Arbol {
    pub fn leer(b: &[u8]) -> Result<Self, String> {
        let mut a = Self::default();
        let mut i = 0;
        while i < b.len() {
            if b.get(i..i + 2) != Some(&[4, 8]) {
                return Err("Esta partida no tiene el formato de RPG Maker".into());
            }
            let mut l = Lector { b, i: i + 2, a: &mut a, simbolos: vec![], objetos: vec![], hondo: 0 };
            let r = l.valor()?;
            i = l.i;
            a.raices.push(r);
        }
        if a.raices.is_empty() { Err("La partida está vacía".into()) } else { Ok(a) }
    }
    /// Campo «@nombre» de un objeto.
    pub fn campo(&self, obj: usize, nombre: &str) -> Option<usize> {
        let Nodo::Obj(_, v) = &self.nodos[obj] else { return None };
        v.iter().find(|x| x.0 == nombre).map(|x| x.1)
    }
    pub fn objetos<'a>(&'a self, clase: &'a str) -> impl Iterator<Item = usize> + 'a {
        self.nodos.iter().enumerate().filter(move |(_, n)| matches!(n, Nodo::Obj(c, _) if c == clase)).map(|x| x.0)
    }
    pub fn entero(&self, n: usize) -> Option<i64> {
        if let Nodo::Ent(v) = self.nodos[n] { Some(v) } else { None }
    }
    pub fn lista(&self, n: usize) -> Option<&[usize]> {
        if let Nodo::Lista(_, v) = &self.nodos[n] { Some(v) } else { None }
    }
    /// ¿`n` está escrito dentro de `padre`, o es un enlace a algo de otro sitio?
    pub fn dentro(&self, n: usize, padre: usize) -> bool {
        let (a, b) = (self.tramos[n], self.tramos[padre]);
        a.0 >= b.0 && a.1 <= b.1
    }
}

struct Lector<'a> {
    b: &'a [u8],
    i: usize,
    a: &'a mut Arbol,
    simbolos: Vec<String>,
    objetos: Vec<usize>,
    hondo: u32,
}

impl Lector<'_> {
    fn byte(&mut self) -> Result<u8, String> {
        let c = *self.b.get(self.i).ok_or("La partida está cortada")?;
        self.i += 1;
        Ok(c)
    }
    fn largo(&mut self) -> Result<i64, String> {
        let c = self.byte()? as i8;
        Ok(match c {
            0 => 0,
            1..=4 | -4..=-1 => {
                let k = c.unsigned_abs() as usize;
                let d = self.trozo(k)?;
                d.iter().rev().fold(if c > 0 { 0 } else { -1i64 }, |a, x| a << 8 | *x as i64)
            }
            5.. => c as i64 - 5,
            _ => c as i64 + 5,
        })
    }
    fn cuantos(&mut self) -> Result<usize, String> {
        // Cada elemento ocupa al menos un byte: una cuenta mayor que lo que queda es basura.
        usize::try_from(self.largo()?).ok().filter(|n| *n <= self.b.len() - self.i).ok_or_else(|| "La partida tiene una cuenta imposible".into())
    }
    fn trozo(&mut self, n: usize) -> Result<&[u8], String> {
        let f = self.i.checked_add(n).ok_or("La partida está cortada")?;
        let d = self.b.get(self.i..f).ok_or("La partida está cortada")?;
        self.i = f;
        Ok(d)
    }
    fn bytes(&mut self) -> Result<Vec<u8>, String> {
        let n = self.cuantos()?;
        Ok(self.trozo(n)?.to_vec())
    }
    fn simbolo(&mut self) -> Result<String, String> {
        match self.byte()? {
            b':' => {
                let s = String::from_utf8_lossy(&self.bytes()?).into_owned();
                self.simbolos.push(s.clone());
                Ok(s)
            }
            b';' => {
                let n = self.largo()?;
                usize::try_from(n).ok().and_then(|n| self.simbolos.get(n)).cloned().ok_or_else(|| "La partida tiene un nombre perdido".into())
            }
            b'I' => {
                let s = self.simbolo()?;
                self.campos()?;
                Ok(s)
            }
            _ => Err("La partida tiene un nombre que no entiendo".into()),
        }
    }
    fn campos(&mut self) -> Result<Vec<(String, usize)>, String> {
        let n = self.cuantos()?;
        (0..n).map(|_| Ok((self.simbolo()?, self.valor()?))).collect()
    }
    fn nuevo(&mut self, ini: usize, n: Nodo) -> usize {
        self.a.nodos.push(n);
        self.a.tramos.push((ini, self.i));
        self.a.nodos.len() - 1
    }
    /// Nodo que cuenta para los enlaces «@n» de Ruby.
    fn objeto(&mut self, ini: usize, n: Nodo) -> usize {
        let k = self.nuevo(ini, n);
        self.objetos.push(k);
        k
    }
    fn cerrar(&mut self, k: usize, n: Nodo) -> usize {
        self.a.nodos[k] = n;
        self.a.tramos[k].1 = self.i;
        k
    }

    fn valor(&mut self) -> Result<usize, String> {
        self.hondo += 1;
        if self.hondo > 300 {
            return Err("La partida es demasiado enredada para leerla".into());
        }
        let r = self.valor_de();
        self.hondo -= 1;
        r
    }
    fn valor_de(&mut self) -> Result<usize, String> {
        let ini = self.i;
        Ok(match self.byte()? {
            b'0' => self.nuevo(ini, Nodo::Nada),
            b'T' => self.nuevo(ini, Nodo::Si(true)),
            b'F' => self.nuevo(ini, Nodo::Si(false)),
            b'i' => {
                let v = self.largo()?;
                self.nuevo(ini, Nodo::Ent(v))
            }
            b':' | b';' => {
                self.i = ini;
                self.simbolo()?;
                self.nuevo(ini, Nodo::Otro)
            }
            b'@' => {
                let n = self.largo()?;
                *usize::try_from(n).ok().and_then(|n| self.objetos.get(n)).ok_or("La partida tiene un enlace perdido")?
            }
            b'I' if self.b.get(self.i) == Some(&b'u') => {
                // Con datos propios, Ruby apunta el objeto después de leer sus campos.
                self.i += 1;
                self.simbolo()?;
                self.bytes()?;
                self.campos()?;
                self.objeto(ini, Nodo::Otro)
            }
            b'I' => {
                if matches!(self.b.get(self.i), Some(b':' | b';')) {
                    self.i = ini;
                    self.simbolo()?;
                    return Ok(self.nuevo(ini, Nodo::Otro));
                }
                let k = self.valor()?;
                self.campos()?;
                k
            }
            b'f' => {
                let d = self.bytes()?;
                let t = d.split(|c| *c == 0).next().unwrap_or(&[]);
                let v = match t {
                    b"inf" => f64::INFINITY,
                    b"-inf" => f64::NEG_INFINITY,
                    _ => std::str::from_utf8(t).ok().and_then(|t| t.parse().ok()).unwrap_or(f64::NAN),
                };
                self.objeto(ini, Nodo::Dec(v))
            }
            b'l' => {
                self.byte()?;
                let n = self.cuantos()?;
                self.trozo(n * 2)?;
                self.objeto(ini, Nodo::Otro)
            }
            b'"' => {
                let d = self.bytes()?;
                self.objeto(ini, Nodo::Txt(d))
            }
            b'/' => {
                self.bytes()?;
                self.byte()?;
                self.objeto(ini, Nodo::Otro)
            }
            b'c' | b'm' | b'M' => {
                self.bytes()?;
                self.objeto(ini, Nodo::Otro)
            }
            b'[' => {
                let k = self.objeto(ini, Nodo::Otro);
                let c = self.i;
                let n = self.cuantos()?;
                let c = (c, self.i);
                let v = (0..n).map(|_| self.valor()).collect::<Result<_, _>>()?;
                self.cerrar(k, Nodo::Lista(c, v))
            }
            t @ (b'{' | b'}') => {
                let k = self.objeto(ini, Nodo::Otro);
                let c = self.i;
                let n = self.cuantos()?;
                let c = (c, self.i);
                let v = (0..n).map(|_| Ok((self.valor()?, self.valor()?))).collect::<Result<_, String>>()?;
                let fin = self.i;
                if t == b'}' {
                    self.valor()?;
                }
                self.cerrar(k, Nodo::Mapa(c, v, fin))
            }
            b'o' | b'S' => {
                let clase = self.simbolo()?;
                let k = self.objeto(ini, Nodo::Otro);
                let v = self.campos()?;
                self.cerrar(k, Nodo::Obj(clase, v))
            }
            b'u' => {
                self.simbolo()?;
                self.bytes()?;
                self.objeto(ini, Nodo::Otro)
            }
            b'U' | b'd' => {
                self.simbolo()?;
                let k = self.objeto(ini, Nodo::Otro);
                self.valor()?;
                self.cerrar(k, Nodo::Otro)
            }
            b'e' | b'C' => {
                self.simbolo()?;
                self.valor()?
            }
            _ => return Err("La partida tiene un dato que REX no conoce: no la toco".into()),
        })
    }
}

/* ---------- escribir ---------- */

/// Número con el formato corto de Ruby (sin la «i» de delante).
pub fn largo(v: i64) -> Vec<u8> {
    match v {
        0 => vec![0],
        1..=122 => vec![v as u8 + 5],
        -123..=-1 => vec![(v - 5) as u8],
        _ => {
            let (mut x, mut d) = (v, vec![]);
            while d.len() < 4 {
                d.push(x as u8);
                x >>= 8;
                if x == 0 || x == -1 {
                    break;
                }
            }
            let mut r = vec![if v > 0 { d.len() as u8 } else { (d.len() as i8).wrapping_neg() as u8 }];
            r.extend(d);
            r
        }
    }
}

/// Ruby de 32 bits solo guarda como entero simple hasta 2^30.
pub const TOPE: f64 = ((1i64 << 30) - 1) as f64;

pub fn entero(v: f64) -> Vec<u8> {
    let mut r = vec![b'i'];
    r.extend(largo(v.clamp(-TOPE, TOPE).round() as i64));
    r
}

pub fn decimal(v: f64) -> Vec<u8> {
    let t = v.to_string();
    let mut r = vec![b'f'];
    r.extend(largo(t.len() as i64));
    r.extend(t.bytes());
    r
}

/// Aplica los cambios (tramo → bytes nuevos). Error si dos tocan el mismo sitio.
pub fn reemplazar(b: &[u8], mut cambios: Vec<(Tramo, Vec<u8>)>) -> Result<Vec<u8>, String> {
    cambios.sort_by_key(|c| c.0);
    let mut r = Vec::with_capacity(b.len() + 64);
    let mut i = 0;
    for ((ini, fin), nuevo) in cambios {
        r.extend(b.get(i..ini).ok_or("Dos cambios tocan el mismo dato")?);
        r.extend(nuevo);
        i = fin;
    }
    r.extend(b.get(i..).ok_or("La partida está cortada")?);
    Ok(r)
}

/* ---------- datos del juego (nombres) ---------- */

fn sin_mayusculas(dir: &Path, nombre: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(nombre)).map(|e| e.path())
}

/// Lee «Data/<nombre>.<ext>» de la carpeta o, si el juego va empaquetado, de Game.rgss*.
/// Solo para saber cómo se llaman las cosas: el paquete no se cambia.
pub fn datos(juego: &Path, nombre: &str, ext: &str) -> Option<Arbol> {
    let archivo = format!("{nombre}.{ext}");
    let suelto = sin_mayusculas(juego, "Data").and_then(|d| sin_mayusculas(&d, &archivo)).and_then(|p| std::fs::read(p).ok());
    let b = suelto.or_else(|| {
        let p = std::fs::read_dir(juego).ok()?.flatten().map(|e| e.path()).find(|p| {
            p.extension().is_some_and(|e| ["rgssad", "rgss2a", "rgss3a"].iter().any(|x| e.eq_ignore_ascii_case(x)))
        })?;
        del_paquete(&p, &format!("data/{archivo}").to_lowercase())
    })?;
    Arbol::leer(&b).ok()
}

fn del_paquete(p: &Path, busco: &str) -> Option<Vec<u8>> {
    const MAX: u32 = 64 << 20;
    let mut f = std::io::BufReader::new(std::fs::File::open(p).ok()?);
    let mut cab = [0u8; 8];
    f.read_exact(&mut cab).ok()?;
    if &cab[..7] != b"RGSSAD\0" {
        return None;
    }
    let u32_de = |f: &mut std::io::BufReader<std::fs::File>| {
        let mut b = [0u8; 4];
        f.read_exact(&mut b).ok()?;
        Some(u32::from_le_bytes(b))
    };
    let sigue = |k: u32| k.wrapping_mul(7).wrapping_add(3);
    let nombre = |b: &[u8]| String::from_utf8_lossy(b).replace('\\', "/").to_lowercase();
    let abrir = |f: &mut std::io::BufReader<std::fs::File>, tam: u32, mut k: u32| {
        let mut d = vec![0u8; tam as usize];
        f.read_exact(&mut d).ok()?;
        for c in d.chunks_mut(4) {
            c.iter_mut().zip(k.to_le_bytes()).for_each(|(x, y)| *x ^= y);
            k = sigue(k);
        }
        Some(d)
    };
    if cab[7] == 3 {
        let k = u32_de(&mut f)?.wrapping_mul(9).wrapping_add(3);
        loop {
            let (sitio, tam, clave, n) = (u32_de(&mut f)? ^ k, u32_de(&mut f)? ^ k, u32_de(&mut f)? ^ k, u32_de(&mut f)? ^ k);
            if sitio == 0 || n > 4096 {
                return None;
            }
            let mut b = vec![0u8; n as usize];
            f.read_exact(&mut b).ok()?;
            b.iter_mut().enumerate().for_each(|(i, x)| *x ^= (k >> (8 * (i % 4))) as u8);
            if nombre(&b) == busco {
                f.seek(SeekFrom::Start(sitio as u64)).ok()?;
                return if tam <= MAX { abrir(&mut f, tam, clave) } else { None };
            }
        }
    }
    let mut k = 0xDEADCAFEu32;
    loop {
        let n = u32_de(&mut f)? ^ k;
        k = sigue(k);
        if n > 4096 {
            return None;
        }
        let mut b = vec![0u8; n as usize];
        f.read_exact(&mut b).ok()?;
        for x in &mut b {
            *x ^= k as u8;
            k = sigue(k);
        }
        let tam = u32_de(&mut f)? ^ k;
        k = sigue(k);
        if nombre(&b) == busco {
            return if tam <= MAX { abrir(&mut f, tam, k) } else { None };
        }
        f.seek_relative(tam as i64).ok()?;
    }
}
