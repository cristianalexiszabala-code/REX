//! NBT, el formato de los mundos de Minecraft: Java (big endian) y Bedrock (little endian) — CAZU — GPL-3.0-or-later
//! Lo que REX no toca se vuelve a escribir byte por byte igual: los textos se guardan crudos
//! (Java usa UTF-8 «modificado») y los campos conservan su orden y su tipo.

const MAX_NIVEL: u16 = 512;

#[derive(Clone, Debug, PartialEq)]
pub enum Tag {
    Byte(i8),
    Short(i16),
    Int(i32),
    Long(i64),
    Float(f32),
    Double(f64),
    Bytes(Vec<u8>),
    Texto(Vec<u8>),
    /// Tipo de los elementos (se conserva aunque esté vacía) y elementos.
    Lista(u8, Vec<Tag>),
    Grupo(Grupo),
    Ints(Vec<i32>),
    Longs(Vec<i64>),
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Grupo(pub Vec<(Vec<u8>, Tag)>);

impl Tag {
    pub fn texto(s: &str) -> Tag { Tag::Texto(s.as_bytes().to_vec()) }
    pub fn si(v: bool) -> Tag { Tag::Byte(v as i8) }
    fn tipo(&self) -> u8 {
        match self {
            Tag::Byte(_) => 1, Tag::Short(_) => 2, Tag::Int(_) => 3, Tag::Long(_) => 4, Tag::Float(_) => 5, Tag::Double(_) => 6,
            Tag::Bytes(_) => 7, Tag::Texto(_) => 8, Tag::Lista(..) => 9, Tag::Grupo(_) => 10, Tag::Ints(_) => 11, Tag::Longs(_) => 12,
        }
    }
    pub fn numero(&self) -> Option<f64> {
        Some(match self { Tag::Byte(v) => *v as f64, Tag::Short(v) => *v as f64, Tag::Int(v) => *v as f64, Tag::Long(v) => *v as f64, Tag::Float(v) => *v as f64, Tag::Double(v) => *v, _ => return None })
    }
    pub fn cadena(&self) -> Option<String> {
        if let Tag::Texto(b) = self { Some(String::from_utf8_lossy(b).into_owned()) } else { None }
    }
    /// El mismo tipo de número que ya tenía el campo, con otro valor.
    pub fn con(&self, v: f64) -> Tag {
        match self {
            Tag::Byte(_) => Tag::Byte(v as i8), Tag::Short(_) => Tag::Short(v as i16), Tag::Long(_) => Tag::Long(v as i64),
            Tag::Float(_) => Tag::Float(v as f32), Tag::Double(_) => Tag::Double(v), _ => Tag::Int(v as i32),
        }
    }
}

impl Grupo {
    pub fn ver(&self, k: &str) -> Option<&Tag> { self.0.iter().find(|x| x.0 == k.as_bytes()).map(|x| &x.1) }
    pub fn ver_mut(&mut self, k: &str) -> Option<&mut Tag> { self.0.iter_mut().find(|x| x.0 == k.as_bytes()).map(|x| &mut x.1) }
    pub fn grupo(&self, k: &str) -> Option<&Grupo> { if let Some(Tag::Grupo(g)) = self.ver(k) { Some(g) } else { None } }
    pub fn grupo_mut(&mut self, k: &str) -> Option<&mut Grupo> { if let Some(Tag::Grupo(g)) = self.ver_mut(k) { Some(g) } else { None } }
    pub fn numero(&self, k: &str) -> Option<f64> { self.ver(k)?.numero() }
    pub fn cadena(&self, k: &str) -> Option<String> { self.ver(k)?.cadena() }
    pub fn poner(&mut self, k: &str, v: Tag) {
        match self.ver_mut(k) { Some(x) => *x = v, None => self.0.push((k.as_bytes().to_vec(), v)) }
    }
    /// Cambia el número respetando el tipo que ya tenía; si no existe, usa el tipo de `nuevo`.
    pub fn poner_numero(&mut self, k: &str, v: f64, nuevo: Tag) {
        let t = self.ver(k).filter(|t| t.numero().is_some()).unwrap_or(&nuevo).con(v);
        self.poner(k, t);
    }
    pub fn quitar(&mut self, k: &str) { self.0.retain(|x| x.0 != k.as_bytes()); }
}

struct Lector<'a> { b: &'a [u8], i: usize, le: bool }

