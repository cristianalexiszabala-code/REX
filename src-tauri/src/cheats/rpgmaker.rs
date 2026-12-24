//! Guardados de RPG Maker MV y MZ.
//! - MV: www/save/fileN.rpgsave  = LZString.compressToBase64(JSON)
//! - MZ: save/fileN.rmmzsave     = zlib (pako) guardado como "texto binario" en UTF-8
//! Antes de escribir se guarda una copia con fecha en save/rex_copias/.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Version {
    Mv,
    Mz,
}

/// Busca la carpeta save/ del juego y dice si es MV o MZ.
pub fn carpeta_save(juego: &Path) -> Option<(PathBuf, Version)> {
    for base in [juego.to_path_buf(), juego.join("www")] {
        let s = base.join("save");
        if !s.is_dir() {
            continue;
        }
        let nombres: Vec<String> = fs::read_dir(&s)
            .ok()?
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        if nombres.iter().any(|n| n.ends_with(".rmmzsave")) {
            return Some((s, Version::Mz));
        }
        if nombres.iter().any(|n| n.ends_with(".rpgsave")) {
            return Some((s, Version::Mv));
        }
    }
    None
}

pub fn decodificar(bytes: &[u8], v: Version) -> Result<Value, String> {
    let texto = match v {
        Version::Mv => {
            let b64 = String::from_utf8_lossy(bytes);
            let u16s = lz_str::decompress_from_base64(b64.trim())
                .ok_or("El guardado no se pudo descomprimir (¿no es de RPG Maker MV?)")?;
            String::from_utf16(&u16s).map_err(|e| e.to_string())?
        }
        Version::Mz => {
            let como_texto =
                std::str::from_utf8(bytes).map_err(|_| "El guardado MZ no es válido")?;
            let crudo: Vec<u8> = como_texto.chars().map(|c| c as u32 as u8).collect();
            let mut s = String::new();
            flate2::read::ZlibDecoder::new(&crudo[..])
                .read_to_string(&mut s)
                .map_err(|e| format!("No pude descomprimir el guardado MZ: {e}"))?;
            s
        }
    };
    serde_json::from_str(&texto)
        .map_err(|e| format!("El guardado no tiene un formato conocido: {e}"))
}

/// Igual, byte por byte, que `LZString.compressToBase64` del juego. No usar `lz_str::compress_to_base64`:
/// pierde el final de la última letra y el juego rechazaba 1 de cada 4 partidas (v0.44).
fn lz_base64(texto: &str) -> String {
    use base64::Engine;
    let bytes: Vec<u8> = lz_str::compress(texto).into_iter().flat_map(u16::to_be_bytes).collect();
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

pub fn codificar(json: &Value, v: Version) -> Result<Vec<u8>, String> {
    let texto = serde_json::to_string(json).map_err(|e| e.to_string())?;
    Ok(match v {
        Version::Mv => lz_base64(&texto).into_bytes(),
        Version::Mz => {
            let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::new(1));
            z.write_all(texto.as_bytes()).map_err(|e| e.to_string())?;
            let crudo = z.finish().map_err(|e| e.to_string())?;
            crudo
                .iter()
                .map(|&b| b as char)
                .collect::<String>()
                .into_bytes()
        }
    })
}

