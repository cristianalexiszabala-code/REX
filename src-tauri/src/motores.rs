//! Detecta el motor de un juego mirando SOLO los nombres de sus archivos.
//! No abre, ejecuta ni modifica nada del juego. (Versión Rust de motores.py.)

use serde::Serialize;
use std::fs;
use std::path::Path;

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
        &[("*content/paks/*.pak", 3), ("*content/paks/*.utoc", 3)],
    ),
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
        &[("nscript.dat", 3), ("arc.nsa", 3), ("0.txt", 1)],
    ),
    ("Yu-Ris", "YR", &[("*.ypf", 3)]),
    ("QLIE", "QL", &[("gamedata/*.pack", 3)]),
    ("SRPG Studio", "SR", &[("data.dts", 3)]),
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
}

#[derive(Serialize)]
pub struct Deteccion {
    pub resultados: Vec<Resultado>,
    pub archivos_revisados: usize,
    pub recortado: bool,
}

/// Rutas relativas en minúsculas y con "/", sin bajar más de PROFUNDIDAD.
fn listar(base: &Path) -> (Vec<String>, bool) {
    let mut rutas = Vec::new();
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
                if rutas.len() >= MAXIMO {
                    return (rutas, true);
                }
            }
        }
    }
    (rutas, false)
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

pub fn detectar(carpeta: &Path) -> Result<Deteccion, String> {
    if !carpeta.is_dir() {
        return Err(format!("No es una carpeta: {}", carpeta.display()));
    }
    let (rutas, recortado) = listar(carpeta);
    let mut resultados: Vec<Resultado> = REGLAS
        .iter()
        .filter_map(|(motor, sigla, reglas)| {
            let mut puntos = 0;
            let mut pruebas = Vec::new();
            for (patron, valor) in reglas.iter() {
                if let Some(r) = rutas.iter().find(|r| coincide(r, patron)) {
                    puntos += valor;
                    pruebas.push(r.clone());
                }
            }
            (puntos >= 2).then(|| Resultado {
                motor: motor.to_string(),
                sigla: sigla.to_string(),
                puntos,
                certeza: if puntos >= 3 {
                    "casi seguro"
                } else {
                    "probable"
                }
                .into(),
                pruebas,
            })
        })
        .collect();
    // Si ya se sabe qué tipo de Unity es, el "Unity" genérico sobra.
    if resultados.iter().any(|r| r.motor.starts_with("Unity (")) {
        resultados.retain(|r| r.motor != "Unity");
    }
    resultados.sort_by(|a, b| b.puntos.cmp(&a.puntos));
    Ok(Deteccion {
        resultados,
        archivos_revisados: rutas.len(),
        recortado,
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
        assert_eq!(primero("vacio", &["leeme.txt"]), None);
    }

    #[test]
    fn una_pista_sola_no_basta() {
        // rpg_rt.exe vale 1 punto: sin rpg_rt.ldb no se afirma nada.
        assert_eq!(primero("pista", &["RPG_RT.exe"]), None);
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
