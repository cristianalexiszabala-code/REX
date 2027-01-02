//! Trucos para los mundos propios de Minecraft, Java y Bedrock — CAZU — GPL-3.0-or-later
//! Cambia el mundo guardado, con el mundo cerrado y copia de cada archivo. Nada de servidores.
//! Dónde está cada cosa según la versión de Java:
//! - hasta 1.21.10: todo en level.dat (jugador en Data.Player, reglas en Data.GameRules como texto);
//! - 1.21.11: reglas con otros nombres en Data.game_rules;
//! - 26.1 o más: jugador en players/data/<uuid>.dat; reglas, clima y reloj en data/minecraft/*.dat.
//! Ante un archivo que no cuadra, REX no ofrece ese cambio en vez de adivinar.
use super::nbt::{self, Archivo, Grupo, Tag};
use super::objetos;
use crate::historial::{nucleo::copiar, Copia};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Edicion { Java, Bedrock }

#[derive(Serialize)]
pub struct Mundo {
    pub ruta: String,
    pub nombre: String,
    pub edicion: Edicion,
    pub version: String,
    /// 0 supervivencia, 1 creativo, 2 aventura, 3 espectador.
    pub modo: Option<i32>,
    pub extremo: bool,
    pub trucos: bool,
    /// Última vez que se jugó (segundos desde 1970).
    pub jugado: u64,
    pub icono: Option<String>,
}

#[derive(Serialize)]
pub struct Regla { pub id: &'static str, pub nombre: &'static str, pub valor: bool }
#[derive(Serialize)]
pub struct Poder { pub id: &'static str, pub nombre: &'static str, pub puesto: bool }

#[derive(Serialize)]
pub struct Jugador {
    pub nivel: i32,
    pub vida: f64,
    pub hambre: i32,
    pub poderes: Vec<Poder>,
    /// Casillas libres del inventario. 0 si la versión no deja poner objetos.
    pub huecos: usize,
    pub objetos: Vec<objetos::Objeto>,
}

#[derive(Serialize)]
pub struct Ficha {
    #[serde(flatten)]
    pub mundo: Mundo,
    /// 0 pacífico, 1 fácil, 2 normal, 3 difícil.
    pub dificultad: Option<i32>,
    pub reglas: Vec<Regla>,
    /// Se puede poner de día / de noche.
    pub hora: bool,
    /// Se puede quitar la lluvia.
    pub clima: bool,
    pub jugador: Option<Jugador>,
    pub avisos: Vec<&'static str>,
}

