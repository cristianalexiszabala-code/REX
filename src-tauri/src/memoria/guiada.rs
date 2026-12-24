//! Búsqueda guiada: el usuario solo escribe el número que ve en pantalla.
//! REX lo busca a la vez en todas las formas en que los motores guardan números,
//! para que no tenga que adivinar «entero», «decimal»…:
//! - entero de 4 y 8 bytes y decimal de 4 y 8 bytes (Unity, Unreal, Wolf RPG, AliceSoft, RPG Maker 2000/2003…)
//! - número pequeño de JavaScript (V8 «Smi»): RPG Maker MV/MZ y otros juegos NW.js/Electron.
//!   Con compresión de punteros es `n·2` en 4 bytes; sin ella `n<<32` en 8 bytes.
//! - número de Ruby (`2n+1`): RPG Maker XP/VX/VX Ace.
//!
//! Así el «Busca el 500 que ves» funciona en todos lados. Autor: CAZU.

use super::scan::{read_value, write_value, Filter, Memory, Scanner, Value, ValueType};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Codif {
    Entero,
    EnteroGrande,
    Decimal,
    DecimalDoble,
    JsPequeno,
    JsPequeno64,
    Ruby,
}

impl Codif {
    pub const TODAS: [Codif; 7] = [Codif::Entero, Codif::EnteroGrande, Codif::Decimal, Codif::DecimalDoble, Codif::JsPequeno, Codif::JsPequeno64, Codif::Ruby];

    pub fn tipo(self) -> ValueType {
        match self {
            Codif::Entero | Codif::JsPequeno | Codif::Ruby => ValueType::I32,
            Codif::Decimal => ValueType::F32,
            Codif::EnteroGrande | Codif::JsPequeno64 => ValueType::I64,
            Codif::DecimalDoble => ValueType::F64,
        }
    }

    /// Nombre claro para la interfaz.
    pub fn nombre(self) -> &'static str {
        match self {
            Codif::Entero => "número entero",
            Codif::EnteroGrande => "entero grande",
            Codif::Decimal => "decimal",
            Codif::DecimalDoble => "decimal doble",
            Codif::JsPequeno | Codif::JsPequeno64 => "número de JavaScript (RPG Maker MV/MZ)",
            Codif::Ruby => "número de Ruby (RPG Maker VX Ace)",
        }
    }

    /// Lo que hay en memoria → el número que se ve en el juego.
    pub fn leer(self, v: Value) -> Option<f64> {
        Some(match (self, v) {
            (Codif::Entero, Value::I32(x)) => x as f64,
            (Codif::JsPequeno, Value::I32(x)) if x & 1 == 0 => (x >> 1) as f64,
            (Codif::Ruby, Value::I32(x)) if x & 1 == 1 => (x >> 1) as f64,
            (Codif::EnteroGrande, Value::I64(x)) => x as f64,
            (Codif::JsPequeno64, Value::I64(x)) if x & 0xFFFF_FFFF == 0 => (x >> 32) as f64,
            (Codif::Decimal, Value::F32(x)) if x.is_finite() => x as f64,
            (Codif::DecimalDoble, Value::F64(x)) if x.is_finite() => x,
            _ => return None,
        })
    }

    /// El número del juego → lo que hay que escribir en memoria.
    pub fn escribir(self, n: f64) -> Value {
        // Estas formas pierden un bit: un número más grande daría la vuelta y saldría negativo.
        let corto = n.clamp(-((1 << 30) as f64), ((1 << 30) - 1) as f64) as i32;
        match self {
            Codif::Entero => Value::I32(n as i32),
            Codif::JsPequeno => Value::I32(corto * 2),
            Codif::Ruby => Value::I32(corto * 2 | 1),
            Codif::EnteroGrande => Value::I64(n as i64),
            Codif::JsPequeno64 => Value::I64((n as i32 as i64) << 32),
            Codif::Decimal => Value::F32(n as f32),
            Codif::DecimalDoble => Value::F64(n),
        }
    }

    /// Lo que cabe en esta forma. Fuera de esto se recorta: un número nunca «da la vuelta».
    pub fn limites(self) -> (f64, f64) {
        match self {
            Codif::Entero => (i32::MIN as f64, i32::MAX as f64),
            // Estas formas pierden un bit.
            Codif::JsPequeno | Codif::Ruby => (-((1u32 << 30) as f64), ((1u32 << 30) - 1) as f64),
            Codif::JsPequeno64 => (i32::MIN as f64, i32::MAX as f64),
            // Los mayores i64 no caben exactos en un f64; se deja un margen.
            Codif::EnteroGrande => (-9.0e18, 9.0e18),
            Codif::Decimal => (f32::MIN as f64, f32::MAX as f64),
            Codif::DecimalDoble => (f64::MIN, f64::MAX),
        }
    }

    fn igual(self, visto: f64, buscado: f64) -> bool {
        match self {
            // La vida puede ser 12,7 en memoria y verse «12» o «13» en pantalla (igual que en scan.rs).
            Codif::Decimal | Codif::DecimalDoble => (visto - buscado).abs() < 0.01 || (buscado.fract() == 0.0 && (visto.trunc() == buscado || visto.round() == buscado)),
            _ => visto == buscado.trunc(),
        }
    }
}