/// Los arrays de MV a veces vienen envueltos como {"@a": [...]} (JsonEx).
fn arr(v: &Value) -> Option<&Vec<Value>> {
    v.as_array()
        .or_else(|| v.get("@a").and_then(Value::as_array))
}
fn arr_mut(v: &mut Value) -> Option<&mut Vec<Value>> {
    if v.is_array() {
        v.as_array_mut()
    } else {
        v.get_mut("@a").and_then(Value::as_array_mut)
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Objeto {
    pub tipo: String, // objeto | arma | armadura
    pub id: u64,
    #[serde(default)]
    pub nombre: String,
    pub cantidad: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Personaje {
    pub indice: usize,
    #[serde(default)]
    pub nombre: String,
    pub nivel: i64,
    #[serde(default)]
    pub hp: i64,
    #[serde(default)]
    pub mp: i64,
    /// Habilidades aprendidas (ids de Skills.json). None = no cambiar.
    #[serde(default)]
    pub habilidades: Option<Vec<u64>>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Valor {
    pub id: usize,
    #[serde(default)]
    pub nombre: String,
    pub valor: Value,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Estado {
    pub oro: i64,
    /// Todas las habilidades del juego (para poder enseñar cualquiera).
    pub habilidades_bd: Vec<(u64, String)>,
    /// Ids de variables que parecen relaciones (afecto, amor, confianza…).
    pub relaciones: Vec<usize>,
    pub objetos: Vec<Objeto>,
    pub personajes: Vec<Personaje>,
    pub variables: Vec<Valor>,
    pub interruptores: Vec<Valor>,
}

/// Nombres de la base de datos del juego (para mostrar "Poción" en vez de "objeto 1").
pub struct Nombres {
    objetos: Vec<String>,
    armas: Vec<String>,
    armaduras: Vec<String>,
    habilidades: Vec<String>,
    variables: Vec<String>,
    interruptores: Vec<String>,
}

fn lista_nombres(data: &Path, archivo: &str) -> Vec<String> {
    fs::read_to_string(data.join(archivo))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok())
        .and_then(|v| {
            v.as_array().map(|a| {
                a.iter()
                    .map(|o| o["name"].as_str().unwrap_or("").to_string())
                    .collect()
            })
        })
        .unwrap_or_default()
}

pub fn nombres(save: &Path) -> Nombres {
    let data = save.parent().map(|p| p.join("data")).unwrap_or_default();
    let sistema: Value = fs::read_to_string(data.join("System.json"))
        .ok()
        .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    let tira = |k: &str| {
        sistema[k]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|s| s.as_str().unwrap_or("").to_string())
                    .collect()
            })
            .unwrap_or_default()
    };
    Nombres {
        objetos: lista_nombres(&data, "Items.json"),
        armas: lista_nombres(&data, "Weapons.json"),
        armaduras: lista_nombres(&data, "Armors.json"),
        habilidades: lista_nombres(&data, "Skills.json"),
        variables: tira("variables"),
        interruptores: tira("switches"),
    }
}

const BOLSAS: [(&str, &str); 3] = [
    ("objeto", "_items"),
    ("arma", "_weapons"),
    ("armadura", "_armors"),
];

/// Entero aunque el juego lo guarde con decimales (algunos plugins dejan 120.5 de oro).
fn entero(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_f64().map(|f| f as i64))
}

pub fn leer_estado(g: &Value, n: &Nombres) -> Estado {
    let party = &g["party"];
    let mut e = Estado {
        oro: entero(&party["_gold"]).unwrap_or(0),
        ..Default::default()
    };
    for (tipo, campo) in BOLSAS {
        let lista = match tipo {
            "objeto" => &n.objetos,
            "arma" => &n.armas,
            _ => &n.armaduras,
        };
        // Todos los de la base de datos con nombre, aunque tengas 0 (así puedes darte cualquiera).
        let bolsa = &party[campo];
        for (id, nombre) in lista.iter().enumerate().skip(1) {
            let cant = entero(&bolsa[id.to_string()]).unwrap_or(0);
            if !nombre.trim().is_empty() || cant > 0 {
                e.objetos.push(Objeto {
                    tipo: tipo.into(),
                    id: id as u64,
                    nombre: nombre.clone(),
                    cantidad: cant,
                });
            }
        }
        if lista.is_empty() {
            for (k, v) in bolsa.as_object().into_iter().flatten() {
                if let (Ok(id), Some(c)) = (k.parse(), entero(v)) {
                    e.objetos.push(Objeto {
                        tipo: tipo.into(),
                        id,
                        nombre: String::new(),
                        cantidad: c,
                    });
                }
            }
        }
    }
    let miembros: Vec<usize> = arr(&party["_actors"])
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_u64().map(|x| x as usize))
        .collect();
    if let Some(actores) = arr(&g["actors"]["_data"]) {
        for (i, a) in actores.iter().enumerate() {
            if a.is_object() && (miembros.is_empty() || miembros.contains(&i)) {
                e.personajes.push(Personaje {
                    indice: i,
                    nombre: a["_name"].as_str().unwrap_or("").into(),
                    nivel: a["_level"].as_i64().unwrap_or(1),
                    hp: a["_hp"].as_i64().unwrap_or(0),
                    mp: a["_mp"].as_i64().unwrap_or(0),
                    habilidades: Some(
                        arr(&a["_skills"])
                            .into_iter()
                            .flatten()
                            .filter_map(Value::as_u64)
                            .collect(),
                    ),
                });
            }
        }
    }
    let valores = |datos: &Value, nombres: &Vec<String>| -> Vec<Valor> {
        let d = arr(&datos["_data"]).cloned().unwrap_or_default();
        let tope = d.len().max(nombres.len());
        (1..tope)
            .filter_map(|i| {
                let nombre = nombres.get(i).cloned().unwrap_or_default();
                let valor = d.get(i).cloned().unwrap_or(Value::Null);
                (!nombre.trim().is_empty() || !valor.is_null()).then_some(Valor {
                    id: i,
                    nombre,
                    valor,
                })
            })
            .collect()
    };
    e.variables = valores(&g["variables"], &n.variables);
    e.relaciones = e
        .variables
        .iter()
        .filter(|v| es_relacion(&v.nombre))
        .map(|v| v.id)
        .collect();
    e.habilidades_bd = n
        .habilidades
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, s)| !s.trim().is_empty())
        .map(|(i, s)| (i as u64, s.clone()))
        .collect();
    e.interruptores = valores(&g["switches"], &n.interruptores);
    e
}

