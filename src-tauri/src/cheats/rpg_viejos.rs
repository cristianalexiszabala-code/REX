//! Partidas de RPG Maker 2000/2003 (SaveNN.lsd) y XP/VX/VX Ace (SaveNN.rxdata/.rvdata/.rvdata2):
//! leer y cambiar dinero, vida, magia y objetos sin tocar nada más del archivo.
//! Hoy lo usa la app del celular (android/rex-movil, trucos.rs); no depende de nada del PC.
//! - 2000/2003: formato LCF (trozos «número, largo, datos»), ids de liblcf (MIT).
//! - XP/VX/Ace: Marshal de Ruby. No lleva largos por fuera, así que cambiar un número es
//!   reemplazar sus bytes.
//! Firmado: CAZU

use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;

pub const ORO_MAX: i64 = 9_999_999;

pub fn es_partida(n: &str) -> bool {
    let b = n.to_ascii_lowercase();
    b.starts_with("save") && [".lsd", ".rxdata", ".rvdata", ".rvdata2"].iter().any(|e| b.ends_with(e))
}

/// Ficha con la misma forma que los perfiles del PC: { secciones: [{ titulo, campos: [...] }] }.
pub fn ficha(b: &[u8], juego: &Path) -> Result<Value, String> {
    let campo = |clave: String, nombre: String, valor: i64, max: i64| json!({ "clave": clave, "nombre": nombre, "valor": valor, "min": 0, "max": max, "entero": true });
    let mut secciones = vec![];
    if b.starts_with(CAB_LSD) {
        let g = Lsd::leer(b)?;
        let n = Nombres::leer(juego);
        secciones.push(json!({ "titulo": "Dinero", "campos": [campo("oro".into(), "Dinero".into(), g.oro(), ORO_MAX)] }));
        let mut c = vec![];
        for (id, a) in g.actores()? {
            for (chunk, k, t) in [(VIDA, "hp", "vida"), (MAGIA, "mp", "magia")] {
                if let Some(v) = entero_de(&a, chunk).filter(|v| *v >= 0) {
                    c.push(campo(format!("{k}:{id}"), format!("{} · {t}", n.actores.get(&id).cloned().unwrap_or(format!("Personaje {id}"))), v, 9999));
                }
            }
        }
        if !c.is_empty() {
            secciones.push(json!({ "titulo": "Personajes", "explica": "Si pones más de su máximo, el juego lo baja al máximo.", "campos": c }));
        }
        let c: Vec<Value> = g.objetos()?.into_iter().map(|(id, k)| campo(format!("obj:{id}"), n.objetos.get(&id).cloned().unwrap_or(format!("Objeto {id}")), k as i64, 99)).collect();
        if !c.is_empty() {
            secciones.push(json!({ "titulo": "Objetos", "campos": c }));
        }
    } else {
        let (_, _, v) = oro_marshal(b)?;
        secciones.push(json!({ "titulo": "Dinero", "campos": [campo("oro".into(), "Dinero".into(), v, ORO_MAX)] }));
    }
    Ok(json!({ "secciones": secciones }))
}

