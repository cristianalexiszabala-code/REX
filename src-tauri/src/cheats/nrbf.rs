//! Partidas hechas con BinaryFormatter de .NET (formato MS-NRBF), muy usado en juegos Unity.
//! Se recorre registro por registro y solo se anotan los números; cambiarlos no mueve nada.
//! Un registro que no esté aquí deja el archivo como «no editable». Autor: CAZU.

use super::binario::{Cursor, Dato, Tipo, MAX_DATOS};
use std::collections::HashMap;
use std::rc::Rc;

pub const CABECERA: &[u8] = &[0, 1, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF];

#[derive(Clone, Copy)]
enum Miembro {
    Primitivo(u8),
    Registro,
}

struct Clase {
    nombre: String,
    miembros: Vec<(String, Miembro)>,
}

struct Lector<'a> {
    c: Cursor<'a>,
    clases: HashMap<i32, Rc<Clase>>,
    datos: Vec<Dato>,
    fin: bool,
}

/// Texto con el largo delante en bloques de 7 bits.
fn texto(c: &mut Cursor) -> Option<String> {
    let mut n = 0usize;
    for i in 0..5 {
        let x = c.u8()?;
        n |= ((x & 0x7F) as usize) << (7 * i);
        if x & 0x80 == 0 {
            return Some(String::from_utf8_lossy(c.tomar(n)?).into_owned());
        }
    }
    None
}

/// «Juego.Datos+Jugador» → «Jugador»; las listas genéricas pierden lo de después de `.
fn nombre_clase(s: &str) -> String {
    let s = s.split(['`', '[']).next().unwrap_or(s);
    s.rsplit(['.', '+']).next().unwrap_or(s).to_string()
}

/// «<Oro>k__BackingField» → «Oro».
fn nombre_campo(s: &str) -> String {
    s.strip_prefix('<').and_then(|x| x.split_once('>')).map_or(s, |x| x.0).to_string()
}

impl Lector<'_> {
    fn primitivo(&mut self, t: u8, nombre: impl FnOnce() -> Vec<String>) -> Option<()> {
        let (ancho, tipo) = match t {
            1 => (1, Some(Tipo::Bool(1))),
            2 => (1, Some(Tipo::U8)),
            7 => (2, Some(Tipo::I16)),
            8 => (4, Some(Tipo::I32)),
            9 => (8, Some(Tipo::I64)),
            11 => (4, Some(Tipo::F32)),
            6 => (8, Some(Tipo::F64)),
            10 => (1, Some(Tipo::I8)),
            14 => (2, Some(Tipo::U16)),
            15 => (4, Some(Tipo::U32)),
            16 => (8, Some(Tipo::U64)),
            // Fechas y duraciones: no se tocan.
            12 | 13 => (8, None),
            // Un Char ocupa lo que ocupe en UTF-8.
            3 => {
                let x = *self.c.b.get(self.c.p)?;
                (if x < 0x80 { 1 } else if x < 0xE0 { 2 } else if x < 0xF0 { 3 } else { 4 }, None)
            }
            5 | 18 => return texto(&mut self.c).map(|_| ()),
            _ => return None,
        };
        let pos = self.c.p;
        self.c.tomar(ancho)?;
        if let Some(tipo) = tipo {
            if self.datos.len() < MAX_DATOS && tipo.leer(self.c.b, pos).is_some() {
                self.datos.push(Dato { pos, tipo, nombre: nombre() });
            }
        }
        Some(())
    }

    /// Lo que sigue al tipo de un miembro: Ok(None) si no lleva nada.
    fn detalle(&mut self, t: u8) -> Option<Miembro> {
        match t {
            0 => return Some(Miembro::Primitivo(self.c.u8()?)),
            1 | 2 | 5 | 6 => {}
            3 => {
                texto(&mut self.c)?;
            }
            4 => {
                texto(&mut self.c)?;
                self.c.i32()?;
            }
            7 => {
                self.c.u8()?;
            }
            _ => return None,
        }
        Some(Miembro::Registro)
    }

    fn valores(&mut self, clase: &Clase, prof: usize) -> Option<()> {
        for (campo, m) in &clase.miembros {
            match m {
                Miembro::Primitivo(t) => self.primitivo(*t, || vec![clase.nombre.clone(), campo.clone()])?,
                Miembro::Registro => self.elementos(1, prof)?,
            }
        }
        Some(())
    }

    /// Lee registros hasta cubrir `n` huecos (un «varios nulos» cubre muchos).
    fn elementos(&mut self, n: i64, prof: usize) -> Option<()> {
        let mut hechos = 0;
        while hechos < n {
            hechos += self.registro(prof + 1)?;
            if self.fin {
                return None;
            }
        }
        Some(())
    }

    /// Lee un registro y dice cuántos huecos llena.
    fn registro(&mut self, prof: usize) -> Option<i64> {
        if prof > 64 {
            return None;
        }
        let tipo = self.c.u8()?;
        match tipo {
            1 => {
                self.c.i32()?;
                let meta = self.c.i32()?;
                let clase = self.clases.get(&meta)?.clone();
                self.valores(&clase, prof)?;
            }
            4 | 5 => {
                let id = self.c.i32()?;
                let nombre = nombre_clase(&texto(&mut self.c)?);
                let n = self.c.u32()? as usize;
                // Cada miembro ocupa al menos un byte: un número enorme es un archivo roto.
                if n > self.c.b.len() - self.c.p {
                    return None;
                }
                let mut campos = Vec::new();
                for _ in 0..n {
                    campos.push(nombre_campo(&texto(&mut self.c)?));
                }
                let mut tipos = Vec::new();
                for _ in 0..n {
                    tipos.push(self.c.u8()?);
                }
                let mut miembros = Vec::new();
                for (campo, t) in campos.into_iter().zip(tipos) {
                    miembros.push((campo, self.detalle(t)?));
                }
                if tipo == 5 {
                    self.c.i32()?; // biblioteca
                }
                let clase = Rc::new(Clase { nombre, miembros });
                self.clases.insert(id, clase.clone());
                self.valores(&clase, prof)?;
            }
            6 => {
                self.c.i32()?;
                texto(&mut self.c)?;
            }
            7 => {
                let id = self.c.i32()?;
                let forma = self.c.u8()?;
                let rango = self.c.i32()?;
                if !(1..=32).contains(&rango) || forma > 5 {
                    return None;
                }
                let mut total = 1i64;
                for _ in 0..rango {
                    let l = self.c.i32()?;
                    total = total.checked_mul(i64::from(l)).filter(|_| l >= 0)?;
                }
                if forma >= 3 {
                    self.c.tomar(rango as usize * 4)?;
                }
                let t = self.c.u8()?;
                let m = self.detalle(t)?;
                self.lista(id, total, m, prof)?;
            }
            8 => {
                let t = self.c.u8()?;
                self.primitivo(t, || vec!["Valor".into()])?;
            }
            9 => {
                self.c.i32()?;
            }
            10 => {}
            11 => self.fin = true,
            12 => {
                self.c.i32()?;
                texto(&mut self.c)?;
                return Some(0);
            }
            13 => return Some(i64::from(self.c.u8()?)),
            14 => return Some(i64::from(self.c.i32()?)).filter(|n| *n > 0),
            15 => {
                let id = self.c.i32()?;
                let n = i64::from(self.c.i32()?);
                let t = self.c.u8()?;
                self.lista(id, n, Miembro::Primitivo(t), prof)?;
            }
            16 | 17 => {
                self.c.i32()?;
                let n = i64::from(self.c.i32()?);
                if n < 0 {
                    return None;
                }
                self.elementos(n, prof)?;
            }
            _ => return None,
        }
        Some(1)
    }

    fn lista(&mut self, id: i32, n: i64, m: Miembro, prof: usize) -> Option<()> {
        match m {
            // 17 = nulo: no ocupa nada y con un largo enorme no acabaría nunca.
            Miembro::Primitivo(t) if n >= 0 && t != 17 => {
                for i in 0..n {
                    self.primitivo(t, || vec![format!("Lista {id}"), i.to_string()])?;
                }
                Some(())
            }
            Miembro::Registro if n >= 0 => self.elementos(n, prof),
            _ => None,
        }
    }
}