#[derive(Deserialize)]
pub struct Pedido { pub id: String, pub cantidad: u32, #[serde(default)] pub encantado: bool }

/// Solo lo que viene se cambia.
#[derive(Deserialize, Default)]
#[serde(default)]
pub struct Cambios {
    pub trucos: Option<bool>,
    pub modo: Option<i32>,
    pub dificultad: Option<i32>,
    pub extremo: Option<bool>,
    pub reglas: BTreeMap<String, bool>,
    /// «dia» o «noche»
    pub hora: Option<String>,
    pub sol: bool,
    pub nivel: Option<i32>,
    pub curar: bool,
    pub poderes: BTreeMap<String, bool>,
    pub objetos: Vec<Pedido>,
}

/// (id y nombre hasta 1.21.10, nombre desde 1.21.11, qué dice la pantalla, valor normal). En Bedrock va en minúsculas.
const REGLAS: &[(&str, &str, &str, bool)] = &[
    ("keepInventory", "keep_inventory", "Conservar tus cosas al morir", false),
    ("naturalRegeneration", "natural_health_regeneration", "Recuperar vida solo", true),
    ("fallDamage", "fall_damage", "Daño al caer", true),
    ("fireDamage", "fire_damage", "Daño por fuego", true),
    ("drowningDamage", "drowning_damage", "Daño al ahogarse", true),
    ("doMobSpawning", "spawn_mobs", "Aparecen criaturas", true),
    ("mobGriefing", "mob_griefing", "Las criaturas rompen cosas (creepers)", true),
    ("doInsomnia", "spawn_phantoms", "Fantasmas si no duermes", true),
    ("doDaylightCycle", "advance_time", "Pasa el tiempo (día y noche)", true),
    ("doWeatherCycle", "advance_weather", "Cambia el clima", true),
    ("doImmediateRespawn", "immediate_respawn", "Revivir al instante", false),
    ("tntExplodes", "tnt_explodes", "La dinamita explota", true),
];

/// (id de hoy, número hasta 1.20.1, fuerza, nombre en la pantalla)
const PODERES: &[(&str, i8, i8, &str)] = &[
    ("resistance", 11, 4, "Invencible"),
    ("regeneration", 10, 2, "Curación rápida"),
    ("strength", 5, 4, "Súper fuerza"),
    ("speed", 1, 2, "Correr más rápido"),
    ("jump_boost", 8, 2, "Saltar más alto"),
    ("haste", 3, 2, "Minar más rápido"),
    ("night_vision", 16, 0, "Ver de noche"),
    ("fire_resistance", 12, 0, "No te quema el fuego ni la lava"),
    ("water_breathing", 13, 0, "Respirar bajo el agua"),
];
const V_EFECTOS: i32 = 3578; // 1.20.2
const V_SIN_FIN: i32 = 3337; // 1.19.4
const DIFICULTAD: [&str; 4] = ["peaceful", "easy", "normal", "hard"];

struct Pieza { ruta: PathBuf, ahora: Archivo, antes: Archivo }
impl Pieza {
    fn java(ruta: PathBuf) -> Result<Pieza, String> {
        let a = nbt::leer_java(&fs::read(&ruta).map_err(|e| format!("No pude leer «{}»: {e}", ruta.display()))?)?;
        Ok(Pieza { ruta, antes: a.clone(), ahora: a })
    }
    /// Los archivos sueltos guardan lo suyo dentro de «data».
    fn datos(&self) -> &Grupo { self.ahora.raiz.grupo("data").unwrap_or(&self.ahora.raiz) }
    fn datos_mut(&mut self) -> &mut Grupo {
        if self.ahora.raiz.grupo("data").is_some() { self.ahora.raiz.grupo_mut("data").unwrap() } else { &mut self.ahora.raiz }
    }
}

struct Abierto {
    dir: PathBuf,
    edicion: Edicion,
    /// Versión de los datos (Java); 0 si es anterior a 1.9 o es Bedrock.
    dv: i32,
    cabecera: u32,
    nivel: Pieza,
    jugador: Option<Pieza>,
    reglas: Option<Pieza>,
    clima: Option<Pieza>,
    reloj: Option<Pieza>,
}

fn abrir(dir: &Path) -> Result<Abierto, String> {
    let ruta = dir.join("level.dat");
    let bytes = fs::read(&ruta).map_err(|e| format!("No pude leer este mundo: {e}"))?;
    let es_java = bytes.starts_with(&[0x1f, 0x8b]) || nbt::leer(&bytes, false).is_ok_and(|a| a.raiz.grupo("Data").is_some()); // ojo: un Bedrock puede empezar por 10, igual que un NBT
    if !es_java {
        let (cabecera, a) = nbt::leer_bedrock(&bytes)?;
        return Ok(Abierto { dir: dir.into(), edicion: Edicion::Bedrock, dv: 0, cabecera, nivel: Pieza { ruta, antes: a.clone(), ahora: a }, jugador: None, reglas: None, clima: None, reloj: None });
    }
    let nivel = Pieza::java(ruta)?;
    let d = nivel.ahora.raiz.grupo("Data").ok_or("No reconozco este mundo")?;
    let dv = d.numero("DataVersion").unwrap_or(0.0) as i32;
    // Un archivo suelto que falta o no se entiende solo quita esa opción.
    let suelto = |n: &str| Pieza::java(dir.join("data/minecraft").join(n)).ok();
    let jugador = match d.ver("singleplayer_uuid") {
        Some(Tag::Ints(u)) if u.len() == 4 => {
            let h: String = u.iter().map(|x| format!("{:08x}", *x as u32)).collect();
            Pieza::java(dir.join(format!("players/data/{}-{}-{}-{}-{}.dat", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]))).ok()
        }
        _ => None,
    };
    Ok(Abierto { dir: dir.into(), edicion: Edicion::Java, dv, cabecera: 0, jugador, reglas: suelto("game_rules.dat"), clima: suelto("weather.dat"), reloj: suelto("world_clocks.dat"), nivel })
}

