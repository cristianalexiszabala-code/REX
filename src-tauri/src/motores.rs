//! Detecta el motor de un juego mirando los nombres de sus archivos y, para confirmar
//! RAGE y Godot, los primeros 4 bytes de algunos paquetes. Nunca ejecuta ni modifica nada.
//! Capa 1: REGLAS (propias de REX, distinguen MV/MZ, Mono/IL2CPP...).
//! Capa 2: reglas de SteamDB (MIT, recursos/motores_steamdb.ini) para reconocer
//! cualquier otro motor aunque REX aún no lo traduzca. Se pueden actualizar sin sacar versión.

use regex::{Regex, RegexSet};
use serde::Serialize;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};

/// Profundidad máxima de carpetas y tope de archivos a mirar.
/// 6 niveles: los juegos a veces vienen dentro de una carpeta extra al descomprimir.
const PROFUNDIDAD: usize = 6;
const MAXIMO: usize = 20_000;

/// 3 puntos = prueba casi segura, 1 = pista que necesita apoyo.
/// Un patrón sin "/" se compara solo con el nombre del archivo.
const REGLAS: &[(&str, &str, &[(&str, u32)])] = &[
    (
        "AliceSoft",
        "AS",
        &[
            ("*.ain", 3),
            ("system40.ini", 3),
            ("alicestart.ini", 3),
            ("*.ald", 1),
            ("*.afa", 1),
        ],
    ),
    (
        "Ren'Py",
        "RP",
        &[("renpy/*", 3), ("*.rpa", 3), ("*.rpyc", 3)],
    ),
    (
        "RPG Maker MZ",
        "MZ",
        &[
            ("*js/rmmz_core.js", 3),
            ("*.rmmzproject", 3),
            ("*.rmmzsave", 3),
        ],
    ),
    (
        "RPG Maker MV",
        "MV",
        &[
            ("*js/rpg_core.js", 3),
            ("*.rpgproject", 3),
            ("*.rpgsave", 3),
        ],
    ),
    (
        "RPG Maker VX Ace",
        "VA",
        &[("*.rgss3a", 3), ("*.rvdata2", 3)],
    ),
    ("RPG Maker VX", "VX", &[("*.rgss2a", 3), ("*.rvdata", 3)]),
    ("RPG Maker XP", "XP", &[("*.rgssad", 3), ("*.rxdata", 3)]),
    (
        "RPG Maker 2000/2003",
        "2K",
        &[("rpg_rt.ldb", 3), ("rpg_rt.exe", 1)],
    ),
    (
        "Wolf RPG",
        "WF",
        &[("*.wolf", 3), ("data/basicdata/game.dat", 3)],
    ),
    (
        "Unity (IL2CPP)",
        "U",
        &[
            ("gameassembly.dll", 3),
            ("*il2cpp_data/metadata/global-metadata.dat", 3),
        ],
    ),
    // Naninovel (novelas en Unity): XUnity también lo traduce. Pesa más que «Unity (Mono)».
    (
        "Unity (Naninovel)",
        "U",
        &[
            ("*_data/managed/elringus.naninovel.runtime.dll", 3),
            ("*_data/managed/assembly-csharp.dll", 1),
        ],
    ),
    (
        "Unity (Mono)",
        "U",
        &[("*_data/managed/assembly-csharp.dll", 3)],
    ),
    (
        "Unity",
        "U",
        &[("unityplayer.dll", 2), ("*_data/globalgamemanagers", 2)],
    ),
    (
        "Unreal",
        "UE",
        &[
            ("*content/paks/*.pak", 3),
            ("*content/paks/*.utoc", 3),
            ("*-win64-shipping.exe", 3),
            ("*-wingdk-shipping.exe", 3),
            // Unreal 3 y anteriores.
            ("*cookedpc/*", 3),
            ("*.upk", 2),
            ("*.u", 1),
        ],
    ),
    // RAGE (Rockstar): el nombre se afina leyendo la cabecera de un .rpf (ver confirmar).
    (
        "RAGE (Rockstar)",
        "RG",
        &[
            ("*.rpf", 1),
            ("metadata.dat", 1),
            ("gta5.exe", 3),
            ("gta5_enhanced.exe", 3),
            ("playgtav.exe", 3),
            ("rdr2.exe", 3),
            ("rdr.exe", 2),
            ("gtaiv.exe", 3),
            ("maxpayne3.exe", 3),
            // Suposición hasta ver el GTA VI de PC real.
            ("gta6*.exe", 2),
        ],
    ),
    // Los GTA clásicos y Bully no usan RAGE.
    (
        "RenderWare (Rockstar)",
        "RW",
        &[("gta3.exe", 3), ("gta-vc.exe", 3), ("gta_sa.exe", 3), ("gta-sa.exe", 3), ("bully.exe", 3), ("models/gta3.img", 2)],
    ),
    ("L.A. Noire (Team Bondi)", "LN", &[("lanoire.exe", 3)]),
    ("GameMaker", "GM", &[("data.win", 3)]),
    ("Godot", "GD", &[("*.pck", 2)]),
    ("KiriKiri", "KR", &[("*.xp3", 3)]),
    // Motores nuevos (del informe de investigación, 2026-12-15).
    (
        "TyranoScript",
        "TY",
        &[
            ("*data/scenario/*.ks", 3),
            ("tyrano/*", 3),
            ("package.nw", 1),
        ],
    ),
    (
        "Siglus",
        "SG",
        &[
            ("scene.pck", 3),
            ("gameexe.dat", 3),
            ("siglusengine*.exe", 3),
        ],
    ),
    ("Artemis", "AR", &[("*.pfs", 3)]),
    (
        "BGI / Ethornell",
        "BG",
        &[("bgi.exe", 3), ("data0*.arc", 1), ("sysgrp.arc", 2)],
    ),
    (
        "CatSystem2",
        "CS",
        &[("cs2.exe", 3), ("*.int", 1), ("cs2.conf", 2)],
    ),
    (
        "NScripter",
        "NS",
        &[("nscript.dat", 3), ("*.nsa", 3), ("*.ns2", 3), ("0.txt", 1), ("00.txt", 1)],
    ),
    ("Yu-Ris", "YR", &[("*.ypf", 3)]),
    ("QLIE", "QL", &[("gamedata/*.pack", 3)]),
    ("SRPG Studio", "SR", &[("data.dts", 3)]),
    // Más motores japoneses de novelas (firmas de nombre de GARbro; REX los reconoce, aún no los traduce).
    ("AdvHD (WillPlus)", "AH", &[("advhd.exe", 3), ("*.ws2", 3), ("rio.arc", 2)]),
    ("Majiro", "MJ", &[("*.mjo", 3), ("scenario.arc", 1), ("majiro.cfg", 2)]),
    ("Softpal", "SP", &[("pal.dll", 3), ("data.pac", 1)]),
    ("Malie", "ML", &[("malie.ini", 3), ("*.mls", 2)]),
    ("EntisGLS", "EG", &[("*.noa", 2)]),
    ("LiveMaker", "LM", &[("*.lsb", 3)]),
    (
        "NW.js / Electron",
        "JS",
        &[("package.nw", 2), ("resources/app.asar", 3)],
    ),
];