pub fn leer(b: &[u8]) -> Option<Vec<Dato>> {
    if !b.starts_with(CABECERA) {
        return None;
    }
    // Cabecera: tipo 0 + raíz, cabecera, versión mayor y menor (17 bytes).
    let mut l = Lector { c: Cursor { b, p: 0 }, clases: HashMap::new(), datos: Vec::new(), fin: false };
    l.c.tomar(17)?;
    while !l.fin {
        l.registro(0)?;
    }
    (!l.datos.is_empty()).then_some(l.datos)
}

#[cfg(test)]
pub mod pruebas {
    use super::*;

    fn i(x: i32) -> Vec<u8> {
        x.to_le_bytes().to_vec()
    }
    fn s(t: &str) -> Vec<u8> {
        [vec![t.len() as u8], t.as_bytes().to_vec()].concat()
    }

    pub fn ejemplo() -> Vec<u8> {
        [
            CABECERA.to_vec(), i(1), i(0),
            vec![12], i(2), s("Assembly-CSharp"),
            // class Juego.Save { int <Oro>; float vida; bool vivo; string nombre; int[] cosas; Save2 otro; long xp }
            vec![5], i(1), s("Juego.Save"), i(7),
            s("<Oro>k__BackingField"), s("vida"), s("vivo"), s("nombre"), s("cosas"), s("vacios"), s("xp"),
            vec![0, 0, 0, 1, 7, 2, 0],
            vec![8, 11, 1], vec![8], vec![9], i(2),
            i(500), 75.5f32.to_le_bytes().to_vec(), vec![1],
            vec![6], i(3), s("Ana"),
            vec![9], i(4),
            vec![16], i(5), i(300), vec![13, 200], vec![14], i(100),
            123456789012i64.to_le_bytes().to_vec(),
            vec![15], i(4), i(3), vec![8], i(1), i(2), i(3),
            vec![1], i(6), i(1),
            i(9), 1.0f32.to_le_bytes().to_vec(), vec![0], vec![10], vec![10], vec![10], 4i64.to_le_bytes().to_vec(),
            vec![11],
        ]
        .concat()
    }

    #[test]
    fn lee_y_cambia_en_su_sitio() {
        let b = ejemplo();
        let d = leer(&b).unwrap();
        let v: Vec<String> = d.iter().map(|d| format!("{}={}", d.nombre.join(" › "), d.tipo.leer(&b, d.pos).unwrap())).collect();
        assert_eq!(
            v,
            ["Save › Oro=500", "Save › vida=75.5", "Save › vivo=1", "Save › xp=123456789012", "Lista 4 › 0=1", "Lista 4 › 1=2", "Lista 4 › 2=3", "Save › Oro=9", "Save › vida=1", "Save › vivo=0", "Save › xp=4"]
        );
        super::super::binario::probar(&b, leer);
    }
}
