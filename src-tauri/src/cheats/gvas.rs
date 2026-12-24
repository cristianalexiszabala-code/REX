//! Partidas de Unreal Engine («GVAS»). En vez de interpretar todo el archivo (cada juego
//! mete sus propias estructuras), se buscan las etiquetas de propiedad y solo se aceptan
//! si el tipo Y el tamaño encajan exactos. Formato comprobado con uesave (trumank/uesave-rs).
//! UE 5.4 cambió la etiqueta: esas partidas quedan como «no editable», sin adivinar. Autor: CAZU.

use super::binario::{Cursor, Dato, Tipo, MAX_DATOS};
use std::collections::HashMap;

/// Nombre en texto de Unreal (FString) que empieza en `c`: i32 largo con \0; negativo = UTF-16.
fn fstring(c: &mut Cursor) -> Option<String> {
    let n = c.i32()?;
    if (1..=1024).contains(&n) {
        let (fin, x) = c.tomar(n as usize)?.split_last()?;
        (*fin == 0).then(|| String::from_utf8_lossy(x).into_owned())
    } else if (-1024..0).contains(&n) {
        let x = c.tomar(n.unsigned_abs() as usize * 2)?;
        let u: Vec<u16> = x.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
        (u.last() == Some(&0)).then(|| String::from_utf16_lossy(&u[..u.len() - 1]))
    } else {
        None
    }
}

/// El nombre que termina justo en `fin` (va antes del tipo).
fn nombre_antes(b: &[u8], fin: usize) -> Option<String> {
    (6..=4 + 512).filter_map(|l| fin.checked_sub(l)).find_map(|ini| {
        let mut c = Cursor { b, p: ini };
        let s = fstring(&mut c)?;
        (c.p == fin && !s.is_empty() && !s.chars().any(char::is_control)).then_some(s)
    })
}

/// Las estructuras de Blueprint llaman a sus datos «Dinero_12_0A1B…(32 letras)».
fn limpio(s: &str) -> String {
    if let Some((resto, guid)) = s.rsplit_once('_') {
        if guid.len() == 32 && guid.bytes().all(|c| c.is_ascii_hexdigit()) {
            if let Some((nombre, n)) = resto.rsplit_once('_') {
                if !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()) {
                    return nombre.to_string();
                }
            }
        }
    }
    s.to_string()
}

/// Cabecera: ¿es GVAS y de una versión con la etiqueta clásica?
fn cabecera_ok(b: &[u8]) -> Option<()> {
    let mut c = Cursor { b, p: 0 };
    if c.tomar(4)? != b"GVAS" {
        return None;
    }
    let guardado = c.u32()?;
    c.u32()?; // versión del paquete (UE4)
    if guardado >= 3 && guardado != 34 {
        c.u32()?; // versión del paquete (UE5)
    }
    let (mayor, menor) = (c.u16()?, c.u16()?);
    (mayor < 5 || (mayor == 5 && menor < 4)).then_some(())
}

/// El byte «lleva GUID» y sus 16 bytes.
fn guid(c: &mut Cursor) -> Option<()> {
    match c.u8()? {
        0 => Some(()),
        1 => c.tomar(16).map(|_| ()),
        _ => None,
    }
}

enum Etiqueta {
    Numero(usize, Tipo),
    /// Estructura o lista: sus datos van dentro de [ini, fin).
    Dentro(usize, usize),
}

fn etiqueta(b: &[u8], p: usize) -> Option<(String, Etiqueta)> {
    // Comprobación barata antes de nada: casi ningún byte empieza un «…Property».
    let largo = u32::from_le_bytes(b.get(p..p + 4)?.try_into().ok()?);
    if !(12..=15).contains(&largo) {
        return None;
    }
    let mut c = Cursor { b, p };
    let tipo = fstring(&mut c)?;
    let numero = match tipo.as_str() {
        "IntProperty" => Some(Tipo::I32),
        "Int64Property" => Some(Tipo::I64),
        "UInt32Property" => Some(Tipo::U32),
        "FloatProperty" => Some(Tipo::F32),
        "DoubleProperty" => Some(Tipo::F64),
        "BoolProperty" => Some(Tipo::Bool(1)),
        "ByteProperty" => Some(Tipo::U8),
        "StructProperty" | "ArrayProperty" => None,
        _ => return None,
    };
    let (tam, indice) = (c.u32()? as usize, c.u32()?);
    if indice > 100_000 {
        return None;
    }
    let e = match numero {
        Some(Tipo::Bool(_)) => {
            let pos = c.p;
            if tam != 0 || c.u8()? > 1 {
                return None;
            }
            guid(&mut c)?;
            Etiqueta::Numero(pos, Tipo::Bool(1))
        }
        Some(t) => {
            // Un ByteProperty de enumeración guarda un texto, no un número.
            if t == Tipo::U8 && fstring(&mut c)? != "None" {
                return None;
            }
            if tam != t.ancho() {
                return None;
            }
            guid(&mut c)?;
            let pos = c.p;
            c.tomar(tam)?;
            Etiqueta::Numero(pos, t)
        }
        None => {
            fstring(&mut c)?; // tipo de la estructura o de la lista
            if tipo == "StructProperty" {
                c.tomar(16)?;
            }
            guid(&mut c)?;
            let ini = c.p;
            c.tomar(tam)?;
            Etiqueta::Dentro(ini, c.p)
        }
    };
    Some((limpio(&nombre_antes(b, p)?), e))
}