pub fn aplicar(b: &[u8], cambios: &HashMap<String, f64>) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut hecho = vec![];
    let num = |v: f64, max: i64| (v.round() as i64).clamp(0, max);
    if !b.starts_with(CAB_LSD) {
        let (i, f, antes) = oro_marshal(b)?;
        let Some(v) = cambios.get("oro").map(|v| num(*v, ORO_MAX)).filter(|v| *v != antes) else { return Err("No hay cambios que guardar".into()) };
        let mut n = b[..i].to_vec();
        n.extend(entero_marshal(v));
        n.extend(&b[f..]);
        hecho.push(format!("Dinero: {antes} → {v}"));
        return if oro_marshal(&n)?.2 == v { Ok((n, hecho)) } else { Err("La comprobación final falló".into()) };
    }
    let mut g = Lsd::leer(b)?;
    if let Some(v) = cambios.get("oro").map(|v| num(*v, ORO_MAX)).filter(|v| *v != g.oro()) {
        hecho.push(format!("Dinero: {} → {v}", g.oro()));
        let mut inv = g.parte(INVENTARIO)?;
        poner_trozo(&mut inv, ORO, ber(v as u32));
        g.poner_parte(INVENTARIO, inv);
    }
    let mut act = g.actores()?;
    let mut toco = false;
    for (id, a) in &mut act {
        for (chunk, k, t) in [(VIDA, "hp", "Vida"), (MAGIA, "mp", "Magia")] {
            if let (Some(v), Some(antes)) = (cambios.get(&format!("{k}:{id}")).map(|v| num(*v, 9999)), entero_de(a, chunk)) {
                if v != antes {
                    poner_trozo(a, chunk, ber(v as u32));
                    hecho.push(format!("{t} del personaje {id}: {antes} → {v}"));
                    toco = true;
                }
            }
        }
    }
    if toco {
        let mut o = ber(act.len() as u32);
        for (id, a) in act {
            o.extend(ber(id));
            o.extend(escribir(&a, true));
        }
        poner_trozo(&mut g.0, ACTORES, o);
    }
    let mut inv = g.parte(INVENTARIO)?;
    let ids: Vec<u32> = g.objetos()?.iter().map(|x| x.0).collect();
    if let Some((_, cuentas)) = inv.iter_mut().find(|x| x.0 == OBJ_CUANTOS) {
        let mut toco = false;
        for (i, id) in ids.iter().enumerate() {
            if let (Some(v), Some(c)) = (cambios.get(&format!("obj:{id}")).map(|v| num(*v, 99) as u8), cuentas.get_mut(i)) {
                if *c != v {
                    hecho.push(format!("Objeto {id}: {c} → {v}"));
                    *c = v;
                    toco = true;
                }
            }
        }
        if toco {
            g.poner_parte(INVENTARIO, inv);
        }
    }
    if hecho.is_empty() {
        return Err("No hay cambios que guardar".into());
    }
    let n = g.escribir(b);
    Lsd::leer(&n)?;
    Ok((n, hecho))
}

/* ---------- LCF (2000/2003) ---------- */

const CAB_LSD: &[u8] = b"\x0bLcfSaveData";
const CAB_LDB: &[u8] = b"\x0bLcfDataBase";
const ACTORES: u32 = 0x6C;
const INVENTARIO: u32 = 0x6D;
const ORO: u32 = 0x15;
const OBJ_IDS: u32 = 0x0C;
const OBJ_CUANTOS: u32 = 0x0D;
const VIDA: u32 = 0x47;
const MAGIA: u32 = 0x48;

type Trozos = Vec<(u32, Vec<u8>)>;

fn ber(mut n: u32) -> Vec<u8> {
    let mut v = vec![(n & 0x7f) as u8];
    n >>= 7;
    while n > 0 {
        v.push((n & 0x7f) as u8 | 0x80);
        n >>= 7;
    }
    v.reverse();
    v
}

fn leer_ber(b: &[u8], i: &mut usize) -> Result<u32, String> {
    let mut n = 0u32;
    for _ in 0..5 {
        let c = *b.get(*i).ok_or("La partida está cortada")?;
        *i += 1;
        n = (n << 7) | (c & 0x7f) as u32;
        if c & 0x80 == 0 {
            return Ok(n);
        }
    }
    Err("La partida tiene un número que no entiendo".into())
}

/// Trozos hasta el 0 final (o hasta que se acaba, en la raíz).
fn trozos(b: &[u8], i: &mut usize) -> Result<Trozos, String> {
    let mut v = vec![];
    while *i < b.len() {
        let id = leer_ber(b, i)?;
        if id == 0 {
            break;
        }
        let n = leer_ber(b, i)? as usize;
        let f = i.checked_add(n).ok_or("La partida está cortada")?;
        v.push((id, b.get(*i..f).ok_or("La partida está cortada")?.to_vec()));
        *i = f;
    }
    Ok(v)
}

fn escribir(t: &Trozos, fin: bool) -> Vec<u8> {
    let mut v = vec![];
    for (id, d) in t {
        v.extend(ber(*id));
        v.extend(ber(d.len() as u32));
        v.extend(d);
    }
    if fin {
        v.push(0);
    }
    v
}

fn poner_trozo(t: &mut Trozos, id: u32, d: Vec<u8>) {
    match t.iter_mut().find(|x| x.0 == id) {
        Some(x) => x.1 = d,
        None => {
            let i = t.iter().position(|x| x.0 > id).unwrap_or(t.len());
            t.insert(i, (id, d));
        }
    }
}

