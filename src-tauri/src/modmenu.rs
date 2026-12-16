//! Menú de trucos en vivo con la tecla Insert, hecho con el lenguaje del propio motor
//! (lo más estable): un plugin JS en RPG Maker MV/MZ y una pantalla .rpy en Ren'Py.
//! Se instala como archivo aparte y se quita con un botón; no se inyecta ninguna DLL.

use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

const PLUGIN_JS: &str = include_str!("../recursos/REX_Menu.js");
const MENU_RPY: &str = include_str!("../recursos/zzz_rex_menu.rpy");
const NOMBRE: &str = "REX_Menu";

#[derive(Serialize)]
pub struct EstadoMenu {
    /// "rpgmaker", "renpy" o null si este motor aún no tiene menú.
    motor: Option<&'static str>,
    instalado: bool,
    explica: String,
}

enum Destino {
    RpgMaker { plugins_js: PathBuf },
    RenPy { game: PathBuf },
}

fn destino(carpeta: &Path) -> Option<Destino> {
    for base in [carpeta.to_path_buf(), carpeta.join("www")] {
        let p = base.join("js").join("plugins.js");
        if p.is_file() {
            return Some(Destino::RpgMaker { plugins_js: p });
        }
    }
    let game = carpeta.join("game");
    let es_renpy = carpeta.join("renpy").is_dir()
        || std::fs::read_dir(&game).ok().is_some_and(|rd| {
            rd.flatten().any(|e| {
                let n = e.file_name().to_string_lossy().to_lowercase();
                n.ends_with(".rpa") || n.ends_with(".rpyc") || n.ends_with(".rpy")
            })
        });
    es_renpy.then_some(Destino::RenPy { game })
}

/// plugins.js es `var $plugins =\n[ ... ];` : se lee y escribe solo la lista.
fn leer_plugins(p: &Path) -> Result<(String, Vec<Value>, String), String> {
    let t = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
    let (i, f) = (t.find('[').ok_or("plugins.js raro")?, t.rfind(']').ok_or("plugins.js raro")?);
    let lista: Vec<Value> = serde_json::from_str(&t[i..=f]).map_err(|e| format!("No entiendo plugins.js: {e}"))?;
    Ok((t[..i].to_string(), lista, t[f + 1..].to_string()))
}
fn escribir_plugins(p: &Path, antes: &str, lista: &[Value], despues: &str) -> Result<(), String> {
    let cuerpo = lista.iter().map(|v| serde_json::to_string(v).unwrap()).collect::<Vec<_>>().join(",\n");
    let tmp = p.with_extension("js.rextmp");
    std::fs::write(&tmp, format!("{antes}[\n{cuerpo}\n]{despues}")).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, p).map_err(|e| e.to_string())
}

/// Si el juego está abierto, el menú se carga la próxima vez que se abra.
fn aviso_abierto(carpeta: &Path) -> &'static str {
    if crate::cheats::juego_abierto(carpeta) {
        " El juego está abierto: ciérralo y ábrelo otra vez para que aparezca."
    } else {
        ""
    }
}

fn estado(carpeta: &Path) -> EstadoMenu {
    match destino(carpeta) {
        Some(Destino::RpgMaker { plugins_js }) => EstadoMenu {
            motor: Some("rpgmaker"),
            instalado: plugins_js.parent().unwrap().join("plugins").join(format!("{NOMBRE}.js")).is_file(),
            explica: "Tecla Insert o F7. Dinero, curar, subir nivel, objetos, variables (afecto, misiones), interruptores, velocidad x2/x3, atravesar paredes y quitar combates. El juego se pausa mientras está abierto.".into(),
        },
        Some(Destino::RenPy { game }) => EstadoMenu {
            motor: Some("renpy"),
            instalado: game.join("zzz_rex_menu.rpy").is_file(),
            explica: "Lista con buscador de todas las variables del juego (afecto, dinero, días…) para subirlas o bajarlas, y activar o desactivar las de sí/no.".into(),
        },
        None => EstadoMenu {
            motor: None,
            instalado: false,
            explica: "Este motor aún no tiene menú dentro del juego. Usa la pestaña Cheats para editar la partida guardada.".into(),
        },
    }
}

#[tauri::command]
pub fn modmenu_estado(carpeta: String) -> EstadoMenu {
    estado(Path::new(&carpeta))
}

pub fn modmenu_instalar_sync(carpeta: String) -> Result<String, String> {
    match destino(Path::new(&carpeta)).ok_or("Este motor aún no tiene menú dentro del juego")? {
        Destino::RpgMaker { plugins_js } => {
            let (antes, mut lista, despues) = leer_plugins(&plugins_js)?;
            let bak = plugins_js.with_extension("js.rexbak");
            if !bak.exists() {
                std::fs::copy(&plugins_js, &bak).map_err(|e| e.to_string())?;
            }
            let dir = plugins_js.parent().unwrap().join("plugins");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            std::fs::write(dir.join(format!("{NOMBRE}.js")), PLUGIN_JS).map_err(|e| e.to_string())?;
            lista.retain(|v| v["name"] != NOMBRE);
            lista.push(serde_json::json!({ "name": NOMBRE, "status": true, "description": "Menú de REX (Insert o F7)", "parameters": {} }));
            escribir_plugins(&plugins_js, &antes, &lista, &despues)?;
            // Comprobación: si plugins.js no quedó legible, se vuelve al original (el juego no arrancaría).
            let bien = leer_plugins(&plugins_js).is_ok_and(|(_, l, _)| l.iter().any(|v| v["name"] == NOMBRE));
            if !bien {
                std::fs::copy(&bak, &plugins_js).map_err(|e| e.to_string())?;
                return Err("No pude instalar el menú sin riesgo; dejé el juego como estaba.".into());
            }
            Ok(format!("Menú instalado. Abre el juego y pulsa Insert (o F7).{}", aviso_abierto(Path::new(&carpeta))))
        }
        Destino::RenPy { game } => {
            std::fs::write(game.join("zzz_rex_menu.rpy"), MENU_RPY).map_err(|e| e.to_string())?;
            // Un .rpyc viejo de otra versión del menú podría tener prioridad: se borra.
            let _ = std::fs::remove_file(game.join("zzz_rex_menu.rpyc"));
            Ok(format!("Menú instalado. Abre el juego y pulsa Insert o F7 (la primera vez tarda un poco más en abrir).{}", aviso_abierto(Path::new(&carpeta))))
        }
    }
}

