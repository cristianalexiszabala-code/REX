//! Partidas de Godot hechas con `store_var`: un u32 con el largo y un Variant detrás.
//! Códigos según el motor (core/variant/variant.h y core/io/marshalls.cpp): Dictionary y
//! Array son 18 y 19 en Godot 3, y 27 y 28 en Godot 4. Un tipo que no esté aquí deja el
//! archivo como «no editable»: no se adivina. Posiciones, colores y demás se saltan con su
//! largo, que depende de la versión: la dice el diccionario o la lista de fuera. Autor: CAZU.

use super::binario::{Cursor, Dato, Tipo, MAX_DATOS};

fn texto(c: &mut Cursor) -> Option<String> {
    let n = c.u32()? as usize;
    let s = String::from_utf8(c.tomar(n)?.to_vec()).ok()?;
    c.tomar((4 - n % 4) % 4)?;
    Some(s)
}

/// Bytes de los tipos de largo fijo (vectores, colores, matrices…) en cada versión.
fn largo_fijo(tipo: u32, v4: bool) -> Option<usize> {
    const G3: [usize; 10] = [8, 16, 12, 24, 16, 16, 24, 36, 48, 16];
    const G4: [usize; 16] = [8, 8, 16, 16, 12, 12, 24, 16, 16, 16, 16, 24, 36, 48, 64, 16];
    (tipo as usize).checked_sub(5).and_then(|i| if v4 { G4.get(i) } else { G3.get(i) }).copied()
}

/// Listas compactas (PoolIntArray, PackedFloat32Array…): el tipo de cada número, o los
/// bytes por elemento si no se editan. Los códigos van seguidos, desde 20 (v3) o 29 (v4).
enum Compacta {
    Numeros(Tipo),
    Textos,
    Saltar(usize),
}

fn compacta(tipo: u32, v4: bool) -> Option<Compacta> {
    use Compacta::*;
    Some(match (v4, tipo) {
        (false, 20) | (true, 29) => Saltar(1),
        (false, 21) | (true, 30) => Numeros(Tipo::I32),
        (true, 31) => Numeros(Tipo::I64),
        (false, 22) | (true, 32) => Numeros(Tipo::F32),
        (true, 33) => Numeros(Tipo::F64),
        (false, 23) | (true, 34) => Textos,
        (false, 24) | (true, 35) => Saltar(8),
        (false, 25) | (true, 36) => Saltar(12),
        (false, 26) | (true, 37 | 38) => Saltar(16),
        _ => return None,
    })
}

/// Más larga que esto es un mapa o una imagen, no cosas del jugador.
const MAX_LISTA: usize = 2000;

fn lista_compacta(c: &mut Cursor, clase: Compacta, camino: &[String], datos: &mut Vec<Dato>) -> Option<()> {
    let n = c.u32()? as usize;
    let tipo = match clase {
        Compacta::Textos => {
            for _ in 0..n {
                texto(c)?;
            }
            return Some(());
        }
        Compacta::Saltar(ancho) => {
            let total = n.checked_mul(ancho)?;
            c.tomar(total.checked_add((4 - total % 4) % 4)?)?;
            return Some(());
        }
        Compacta::Numeros(t) => t,
    };
    let ini = c.p;
    c.tomar(n.checked_mul(tipo.ancho())?)?;
    if n <= MAX_LISTA {
        for i in 0..n {
            let pos = ini + i * tipo.ancho();
            if datos.len() < MAX_DATOS && tipo.leer(c.b, pos).is_some() {
                let mut nombre = camino.to_vec();
                nombre.push(i.to_string());
                datos.push(Dato { pos, tipo, nombre });
            }
        }
    }
    Some(())
}

