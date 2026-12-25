//! PES en PSP y PS2: buscar un jugador por su nombre en la memoria y cambiar sus habilidades. Firmado: CAZU
//!
//! Cada jugador es una ficha de 124 bytes, una tras otra: nombre en UTF-16 (32 bytes), nombre de la camiseta (16) y
//! los datos. Las 26 habilidades usan 7 bits; el resto de esos bytes guarda otras cosas y no se toca.
use crate::vivo::{trozos, Puerta, R};
use serde_json::{json, Value};

const FICHA: usize = 124;
pub const CUANTAS: usize = 26;
/// (byte, corrimiento) de cada habilidad, en el orden de `HABILIDADES` de RexTrucos.kt. Hay dos formas según el año.
const FORMAS: [[(usize, u32); CUANTAS]; 2] = [
    [(6, 0), (7, 0), (8, 0), (9, 0), (10, 0), (11, 0), (12, 0), (13, 0), (14, 0), (15, 0), (16, 0), (17, 0), (18, 0), (19, 0), (20, 0), (21, 0), (22, 0), (23, 0), (24, 0), (25, 0), (26, 0), (28, 0), (29, 0), (30, 0), (31, 0), (27, 0)],
    [(6, 0), (6, 7), (8, 0), (8, 7), (9, 6), (10, 5), (12, 0), (12, 7), (13, 6), (14, 5), (16, 0), (16, 7), (17, 6), (18, 5), (20, 0), (20, 7), (21, 6), (22, 5), (24, 0), (24, 7), (25, 6), (28, 0), (28, 7), (29, 6), (30, 5), (2, 0)],
];

/// Minúscula y sin tilde: «Cuéllar» = «CUELLAR». 0 = no es de un nombre.
fn plano(c: u16) -> u8 {
    const T: &str = "aaaaaaaceeeeiiiidnooooo*ouuuuypsaaaaaaaceeeeiiiidnooooo/ouuuuypy";
    match c {
        0x41..=0x5A => c as u8 + 32,
        0x20..=0x7E => c as u8,
        0xC0..=0xFF => T.as_bytes()[c as usize - 0xC0],
        0x100..=0x17F => {
            const E: &str = "aaaaaaccccccccddddeeeeeeeeeegggggggghhhhiiiiiiiiiiiijjkkkllllllllllnnnnnnnnnoooooooorrrrrrssssssssttttttuuuuuuuuuuuuwwyyyzzzzzzs";
            E.as_bytes()[c as usize - 0x100]
        }
        _ => 0,
    }
}
fn letra(m: &[u8], ancho: usize) -> u16 { if ancho == 2 { u16::from_le_bytes([m[0], m[1]]) } else { m[0] as u16 } }
/// El texto hasta el primer cero, o None si trae signos que no son de un nombre.
fn texto(m: &[u8], ancho: usize) -> Option<String> {
    let mut r = String::new();
    for x in m.chunks_exact(ancho) {
        let c = letra(x, ancho);
        if c == 0 { break }
        if c < 32 || (127..160).contains(&c) || c > 0x24F { return None }
        r.push(char::from_u32(c as u32)?);
    }
    Some(r)
}
fn leer(m: &[u8], forma: usize) -> [u8; CUANTAS] {
    FORMAS[forma].map(|(b, s)| (u16::from_le_bytes([m[48 + b], m[49 + b]]) >> s & 127) as u8)
}
fn poner(m: &mut [u8], forma: usize, i: usize, v: u8) {
    let (b, s) = FORMAS[forma][i];
    let x = u16::from_le_bytes([m[48 + b], m[49 + b]]) & !(127 << s) | (v as u16) << s;
    m[48 + b..50 + b].copy_from_slice(&x.to_le_bytes());
}
/// ¿Parece la ficha de un jugador?
fn buena(m: &[u8], f: usize, forma: usize) -> bool {
    let Some(x) = f.checked_add(FICHA).and_then(|h| m.get(f..h)) else { return false };
    leer(x, forma).iter().all(|v| (1..100).contains(v)) && texto(&x[..32], 2).is_some_and(|t| t.chars().count() > 1) && texto(&x[32..48], 1).is_some_and(|t| !t.is_empty())
}
/// Lo que evita las fichas falsas: un jugador de verdad tiene otros al lado.
fn vecinas(m: &[u8], f: usize, forma: usize) -> usize {
    (1..=10).map(|j| buena(m, f + j * FICHA, forma) as usize + f.checked_sub(j * FICHA).is_some_and(|x| buena(m, x, forma)) as usize).sum()
}

struct Jugador { nombre: String, camiseta: String, forma: usize, sitios: Vec<u32>, v: [u8; CUANTAS] }