fn entero_de(t: &Trozos, id: u32) -> Option<i64> {
    let d = &t.iter().find(|x| x.0 == id)?.1;
    leer_ber(d, &mut 0).ok().map(|v| v as i32 as i64)
}

fn lista_de(b: &[u8]) -> Result<Vec<(u32, Trozos)>, String> {
    let mut i = 0;
    let n = leer_ber(b, &mut i)?;
    (0..n).map(|_| Ok((leer_ber(b, &mut i)?, trozos(b, &mut i)?))).collect()
}

struct Lsd(Trozos);
impl Lsd {
    fn leer(b: &[u8]) -> Result<Self, String> {
        let mut i = CAB_LSD.len();
        let t = trozos(b, &mut i)?;
        if !t.iter().any(|x| x.0 == INVENTARIO) {
            return Err("La partida no trae inventario: no la toco".into());
        }
        Ok(Self(t))
    }
    fn escribir(&self, original: &[u8]) -> Vec<u8> {
        let mut v = CAB_LSD.to_vec();
        // El 0 del final solo si el original lo traía.
        let sin = escribir(&self.0, false);
        let mut i = CAB_LSD.len();
        let largo: usize = trozos(original, &mut i).map(|t| escribir(&t, false).len()).unwrap_or(0);
        v.extend(sin);
        v.extend(original.get(CAB_LSD.len() + largo..).unwrap_or(&[]));
        v
    }
    fn parte(&self, id: u32) -> Result<Trozos, String> {
        trozos(self.0.iter().find(|x| x.0 == id).map(|x| &x.1[..]).unwrap_or(&[]), &mut 0)
    }
    fn poner_parte(&mut self, id: u32, t: Trozos) {
        poner_trozo(&mut self.0, id, escribir(&t, true));
    }
    fn oro(&self) -> i64 {
        self.parte(INVENTARIO).ok().and_then(|t| entero_de(&t, ORO)).unwrap_or(0)
    }
    fn actores(&self) -> Result<Vec<(u32, Trozos)>, String> {
        self.0.iter().find(|x| x.0 == ACTORES).map(|x| lista_de(&x.1)).unwrap_or(Ok(vec![]))
    }
    fn objetos(&self) -> Result<Vec<(u32, u8)>, String> {
        let inv = self.parte(INVENTARIO)?;
        let de = |id| inv.iter().find(|x| x.0 == id).map(|x| x.1.clone()).unwrap_or_default();
        Ok(de(OBJ_IDS).chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as u32).zip(de(OBJ_CUANTOS)).collect())
    }
}

#[derive(Default)]
struct Nombres {
    actores: HashMap<u32, String>,
    objetos: HashMap<u32, String>,
}
impl Nombres {
    fn leer(juego: &Path) -> Self {
        let dentro = || -> Option<Self> {
            let p = std::fs::read_dir(juego).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("rpg_rt.ldb"))?.path();
            let b = std::fs::read(p).ok()?;
            let t = b.starts_with(CAB_LDB).then(|| trozos(&b, &mut CAB_LDB.len().clone()).ok()).flatten()?;
            let de = |id: u32| -> HashMap<u32, String> {
                t.iter()
                    .find(|x| x.0 == id)
                    .and_then(|x| lista_de(&x.1).ok())
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|(i, c)| Some((i, texto(&c.into_iter().find(|x| x.0 == 1)?.1))).filter(|x| !x.1.trim().is_empty()))
                    .collect()
            };
            Some(Self { actores: de(0x0B), objetos: de(0x0D) })
        };
        dentro().unwrap_or_default()
    }
}

/// Los juegos 2000/2003 guardan en la página de códigos de su país.
fn texto(b: &[u8]) -> String {
    if let Ok(t) = std::str::from_utf8(b) {
        return t.to_string();
    }
    let (t, _, malo) = encoding_rs::SHIFT_JIS.decode(b);
    // Un nombre occidental leído como japonés sale con katakana de media anchura.
    if malo || t.chars().any(|c| ('\u{ff61}'..='\u{ff9f}').contains(&c)) {
        encoding_rs::WINDOWS_1252.decode(b).0.into_owned()
    } else {
        t.into_owned()
    }
}

/* ---------- Marshal de Ruby (XP/VX/VX Ace) ---------- */