pub fn modmenu_quitar_sync(carpeta: String) -> Result<String, String> {
    match destino(Path::new(&carpeta)).ok_or("No hay menú que quitar")? {
        Destino::RpgMaker { plugins_js } => {
            let (antes, mut lista, despues) = leer_plugins(&plugins_js)?;
            lista.retain(|v| v["name"] != NOMBRE);
            escribir_plugins(&plugins_js, &antes, &lista, &despues)?;
            let _ = std::fs::remove_file(plugins_js.parent().unwrap().join("plugins").join(format!("{NOMBRE}.js")));
            let _ = std::fs::remove_file(plugins_js.parent().unwrap().join("plugins").join("REX_Menu_tec.json"));
            let _ = std::fs::remove_file(plugins_js.with_extension("js.rexbak"));
        }
        Destino::RenPy { game } => {
            for f in ["zzz_rex_menu.rpy", "zzz_rex_menu.rpyc"] {
                let _ = std::fs::remove_file(game.join(f));
            }
        }
    }
    Ok("Menú quitado; el juego quedó como estaba.".into())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// El plugin tiene que funcionar en RPG Maker MV con NW.js viejo (Chromium 41-65):
    /// nada de sintaxis moderna, o el juego se cierra al arrancar.
    #[test]
    fn plugin_en_javascript_antiguo() {
        let codigo: String = PLUGIN_JS
            .lines()
            .map(|l| l.split(" // ").next().unwrap_or(""))
            .filter(|l| !l.trim_start().starts_with("//") && !l.trim_start().starts_with('*'))
            .collect::<Vec<_>>()
            .join("\n");
        for prohibido in ["?.", "??", "=>", "let ", "const ", "catch {", "flatMap", "`", "class ", "async ", "await ", "...", "inset:", "min("] {
            assert!(!codigo.contains(prohibido), "REX_Menu.js usa «{prohibido}», que rompe juegos MV viejos");
        }
    }
    #[test]
    fn instalar_y_quitar_en_rpgmaker() {
        let d = std::env::temp_dir().join("rex_prueba_modmenu");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("js")).unwrap();
        let original = "// Generated by RPG Maker.\n// Do not edit this file directly.\nvar $plugins =\n[\n{\"name\":\"A\",\"status\":true,\"description\":\"\",\"parameters\":{}}\n];\n";
        std::fs::write(d.join("js/plugins.js"), original).unwrap();
        let c = d.to_string_lossy().to_string();
        assert_eq!(modmenu_estado(c.clone()).motor, Some("rpgmaker"));
        modmenu_instalar_sync(c.clone()).unwrap();
        let t = std::fs::read_to_string(d.join("js/plugins.js")).unwrap();
        assert!(t.contains("REX_Menu") && t.starts_with("// Generated") && t.trim_end().ends_with("];"));
        assert!(modmenu_estado(c.clone()).instalado);
        modmenu_quitar_sync(c.clone()).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("js/plugins.js")).unwrap(), original);
        assert!(!d.join("js/plugins/REX_Menu.js").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[tauri::command]
pub async fn modmenu_instalar(app: tauri::AppHandle, carpeta: String) -> Result<String, String> {
    let c = carpeta.clone();
    let m = tauri::async_runtime::spawn_blocking(move || modmenu_instalar_sync(c))
        .await
        .map_err(|e| format!("Fallo interno: {e}"))??;
    crate::historial::anotar(
        &app,
        crate::historial::Nueva {
            tipo: "modmenu",
            carpeta: carpeta.clone(),
            resumen: "Mod menu instalado (tecla Insert)".into(),
            detalles: vec![m.clone()],
            reversa: crate::historial::Reversa::MenuQuitar { carpeta },
        },
    );
    Ok(m)
}

#[tauri::command]
pub async fn modmenu_quitar(app: tauri::AppHandle, carpeta: String) -> Result<String, String> {
    let c = carpeta.clone();
    let m = tauri::async_runtime::spawn_blocking(move || modmenu_quitar_sync(c))
        .await
        .map_err(|e| format!("Fallo interno: {e}"))??;
    crate::historial::anotar(
        &app,
        crate::historial::Nueva {
            tipo: "modmenu",
            carpeta: carpeta.clone(),
            resumen: "Mod menu quitado".into(),
            detalles: vec![m.clone()],
            reversa: crate::historial::Reversa::MenuPoner { carpeta },
        },
    );
    Ok(m)
}
