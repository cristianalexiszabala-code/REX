//! Trucos en vivo, iguales para todas las consolas: buscar un número en la memoria del juego, cambiarlo,
//! dejarlo fijo y guardarlo con nombre. Cada consola pone su `Puerta` (puertas.rs); PS1 usa `Ram`.
//! Firmado: CAZU
use crate::memoria::{self, Truco};
use crate::{partidas, programa};
use serde_json::{json, Value};
use std::path::PathBuf;

pub type R<T> = Result<T, String>;

/// Por dónde se entra a la memoria de la consola emulada.
pub trait Puerta: Send {
    /// (inicio, largo) de la memoria donde vive el juego.
    fn zonas(&mut self) -> R<Vec<(u32, u32)>>;
    fn leer(&mut self, d: u32, n: u32) -> R<Vec<u8>>;
    fn escribir(&mut self, cosas: &[(u32, Vec<u8>)]) -> R<()>;
    /// PS3 guarda los números al revés que las demás.
    fn grande(&self) -> bool { false }
    /// El juego que hay abierto ahora, con el mismo nombre que al entrar.
    fn quien(&mut self) -> R<String> { Err(String::new()) }
    /// Al volver a mirar varios sitios, se leen juntos si están a menos de esto.
    fn hueco(&self) -> u32 { 512 }
    /// Ajuste del emulador con el juego abierto: (sección, clave) y, si se cambia, el valor. Devuelve el que queda.
    /// Imágenes por segundo del juego: (distintas, a las que corre la consola). None = el emulador no lo dice.
    fn fps(&mut self) -> Option<(f64, f64)> { None }
    fn ajuste(&mut self, _seccion: &str, _clave: &str, _valor: Option<&str>) -> R<String> { Err("Este emulador no deja cambiar ajustes con el juego abierto".into()) }
}

/// Memoria que ya tenemos a mano (PS1 y pruebas).
pub struct Ram<'a>(pub &'a mut [u8]);
impl Puerta for Ram<'_> {
    fn zonas(&mut self) -> R<Vec<(u32, u32)>> { Ok(vec![(0, self.0.len() as u32)]) }
    fn leer(&mut self, d: u32, n: u32) -> R<Vec<u8>> { self.0.get(d as usize..d as usize + n as usize).map(Into::into).ok_or_else(|| AFUERA.into()) }
    fn escribir(&mut self, cosas: &[(u32, Vec<u8>)]) -> R<()> {
        for (d, b) in cosas { self.0.get_mut(*d as usize..*d as usize + b.len()).ok_or(AFUERA)?.copy_from_slice(b) }
        Ok(())
    }
}
/// Memoria de un núcleo que corre dentro de REX, con las direcciones de su consola.
pub struct RamDe<'a> { ram: &'a mut [u8], base: u32, desde: u32 }
impl<'a> RamDe<'a> {
    pub fn nueva(c: Consola, ram: &'a mut [u8]) -> Self {
        // PSP: los primeros 8 MB son del sistema de la consola, ahí no hay nada del juego. PS2: el primer MB.
        let (base, desde) = match c { Consola::Psp => (0x0800_0000, 0x0880_4000), Consola::Ps2 => (0, 0x0010_0000), _ => (0, 0) };
        // El núcleo de PS2 enseña 64 MB, pero la consola tiene 32: el resto sería buscar de más.
        let n = if c == Consola::Ps2 { ram.len().min(32 << 20) } else { ram.len() };
        RamDe { ram: &mut ram[..n], base, desde }
    }
    fn sitio(&mut self, d: u32, n: usize) -> R<&mut [u8]> {
        // PSP y PS2 ven la misma memoria en varias direcciones (con y sin caché).
        let i = (if self.base == 0 { d } else { d & 0x3FFF_FFFF }).checked_sub(self.base).ok_or(AFUERA)? as usize;
        self.ram.get_mut(i..i + n).ok_or_else(|| AFUERA.into())
    }
}
impl Puerta for RamDe<'_> {
    fn zonas(&mut self) -> R<Vec<(u32, u32)>> { Ok(vec![(self.desde, (self.base + self.ram.len() as u32).saturating_sub(self.desde))]) }
    fn leer(&mut self, d: u32, n: u32) -> R<Vec<u8>> { Ok(self.sitio(d, n as usize)?.to_vec()) }
    fn escribir(&mut self, cosas: &[(u32, Vec<u8>)]) -> R<()> { for (d, b) in cosas { self.sitio(*d, b.len())?.copy_from_slice(b) } Ok(()) }
}
const AFUERA: &str = "Ese sitio está fuera de la memoria";

