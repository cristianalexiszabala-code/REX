//! Menú de trucos en vivo con la tecla Insert, hecho con el lenguaje del propio motor
//! (lo más estable): un plugin JS en RPG Maker MV/MZ y una pantalla .rpy en Ren'Py.
//! Se instala como archivo aparte y se quita con un botón; no se inyecta ninguna DLL.

use serde::Serialize;
use serde_json::Value;
use std::path::{Path, PathBuf};

const PLUGIN_JS: &str = include_str!("../recursos/REX_Menu.js");
const MENU_RPY: &str = include_str!("../recursos/zzz_rex_menu.rpy");
const NOMBRE: &str = "REX_Menu";
const MENU_TYRANO: &str = include_str!("../recursos/REX_Menu_tyrano.js");
const TYRANO_JS: &str = "REX_Menu_tyrano.js";
const TYRANO_LINEA: &str = "<script src=\"./data/others/REX_Menu_tyrano.js\"></script><!--REX-->";

#[derive(Serialize)]
pub struct EstadoMenu {
    /// "rpgmaker", "renpy", "tyrano" o null si este motor aún no tiene menú.
    motor: Option<&'static str>,
    instalado: bool,
    explica: String,
    /// Solo RPG Maker con el menú puesto: si los cheats (velocidad, paredes, combates) se ponen solos al abrir el juego.
    recordar: Option<bool>,
}

const CHEATS_JSON: &str = "REX_Menu_cheats.json";

fn leer_recordados(plugins: &Path) -> Value {
    std::fs::read_to_string(plugins.join(CHEATS_JSON))
        .ok()
        .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| serde_json::json!({}))
}

enum Destino {
    RpgMaker { plugins_js: PathBuf },
    RenPy { game: PathBuf },
    /// TyranoScript con archivos sueltos: index.html + tyrano/ + data/.
    Tyrano { raiz: PathBuf },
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
    if es_renpy {
        return Some(Destino::RenPy { game });
    }
    for raiz in [carpeta.to_path_buf(), carpeta.join("resources").join("app")] {
        if raiz.join("index.html").is_file() && raiz.join("tyrano").is_dir() && raiz.join("data").join("scenario").is_dir() {
            return Some(Destino::Tyrano { raiz });
        }
    }
    None
}


/// plugins.js es `var $plugins =\n[ ... ];` : se lee y escribe solo la lista.
pub(crate) fn leer_plugins(p: &Path) -> Result<(String, Vec<Value>, String), String> {
    let t = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
    let (i, f) = (t.find('[').ok_or("plugins.js raro")?, t.rfind(']').ok_or("plugins.js raro")?);
    let lista: Vec<Value> = serde_json::from_str(&t[i..=f]).map_err(|e| format!("No entiendo plugins.js: {e}"))?;
    Ok((t[..i].to_string(), lista, t[f + 1..].to_string()))
}
pub(crate) fn escribir_plugins(p: &Path, antes: &str, lista: &[Value], despues: &str) -> Result<(), String> {
    let cuerpo = lista.iter().map(|v| serde_json::to_string(v).unwrap()).collect::<Vec<_>>().join(",\n");
    let tmp = p.with_extension("js.rextmp");
    let salto = if lista.is_empty() { "" } else { "\n" };
    std::fs::write(&tmp, format!("{antes}[\n{cuerpo}{salto}]{despues}")).map_err(|e| e.to_string())?;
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
        Some(Destino::RpgMaker { plugins_js }) => {
            let dir = plugins_js.parent().unwrap().join("plugins");
            let instalado = dir.join(format!("{NOMBRE}.js")).is_file();
            EstadoMenu {
                motor: Some("rpgmaker"),
                instalado,
                recordar: instalado.then(|| leer_recordados(&dir)["recordar"] == true),
                explica: "Tecla Insert o F7. Dinero, curar, subir nivel, objetos, variables (afecto, misiones), interruptores, velocidad x2/x3, atravesar paredes y quitar combates. El juego se pausa mientras está abierto.".into(),
            }
        }
        Some(Destino::RenPy { game }) => EstadoMenu {
            motor: Some("renpy"),
            instalado: game.join("zzz_rex_menu.rpy").is_file(),
            explica: "Lista con buscador de todas las variables del juego (afecto, dinero, días…) para subirlas o bajarlas, y activar o desactivar las de sí/no.".into(),
            recordar: None,
        },
        Some(Destino::Tyrano { raiz }) => EstadoMenu {
            motor: Some("tyrano"),
            instalado: std::fs::read_to_string(raiz.join("index.html")).is_ok_and(|t| t.contains(TYRANO_LINEA)),
            explica: "Tecla Insert o F7. Lista con buscador de las variables de la partida y del sistema (afecto, dinero, rutas…) para subirlas, bajarlas o activarlas.".into(),
            recordar: None,
        },
        None => EstadoMenu {
            motor: None,
            instalado: false,
            explica: "Este motor aún no tiene menú dentro del juego. Usa la pestaña Cheats para editar la partida guardada.".into(),
            recordar: None,
        },
    }
}

#[tauri::command]
pub fn modmenu_estado(carpeta: String) -> EstadoMenu {
    estado(Path::new(&carpeta))
}

