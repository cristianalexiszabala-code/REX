//! Partidas de Godot hechas con `store_var`: un u32 con el largo y un Variant detrás.
//! Códigos según el motor (core/variant/variant.h y core/io/marshalls.cpp): Dictionary y
//! Array son 18 y 19 en Godot 3, y 27 y 28 en Godot 4. Un tipo que no esté aquí deja el
//! archivo como «no editable»: no se adivina. Autor: CAZU.

use super::binario::{Cursor, Dato, Tipo, MAX_DATOS};

fn texto(c: &mut Cursor) -> Option<String> {
    let n = c.u32()? as usize;
    let s = String::from_utf8(c.tomar(n)?.to_vec()).ok()?;
    c.tomar((4 - n % 4) % 4)?;
    Some(s)
}

/// Lee un Variant. Devuelve su texto si es texto o número (sirve de nombre como clave).
fn variante(c: &mut Cursor, prof: usize, camino: &mut Vec<String>, datos: &mut Vec<Dato>) -> Option<String> {
    if prof > 64 {
        return None;
    }
    let cabeza = c.u32()?;
    let (tipo, marcas) = (cabeza & 0xFF, cabeza >> 16);
    if cabeza & 0xFF00 != 0 || marcas > 1 || (marcas == 1 && !matches!(tipo, 2 | 3)) {
        return None;
    }
    let numero = match tipo {
        0 => return Some("nada".into()),
        1 => Tipo::Bool(4),
        2 if marcas == 1 => Tipo::I64,
        2 => Tipo::I32,
        3 if marcas == 1 => Tipo::F64,
        3 => Tipo::F32,
        4 | 21 => return texto(c),
        18 | 19 | 27 | 28 => {
            let n = c.u32()? & 0x7FFF_FFFF;
            let diccionario = matches!(tipo, 18 | 27);
            for i in 0..n {
                let nombre = if diccionario {
                    // La clave no se cambia.
                    let antes = datos.len();
                    let k = variante(c, prof + 1, camino, datos)?;
                    datos.truncate(antes);
                    k
                } else {
                    i.to_string()
                };
                camino.push(nombre);
                variante(c, prof + 1, camino, datos)?;
                camino.pop();
            }
            return Some(String::new());
        }
        _ => return None,
    };
    let pos = c.p;
    c.tomar(numero.ancho())?;
    let valor = numero.leer(c.b, pos);
    if let Some(v) = valor {
        if datos.len() < MAX_DATOS {
            let nombre = if camino.is_empty() { vec!["Valor".into()] } else { camino.clone() };
            datos.push(Dato { pos, tipo: numero, nombre });
        }
        return Some(v.to_string());
    }
    Some(String::new())
}

pub fn leer(b: &[u8]) -> Option<Vec<Dato>> {
    let mut c = Cursor { b, p: 0 };
    let mut datos = Vec::new();
    let mut n = 0;
    while c.p < b.len() {
        let largo = c.u32()? as usize;
        let fin = c.p.checked_add(largo)?;
        if largo < 4 || largo % 4 != 0 || fin > b.len() {
            return None;
        }
        n += 1;
        let antes = datos.len();
        // Varios store_var seguidos: se numeran para distinguirlos.
        let solo = n == 1 && fin == b.len();
        let mut camino = if solo { Vec::new() } else { vec![format!("Bloque {n}")] };
        variante(&mut c, 0, &mut camino, &mut datos)?;
        if c.p != fin {
            datos.truncate(antes);
            return None;
        }
    }
    (!datos.is_empty()).then_some(datos)
}

#[cfg(test)]
pub mod pruebas {
    use super::*;

    fn u(x: u32) -> Vec<u8> {
        x.to_le_bytes().to_vec()
    }
    fn s(t: &str) -> Vec<u8> {
        let mut v = [u(4), u(t.len() as u32), t.as_bytes().to_vec()].concat();
        v.resize(v.len() + (4 - t.len() % 4) % 4, 0);
        v
    }

    /// Godot 4: {"oro": 500, "vida": 7.5, "vivo": true, "items": [3, 9999999999]}
    pub fn ejemplo() -> Vec<u8> {
        let v = [
            u(27), u(4),
            s("oro"), u(2), u(500),
            s("vida"), u(3 | 1 << 16), 7.5f64.to_le_bytes().to_vec(),
            s("vivo"), u(1), u(1),
            s("items"), u(28), u(2), u(2), u(3), u(2 | 1 << 16), 9_999_999_999i64.to_le_bytes().to_vec(),
        ]
        .concat();
        [u(v.len() as u32), v].concat()
    }

    #[test]
    fn lee_y_cambia_en_su_sitio() {
        let b = ejemplo();
        let d = leer(&b).unwrap();
        let v: Vec<String> = d.iter().map(|d| format!("{}={}", d.nombre.join(" › "), d.tipo.leer(&b, d.pos).unwrap())).collect();
        assert_eq!(v, ["oro=500", "vida=7.5", "vivo=1", "items › 0=3", "items › 1=9999999999"]);
        super::super::binario::probar(&b, leer);
        // dos store_var seguidos
        assert_eq!(leer(&[b.clone(), b.clone()].concat()).unwrap()[5].nombre, ["Bloque 2", "oro"]);
        // un tipo desconocido (Vector2) no se adivina
        let raro = [u(12), u(5), u(0), u(0)].concat();
        assert!(leer(&raro).is_none());
    }
}