impl Abierto {
    fn d(&self) -> &Grupo { self.nivel.ahora.raiz.grupo("Data").unwrap_or(&self.nivel.ahora.raiz) }
    fn d_mut(&mut self) -> &mut Grupo {
        if self.edicion == Edicion::Java { self.nivel.ahora.raiz.grupo_mut("Data").expect("revisado al abrir") } else { &mut self.nivel.ahora.raiz }
    }
    fn yo(&self) -> Option<&Grupo> { self.jugador.as_ref().map(|p| &p.ahora.raiz).or_else(|| self.d().grupo("Player")) }
    fn yo_mut(&mut self) -> Option<&mut Grupo> {
        if self.jugador.is_some() { self.jugador.as_mut().map(|p| &mut p.ahora.raiz) } else { self.nivel.ahora.raiz.grupo_mut("Data")?.grupo_mut("Player") }
    }
    /// El jugador puede venir de una versión anterior a la del mundo: manda la suya.
    fn dv_yo(&self) -> i32 { self.yo().and_then(|y| y.numero("DataVersion")).map_or(self.dv, |v| v as i32) }

    fn mapa_reglas(&self) -> Option<(&Grupo, bool)> {
        if self.edicion == Edicion::Bedrock { return Some((self.d(), false)); }
        if let Some(p) = &self.reglas { return Some((p.datos(), true)); }
        self.d().grupo("game_rules").map(|g| (g, true)).or_else(|| self.d().grupo("GameRules").map(|g| (g, false)))
    }
    /// Nombre con el que está guardada esa regla, si este mundo la tiene.
    fn clave_regla(&self, r: &(&str, &str, &str, bool)) -> Option<(String, bool)> {
        let (g, nueva) = self.mapa_reglas()?;
        let k = match (self.edicion, nueva) {
            (Edicion::Bedrock, _) => r.0.to_lowercase(),
            (_, false) => r.0.to_string(),
            _ => { let c = format!("minecraft:{}", r.1); if g.ver(&c).is_none() && g.ver(r.1).is_some() { r.1.to_string() } else { c } }
        };
        let v = match g.ver(&k) { Some(Tag::Texto(t)) => t == b"true", Some(t) => t.numero()? != 0.0, None => return None };
        Some((k, v))
    }
    fn extremo(&self) -> bool {
        let d = self.d();
        d.grupo("difficulty_settings").and_then(|g| g.numero("hardcore")).or(d.numero("hardcore")).or(d.numero("IsHardcore")).is_some_and(|v| v != 0.0)
    }
    fn dificultad(&self) -> Option<i32> {
        let d = self.d();
        if let Some(t) = d.grupo("difficulty_settings").and_then(|g| g.cadena("difficulty")) { return DIFICULTAD.iter().position(|x| *x == t).map(|x| x as i32); }
        d.numero("Difficulty").map(|v| v as i32)
    }
    fn mundo(&self) -> Mundo {
        let d = self.d();
        let java = self.edicion == Edicion::Java;
        let carpeta = self.dir.file_name().unwrap_or_default().to_string_lossy().into_owned();
        let version = if java { d.grupo("Version").and_then(|v| v.cadena("Name")).unwrap_or_default() } else if let Some(Tag::Lista(_, l)) = d.ver("lastOpenedWithVersion") {
            l.iter().take(3).filter_map(|x| x.numero()).map(|x| x.to_string()).collect::<Vec<_>>().join(".")
        } else { String::new() };
        let icono = self.dir.join(if java { "icon.png" } else { "world_icon.jpeg" });
        Mundo {
            ruta: self.dir.display().to_string(),
            nombre: d.cadena("LevelName").filter(|n| !n.trim().is_empty()).unwrap_or(carpeta),
            edicion: self.edicion, version,
            modo: d.numero("GameType").map(|v| v as i32),
            extremo: self.extremo(),
            trucos: d.numero(if java { "allowCommands" } else { "commandsEnabled" }).is_some_and(|v| v != 0.0),
            jugado: d.numero("LastPlayed").map_or(0, |v| if java { v as u64 / 1000 } else { v as u64 }),
            icono: icono.is_file().then(|| icono.display().to_string()),
        }
    }
    fn huecos(&self) -> Vec<i8> {
        if self.dv_yo() < objetos::MINIMA { return vec![]; }
        let Some(Tag::Lista(_, l)) = self.yo().and_then(|y| y.ver("Inventory")) else { return vec![] };
        let usados: Vec<i32> = l.iter().filter_map(|x| if let Tag::Grupo(g) = x { Some(g.numero("Slot")? as i32) } else { None }).collect();
        (0..36i8).filter(|i| !usados.contains(&(*i as i32))).collect()
    }
    fn efectos(&self) -> Vec<&Grupo> {
        let k = if self.dv_yo() >= V_EFECTOS { "active_effects" } else { "ActiveEffects" };
        match self.yo().and_then(|y| y.ver(k)) { Some(Tag::Lista(_, l)) => l.iter().filter_map(|x| if let Tag::Grupo(g) = x { Some(g) } else { None }).collect(), _ => vec![] }
    }
    fn es_efecto(g: &Grupo, p: &(&str, i8, i8, &str)) -> bool {
        g.cadena("id").is_some_and(|i| i.trim_start_matches("minecraft:") == p.0) || g.numero("Id") == Some(p.1 as f64)
    }
}