#[derive(Serialize, Debug)]
pub struct Resultado {
    pub motor: String,
    pub sigla: String,
    pub puntos: u32,
    /// "casi seguro" (3 o más puntos) o "probable".
    pub certeza: String,
    pub pruebas: Vec<String>,
    /// false = REX lo reconoce pero todavía no lo traduce (los cheats de memoria sí sirven).
    pub soporte: bool,
}

#[derive(Serialize)]
pub struct Deteccion {
    pub resultados: Vec<Resultado>,
    pub archivos_revisados: usize,
    pub recortado: bool,
    /// Antitrampas encontrados (reglas de SteamDB): REX solo avisa.
    pub antitrampas: Vec<String>,
}

/// Rutas relativas en minúsculas y con "/", sin bajar más de PROFUNDIDAD.
fn listar(base: &Path) -> (Vec<String>, Vec<PathBuf>, bool) {
    let (mut rutas, mut reales) = (Vec::new(), Vec::new());
    // A lo ancho: primero lo de arriba (Managed/, *_Data/), luego lo profundo (audio, StreamingAssets).
    let mut pila = std::collections::VecDeque::from([(base.to_path_buf(), 0usize)]);
    while let Some((carpeta, nivel)) = pila.pop_front() {
        let Ok(entradas) = fs::read_dir(&carpeta) else {
            continue;
        };
        for e in entradas.flatten() {
            let ruta = e.path();
            let Ok(tipo) = e.file_type() else { continue };
            if tipo.is_dir() {
                if nivel + 1 < PROFUNDIDAD {
                    pila.push_back((ruta, nivel + 1));
                }
            } else if let Ok(rel) = ruta.strip_prefix(base) {
                rutas.push(rel.to_string_lossy().replace('\\', "/").to_lowercase());
                reales.push(ruta.clone());
                if rutas.len() >= MAXIMO {
                    return (rutas, reales, true);
                }
            }
        }
    }
    (rutas, reales, false)
}