/// Cómo envuelve el motor sus números en memoria. Sirve para descartar números sueltos
/// que no son del juego (quedan muchos menos resultados).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Molde {
    /// Sin envoltura conocida: vale cualquier número.
    #[default]
    Libre,
    /// Godot 3/4 (GDScript): `Variant` = tipo (4 bytes, 2 = entero, 3 = decimal) + relleno + valor de 8 bytes.
    Godot,
    /// GameMaker (GML): `RValue` = valor de 8 bytes + banderas (4) + tipo (4; 0 = decimal, 7 = entero, 10 = entero grande).
    GameMaker,
}

impl Molde {
    /// ¿El número en `buf[i..]` con forma `c` está dentro de la envoltura del motor?
    pub fn encaja(self, buf: &[u8], i: usize, c: Codif) -> bool {
        let u32_en = |k: usize| buf.get(k..k + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]));
        match self {
            Molde::Libre => true,
            Molde::Godot => {
                let tipo = match c {
                    Codif::EnteroGrande => 2,
                    Codif::DecimalDoble => 3,
                    _ => return false,
                };
                i >= 8 && u32_en(i - 8) == Some(tipo)
            }
            Molde::GameMaker => {
                let tipo = match c {
                    Codif::DecimalDoble => 0,
                    Codif::Entero => 7,
                    Codif::EnteroGrande => 10,
                    _ => return false,
                };
                u32_en(i + 12).map(|k| k & 0x00FF_FFFF) == Some(tipo)
            }
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Pista {
    pub dir: u64,
    pub codif: Codif,
    pub numero: f64,
    /// En memoria hay `lo que se ve × escala` (1 = tal cual; 100 = en centavos; 0,01 = porcentaje 0..1).
    pub escala: f64,
}

impl Pista {
    /// Lo que hay en memoria → lo que se ve en el juego.
    pub fn leer(&self, v: Value) -> Option<f64> {
        let x = self.codif.leer(v)?;
        Some(if self.escala == 1.0 { x } else { (x / self.escala * 1e6).round() / 1e6 })
    }

    /// ¿Lo que se ve (`visto`) es el número buscado?
    fn igual(&self, visto: f64, buscado: f64) -> bool {
        if self.escala == 1.0 {
            return self.codif.igual(visto, buscado);
        }
        let (crudo, quiero) = (visto * self.escala, buscado * self.escala);
        if matches!(self.codif, Codif::Decimal | Codif::DecimalDoble) {
            (crudo - quiero).abs() <= (self.escala * 0.5).min(0.5)
        } else {
            (crudo - quiero).abs() < 0.5
        }
    }

    /// Lo que se quiere ver → lo que hay que escribir, recortado a lo que cabe.
    /// El bool dice si hubo que recortar.
    pub fn escribir(&self, n: f64) -> (Value, bool) {
        let mut x = n * self.escala;
        if self.escala != 1.0 && !matches!(self.codif, Codif::Decimal | Codif::DecimalDoble) {
            x = x.round();
        }
        let (min, max) = self.codif.limites();
        (self.codif.escribir(x.clamp(min, max)), x < min || x > max)
    }
}

#[derive(Default)]
pub struct Guiada {
    pub pistas: Vec<Pista>,
    /// Las pistas de antes del último filtro (un solo paso atrás).
    antes: Option<Vec<Pista>>,
    /// «No sé el número»: se comparan copias de la memoria hasta que quedan pocas.
    pub barra: Option<(Scanner, Codif)>,
    molde: Molde,
    /// Lo que había en cada dirección antes de cambiarla («↺ Como estaba»).
    pub originales: Vec<(u64, Value)>,
}

const BLOQUE: usize = 1 << 20;
const TOPE: usize = 3_000_000;
/// Con «no sé el número», al quedar estas o menos se pasa a pistas con forma.
const TOPE_BARRA: usize = 200_000;
const BLOQUE_FILTRO: u64 = 64 * 1024;

impl Guiada {
    /// Primera búsqueda: todas las formas a la vez, en una sola pasada por la memoria.
    pub fn buscar(mem: &dyn Memory, n: f64, avance: impl FnMut(u64, u64)) -> Guiada {
        Self::buscar_en(mem, n, &Codif::TODAS, Molde::Libre, avance)
    }

    /// Igual, pero solo con las formas y el molde del motor (paquetes.rs): menos resultados.
    pub fn buscar_en(mem: &dyn Memory, n: f64, formas: &[Codif], molde: Molde, avance: impl FnMut(u64, u64)) -> Guiada {
        let v: Vec<(Codif, f64)> = formas.iter().map(|&c| (c, 1.0)).collect();
        Self::buscar_variantes(mem, n, &v, molde, avance)
    }

    /// Números «escondidos»: en centavos (×100), ×10, ×1000 o como porcentaje 0..1 (÷100),
    /// todo en una sola pasada. Se usa cuando el número tal cual no aparece.
    pub fn buscar_escalado(mem: &dyn Memory, n: f64, avance: impl FnMut(u64, u64)) -> Guiada {
        if n == 0.0 {
            return Guiada::default();
        }
        let mut v = Vec::new();
        for c in Codif::TODAS {
            let decimal = matches!(c, Codif::Decimal | Codif::DecimalDoble);
            for e in [100.0, 10.0, 1000.0, 0.01] {
                let x: f64 = n * e;
                if (e >= 1.0 && (decimal || (x - x.round()).abs() < 1e-6)) || (e < 1.0 && decimal) {
                    v.push((c, e));
                }
            }
        }
        let mut g = Self::buscar_variantes(mem, n, &v, Molde::Libre, avance);
        // Una sola forma por dirección (un entero de 4 bytes también «encaja» como el de 8).
        g.pistas.dedup_by_key(|p| p.dir);
        g
    }

    fn buscar_variantes(mem: &dyn Memory, n: f64, variantes: &[(Codif, f64)], molde: Molde, mut avance: impl FnMut(u64, u64)) -> Guiada {
        let zonas = mem.regions();
        let total: u64 = zonas.iter().map(|r| r.size).sum();
        let mut hecho = 0u64;
        let mut g = Guiada { molde, ..Default::default() };
        let mut buf = vec![0u8; BLOQUE];
        // Si el número tiene decimales, sin escala solo pueden ser decimales.
        let solo_decimal = n.fract() != 0.0;
        'fuera: for r in zonas {
            let mut off = 0u64;
            while off < r.size {
                let len = (r.size - off).min(BLOQUE as u64) as usize;
                let base = r.base + off;
                // Si una página del bloque no se puede leer, se miran las demás una por una.
                let tramos: Vec<(usize, usize)> = if mem.read(base, &mut buf[..len]) {
                    vec![(0, len)]
                } else {
                    (0..len).step_by(4096).map(|p| (p, (p + 4096).min(len))).filter(|&(a, b)| mem.read(base + a as u64, &mut buf[a..b])).collect()
                };
                for (ini, fin) in tramos {
                    let mut i = ini;
                    while i + 4 <= fin {
                        for &(c, escala) in variantes {
                            let t = c.tipo();
                            if (t.size() == 8 && (i % 8 != 0 || i + 8 > fin)) || (escala == 1.0 && solo_decimal && !matches!(c, Codif::Decimal | Codif::DecimalDoble)) || !molde.encaja(&buf[..len], i, c) {
                                continue;
                            }
                            let Some(v) = Value::from_bytes(t, &buf[i..i + t.size()]) else { continue };
                            let p = Pista { dir: base + i as u64, codif: c, numero: 0.0, escala };
                            if let Some(x) = p.leer(v).filter(|x| p.igual(*x, n)) {
                                g.pistas.push(Pista { numero: x, ..p });
                                if g.pistas.len() >= TOPE {
                                    break 'fuera;
                                }
                            }
                        }
                        i += 4;
                    }
                }
                off += len as u64;
                hecho += len as u64;
                avance(hecho, total);
            }
        }
        g
    }

    /// «No sé el número» (una barra): se guarda una foto de la memoria para comparar.
    pub fn sin_numero(mem: &dyn Memory, formas: &[Codif], molde: Molde, avance: impl FnMut(u64, u64)) -> Guiada {
        // Las barras casi siempre son decimales.
        let c = if formas.contains(&Codif::Decimal) { Codif::Decimal } else { formas.first().copied().unwrap_or(Codif::Decimal) };
        let sc = Scanner::first_scan_unknown(mem, c.tipo(), avance);
        Guiada { barra: Some((sc, c)), molde, ..Default::default() }
    }

    pub fn total(&self) -> usize {
        self.barra.as_ref().map_or(self.pistas.len(), |(s, _)| s.total())
    }

    pub fn hay_atras(&self) -> bool {
        self.antes.is_some()
    }

    /// Vuelve a las pistas de antes del último filtro.
    pub fn atras(&mut self) -> bool {
        match self.antes.take() {
            Some(a) => {
                self.pistas = a;
                true
            }
            None => false,
        }
    }

    /// Cambia las pistas por las que se quedaron con el cambio, pudiendo volver atrás.
    pub fn conservar(&mut self, dirs: &[u64]) {
        let nuevas: Vec<Pista> = self.pistas.iter().filter(|p| dirs.contains(&p.dir)).cloned().collect();
        if !nuevas.is_empty() && nuevas.len() < self.pistas.len() {
            self.antes = Some(std::mem::replace(&mut self.pistas, nuevas));
        }
    }

    /// Filtra: "exacto" (con número), "subio", "bajo", "cambio", "igual".
    /// Si no queda ninguna no se pierde nada: se conservan las de antes y se devuelve el aviso.
    pub fn filtrar(&mut self, mem: &dyn Memory, filtro: &str, n: Option<f64>) -> Result<Option<String>, String> {
        if filtro == "exacto" && n.is_none_or(|n| !n.is_finite()) {
            return Err("Escribe el número nuevo".into());
        }
        let n = n.unwrap_or(0.0);
        if self.barra.is_some() {
            return self.filtrar_barra(mem, filtro, n);
        }
        let vale = |p: &Pista, ahora: f64| match filtro {
            "exacto" => p.igual(ahora, n),
            "subio" => ahora > p.numero,
            "bajo" => ahora < p.numero,
            "cambio" => ahora != p.numero,
            _ => ahora == p.numero,
        };
        if !self.pistas.windows(2).all(|w| w[0].dir <= w[1].dir) {
            self.pistas.sort_by_key(|p| (p.dir, p.codif as u8));
        }
        // Por bloques de 64 KB (como Scanner::next_scan): millones de lecturas sueltas tardan mucho.
        let mut nuevas = Vec::new();
        let mut buf = vec![0u8; BLOQUE_FILTRO as usize];
        let mut i = 0;
        while i < self.pistas.len() {
            let base = self.pistas[i].dir;
            let mut j = i;
            let mut largo = 0u64;
            while let Some(p) = self.pistas.get(j) {
                let fin = p.dir - base + p.codif.tipo().size() as u64;
                if fin > BLOQUE_FILTRO {
                    break;
                }
                largo = largo.max(fin);
                j += 1;
            }
            let entero = mem.read(base, &mut buf[..largo as usize]);
            for p in &self.pistas[i..j] {
                let t = p.codif.tipo();
                let v = if entero { Value::from_bytes(t, &buf[(p.dir - base) as usize..]) } else { read_value(mem, p.dir, t) };
                if let Some(ahora) = v.and_then(|v| p.leer(v)) {
                    if vale(p, ahora) {
                        nuevas.push(Pista { numero: ahora, ..p.clone() });
                    }
                }
            }
            i = j;
        }
        if nuevas.is_empty() {
            return Ok(Some(self.nada(filtro, n, self.pistas.len())));
        }
        // Si algunas pistas son entero normal y otras JavaScript en la misma dirección,
        // quedarse con una sola forma por dirección.
        nuevas.sort_by_key(|p| (p.dir, p.codif as u8));
        nuevas.dedup_by_key(|p| p.dir);
        self.antes = Some(std::mem::replace(&mut self.pistas, nuevas));
        Ok(None)
    }

    fn nada(&self, filtro: &str, n: f64, quedan: usize) -> String {
        let que = match filtro {
            "exacto" => format!("vale {n}"),
            "subio" => "subió".into(),
            "bajo" => "bajó".into(),
            "cambio" => "cambió".into(),
            _ => "se quedó igual".into(),
        };
        let revisa = if filtro == "exacto" { "revisa el número" } else { "prueba otra vez" };
        format!("Ninguno {que}. Conservo los {quedan} de antes: {revisa}.")
    }

    fn filtrar_barra(&mut self, mem: &dyn Memory, filtro: &str, n: f64) -> Result<Option<String>, String> {
        let Some((sc, c)) = self.barra.as_mut() else { return Ok(None) };
        let c = *c;
        let f = match filtro {
            "exacto" => Filter::Exact(c.escribir(n)),
            "subio" => Filter::Increased,
            "bajo" => Filter::Decreased,
            "cambio" => Filter::Changed,
            "igual" => Filter::Unchanged,
            _ => return Err("Filtro no válido".into()),
        };
        // Sin foto, los resultados se copian antes: si no queda ninguno, se reponen.
        let copia = sc.foto.is_none().then(|| sc.hits.clone());
        sc.next_scan(mem, f);
        // Si la foto sigue ahí es que el filtro no encontró nada.
        if sc.foto.is_some() || sc.hits.is_empty() {
            if let Some(h) = copia {
                sc.hits = h;
            }
            let quedan = sc.total();
            return Ok(Some(self.nada(filtro, n, quedan)));
        }
        let recortado = sc.recortado;
        if sc.foto.is_none() && sc.hits.len() <= TOPE_BARRA {
            let molde = self.molde;
            let pistas: Vec<Pista> = sc
                .hits
                .iter()
                .filter(|h| molde == Molde::Libre || h.addr.checked_sub(8).is_some_and(|a| {
                    let mut v = [0u8; 24];
                    mem.read(a, &mut v) && molde.encaja(&v, 8, c)
                }))
                .filter_map(|h| Some(Pista { dir: h.addr, codif: c, numero: c.leer(h.value)?, escala: 1.0 }))
                .collect();
            if !pistas.is_empty() {
                self.pistas = pistas;
                self.barra = None;
            }
        }
        Ok(recortado.then(|| "Había demasiados y solo guardé una parte: si no aparece, empieza otra vez y haz que cambie antes de filtrar.".into()))
    }

    #[cfg(test)]
    pub fn poner(mem: &dyn Memory, p: &Pista, n: f64) -> Option<Value> {
        let v = p.escribir(n).0;
        write_value(mem, p.dir, v).then_some(v)
    }

    /// Si todas las pistas están escaladas igual, se le explica al usuario.
    pub fn nota_escala(&self) -> Option<String> {
        let e = self.pistas.first()?.escala;
        if e == 1.0 || self.pistas.iter().any(|p| p.escala != e) {
            return None;
        }
        Some(if e > 1.0 { format!("El juego lo guarda multiplicado por {e}.") } else { format!("El juego lo guarda dividido entre {}.", (1.0 / e).round()) })
    }

    /// Forma más común entre las pistas (para decirle al usuario qué motor parece).
    pub fn forma_principal(&self) -> Option<Codif> {
        let mut cuenta = [0usize; 7];
        for p in &self.pistas {
            cuenta[p.codif as usize] += 1;
        }
        let (i, n) = cuenta.iter().enumerate().max_by_key(|(_, n)| **n)?;
        (*n > 0).then(|| Codif::TODAS[i])
    }
}

