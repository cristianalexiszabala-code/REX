//! Perfiles de juegos concretos (dentro de su motor) que guardan la partida a su manera.
//! Todos devuelven una "ficha": secciones con campos numéricos y una explicación para el usuario.
//! - Planet Lust (Skullgear): .bin = 4 bytes de largo + XML cifrado en bloques de 64 bytes.
//! - Price for Freedom (Unity): .jpg = captura JPG + \0 + JSON de estado + \0 + JSON de metadatos.

use regex::Regex;
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

#[derive(Serialize, Clone, Debug)]
pub struct Campo {
    pub clave: String,
    pub nombre: String,
    pub valor: f64,
    pub min: f64,
    pub max: f64,
    pub entero: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct Seccion {
    pub titulo: String,
    pub explica: String,
    pub campos: Vec<Campo>,
}

#[derive(Serialize, Clone, Debug)]
pub struct Ficha {
    pub perfil: String,
    pub secciones: Vec<Seccion>,
}

fn campo(
    clave: impl Into<String>,
    nombre: impl Into<String>,
    valor: f64,
    min: f64,
    max: f64,
    entero: bool,
) -> Campo {
    Campo {
        clave: clave.into(),
        nombre: nombre.into(),
        valor,
        min,
        max,
        entero,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Perfil {
    PlanetLust,
    PriceForFreedom,
    Forestia,
    /// Modo historia (ver gtav.rs). Legacy y Enhanced guardan en carpetas distintas.
    GtaV,
    GtaVEnhanced,
}

impl Perfil {
    pub fn nombre(self) -> &'static str {
        match self {
            Perfil::PlanetLust => "Planet Lust",
            Perfil::PriceForFreedom => "Price for Freedom",
            Perfil::Forestia => "Forestia",
            Perfil::GtaV => "GTA V (modo historia)",
            Perfil::GtaVEnhanced => "GTA V Enhanced (modo historia)",
        }
    }
    /// ¿Este archivo es una partida de este perfil?
    pub fn es_partida(self, nombre: &str) -> bool {
        let n = nombre.to_lowercase();
        match self {
            Perfil::PlanetLust => n.ends_with(".bin") && n.starts_with("planet_lust"),
            Perfil::PriceForFreedom => n.ends_with(".jpg"),
            Perfil::Forestia => n.starts_with("file") && n.ends_with(".rmmzsave"),
            Perfil::GtaV | Perfil::GtaVEnhanced => super::gtav::es_partida(nombre),
        }
    }
    pub fn es_gtav(self) -> bool {
        matches!(self, Perfil::GtaV | Perfil::GtaVEnhanced)
    }
}

/// Reconoce el juego por el nombre de su carpeta o de su .exe y devuelve dónde guarda.
pub fn detectar(carpeta: &Path) -> Option<(Perfil, PathBuf)> {
    if forestia::es_forestia(carpeta) {
        let base = if carpeta.join("www/js").is_dir() { carpeta.join("www") } else { carpeta.to_path_buf() };
        return Some((Perfil::Forestia, base.join("save")));
    }
    for (exe, p) in [(super::gtav::EXE_ENHANCED, Perfil::GtaVEnhanced), (super::gtav::EXE, Perfil::GtaV)] {
        if carpeta.join(exe).is_file() {
            return Some((p, super::gtav::carpeta_partidas(p == Perfil::GtaVEnhanced)?));
        }
    }
    let mut nombres = vec![carpeta
        .to_string_lossy()
        .to_lowercase()
        .replace([' ', '_', '-'], "")];
    for e in std::fs::read_dir(carpeta).ok()?.flatten() {
        nombres.push(
            e.file_name()
                .to_string_lossy()
                .to_lowercase()
                .replace([' ', '_', '-'], ""),
        );
    }
    let hay = |t: &str| nombres.iter().any(|n| n.contains(t));
    let casa = std::env::var("USERPROFILE").ok().map(PathBuf::from)?;
    if hay("priceforfreedom") {
        return Some((
            Perfil::PriceForFreedom,
            casa.join("AppData/LocalLow/TeamDeadDeer/PriceForFreedom"),
        ));
    }
    if hay("planetlust") {
        let roaming = std::env::var("APPDATA")
            .map(PathBuf::from)
            .unwrap_or(casa.join("AppData/Roaming"));
        return Some((Perfil::PlanetLust, roaming.join("Skullgear/Planet Lust")));
    }
    None
}

/// `juego`: carpeta del juego (para leer nombres de personajes y objetos, si hace falta).
pub fn leer(p: Perfil, bytes: &[u8], juego: Option<&Path>) -> Result<Ficha, String> {
    match p {
        Perfil::Forestia => forestia::ficha(bytes, juego),
        Perfil::PlanetLust => pl::ficha(&pl::decodificar(bytes)?),
        Perfil::PriceForFreedom => pff::ficha(&pff::Guardado::leer(bytes)?),
        Perfil::GtaV | Perfil::GtaVEnhanced => super::gtav::ficha(bytes, juego.ok_or("Falta la carpeta del juego")?, p.nombre()),
    }
}

/// Aplica los cambios y devuelve los bytes nuevos (ya comprobados) y la lista de lo hecho.
/// Estado JSON de una partida de Price for Freedom (para el informe de misiones).
pub fn estado_pff(bytes: &[u8]) -> Result<Value, String> {
    Ok(pff::Guardado::leer(bytes)?.estado)
}

pub fn aplicar(
    p: Perfil,
    bytes: &[u8],
    cambios: &HashMap<String, f64>,
    juego: Option<&Path>,
) -> Result<(Vec<u8>, Vec<String>), String> {
    match p {
        Perfil::Forestia => forestia::aplicar(bytes, cambios, juego),
        Perfil::GtaV | Perfil::GtaVEnhanced => super::gtav::aplicar(bytes, cambios, juego.ok_or("Falta la carpeta del juego")?),
        Perfil::PlanetLust => {
            let (texto, hecho) = pl::aplicar(&pl::decodificar(bytes)?, cambios)?;
            let nuevo = pl::codificar(&texto);
            if pl::decodificar(&nuevo)? != texto {
                return Err("La comprobación final falló; no se escribió nada".into());
            }
            Ok((nuevo, hecho))
        }
        Perfil::PriceForFreedom => {
            let mut g = pff::Guardado::leer(bytes)?;
            let hecho = pff::aplicar(&mut g, cambios)?;
            let nuevo = g.escribir()?;
            pff::Guardado::leer(&nuevo)?;
            Ok((nuevo, hecho))
        }
    }
}

/// Planet Lust.
mod pl {
    use super::*;

    pub fn decodificar(d: &[u8]) -> Result<String, String> {
        if d.len() < 4 || u32::from_le_bytes([d[0], d[1], d[2], d[3]]) as usize != d.len() - 4 {
            return Err("No parece un guardado de Planet Lust".into());
        }
        let mut salida = Vec::with_capacity(d.len());
        for (n, bloque) in d[4..].chunks(64).enumerate() {
            let clave = (0xC0i32 - 16 * n as i32).rem_euclid(256) as u8;
            let b: Vec<u8> = bloque.iter().map(|x| x.wrapping_add(clave)).collect();
            let giro = (23 + 2 * n) % b.len();
            salida.extend_from_slice(&b[giro..]);
            salida.extend_from_slice(&b[..giro]);
        }
        let t =
            String::from_utf8(salida).map_err(|_| "El guardado de Planet Lust no se pudo leer")?;
        if !t.contains("<dandy_save_data") {
            return Err("El guardado de Planet Lust no tiene el formato esperado".into());
        }
        Ok(t)
    }

    pub fn codificar(texto: &str) -> Vec<u8> {
        let plano = texto.as_bytes();
        let mut out = (plano.len() as u32).to_le_bytes().to_vec();
        for (n, bloque) in plano.chunks(64).enumerate() {
            let giro = (23 + 2 * n) % bloque.len();
            let corte = bloque.len() - giro;
            let clave = (0xC0i32 - 16 * n as i32).rem_euclid(256) as u8;
            out.extend(
                bloque[corte..]
                    .iter()
                    .chain(&bloque[..corte])
                    .map(|b| b.wrapping_sub(clave)),
            );
        }
        out
    }

    static TAG: LazyLock<Regex> = LazyLock::new(|| {
        Regex::new(r#"<(/?)([A-Za-z_][\w]*)((?:\s+[\w]+="[^"]*")*)\s*(/?)>"#).unwrap()
    });
    static ATTR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"([\w]+)="([^"]*)""#).unwrap());

    /// Objetos que se pueden cambiar sin riesgo (sin herramientas, armas ni objetos de historia).
    const PERMITIDOS: &[u32] = &[
        0, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 30, 31, 32, 33, 34, 35, 36,
        37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69,
        70, 71, 72, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 90, 91, 92, 93, 94, 95, 96, 97,
        98, 99, 120, 121, 122,
    ];

    fn nombre_objeto(id: u32) -> String {
        let n = match id {
            0 => "Cola Bozo",
            10 => "Semilla de tomate",
            11 => "Semilla de zanahoria",
            12 => "Semilla de lechuga",
            13 => "Semilla de pepino",
            14 => "Semilla de papa",
            15 => "Semilla de berenjena",
            16 => "Semilla de sandía",
            17 => "Semilla de aguacate",
            18 => "Semilla de Kailit",
            19 => "Semilla de Zeytion",
            20 => "Semilla de Tamon",
            21 => "Semilla de Jadabian",
            22 => "Semilla de Luxaela",
            23 => "Semilla de Solite",
            24 => "Semilla de Darknut",
            30 => "Tomate",
            31 => "Zanahoria",
            32 => "Lechuga",
            33 => "Pepino",
            34 => "Papa",
            35 => "Berenjena",
            36 => "Sandía",
            37 => "Aguacate",
            38 => "Kailit",
            39 => "Zeytion",
            40 => "Tamon",
            41 => "Jadabian",
            42 => "Luxaela",
            43 => "Solite",
            44 => "Darknut",
            45 => "Fertilizante",
            46 => "Superfertilizante",
            57 => "Cromo",
            58 => "Barra de cromo",
            59 => "Cobalto",
            60 => "Barra de cobalto",
            61 => "Cobre",
            62 => "Barra de cobre",
            63 => "Europio",
            64 => "Barra de europio",
            65 => "Oro",
            66 => "Barra de oro",
            67 => "Hierro",
            68 => "Barra de hierro",
            69 => "Litio",
            70 => "Barra de litio",
            71 => "Molibdeno",
            72 => "Barra de molibdeno",
            75 => "Níquel",
            76 => "Barra de níquel",
            77 => "Niobio",
            78 => "Barra de niobio",
            79 => "Sodio",
            80 => "Barra de sodio",
            81 => "Tungsteno",
            82 => "Barra de tungsteno",
            83 => "Piedra",
            84 => "Ladrillo de piedra",
            85 => "Semillas fosilizadas",
            86 => "Batería",
            90 => "Tanque de oxígeno",
            91 => "Café",
            92 => "Munición solar",
            93 => "Munición de plasma",
            94 => "Munición Fat Boy",
            95 => "Barra de proteína",
            96 => "Sándwich",
            97 => "Ensalada",
            98 => "Sopa",
            99 => "Sopa picante",
            120 => "Intestinos",
            121 => "Baba",
            122 => "Esencia oscura",
            _ => return format!("Objeto {id}"),
        };
        n.to_string()
    }

    /// (sección, campo, inicio, fin) de cada número editable dentro del XML.
    fn editables(texto: &str) -> Vec<(usize, Campo, usize, usize)> {
        let mut pila: Vec<String> = Vec::new();
        let mut cuenta: HashMap<String, usize> = HashMap::new();
        let mut almacen = 0;
        let mut v = Vec::new();
        for m in TAG.captures_iter(texto) {
            let (cierre, etiqueta, solo) = (&m[1], &m[2], &m[4]);
            if !cierre.is_empty() {
                pila.pop();
                continue;
            }
            let mut ruta: Vec<&str> = pila.iter().skip(1).map(String::as_str).collect();
            ruta.push(etiqueta);
            let ruta = ruta.join("/");
            let n = {
                let c = cuenta.entry(ruta.clone()).or_default();
                *c += 1;
                *c
            };
            let attrs = m.get(3).unwrap();
            let valores: HashMap<&str, (String, usize, usize)> = ATTR
                .captures_iter(attrs.as_str())
                .map(|a| {
                    (
                        a.get(1).unwrap().as_str(),
                        (
                            a[2].to_string(),
                            attrs.start() + a.get(2).unwrap().start(),
                            attrs.start() + a.get(2).unwrap().end(),
                        ),
                    )
                })
                .collect();
            let num = |k: &str| {
                valores
                    .get(k)
                    .and_then(|(s, i, f)| s.parse::<f64>().ok().map(|x| (x, *i, *f)))
            };
            match ruta.as_str() {
                "status" => {
                    for (k, nom) in [("energy", "Energía"), ("oxygen", "Oxígeno")] {
                        if let Some((x, i, f)) = num(k) {
                            v.push((
                                0,
                                campo(format!("status/{k}"), nom, x, 0.0, 999_999.0, true),
                                i,
                                f,
                            ));
                        }
                    }
                }
                "relationships/relationship" => {
                    if let (Some(id), Some((x, i, f))) = (valores.get("id"), num("value")) {
                        v.push((
                            1,
                            campo(
                                format!("rel/{}", id.0),
                                format!("Personaje {}", id.0),
                                x,
                                0.0,
                                999_999.0,
                                true,
                            ),
                            i,
                            f,
                        ));
                    }
                }
                "items/inventory/item_slots/slot"
                | "items/placeables/stashes/stash/item_slots/slot" => {
                    if ruta.starts_with("items/inventory") && n == 1 {
                        almacen = 0;
                    }
                    let id: i64 = valores
                        .get("id")
                        .and_then(|x| x.0.parse().ok())
                        .unwrap_or(-1);
                    if id >= 0 && PERMITIDOS.contains(&(id as u32)) {
                        if let Some((x, i, f)) = num("count") {
                            let donde = if ruta.starts_with("items/inventory") {
                                "Inventario".to_string()
                            } else {
                                format!("Almacén {}", (n - 1) / 30 + 1)
                            };
                            let _ = almacen;
                            v.push((
                                2,
                                campo(
                                    format!("{ruta}#{n}"),
                                    format!("{} · {donde}", nombre_objeto(id as u32)),
                                    x,
                                    1.0,
                                    999.0,
                                    true,
                                ),
                                i,
                                f,
                            ));
                        }
                    }
                }
                _ => {}
            }
            if solo.is_empty() {
                pila.push(etiqueta.to_string());
            }
        }
        v
    }

    pub fn ficha(texto: &str) -> Result<Ficha, String> {
        let mut secciones = vec![
            Seccion { titulo: "⚡ Personaje".into(), explica: "Energía y oxígeno actuales de tu personaje. Con más energía puedes trabajar y explorar más tiempo antes de desmayarte; con más oxígeno aguantas más en zonas sin aire.".into(), campos: vec![] },
            Seccion { titulo: "❤ Relaciones".into(), explica: "Cuánto te aprecia cada personaje. Subirlo desbloquea escenas y conversaciones. El juego las guarda por número de personaje (0, 1, 2…): sube de poco en poco y comprueba en el juego quién cambió.".into(), campos: vec![] },
            Seccion { titulo: "🎒 Inventario y almacenes".into(), explica: "Cantidad de cada objeto que ya tienes (máximo 999). Las herramientas, armas y objetos de historia no se tocan para no dañar la partida.".into(), campos: vec![] },
        ];
        for (s, c, _, _) in editables(texto) {
            secciones[s].campos.push(c);
        }
        Ok(Ficha {
            perfil: Perfil::PlanetLust.nombre().into(),
            secciones,
        })
    }

    pub fn aplicar(
        texto: &str,
        cambios: &HashMap<String, f64>,
    ) -> Result<(String, Vec<String>), String> {
        let mut t = texto.to_string();
        let mut hecho = Vec::new();
        // De atrás hacia delante, así las posiciones anteriores no se mueven.
        let mut lista = editables(texto);
        lista.sort_by(|a, b| b.2.cmp(&a.2));
        for (_, c, i, f) in lista {
            if let Some(&nuevo) = cambios.get(&c.clave) {
                let nuevo = nuevo.round().clamp(c.min, c.max) as i64;
                if nuevo as f64 != c.valor {
                    t.replace_range(i..f, &nuevo.to_string());
                    hecho.push(format!("{}: {} → {nuevo}", c.nombre, c.valor));
                }
            }
        }
        Ok((t, hecho))
    }
}

/// Price for Freedom.
mod pff {
    use super::*;

    pub struct Guardado {
        jpg: Vec<u8>,
        pub estado: Value,
        meta: Value,
    }

    impl Guardado {
        pub fn leer(raw: &[u8]) -> Result<Guardado, String> {
            if raw.len() < 4 || raw[..2] != [0xFF, 0xD8] {
                return Err("No parece un guardado de Price for Freedom".into());
            }
            let fin = raw
                .windows(2)
                .rposition(|w| w == [0xFF, 0xD9])
                .ok_or("Guardado sin imagen")?
                + 2;
            let texto =
                std::str::from_utf8(&raw[fin..]).map_err(|_| "El guardado no es texto válido")?;
            let mut docs = Vec::new();
            let mut resto = texto;
            loop {
                resto = resto.trim_start_matches(['\0', ' ', '\r', '\n', '\t']);
                if resto.is_empty() {
                    break;
                }
                let mut it = serde_json::Deserializer::from_str(resto).into_iter::<Value>();
                let v = it
                    .next()
                    .ok_or("Guardado incompleto")?
                    .map_err(|e| format!("Guardado dañado: {e}"))?;
                let usado = it.byte_offset();
                docs.push(v);
                resto = &resto[usado..];
            }
            if docs.len() != 2 || docs[0].get("characters").is_none() {
                return Err("Estructura inesperada (¿otra versión del juego?)".into());
            }
            let meta = docs.pop().unwrap();
            let estado = docs.pop().unwrap();
            if meta.get("screenshotSize").and_then(Value::as_u64) != Some(fin as u64) {
                return Err("El tamaño de la captura no coincide; no se toca este guardado".into());
            }
            Ok(Guardado {
                jpg: raw[..fin].to_vec(),
                estado,
                meta,
            })
        }

        pub fn escribir(&self) -> Result<Vec<u8>, String> {
            let mut b = self.jpg.clone();
            b.push(0);
            b.extend(serde_json::to_vec(&self.estado).map_err(|e| e.to_string())?);
            b.push(0);
            b.extend(serde_json::to_vec(&self.meta).map_err(|e| e.to_string())?);
            Ok(b)
        }
    }

    const PRINCIPALES: &[(&str, &str)] = &[
        ("MainCharacter", "Protagonista"),
        ("Said", "Said"),
        ("Clementine", "Clementine"),
    ];
    const CAMPOS: &[(&str, &str, f64, f64)] = &[
        ("money", "💰 Dinero", 0.0, 9_999_999.0),
        (
            "experience",
            "⭐ Experiencia (sube de nivel al cargar)",
            0.0,
            9_999_999.0,
        ),
        ("actionPointsTotal", "Puntos de acción máximos", 1.0, 99.0),
        ("staminaTotal", "Resistencia máxima", 1.0, 99.0),
        ("inventoryCapacity", "Capacidad del inventario", 1.0, 9999.0),
    ];
    const LIMBS: &[(&str, &str)] = &[
        ("2", "Cabeza y tronco"),
        ("4", "Brazos"),
        ("8", "Piernas"),
        ("16", "Otra extremidad"),
    ];

    /// Datos sacados del propio juego (AssetBundles, v0.39.8): coste de cada habilidad y
    /// de cada nivel de sus mejoras, objetos que se pueden añadir y puntos iniciales.
    static DATOS: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("pff_datos.json")).unwrap_or_default());

    /// Reglas del juego (descompilado con Cpp2IL, GameData+Character y Character):
    /// - Nivel = floor(experience / 100) + 1  (Experiences.ExperiencePerLevel = 100)
    /// - Puntos libres = Nivel − gastados + iniciales − 1  (levelPointsPerLevel = 1)
    /// - Al comprar o quitar una habilidad el juego recalcula
    ///   gastados = Σ skills[].levelPointsSpent, así que editar `skillLevelPointsSpent`
    ///   no sirve (se pierde). Lo correcto es subir la experiencia.
    const EXP_POR_NIVEL: f64 = 100.0;

    fn base_puntos(id: &str) -> f64 {
        DATOS["base_puntos"][id].as_f64().unwrap_or(4.0)
    }

    /// Lo que el juego cree que se ha gastado (igual que UpdateSkillLevelPointsSpent).
    fn gastados(pj: &Value) -> f64 {
        pj["skills"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| match s["levelPointsSpent"].as_f64() {
                Some(x) if x >= 0.0 => x,
                _ => coste_habilidad(s),
            })
            .sum()
    }

    /// Coste real de una habilidad con sus mejoras (igual que Skill.UpdateLevelPointsSpent).
    fn coste_habilidad(s: &Value) -> f64 {
        let h = &DATOS["habilidades"][s["skillId"].as_str().unwrap_or("")];
        let mut c = h["coste"].as_f64().unwrap_or(0.0);
        for u in s["upgrades"].as_array().into_iter().flatten() {
            let niveles = h["mejoras"][u["skillUpgradeId"].as_str().unwrap_or("")].as_array().cloned().unwrap_or_default();
            let n = u["level"].as_u64().unwrap_or(0) as usize;
            c += niveles.iter().take(n).filter_map(Value::as_f64).sum::<f64>();
        }
        c
    }

    fn max_nivel_mejora(skill: &str, mejora: &str) -> f64 {
        DATOS["habilidades"][skill]["mejoras"][mejora].as_array().map_or(10.0, |l| l.len().max(1) as f64)
    }

    fn libres(id: &str, pj: &Value) -> f64 {
        let nivel = (pj["experience"].as_f64().unwrap_or(0.0) / EXP_POR_NIVEL).floor() + 1.0;
        (nivel - gastados(pj) + base_puntos(id) - 1.0).max(0.0)
    }

    fn nombre_legible(id: &str) -> String {
        let mut s = String::new();
        for (i, c) in id.replace('_', " ").chars().enumerate() {
            if i > 0 && c.is_uppercase() && !s.ends_with(' ') {
                s.push(' ');
            }
            s.push(c);
        }
        s
    }

    /// Rango del Gremio de Cazadores: son etiquetas de la misión "HuntersGuild"
    /// (QuestData HuntersGuild: SilverRank = "The player is silver rank", GoldRank = oro).
    /// Sin etiqueta = cobre. 0 = cobre, 1 = plata, 2 = oro.
    fn mision_gremio(e: &Value) -> Option<usize> {
        e["quests"]["keys"].as_array()?.iter().position(|k| k.as_str() == Some("HuntersGuild"))
    }

    fn rango_gremio(e: &Value) -> Option<f64> {
        let tags = e["quests"]["values"][mision_gremio(e)?]["tags"].as_array()?;
        let tiene = |t: &str| tags.iter().any(|x| x.as_str() == Some(t));
        Some(if tiene("GoldRank") { 2.0 } else if tiene("SilverRank") { 1.0 } else { 0.0 })
    }

    fn personajes(e: &Value) -> Vec<(usize, String, &Value)> {
        let c = &e["characters"];
        let claves = c["keys"].as_array().cloned().unwrap_or_default();
        c["values"]
            .as_array()
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(i, pj)| {
                let id = claves.get(i).and_then(Value::as_str).unwrap_or("");
                let nombre = PRINCIPALES
                    .iter()
                    .find(|(k, _)| *k == id)
                    .map(|(_, n)| n.to_string());
                (nombre.is_some() || pj["experience"].as_f64().unwrap_or(0.0) > 0.0)
                    .then(|| (i, nombre.unwrap_or(id.to_string()), pj))
            })
            .collect()
    }

    fn es_entero(v: &Value) -> bool {
        v.is_i64() || v.is_u64()
    }

    pub fn ficha(g: &Guardado) -> Result<Ficha, String> {
        let mut secciones = Vec::new();
        for (i, nombre, pj) in personajes(&g.estado) {
            let mut s = Seccion {
                titulo: format!("🧑 {nombre}"),
                explica: "Dinero, experiencia y límites del personaje. Cada 100 de experiencia es 1 nivel y cada nivel da 1 punto de habilidad. Si en Opciones está «los compañeros copian la experiencia del jugador», cambia solo la del protagonista.".into(),
                campos: vec![],
            };
            for (k, n, lo, hi) in CAMPOS {
                if let Some(x) = pj[*k].as_f64() {
                    s.campos.push(campo(
                        format!("pj/{i}/{k}"),
                        *n,
                        x,
                        *lo,
                        *hi,
                        es_entero(&pj[*k]),
                    ));
                }
            }
            let id = g.estado["characters"]["keys"][i].as_str().unwrap_or("").to_string();
            if pj["skills"].is_array() {
                s.campos.push(campo(
                    format!("pj/{i}/libres"),
                    "🎯 Puntos de habilidad libres (REX sube la experiencia lo justo: así el juego no los borra al comprar)",
                    libres(&id, pj),
                    0.0,
                    500.0,
                    true,
                ));
            }
            // Las extremidades guardan estado de combate: fuera de combate todo vale 0.
            // Si alguien las subió (p. ej. con «Todo al máximo») el personaje queda raro y
            // pega muy poco; este campo las deja como el juego las espera.
            let rotas = pj["limbs"]["values"].as_array().into_iter().flatten().any(|l| {
                ["health", "defense", "bleedDamage", "healthBase", "defenseBase"].iter().any(|k| l[*k].as_f64().unwrap_or(0.0) != 0.0)
            });
            if rotas {
                s.campos.push(campo(
                    format!("pj/{i}/curar"),
                    "🩹 Arreglar extremidades (pon 1: vuelve a dejarlas como el juego las espera; sirve si pega muy poco tras «Todo al máximo»)",
                    0.0,
                    0.0,
                    1.0,
                    true,
                ));
            }
            secciones.push(s);
            let mut h = Seccion {
                titulo: format!("✨ Habilidades de {nombre}"),
                explica: "Nivel de cada mejora de habilidad, con el máximo real del juego. Cambiarlo aquí es gratis: no gasta puntos.".into(),
                campos: vec![],
            };
            for (si, sk) in pj["skills"].as_array().into_iter().flatten().enumerate() {
                let sid = sk["skillId"].as_str().unwrap_or("habilidad");
                for (ui, up) in sk["upgrades"].as_array().into_iter().flatten().enumerate() {
                    if let Some(x) = up["level"].as_f64() {
                        let uid = up["skillUpgradeId"].as_str().unwrap_or("mejora");
                        h.campos.push(campo(
                            format!("pj/{i}/skill/{si}/{ui}"),
                            format!("{sid} · {uid}"),
                            x,
                            1.0,
                            max_nivel_mejora(sid, uid),
                            true,
                        ));
                    }
                }
            }
            if !h.campos.is_empty() {
                secciones.push(h);
            }
            let mut o = Seccion {
                titulo: format!("🎒 Objetos de {nombre}"),
                explica: "Cuántas unidades hay en cada montón del inventario (1 a 999).".into(),
                campos: vec![],
            };
            for (ii, it) in pj["items"].as_array().into_iter().flatten().enumerate() {
                if let Some(x) = it["itemStack"].as_f64() {
                    o.campos.push(campo(
                        format!("pj/{i}/item/{ii}"),
                        it["itemId"].as_str().unwrap_or("objeto"),
                        x,
                        1.0,
                        999.0,
                        true,
                    ));
                }
            }
            if !o.campos.is_empty() {
                secciones.push(o);
            }
            if id == "MainCharacter" {
                let tiene: Vec<&str> = pj["items"].as_array().into_iter().flatten().filter_map(|x| x["itemId"].as_str()).collect();
                let mut n = Seccion {
                    titulo: "➕ Añadir objetos nuevos".into(),
                    explica: "Pon cuántos quieres y REX los mete en tu inventario. Sin objetos de misión ni llaves, para no romper la historia.".into(),
                    campos: vec![],
                };
                for ob in DATOS["objetos"].as_array().into_iter().flatten() {
                    let oid = ob["id"].as_str().unwrap_or("");
                    if !oid.is_empty() && !tiene.contains(&oid) {
                        n.campos.push(campo(format!("pj/{i}/nuevo/{oid}"), nombre_legible(oid), 0.0, 0.0, 999.0, true));
                    }
                }
                if !n.campos.is_empty() {
                    secciones.push(n);
                }
            }
        }
        if let Some(r) = rango_gremio(&g.estado) {
            secciones.push(Seccion {
                titulo: "🏹 Gremio de Cazadores".into(),
                explica: "Rango en el gremio: 0 = cobre, 1 = plata, 2 = oro. Con plata se desbloquean las cacerías de plata (te saltas la misión de ascenso de los trogloditas). El juego aún no tiene contenido de oro: ponerlo no cambia nada por ahora. No toca tus misiones ni tu progreso.".into(),
                campos: vec![campo("gremio/rango", "Rango (0 cobre · 1 plata · 2 oro)", r, 0.0, 2.0, true)],
            });
        }
        if let Some(d) = g.estado["timeDays"].as_f64() {
            secciones.push(Seccion {
                titulo: "📅 Partida".into(),
                explica: "Día actual de la partida.".into(),
                campos: vec![campo("dias", "Día", d, 0.0, 99_999.0, true)],
            });
        }
        Ok(Ficha {
            perfil: Perfil::PriceForFreedom.nombre().into(),
            secciones,
        })
    }

    /// `destino` es None si el campo no existe en esta partida (nunca entra en pánico).
    fn poner(destino: Option<&mut Value>, valor: f64, lo: f64, hi: f64) -> Option<(f64, f64)> {
        let destino = destino?;
        let antes = destino.as_f64()?;
        let v = valor.clamp(lo, hi);
        if (antes - v).abs() < 1e-9 {
            return None;
        }
        *destino = if es_entero(destino) {
            Value::from(v.round() as i64)
        } else {
            Value::from(v)
        };
        Some((antes, v))
    }

    pub fn aplicar(
        g: &mut Guardado,
        cambios: &HashMap<String, f64>,
    ) -> Result<Vec<String>, String> {
        let mut hecho = Vec::new();
        // Primero los cambios normales; luego puntos libres (dependen de las habilidades) y objetos nuevos.
        let mut orden: Vec<(&String, f64)> = cambios.iter().map(|(k, v)| (k, *v)).collect();
        orden.sort_by_key(|(k, _)| k.contains("/libres") || k.contains("/nuevo/"));
        for (clave, valor) in orden {
            let p: Vec<&str> = clave.split('/').collect();
            let r = match p.as_slice() {
                ["pj", i, "libres"] => {
                    let i: usize = i.parse().map_err(|_| "clave")?;
                    let id = g.estado["characters"]["keys"][i].as_str().unwrap_or("").to_string();
                    let pj = g.estado.pointer_mut(&format!("/characters/values/{i}")).ok_or("Personaje no encontrado")?;
                    let antes = libres(&id, pj);
                    let quiero = valor.round().clamp(0.0, 500.0);
                    let gast = gastados(pj);
                    // Nivel − 1 = gastados − iniciales + libres  →  experiencia mínima para ese nivel.
                    let exp = (EXP_POR_NIVEL * (gast - base_puntos(&id) + quiero)).max(0.0);
                    if (antes - quiero).abs() < 0.5 {
                        None
                    } else {
                        pj["experience"] = if es_entero(&pj["experience"]) { Value::from(exp.round() as i64) } else { Value::from(exp) };
                        // Repara partidas tocadas por versiones viejas de REX: deja el total como lo calcula el juego.
                        if pj.get("skillLevelPointsSpent").is_some() {
                            pj["skillLevelPointsSpent"] = Value::from(gast.round() as i64);
                        }
                        Some((antes, libres(&id, pj)))
                    }
                }
                ["pj", i, "nuevo", oid] => {
                    let i: usize = i.parse().map_err(|_| "clave")?;
                    let n = valor.round().clamp(0.0, 999.0);
                    let ob = DATOS["objetos"].as_array().into_iter().flatten().find(|o| o["id"].as_str() == Some(*oid)).ok_or("Objeto desconocido")?;
                    let dia = g.estado["timeDays"].as_f64().unwrap_or(0.0);
                    let items = g.estado.pointer_mut(&format!("/characters/values/{i}/items")).and_then(Value::as_array_mut).ok_or("Inventario no encontrado")?;
                    if n < 1.0 || items.iter().any(|x| x["itemId"].as_str() == Some(*oid)) {
                        None
                    } else {
                        let pos = (0..).find(|p| !items.iter().any(|x| x["position"].as_i64() == Some(*p))).unwrap_or(0);
                        items.push(serde_json::json!({
                            "itemId": *oid, "itemStack": n as i64, "position": pos,
                            "charges": ob["cargas"].as_i64().unwrap_or(-1), "quality": 1.0, "created": dia
                        }));
                        Some((0.0, n))
                    }
                }
                ["gremio", "rango"] => {
                    let antes = rango_gremio(&g.estado).ok_or("No te has unido al gremio todavía")?;
                    let quiero = valor.round().clamp(0.0, 2.0);
                    if (antes - quiero).abs() < 0.5 {
                        None
                    } else {
                        let qi = mision_gremio(&g.estado).ok_or("Misión del gremio no encontrada")?;
                        let tags = g.estado["quests"]["values"][qi]["tags"].as_array_mut().ok_or("Etiquetas no encontradas")?;
                        tags.retain(|t| !matches!(t.as_str(), Some("SilverRank") | Some("GoldRank")));
                        if quiero >= 1.0 {
                            tags.push(Value::from("SilverRank"));
                        }
                        if quiero >= 2.0 {
                            tags.push(Value::from("GoldRank"));
                        }
                        Some((antes, quiero))
                    }
                }
                ["dias"] => poner(g.estado.get_mut("timeDays"), valor, 0.0, 99_999.0),
                ["pj", i, "curar"] => {
                    if valor < 0.5 {
                        None
                    } else {
                        let i: usize = i.parse().map_err(|_| "clave")?;
                        let mut hubo = false;
                        if let Some(ls) = g.estado.pointer_mut(&format!("/characters/values/{i}/limbs/values")).and_then(Value::as_array_mut) {
                            for l in ls.iter_mut() {
                                for k in ["health", "defense", "bleedDamage", "healthBase", "defenseBase"] {
                                    if l[k].as_f64().unwrap_or(0.0) != 0.0 {
                                        l[k] = serde_json::json!(0.0);
                                        hubo = true;
                                    }
                                }
                            }
                        }
                        hubo.then_some((0.0, 1.0))
                    }
                }
                ["pj", i, "skill", si, ui] => {
                    let (i, si, ui): (usize, usize, usize) = (
                        i.parse().map_err(|_| "clave")?,
                        si.parse().map_err(|_| "clave")?,
                        ui.parse().map_err(|_| "clave")?,
                    );
                    let sid = g.estado.pointer(&format!("/characters/values/{i}/skills/{si}/skillId")).and_then(Value::as_str).unwrap_or("").to_string();
                    let uid = g.estado.pointer(&format!("/characters/values/{i}/skills/{si}/upgrades/{ui}/skillUpgradeId")).and_then(Value::as_str).unwrap_or("").to_string();
                    poner(
                        g.estado.pointer_mut(&format!("/characters/values/{i}/skills/{si}/upgrades/{ui}/level")),
                        valor.round(),
                        1.0,
                        max_nivel_mejora(&sid, &uid),
                    )
                }
                ["pj", i, "item", ii] => {
                    let (i, ii): (usize, usize) = (
                        i.parse().map_err(|_| "clave")?,
                        ii.parse().map_err(|_| "clave")?,
                    );
                    poner(
                        g.estado.pointer_mut(&format!("/characters/values/{i}/items/{ii}/itemStack")),
                        valor.round(),
                        1.0,
                        999.0,
                    )
                }
                ["pj", i, k] => {
                    let i: usize = i.parse().map_err(|_| "clave")?;
                    let (_, _, lo, hi) = CAMPOS
                        .iter()
                        .find(|c| c.0 == *k)
                        .ok_or("Campo desconocido")?;
                    poner(
                        g.estado.pointer_mut(&format!("/characters/values/{i}/{k}")),
                        valor,
                        *lo,
                        *hi,
                    )
                }
                _ => return Err(format!("Cambio desconocido: {clave}")),
            };
            if let Some((a, b)) = r {
                hecho.push(format!("{clave}: {a} → {b}"));
            }
        }
        Ok(hecho)
    }
}

/// Forestia (RPG Maker MZ con los plugins «inazuma»). La partida es un .rmmzsave normal
/// con un objeto extra `life_characterStatus` (afecto, relaciones, oficios, cansancio…).
/// Rangos tomados del propio juego: js/plugins/inazuma/CharacterStatus.js y data/parameter.json.
mod forestia {
    use super::{campo, Campo, Ficha, Perfil, Seccion};
    use crate::cheats::rpgmaker::{codificar, decodificar, Version};
    use serde_json::Value;
    use std::collections::HashMap;
    use std::path::Path;

    /// Experiencia total para cada nivel de oficio (data/WorkLevelExp.json), nivel 1 = índice 0.
    const EXP_NIVEL: [u64; 100] = [
        0, 12, 26, 42, 61, 83, 109, 140, 177, 221, 273, 335, 409, 497, 602, 728, 879, 1060, 1277, 1515, 1776, 2063,
        2378, 2724, 3104, 3522, 3981, 4485, 5039, 5648, 6317, 7052, 7860, 8748, 9724, 10797, 11977, 13275, 14702,
        16271, 17918, 19647, 21462, 23367, 25367, 27467, 29672, 31987, 34417, 36968, 39646, 42457, 45408, 48506,
        51758, 55172, 58756, 62519, 66470, 70618, 74973, 79545, 84345, 89385, 94677, 100233, 106066, 112190, 118620,
        125371, 132459, 139901, 147715, 155919, 164533, 173577, 183073, 193043, 203511, 214502, 226042, 238159,
        250881, 264239, 278264, 292990, 308452, 324687, 341733, 359631, 378423, 398154, 418871, 440623, 463462,
        487442, 512621, 539058, 566816, 595961,
    ];
    /// Corazones según el afecto (data/LikabilityLevel.json).
    const CORAZONES: [(u64, u32); 7] = [(0, 1), (1000, 2), (2000, 3), (4000, 4), (7000, 5), (12000, 6), (18000, 7)];
    const AFECTO_MAX: f64 = 18000.0;
    const OFICIOS: [&str; 6] = ["Granja", "Ganadería", "Minería", "Recolección", "Pesca", "Tala"];
    /// Personajes con los que se puede tener pareja (data/parameter.json → status.partners).
    const PAREJAS: [usize; 7] = [2, 3, 4, 5, 6, 7, 8];
    const NOMBRES: [&str; 24] = [
        "", "Tú", "Bisty", "Retorii", "Ruusha", "Zana", "Nouti", "Laurier", "Yoshino", "Diosa", "Komatsu", "Kotake",
        "Koume", "Seren", "Abel", "Labrador", "Goldie", "Scribe", "Melty", "Graas", "Soil", "Narza", "Noble",
        "Señora bruja",
    ];

    pub fn es_forestia(carpeta: &Path) -> bool {
        carpeta.join("js/plugins/inazuma/CharacterStatus.js").is_file()
            || carpeta.join("www/js/plugins/inazuma/CharacterStatus.js").is_file()
    }

    fn nivel(exp: u64) -> usize {
        EXP_NIVEL.iter().rposition(|&e| exp >= e).unwrap_or(0) + 1
    }
    fn corazones(afecto: u64) -> u32 {
        CORAZONES.iter().rev().find(|(e, _)| afecto >= *e).map(|c| c.1).unwrap_or(1)
    }

    /// Nombres de personajes y objetos del propio juego (traducidos si el parche está puesto).
    struct Datos {
        actores: Vec<String>,
        objetos: HashMap<u64, String>,
        /// Objetos clave y marcas ocultas de la historia: no se ofrecen en «Conseguir objetos nuevos».
        importantes: std::collections::HashSet<u64>,
    }
    fn datos(juego: Option<&Path>) -> Datos {
        let leer = |f: &str| -> Option<Vec<Value>> {
            let j = juego?;
            ["data", "www/data"].iter().find_map(|d| serde_json::from_slice(&std::fs::read(j.join(d).join(f)).ok()?).ok())
        };
        let actores = leer("Actors.json")
            .map(|v| v.iter().map(|a| a["name"].as_str().unwrap_or("").to_string()).collect())
            .unwrap_or_else(|| NOMBRES.iter().map(|s| s.to_string()).collect());
        let items = leer("Items.json").unwrap_or_default();
        let objetos = items.iter().filter_map(|a| Some((a["id"].as_u64()?, a["name"].as_str()?.to_string()))).collect();
        // Solo se ofrecen objetos normales (itypeId 1). Los 2, 3 y 4 son objetos clave o marcas
        // ocultas que el juego usa para la historia: darlos puede romper la partida.
        let importantes = items.iter().filter(|a| a["itypeId"].as_u64() != Some(1)).filter_map(|a| a["id"].as_u64()).collect();
        Datos { actores, objetos, importantes }
    }

    fn num(v: &Value) -> f64 {
        v.as_f64().unwrap_or(0.0)
    }

    pub fn ficha(bytes: &[u8], juego: Option<&Path>) -> Result<Ficha, String> {
        let g = decodificar(bytes, Version::Mz)?;
        let s = g.get("life_characterStatus").ok_or("Esta partida no tiene los datos de Forestia")?;
        let d = datos(juego);
        let nombre = |id: usize| d.actores.get(id).filter(|n| !n.is_empty()).cloned().unwrap_or(format!("Personaje {id}"));
        let lk = s["likabilities"].as_array().cloned().unwrap_or_default();
        let rel = s["relationShips"].as_array().cloned().unwrap_or_default();
        let reg = s["gifteds"].as_array().cloned().unwrap_or_default();

        // Relaciones: primero las parejas posibles, luego quien ya tenga afecto.
        let mut amor: Vec<Campo> = Vec::new();
        let mut ids: Vec<usize> = PAREJAS.to_vec();
        ids.extend((9..lk.len().min(24)).filter(|&i| num(&lk[i]) > 0.0 || !NOMBRES.get(i).unwrap_or(&"").is_empty()));
        for &id in &ids {
            if id >= lk.len() {
                continue;
            }
            let a = num(&lk[id]);
            let mut c = campo(format!("lk/{id}"), format!("{} · afecto ({}♥ de 7)", nombre(id), corazones(a as u64)), a, 0.0, AFECTO_MAX, true);
            if !PAREJAS.contains(&id) {
                c.nombre = format!("{} · afecto", nombre(id));
            }
            amor.push(c);
            if PAREJAS.contains(&id) {
                if let Some(r) = rel.get(id) {
                    amor.push(campo(format!("rel/{id}"), format!("{} · relación (0 amigos, 1 pareja, 2 máxima)", nombre(id)), num(r), 0.0, 2.0, true));
                }
                if let Some(r) = reg.get(id) {
                    amor.push(campo(format!("gift/{id}"), format!("{} · regalo de hoy entregado (0 = puedes regalar otra vez)", nombre(id)), num(r), 0.0, 1.0, true));
                }
            }
        }

        let exps = s["workLevelExps"].as_array().cloned().unwrap_or_default();
        let oficios: Vec<Campo> = (1..=6)
            .filter_map(|t| {
                let e = exps.get(t)?.as_f64()? as u64;
                Some(campo(format!("work/{t}"), format!("{} · nivel", OFICIOS[t - 1]), nivel(e) as f64, 1.0, 100.0, true))
            })
            .collect();

        let mut estado = vec![campo("oro", "Dinero", num(&g["party"]["_gold"]), 0.0, 99_999_999.0, true)];
        estado.push(campo("diosa", "Puntos de la Diosa", num(&s["goddess"]["point"]), 0.0, 9_999_999.0, true));
        estado.push(campo("cansancio", "Cansancio (0 = descansado, 1000 = agotado)", num(&s["fatigue"]["value"]), 0.0, 1200.0, true));
        estado.push(campo("llenura", "Llenura (1000 o más = lleno)", num(&s["stuffed"]["value"]), 0.0, 1200.0, true));
        // Protagonista (actor 1): vida y energía actuales. El juego no deja pasar del máximo.
        if let Some(pj) = g["actors"]["_data"].as_array().and_then(|v| v.get(1)).filter(|v| v.is_object()) {
            estado.push(campo("hp", "❤ Vida actual del protagonista (se llena hasta su máximo)", num(&pj["_hp"]), 0.0, 99_999.0, true));
            estado.push(campo("mp", "⚡ Energía actual del protagonista (para trabajar; se llena hasta su máximo)", num(&pj["_mp"]), 0.0, 99_999.0, true));
        }

        let mut objetos: Vec<Campo> = g["party"]["_items"]
            .as_object()
            .map(|m| {
                m.iter()
                    .filter_map(|(k, v)| {
                        let id: u64 = k.parse().ok()?;
                        let n = d.objetos.get(&id).cloned().unwrap_or(format!("Objeto {id}"));
                        Some(campo(format!("obj/{id}"), n, num(v), 0.0, 99.0, true))
                    })
                    .collect()
            })
            .unwrap_or_default();
        objetos.sort_by(|a, b| a.nombre.cmp(&b.nombre));
        // Objetos que aún no tienes: todos los del juego con nombre, en 0. Pon un número para conseguirlos.
        let tienes: std::collections::HashSet<String> = objetos.iter().map(|c| c.clave.clone()).collect();
        let mut nuevos: Vec<Campo> = d
            .objetos
            .iter()
            .filter(|(id, n)| {
                let n = n.trim();
                n.chars().any(char::is_alphabetic)
                    && !n.starts_with(['-', '=', '*', '#', '（', '('])
                    && !d.importantes.contains(id)
                    && !tienes.contains(&format!("obj/{id}"))
            })
            .map(|(id, n)| campo(format!("obj/{id}"), n.clone(), 0.0, 0.0, 99.0, true))
            .collect();
        nuevos.sort_by(|a, b| a.nombre.cmp(&b.nombre));

        Ok(Ficha {
            perfil: Perfil::Forestia.nombre().into(),
            secciones: vec![
                Seccion {
                    titulo: "❤ Relaciones".into(),
                    explica: "El afecto sube los corazones: 1 000 = 2♥, 2 000 = 3♥, 4 000 = 4♥, 7 000 = 5♥, 12 000 = 6♥ y 18 000 = 7♥ (el máximo). Con 1 en «relación» ese personaje pasa a ser tu pareja; ten solo una pareja a la vez para no romper la historia. Poner «regalo de hoy» en 0 te deja volver a darle un regalo hoy.".into(),
                    campos: amor,
                },
                Seccion {
                    titulo: "🛠 Oficios y habilidades".into(),
                    explica: "Cada oficio tiene niveles del 1 al 100. Al subir el nivel el juego te da sus habilidades y mejoras (por ejemplo, gastar menos energía al cultivar o pescar). REX pone la experiencia justa para ese nivel; las habilidades aparecen al cargar la partida.".into(),
                    campos: oficios,
                },
                Seccion {
                    titulo: "✨ Estado".into(),
                    explica: "Dinero, puntos de la Diosa, cansancio y llenura del protagonista. Bajar el cansancio a 0 es como haber dormido bien.".into(),
                    campos: estado,
                },
                Seccion {
                    titulo: "🎒 Objetos".into(),
                    explica: "Objetos que ya tienes en la mochila. El juego no deja llevar más de 99 de cada uno.".into(),
                    campos: objetos,
                },
                Seccion {
                    titulo: "➕ Conseguir objetos nuevos".into(),
                    explica: "Todos los objetos del juego que aún no tienes. Pon cuántos quieres (1 a 99) y aparecerán en la mochila al cargar la partida. Usa el buscador de arriba para encontrarlos rápido.".into(),
                    campos: nuevos,
                },
            ],
        })
    }

    fn poner(v: Option<&mut Value>, n: f64) -> Option<(f64, f64)> {
        let v = v?;
        let antes = v.as_f64()?;
        if (antes - n).abs() < 0.5 {
            return None;
        }
        *v = Value::from(n.round() as i64);
        Some((antes, n.round()))
    }

    pub fn aplicar(bytes: &[u8], cambios: &HashMap<String, f64>, juego: Option<&Path>) -> Result<(Vec<u8>, Vec<String>), String> {
        let mut g = decodificar(bytes, Version::Mz)?;
        let d = datos(juego);
        let nombre = |id: usize| d.actores.get(id).filter(|n| !n.is_empty()).cloned().unwrap_or(format!("Personaje {id}"));
        let mut hecho = Vec::new();
        for (clave, &valor) in cambios {
            let p: Vec<&str> = clave.split('/').collect();
            let id = |i: usize| p.get(i).and_then(|x| x.parse::<usize>().ok()).ok_or_else(|| format!("Clave rara: {clave}"));
            let s = &mut g["life_characterStatus"];
            let (texto, r) = match p[0] {
                "lk" => { let i = id(1)?; (format!("Afecto de {}", nombre(i)), poner(s.pointer_mut(&format!("/likabilities/{i}")), valor.clamp(0.0, AFECTO_MAX))) }
                "rel" => { let i = id(1)?; (format!("Relación con {}", nombre(i)), poner(s.pointer_mut(&format!("/relationShips/{i}")), valor.clamp(0.0, 2.0))) }
                "gift" => { let i = id(1)?; (format!("Regalo de hoy a {}", nombre(i)), poner(s.pointer_mut(&format!("/gifteds/{i}")), valor.clamp(0.0, 1.0))) }
                "work" => {
                    let t = id(1)?;
                    if !(1..=6).contains(&t) { return Err(format!("Clave rara: {clave}")); }
                    let actual = s.pointer(&format!("/workLevelExps/{t}")).ok_or("Campo no encontrado en esta partida")?.as_f64().unwrap_or(0.0) as u64;
                    let n = valor.round().clamp(1.0, 100.0) as usize;
                    if nivel(actual) == n { continue; }
                    let r = poner(s.pointer_mut(&format!("/workLevelExps/{t}")), EXP_NIVEL[n - 1] as f64).map(|_| (nivel(actual) as f64, n as f64));
                    (format!("Nivel de {}", OFICIOS[t - 1]), r)
                }
                "diosa" => ("Puntos de la Diosa".into(), poner(s.pointer_mut("/goddess/point"), valor.clamp(0.0, 9_999_999.0))),
                "cansancio" => ("Cansancio".into(), poner(s.pointer_mut("/fatigue/value"), valor.clamp(0.0, 1200.0))),
                "llenura" => ("Llenura".into(), poner(s.pointer_mut("/stuffed/value"), valor.clamp(0.0, 1200.0))),
                "oro" => ("Dinero".into(), poner(g.pointer_mut("/party/_gold"), valor.clamp(0.0, 99_999_999.0))),
                "hp" => ("Vida del protagonista".into(), poner(g.pointer_mut("/actors/_data/1/_hp"), valor.clamp(0.0, 99_999.0))),
                "mp" => ("Energía del protagonista".into(), poner(g.pointer_mut("/actors/_data/1/_mp"), valor.clamp(0.0, 99_999.0))),
                "obj" => {
                    let i = id(1)?;
                    let n = d.objetos.get(&(i as u64)).cloned().unwrap_or(format!("Objeto {i}"));
                    if valor < 0.5 {
                        let quitado = g.pointer_mut("/party/_items").and_then(|v| v.as_object_mut()).and_then(|o| o.remove(&i.to_string()));
                        (n, quitado.map(|v| (v.as_f64().unwrap_or(0.0), 0.0)))
                    } else {
                        let nuevo = valor.clamp(1.0, 99.0).round();
                        let items = g.pointer_mut("/party/_items").and_then(|v| v.as_object_mut()).ok_or("Esta partida no tiene mochila")?;
                        let antes = items.get(&i.to_string()).and_then(|v| v.as_f64()).unwrap_or(0.0);
                        if (antes - nuevo).abs() < 0.5 { continue; }
                        items.insert(i.to_string(), Value::from(nuevo as i64));
                        (n, Some((antes, nuevo)))
                    }
                }
                _ => return Err(format!("Clave rara: {clave}")),
            };
            if let Some((a, b)) = r {
                hecho.push(format!("{texto}: {a} → {b}"));
            }
        }
        let nuevo = codificar(&g, Version::Mz)?;
        if decodificar(&nuevo, Version::Mz)? != g {
            return Err("La comprobación final falló; no se escribió nada".into());
        }
        Ok((nuevo, hecho))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn planet_lust_ida_y_vuelta() {
        let xml = r#"<dandy_save_data><status energy="100" oxygen="50" faint_times="1"/><relationships><relationship id="0" value="16"/></relationships><items><inventory id="-1" max_size="2"><item_slots><slot id="83" count="5"/><slot id="88" count="1"/></item_slots></inventory></items></dandy_save_data>"#;
        let b = pl::codificar(xml);
        assert_eq!(pl::decodificar(&b).unwrap(), xml);
        let f = leer(Perfil::PlanetLust, &b, None).unwrap();
        assert_eq!(f.secciones[0].campos.len(), 2);
        assert_eq!(f.secciones[1].campos[0].valor, 16.0);
        assert_eq!(f.secciones[2].campos.len(), 1); // el Pico Nexus (88) está protegido
        let c: HashMap<String, f64> = [
            ("rel/0".to_string(), 80.0),
            (f.secciones[2].campos[0].clave.clone(), 999.0),
        ]
        .into();
        let (nuevo, hecho) = aplicar(Perfil::PlanetLust, &b, &c, None).unwrap();
        assert_eq!(hecho.len(), 2);
        let t = pl::decodificar(&nuevo).unwrap();
        assert!(
            t.contains(r#"value="80""#)
                && t.contains(r#"<slot id="83" count="999"/>"#)
                && t.contains(r#"<slot id="88" count="1"/>"#)
        );
    }

    /// Con partidas reales copiadas: REX_PL=... REX_PFF=... cargo test -- --ignored perfiles_reales --nocapture
    #[test]
    #[ignore]
    fn perfiles_reales() {
        for (var, p) in [
            ("REX_PL", Perfil::PlanetLust),
            ("REX_PFF", Perfil::PriceForFreedom),
        ] {
            let b = std::fs::read(std::env::var(var).unwrap()).unwrap();
            let f = leer(p, &b, None).unwrap();
            for s in &f.secciones {
                println!(
                    "{} — {} campos; ej.: {:?}",
                    s.titulo,
                    s.campos.len(),
                    s.campos.first().map(|c| (&c.nombre, c.valor))
                );
            }
            // Sin cambios, el archivo debe quedar idéntico.
            let (nuevo, hecho) = aplicar(p, &b, &HashMap::new(), None).unwrap();
            assert!(hecho.is_empty());
            if p == Perfil::PlanetLust {
                assert_eq!(nuevo, b);
            } else {
                println!("PFF: {} bytes antes, {} después", b.len(), nuevo.len());
            }
            let primera = &f.secciones[0].campos[0];
            let c: HashMap<String, f64> = [(primera.clave.clone(), primera.valor + 1.0)].into();
            let (nuevo, hecho) = aplicar(p, &b, &c, None).unwrap();
            println!("{hecho:?}");
            assert_eq!(
                leer(p, &nuevo, None).unwrap().secciones[0].campos[0].valor,
                (primera.valor + 1.0).min(primera.max)
            );
        }
    }

    /// REX_FORESTIA=copia de fileN.rmmzsave REX_FORESTIA_JUEGO=carpeta del juego
    #[test]
    #[ignore]
    fn forestia_real() {
        let b = std::fs::read(std::env::var("REX_FORESTIA").unwrap()).unwrap();
        let juego = std::env::var("REX_FORESTIA_JUEGO").ok().map(PathBuf::from);
        let j = juego.as_deref();
        let f = leer(Perfil::Forestia, &b, j).unwrap();
        for s in &f.secciones {
            println!("{} — {} campos", s.titulo, s.campos.len());
            for c in s.campos.iter().take(6) { println!("   {} = {} [{}..{}]", c.nombre, c.valor, c.min, c.max); }
        }
        let (_, hecho) = aplicar(Perfil::Forestia, &b, &HashMap::new(), j).unwrap();
        assert!(hecho.is_empty());
        let c: HashMap<String, f64> = [("lk/3".to_string(), 18000.0), ("work/1".to_string(), 50.0), ("cansancio".to_string(), 0.0), ("rel/2".to_string(), 1.0)].into();
        let (nuevo, hecho) = aplicar(Perfil::Forestia, &b, &c, j).unwrap();
        println!("{hecho:?}");
        let f2 = leer(Perfil::Forestia, &nuevo, j).unwrap();
        let v = |k: &str| f2.secciones.iter().flat_map(|s| &s.campos).find(|c| c.clave == k).unwrap().valor;
        assert_eq!(v("lk/3"), 18000.0);
        assert_eq!(v("work/1"), 50.0);
        assert_eq!(v("rel/2"), 1.0);
        // Nuevo: vida/energía y conseguir un objeto que no se tenía.
        let nuevo_obj = f.secciones.iter().find(|s| s.titulo.contains("Conseguir")).and_then(|s| s.campos.first()).map(|c| c.clave.clone()).expect("objetos nuevos");
        let c2: HashMap<String, f64> = [("hp".to_string(), 50.0), ("mp".to_string(), 60.0), (nuevo_obj.clone(), 5.0)].into();
        let (nuevo2, hecho2) = aplicar(Perfil::Forestia, &nuevo, &c2, j).unwrap();
        println!("{hecho2:?}");
        let f3 = leer(Perfil::Forestia, &nuevo2, j).unwrap();
        let v3 = |k: &str| f3.secciones.iter().flat_map(|s| &s.campos).find(|c| c.clave == k).unwrap().valor;
        assert_eq!(v3("hp"), 50.0);
        assert_eq!(v3("mp"), 60.0);
        assert_eq!(v3(&nuevo_obj), 5.0);
    }

    /// REX_PFF=copia de un guardado .jpg de Price for Freedom
    #[test]
    #[ignore]
    fn pff_puntos_habilidad() {
        let b = std::fs::read(std::env::var("REX_PFF").unwrap()).unwrap();
        let f = leer(Perfil::PriceForFreedom, &b, None).unwrap();
        let c = f.secciones[0].campos.iter().find(|c| c.clave.ends_with("/libres")).expect("campo de puntos libres");
        println!("{} = {}", c.nombre, c.valor);
        // Pido 10 puntos libres: REX debe subir la experiencia y dejar los gastados como los calcula el juego.
        let cambios: HashMap<String, f64> = [(c.clave.clone(), 10.0), ("pj/0/nuevo/RationPack".to_string(), 5.0)].into();
        let (nuevo, hecho) = aplicar(Perfil::PriceForFreedom, &b, &cambios, None).unwrap();
        println!("{hecho:?}");
        let f2 = leer(Perfil::PriceForFreedom, &nuevo, None).unwrap();
        assert_eq!(f2.secciones[0].campos.iter().find(|x| x.clave == c.clave).unwrap().valor, 10.0);
        let g = pff::Guardado::leer(&nuevo).unwrap();
        let pj = &g.estado["characters"]["values"][0];
        let suma: f64 = pj["skills"].as_array().unwrap().iter().map(|s| s["levelPointsSpent"].as_f64().unwrap()).sum();
        assert_eq!(pj["skillLevelPointsSpent"].as_f64().unwrap(), suma, "gastados = suma, como el juego");
        // Simula lo que hace el juego al comprar una habilidad de coste 2: recalcula gastados = suma + 2.
        let nivel = (pj["experience"].as_f64().unwrap() / 100.0).floor() + 1.0;
        let libres_tras_comprar = nivel - (suma + 2.0) + 3.0 - 1.0;
        assert_eq!(libres_tras_comprar, 8.0, "tras gastar 2 quedan 8, no 0");
        assert!(pj["items"].as_array().unwrap().iter().any(|x| x["itemId"] == "RationPack" && x["itemStack"] == 5));
        // Rango del gremio: cobre → plata, sin tocar nada más de la misión.
        let r = f.secciones.iter().flat_map(|s| &s.campos).find(|c| c.clave == "gremio/rango").expect("campo de rango");
        println!("rango = {}", r.valor);
        let (n2, _) = aplicar(Perfil::PriceForFreedom, &b, &[("gremio/rango".to_string(), 1.0)].into(), None).unwrap();
        let g2 = pff::Guardado::leer(&n2).unwrap();
        let q = g2.estado["quests"]["values"].as_array().unwrap().iter().find(|q| q["questId"] == "HuntersGuild").unwrap();
        assert!(q["tags"].as_array().unwrap().iter().any(|t| t == "SilverRank"));
        assert!(q["tags"].as_array().unwrap().iter().any(|t| t == "Registered"));
    }
}