/// Comodines al estilo fnmatch: * (cualquier cosa) y ? (un carácter).
fn comodin(texto: &str, patron: &str) -> bool {
    let (t, p): (Vec<char>, Vec<char>) = (texto.chars().collect(), patron.chars().collect());
    let (mut i, mut j, mut estrella, mut marca) = (0, 0, None, 0);
    while i < t.len() {
        if j < p.len() && (p[j] == '?' || p[j] == t[i]) {
            i += 1;
            j += 1;
        } else if j < p.len() && p[j] == '*' {
            estrella = Some(j);
            marca = i;
            j += 1;
        } else if let Some(e) = estrella {
            j = e + 1;
            marca += 1;
            i = marca;
        } else {
            return false;
        }
    }
    p[j..].iter().all(|&c| c == '*')
}

fn coincide(ruta: &str, patron: &str) -> bool {
    let objetivo = if patron.contains('/') {
        ruta
    } else {
        ruta.rsplit('/').next().unwrap_or(ruta)
    };
    comodin(objetivo, patron)
}

/// Primeros 4 bytes de un archivo (solo lectura).
fn cabecera(ruta: &Path) -> Option<[u8; 4]> {
    let mut b = [0u8; 4];
    fs::File::open(ruta).ok()?.read_exact(&mut b).ok()?;
    Some(b)
}

/// Versión RAGE según la cabecera de un .rpf. Se guarda como número de 32 bits,
/// así que en disco puede verse "RPF2" o al revés "7FPR" (fuente: crate rage-rpf).
fn version_rpf(b: [u8; 4]) -> Option<u8> {
    if &b[..3] == b"RPF" {
        Some(b[3])
    } else if &b[1..] == b"FPR" {
        Some(b[0])
    } else {
        None
    }
}

fn juego_rage(v: u8) -> &'static str {
    match v {
        b'0' => "Table Tennis",
        b'2' | b'3' => "GTA IV",
        b'4' => "Max Payne 3",
        b'6' => "Red Dead Redemption",
        b'7' => "GTA V",
        b'8' => "Red Dead Redemption 2",
        // Formato que REX aún no conoce: lo más probable es un juego nuevo (GTA VI en PC).
        _ => "versión nueva (¿GTA VI?)",
    }
}

/// Confirma con el contenido lo que los nombres no aseguran. Devuelve puntos a sumar o restar.
fn confirmar(
    motor: &str,
    rutas: &[String],
    reales: &[PathBuf],
    nombre: &mut String,
    pruebas: &mut Vec<String>,
) -> i32 {
    let con_ext = |ext: &str| {
        rutas
            .iter()
            .zip(reales)
            .filter(move |(r, _)| r.ends_with(ext))
            .take(3)
            .filter_map(|(r, p)| Some((r.clone(), cabecera(p)?)))
            .collect::<Vec<_>>()
    };
    match motor {
        "RAGE (Rockstar)" => {
            if let Some((r, v)) = con_ext(".rpf")
                .into_iter()
                .find_map(|(r, b)| Some((r, version_rpf(b)?)))
            {
                // Las dos ediciones de GTA V usan RPF7: se distinguen por el .exe.
                let enhanced = v == b'7' && rutas.iter().any(|r| r.ends_with("gta5_enhanced.exe"));
                *nombre = format!("RAGE (Rockstar) · {}", if enhanced { "GTA V Enhanced" } else { juego_rage(v) });
                pruebas.push(format!("{r}: cabecera RPF{}", v as char));
                return 3;
            }
            0
        }
        // Siglus también usa .pck (scene.pck): solo es Godot si dice "GDPC".
        "Godot" => {
            let pcks = con_ext(".pck");
            if pcks.iter().any(|(_, b)| b == b"GDPC") {
                pruebas.push("cabecera GDPC".into());
                1
            } else {
                -2
            }
        }
        _ => 0,
    }
}