/// (jugadores, ¿salió el texto en algún lado?)
fn buscar(m: &[u8], base: u32, nombre: &str, lista: &mut Vec<Jugador>, solas: &mut Vec<Jugador>) -> bool {
    let busca: Vec<u8> = nombre.encode_utf16().map(plano).collect();
    let mut salio = false;
    for ancho in [2usize, 1] {
        let largo = busca.len() * ancho;
        for p in 0..m.len().saturating_sub(largo) {
            if plano(letra(&m[p..], ancho)) != busca[0] || !(1..busca.len()).all(|i| plano(letra(&m[p + i * ancho..], ancho)) == busca[i]) { continue }
            salio = true;
            if lista.len() >= 30 { return true }
            // El nombre puede venir de más atrás («L. Messi»): se prueban todos los comienzos.
            let campo = if ancho == 2 { 0 } else { 32 };
            let mejor = (0..if ancho == 2 { 32 } else { 16 }).step_by(ancho).filter_map(|k| p.checked_sub(k + campo))
                .flat_map(|f| [(f, 0), (f, 1)]).filter(|&(f, t)| buena(m, f, t)).map(|(f, t)| (vecinas(m, f, t), f, t)).max();
            let Some((v, f, forma)) = mejor else { continue };
            let sola = v < 4;
            let x = &m[f..f + FICHA];
            let (d, nombre, camiseta, v) = (base + f as u32, texto(&x[..32], 2).unwrap_or_default(), texto(&x[32..48], 1).unwrap_or_default(), leer(x, forma));
            // El juego tiene varias copias de la misma ficha: van juntas.
            let lista = if sola { &mut *solas } else { &mut *lista };
            if sola && lista.len() >= 1000 { continue }
            match lista.iter_mut().find(|j| j.forma == forma && j.v == v && j.nombre == nombre) {
                Some(j) => if !j.sitios.contains(&d) { j.sitios.push(d) },
                None => lista.push(Jugador { nombre, camiseta, forma, sitios: vec![d], v }),
            }
        }
    }
    salio
}

pub fn pes_buscar(p: &mut dyn Puerta, nombre: &str) -> R<Value> {
    let nombre = nombre.trim();
    if nombre.chars().count() < 3 { return Err("Escribe al menos 3 letras del nombre".into()) }
    if nombre.encode_utf16().any(|c| plano(c) == 0) { return Err("Escribe el nombre solo con letras".into()) }
    let (mut l, mut solas, mut salio) = (vec![], vec![], false);
    for (inicio, n) in p.zonas()? {
        let mut m = Vec::with_capacity(n as usize);
        for (d, k) in trozos(&[(inicio, n)], 0) { m.extend(p.leer(d, k)?) }
        salio |= buscar(&m, inicio, nombre, &mut l, &mut solas);
    }
    // Una ficha sin otras al lado (la de la pantalla de editar) solo se cree si es igual a un jugador ya encontrado.
    for s in solas { if let Some(j) = l.iter_mut().find(|j: &&mut Jugador| j.forma == s.forma && j.v == s.v && j.nombre == s.nombre) { j.sitios.extend(s.sitios) } }
    Ok(json!({ "estado": if !l.is_empty() { "fichas" } else if salio { "nombre" } else { "nada" },
        "lista": l.iter().map(|j| json!({ "nombre": j.nombre, "camiseta": j.camiseta, "forma": j.forma, "sitios": j.sitios, "v": j.v })).collect::<Vec<_>>() }))
}

/// Escribe solo en las fichas que siguen siendo de ese jugador. Devuelve en cuántas.
pub fn pes_cambiar(p: &mut dyn Puerta, v: &Value) -> R<Value> {
    let forma = v["forma"].as_u64().filter(|f| *f < 2).ok_or("Esa ficha está dañada")? as usize;
    let mut cambios = vec![];
    for c in v["cambios"].as_array().into_iter().flatten() {
        match (c["i"].as_u64(), c["v"].as_u64()) {
            (Some(i), Some(x)) if (i as usize) < CUANTAS && (1..100).contains(&x) => cambios.push((i as usize, x as u8)),
            _ => return Err("Cada número va de 1 a 99".into()),
        }
    }
    let mut n = 0;
    for d in v["sitios"].as_array().into_iter().flatten().filter_map(|x| x.as_u64()).map(|x| x as u32) {
        let Ok(mut m) = p.leer(d, FICHA as u32) else { continue };
        if !buena(&m, 0, forma) || texto(&m[..32], 2).as_deref() != v["nombre"].as_str() { continue }
        for &(i, x) in &cambios { poner(&mut m, forma, i, x) }
        p.escribir(&[(d + 48, m[48..82].to_vec())])?;
        n += 1;
    }
    if n == 0 { return Err("Ese jugador ya no está ahí: el juego lo movió. Búscalo otra vez.".into()) }
    Ok(json!({ "cuantos": n }))
}