pub fn ver(dir: &Path) -> Result<Ficha, String> {
    let a = abrir(dir)?;
    let reglas = REGLAS.iter().filter_map(|r| Some(Regla { id: r.0, nombre: r.2, valor: a.clave_regla(r)?.1 })).collect();
    let ef = a.efectos();
    let jugador = a.yo().map(|y| Jugador {
        nivel: y.numero("XpLevel").unwrap_or(0.0) as i32,
        vida: y.numero("Health").unwrap_or(20.0),
        hambre: y.numero("foodLevel").unwrap_or(20.0) as i32,
        poderes: PODERES.iter().map(|p| Poder { id: p.0, nombre: p.3, puesto: ef.iter().any(|g| Abierto::es_efecto(g, p)) }).collect(),
        huecos: a.huecos().len(),
        objetos: objetos::lista(a.dv_yo()),
    });
    let mut avisos = vec![];
    if a.edicion == Edicion::Bedrock { avisos.push("En Bedrock, activar los trucos quita los logros de este mundo para siempre."); }
    else if jugador.is_none() { avisos.push("No encontré a tu jugador en este mundo. Ábrelo una vez en Minecraft y vuelve."); }
    else if a.dv_yo() < objetos::MINIMA { avisos.push("Este mundo es anterior a la 1.13: REX no le pone objetos para no dañarlo."); }
    Ok(Ficha {
        dificultad: a.dificultad(), reglas, jugador, avisos,
        hora: a.d().ver("DayTime").is_some() || a.edicion == Edicion::Bedrock && a.d().ver("Time").is_some() || a.reloj.as_ref().is_some_and(|r| r.datos().grupo("minecraft:overworld").is_some_and(|g| g.ver("total_ticks").is_some())),
        clima: a.d().ver("raining").is_some() || a.d().ver("rainLevel").is_some() || a.clima.as_ref().is_some_and(|c| c.datos().ver("raining").is_some()),
        mundo: a.mundo(),
    })
}