/// Lee un Variant. Devuelve su texto si es texto o número (sirve de nombre como clave).
fn variante(c: &mut Cursor, v4: bool, prof: usize, camino: &mut Vec<String>, datos: &mut Vec<Dato>) -> Option<String> {
    if prof > 64 {
        return None;
    }
    let cabeza = c.u32()?;
    let (tipo, marcas) = (cabeza & 0xFF, cabeza >> 16);
    // Godot 4: Array[int] y Dictionary[String, int] dicen en la cabeza de qué son.
    let con_tipo = v4 && ((tipo == 28 && marcas <= 3) || (tipo == 27 && marcas <= 15));
    if cabeza & 0xFF00 != 0 || (marcas > 1 && !con_tipo) || (marcas != 0 && !matches!(tipo, 2 | 3) && !con_tipo) {
        return None;
    }
    let numero = match tipo {
        0 => return Some("nada".into()),
        1 => Tipo::Bool(4),
        2 if marcas == 1 => Tipo::I64,
        2 => Tipo::I32,
        3 if marcas == 1 => Tipo::F64,
        3 => Tipo::F32,
        4 => return texto(c),
        21 if v4 => return texto(c),
        15 | 22 if (tipo == 22) == v4 => {
            // NodePath: cuántos nombres y subnombres, marcas y los textos.
            let (n, sub) = (c.u32()?, c.u32()?);
            c.u32()?;
            if n & 0x8000_0000 == 0 {
                return None;
            }
            for _ in 0..(n & 0x7FFF_FFFF).checked_add(sub)? {
                texto(c)?;
            }
            return Some(String::new());
        }
        t if largo_fijo(t, v4).is_some() => {
            c.tomar(largo_fijo(t, v4)?)?;
            return Some(String::new());
        }
        18 | 19 | 27 | 28 if (tipo >= 27) == v4 => {
            // 1 = tipo del motor (un número); 2 y 3 = clase o script (un texto).
            for clase in [marcas & 3, marcas >> 2] {
                match clase {
                    0 => {}
                    1 => drop(c.u32()?),
                    _ => drop(texto(c)?),
                }
            }
            let n = c.u32()? & 0x7FFF_FFFF;
            let diccionario = matches!(tipo, 18 | 27);
            for i in 0..n {
                let nombre = if diccionario {
                    // La clave no se cambia.
                    let antes = datos.len();
                    let k = variante(c, v4, prof + 1, camino, datos)?;
                    datos.truncate(antes);
                    k
                } else {
                    i.to_string()
                };
                camino.push(nombre);
                variante(c, v4, prof + 1, camino, datos)?;
                camino.pop();
            }
            return Some(String::new());
        }
        t => {
            lista_compacta(c, compacta(t, v4)?, camino, datos)?;
            return Some(String::new());
        }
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
        let v4 = b.get(c.p).is_some_and(|t| *t >= 27);
        variante(&mut c, v4, 0, &mut camino, &mut datos)?;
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
        // una posición (Vector3: 7 en Godot 3, 9 en Godot 4) se salta y no estorba
        for (dic, vec) in [(18, 7), (27, 9)] {
            let v = [u(dic), u(2), s("pos"), u(vec), u(1), u(2), u(3), s("oro"), u(2), u(8)].concat();
            let d = leer(&[u(v.len() as u32), v].concat()).unwrap();
            assert_eq!((d.len(), d[0].nombre.join("")), (1, "oro".to_string()));
        }
        // un tipo desconocido (Object) no se adivina
        let raro = [u(12), u(24), u(0), u(0)].concat();
        assert!(leer(&raro).is_none());
    }

    /// Guardadas por Godot 3.6 y 4.3 de verdad, con casi todos los tipos de cada versión.
    #[test]
    fn partidas_reales() {
        let tres: &[u8] = include_bytes!("pruebas_godot/godot3.dat");
        let cuatro: &[u8] = include_bytes!("pruebas_godot/godot4.dat");
        for (b, cuantos) in [(tres, 11), (cuatro, 16)] {
            let d = leer(b).unwrap();
            assert_eq!(d.len(), cuantos);
            let v = |n: &str| d.iter().find(|x| x.nombre.join("/") == n).and_then(|x| x.tipo.leer(b, x.pos));
            assert_eq!((v("oro"), v("t/1"), v("f/1"), v("fin")), (Some(500.0), Some(2.0), Some(2.5), Some(77.0)));
        }
    }
}