pub fn leer(b: &[u8]) -> Option<Vec<Dato>> {
    cabecera_ok(b)?;
    let mut abiertas: Vec<(usize, usize, String)> = Vec::new();
    let mut datos = Vec::new();
    for p in 4..b.len() {
        let Some((nombre, e)) = etiqueta(b, p) else { continue };
        abiertas.retain(|a| p < a.1);
        match e {
            Etiqueta::Numero(pos, tipo) => {
                if datos.len() >= MAX_DATOS || tipo.leer(b, pos).is_none() {
                    continue;
                }
                let mut camino: Vec<String> = abiertas.iter().filter(|a| p >= a.0).map(|a| a.2.clone()).collect();
                camino.push(nombre);
                // Una lista de estructuras repite su nombre dentro: sobra una vez.
                camino.dedup();
                datos.push(Dato { pos, tipo, nombre: camino });
            }
            Etiqueta::Dentro(ini, fin) => {
                if abiertas.len() < 64 {
                    abiertas.push((ini, fin, nombre));
                }
            }
        }
    }
    numerar(&mut datos);
    (!datos.is_empty()).then_some(datos)
}

/// En una lista, cada elemento trae los mismos nombres: «Counters › 1 › Value»…
fn numerar(datos: &mut [Dato]) {
    let mut veces: HashMap<Vec<String>, (usize, usize)> = HashMap::new();
    for d in datos.iter() {
        veces.entry(d.nombre.clone()).or_default().0 += 1;
    }
    for d in datos.iter_mut() {
        let Some((total, visto)) = veces.get_mut(&d.nombre) else { continue };
        if *total > 1 {
            *visto += 1;
            d.nombre.insert(d.nombre.len() - 1, visto.to_string());
        }
    }
}

#[cfg(test)]
pub mod pruebas {
    use super::*;

    fn texto(s: &str) -> Vec<u8> {
        [&(s.len() as u32 + 1).to_le_bytes()[..], s.as_bytes(), &[0]].concat()
    }
    fn prop(nombre: &str, tipo: &str, tam: u32, extra: &[u8]) -> Vec<u8> {
        [texto(nombre), texto(tipo), tam.to_le_bytes().to_vec(), 0u32.to_le_bytes().to_vec(), extra.to_vec()].concat()
    }

    pub fn ejemplo(menor: u16) -> Vec<u8> {
        let mut b = b"GVAS".to_vec();
        for x in [3u32, 522, 1008] {
            b.extend(x.to_le_bytes());
        }
        b.extend(5u16.to_le_bytes());
        b.extend(menor.to_le_bytes());
        b.extend([0u8; 6]);
        b.extend(texto("++UE5"));
        let dentro = [prop("Gold_12_0123456789ABCDEF0123456789ABCDEF", "IntProperty", 4, &[&[0u8][..], &500i32.to_le_bytes()].concat()), texto("None")].concat();
        b.extend(prop("Player", "StructProperty", dentro.len() as u32, &[texto("PlayerData"), vec![0; 17], dentro].concat()));
        b.extend(prop("Alive", "BoolProperty", 0, &[1, 0]));
        b.extend(prop("Speed", "FloatProperty", 4, &[&[0u8][..], &1.5f32.to_le_bytes()].concat()));
        b.extend(prop("Lives", "ByteProperty", 1, &[texto("None"), vec![0, 3]].concat()));
        b.extend(prop("Big", "Int64Property", 8, &[&[0u8][..], &(-7i64).to_le_bytes()].concat()));
        b.extend(prop("Kind", "ByteProperty", 8, &[texto("EKind"), vec![0], texto("A")].concat()));
        b.extend(texto("None"));
        b.extend(0u32.to_le_bytes());
        b
    }

    #[test]
    fn lee_y_cambia_en_su_sitio() {
        let b = ejemplo(1);
        let d = leer(&b).unwrap();
        let v: Vec<(String, f64)> = d.iter().map(|d| (d.nombre.join(" › "), d.tipo.leer(&b, d.pos).unwrap())).collect();
        assert_eq!(v, [("Player › Gold", 500.0), ("Alive", 1.0), ("Speed", 1.5), ("Lives", 3.0), ("Big", -7.0)].map(|(a, b)| (a.to_string(), b)));
        super::super::binario::probar(&b, leer);
    }

    #[test]
    fn ue_5_4_no_se_toca() {
        assert!(leer(&ejemplo(4)).is_none());
    }
}