// ───────── cambiar y comprobar ─────────

/// Tiempo que se le da al juego para devolver el valor antes de mirar otra vez.
pub const ESPERA_COMPROBAR: std::time::Duration = std::time::Duration::from_millis(350);

/// Un cambio escrito: dónde, lo que había y lo que se puso.
#[derive(Debug, Clone, Copy)]
pub struct Escrito {
    pub dir: u64,
    pub antes: Value,
    pub puesto: Value,
}

#[derive(Debug, PartialEq)]
pub enum Comprobado {
    /// Se quedaron estas direcciones (pueden no ser todas).
    Quedo(Vec<u64>),
    /// El juego volvió a poner otro valor.
    Devuelto(Value),
    /// Ya no se puede leer: el juego movió el dato.
    Movido,
}

/// Escribe `v` recordando lo que había. None si no se pudo.
pub fn cambiar(mem: &dyn Memory, dir: u64, v: Value) -> Option<Escrito> {
    let antes = read_value(mem, dir, v.ty())?;
    write_value(mem, dir, v).then_some(Escrito { dir, antes, puesto: v })
}

fn igualito(a: Value, b: Value) -> bool {
    let cerca = |x: f64, y: f64| (x - y).abs() <= (y.abs() * 1e-6).max(0.01);
    match (a, b) {
        (Value::F32(x), Value::F32(y)) => cerca(x as f64, y as f64),
        (Value::F64(x), Value::F64(y)) => cerca(x, y),
        (x, y) => x == y,
    }
}

