//! Explorador de objetos de juegos Unity (IL2CPP y Mono) desde fuera del proceso.
//!
//! Autor: CAZU. Licencia: la de REX (GPL-3.0-or-later).
//!
//! En vez de buscar "el número 500" a ciegas, REX busca los CAMPOS del juego por su
//! nombre (money, experience, health…), como haría un modder con el código delante:
//!
//! 1. Los nombres de clases y campos de Unity viven como texto en memoria
//!    (IL2CPP: el archivo global-metadata.dat mapeado; Mono: la DLL Assembly-CSharp).
//! 2. Unity guarda cada campo en una ficha (`FieldInfo` en IL2CPP, `MonoClassField` en Mono)
//!    que apunta a ese texto, a su clase y dice en qué posición del objeto está el valor.
//! 3. Cada objeto del juego empieza con un puntero a su clase (IL2CPP) o a su tabla
//!    virtual, que apunta a la clase (Mono). Buscando ese puntero se encuentran todos
//!    los objetos vivos de esa clase.
//!
//! No inyecta nada ni llama funciones del juego: solo lee y escribe memoria
//! (ReadProcessMemory/WriteProcessMemory), igual que el buscador de valores.
//! Solo para juegos de un jugador sin conexión ni anti-trampas.

use super::scan::{Memory, ReadRegion};
use serde::Serialize;
use std::collections::{HashMap, HashSet};

const CHUNK: usize = 1 << 20;
/// Cabecera de global-metadata.dat (0xFAB11BAF en little endian).
const METADATA_MAGIC: [u8; 4] = [0xAF, 0x1B, 0xB1, 0xFA];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Motor {
    Il2cpp,
    Mono,
}

/// Tipo de un campo, según el código de tipo de ECMA-335 que usan IL2CPP y Mono.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum TipoCampo {
    Bool,
    I32,
    U32,
    I64,
    F32,
    F64,
    Texto,
    Otro(u8),
}