/// Variables que suelen guardar relaciones con personajes, en varios idiomas.
static RELACION: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
    regex::Regex::new(r"(?i)affect|affinit|love|relation|romance|trust|friend|favou?r|intimac|bond|corrupt|lust|desire|lewd|submiss|obedien|loyal|heart|afect|amor|relaci|confian|amist|cari[ñn]o|lujuria|好感|親密|信頼|愛情|恋愛|淫乱|堕落|欲情|好意|絆").unwrap()
});
pub fn es_relacion(nombre: &str) -> bool {
    RELACION.is_match(nombre)
}

#[derive(Deserialize, Default, Debug)]
pub struct Cambios {
    pub oro: Option<i64>,
    #[serde(default)]
    pub objetos: Vec<Objeto>,
    #[serde(default)]
    pub personajes: Vec<Personaje>,
    #[serde(default)]
    pub variables: Vec<Valor>,
    #[serde(default)]
    pub interruptores: Vec<Valor>,
}

fn poner_en(datos: &mut Value, id: usize, valor: Value) {
    if datos.get("_data").is_none() {
        datos["_data"] = Value::Array(vec![]);
    }
    if let Some(a) = arr_mut(&mut datos["_data"]) {
        if a.len() <= id {
            a.resize(id + 1, Value::Null);
        }
        a[id] = valor;
    }
}

/// Aplica los cambios al JSON del guardado. Devuelve una lista legible de lo cambiado.
pub fn aplicar(g: &mut Value, c: &Cambios) -> Vec<String> {
    let mut hecho = Vec::new();
    if let Some(oro) = c.oro {
        // Si el juego ya deja tener más del tope normal, no se baja.
        let oro = oro.clamp(0, entero(&g["party"]["_gold"]).unwrap_or(0).max(99_999_999));
        hecho.push(format!("Oro: {} → {oro}", g["party"]["_gold"]));
        g["party"]["_gold"] = oro.into();
    }
    for o in &c.objetos {
        let Some((_, campo)) = BOLSAS.iter().find(|(t, _)| *t == o.tipo) else {
            continue;
        };
        let bolsa = &mut g["party"][*campo];
        if !bolsa.is_object() {
            *bolsa = Value::Object(Default::default());
        }
        let m = bolsa.as_object_mut().unwrap();
        let k = o.id.to_string();
        let cant = o.cantidad.clamp(0, 9999);
        if cant == 0 {
            m.remove(&k);
        } else {
            m.insert(k, cant.into());
        }
        hecho.push(format!(
            "{} {}: {cant}",
            o.tipo,
            if o.nombre.is_empty() {
                o.id.to_string()
            } else {
                o.nombre.clone()
            }
        ));
    }
    for p in &c.personajes {
        if let Some(a) = arr_mut(&mut g["actors"]["_data"])
            .and_then(|a| a.get_mut(p.indice))
            .filter(|a| a.is_object())
        {
            if p.nivel > 0 {
                a["_level"] = p.nivel.clamp(1, 99).into();
            }
            if p.hp > 0 {
                a["_hp"] = p.hp.into();
            }
            if p.mp >= 0 {
                a["_mp"] = p.mp.into();
            }
            if let Some(h) = &p.habilidades {
                let mut h = h.clone();
                h.sort_unstable();
                h.dedup();
                let nuevo: Vec<Value> = h.iter().map(|&x| x.into()).collect();
                match arr_mut(&mut a["_skills"]) {
                    Some(v) => *v = nuevo,
                    None => a["_skills"] = Value::Array(nuevo),
                }
                hecho.push(format!(
                    "{}: {} habilidades",
                    a["_name"].as_str().unwrap_or("personaje"),
                    h.len()
                ));
            }
            if p.nivel > 0 {
                hecho.push(format!(
                    "{}: nivel {}",
                    a["_name"].as_str().unwrap_or("personaje"),
                    a["_level"]
                ));
            }
        }
    }
    for v in &c.variables {
        poner_en(&mut g["variables"], v.id, v.valor.clone());
        hecho.push(format!("Variable {}: {}", v.id, v.valor));
    }
    for s in &c.interruptores {
        poner_en(&mut g["switches"], s.id, s.valor.clone());
        hecho.push(format!("Interruptor {}: {}", s.id, s.valor));
    }
    hecho
}