/// ¿Lo que hay ahora se parece más a lo puesto que a lo de antes?
fn mas_cerca(v: Value, e: &Escrito) -> bool {
    let n = |v: Value| match v {
        Value::F32(x) => x as f64,
        Value::F64(x) => x,
        Value::I64(x) => x as f64,
        Value::I32(x) => x as f64,
        _ => f64::NAN,
    };
    let (v, antes, puesto) = (n(v), n(e.antes), n(e.puesto));
    (v - puesto).abs() < (v - antes).abs() * 0.1
}

/// Vuelve a leer lo escrito (tras `ESPERA_COMPROBAR`).
pub fn comprobar(mem: &dyn Memory, hechos: &[Escrito]) -> Comprobado {
    let mut quedan = Vec::new();
    let mut otro = None;
    for e in hechos {
        match read_value(mem, e.dir, e.puesto.ty()) {
            // La vida que se regenera o el dinero que sigue subiendo no es «el juego lo devolvió».
            Some(v) if igualito(v, e.puesto) || mas_cerca(v, e) => quedan.push(e.dir),
            Some(v) => otro = Some(v),
            None => {}
        }
    }
    match otro {
        _ if !quedan.is_empty() => Comprobado::Quedo(quedan),
        Some(v) => Comprobado::Devuelto(v),
        None => Comprobado::Movido,
    }
}