/// Godot 4 suele meter el .pck dentro del .exe («Embed PCK»): entonces los últimos 4 bytes
/// del .exe dicen «GDPC». Solo se miran los .exe de la carpeta principal (rápido).
fn godot_embebido(rutas: &[String], reales: &[PathBuf]) -> Option<String> {
    use std::io::{Read, Seek, SeekFrom};
    rutas.iter().zip(reales).filter(|(r, _)| !r.contains('/') && r.ends_with(".exe")).find_map(|(r, p)| {
        let mut f = fs::File::open(p).ok()?;
        f.seek(SeekFrom::End(-4)).ok()?;
        let mut b = [0u8; 4];
        f.read_exact(&mut b).ok()?;
        (&b == b"GDPC").then(|| r.clone())
    })
}

/// ¿REX traduce este motor? (Un solo sitio: lo mismo que sabe abrir traduccion::juego_de.)
pub fn traduce(motor: &str) -> bool {
    ["RPG Maker", "AliceSoft", "Ren'Py", "TyranoScript", "KiriKiri", "Wolf RPG", "Unity", "Godot"].iter().any(|m| motor.starts_with(m))
}

// ---------- Capa 2: reglas de SteamDB ----------

const STEAMDB_URL: &str =
    "https://raw.githubusercontent.com/SteamDatabase/FileDetectionRuleSets/master/rules.ini";
const ARCHIVO_REGLAS: &str = "motores_steamdb.ini";

/// Familias de SteamDB que REX ya conoce mejor con sus propias reglas (y soporta).
const IGUALES: &[(&str, &str)] = &[
    ("Unity", "Unity"),
    ("Unreal", "Unreal"),
    ("RPGMaker", "RPG Maker"),
    ("RenPy", "Ren'Py"),
    ("Godot", "Godot"),
    ("GameMaker", "GameMaker"),
    ("KiriKiri", "KiriKiri"),
    ("TyranoBuilder", "TyranoScript"),
    ("CatSystem2", "CatSystem2"),
    ("NScripter", "NScripter"),
    ("YU-RIS", "Yu-Ris"),
    ("SRPG_Studio", "SRPG Studio"),
    ("WolfRPGEditor", "Wolf RPG"),
];

pub struct ReglasSteam {
    motores: RegexSet,
    nombres_motor: Vec<String>,
    anti: RegexSet,
    nombres_anti: Vec<String>,
}

/// Lee el rules.ini de SteamDB. El crate regex no tiene grupos atómicos ni
/// cuantificadores posesivos: se cambian por sus versiones normales (mismo resultado aquí).
pub fn leer_reglas(texto: &str) -> Result<ReglasSteam, String> {
    let (mut seccion, mut motores, mut anti) = (String::new(), vec![], vec![]);
    for linea in texto.lines().map(str::trim) {
        if linea.is_empty() || linea.starts_with(';') {
            continue;
        }
        if linea.starts_with('[') {
            seccion = linea.trim_matches(['[', ']']).to_string();
            continue;
        }
        let Some((clave, valor)) = linea.split_once(" = ") else {
            continue;
        };
        let destino = match seccion.as_str() {
            "Engine" => &mut motores,
            "AntiCheat" => &mut anti,
            _ => continue,
        };
        let patron = valor
            .split(" ;")
            .next()
            .unwrap_or("")
            .trim()
            .replace("(?>", "(?:")
            .replace("++", "+")
            .replace("*+", "*")
            .replace("?+", "?");
        let patron = format!("(?i){patron}");
        // Una regla rota no tumba las demás.
        if Regex::new(&patron).is_ok() {
            destino.push((clave.trim().trim_end_matches("[]").to_string(), patron));
        }
    }
    if motores.len() < 50 {
        return Err(format!(
            "Lista de motores incompleta ({} reglas)",
            motores.len()
        ));
    }
    let set = |v: &Vec<(String, String)>| {
        RegexSet::new(v.iter().map(|(_, p)| p)).map_err(|e| e.to_string())
    };
    Ok(ReglasSteam {
        motores: set(&motores)?,
        anti: set(&anti)?,
        nombres_motor: motores.into_iter().map(|(n, _)| n).collect(),
        nombres_anti: anti.into_iter().map(|(n, _)| n).collect(),
    })
}