/// Aplica los cambios. Devuelve qué hizo (para el historial) y las copias para deshacer.
pub fn aplicar(dir: &Path, c: &Cambios) -> Result<(Vec<String>, Vec<Copia>), String> {
    let mut a = abrir(dir)?;
    let mut h = Vec::new();
    let java = a.edicion == Edicion::Java;
    let si = |v: bool| if v { "sí" } else { "no" };

    if let Some(v) = c.trucos {
        let d = a.d_mut();
        if java { d.poner("allowCommands", Tag::si(v)); } else { for k in ["commandsEnabled", "cheatsEnabled"] { d.poner(k, Tag::si(v)); } }
        h.push(format!("Comandos y trucos: {}", si(v)));
    }
    if let Some(m) = c.modo {
        let n = ["Supervivencia", "Creativo", "Aventura", "Espectador"].get(m as usize).ok_or("Modo de juego desconocido")?;
        if !java && m == 3 { return Err("El modo espectador solo se puede poner en la edición Java".into()); }
        a.d_mut().poner_numero("GameType", m as f64, Tag::Int(0));
        if let Some(y) = a.yo_mut() { y.poner_numero("playerGameType", m as f64, Tag::Int(0)); }
        h.push(format!("Modo de juego: {n}"));
    }
    if let Some(v) = c.dificultad {
        let t = DIFICULTAD.get(v as usize).ok_or("Dificultad desconocida")?;
        let d = a.d_mut();
        if let Some(g) = d.grupo_mut("difficulty_settings") { g.poner("difficulty", Tag::texto(t)); } else { d.poner_numero("Difficulty", v as f64, Tag::Byte(0)); }
        h.push(format!("Dificultad: {}", ["Pacífico", "Fácil", "Normal", "Difícil"][v as usize]));
    }
    if let Some(v) = c.extremo {
        let d = a.d_mut();
        if let Some(g) = d.grupo_mut("difficulty_settings") { g.poner("hardcore", Tag::si(v)); } else { d.poner(if java { "hardcore" } else { "IsHardcore" }, Tag::si(v)); }
        h.push(format!("Modo extremo: {}", si(v)));
    }
    for (id, v) in &c.reglas {
        let r = REGLAS.iter().find(|r| r.0 == id).ok_or("Regla desconocida")?;
        let (k, _) = a.clave_regla(r).ok_or_else(|| format!("Este mundo no tiene la regla «{}»", r.2))?;
        let g = if !java { a.d_mut() }
            else if let Some(p) = &mut a.reglas { p.datos_mut() }
            else { let d = a.d_mut(); let n = if d.grupo("game_rules").is_some() { "game_rules" } else { "GameRules" }; d.grupo_mut(n).ok_or("Este mundo no tiene reglas")? };
        let t = match g.ver(&k) { Some(Tag::Texto(_)) => Tag::texto(if *v { "true" } else { "false" }), Some(t) => t.con(*v as u8 as f64), None => Tag::si(*v) };
        g.poner(&k, t);
        h.push(format!("{}: {}", r.2, si(*v)));
    }
    if let Some(x) = &c.hora {
        let t = match x.as_str() { "dia" => 1000.0, "noche" => 13000.0, _ => return Err("Hora desconocida".into()) };
        let con_reloj = a.reloj.as_ref().is_some_and(|r| r.datos().grupo("minecraft:overworld").is_some_and(|g| g.ver("total_ticks").is_some()));
        let (g, k) = if con_reloj { (a.reloj.as_mut().and_then(|r| r.datos_mut().grupo_mut("minecraft:overworld")).ok_or("No encontré la hora de este mundo")?, "total_ticks") }
            else { (a.d_mut(), if java { "DayTime" } else { "Time" }) };
        let ahora = g.numero(k).ok_or("No encontré la hora de este mundo")?;
        g.poner_numero(k, ((ahora / 24000.0).floor() + 1.0) * 24000.0 + t, Tag::Long(0)); // siempre hacia delante
        h.push(if x == "dia" { "De día" } else { "De noche" }.into());
    }
    if c.sol {
        let g = match &mut a.clima { Some(p) => p.datos_mut(), None => a.d_mut() };
        let mut algo = false;
        for (k, v) in [("raining", 0.0), ("thundering", 0.0), ("clearWeatherTime", 120000.0), ("clear_weather_time", 120000.0), ("rainLevel", 0.0), ("lightningLevel", 0.0)] {
            if let Some(t) = g.ver(k).filter(|t| t.numero().is_some()).map(|t| t.con(v)) { g.poner(k, t); algo = true; }
        }
        if !java { for k in ["rainTime", "lightningTime"] { g.poner_numero(k, 120000.0, Tag::Int(0)); } }
        if !algo { return Err("No encontré el clima de este mundo".into()); }
        h.push("Sin lluvia".into());
    }

    if c.nivel.is_some() || c.curar || !c.poderes.is_empty() || !c.objetos.is_empty() {
        let dv = a.dv_yo();
        let mut libres = a.huecos().into_iter();
        let y = a.yo_mut().ok_or("No encontré a tu jugador en este mundo. Ábrelo una vez en Minecraft y vuelve.")?;
        if let Some(n) = c.nivel {
            let n = n.clamp(0, 20000);
            y.poner_numero("XpLevel", n as f64, Tag::Int(0));
            h.push(format!("Nivel de experiencia: {n}"));
        }
        if c.curar {
            let v = y.numero("Health").unwrap_or(0.0).max(20.0);
            y.poner_numero("Health", v, Tag::Float(0.0));
            y.poner_numero("foodLevel", 20.0, Tag::Int(0));
            y.poner_numero("foodSaturationLevel", 20.0, Tag::Float(0.0));
            h.push("Vida y hambre llenas".into());
        }
        if !c.poderes.is_empty() {
            let nuevo = dv >= V_EFECTOS;
            let clave = if nuevo { "active_effects" } else { "ActiveEffects" };
            let mut l = match y.ver(clave) { Some(Tag::Lista(_, l)) => l.clone(), _ => vec![] };
            for (id, pon) in &c.poderes {
                let p = PODERES.iter().find(|p| p.0 == id).ok_or("Poder desconocido")?;
                l.retain(|x| !matches!(x, Tag::Grupo(g) if Abierto::es_efecto(g, p)));
                if *pon {
                    let mut g = Grupo::default();
                    let dura = Tag::Int(if dv >= V_SIN_FIN { -1 } else { i32::MAX / 2 });
                    if nuevo { g.poner("id", Tag::texto(&format!("minecraft:{id}"))); g.poner("amplifier", Tag::Byte(p.2)); g.poner("duration", dura); g.poner("show_particles", Tag::Byte(0)); g.poner("show_icon", Tag::Byte(1)); }
                    else { g.poner("Id", Tag::Byte(p.1)); g.poner("Amplifier", Tag::Byte(p.2)); g.poner("Duration", dura); g.poner("ShowParticles", Tag::Byte(0)); g.poner("ShowIcon", Tag::Byte(1)); }
                    l.push(Tag::Grupo(g));
                }
                h.push(format!("{}: {}", p.3, si(*pon)));
            }
            if l.is_empty() { y.quitar(clave) } else { y.poner(clave, Tag::Lista(10, l)) }
        }
        if !c.objetos.is_empty() {
            let hay = objetos::lista(dv);
            let mut nuevos = Vec::new();
            for p in &c.objetos {
                let o = hay.iter().find(|o| o.id == p.id).ok_or("Ese objeto no existe en la versión de este mundo")?;
                let mut falta = p.cantidad.clamp(1, 36 * 64);
                while falta > 0 {
                    let n = falta.min(o.junta as u32);
                    let s = libres.next().ok_or("No caben tantas cosas en tu inventario. Pide menos o haz espacio.")?;
                    nuevos.push(Tag::Grupo(objetos::crear(o.id, n as u8, p.encantado, s, dv)));
                    falta -= n;
                }
                h.push(format!("{} × {}{}", p.cantidad.clamp(1, 36 * 64), o.nombre, if p.encantado && o.encantable { " (encantado)" } else { "" }));
            }
            if let Some(Tag::Lista(t, l)) = y.ver_mut("Inventory") { *t = 10; l.extend(nuevos); }
        }
    }
    if h.is_empty() { return Err("No elegiste ningún cambio".into()); }
    Ok((h, guardar(a)?))
}