/// Qué motor usa un juego, mirando los archivos junto a su .exe.
pub fn motor_de_carpeta(dir: &std::path::Path) -> &'static str {
    let hay = |p: &str| dir.join(p).exists();
    let alguno = |ext: &str| {
        std::fs::read_dir(dir).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(ext))
    };
    if hay("www/js/rpg_core.js") || hay("js/rpg_core.js") {
        "RPG Maker MV"
    } else if hay("js/rmmz_core.js") || hay("www/js/rmmz_core.js") {
        "RPG Maker MZ"
    } else if alguno(".rgss3a") || alguno(".rgss2a") || alguno(".rgssad") || hay("Data/Scripts.rvdata2") {
        "RPG Maker XP/VX/VX Ace"
    } else if hay("RPG_RT.exe") || hay("RPG_RT.ldb") {
        "RPG Maker 2000/2003"
    } else if hay("GameAssembly.dll") {
        "Unity (IL2CPP)"
    } else if std::fs::read_dir(dir).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().ends_with("_Data") && e.path().join("Managed").exists()) {
        "Unity (Mono)"
    } else if hay("renpy") {
        "Ren'Py"
    } else if hay("Data.wolf") || hay("Data/BasicData") {
        "Wolf RPG Editor"
    } else if alguno(".ain") || hay("System40.exe") || (hay("Data") && hay("DLL") && std::fs::read_dir(dir.join("Data")).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(".ain"))) {
        "AliceSoft (System 4)"
    } else if hay("Engine/Binaries") || alguno(".pak") {
        "Unreal Engine"
    } else if alguno(".pck") {
        "Godot"
    } else if alguno(".xp3") {
        "KiriKiri"
    } else {
        "Desconocido"
    }
}