static CARPETA_DATOS: OnceLock<PathBuf> = OnceLock::new();
static STEAMDB: RwLock<Option<Arc<ReglasSteam>>> = RwLock::new(None);

/// Se llama al abrir REX: ahí se guarda la lista descargada (si la hay).
pub fn usar_carpeta(dir: PathBuf) {
    let _ = CARPETA_DATOS.set(dir);
}

fn steamdb() -> Option<Arc<ReglasSteam>> {
    if let Some(r) = STEAMDB.read().ok()?.as_ref() {
        return Some(r.clone());
    }
    let descargada = CARPETA_DATOS
        .get()
        .and_then(|d| fs::read_to_string(d.join(ARCHIVO_REGLAS)).ok())
        .and_then(|t| leer_reglas(&t).ok());
    let reglas = Arc::new(match descargada {
        Some(r) => r,
        None => leer_reglas(include_str!("../recursos/motores_steamdb.ini")).ok()?,
    });
    *STEAMDB.write().ok()? = Some(reglas.clone());
    Some(reglas)
}

fn bonito(clave: &str) -> String {
    clave.replace("_OR_", " / ").replace('_', " ")
}

/// Añade los motores que solo SteamDB reconoce y devuelve los antitrampas encontrados.
fn sumar_steamdb(rutas: &[String], resultados: &mut Vec<Resultado>) -> Vec<String> {
    let Some(reglas) = steamdb() else {
        return vec![];
    };
    let mut motores: Vec<(String, Vec<String>)> = vec![];
    let mut anti: Vec<String> = vec![];
    for r in rutas {
        for i in reglas.motores.matches(r).iter() {
            let n = &reglas.nombres_motor[i];
            match motores.iter_mut().find(|(m, _)| m == n) {
                Some((_, p)) if p.len() < 2 && !p.contains(r) => p.push(r.clone()),
                Some(_) => {}
                None => motores.push((n.clone(), vec![r.clone()])),
            }
        }
        for i in reglas.anti.matches(r).iter() {
            let n = bonito(&reglas.nombres_anti[i]);
            if !anti.contains(&n) {
                anti.push(n);
            }
        }
    }
    for (clave, pruebas) in motores {
        let familia = IGUALES.iter().find(|(s, _)| *s == clave).map(|(_, f)| *f);
        // Si REX ya lo detectó con sus reglas finas, no se repite.
        if familia.is_some_and(|f| resultados.iter().any(|x| x.motor.starts_with(f))) {
            continue;
        }
        let motor = familia
            .map(str::to_string)
            .unwrap_or_else(|| bonito(&clave));
        let soporte = traduce(&motor);
        resultados.push(Resultado {
            sigla: motor
                .chars()
                .filter(|c| c.is_alphanumeric())
                .take(2)
                .collect::<String>()
                .to_uppercase(),
            motor,
            // Familia que REX conoce pero sus reglas finas no confirmaron: solo "probable".
            puntos: if familia.is_some() { 2 } else { 3 },
            certeza: if familia.is_some() {
                "probable"
            } else {
                "casi seguro"
            }
            .into(),
            pruebas,
            soporte,
        });
    }
    anti
}