/// Tipos de número: 1, 2 y 4 bytes, y 5 = con decimales (4 bytes). 0 = que REX pruebe todos.
pub const DECIMAL: u8 = 5;
fn largo(t: u8) -> usize { if t == DECIMAL { 4 } else { t as usize } }
fn crudo(b: &[u8], grande: bool) -> u32 {
    if grande { b.iter().fold(0, |a, x| a << 8 | *x as u32) } else { b.iter().rev().fold(0, |a, x| a << 8 | *x as u32) }
}
fn bytes(v: u32, t: u8, grande: bool) -> Vec<u8> {
    let n = largo(t);
    if grande { v.to_be_bytes()[4 - n..].to_vec() } else { v.to_le_bytes()[..n].to_vec() }
}
fn numero(v: u32, t: u8) -> f64 { if t == DECIMAL { f32::from_bits(v) as f64 } else { v as f64 } }
/// Del número que escribe la persona a los bytes del juego.
pub fn a_crudo(v: f64, t: u8) -> R<u32> {
    if t == DECIMAL { return Ok((v as f32).to_bits()) }
    let tope = (1u64 << (8 * largo(t))) as f64;
    if v >= tope || v < -tope / 2.0 { return Err(format!("Ese número no cabe: el máximo es {}", tope - 1.0)) }
    Ok((v as i64 as u32) & (tope as u64 - 1) as u32)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Pide { Igual(f64), Subio, Bajo, Cambio, Igualito }

fn igual(x: u32, t: u8, v: f64) -> bool {
    if t != DECIMAL { return x as f64 == v }
    // Los juegos muestran la vida sin los decimales: 99,6 se ve como 99 o como 100.
    let f = f32::from_bits(x) as f64;
    f.is_finite() && (f - v).abs() < 1.0 && (v != 0.0 || f == 0.0)
}
fn cumple(hoy: u32, antes: u32, t: u8, p: Pide) -> bool {
    match p {
        Pide::Igual(v) => igual(hoy, t, v),
        Pide::Subio => numero(hoy, t) > numero(antes, t),
        Pide::Bajo => numero(hoy, t) < numero(antes, t),
        Pide::Cambio => hoy != antes,
        Pide::Igualito => hoy == antes,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sitio { pub d: u32, pub v: u32, pub t: u8 }

/// Zona leída entera, para cuando no se sabe el número. `vivos`: un bit por número que sigue en carrera.
struct Foto { inicio: u32, b: Vec<u8>, vivos: Vec<u64> }

#[derive(Default)]
pub struct Buscador { fotos: Vec<Foto>, tipo: u8, lista: Vec<Sitio>, cuantos: usize, empezada: bool }

const TROZO: u32 = 1 << 20;
const TOPE: usize = 3_000_000;
const MUCHOS: &str = "Ese número está en demasiados sitios. Vuelve al juego, haz que cambie y busca el nuevo";

pub(crate) fn trozos(z: &[(u32, u32)], junta: u32) -> impl Iterator<Item = (u32, u32)> + '_ {
    z.iter().flat_map(move |&(i, n)| (0..n.div_ceil(TROZO)).map(move |k| (i + k * TROZO, (n - k * TROZO).min(TROZO + junta))))
}

impl Buscador {
    pub fn reiniciar(&mut self) { *self = Default::default() }
    pub fn cuantos(&self) -> usize { self.cuantos }
    pub fn empezada(&self) -> bool { self.empezada }

    /// La primera vez mira toda la memoria; después, solo lo que sigue en carrera. `tipo` 0 = automático.
    pub fn buscar(&mut self, p: &mut dyn Puerta, tipo: u8, pide: Pide) -> R<usize> {
        let r = if !self.empezada { self.primera(p, tipo, pide) } else if self.fotos.is_empty() { self.otra(p, pide) } else { self.otra_foto(p, pide) };
        match r {
            Ok(n) => { self.cuantos = n; self.empezada = true; Ok(n) }
            Err(e) => { if !self.empezada || e == MUCHOS { self.reiniciar() } Err(e) }
        }
    }

    fn primera(&mut self, p: &mut dyn Puerta, tipo: u8, pide: Pide) -> R<usize> {
        self.reiniciar();
        let (zonas, g) = (p.zonas()?, p.grande());
        if zonas.is_empty() { return Err("El juego todavía no arranca".into()) }
        self.tipo = tipo;
        let Pide::Igual(v) = pide else {
            if tipo == 0 { self.tipo = 4 }
            let paso = largo(self.tipo);
            let mut n = 0;
            for (inicio, l) in zonas {
                let mut b = Vec::with_capacity(l as usize);
                for (d, m) in trozos(&[(inicio, l)], 0) { b.extend(p.leer(d, m)?) }
                let k = b.len() / paso;
                n += k;
                self.fotos.push(Foto { inicio, b, vivos: vec![!0; k.div_ceil(64)] });
            }
            return Ok(n);
        };
        for (d0, m) in trozos(&zonas, 0) {
            let b = p.leer(d0, m)?;
            mirar(&b, d0, g, tipo, v, &mut self.lista);
            if self.lista.len() > TOPE { return Err(MUCHOS.into()) }
        }
        Ok(self.lista.len())
    }

    fn otra(&mut self, p: &mut dyn Puerta, pide: Pide) -> R<usize> {
        let (g, hueco) = (p.grande(), p.hueco());
        let mut nueva = vec![];
        let mut i = 0;
        while i < self.lista.len() {
            let ini = self.lista[i].d;
            let (mut j, mut fin) = (i, ini);
            while let Some(s) = self.lista.get(j) {
                if s.d > fin.saturating_add(hueco) || s.d - ini > TROZO { break }
                fin = s.d + largo(s.t) as u32;
                j += 1;
            }
            let b = p.leer(ini, fin - ini)?;
            for s in &self.lista[i..j] {
                let o = (s.d - ini) as usize;
                let Some(x) = b.get(o..o + largo(s.t)) else { continue };
                let hoy = crudo(x, g);
                if cumple(hoy, s.v, s.t, pide) { nueva.push(Sitio { v: hoy, ..*s }) }
            }
            i = j;
        }
        self.lista = nueva;
        Ok(self.lista.len())
    }

    fn otra_foto(&mut self, p: &mut dyn Puerta, pide: Pide) -> R<usize> {
        let (g, t) = (p.grande(), self.tipo);
        let paso = largo(t);
        let mut n = 0;
        for f in &mut self.fotos {
            for (d, m) in trozos(&[(f.inicio, f.b.len() as u32)], 0) {
                let o = (d - f.inicio) as usize;
                let hoy = p.leer(d, m)?;
                for (k, x) in hoy.chunks_exact(paso).enumerate() {
                    let i = o / paso + k;
                    if f.vivos[i / 64] >> (i % 64) & 1 == 0 { continue }
                    if cumple(crudo(x, g), crudo(&f.b[i * paso..(i + 1) * paso], g), t, pide) { n += 1 } else { f.vivos[i / 64] &= !(1 << (i % 64)) }
                }
                f.b[o..o + hoy.len()].copy_from_slice(&hoy);
            }
        }
        if n <= TOPE / 4 {
            for f in std::mem::take(&mut self.fotos) {
                for (i, x) in f.b.chunks_exact(paso).enumerate().filter(|(i, _)| f.vivos[i / 64] >> (i % 64) & 1 == 1) {
                    let v = crudo(x, g);
                    self.lista.push(Sitio { d: f.inicio + (i * paso) as u32, v, t: if t == 4 && parece_decimal(v) { DECIMAL } else { t } });
                }
            }
        }
        Ok(n)
    }

    /// Los primeros resultados con su valor de ahora: (dirección, valor, tipo).
    pub fn ver(&self, p: &mut dyn Puerta, n: usize) -> R<Vec<(u32, f64, u8)>> {
        let g = p.grande();
        self.lista.iter().take(n).map(|s| Ok((s.d, redondo(numero(crudo(&p.leer(s.d, largo(s.t) as u32)?, g), s.t)), s.t))).collect()
    }
}

fn redondo(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
/// Un número entero así sería enorme; con decimales es de lo más normal (vida 1,0 = 0x3F800000).
fn parece_decimal(v: u32) -> bool {
    let f = f32::from_bits(v).abs();
    v & 0x7FFF_FFFF > 0x3000_0000 && (1e-3..1e7).contains(&f)
}

/// Dónde está `v` en un trozo. En automático se queda con el tipo más grande que encaje en cada sitio.
fn mirar(b: &[u8], d0: u32, g: bool, tipo: u8, v: f64, r: &mut Vec<Sitio>) {
    if tipo != 0 {
        let n = largo(tipo);
        r.extend(b.chunks_exact(n).enumerate().filter_map(|(i, x)| { let x = crudo(x, g); igual(x, tipo, v).then_some(Sitio { d: d0 + (i * n) as u32, v: x, t: tipo }) }));
        return;
    }
    if v < 0.0 || v > u32::MAX as f64 { return }
    let entero = v.fract() == 0.0;
    for (i, x) in b.chunks_exact(4).enumerate() {
        let d = d0 + 4 * i as u32;
        let todo = crudo(x, g);
        if entero && todo as f64 == v { r.push(Sitio { d, v: todo, t: 4 }); continue }
        if v != 0.0 && igual(todo, DECIMAL, v) { r.push(Sitio { d, v: todo, t: DECIMAL }); continue }
        if !entero || v > 65535.0 || v == 0.0 { continue }
        for m in [0usize, 2] {
            let y = crudo(&x[m..m + 2], g);
            if y as f64 == v { r.push(Sitio { d: d + m as u32, v: y, t: 2 }); continue }
            if v < 256.0 { for q in [m, m + 1] { if x[q] as f64 == v { r.push(Sitio { d: d + q as u32, v: x[q] as u32, t: 1 }) } } }
        }
    }
}

/// Un byte donde el número usa solo 7 bits: el otro guarda otra cosa (en PES, las posiciones del jugador) y se respeta.
pub const SIETE: u8 = 7;
pub fn con_siete(valor: f64, viejo: u8) -> R<u8> {
    if !(0.0..=127.0).contains(&valor) { return Err("Ese número es muy grande: el máximo es 127".into()) }
    Ok(valor as u8 | viejo & 0x80)
}

/// Una ficha (las estadísticas de un jugador): valores seguidos en el mismo orden en que se ven en pantalla.
/// Devuelve (dirección del primero, separación entre valores, tipo).
pub fn buscar_ficha(p: &mut dyn Puerta, valores: &[u32], max: usize) -> R<Vec<(u32, u32, u8)>> {
    let (mut r, mut casi) = (vec![], vec![]);
    if valores.len() < 3 { return Ok(r) }
    let (zonas, g) = (p.zonas()?, p.grande());
    let junta = 4 * valores.len() as u32;
    let posibles: Vec<(usize, Vec<u8>)> = [1u8, 2, 4].into_iter().filter(|t| valores.iter().all(|v| *t == 4 || *v < 1 << (8 * t)))
        .map(|t| (t as usize, valores.iter().flat_map(|v| bytes(*v, t, g)).collect())).collect();
    // Con menos de 4 números saldrían muchas fichas falsas.
    let siete: Option<Vec<u8>> = (valores.len() > 3 && valores.iter().all(|v| (1..128).contains(v))).then(|| valores.iter().map(|v| *v as u8).collect());
    for (d0, m) in trozos(&zonas, junta) {
        let b = p.leer(d0, m)?;
        if let Some(s) = siete.as_ref().filter(|_| casi.len() < max) {
            for (o, w) in b.windows(s.len()).take(TROZO as usize).enumerate() {
                if w[0] & 0x7F == s[0] && w != &s[..] && w.iter().zip(s).all(|(x, y)| x & 0x7F == *y) { casi.push((d0 + o as u32, 1, SIETE)) }
            }
        }
        for (t, busca) in &posibles {
            for o in (0..b.len().min(TROZO as usize)).step_by(*t) {
                if b[o..].starts_with(busca) {
                    r.push((d0 + o as u32, *t as u32, *t as u8));
                    if r.len() >= max { return Ok(r) }
                }
            }
        }
    }
    r.extend(casi);
    r.truncate(max);
    Ok(r)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Consola { Ps1, Psp, Ps2, Ps3 }
impl Consola {
    pub fn de(t: &str) -> R<Self> { Ok(match t { "ps1" => Self::Ps1, "psp" => Self::Psp, "ps2" => Self::Ps2, "ps3" => Self::Ps3, _ => return Err("Consola desconocida".into()) }) }
    pub fn id(self) -> &'static str { match self { Self::Ps1 => "ps1", Self::Psp => "psp", Self::Ps2 => "ps2", Self::Ps3 => "ps3" } }
}
pub const PSP_BASE: u32 = 0x0880_0000;

/// El valor fijo escrito como lo escribe cada consola: GameShark, CWCheat, PNACH/RAW y parche de RPCS3.
pub fn hacer_codigo(c: Consola, d: u32, t: u8, v: u32) -> String {
    let k = match largo(t) { 1 => 0, 2 => 1, _ => 2 };
    match c {
        Consola::Ps1 => memoria::hacer_codigo(d, largo(t), v),
        Consola::Psp => format!("_L 0x{k}{:07X} 0x{v:08X}", d.wrapping_sub(PSP_BASE) & 0x0FFF_FFFF),
        Consola::Ps2 => format!("{k}{:07X} {v:08X}", d & 0x0FFF_FFFF),
        Consola::Ps3 => format!("be{} 0x{d:08X} 0x{v:X}", 8 << k),
    }
}

/// Renglones que REX puede aplicar en vivo: (dirección, tipo, valor). Los que llevan condiciones, no.
pub fn leer_codigo(c: Consola, texto: &str) -> R<Vec<(u32, u8, u32)>> {
    let hex = |t: &str| u32::from_str_radix(t.trim().trim_start_matches("0x").trim_start_matches("0X"), 16).ok();
    let mut r = vec![];
    for l in texto.lines().map(|l| l.split("//").next().unwrap_or("").trim()) {
        let bajo = l.to_ascii_lowercase();
        if l.is_empty() || l.starts_with(['#', ';', '[']) || ["_s", "_g", "_c", "gametitle", "comment", "author", "description"].iter().any(|x| bajo.starts_with(x)) { continue }
        let mal = || format!("No entiendo este renglón: «{l}»");
        let (d, t, v) = match c {
            Consola::Ps3 => {
                let p: Vec<_> = bajo.split(|c: char| !c.is_ascii_alphanumeric()).filter(|x| !x.is_empty()).collect();
                let [tipo, d, v] = p[..] else { return Err(mal() + ". Debe ser como be32 0x30012345 0x3E7") };
                let t = match tipo { "byte" | "be8" => 1, "be16" => 2, "be32" => 4, _ => return Err(mal()) };
                (hex(d).ok_or_else(mal)?, t, hex(v).ok_or_else(mal)?)
            }
            _ => {
                let resto = bajo.strip_prefix("_l").unwrap_or(&bajo);
                let (a, v, tipo) = if let Some(x) = resto.strip_prefix("patch=") {
                    let p: Vec<_> = x.split(',').map(str::trim).collect();
                    let [_, "ee", a, t, v] = p[..] else { return Err(mal()) };
                    (hex(a), hex(v), match t { "byte" => 0u32, "short" => 1, "word" => 2, "extended" => 9, _ => return Err(mal()) })
                } else {
                    let p: Vec<_> = resto.split_whitespace().collect();
                    let [a, v] = p[..] else { return Err(mal() + if c == Consola::Psp { ". Debe ser como _L 0x20123456 0x000003E7" } else { ". Debe ser como 20123456 000003E7" }) };
                    (hex(a), hex(v), 9)
                };
                let (a, v) = (a.ok_or_else(mal)?, v.ok_or_else(mal)?);
                let k = if tipo == 9 { a >> 28 } else { tipo };
                // En PSP el tipo 0 escribe 1, 2 o 4 bytes según lo grande que sea el número (así lo hace PPSSPP).
                let k = if c == Consola::Psp && k == 0 { (v > 0xFF) as u32 + (v > 0xFFFF) as u32 } else { k };
                if k > 2 { return Err(format!("El renglón «{l}» lleva condiciones: ese código solo lo aplica el propio emulador")) }
                let a = a & 0x0FFF_FFFF;
                (if c == Consola::Psp { a.wrapping_add(PSP_BASE) } else { a }, [1, 2, 4][k as usize], v)
            }
        };
        r.push((d, t, if t == 4 { v } else { v & ((1 << (8 * t as u32)) - 1) }));
    }
    if r.is_empty() { Err("Escribe al menos un código".into()) } else { Ok(r) }
}

pub enum Codigo { Fijo(Vec<(u32, u8, u32)>), Programa(Vec<programa::Renglon>) }
/// Un código sencillo o, en PSP y PS2, uno con condiciones, punteros o repeticiones.
pub fn entender(c: Consola, texto: &str) -> R<Codigo> {
    match leer_codigo(c, texto) {
        Err(_) if matches!(c, Consola::Psp | Consola::Ps2) => programa::renglones(c, texto).map(Codigo::Programa),
        r => r.map(Codigo::Fijo),
    }
}

/// Aplica un código una vez.
pub fn aplicar(c: Consola, p: &mut dyn Puerta, x: &Codigo) -> R<()> {
    match x {
        Codigo::Fijo(l) => p.escribir(&l.iter().map(|(d, t, v)| (*d, bytes(*v, *t, p.grande()))).collect::<Vec<_>>()),
        Codigo::Programa(l) => programa::aplicar(c, p, l),
    }
}

/// Las órdenes del menú de trucos que son iguales en todas las consolas. None = no es de aquí.
pub fn orden(p: &mut dyn Puerta, b: &mut Buscador, antes: &mut Vec<(u32, Vec<u8>)>, c: Consola, que: &str, v: &Value) -> Option<R<Value>> {
    let n = |k: &str| v[k].as_u64().unwrap_or(0) as u32;
    let (mut t, mut valor) = (n("ancho") as u8, v["valor"].as_f64().unwrap_or(0.0));
    if t == SIETE && matches!(que, "poner" | "codigo") {
        match p.leer(n("d"), 1).and_then(|b| con_siete(valor, *b.first().ok_or("No pude leer ese sitio")?)) { Ok(x) => (t, valor) = (1, x as f64), Err(e) => return Some(Err(e)) }
    }
    if !matches!(t, 0 | 1 | 2 | 4 | DECIMAL) { return Some(Err("Tamaño desconocido".into())) }
    let mut f = || -> R<Value> { Ok(match que {
        "buscar" => {
            let pide = match v["pide"].as_str() { Some("subio") => Pide::Subio, Some("bajo") => Pide::Bajo, Some("cambio") => Pide::Cambio, Some("igualito") => Pide::Igualito, _ => Pide::Igual(valor) };
            json!({ "cuantos": b.buscar(p, if t == 0 && c == Consola::Ps1 && !matches!(pide, Pide::Igual(_)) { 2 } else { t }, pide)? })
        }
        "buscar_nuevo" => { b.reiniciar(); json!({}) }
        "resultados" => json!({ "empezada": b.empezada(), "cuantos": b.cuantos(), "lista": b.ver(p, 30)? }),
        "ficha" => {
            let vs: Vec<u32> = v["valores"].as_array().into_iter().flatten().filter_map(|x| x.as_u64().map(|x| x as u32)).collect();
            if vs.len() < 3 { return Err("Escribe al menos 3 números seguidos de la ficha".into()) }
            json!(buscar_ficha(p, &vs, 12)?)
        }
        "pes_buscar" => crate::pes::pes_buscar(p, v["nombre"].as_str().unwrap_or(""))?,
        "pes_marcador" if c == Consola::Psp => crate::pes::pes_marcador(p, v)?,
        "pes_cambiar" => crate::pes::pes_cambiar(p, v)?,
        "poner" => {
            if t == 0 { return Err("Tamaño desconocido".into()) }
            let (d, nuevo) = (n("d"), bytes(a_crudo(valor, t)?, t, p.grande()));
            let viejo = p.leer(d, nuevo.len() as u32)?;
            if !antes.iter().any(|(x, _)| *x == d) { antes.push((d, viejo)) }
            p.escribir(&[(d, nuevo)])?;
            json!({})
        }
        "codigo" => json!({ "codigo": hacer_codigo(c, n("d"), t.max(1), a_crudo(valor, t.max(1))?) }),
        _ => return Err(String::new()),
    }) };
    match f() { Err(e) if e.is_empty() => None, r => Some(r) }
}

/// Un juego abierto en otro emulador (PSP, PS2 o PS3).
pub struct Juego {
    puerta: Box<dyn Puerta>, pub consola: Consola, pub id: String, pub titulo: String,
    buscador: Buscador, antes: Vec<(u32, Vec<u8>)>, trucos: Vec<Truco>, activos: Vec<(u32, Vec<u8>)>, programas: Vec<Vec<programa::Renglon>>, datos: PathBuf,
}
impl Juego {
    pub fn nuevo(puerta: Box<dyn Puerta>, consola: Consola, id: String, titulo: String, datos: PathBuf) -> Self {
        let mut yo = Juego { puerta, consola, id, titulo, buscador: Default::default(), antes: vec![], trucos: vec![], activos: vec![], programas: vec![], datos };
        yo.trucos = std::fs::read(yo.ruta()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        yo.activar();
        yo
    }
    fn ruta(&self) -> PathBuf { self.datos.join(format!("{}_{}.json", self.consola.id(), partidas::limpio(&self.id))) }
    fn activar(&mut self) {
        let g = self.puerta.grande();
        (self.activos, self.programas) = (vec![], vec![]);
        for t in self.trucos.iter().filter(|t| t.activo) {
            match entender(self.consola, &t.codigo) {
                Ok(Codigo::Fijo(l)) => self.activos.extend(l.into_iter().map(|(d, t, v)| (d, bytes(v, t, g)))),
                Ok(Codigo::Programa(l)) => self.programas.push(l),
                Err(_) => {}
            }
        }
    }
    /// Se llama varias veces por segundo: es lo que hace «infinito» un valor.
    /// El emulador puede haber abierto otro juego sin avisar: los códigos de uno dañarían el otro.
    pub fn es_el_mismo(&mut self) -> R<bool> { Ok(self.puerta.quien()? == self.id) }
    pub fn repetir(&mut self) -> R<()> {
        if !self.activos.is_empty() { self.puerta.escribir(&self.activos)?; }
        let mut bien = self.programas.is_empty();
        let mut mal = Ok(());
        // Uno que apunte a un sitio que ya no existe no frena a los demás.
        for l in &self.programas { match programa::aplicar(self.consola, self.puerta.as_mut(), l) { Ok(()) => bien = true, e => mal = e } }
        if bien { Ok(()) } else { mal }
    }

    pub fn orden(&mut self, que: &str, v: &Value) -> R<Value> {
        if let Some(r) = orden(self.puerta.as_mut(), &mut self.buscador, &mut self.antes, self.consola, que, v) { return r }
        Ok(match que {
            "trucos" => json!(self.trucos),
            "trucos_poner" => {
                let t: Vec<Truco> = serde_json::from_value(v.clone()).map_err(|e| e.to_string())?;
                for x in &t { entender(self.consola, &x.codigo).map_err(|e| format!("{}: {e}", x.nombre))?; }
                partidas::escribir(&self.ruta(), &serde_json::to_vec_pretty(&t).map_err(|e| e.to_string())?)?;
                self.trucos = t;
                self.activar();
                json!({})
            }
            "antes" => json!({}),
            "hay_antes" => json!({ "si": !self.antes.is_empty() }),
            // Devuelve cada número a como estaba la primera vez que se tocó, y apaga los trucos.
            "volver_antes" => {
                let mut t = self.trucos.clone();
                t.iter_mut().for_each(|x| x.activo = false);
                self.orden("trucos_poner", &json!(t))?;
                self.puerta.escribir(&std::mem::take(&mut self.antes))?;
                json!({})
            }
            "fps" => match self.puerta.fps() { Some((a, b)) => json!({ "fps": a, "consola": b }), None => json!({}) },
            "ajuste" => json!({ "valor": self.puerta.ajuste(v["seccion"].as_str().unwrap_or(""), v["clave"].as_str().unwrap_or(""), v["valor"].as_str())? }),
            _ => return Err("Orden desconocida".into()),
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Como PS3: números al revés y memoria que no empieza en cero.
    struct Reves(Vec<u8>);
    impl Puerta for Reves {
        fn zonas(&mut self) -> R<Vec<(u32, u32)>> { Ok(vec![(0x1000, self.0.len() as u32)]) }
        fn leer(&mut self, d: u32, n: u32) -> R<Vec<u8>> { Ram(&mut self.0).leer(d - 0x1000, n) }
        fn escribir(&mut self, c: &[(u32, Vec<u8>)]) -> R<()> { Ram(&mut self.0).escribir(&c.iter().map(|(d, b)| (d - 0x1000, b.clone())).collect::<Vec<_>>()) }
        fn grande(&self) -> bool { true }
    }

    #[test]
    fn automatico_encuentra_cada_tamano() {
        let mut m = vec![0u8; 3 << 20];
        m[100..104].copy_from_slice(&500u32.to_le_bytes());
        m[202..204].copy_from_slice(&500u16.to_le_bytes());
        m[(2 << 20) + 8..(2 << 20) + 12].copy_from_slice(&499.6f32.to_le_bytes());
        let mut b = Buscador::default();
        assert_eq!(b.buscar(&mut Ram(&mut m), 0, Pide::Igual(500.0)), Ok(3));
        assert_eq!(b.lista.iter().map(|s| s.t).collect::<Vec<_>>(), [4, 2, 5]);
        m[(2 << 20) + 8..(2 << 20) + 12].copy_from_slice(&450f32.to_le_bytes());
        assert_eq!(b.buscar(&mut Ram(&mut m), 0, Pide::Bajo), Ok(1));
        assert_eq!(b.ver(&mut Ram(&mut m), 9).unwrap(), vec![((2 << 20) + 8, 450.0, DECIMAL)]);
        b.reiniciar();
        assert!(b.buscar(&mut Ram(&mut vec![1u8; 4 << 20]), 1, Pide::Igual(1.0)).is_err() && !b.empezada());
    }
    #[test]
    fn sin_ver_el_numero() {
        let mut m = vec![7u8; 6 << 20];
        let mut b = Buscador::default();
        assert_eq!(b.buscar(&mut Ram(&mut m), 0, Pide::Cambio), Ok((6 << 20) / 4));
        m[5_000_000..5_000_004].copy_from_slice(&1f32.to_le_bytes());
        assert_eq!(b.buscar(&mut Ram(&mut m), 0, Pide::Cambio), Ok(1));
        m[5_000_000..5_000_004].copy_from_slice(&0.5f32.to_le_bytes());
        assert_eq!(b.buscar(&mut Ram(&mut m), 0, Pide::Bajo), Ok(1));
        assert_eq!(b.ver(&mut Ram(&mut m), 9).unwrap(), vec![(5_000_000, 0.5, DECIMAL)]);
        assert_eq!(b.buscar(&mut Ram(&mut m), 0, Pide::Subio), Ok(0));
    }
    #[test]
    fn ps3_al_reves_y_fichas() {
        let mut p = Reves(vec![0; 2 << 20]);
        p.0[64..68].copy_from_slice(&500u32.to_be_bytes());
        let ficha = (1 << 20) - 3; // partida entre dos trozos
        p.0[ficha..ficha + 4].copy_from_slice(&[78, 82, 65, 90]);
        for (i, v) in [78u16, 82, 65, 90].iter().enumerate() { p.0[4000 + 2 * i..4002 + 2 * i].copy_from_slice(&v.to_be_bytes()) }
        let mut b = Buscador::default();
        assert_eq!(b.buscar(&mut p, 0, Pide::Igual(500.0)), Ok(1));
        assert_eq!(b.ver(&mut p, 1).unwrap(), vec![(0x1040, 500.0, 4)]);
        assert_eq!(buscar_ficha(&mut p, &[78, 82, 65, 90], 9).unwrap(), vec![(0x1000 + ficha as u32, 1, 1), (0x1000 + 4000, 2, 2)]);
        // PES: el bit alto de cada habilidad guarda una posición. Se encuentra y no se borra.
        p.0[9000..9004].copy_from_slice(&[71, 72 | 0x80, 73, 74 | 0x80]);
        assert_eq!(buscar_ficha(&mut p, &[71, 72, 73, 74], 9).unwrap(), vec![(0x1000 + 9000, 1, SIETE)]);
        orden(&mut p, &mut b, &mut vec![], Consola::Ps3, "poner", &json!({ "d": 0x1000 + 9001, "ancho": SIETE, "valor": 99 })).unwrap().unwrap();
        assert_eq!(p.0[9001], 99 | 0x80);
        let c = orden(&mut p, &mut b, &mut vec![], Consola::Psp, "codigo", &json!({ "d": 0x1000 + 9003, "ancho": SIETE, "valor": 99 }));
        assert!(c.unwrap().unwrap()["codigo"].as_str().unwrap().to_uppercase().ends_with("E3"));
        assert!(orden(&mut p, &mut b, &mut vec![], Consola::Ps3, "poner", &json!({ "d": 0x1000 + 9001, "ancho": SIETE, "valor": 200 })).unwrap().is_err());
        let mut antes = vec![];
        orden(&mut p, &mut b, &mut antes, Consola::Ps3, "poner", &json!({ "d": 0x1040, "ancho": 4, "valor": 999 })).unwrap().unwrap();
        assert_eq!((&p.0[64..68], antes), (&999u32.to_be_bytes()[..], vec![(0x1040, 500u32.to_be_bytes().to_vec())]));
    }
    #[test]
    fn codigos_de_cada_consola() {
        for (c, d) in [(Consola::Psp, 0x0891_2344), (Consola::Ps2, 0x0032_CF10), (Consola::Ps3, 0x3001_2344)] {
            for (t, v) in [(1u8, 0x63u32), (2, 9999), (4, 0x4479_C000)] {
                assert_eq!(leer_codigo(c, &hacer_codigo(c, d, t, v)), Ok(vec![(d, t, v)]), "{c:?} {t}");
            }
        }
        assert_eq!(leer_codigo(Consola::Ps2, "gametitle=X\n//hp\npatch=1,EE,2032CF10,extended,0000270F // vida\npatch=0,EE,0032CF14,short,00FF").unwrap(), vec![(0x32CF10, 4, 9999), (0x32CF14, 2, 255)]);
        assert_eq!(leer_codigo(Consola::Psp, "_C0 Vida\n_L 0x20123456 0x0000270F").unwrap(), vec![(0x0892_3456, 4, 9999)]);
        for (c, m) in [(Consola::Ps2, "E0010000 0032CF10"), (Consola::Psp, "hola"), (Consola::Ps3, "be64 0x1 0x2"), (Consola::Ps2, "")] { assert!(leer_codigo(c, m).is_err()) }
        assert!(a_crudo(300.0, 1).is_err() && a_crudo(-1.0, 2) == Ok(0xFFFF) && a_crudo(1.5, DECIMAL) == Ok(1.5f32.to_bits()));
    }
}