/// PES en PSP, de 2008 a 2014: los goles del visitante están siempre a esta distancia de los del local, y los dos en esta
/// parte de la memoria (salió de comparar los códigos publicados de once versiones).
const VISITANTE: u32 = 0x2F4;
const DONDE: (u32, u32) = (0x0900_0000, 0x40_0000);
/// Donde cayó en las versiones conocidas.
const VISTOS: [u32; 8] = [0x0911_5D40, 0x0914_8210, 0x0914_9F90, 0x0920_6890, 0x0925_EA60, 0x0926_4260, 0x092B_2360, 0x092B_96D8];

/// Los sitios del marcador (el del local). `antes` = los que quedaban de la vez pasada; con otro marcador quedan menos.
pub fn pes_marcador(p: &mut dyn Puerta, v: &Value) -> R<Value> {
    let gol = |k: &str| v[k].as_u64().filter(|x| *x < 100).map(|x| x as u32).ok_or("Escribe los goles de los dos equipos");
    let (local, visita) = (gol("local")?, gol("visita")?);
    let antes: Option<Vec<u32>> = v["antes"].as_array().map(|l| l.iter().filter_map(|x| x.as_u64().map(|x| x as u32)).collect());
    if antes.is_none() && local + visita == 0 { return Err("Espera a que alguien meta un gol: con 0 a 0 no se distingue".into()) }
    let mut m = Vec::with_capacity(DONDE.1 as usize);
    for (d, k) in trozos(&[DONDE], 0) { m.extend(p.leer(d, k)?) }
    let en = |d: u32| d.checked_sub(DONDE.0).and_then(|i| m.get(i as usize..i as usize + 4)).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let va = |d: &u32| en(*d) == Some(local) && en(*d + VISITANTE) == Some(visita);
    let l: Vec<u32> = match antes { Some(l) => l.into_iter().filter(va).collect(), None => (DONDE.0..DONDE.0 + DONDE.1).step_by(4).filter(va).collect() };
    let seguro: Vec<u32> = l.iter().copied().filter(|d| VISTOS.contains(d)).collect();
    Ok(json!({ "lista": l, "bueno": if seguro.len() == 1 { seguro[0] } else if l.len() == 1 { l[0] } else { 0 } }))
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn marcador() {
        struct Psp(Vec<u8>);
        impl Puerta for Psp {
            fn zonas(&mut self) -> R<Vec<(u32, u32)>> { Ok(vec![(0x0880_0000, self.0.len() as u32)]) }
            fn leer(&mut self, d: u32, n: u32) -> R<Vec<u8>> { let i = (d - 0x0880_0000) as usize; Ok(self.0[i..i + n as usize].to_vec()) }
            fn escribir(&mut self, c: &[(u32, Vec<u8>)]) -> R<()> { for (d, b) in c { let i = (*d - 0x0880_0000) as usize; self.0[i..i + b.len()].copy_from_slice(b) } Ok(()) }
        }
        let mut a = Azar(5);
        let mut p = Psp((0..0x180_0000 / 4).flat_map(|_| a.n(4).to_le_bytes()).collect());
        let pon = |p: &mut Psp, d: u32, l: u32, v: u32| p.escribir(&[(d, l.to_le_bytes().into()), (d + VISITANTE, v.to_le_bytes().into())]).unwrap();
        assert!(pes_marcador(&mut p, &json!({ "local": 0, "visita": 0 })).is_err());
        // Una versión que no se conoce: con un par de goles queda uno solo.
        let d = 0x0922_1230;
        pon(&mut p, d, 1, 0);
        for x in VISTOS { pon(&mut p, x, 9, 9) }
        let mut l = pes_marcador(&mut p, &json!({ "local": 1, "visita": 0 })).unwrap();
        assert!(l["lista"].as_array().unwrap().len() > 100 && l["bueno"] == 0);
        for (g, v) in [(2, 0), (2, 1), (3, 1), (3, 2), (3, 3), (2, 3), (1, 3), (0, 3), (1, 2), (3, 0)] {
            pon(&mut p, d, g, v);
            l = pes_marcador(&mut p, &json!({ "local": g, "visita": v, "antes": l["lista"] })).unwrap();
            for x in 0..0x180_0000u32 / 4 { let k = 0x0880_0000 + x * 4; if k != d && k != d + VISITANTE && !VISTOS.iter().any(|y| k == *y || k == y + VISITANTE) { p.0[x as usize * 4] = a.n(4) as u8 } }
        }
        assert_eq!(l["bueno"], d);
        // Una conocida sale a la primera.
        pon(&mut p, VISTOS[7], 1, 0);
        assert_eq!(pes_marcador(&mut p, &json!({ "local": 1, "visita": 0 })).unwrap()["bueno"], VISTOS[7]);
    }
    use super::*;
    use crate::vivo::Ram;
    struct Azar(u32);
    impl Azar { fn n(&mut self, max: u32) -> u32 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5; self.0 % max } }
    fn tabla(m: &mut [u8], pos: usize, forma: usize, nombres: &[&str], a: &mut Azar) {
        for (i, n) in nombres.iter().enumerate() {
            let x = &mut m[pos + i * FICHA..pos + (i + 1) * FICHA];
            for b in x.iter_mut() { *b = a.n(256) as u8 }
            x[..48].fill(0);
            for (k, c) in n.encode_utf16().enumerate() { x[2 * k..2 * k + 2].copy_from_slice(&c.to_le_bytes()) }
            for (k, c) in n.chars().enumerate().take(15) { x[32 + k] = plano(c as u16).to_ascii_uppercase() }
            for k in 0..CUANTAS { let v = 25 + a.n(75) as u8; poner(x, forma, k, v) }
        }
    }
    #[test]
    fn encuentra_y_cambia() {
        let mut a = Azar(7);
        let mut m: Vec<u8> = (0..4_000_000).map(|_| a.n(256) as u8).collect();
        let l = ["L. Messi", "Falcao", "Cuéllar", "James", "Silva", "Rojas", "De Rojas", "Pérez"];
        tabla(&mut m, 1_000_003, 0, &l, &mut a);
        tabla(&mut m, 3_000_000, 1, &l, &mut a);
        // Una copia igual de la primera tabla y un nombre suelto, sin fichas al lado.
        m.copy_within(1_000_003..1_000_003 + 8 * FICHA, 2_000_000);
        m[500_000..500_010].copy_from_slice(b"M\0e\0s\0s\0i\0");
        // Una copia sola de Falcao, y su nombre muchas veces en los textos.
        m.copy_within(1_000_003 + FICHA..1_000_003 + 2 * FICHA, 700_000);
        for i in 0..900 { m[10_000 + i * 14..10_014 + i * 14].copy_from_slice(b"F\0a\0l\0c\0a\0o\0\0\0") }
        let mut p = Ram(&mut m);
        let r = pes_buscar(&mut p, "falcao").unwrap();
        assert_eq!(r["lista"].as_array().unwrap().iter().map(|j| j["sitios"].as_array().unwrap().len()).max(), Some(3), "{r}");
        for (b, n) in [("messi", 2), ("CUELLAR", 2), ("rojas", 4), ("Falcao", 2)] {
            let r = pes_buscar(&mut p, b).unwrap();
            assert_eq!((r["estado"].as_str().unwrap(), r["lista"].as_array().unwrap().len()), ("fichas", n), "{b}: {r}");
        }
        assert_eq!(pes_buscar(&mut p, "zzzyx").unwrap()["estado"], "nada");
        assert!(pes_buscar(&mut p, "ab").is_err());
        for forma in 0..2usize {
            let r = pes_buscar(&mut p, "messi").unwrap();
            let mut j = r["lista"].as_array().unwrap().iter().find(|j| j["forma"] == forma).unwrap().clone();
            assert_eq!(j["sitios"].as_array().unwrap().len(), 2 - forma);
            let d = j["sitios"][0].as_u64().unwrap() as usize;
            let antes = p.0[d..d + FICHA].to_vec();
            j["cambios"] = json!([{ "i": 0, "v": 99 }, { "i": 24, "v": 50 }]);
            assert_eq!(pes_cambiar(&mut p, &j).unwrap()["cuantos"], 2 - forma);
            let mut va = leer(&antes, forma);
            (va[0], va[24]) = (99, 50);
            assert_eq!(leer(&p.0[d..d + FICHA], forma), va);
            // Lo que no es de esas dos habilidades sigue igual.
            let (mut x, mut y) = (antes, p.0[d..d + FICHA].to_vec());
            for i in [0, 24] { poner(&mut x, forma, i, 0); poner(&mut y, forma, i, 0) }
            assert_eq!(x, y);
            j["cambios"] = json!([{ "i": 0, "v": 100 }]);
            assert!(pes_cambiar(&mut p, &j).is_err());
            j["cambios"] = json!([]);
            j["nombre"] = json!("Otro");
            assert!(pes_cambiar(&mut p, &j).is_err());
        }
    }
}