/// Descarga la lista de SteamDB más nueva y la usa desde ya (sin sacar versión de REX).
#[tauri::command]
pub async fn motores_actualizar_reglas(app: tauri::AppHandle) -> Result<String, String> {
    use tauri::Manager;
    let texto = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?
        .get(STEAMDB_URL)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|e| format!("No se pudo descargar la lista: {e}"))?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    let reglas = leer_reglas(&texto)?;
    let total = reglas.nombres_motor.len();
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join(ARCHIVO_REGLAS), &texto).map_err(|e| e.to_string())?;
    *STEAMDB.write().map_err(|e| e.to_string())? = Some(Arc::new(reglas));
    Ok(format!("Lista de motores actualizada ({total} reglas)"))
}

pub fn detectar(carpeta: &Path) -> Result<Deteccion, String> {
    if !carpeta.is_dir() {
        return Err(format!("No es una carpeta: {}", carpeta.display()));
    }
    let (rutas, reales, recortado) = listar(carpeta);
    let mut resultados: Vec<Resultado> = REGLAS
        .iter()
        .filter_map(|(motor, sigla, reglas)| {
            let mut puntos: i32 = 0;
            let mut pruebas = Vec::new();
            for (patron, valor) in reglas.iter() {
                if let Some(r) = rutas.iter().find(|r| coincide(r, patron)) {
                    puntos += *valor as i32;
                    pruebas.push(r.clone());
                }
            }
            let mut nombre = motor.to_string();
            if puntos > 0 {
                puntos += confirmar(motor, &rutas, &reales, &mut nombre, &mut pruebas);
            }
            let puntos = puntos.max(0) as u32;
            (puntos >= 2).then(|| Resultado {
                motor: nombre,
                sigla: sigla.to_string(),
                puntos,
                certeza: if puntos >= 3 {
                    "casi seguro"
                } else {
                    "probable"
                }
                .into(),
                pruebas,
                soporte: traduce(motor),
            })
        })
        .collect();
    if !resultados.iter().any(|r| r.motor == "Godot") {
        if let Some(exe) = godot_embebido(&rutas, &reales) {
            resultados.push(Resultado { motor: "Godot".into(), sigla: "GD".into(), puntos: 3, certeza: "casi seguro".into(), pruebas: vec![format!("{exe}: .pck dentro del .exe (GDPC)")], soporte: traduce("Godot") });
        }
    }
    // Los datos pueden estar dentro de un paquete o de un solo .exe: ahí los nombres sueltos no dicen nada.
    if !resultados.iter().any(|r| r.motor.starts_with("RPG Maker") || r.motor.starts_with("Wolf")) {
        if let Some(p) = rex_parche_nucleo::empaquetado::buscar(carpeta) {
            let motor = rex_parche_nucleo::empaquetado::motor(&p);
            let sigla = REGLAS.iter().find(|r| r.0 == motor).map_or("", |r| r.1);
            resultados.retain(|r| r.sigla != "JS");
            let donde = p.archivo.file_name().unwrap_or_default().to_string_lossy();
            resultados.push(Resultado { motor: motor.into(), sigla: sigla.into(), puntos: 4, certeza: "casi seguro".into(), pruebas: vec![format!("{donde}: trae el juego dentro")], soporte: true });
        }
    }
    let antitrampas = sumar_steamdb(&rutas, &mut resultados);
    // Si ya se sabe qué tipo de Unity es, el "Unity" genérico sobra.
    if resultados.iter().any(|r| r.motor.starts_with("Unity (")) {
        resultados.retain(|r| r.motor != "Unity");
    }
    resultados.sort_by(|a, b| b.puntos.cmp(&a.puntos));
    Ok(Deteccion {
        resultados,
        archivos_revisados: rutas.len(),
        recortado,
        antitrampas,
    })
}