macro_rules! num {
    ($n:ident, $t:ty, $c:expr) => {
        fn $n(&mut self) -> Result<$t, String> {
            let a: [u8; $c] = self.trozo($c)?.try_into().unwrap();
            Ok(if self.le { <$t>::from_le_bytes(a) } else { <$t>::from_be_bytes(a) })
        }
    };
}

impl<'a> Lector<'a> {
    num!(u16, u16, 2);
    num!(i16, i16, 2);
    num!(i32, i32, 4);
    num!(i64, i64, 8);
    num!(f32, f32, 4);
    num!(f64, f64, 8);
    fn trozo(&mut self, n: usize) -> Result<&'a [u8], String> {
        let f = self.i.checked_add(n).filter(|f| *f <= self.b.len()).ok_or("El archivo del mundo está cortado o dañado")?;
        let r = &self.b[self.i..f];
        self.i = f;
        Ok(r)
    }
    fn u8(&mut self) -> Result<u8, String> { Ok(self.trozo(1)?[0]) }
    fn texto(&mut self) -> Result<Vec<u8>, String> { let n = self.u16()? as usize; Ok(self.trozo(n)?.to_vec()) }
    /// Cantidad de elementos: nunca más de los que caben en lo que queda de archivo.
    fn cuantos(&mut self, tam: usize) -> Result<usize, String> {
        let n = usize::try_from(self.i32()?).unwrap_or(0);
        if n.saturating_mul(tam) > self.b.len() - self.i { return Err("El archivo del mundo está cortado o dañado".into()); }
        Ok(n)
    }
    fn tag(&mut self, t: u8, nivel: u16) -> Result<Tag, String> {
        if nivel > MAX_NIVEL { return Err("El archivo del mundo está dañado (demasiados niveles)".into()); }
        Ok(match t {
            1 => Tag::Byte(self.u8()? as i8),
            2 => Tag::Short(self.i16()?),
            3 => Tag::Int(self.i32()?),
            4 => Tag::Long(self.i64()?),
            5 => Tag::Float(self.f32()?),
            6 => Tag::Double(self.f64()?),
            7 => { let n = self.cuantos(1)?; Tag::Bytes(self.trozo(n)?.to_vec()) }
            8 => Tag::Texto(self.texto()?),
            9 => {
                let e = self.u8()?;
                let n = self.cuantos(usize::from(e != 0))?;
                if e == 0 && n > 0 { return Err("El archivo del mundo está dañado (lista sin tipo)".into()); }
                Tag::Lista(e, (0..n).map(|_| self.tag(e, nivel + 1)).collect::<Result<_, _>>()?)
            }
            10 => {
                let mut g = Grupo::default();
                loop {
                    let t = self.u8()?;
                    if t == 0 { break; }
                    let k = self.texto()?;
                    g.0.push((k, self.tag(t, nivel + 1)?));
                }
                Tag::Grupo(g)
            }
            11 => { let n = self.cuantos(4)?; Tag::Ints((0..n).map(|_| self.i32()).collect::<Result<_, _>>()?) }
            12 => { let n = self.cuantos(8)?; Tag::Longs((0..n).map(|_| self.i64()).collect::<Result<_, _>>()?) }
            _ => return Err("No reconozco este archivo de mundo".into()),
        })
    }
}

struct Escritor { v: Vec<u8>, le: bool }

macro_rules! pon {
    ($s:expr, $n:expr) => {{ let n = $n; if $s.le { $s.v.extend(n.to_le_bytes()) } else { $s.v.extend(n.to_be_bytes()) } }};
}