/// Dónde está el número de @gold: (inicio, fin, valor). Solo si aparece una única vez.
fn oro_marshal(b: &[u8]) -> Result<(usize, usize, i64), String> {
    const M: &[u8] = b":\x0a@goldi";
    let v: Vec<usize> = b.windows(M.len()).enumerate().filter(|(_, w)| *w == M).map(|(i, _)| i + M.len()).collect();
    let [i] = v[..] else { return Err("No encontré el dinero en esta partida (el juego la guarda a su manera).".into()) };
    let c = *b.get(i).ok_or("La partida está cortada")? as i8;
    let (n, val) = match c {
        0 => (1, 0),
        1..=4 => {
            let d = b.get(i + 1..i + 1 + c as usize).ok_or("La partida está cortada")?;
            (1 + c as usize, d.iter().rev().fold(0i64, |a, x| a << 8 | *x as i64))
        }
        5.. => (1, c as i64 - 5),
        -4..=-1 => {
            let k = -(c as isize) as usize;
            let d = b.get(i + 1..i + 1 + k).ok_or("La partida está cortada")?;
            (1 + k, d.iter().rev().fold(-1i64, |a, x| a << 8 | *x as i64))
        }
        _ => (1, c as i64 + 5),
    };
    Ok((i, i + n, val))
}

fn entero_marshal(v: i64) -> Vec<u8> {
    match v {
        0 => vec![0],
        1..=122 => vec![v as u8 + 5],
        _ => {
            let d: Vec<u8> = v.to_le_bytes().into_iter().take(((64 - v.leading_zeros() as usize) + 7) / 8).collect();
            let mut r = vec![d.len() as u8];
            r.extend(d);
            r
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn oro_en_marshal() {
        for (de, a) in [(50i64, 9_999_999i64), (300, 7), (9_999_999, 0), (0, 123), (70_000, 122)] {
            let mut b = b"\x04\x08o:\x0fGame_Party\x07:\x0b@stepsi\x00:\x0a@goldi".to_vec();
            b.extend(entero_marshal(de));
            b.extend(b":\x0c@actors[\x00");
            assert_eq!(oro_marshal(&b).unwrap().2, de);
            let (n, _) = aplicar(&b, &HashMap::from([("oro".into(), a as f64)])).unwrap();
            assert_eq!(oro_marshal(&n).unwrap().2, a);
            assert!(n.ends_with(b":\x0c@actors[\x00"));
        }
        assert!(oro_marshal(b"\x04\x08[\x00").is_err());
    }

    #[test]
    fn lsd_cambia_solo_lo_pedido() {
        let inv: Trozos = vec![(1, vec![1]), (2, vec![1, 0]), (OBJ_IDS, vec![5, 0, 44, 1]), (OBJ_CUANTOS, vec![3, 1]), (0x2A, ber(900))];
        let act: Trozos = vec![(1, b"Alex".to_vec()), (VIDA, ber(40)), (MAGIA, ber(0))];
        let mut lista = ber(1);
        lista.extend(ber(1));
        lista.extend(escribir(&act, true));
        let raiz: Trozos = vec![(0x64, vec![9, 9, 0]), (0x65, vec![0]), (ACTORES, lista), (INVENTARIO, escribir(&inv, true)), (0x6F, vec![7; 200])];
        for cola in [&b""[..], b"\0"] {
            let mut b = CAB_LSD.to_vec();
            b.extend(escribir(&raiz, false));
            b.extend(cola);
            let (n, h) = aplicar(&b, &HashMap::from([("oro".into(), 5000.0), ("hp:1".into(), 999.0), ("obj:300".into(), 99.0)])).unwrap();
            assert_eq!(h.len(), 3);
            let g = Lsd::leer(&n).unwrap();
            assert_eq!(g.oro(), 5000);
            assert_eq!(g.objetos().unwrap(), [(5, 3), (300, 99)]);
            assert_eq!(entero_de(&g.actores().unwrap()[0].1, VIDA), Some(999));
            // Volver a los valores de antes deja el archivo igual (salvo el dinero, que no estaba).
            let (m, _) = aplicar(&n, &HashMap::from([("oro".into(), 0.0), ("hp:1".into(), 40.0), ("obj:300".into(), 1.0)])).unwrap();
            assert_eq!(m.len(), b.len() + 3);
            assert_eq!(m.ends_with(b"\0"), b.ends_with(b"\0"));
        }
    }
}