/// Copia todo lo que cambia, escribe los temporales y solo entonces los pone. Si algo falla, vuelve atrás.
fn guardar(a: Abierto) -> Result<Vec<Copia>, String> {
    let (ed, cab) = (a.edicion, a.cabecera);
    let mut v = Vec::new();
    for p in [Some(a.nivel), a.jugador, a.reglas, a.clima, a.reloj].into_iter().flatten().filter(|p| p.ahora != p.antes) {
        let b = if ed == Edicion::Java { nbt::escribir_java(&p.ahora)? } else { nbt::escribir_bedrock(cab, &p.ahora) };
        let copia = Copia { archivo: p.ruta.display().to_string(), copia: copiar(&p.ruta)?.display().to_string() };
        v.push((p.ruta.with_extension("rextmp"), p.ruta, b, copia));
    }
    let limpiar = |e: String| { for x in &v { let _ = fs::remove_file(&x.0); } e };
    for x in &v { fs::write(&x.0, &x.2).map_err(|e| limpiar(format!("No pude escribir en la carpeta del mundo. Tu mundo no se tocó. ({e})")))?; }
    for (i, x) in v.iter().enumerate() {
        if let Err(e) = fs::rename(&x.0, &x.1) {
            for y in &v[..i] { let _ = fs::copy(&y.3.copia, &y.1); }
            return Err(limpiar(format!("No pude guardar el mundo porque otro programa lo está usando. Quedó como estaba. ({e})")));
        }
    }
    Ok(v.into_iter().map(|x| x.3).collect())
}