/// Experiencia que pide el juego para un nivel (Game_Actor.expForLevel, igual en MV y MZ).
fn exp_de_nivel(p: &[f64; 4], nivel: i64) -> i64 {
    let n = nivel as f64;
    let [basis, extra, a, b] = *p;
    (basis * (n - 1.0).powf(0.9 + a / 250.0) * n * (n + 1.0) / (6.0 + n * n / 50.0 / b) + (n - 1.0) * extra).round() as i64
}

/// Pone la experiencia que toca al nivel nuevo. Sin esto el juego devuelve al personaje a su
/// nivel de antes en cuanto gana experiencia. `save` es la carpeta de partidas.
pub fn ajustar_exp(g: &mut Value, c: &Cambios, save: &Path) {
    if c.personajes.iter().all(|p| p.nivel <= 0) {
        return;
    }
    let clases: Value = save
        .parent()
        .and_then(|p| fs::read_to_string(p.join("data").join("Classes.json")).ok())
        .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
        .unwrap_or_default();
    for p in c.personajes.iter().filter(|p| p.nivel > 0) {
        let Some(a) = arr_mut(&mut g["actors"]["_data"]).and_then(|a| a.get_mut(p.indice)) else { continue };
        let (Some(clase), Some(nivel)) = (a["_classId"].as_u64(), a["_level"].as_i64()) else { continue };
        let n: Vec<f64> = clases[clase as usize]["expParams"].as_array().into_iter().flatten().filter_map(Value::as_f64).collect();
        let Ok(curva) = <[f64; 4]>::try_from(n) else { continue };
        if curva[3] != 0.0 && a["_exp"].is_object() {
            a["_exp"][clase.to_string()] = exp_de_nivel(&curva, nivel).into();
        }
    }
}

/// ¿`nombre` es una copia de `archivo` («archivo.<hora>.bak»)? «save.dat.123.bak» no es copia de «save».
fn es_copia_de(nombre: &str, archivo: &str) -> bool {
    nombre
        .strip_prefix(archivo)
        .and_then(|r| r.strip_prefix('.'))
        .and_then(|r| r.strip_suffix(".bak"))
        .is_some_and(|h| !h.is_empty() && h.bytes().all(|b| b.is_ascii_digit()))
}

/// Copia con fecha antes de tocar nada. Devuelve la ruta de la copia.
pub fn copia(save: &Path, archivo: &Path) -> Result<PathBuf, String> {
    let dir = save.join("rex_copias");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let nombre = archivo.file_name().unwrap().to_string_lossy();
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    // Nunca pisa una copia que ya exista (create_new), aunque se guarde dos veces en el mismo milisegundo.
    for n in 0..1000u32 {
        let destino = dir.join(format!("{nombre}.{ms:013}{n:03}.bak"));
        match fs::OpenOptions::new().write(true).create_new(true).open(&destino) {
            Ok(mut f) => {
                let datos = fs::read(archivo).map_err(|e| format!("No pude leer el guardado: {e}"))?;
                std::io::Write::write_all(&mut f, &datos)
                    .map_err(|e| format!("No pude hacer la copia de seguridad: {e}"))?;
                podar(&dir, &nombre, COPIAS_MAX);
                return Ok(destino);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("No pude hacer la copia de seguridad: {e}")),
        }
    }
    Err("No pude hacer la copia de seguridad".into())
}