impl Escritor {
    fn texto(&mut self, b: &[u8]) { pon!(self, b.len() as u16); self.v.extend(b); }
    fn tag(&mut self, t: &Tag) {
        match t {
            Tag::Byte(x) => self.v.push(*x as u8),
            Tag::Short(x) => pon!(self, *x),
            Tag::Int(x) => pon!(self, *x),
            Tag::Long(x) => pon!(self, *x),
            Tag::Float(x) => pon!(self, *x),
            Tag::Double(x) => pon!(self, *x),
            Tag::Bytes(b) => { pon!(self, b.len() as i32); self.v.extend(b); }
            Tag::Texto(b) => self.texto(b),
            Tag::Lista(e, l) => { self.v.push(l.first().map_or(*e, Tag::tipo)); pon!(self, l.len() as i32); l.iter().for_each(|x| self.tag(x)); }
            Tag::Grupo(g) => { for (k, x) in &g.0 { self.v.push(x.tipo()); self.texto(k); self.tag(x); } self.v.push(0); }
            Tag::Ints(l) => { pon!(self, l.len() as i32); for x in l { pon!(self, *x); } }
            Tag::Longs(l) => { pon!(self, l.len() as i32); for x in l { pon!(self, *x); } }
        }
    }
}

/// Un archivo NBT: nombre de la raíz (casi siempre vacío) y su contenido.
#[derive(Clone, Debug, PartialEq)]
pub struct Archivo { pub nombre: Vec<u8>, pub raiz: Grupo }

pub fn leer(b: &[u8], le: bool) -> Result<Archivo, String> {
    let mut l = Lector { b, i: 0, le };
    if l.u8()? != 10 { return Err("No reconozco este archivo de mundo".into()); }
    let nombre = l.texto()?;
    match l.tag(10, 0)? { Tag::Grupo(raiz) => Ok(Archivo { nombre, raiz }), _ => unreachable!() }
}

pub fn escribir(a: &Archivo, le: bool) -> Vec<u8> {
    let mut e = Escritor { v: vec![10], le };
    e.texto(&a.nombre);
    for (k, x) in &a.raiz.0 { e.v.push(x.tipo()); e.texto(k); e.tag(x); }
    e.v.push(0);
    e.v
}

/// Java: comprimido con gzip (a veces sin comprimir).
pub fn leer_java(b: &[u8]) -> Result<Archivo, String> {
    use std::io::Read;
    if !b.starts_with(&[0x1f, 0x8b]) { return leer(b, false); }
    let mut v = Vec::new();
    flate2::read::MultiGzDecoder::new(b).take(256 << 20).read_to_end(&mut v).map_err(|_| "El archivo del mundo está cortado o dañado")?;
    leer(&v, false)
}

pub fn escribir_java(a: &Archivo) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut g = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    g.write_all(&escribir(a, false)).map_err(|e| e.to_string())?;
    g.finish().map_err(|e| e.to_string())
}

/// Bedrock (level.dat): versión y tamaño delante, sin comprimir. Devuelve también la versión.
pub fn leer_bedrock(b: &[u8]) -> Result<(u32, Archivo), String> {
    if b.len() < 8 { return Err("El archivo del mundo está cortado o dañado".into()); }
    let n = |i: usize| u32::from_le_bytes(b[i..i + 4].try_into().unwrap());
    let cuerpo = b.get(8..8usize.saturating_add(n(4) as usize)).ok_or("El archivo del mundo está cortado o dañado")?;
    Ok((n(0), leer(cuerpo, true)?))
}

pub fn escribir_bedrock(version: u32, a: &Archivo) -> Vec<u8> {
    let c = escribir(a, true);
    let mut v = version.to_le_bytes().to_vec();
    v.extend((c.len() as u32).to_le_bytes());
    v.extend(c);
    v
}