/// ¿Está abierto en Minecraft? `java` y `bedrock`: si hay un Minecraft de esa edición en marcha.
pub fn en_uso(dir: &Path, java: bool, bedrock: bool) -> bool {
    let Ok(a) = abrir(dir) else { return false };
    if a.edicion == Edicion::Bedrock { return bedrock; }
    if !java { return false; }
    // Desde la 1.16 el juego deja session.lock bloqueado mientras el mundo está abierto. En Windows se
    // nota al pedir el mismo bloqueo; en otros sistemas, y en versiones viejas, basta con que Minecraft esté abierto.
    if !cfg!(windows) || a.dv < 2566 { return true; }
    match fs::OpenOptions::new().write(true).open(dir.join("session.lock")) { Ok(f) => f.try_lock().is_err(), Err(e) => e.kind() != std::io::ErrorKind::NotFound }
}

/// Carpetas donde los distintos lanzadores guardan los mundos: (carpeta con los mundos).
pub fn carpetas() -> Vec<PathBuf> {
    let (datos, casa) = (dirs::config_dir().unwrap_or_default(), dirs::home_dir().unwrap_or_default());
    let mut juegos = Vec::new();
    if let Some(m) = raiz_java() {
        for f in PERFILES {
            let j: serde_json::Value = fs::read(m.join(f)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
            juegos.extend(j["profiles"].as_object().into_iter().flatten().filter_map(|p| p.1["gameDir"].as_str()).map(PathBuf::from));
        }
        juegos.insert(0, m);
    }
    let hijas = |d: PathBuf| fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    for d in [datos.join("PrismLauncher/instances"), dirs::data_dir().unwrap_or_default().join("PrismLauncher/instances")] {
        for i in hijas(d) { juegos.extend([i.join(".minecraft"), i.join("minecraft")]); }
    }
    juegos.extend(hijas(casa.join("curseforge/minecraft/Instances")));
    juegos.extend(hijas(datos.join("ModrinthApp/profiles")));
    let mut v: Vec<PathBuf> = juegos.into_iter().map(|j| j.join("saves")).collect();
    if cfg!(windows) {
        v.extend(hijas(datos.join("Minecraft Bedrock/Users")).into_iter().map(|u| u.join("games/com.mojang/minecraftWorlds")));
        for p in ["Microsoft.MinecraftUWP_8wekyb3d8bbwe", "Microsoft.MinecraftWindowsBeta_8wekyb3d8bbwe"] {
            v.push(dirs::data_local_dir().unwrap_or_default().join("Packages").join(p).join("LocalState/games/com.mojang/minecraftWorlds"));
        }
    }
    let mut vistas = std::collections::HashSet::new();
    v.retain(|p| p.is_dir() && vistas.insert(fs::canonicalize(p).unwrap_or_else(|_| p.clone())));
    v
}

pub const PERFILES: [&str; 2] = ["launcher_profiles.json", "launcher_profiles_microsoft_store.json"];

/// La carpeta .minecraft de este equipo, si existe.
pub fn raiz_java() -> Option<PathBuf> {
    let casa = dirs::home_dir()?;
    let c = if cfg!(windows) { vec![dirs::config_dir()?.join(".minecraft")] }
        else if cfg!(target_os = "macos") { vec![casa.join("Library/Application Support/minecraft")] }
        else { vec![casa.join(".minecraft"), casa.join(".var/app/com.mojang.Minecraft/.minecraft")] };
    c.into_iter().find(|p| p.is_dir())
}

/// Mundos de esas carpetas, el último jugado primero. Los que no se pueden leer se saltan.
pub fn listar(carpetas: &[PathBuf]) -> Vec<Mundo> {
    let mut v: Vec<Mundo> = carpetas.iter().flat_map(|d| fs::read_dir(d).into_iter().flatten().flatten())
        .filter(|e| e.path().join("level.dat").is_file())
        .filter_map(|e| abrir(&e.path()).ok().map(|a| a.mundo())).collect();
    v.sort_by(|a, b| b.jugado.cmp(&a.jugado));
    v
}

/// Solo se aceptan mundos que estén donde Minecraft los guarda.
pub fn valido(ruta: &str, carpetas: &[PathBuf]) -> Result<PathBuf, String> {
    let p = fs::canonicalize(ruta).map_err(|_| "Ese mundo ya no está")?;
    if p.join("level.dat").is_file() && carpetas.iter().any(|c| fs::canonicalize(c).is_ok_and(|c| p.parent() == Some(&c))) { Ok(PathBuf::from(ruta)) } else { Err("Ese mundo ya no está".into()) }
}