/// Consejo corto según el motor, en palabras simples.
pub fn consejo(motor: &str) -> &'static str {
    match motor {
        "RPG Maker MV" | "RPG Maker MZ" => "Los números de este juego se guardan como JavaScript. REX ya lo tiene en cuenta: escribe el número tal cual lo ves.",
        "RPG Maker XP/VX/VX Ace" => "Los números de este juego se guardan como Ruby. REX ya lo tiene en cuenta: escribe el número tal cual lo ves.",
        m if m.starts_with("Unity") => "Prueba también «Encontrar los datos solo»: REX lee los nombres de los datos del juego.",
        "Desconocido" => "Escribe el número tal cual lo ves; REX prueba todas las formas.",
        _ => "Escribe el número tal cual lo ves; REX prueba todas las formas.",
    }
}

#[cfg(test)]
mod pruebas {
    use super::super::scan::FakeMemory;
    use super::*;

    #[test]
    fn encuentra_en_todas_las_formas() {
        let m = FakeMemory::new(0x10000, 4096);
        // oro de RPG Maker MZ (Smi 4 bytes), VX Ace (Ruby), Unity (entero) y un decimal
        write_value(&m, 0x10000, Value::I32(500 * 2));
        write_value(&m, 0x10010, Value::I32(500 * 2 + 1));
        write_value(&m, 0x10020, Value::I32(500));
        write_value(&m, 0x10030, Value::F64(500.0));
        let mut g = Guiada::buscar(&m, 500.0, |_, _| {});
        let formas: Vec<Codif> = g.pistas.iter().map(|p| p.codif).collect();
        assert!(formas.contains(&Codif::JsPequeno) && formas.contains(&Codif::Ruby) && formas.contains(&Codif::Entero) && formas.contains(&Codif::DecimalDoble));
        // el juego gasta: 500 → 450 solo en la dirección JavaScript
        write_value(&m, 0x10000, Value::I32(450 * 2));
        g.filtrar(&m, "exacto", Some(450.0)).unwrap();
        assert_eq!(g.pistas.len(), 1);
        assert_eq!(g.pistas[0].codif, Codif::JsPequeno);
        // poner 99999 escribe en la forma correcta
        Guiada::poner(&m, &g.pistas[0], 99_999.0).unwrap();
        assert_eq!(read_value(&m, 0x10000, ValueType::I32), Some(Value::I32(199_998)));
    }