/// Interruptor de la ficha "Poner mis cheats al jugar": el menú lo lee al abrir el juego.
/// Solo cambia `recordar`; los valores (velocidad, paredes, combates) los guarda el propio menú.
#[tauri::command]
pub fn modmenu_recordar(carpeta: String, recordar: bool) -> Result<String, String> {
    let Some(Destino::RpgMaker { plugins_js }) = destino(Path::new(&carpeta)) else {
        return Err("Recordar cheats solo está para RPG Maker MV/MZ por ahora".into());
    };
    let dir = plugins_js.parent().unwrap().join("plugins");
    if !dir.join(format!("{NOMBRE}.js")).is_file() {
        return Err("Primero instala el menú de trucos".into());
    }
    let mut v = leer_recordados(&dir);
    v["recordar"] = Value::Bool(recordar);
    let tmp = dir.join("REX_Menu_cheats.rextmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&v).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, dir.join(CHEATS_JSON)).map_err(|e| e.to_string())?;
    Ok(if recordar {
        "Listo: lo que actives en el menú (velocidad, paredes, combates) se pondrá solo al abrir el juego.".into()
    } else {
        "Listo: el juego empezará sin cheats puestos.".into()
    })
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
        Destino::Tyrano { raiz } => {
            let html = raiz.join("index.html");
            let t = std::fs::read_to_string(&html).map_err(|e| e.to_string())?;
            let fin = t.rfind("</body>").ok_or("No encuentro dónde poner el menú en index.html")?;
            let bak = html.with_extension("html.rexbak");
            if !bak.exists() {
                std::fs::copy(&html, &bak).map_err(|e| e.to_string())?;
            }
            let otros = raiz.join("data").join("others");
            std::fs::create_dir_all(&otros).map_err(|e| e.to_string())?;
            std::fs::write(otros.join(TYRANO_JS), MENU_TYRANO).map_err(|e| e.to_string())?;
            if t.contains(TYRANO_LINEA) {
                return Ok("El menú ya estaba instalado. Abre el juego y pulsa Insert (o F7).".into());
            }
            let nuevo = format!("{}{TYRANO_LINEA}\n{}", &t[..fin], &t[fin..]);
            let tmp = html.with_extension("html.rextmp");
            std::fs::write(&tmp, nuevo).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, &html).map_err(|e| e.to_string())?;
            Ok(format!("Menú instalado. Abre el juego y pulsa Insert (o F7).{}", aviso_abierto(Path::new(&carpeta))))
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
            let _ = std::fs::remove_file(plugins_js.parent().unwrap().join("plugins").join(CHEATS_JSON));
            let _ = std::fs::remove_file(plugins_js.with_extension("js.rexbak"));
        }
        Destino::RenPy { game } => {
            for f in ["zzz_rex_menu.rpy", "zzz_rex_menu.rpyc"] {
                let _ = std::fs::remove_file(game.join(f));
            }
        }
        Destino::Tyrano { raiz } => {
            let html = raiz.join("index.html");
            let t = std::fs::read_to_string(&html).map_err(|e| e.to_string())?;
            if t.contains(TYRANO_LINEA) {
                std::fs::write(&html, t.replace(&format!("{TYRANO_LINEA}\n"), "").replace(TYRANO_LINEA, "")).map_err(|e| e.to_string())?;
            }
            let _ = std::fs::remove_file(raiz.join("data").join("others").join(TYRANO_JS));
            let _ = std::fs::remove_file(html.with_extension("html.rexbak"));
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
        for js in [PLUGIN_JS, MENU_TYRANO] {
        let codigo: String = js
            .lines()
            .map(|l| l.split(" // ").next().unwrap_or(""))
            .filter(|l| !l.trim_start().starts_with("//") && !l.trim_start().starts_with('*'))
            .collect::<Vec<_>>()
            .join("\n");
        for prohibido in ["?.", "??", "=>", "let ", "const ", "catch {", "flatMap", "`", "class ", "async ", "await ", "...", "inset:", "min("] {
            assert!(!codigo.contains(prohibido), "El menú usa «{prohibido}», que rompe juegos con NW.js viejo");
        }
        }
    }

    #[test]
    fn instalar_y_quitar_en_tyrano() {
        let d = std::env::temp_dir().join("rex_prueba_modmenu_tyrano");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("tyrano")).unwrap();
        std::fs::create_dir_all(d.join("data/scenario")).unwrap();
        let original = "<html>\n<body>\n  <div id=\"tyrano_base\"></div>\n</body>\n</html>\n";
        std::fs::write(d.join("index.html"), original).unwrap();
        let c = d.to_string_lossy().to_string();
        assert_eq!(modmenu_estado(c.clone()).motor, Some("tyrano"));
        modmenu_instalar_sync(c.clone()).unwrap();
        assert!(modmenu_estado(c.clone()).instalado);
        assert!(d.join("data/others/REX_Menu_tyrano.js").is_file());
        modmenu_instalar_sync(c.clone()).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("index.html")).unwrap().matches("REX_Menu_tyrano").count(), 1);
        modmenu_quitar_sync(c.clone()).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("index.html")).unwrap(), original);
        assert!(!d.join("data/others/REX_Menu_tyrano.js").exists());
        let _ = std::fs::remove_dir_all(&d);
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
        assert_eq!(modmenu_estado(c.clone()).recordar, Some(false));
        std::fs::write(d.join("js/plugins/REX_Menu_cheats.json"), r#"{"velocidad":3,"paredes":true}"#).unwrap();
        modmenu_recordar(c.clone(), true).unwrap();
        assert_eq!(modmenu_estado(c.clone()).recordar, Some(true));
        let v: Value = serde_json::from_str(&std::fs::read_to_string(d.join("js/plugins/REX_Menu_cheats.json")).unwrap()).unwrap();
        assert_eq!(v["velocidad"], 3, "no debe borrar lo que guardó el menú");
        modmenu_quitar_sync(c.clone()).unwrap();
        assert_eq!(std::fs::read_to_string(d.join("js/plugins.js")).unwrap(), original);
        assert!(!d.join("js/plugins/REX_Menu.js").exists());
        assert!(!d.join("js/plugins/REX_Menu_cheats.json").exists());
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
