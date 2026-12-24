//! Búsqueda guiada: el usuario solo escribe el número que ve en pantalla.
//! REX lo busca a la vez en todas las formas en que los motores guardan números,
//! para que no tenga que adivinar «entero», «decimal»…:
//! - entero de 4 y 8 bytes y decimal de 4 y 8 bytes (Unity, Unreal, Wolf RPG, AliceSoft, RPG Maker 2000/2003…)
//! - número pequeño de JavaScript (V8 «Smi»): RPG Maker MV/MZ y otros juegos NW.js/Electron.
//!   Con compresión de punteros es `n·2` en 4 bytes; sin ella `n<<32` en 8 bytes.
//! - número de Ruby (`2n+1`): RPG Maker XP/VX/VX Ace.
//!
//! Así el «Busca el 500 que ves» funciona en todos lados. Autor: CAZU.

use super::scan::{read_value, write_value, Memory, Value, ValueType};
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Molde {
    /// Sin envoltura conocida: vale cualquier número.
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
}

#[derive(Default)]
pub struct Guiada {
    pub pistas: Vec<Pista>,
}

const BLOQUE: usize = 1 << 20;
const TOPE: usize = 3_000_000;

impl Guiada {
    /// Primera búsqueda: todas las formas a la vez, en una sola pasada por la memoria.
    pub fn buscar(mem: &dyn Memory, n: f64, avance: impl FnMut(u64, u64)) -> Guiada {
        Self::buscar_en(mem, n, &Codif::TODAS, Molde::Libre, avance)
    }

    /// Igual, pero solo con las formas y el molde del motor (paquetes.rs): menos resultados.
    pub fn buscar_en(mem: &dyn Memory, n: f64, formas: &[Codif], molde: Molde, mut avance: impl FnMut(u64, u64)) -> Guiada {
        let zonas = mem.regions();
        let total: u64 = zonas.iter().map(|r| r.size).sum();
        let mut hecho = 0u64;
        let mut g = Guiada::default();
        let mut buf = vec![0u8; BLOQUE];
        // Si el número tiene decimales, solo pueden ser decimales.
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
                for (ini, len) in tramos {
                    let mut i = ini;
                    while i + 4 <= len {
                        for &c in formas {
                            let t = c.tipo();
                            if (t.size() == 8 && (i % 8 != 0 || i + 8 > len)) || (solo_decimal && !matches!(c, Codif::Decimal | Codif::DecimalDoble)) || !molde.encaja(&buf[..len], i, c) {
                                continue;
                            }
                            let Some(v) = Value::from_bytes(t, &buf[i..i + t.size()]) else { continue };
                            if let Some(x) = c.leer(v).filter(|x| c.igual(*x, n)) {
                                g.pistas.push(Pista { dir: base + i as u64, codif: c, numero: x });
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

    /// Filtra: "exacto" (con número), "subio", "bajo", "cambio", "igual".
    pub fn filtrar(&mut self, mem: &dyn Memory, filtro: &str, n: Option<f64>) -> Result<(), String> {
        if filtro == "exacto" && n.is_none() {
            return Err("Escribe el número nuevo".into());
        }
        self.pistas.retain_mut(|p| {
            let Some(ahora) = read_value(mem, p.dir, p.codif.tipo()).and_then(|v| p.codif.leer(v)) else { return false };
            let antes = p.numero;
            let vale = match filtro {
                "exacto" => p.codif.igual(ahora, n.unwrap_or(0.0)),
                "subio" => ahora > antes,
                "bajo" => ahora < antes,
                "cambio" => ahora != antes,
                _ => ahora == antes,
            };
            p.numero = ahora;
            vale
        });
        // Si algunas pistas son entero normal y otras JavaScript en la misma dirección,
        // quedarse con una sola forma por dirección.
        self.pistas.sort_by_key(|p| (p.dir, p.codif as u8));
        self.pistas.dedup_by_key(|p| p.dir);
        Ok(())
    }

    pub fn poner(mem: &dyn Memory, p: &Pista, n: f64) -> Option<Value> {
        let v = p.codif.escribir(n);
        write_value(mem, p.dir, v).then_some(v)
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
}