    #[test]
    fn godot_y_gamemaker_solo_su_envoltura() {
        let m = FakeMemory::new(0x30000, 4096);
        // Godot: Variant entero (tipo 2) con 750, y un 750 suelto que no es del juego
        write_value(&m, 0x30000, Value::I32(2));
        write_value(&m, 0x30008, Value::I64(750));
        write_value(&m, 0x30100, Value::I64(750));
        let g = Guiada::buscar_en(&m, 750.0, &[Codif::EnteroGrande, Codif::DecimalDoble], Molde::Godot, |_, _| {});
        assert_eq!(g.pistas.len(), 1);
        assert_eq!(g.pistas[0].dir, 0x30008);
        // GameMaker: RValue decimal (tipo 0) con 750.0
        let m = FakeMemory::new(0x40000, 4096);
        for k in 0..4096u64 / 4 {
            write_value(&m, 0x40000 + k * 4, Value::I32(-1));
        }
        write_value(&m, 0x40010, Value::F64(750.0));
        write_value(&m, 0x40018, Value::I32(0));
        write_value(&m, 0x4001C, Value::I32(0));
        write_value(&m, 0x40200, Value::F64(750.0));
        let g = Guiada::buscar_en(&m, 750.0, &[Codif::DecimalDoble], Molde::GameMaker, |_, _| {});
        assert_eq!(g.pistas.iter().map(|p| p.dir).collect::<Vec<_>>(), vec![0x40010]);
    }

    #[test]
    fn decimales_a_la_vista_y_numeros_muy_grandes() {
        let m = FakeMemory::new(0x50000, 1024);
        write_value(&m, 0x50040, Value::F32(12.7));
        assert_eq!(Guiada::buscar(&m, 12.0, |_, _| {}).pistas.len(), 1);
        assert_eq!(Guiada::buscar(&m, 13.0, |_, _| {}).pistas.len(), 1);
        for c in [Codif::JsPequeno, Codif::Ruby, Codif::JsPequeno64] {
            assert!(c.leer(c.escribir(9e9)).unwrap() > 1e9);
        }
    }

    #[test]
    fn subio_y_bajo() {
        let m = FakeMemory::new(0x20000, 1024);
        write_value(&m, 0x20040, Value::I32(77));
        let mut g = Guiada::buscar(&m, 77.0, |_, _| {});
        write_value(&m, 0x20040, Value::I32(80));
        g.filtrar(&m, "subio", None).unwrap();
        assert_eq!(g.pistas.len(), 1);
        assert_eq!(g.pistas[0].numero, 80.0);
    }

    #[test]
    fn cero_resultados_conserva_y_hay_paso_atras() {
        let m = FakeMemory::new(0x1000, 4096);
        write_value(&m, 0x1000, Value::I32(10));
        write_value(&m, 0x1010, Value::I32(10));
        let mut g = Guiada::buscar_en(&m, 10.0, &[Codif::Entero], Molde::Libre, |_, _| {});
        let aviso = g.filtrar(&m, "exacto", Some(777.0)).unwrap().unwrap();
        assert!(aviso.contains("Ninguno vale 777") && aviso.contains("los 2"), "{aviso}");
        assert_eq!((g.pistas.len(), g.pistas[0].numero, g.hay_atras()), (2, 10.0, false));
        write_value(&m, 0x1000, Value::I32(8));
        assert!(g.filtrar(&m, "exacto", Some(8.0)).unwrap().is_none());
        assert_eq!(g.pistas.len(), 1);
        assert!(g.atras());
        assert_eq!(g.pistas.len(), 2);
        assert!(!g.atras());
    }

    #[test]
    fn barra_sin_numero() {
        let m = FakeMemory::new(0x2000, 4096);
        write_value(&m, 0x2040, Value::F32(0.8));
        let mut g = Guiada::sin_numero(&m, &Codif::TODAS, Molde::Libre, |_, _| {});
        assert_eq!(g.total(), 1024);
        // nada bajó todavía: no se pierde la foto
        assert!(g.filtrar(&m, "bajo", None).unwrap().is_some());
        assert_eq!(g.total(), 1024);
        write_value(&m, 0x2040, Value::F32(0.5));
        assert!(g.filtrar(&m, "bajo", None).unwrap().is_none());
        assert!(g.barra.is_none());
        assert_eq!((g.pistas.len(), g.pistas[0].dir, g.pistas[0].codif), (1, 0x2040, Codif::Decimal));
        write_value(&m, 0x2040, Value::F32(0.9));
        g.filtrar(&m, "subio", None).unwrap();
        assert_eq!(g.pistas.len(), 1);
    }