impl TipoCampo {
    fn de_codigo(c: u8) -> TipoCampo {
        match c {
            0x02 => TipoCampo::Bool,
            0x08 => TipoCampo::I32,
            0x09 => TipoCampo::U32,
            0x0A | 0x0B => TipoCampo::I64,
            0x0C => TipoCampo::F32,
            0x0D => TipoCampo::F64,
            0x0E => TipoCampo::Texto,
            x => TipoCampo::Otro(x),
        }
    }
    /// Se puede mostrar y editar como número.
    pub fn numerico(self) -> bool {
        matches!(self, TipoCampo::Bool | TipoCampo::I32 | TipoCampo::U32 | TipoCampo::I64 | TipoCampo::F32 | TipoCampo::F64)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Campo {
    pub motor: Motor,
    /// Dirección de la clase en memoria (Il2CppClass* o MonoClass*).
    pub clase: u64,
    pub clase_nombre: String,
    pub espacio: String,
    pub nombre: String,
    /// Posición del valor dentro del objeto (ya incluye la cabecera de 16 bytes).
    pub offset: u32,
    pub tipo: TipoCampo,
    pub estatico: bool,
}

fn leer_u64(m: &dyn Memory, a: u64) -> Option<u64> {
    let mut b = [0u8; 8];
    m.read(a, &mut b).then(|| u64::from_le_bytes(b))
}
fn leer_i32(m: &dyn Memory, a: u64) -> Option<i32> {
    let mut b = [0u8; 4];
    m.read(a, &mut b).then(|| i32::from_le_bytes(b))
}

/// Lee un texto C (ASCII) corto. None si no parece un nombre de código.
pub fn leer_nombre(m: &dyn Memory, a: u64) -> Option<String> {
    if a < 0x10000 {
        return None;
    }
    let mut b = [0u8; 96];
    // Puede que la zona termine antes de 96 bytes: probamos más corto.
    let n = [96usize, 48, 24].into_iter().find(|&n| m.read(a, &mut b[..n]))?;
    let fin = b[..n].iter().position(|&c| c == 0)?;
    if fin == 0 {
        return Some(String::new());
    }
    let s = &b[..fin];
    s.iter()
        .all(|&c| c.is_ascii_graphic() || c == b' ')
        .then(|| String::from_utf8_lossy(s).into_owned())
}

/// Lee un System.String (IL2CPP y Mono: cabecera 16 bytes, longitud i32, UTF-16).
pub fn leer_texto_net(m: &dyn Memory, obj: u64) -> Option<String> {
    if obj < 0x10000 {
        return None;
    }
    let n = leer_i32(m, obj + 0x10)?;
    if !(0..=512).contains(&n) {
        return None;
    }
    let mut b = vec![0u8; n as usize * 2];
    if !m.read(obj + 0x14, &mut b) {
        return None;
    }
    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    String::from_utf16(&u).ok()
}

/// Recorre las zonas en bloques de 1 MiB y llama a `f(direccion, qword)` en cada
/// posición alineada a 8 cuyo valor esté en `buscados`.
fn barrer_punteros(m: &dyn Memory, zonas: &[ReadRegion], buscados: &HashSet<u64>, mut f: impl FnMut(u64, u64), mut avance: impl FnMut(u64, u64)) {
    if buscados.is_empty() {
        return;
    }
    let (min, max) = (*buscados.iter().min().unwrap(), *buscados.iter().max().unwrap());
    let total: u64 = zonas.iter().map(|z| z.size).sum();
    let mut hecho = 0u64;
    let mut buf = vec![0u8; CHUNK];
    for z in zonas {
        let mut off = 0u64;
        while off < z.size {
            let n = (z.size - off).min(CHUNK as u64) as usize;
            let base = z.base + off;
            if m.read(base, &mut buf[..n]) {
                for (i, c) in buf[..n].chunks_exact(8).enumerate() {
                    let v = u64::from_le_bytes(c.try_into().unwrap());
                    if v >= min && v <= max && buscados.contains(&v) {
                        f(base + i as u64 * 8, v);
                    }
                }
            }
            off += n as u64;
            hecho += n as u64;
            avance(hecho, total);
        }
    }
}

/// Busca `\0nombre\0` dentro de las zonas dadas y devuelve dirección → nombre.
fn buscar_textos(m: &dyn Memory, zonas: &[ReadRegion], nombres: &[String]) -> HashMap<u64, String> {
    let agujas: Vec<(Vec<u8>, &String)> = nombres
        .iter()
        .filter(|n| !n.is_empty())
        .map(|n| {
            let mut a = vec![0u8];
            a.extend_from_slice(n.as_bytes());
            a.push(0);
            (a, n)
        })
        .collect();
    let largo = agujas.iter().map(|a| a.0.len()).max().unwrap_or(0);
    let mut out = HashMap::new();
    let mut buf = vec![0u8; CHUNK + largo];
    for z in zonas {
        let mut off = 0u64;
        while off < z.size {
            // Solapamos `largo` bytes para no perder textos partidos entre bloques.
            let n = ((z.size - off) as usize).min(CHUNK + largo);
            let base = z.base + off;
            if m.read(base, &mut buf[..n]) {
                let trozo = &buf[..n];
                for (aguja, nombre) in &agujas {
                    let mut desde = 0;
                    while let Some(p) = buscar(&trozo[desde..], aguja) {
                        out.insert(base + (desde + p) as u64 + 1, (*nombre).clone());
                        desde += p + 1;
                    }
                }
            }
            off += CHUNK as u64;
        }
    }
    out
}

/// Como `buscar_textos`, pero mira todos los nombres de código que hay en la memoria (letras,
/// números, `_` y `<>` entre dos ceros) y se queda con los que `quiere` acepta. Una sola pasada.
fn buscar_textos_por(m: &dyn Memory, zonas: &[ReadRegion], quiere: &dyn Fn(&str) -> bool, mut avance: impl FnMut(u64, u64)) -> HashMap<u64, String> {
    const LARGO: usize = 82; // 80 letras y los dos ceros
    let total: u64 = zonas.iter().map(|z| z.size).sum();
    let mut hecho = 0u64;
    let mut out = HashMap::new();
    let mut buf = vec![0u8; CHUNK + LARGO];
    for z in zonas {
        let mut off = 0u64;
        while off < z.size {
            let n = ((z.size - off) as usize).min(CHUNK + LARGO);
            let base = z.base + off;
            if m.read(base, &mut buf[..n]) {
                let mut ini: Option<usize> = None;
                for (i, &b) in buf[..n].iter().enumerate() {
                    if b == 0 {
                        if let Some(s) = ini.filter(|s| (2..=LARGO - 2).contains(&(i - s))) {
                            // Solo hay ASCII: `ini` se borra con cualquier otro byte.
                            let t = std::str::from_utf8(&buf[s..i]).unwrap_or("");
                            if !t.as_bytes()[0].is_ascii_digit() && quiere(limpio(t)) {
                                out.insert(base + s as u64, t.to_string());
                            }
                        }
                        ini = Some(i + 1);
                    } else if ini.is_some() && !(b.is_ascii_alphanumeric() || matches!(b, b'_' | b'<' | b'>')) {
                        ini = None;
                    }
                }
            }
            off += CHUNK as u64;
            hecho += n.min(CHUNK) as u64;
            avance(hecho, total);
        }
    }
    out
}

fn buscar(h: &[u8], a: &[u8]) -> Option<usize> {
    if a.is_empty() || h.len() < a.len() {
        return None;
    }
    let primero = a[0];
    let mut i = 0;
    while i + a.len() <= h.len() {
        match h[i..=h.len() - a.len()].iter().position(|&c| c == primero) {
            None => return None,
            Some(p) => {
                i += p;
                if &h[i..i + a.len()] == a {
                    return Some(i);
                }
                i += 1;
            }
        }
    }
    None
}

/// Zonas donde están los nombres. IL2CPP: el global-metadata.dat mapeado (empieza por
/// 0xFAB11BAF). Si no aparece (o es Mono), todas las zonas legibles que no son del
/// montón (DLL y archivos mapeados) más, como último recurso, el montón.
fn zonas_de_nombres(m: &dyn Memory, todas: &[ReadRegion]) -> (Vec<ReadRegion>, bool) {
    let mut meta = Vec::new();
    for z in todas {
        // Mapeado: la cabecera está al principio. Reservado con malloc: unos bytes después.
        let mut cab = [0u8; 0x40];
        if z.size < 0x1000 || !m.read(z.base, &mut cab) || !cab.chunks_exact(4).any(|c| c == METADATA_MAGIC) {
            continue;
        }
        // El archivo puede ocupar varias zonas seguidas del mismo tipo.
        let mut fin = z.base + z.size;
        meta.push(*z);
        let inicio = fin;
        for s in todas.iter().filter(|s| s.base >= inicio) {
            if s.base != fin || s.private_rw != z.private_rw {
                break;
            }
            meta.push(*s);
            fin += s.size;
        }
    }
    if !meta.is_empty() {
        return (meta, true);
    }
    (todas.to_vec(), false)
}

/// Busca en el juego todos los campos llamados como `nombres` (distingue mayúsculas).
/// Devuelve también los de propiedades automáticas (`<Nombre>k__BackingField`).
pub fn buscar_campos(m: &dyn Memory, nombres: &[String], mut avance: impl FnMut(&str, u64, u64)) -> Vec<Campo> {
    let todas = m.readable_regions();
    let mut variantes: Vec<String> = Vec::new();
    for n in nombres {
        variantes.push(n.clone());
        variantes.push(format!("<{n}>k__BackingField"));
    }
    avance("Buscando nombres", 0, 1);
    let (zonas, es_il2cpp) = zonas_de_nombres(m, &todas);
    let textos = buscar_textos(m, &zonas, &variantes);
    campos_con(m, &todas, textos, es_il2cpp, avance)
}

/// Busca en el juego todos los campos cuyo nombre acepte `quiere` (recibe el nombre limpio,
/// sin `<…>k__BackingField`). Así salen «currentPlayerGold» o «vidaActual» sin saberlos de antemano.
pub fn buscar_campos_por(m: &dyn Memory, quiere: &dyn Fn(&str) -> bool, mut avance: impl FnMut(&str, u64, u64)) -> Vec<Campo> {
    let todas = m.readable_regions();
    let (zonas, es_il2cpp) = zonas_de_nombres(m, &todas);
    let textos = buscar_textos_por(m, &zonas, quiere, |h, t| avance("Leyendo los nombres", h, t));
    campos_con(m, &todas, textos, es_il2cpp, avance)
}

/// Paso común: de los textos encontrados a las fichas de campo que apuntan a ellos.
fn campos_con(m: &dyn Memory, todas: &[ReadRegion], textos: HashMap<u64, String>, es_il2cpp: bool, mut avance: impl FnMut(&str, u64, u64)) -> Vec<Campo> {
    let heap: Vec<ReadRegion> = todas.iter().copied().filter(|z| z.private_rw).collect();
    let buscados: HashSet<u64> = textos.keys().copied().collect();
    let mut candidatos = Vec::new();
    barrer_punteros(m, &heap, &buscados, |dir, _| candidatos.push(dir), |h, t| avance("Buscando campos", h, t));

    let mut out = Vec::new();
    let mut vistos = HashSet::new();
    for dir in candidatos {
        // IL2CPP FieldInfo { name, type, parent, offset:i32, token:u32 }
        if let Some(c) = como_il2cpp(m, dir) {
            if vistos.insert((c.clase, c.offset, c.nombre.clone())) {
                out.push(c);
            }
            continue;
        }
        // Mono MonoClassField { type, name, parent, offset:i32 }
        if !es_il2cpp {
            if let Some(c) = como_mono(m, dir.wrapping_sub(8)) {
                if vistos.insert((c.clase, c.offset, c.nombre.clone())) {
                    out.push(c);
                }
            }
        }
    }
    out.sort_by(|a, b| (&a.clase_nombre, &a.nombre).cmp(&(&b.clase_nombre, &b.nombre)));
    out
}

fn limpio(n: &str) -> &str {
    n.strip_prefix('<').and_then(|x| x.strip_suffix(">k__BackingField")).unwrap_or(n)
}
fn limpiar(n: &str) -> String {
    limpio(n).to_string()
}

fn tipo_de(m: &dyn Memory, tipo_ptr: u64) -> Option<(TipoCampo, bool)> {
    // Il2CppType / MonoType: { data: 8 bytes, attrs: u16, type: u8, ... }
    let mut b = [0u8; 4];
    if !m.read(tipo_ptr + 8, &mut b) {
        return None;
    }
    let attrs = u16::from_le_bytes([b[0], b[1]]);
    let codigo = b[2];
    if codigo == 0 || codigo > 0x55 {
        return None;
    }
    Some((TipoCampo::de_codigo(codigo), attrs & 0x10 != 0))
}

fn como_il2cpp(m: &dyn Memory, fi: u64) -> Option<Campo> {
    let nombre = leer_nombre(m, leer_u64(m, fi)?)?;
    let (tipo, estatico) = tipo_de(m, leer_u64(m, fi + 8)?)?;
    let clase = leer_u64(m, fi + 0x10)?;
    let offset = leer_i32(m, fi + 0x18)?;
    // Il2CppClass { image, gc_desc, name, namespaze, ... }
    let clase_nombre = leer_nombre(m, leer_u64(m, clase + 0x10)?)?;
    let espacio = leer_nombre(m, leer_u64(m, clase + 0x18)?).unwrap_or_default();
    if clase_nombre.is_empty() || !(0..0x10000).contains(&offset) || (!estatico && offset < 0x10) {
        return None;
    }
    Some(Campo { motor: Motor::Il2cpp, clase, clase_nombre, espacio, nombre: limpiar(&nombre), offset: offset as u32, tipo, estatico })
}

/// En Mono el nombre de la clase no está siempre en la misma posición según la versión:
/// probamos las conocidas de Unity (mono-2.0-bdwgc) y nos quedamos con la que tenga sentido.
const MONO_NOMBRE: [u64; 4] = [0x48, 0x40, 0x50, 0x38];

fn nombre_clase_mono(m: &dyn Memory, clase: u64) -> Option<(String, String)> {
    for o in MONO_NOMBRE {
        let (Some(n), Some(e)) = (leer_u64(m, clase + o), leer_u64(m, clase + o + 8)) else { continue };
        if let (Some(n), Some(e)) = (leer_nombre(m, n), leer_nombre(m, e)) {
            if !n.is_empty() && n.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '<' || c == '_') {
                return Some((n, e));
            }
        }
    }
    None
}

fn como_mono(m: &dyn Memory, f: u64) -> Option<Campo> {
    let (tipo, estatico) = tipo_de(m, leer_u64(m, f)?)?;
    let nombre = leer_nombre(m, leer_u64(m, f + 8)?)?;
    let clase = leer_u64(m, f + 0x10)?;
    let offset = leer_i32(m, f + 0x18)?;
    let (clase_nombre, espacio) = nombre_clase_mono(m, clase)?;
    if !(0..0x10000).contains(&offset) || (!estatico && offset < 0x10) {
        return None;
    }
    Some(Campo { motor: Motor::Mono, clase, clase_nombre, espacio, nombre: limpiar(&nombre), offset: offset as u32, tipo, estatico })
}

/// Busca los objetos vivos de cada clase. Devuelve clase → direcciones de objetos (máx. `max` por clase).
pub fn buscar_objetos(m: &dyn Memory, clases: &[(u64, Motor)], max: usize, mut avance: impl FnMut(u64, u64)) -> HashMap<u64, Vec<u64>> {
    let heap: Vec<ReadRegion> = m.readable_regions().into_iter().filter(|z| z.private_rw).collect();
    let mut out: HashMap<u64, Vec<u64>> = HashMap::new();
    let il: HashSet<u64> = clases.iter().filter(|c| c.1 == Motor::Il2cpp).map(|c| c.0).collect();
    let mono: HashSet<u64> = clases.iter().filter(|c| c.1 == Motor::Mono).map(|c| c.0).collect();

    // IL2CPP: objeto = { klass*, monitor*, campos… }
    let mut buscados = il.clone();
    // Mono: objeto = { vtable*, sync*, campos… } y vtable = { klass*, … }. Primero las vtables.
    let mut vtables: HashMap<u64, u64> = HashMap::new();
    if !mono.is_empty() {
        barrer_punteros(m, &heap, &mono, |dir, clase| {
            vtables.insert(dir, clase);
        }, |_, _| {});
        buscados.extend(vtables.keys().copied());
    }
    barrer_punteros(m, &heap, &buscados, |dir, v| {
        let clase = if il.contains(&v) { v } else if let Some(&c) = vtables.get(&v) { c } else { return };
        if dir == clase {
            return;
        }
        // El segundo puntero (monitor/sync) suele ser 0. Si no, que al menos parezca un puntero.
        let monitor = leer_u64(m, dir + 8).unwrap_or(1);
        if monitor != 0 && (monitor < 0x10000 || monitor % 8 != 0) {
            return;
        }
        let l = out.entry(clase).or_default();
        if l.len() < max {
            l.push(dir);
        }
    }, |h, t| avance(h, t));
    out
}

/// Lee el valor numérico de un campo. Para Bool devuelve 0 o 1.
pub fn leer_campo(m: &dyn Memory, obj: u64, c: &Campo) -> Option<f64> {
    let a = obj + c.offset as u64;
    let mut b = [0u8; 8];
    Some(match c.tipo {
        TipoCampo::Bool => {
            m.read(a, &mut b[..1]).then_some(())?;
            b[0] as f64
        }
        TipoCampo::I32 => leer_i32(m, a)? as f64,
        TipoCampo::U32 => leer_i32(m, a)? as u32 as f64,
        TipoCampo::I64 => leer_u64(m, a)? as i64 as f64,
        TipoCampo::F32 => {
            m.read(a, &mut b[..4]).then_some(())?;
            f32::from_le_bytes(b[..4].try_into().ok()?) as f64
        }
        TipoCampo::F64 => f64::from_le_bytes(leer_u64(m, a)?.to_le_bytes()),
        _ => return None,
    })
}

/// Escribe un valor numérico en un campo. Devuelve false si no es numérico o falla.
#[allow(dead_code)]
pub fn poner_campo(m: &dyn Memory, obj: u64, c: &Campo, v: f64) -> bool {
    let a = obj + c.offset as u64;
    match c.tipo {
        TipoCampo::Bool => m.write(a, &[(v != 0.0) as u8]),
        TipoCampo::I32 => m.write(a, &(v.round() as i32).to_le_bytes()),
        TipoCampo::U32 => m.write(a, &(v.round().max(0.0) as u32).to_le_bytes()),
        TipoCampo::I64 => m.write(a, &(v.round() as i64).to_le_bytes()),
        TipoCampo::F32 => m.write(a, &(v as f32).to_le_bytes()),
        TipoCampo::F64 => m.write(a, &v.to_le_bytes()),
        _ => false,
    }
}

/// Clases del propio Unity o de sus complementos: tienen «speed», «power»… pero no son del juego.
pub fn es_del_motor(espacio: &str) -> bool {
    const AJENOS: &[&str] = &[
        "UnityEngine", "UnityEditor", "Unity.", "System", "Mono", "Microsoft", "TMPro", "Cinemachine", "DG.", "Rewired", "FMOD", "Steamworks", "Newtonsoft", "Spine",
    ];
    AJENOS.iter().any(|a| espacio.starts_with(a))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::sync::Mutex;

    /// Memoria falsa con varias zonas (una "mapeada" de solo lectura y un "montón").
    struct Varias {
        zonas: Vec<(ReadRegion, Mutex<Vec<u8>>)>,
    }
    impl Varias {
        fn zona(&self, a: u64, n: usize) -> Option<(&Mutex<Vec<u8>>, usize)> {
            self.zonas.iter().find(|(z, _)| a >= z.base && a + n as u64 <= z.base + z.size).map(|(z, d)| (d, (a - z.base) as usize))
        }
        fn poner(&self, a: u64, b: &[u8]) {
            assert!(self.write(a, b), "fuera de zona {a:X}");
        }
        fn p(&self, a: u64, v: u64) {
            self.poner(a, &v.to_le_bytes());
        }
    }
    impl Memory for Varias {
        fn regions(&self) -> Vec<super::super::scan::Region> {
            self.zonas.iter().filter(|z| z.0.private_rw).map(|z| super::super::scan::Region { base: z.0.base, size: z.0.size }).collect()
        }
        fn readable_regions(&self) -> Vec<ReadRegion> {
            self.zonas.iter().map(|z| z.0).collect()
        }
        fn read(&self, a: u64, buf: &mut [u8]) -> bool {
            match self.zona(a, buf.len()) {
                Some((d, o)) => {
                    buf.copy_from_slice(&d.lock().unwrap()[o..o + buf.len()]);
                    true
                }
                None => false,
            }
        }
        fn write(&self, a: u64, b: &[u8]) -> bool {
            match self.zona(a, b.len()) {
                Some((d, o)) => {
                    d.lock().unwrap()[o..o + b.len()].copy_from_slice(b);
                    true
                }
                None => false,
            }
        }
    }

    fn mem() -> Varias {
        let z = |base, size, private_rw| (ReadRegion { base, size, private_rw }, Mutex::new(vec![0u8; size as usize]));
        Varias { zonas: vec![z(0x1000_0000, 0x4000, false), z(0x2000_0000, 0x20000, true), z(0x3000_0000, 0x4000, false)] }
    }

    /// Simula Price for Freedom (IL2CPP): GameData+Character con experience (f32, 0x88),
    /// money (i32, 0xA8), skillLevelPointsSpent (i32, 0xE0) y characterId (texto, 0x10).
    #[test]
    fn il2cpp_price_for_freedom() {
        let m = mem();
        // metadata mapeada con sus textos
        let meta = 0x1000_0000u64;
        m.poner(meta + 0x10, &METADATA_MAGIC);
        let mut t = meta + 0x100;
        let mut texto = |s: &str| {
            let a = t;
            m.poner(a, s.as_bytes());
            t += s.len() as u64 + 1;
            a
        };
        // el byte 0 previo ya es 0 (zona inicializada a ceros)
        let n_char = texto("Character");
        let n_exp = texto("experience");
        let n_money = texto("money");
        let n_spent = texto("skillLevelPointsSpent");
        let n_otro = texto("moneyMultiplier");
        let n_vacio = meta + 0x30; // ""
        // tipos (Il2CppType): data, attrs u16, type u8
        let heap = 0x2000_0000u64;
        let t_f32 = heap + 0x100;
        m.poner(t_f32 + 8, &[0, 0, 0x0C, 0]);
        let t_i32 = heap + 0x110;
        m.poner(t_i32 + 8, &[0, 0, 0x08, 0]);
        // Il2CppClass
        let clase = heap + 0x1000;
        m.p(clase + 0x10, n_char);
        m.p(clase + 0x18, n_vacio);
        // FieldInfo[]
        let fields = heap + 0x2000;
        for (i, (n, tp, off)) in [(n_exp, t_f32, 0x88u32), (n_money, t_i32, 0xA8), (n_spent, t_i32, 0xE0), (n_otro, t_f32, 0xF0)].iter().enumerate() {
            let f = fields + i as u64 * 0x20;
            m.p(f, *n);
            m.p(f + 8, *tp);
            m.p(f + 0x10, clase);
            m.poner(f + 0x18, &off.to_le_bytes());
        }
        // dos objetos vivos
        let a = heap + 0x8000;
        let b = heap + 0x9000;
        for (o, exp, din) in [(a, 529.0f32, 8717i32), (b, 645.0, 100)] {
            m.p(o, clase);
            m.poner(o + 0x88, &exp.to_le_bytes());
            m.poner(o + 0xA8, &din.to_le_bytes());
            m.poner(o + 0xE0, &15i32.to_le_bytes());
        }
        // un falso positivo: el puntero a la clase con un "monitor" raro
        m.p(heap + 0xA000, clase);
        m.p(heap + 0xA008, 7);

        let campos = buscar_campos(&m, &["experience".into(), "money".into(), "skillLevelPointsSpent".into()], |_, _, _| {});
        assert_eq!(campos.len(), 3, "{campos:?}");
        assert!(campos.iter().all(|c| c.clase == clase && c.clase_nombre == "Character" && c.motor == Motor::Il2cpp));
        let exp = campos.iter().find(|c| c.nombre == "experience").unwrap();
        assert_eq!((exp.offset, exp.tipo), (0x88, TipoCampo::F32));
        // Por parecido: salen los mismos sin dar el nombre exacto.
        let por = buscar_campos_por(&m, &|n| super::super::paquetes::categoria(n).is_some(), |_, _, _| {});
        let mut n: Vec<&str> = por.iter().map(|c| c.nombre.as_str()).collect();
        n.sort_unstable();
        assert_eq!(n, ["experience", "money", "moneyMultiplier", "skillLevelPointsSpent"]);

        let objs = buscar_objetos(&m, &[(clase, Motor::Il2cpp)], 50, |_, _| {});
        let l = &objs[&clase];
        assert_eq!(l, &vec![a, b]);
        assert_eq!(leer_campo(&m, a, exp), Some(529.0));
        let money = campos.iter().find(|c| c.nombre == "money").unwrap();
        assert!(poner_campo(&m, a, money, 99999.0));
        assert_eq!(leer_campo(&m, a, money), Some(99999.0));
        // 10 puntos libres más: experience = 100 × (gastados − base + N) = 100 × (15 − 3 + 10)
        assert!(poner_campo(&m, a, exp, 2200.0));
        assert_eq!(leer_campo(&m, a, exp), Some(2200.0));
    }

    /// Simula un juego Mono con una propiedad automática `<Gold>k__BackingField`.
    #[test]
    fn mono_propiedad_automatica() {
        let m = mem();
        let img = 0x3000_0000u64; // Assembly-CSharp.dll (sin cabecera de metadata IL2CPP)
        m.poner(img + 0x101, b"Player");
        m.poner(img + 0x108, b"Game");
        m.poner(img + 0x10D, b"<Gold>k__BackingField");
        let heap = 0x2000_0000u64;
        let t_i32 = heap + 0x100;
        m.poner(t_i32 + 8, &[0x01, 0, 0x08, 0]);
        let clase = heap + 0x1000;
        m.p(clase + 0x48, img + 0x101);
        m.p(clase + 0x50, img + 0x108);
        let f = heap + 0x2000; // MonoClassField { type, name, parent, offset }
        m.p(f, t_i32);
        m.p(f + 8, img + 0x10D);
        m.p(f + 0x10, clase);
        m.poner(f + 0x18, &0x2Cu32.to_le_bytes());
        let vt = heap + 0x3000;
        m.p(vt, clase);
        let o = heap + 0x8000;
        m.p(o, vt);
        m.poner(o + 0x2C, &1234i32.to_le_bytes());

        let campos = buscar_campos(&m, &["Gold".into()], |_, _, _| {});
        assert_eq!(campos.len(), 1, "{campos:?}");
        assert_eq!(buscar_campos_por(&m, &|n| n == "Gold", |_, _, _| {}).len(), 1);
        let c = &campos[0];
        assert_eq!((c.motor, c.clase_nombre.as_str(), c.espacio.as_str(), c.nombre.as_str(), c.offset), (Motor::Mono, "Player", "Game", "Gold", 0x2C));
        let objs = buscar_objetos(&m, &[(clase, Motor::Mono)], 10, |_, _| {});
        assert_eq!(objs[&clase], vec![o]);
        assert_eq!(leer_campo(&m, o, c), Some(1234.0));
    }

    #[test]
    fn texto_net() {
        let m = mem();
        let s = 0x2000_0400u64;
        m.poner(s + 0x10, &13i32.to_le_bytes());
        let u: Vec<u8> = "MainCharacter".encode_utf16().flat_map(|c| c.to_le_bytes()).collect();
        m.poner(s + 0x14, &u);
        assert_eq!(leer_texto_net(&m, s).as_deref(), Some("MainCharacter"));
    }
}
