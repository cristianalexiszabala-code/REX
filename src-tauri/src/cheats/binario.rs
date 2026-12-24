//! Lo común de las partidas binarias (gvas.rs, godot_var.rs, nrbf.rs): cada número se
//! cambia EN SU SITIO, con el mismo largo, así el resto del archivo queda byte por byte.
//! Todo lo que se lee se comprueba: un archivo cortado o raro nunca hace caer REX. Autor: CAZU.

/// Tope de números que se recogen de un archivo.
pub const MAX_DATOS: usize = 30_000;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tipo {
    /// Sí/no de 1 o de 4 bytes.
    Bool(usize),
    I8,
    U8,
    I16,
    U16,
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
}

#[derive(Clone, Debug)]
pub struct Dato {
    pub pos: usize,
    pub tipo: Tipo,
    /// Camino hasta el dato: ["Jugador", "Dinero"].
    pub nombre: Vec<String>,
}

impl Tipo {
    pub fn ancho(self) -> usize {
        match self {
            Tipo::Bool(n) => n,
            Tipo::I8 | Tipo::U8 => 1,
            Tipo::I16 | Tipo::U16 => 2,
            Tipo::I32 | Tipo::U32 | Tipo::F32 => 4,
            Tipo::I64 | Tipo::U64 | Tipo::F64 => 8,
        }
    }

    pub fn entero(self) -> bool {
        !matches!(self, Tipo::F32 | Tipo::F64)
    }

    /// Lo que cabe (los de 8 bytes, hasta donde un número de la interfaz es exacto).
    pub fn limites(self) -> (f64, f64) {
        const EXACTO: f64 = 9_007_199_254_740_992.0;
        match self {
            Tipo::Bool(_) => (0.0, 1.0),
            Tipo::I8 => (i8::MIN as f64, i8::MAX as f64),
            Tipo::U8 => (0.0, u8::MAX as f64),
            Tipo::I16 => (i16::MIN as f64, i16::MAX as f64),
            Tipo::U16 => (0.0, u16::MAX as f64),
            Tipo::I32 => (i32::MIN as f64, i32::MAX as f64),
            Tipo::U32 => (0.0, u32::MAX as f64),
            Tipo::I64 => (-EXACTO, EXACTO),
            Tipo::U64 => (0.0, EXACTO),
            Tipo::F32 => (f32::MIN as f64, f32::MAX as f64),
            Tipo::F64 => (f64::MIN, f64::MAX),
        }
    }

    pub fn leer(self, b: &[u8], pos: usize) -> Option<f64> {
        let x = b.get(pos..pos.checked_add(self.ancho())?)?;
        let mut v = [0u8; 8];
        v[..x.len()].copy_from_slice(x);
        let u = u64::from_le_bytes(v);
        let n = match self {
            Tipo::Bool(_) => (u != 0) as u8 as f64,
            Tipo::I8 => u as u8 as i8 as f64,
            Tipo::I16 => u as u16 as i16 as f64,
            Tipo::I32 => u as u32 as i32 as f64,
            Tipo::I64 => u as i64 as f64,
            Tipo::U8 | Tipo::U16 | Tipo::U32 | Tipo::U64 => u as f64,
            Tipo::F32 => f32::from_bits(u as u32) as f64,
            Tipo::F64 => f64::from_bits(u),
        };
        n.is_finite().then_some(n)
    }

    /// Escribe `n` (recortado a lo que cabe) sin mover nada más.
    pub fn escribir(self, b: &mut [u8], pos: usize, n: f64) -> Option<()> {
        if !n.is_finite() {
            return None;
        }
        let (min, max) = self.limites();
        let n = n.clamp(min, max);
        let u = match self {
            Tipo::Bool(_) => (n != 0.0) as u64,
            Tipo::F32 => (n as f32).to_bits() as u64,
            Tipo::F64 => n.to_bits(),
            Tipo::U64 => n.round() as u64,
            _ => n.round() as i64 as u64,
        };
        let w = self.ancho();
        b.get_mut(pos..pos.checked_add(w)?)?.copy_from_slice(&u.to_le_bytes()[..w]);
        Some(())
    }
}

/// Lector con los límites comprobados en cada paso.
pub struct Cursor<'a> {
    pub b: &'a [u8],
    pub p: usize,
}

impl<'a> Cursor<'a> {
    pub fn tomar(&mut self, n: usize) -> Option<&'a [u8]> {
        let fin = self.p.checked_add(n)?;
        let x = self.b.get(self.p..fin)?;
        self.p = fin;
        Some(x)
    }
    pub fn u8(&mut self) -> Option<u8> {
        Some(self.tomar(1)?[0])
    }
    pub fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes(self.tomar(2)?.try_into().ok()?))
    }
    pub fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.tomar(4)?.try_into().ok()?))
    }
    pub fn i32(&mut self) -> Option<i32> {
        Some(self.u32()? as i32)
    }
}

/// Para las pruebas: cambia cada dato y mira que solo cambien sus bytes; y corta el
/// archivo en cada posición (no puede haber un panic).
#[cfg(test)]
pub fn probar(bytes: &[u8], leer: fn(&[u8]) -> Option<Vec<Dato>>) {
    for d in leer(bytes).unwrap() {
        let mut b = bytes.to_vec();
        let nuevo = if d.tipo.leer(bytes, d.pos) == Some(1.0) { 0.0 } else { 1.0 };
        d.tipo.escribir(&mut b, d.pos, nuevo).unwrap();
        assert_eq!(d.tipo.leer(&b, d.pos), Some(nuevo), "{:?}", d.nombre);
        let fin = d.pos + d.tipo.ancho();
        assert!(b[..d.pos] == bytes[..d.pos] && b[fin..] == bytes[fin..]);
    }
    for n in 0..bytes.len() {
        let _ = leer(&bytes[..n]);
    }
    for i in 0..bytes.len() {
        let mut b = bytes.to_vec();
        b[i] = 0xFF;
        let _ = leer(&b);
    }
}