    /// Memoria que solo deja leer de una vez hasta `tope` bytes: obliga a leer una por una.
    struct Torpe<'a>(&'a FakeMemory, usize);
    impl Memory for Torpe<'_> {
        fn regions(&self) -> Vec<super::super::scan::Region> { self.0.regions() }
        fn read(&self, a: u64, b: &mut [u8]) -> bool { b.len() <= self.1 && self.0.read(a, b) }
        fn write(&self, a: u64, d: &[u8]) -> bool { self.0.write(a, d) }
    }

    #[test]
    fn filtrar_por_bloques_da_lo_mismo_que_una_por_una() {
        let m = FakeMemory::new(0x100000, 200 * 1024);
        for k in 0..2000u64 {
            write_value(&m, 0x100000 + k * 100, Value::I32(5));
        }
        let mut a = Guiada::buscar_en(&m, 5.0, &[Codif::Entero], Molde::Libre, |_, _| {});
        let mut b = Guiada::buscar_en(&m, 5.0, &[Codif::Entero], Molde::Libre, |_, _| {});
        assert_eq!(a.pistas.len(), 2000);
        for k in (0..2000u64).step_by(7) {
            write_value(&m, 0x100000 + k * 100, Value::I32(6));
        }
        a.filtrar(&m, "subio", None).unwrap();
        b.filtrar(&Torpe(&m, 8), "subio", None).unwrap();
        let d = |g: &Guiada| g.pistas.iter().map(|p| p.dir).collect::<Vec<_>>();
        assert_eq!(a.pistas.len(), 286);
        assert_eq!(d(&a), d(&b));
    }

    #[test]
    fn numeros_escalados() {
        let m = FakeMemory::new(0x3000, 4096);
        write_value(&m, 0x3000, Value::I32(50_000)); // 500 en centavos
        write_value(&m, 0x3010, Value::F32(0.75)); // 75 %
        assert!(Guiada::buscar(&m, 500.0, |_, _| {}).pistas.is_empty());
        let mut g = Guiada::buscar_escalado(&m, 500.0, |_, _| {});
        assert_eq!((g.pistas.len(), g.pistas[0].escala, g.pistas[0].numero), (1, 100.0, 500.0));
        assert_eq!(g.nota_escala().unwrap(), "El juego lo guarda multiplicado por 100.");
        Guiada::poner(&m, &g.pistas[0], 9999.0).unwrap();
        assert_eq!(read_value(&m, 0x3000, ValueType::I32), Some(Value::I32(999_900)));
        g.filtrar(&m, "exacto", Some(9999.0)).unwrap();
        assert_eq!(g.pistas.len(), 1);
        let p = Guiada::buscar_escalado(&m, 75.0, |_, _| {});
        assert_eq!((p.pistas.len(), p.pistas[0].escala), (1, 0.01));
        assert_eq!(p.nota_escala().unwrap(), "El juego lo guarda dividido entre 100.");
        Guiada::poner(&m, &p.pistas[0], 100.0).unwrap();
        assert_eq!(read_value(&m, 0x3010, ValueType::F32), Some(Value::F32(1.0)));
        assert!(Guiada::buscar_escalado(&m, 0.0, |_, _| {}).pistas.is_empty());
    }

    #[test]
    fn recorta_sin_dar_la_vuelta() {
        let p = Pista { dir: 0, codif: Codif::Entero, numero: 0.0, escala: 100.0 };
        assert_eq!(p.escribir(1e12), (Value::I32(i32::MAX), true));
        assert_eq!(p.escribir(0.29), (Value::I32(29), false));
    }

    #[test]
    fn comprueba_si_el_juego_devuelve_el_valor() {
        let m = FakeMemory::new(0x4000, 64);
        write_value(&m, 0x4000, Value::I32(5));
        write_value(&m, 0x4004, Value::I32(5));
        let h = [cambiar(&m, 0x4000, Value::I32(99)).unwrap(), cambiar(&m, 0x4004, Value::I32(99)).unwrap()];
        assert_eq!(h[0].antes, Value::I32(5));
        assert_eq!(comprobar(&m, &h), Comprobado::Quedo(vec![0x4000, 0x4004]));
        write_value(&m, 0x4004, Value::I32(98)); // el juego sigue restando desde lo puesto
        assert_eq!(comprobar(&m, &h), Comprobado::Quedo(vec![0x4000, 0x4004]));
        write_value(&m, 0x4004, Value::I32(5)); // el juego repone una copia
        assert_eq!(comprobar(&m, &h), Comprobado::Quedo(vec![0x4000]));
        write_value(&m, 0x4000, Value::I32(5));
        assert_eq!(comprobar(&m, &h), Comprobado::Devuelto(Value::I32(5)));
        assert_eq!(comprobar(&FakeMemory::new(0x9000, 4), &h), Comprobado::Movido);
    }
}