/// Se ejecuta en otro hilo para que la ventana no se congele.
#[tauri::command]
pub async fn detectar_motor(carpeta: String) -> Result<Deteccion, String> {
    tauri::async_runtime::spawn_blocking(move || detectar(Path::new(&carpeta)))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn juego_falso(nombre: &str, archivos: &[&str]) -> std::path::PathBuf {
        let base = std::env::temp_dir()
            .join("rex_pruebas_motores")
            .join(nombre);
        let _ = fs::remove_dir_all(&base);
        for a in archivos {
            let ruta = base.join(a);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, b"").unwrap();
        }
        base
    }

    fn primero(nombre: &str, archivos: &[&str]) -> Option<String> {
        detectar(&juego_falso(nombre, archivos))
            .unwrap()
            .resultados
            .first()
            .map(|r| r.motor.clone())
    }

    #[test]
    fn comodines() {
        assert!(comodin("rmmz_core.js", "*.js"));
        assert!(comodin("www/js/rpg_core.js", "*js/rpg_core.js"));
        assert!(!comodin("data.win.bak", "data.win"));
        assert!(comodin("a", "?"));
    }

    #[test]
    fn detecta_motores() {
        assert_eq!(
            primero("mz", &["Game.exe", "js/rmmz_core.js"]).as_deref(),
            Some("RPG Maker MZ")
        );
        assert_eq!(
            primero("mv", &["www/js/rpg_core.js", "www/save/file1.rpgsave"]).as_deref(),
            Some("RPG Maker MV")
        );
        assert_eq!(
            primero(
                "unity",
                &["UnityPlayer.dll", "Juego_Data/globalgamemanagers"]
            )
            .as_deref(),
            Some("Unity")
        );
        assert_eq!(
            primero("alice", &["Rance.ain", "System40.ini"]).as_deref(),
            Some("AliceSoft")
        );
        assert_eq!(
            primero("renpy", &["renpy/main.py", "game/archive.rpa"]).as_deref(),
            Some("Ren'Py")
        );
        assert_eq!(
            primero("nani", &["UnityPlayer.dll", "Juego_Data/Managed/Assembly-CSharp.dll", "Juego_Data/Managed/Elringus.Naninovel.Runtime.dll"]).as_deref(),
            Some("Unity (Naninovel)")
        );
        assert!(traduce("Unity (Naninovel)"));
        assert_eq!(primero("advhd", &["AdvHD.exe", "Rio.arc"]).as_deref(), Some("AdvHD (WillPlus)"));
        assert_eq!(primero("pal", &["PAL.dll", "data.pac"]).as_deref(), Some("Softpal"));
        assert!(!traduce("Softpal"));
        assert_eq!(primero("vacio", &["leeme.txt"]), None);
    }

    /// Como juego_falso, pero con contenido en algunos archivos.
    fn juego_con(nombre: &str, archivos: &[(&str, &[u8])]) -> std::path::PathBuf {
        let base = juego_falso(nombre, &[]);
        for (a, datos) in archivos {
            let ruta = base.join(a);
            fs::create_dir_all(ruta.parent().unwrap()).unwrap();
            fs::write(ruta, datos).unwrap();
        }
        base
    }

    #[test]
    fn rage_por_cabecera() {
        let d = detectar(&juego_con(
            "gtav",
            &[("GTA5.exe", b""), ("x64a.rpf", b"7FPR....")],
        ))
        .unwrap();
        assert_eq!(d.resultados[0].motor, "RAGE (Rockstar) · GTA V");
        assert!(!d.resultados[0].soporte);
        let d = detectar(&juego_con("rdr2", &[("x64/data.rpf", b"8FPR")])).unwrap();
        assert_eq!(
            d.resultados[0].motor,
            "RAGE (Rockstar) · Red Dead Redemption 2"
        );
        // Formato desconocido = RAGE nuevo (pensado para GTA VI en PC).
        let d = detectar(&juego_con(
            "gta6",
            &[("GTA6.exe", b""), ("common.rpf", b"9FPR")],
        ))
        .unwrap();
        assert_eq!(
            d.resultados[0].motor,
            "RAGE (Rockstar) · versión nueva (¿GTA VI?)"
        );
        let d = detectar(&juego_con("gta5e", &[("GTA5_Enhanced.exe", b""), ("x64a.rpf", b"7FPR")])).unwrap();
        assert_eq!(d.resultados[0].motor, "RAGE (Rockstar) · GTA V Enhanced");
        assert_eq!(primero("gtasa", &["gta_sa.exe", "models/gta3.img"]).as_deref(), Some("RenderWare (Rockstar)"));
        // Un .rpf que no es de Rockstar no basta.
        assert_eq!(primero("rpf_falso", &["algo.rpf"]), None);
    }

    #[test]
    fn godot_solo_con_gdpc() {
        let siglus = detectar(&juego_con(
            "siglus",
            &[("Scene.pck", b"\0\0\0\0"), ("Gameexe.dat", b"")],
        ))
        .unwrap();
        assert!(siglus.resultados.iter().all(|r| r.motor != "Godot"));
        assert_eq!(siglus.resultados[0].motor, "Siglus");
        let godot = detectar(&juego_con("godot", &[("Juego.pck", b"GDPC")])).unwrap();
        assert_eq!(godot.resultados[0].motor, "Godot");
        let embebido = detectar(&juego_con("godot4", &[("Juego.exe", b"MZ....datos....GDPC")])).unwrap();
        assert_eq!(embebido.resultados[0].motor, "Godot");
        assert!(embebido.resultados[0].soporte);
    }

    #[test]
    fn unreal_viejo_y_shipping() {
        assert_eq!(
            primero("ue3", &["Juego/CookedPC/Startup.upk"]).as_deref(),
            Some("Unreal")
        );
        assert_eq!(
            primero("ue5", &["Binaries/Win64/Juego-Win64-Shipping.exe"]).as_deref(),
            Some("Unreal")
        );
    }

    #[test]
    fn steamdb_motores_aaa_y_antitrampas() {
        let d = detectar(&juego_falso("re", &["re_chunk_000.pak", "re4.exe"])).unwrap();
        assert_eq!(d.resultados[0].motor, "RE Engine");
        assert!(!d.resultados[0].soporte);
        let d = detectar(&juego_falso(
            "cs2",
            &["game/csgo/gameinfo.gi", "BEService_x64.exe"],
        ))
        .unwrap();
        assert_eq!(d.resultados[0].motor, "Source2");
        assert!(d.antitrampas.contains(&"BattlEye".to_string()));
        // Ren'Py: REX ya lo detecta, SteamDB no lo repite.
        let d = detectar(&juego_falso(
            "renpy2",
            &["renpy/main.py", "game/archive.rpa"],
        ))
        .unwrap();
        assert_eq!(
            d.resultados
                .iter()
                .filter(|r| r.motor.contains("Ren"))
                .count(),
            1
        );
    }

    #[test]
    fn reglas_steamdb_cargan() {
        let r = leer_reglas(include_str!("../recursos/motores_steamdb.ini")).unwrap();
        assert!(r.nombres_motor.len() > 150, "{}", r.nombres_motor.len());
        assert!(leer_reglas("[Engine]\nA = x").is_err());
    }

    #[test]
    fn una_pista_sola_no_basta() {
        // rpg_rt.exe vale 1 punto: sin rpg_rt.ldb REX no afirma la versión.
        // (SteamDB sí lo reconoce como "RPG Maker" genérico, solo "probable".)
        let d = detectar(&juego_falso("pista", &["RPG_RT.exe"])).unwrap();
        assert_eq!(d.resultados.len(), 1);
        assert_eq!(
            (
                d.resultados[0].motor.as_str(),
                d.resultados[0].certeza.as_str()
            ),
            ("RPG Maker", "probable")
        );
    }

    /// Prueba manual con un juego real:
    /// $env:REX_CARPETA="S:\jogos\..."; cargo test juego_real -- --ignored --nocapture
    #[test]
    #[ignore]
    fn juego_real() {
        let carpeta = std::env::var("REX_CARPETA").expect("pon REX_CARPETA");
        let d = detectar(Path::new(&carpeta)).unwrap();
        println!("{} archivos revisados", d.archivos_revisados);
        for r in d.resultados {
            println!(
                "{} ({} puntos, {}): {:?}",
                r.motor, r.puntos, r.certeza, r.pruebas
            );
        }
    }

    #[test]
    fn carpeta_inexistente() {
        assert!(detectar(Path::new("Z:/no/existe/rex")).is_err());
    }
}