/// Copias que se guardan por partida; las más viejas se borran (antes crecían sin límite).
pub const COPIAS_MAX: usize = 30;

/// Deja solo las `max` copias más nuevas de `archivo` en `dir` (los nombres llevan la hora, así que ordenar = por fecha).
pub fn podar(dir: &Path, archivo: &str, max: usize) {
    let mut v: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(d) => d
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.file_name().is_some_and(|n| es_copia_de(&n.to_string_lossy(), archivo)))
            .collect(),
        Err(_) => return,
    };
    if v.len() <= max {
        return;
    }
    v.sort();
    for p in &v[..v.len() - max] {
        let _ = fs::remove_file(p);
    }
}

/// La copia más reciente de un guardado.
pub fn ultima_copia(save: &Path, archivo: &str) -> Option<PathBuf> {
    let mut v: Vec<PathBuf> = fs::read_dir(save.join("rex_copias"))
        .ok()?
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| es_copia_de(&n.to_string_lossy(), archivo))
        })
        .collect();
    v.sort();
    v.pop()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn podar_deja_las_mas_nuevas() {
        let dir = std::env::temp_dir().join(format!("rex_podar_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        for i in 0..5 {
            fs::write(dir.join(format!("file1.rpgsave.{i:016}.bak")), b"x").unwrap();
        }
        fs::write(dir.join("file10.rpgsave.0000000000000000.bak"), b"x").unwrap();
        podar(&dir, "file1.rpgsave", 2);
        let mut q: Vec<String> = fs::read_dir(&dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        q.sort();
        assert_eq!(q, ["file1.rpgsave.0000000000000003.bak", "file1.rpgsave.0000000000000004.bak", "file10.rpgsave.0000000000000000.bak"]);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn la_copia_no_se_confunde_de_archivo() {
        assert!(es_copia_de("save.0000000000000003.bak", "save"));
        assert!(!es_copia_de("save.dat.0000000000000003.bak", "save"));
        assert!(!es_copia_de("file10.rpgsave.0000000000000003.bak", "file1.rpgsave"));
    }

    #[test]
    fn el_nivel_lleva_su_experiencia() {
        let d = std::env::temp_dir().join(format!("rex_exp_{}", std::process::id()));
        fs::create_dir_all(d.join("data")).unwrap();
        fs::write(d.join("data/Classes.json"), r#"[null,{"id":1,"expParams":[30,20,30,30]}]"#).unwrap();
        let mut g = guardado();
        g["actors"]["_data"]["@a"][1]["_classId"] = 1.into();
        g["actors"]["_data"]["@a"][1]["_exp"] = json!({"1": 200});
        let c = Cambios {
            personajes: vec![Personaje { indice: 1, nombre: String::new(), nivel: 50, hp: 0, mp: -1, habilidades: None }],
            ..Default::default()
        };
        assert_eq!(aplicar(&mut g, &c), ["Alice: nivel 50"]);
        ajustar_exp(&mut g, &c, &d.join("save"));
        // Los números salen de la fórmula del propio motor, ejecutada en JavaScript.
        assert_eq!(exp_de_nivel(&[30.0, 20.0, 30.0, 30.0], 2), 50);
        assert_eq!(g["actors"]["_data"]["@a"][1]["_exp"]["1"], 529492);
        let _ = fs::remove_dir_all(&d);
    }

    fn guardado() -> Value {
        json!({
            "party": {"@": "Game_Party", "_gold": 120, "_items": {"1": 3}, "_weapons": {}, "_armors": {}, "_actors": {"@a": [1]}},
            "actors": {"_data": {"@a": [null, {"_name": "Alice", "_level": 4, "_hp": 80, "_mp": 10}, {"_name": "Bob", "_level": 2}]}},
            "variables": {"_data": [null, 5]},
            "switches": {"_data": {"@a": [null, true]}}
        })
    }

    #[test]
    fn ida_y_vuelta_mv_y_mz() {
        for v in [Version::Mv, Version::Mz] {
            let g = guardado();
            let b = codificar(&g, v).unwrap();
            assert_eq!(decodificar(&b, v).unwrap(), g);
        }
    }

    #[test]
    fn lee_y_cambia() {
        let mut g = guardado();
        let n = Nombres {
            objetos: vec!["".into(), "Poción".into(), "Éter".into()],
            armas: vec![],
            armaduras: vec![],
            habilidades: vec!["".into(), "Fuego".into()],
            variables: vec!["".into(), "".into(), "".into(), "Alice Affection".into()],
            interruptores: vec![],
        };
        let e = leer_estado(&g, &n);
        assert_eq!(e.oro, 120);
        assert_eq!(e.objetos.len(), 2);
        assert_eq!(e.personajes.len(), 1); // Bob no está en el grupo
        let c = Cambios {
            oro: Some(99999),
            objetos: vec![Objeto {
                tipo: "objeto".into(),
                id: 2,
                nombre: "Éter".into(),
                cantidad: 99,
            }],
            personajes: vec![Personaje {
                indice: 1,
                nombre: String::new(),
                nivel: 50,
                hp: 0,
                mp: -1,
                habilidades: Some(vec![3, 1, 3]),
            }],
            variables: vec![Valor {
                id: 3,
                nombre: String::new(),
                valor: json!(7),
            }],
            interruptores: vec![Valor {
                id: 1,
                nombre: String::new(),
                valor: json!(false),
            }],
        };
        aplicar(&mut g, &c);
        assert_eq!(g["party"]["_gold"], 99999);
        assert_eq!(g["party"]["_items"]["2"], 99);
        assert_eq!(g["actors"]["_data"]["@a"][1]["_level"], 50);
        assert_eq!(g["variables"]["_data"][3], 7);
        assert_eq!(g["switches"]["_data"]["@a"][1], false);
        assert_eq!(g["actors"]["_data"]["@a"][1]["_skills"], json!([1, 3]));
        assert_eq!(leer_estado(&g, &n).relaciones, vec![3]);
        assert!(es_relacion("好感度") && es_relacion("Lily Love") && !es_relacion("Gold found"));
    }
}

/// Salida de `LZString.compressToBase64` del motor de MV (corescript) para textos de varios largos.
#[cfg(test)]
#[test]
fn partida_mv_como_la_escribe_el_juego() {
    for (texto, del_juego) in [
        ("{\"oro\":350}", "N4Ig9gTmIFwMwFYAMBfIAA=="),
        ("{\"oro\":351}ñx", "N4Ig9gTmIFwMwFYCMBfAjwDyAAA="),
        ("{\"oro\":352}ññxx", "N4Ig9gTmIFwMwFYBMBfAj2gHpoA="),
        ("{\"oro\":353}xxx", "N4Ig9gTmIFwMwFY4F8Ae6gAA"),
        ("{\"oro\":354}ñxxxx", "N4Ig9gTmIFwMwFYAsBfAjwDyxoA="),
        ("{\"oro\":355}ññxxxxx", "N4Ig9gTmIFwMwFYEF8CPqAeWtAA="),
        ("{\"oro\":356}xxxxxx", "N4Ig9gTmIFwMwFYBsBfAHhzQ"),
        ("{\"oro\":357}ñxxxxxxx", "N4Ig9gTmIFwMwFYDsBfAjwDy9jQAAA=="),
    ] {
        assert_eq!(lz_base64(texto), del_juego, "{texto}");
    }
}

/// Compatibilidad real con los guardados que hace el propio juego (creados con lz-string y pako de JS).
/// `REX_SAVE_MV=... REX_SAVE_MZ=... cargo test -- --ignored compatibles_con_js`
#[cfg(test)]
#[test]
#[ignore]
fn compatibles_con_js() {
    for (var, v) in [("REX_SAVE_MV", Version::Mv), ("REX_SAVE_MZ", Version::Mz)] {
        let ruta = std::env::var(var).unwrap();
        let mut g = decodificar(&fs::read(&ruta).unwrap(), v).unwrap();
        assert_eq!(g["party"]["_gold"], 350);
        g["party"]["_gold"] = 777.into();
        fs::write(format!("{ruta}.rex"), codificar(&g, v).unwrap()).unwrap();
    }
}
