//! Menú de trucos en vivo con la tecla Insert, hecho con el lenguaje del propio motor
//! (lo más estable): un plugin JS en RPG Maker MV/MZ y una pantalla .rpy en Ren'Py.
//! Se instala como archivo aparte y se quita con un botón; no se inyecta ninguna DLL.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const PLUGIN_JS: &str = include_str!("../recursos/REX_Menu.js");
const MENU_RPY: &str = include_str!("../recursos/zzz_rex_menu.rpy");
const NOMBRE: &str = "REX_Menu";
const MENU_TYRANO: &str = include_str!("../recursos/REX_Menu_tyrano.js");
const TYRANO_JS: &str = "REX_Menu_tyrano.js";
const TYRANO_LINEA: &str = "<script src=\"./data/others/REX_Menu_tyrano.js\"></script><!--REX-->";

/// Marcas de los tres menús donde va lo elegido en Ajustes (JSON, sin comillas simples ni barras).
const MARCA_JS: &str = "/*REX_AJUSTES*/{}";
const MARCA_PY: &str = "loads('{}')";
/// Y las de la tabla de palabras con la que cada menú reconoce los valores por su nombre.
const PALABRAS_JS: &str = "/*REX_PALABRAS*/[]";
const PALABRAS_PY: &str = "loads('[]')";

/// Tecla que abre los menús (el de dentro del juego y el externo). `c` es el código de Windows,
/// que es el mismo `keyCode` de los navegadores.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct Tecla {
    pub c: u16,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    /// Como se muestra y como la entiende el atajo global de Linux: «Ctrl+K».
    pub n: String,
    /// Como la pide Ren'Py: «ctrl_K_k».
    py: String,
}

impl Tecla {
    /// De «Ctrl+Shift+K» (lo que guarda Ajustes). None si esa tecla estorbaría en un juego.
    pub fn leer(texto: &str) -> Option<Self> {
        let mut partes: Vec<&str> = texto.split('+').collect();
        let t = partes.pop()?;
        if partes.iter().any(|p| !["Ctrl", "Alt", "Shift"].contains(p)) {
            return None;
        }
        let (ctrl, alt, shift) = (partes.contains(&"Ctrl"), partes.contains(&"Alt"), partes.contains(&"Shift"));
        let f = t.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()).filter(|n| (1..=12).contains(n));
        let (c, py) = match t {
            "Insert" => (45, "INSERT".into()),
            "Home" => (36, "HOME".into()),
            "End" => (35, "END".into()),
            "PageUp" => (33, "PAGEUP".into()),
            "PageDown" => (34, "PAGEDOWN".into()),
            "Delete" => (46, "DELETE".into()),
            _ if f.is_some() => (111 + f?, t.to_string()),
            // Una letra sola abriría el menú al escribir un nombre dentro del juego.
            _ if t.len() == 1 && t.as_bytes()[0].is_ascii_alphanumeric() && (ctrl || alt) => (t.as_bytes()[0].to_ascii_uppercase() as u16, t.to_ascii_lowercase()),
            _ => return None,
        };
        let py = format!("{}{}{}K_{py}", if ctrl { "ctrl_" } else { "" }, if alt { "alt_" } else { "" }, if shift { "shift_" } else { "" });
        Some(Self { c, ctrl, alt, shift, n: texto.to_string(), py })
    }
}

/// Lo que se elige en Ajustes › Cheats para el menú de dentro del juego.
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
#[serde(default)]
pub struct AjustesMenu {
    tecla: Tecla,
    /// Porcentajes.
    opacidad: u16,
    tamano: u16,
    /// "izq", "centro" o "der".
    posicion: String,
    /// Solo RPG Maker: el juego se detiene mientras el menú está abierto.
    pausar: bool,
    /// Los marcados con ★ salen de primeros.
    favoritos: bool,
}

impl Default for AjustesMenu {
    fn default() -> Self {
        let tecla = Tecla { c: 45, ctrl: false, alt: false, shift: false, n: "Insert".into(), py: "K_INSERT".into() };
        Self { tecla, opacidad: 95, tamano: 100, posicion: "centro".into(), pausar: true, favoritos: true }
    }
}

static AJUSTES: Mutex<Option<AjustesMenu>> = Mutex::new(None);

fn ajustes() -> AjustesMenu {
    AJUSTES.lock().unwrap_or_else(|e| e.into_inner()).clone().unwrap_or_default()
}

pub fn tecla() -> Tecla {
    ajustes().tecla
}

fn con_ajustes(menu: &str, a: &AjustesMenu) -> String {
    let j = serde_json::to_string(a).unwrap_or_else(|_| "{}".into());
    let p = palabras_json();
    menu.replacen(MARCA_JS, &j, 1)
        .replacen(MARCA_PY, &format!("loads('{j}')"), 1)
        .replacen(PALABRAS_JS, &p, 1)
        .replacen(PALABRAS_PY, &format!("loads('{p}')"), 1)
}

/// [[icono, nombre, palabras de dentro, palabras sueltas], …]. La fila sin icono son las
/// palabras que indican que el valor es otra cosa (un precio, un tiempo…).
fn palabras_json() -> String {
    use crate::memoria::paquetes::{CATEGORIAS, RUIDO};
    let mut t: Vec<Value> = CATEGORIAS.iter().map(|c| serde_json::json!([c.0, c.1, c.2, c.3])).collect();
    t.push(serde_json::json!(["", "ruido", [], RUIDO]));
    Value::Array(t).to_string()
}

/// Archivo del menú dentro del juego y el contenido que debe tener.
fn archivo_menu(d: &Destino, a: &AjustesMenu) -> (PathBuf, String) {
    match d {
        Destino::RpgMaker { plugins_js } => (plugins_js.with_file_name("plugins").join(format!("{NOMBRE}.js")), con_ajustes(PLUGIN_JS, a)),
        Destino::RenPy { game } => (game.join("zzz_rex_menu.rpy"), con_ajustes(MENU_RPY, a)),
        Destino::Tyrano { raiz } => (raiz.join("data").join("others").join(TYRANO_JS), con_ajustes(MENU_TYRANO, a)),
    }
}

/// Archivo del menú de dentro del juego, si está instalado.
pub fn instalado_en(carpeta: &Path) -> Option<PathBuf> {
    Some(archivo_menu(&destino(carpeta)?, &ajustes()).0).filter(|f| f.is_file())
}

/// En Tyrano no siempre se pueden escribir archivos: que no avise no significa que no funcione.
#[cfg(windows)]
pub fn sin_aviso(carpeta: &Path) -> bool {
    matches!(destino(carpeta), Some(Destino::Tyrano { .. }))
}

/// Pone al día el menú de un juego que ya lo tiene: ajustes nuevos o menú más nuevo.
/// Nunca lo instala donde no estaba. Devuelve si cambió algo.
pub fn poner_al_dia(carpeta: &Path) -> bool {
    // El corrector de frases (F8) depende de la tecla del menú.
    crate::traduccion::corregir::poner_al_dia(carpeta);
    let Some(d) = destino(carpeta) else { return false };
    let (f, t) = archivo_menu(&d, &ajustes());
    // Sin archivo no hay menú: no se toca el juego.
    match std::fs::read_to_string(&f) {
        Ok(viejo) if viejo != t => {}
        _ => return false,
    }
    let tmp = f.with_extension("rextmp");
    if std::fs::write(&tmp, t).and_then(|()| std::fs::rename(&tmp, &f)).is_err() {
        let _ = std::fs::remove_file(&tmp);
        return false;
    }
    if matches!(d, Destino::RenPy { .. }) {
        let _ = std::fs::remove_file(f.with_extension("rpyc"));
    }
    true
}

/// Ajustes manda lo elegido al abrir REX y en cada cambio. Los juegos que ya tienen el menú
/// se ponen al día por detrás. Devuelve un aviso si la tecla no sirve (queda Insert).
#[tauri::command]
pub async fn modmenu_ajustes(app: tauri::AppHandle, tecla: String, opacidad: u16, tamano: u16, posicion: String, pausar: bool, favoritos: bool) -> Result<Option<String>, String> {
    let leida = Tecla::leer(&tecla);
    let mala = leida.is_none();
    let nuevo = AjustesMenu {
        tecla: leida.unwrap_or_else(|| AjustesMenu::default().tecla),
        opacidad: opacidad.clamp(40, 100),
        tamano: tamano.clamp(70, 150),
        posicion: if ["izq", "der"].contains(&posicion.as_str()) { posicion } else { "centro".into() },
        pausar,
        favoritos,
    };
    let anterior = AJUSTES.lock().unwrap_or_else(|e| e.into_inner()).replace(nuevo.clone());
    if anterior.as_ref() != Some(&nuevo) {
        if anterior.is_some_and(|a| a.tecla != nuevo.tecla) {
            crate::memoria::cambiar_tecla(&app);
        }
        let juegos = crate::biblioteca::leer(&app).unwrap_or_default();
        tauri::async_runtime::spawn_blocking(move || {
            for j in juegos.iter().filter(|j| !j.carpeta.is_empty()) {
                poner_al_dia(Path::new(&j.carpeta));
            }
        });
    }
    Ok(mala.then(|| "Esa tecla estorbaría dentro de los juegos, así que el menú sigue con Insert. Prueba con F9 o con Ctrl y una letra.".into()))
}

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
pub(crate) use crate::plugins_js::{escribir_plugins, leer_plugins};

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
                explica: "Dinero, grupo (nivel, vida, atributos, habilidades), objetos, variables (afecto, misiones) e interruptores. Muestra qué acaba de cambiar, puedes fijar valores, deshacer y guardar.".into(),
            }
        }
        Some(Destino::RenPy { game }) => EstadoMenu {
            motor: Some("renpy"),
            instalado: game.join("zzz_rex_menu.rpy").is_file(),
            explica: "Variables del juego (afecto, dinero, días…), también las de dentro de personajes. Muestra qué acaba de cambiar, puedes escribir el número, fijar, deshacer y guardar.".into(),
            recordar: None,
        },
        Some(Destino::Tyrano { raiz }) => EstadoMenu {
            motor: Some("tyrano"),
            instalado: std::fs::read_to_string(raiz.join("index.html")).is_ok_and(|t| t.contains(TYRANO_LINEA)),
            explica: "Variables de la partida y del sistema (afecto, dinero, rutas…). Muestra qué acaba de cambiar, puedes fijar valores, deshacer y guardar.".into(),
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
    let d = destino(Path::new(&carpeta)).ok_or("Este motor aún no tiene menú dentro del juego")?;
    let a = ajustes();
    let abre = if a.tecla.n == "F7" { "F7".to_string() } else { format!("{} (o F7)", a.tecla.n) };
    let (archivo, menu) = archivo_menu(&d, &a);
    match d {
        Destino::RpgMaker { plugins_js } => {
            let (antes, mut lista, despues) = leer_plugins(&plugins_js)?;
            let bak = plugins_js.with_extension("js.rexbak");
            if !bak.exists() {
                std::fs::copy(&plugins_js, &bak).map_err(|e| e.to_string())?;
            }
            let dir = plugins_js.parent().unwrap().join("plugins");
            std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            std::fs::write(&archivo, menu).map_err(|e| e.to_string())?;
            lista.retain(|v| v["name"] != NOMBRE);
            lista.push(serde_json::json!({ "name": NOMBRE, "status": true, "description": "Menú de trucos de REX", "parameters": {} }));
            escribir_plugins(&plugins_js, &antes, &lista, &despues)?;
            // Comprobación: si plugins.js no quedó legible, se vuelve al original (el juego no arrancaría).
            let bien = leer_plugins(&plugins_js).is_ok_and(|(_, l, _)| l.iter().any(|v| v["name"] == NOMBRE));
            if !bien {
                std::fs::copy(&bak, &plugins_js).map_err(|e| e.to_string())?;
                return Err("No pude instalar el menú sin riesgo; dejé el juego como estaba.".into());
            }
            Ok(format!("Menú instalado. Abre el juego y pulsa {abre}.{}", aviso_abierto(Path::new(&carpeta))))
        }
        Destino::RenPy { game } => {
            std::fs::write(&archivo, menu).map_err(|e| e.to_string())?;
            // Un .rpyc viejo de otra versión del menú podría tener prioridad: se borra.
            let _ = std::fs::remove_file(game.join("zzz_rex_menu.rpyc"));
            Ok(format!("Menú instalado. Abre el juego y pulsa {abre} (la primera vez tarda un poco más en abrir).{}", aviso_abierto(Path::new(&carpeta))))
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
            std::fs::write(&archivo, menu).map_err(|e| e.to_string())?;
            if t.contains(TYRANO_LINEA) {
                return Ok(format!("El menú ya estaba instalado. Abre el juego y pulsa {abre}."));
            }
            let nuevo = format!("{}{TYRANO_LINEA}\n{}", &t[..fin], &t[fin..]);
            let tmp = html.with_extension("html.rextmp");
            std::fs::write(&tmp, nuevo).map_err(|e| e.to_string())?;
            std::fs::rename(&tmp, &html).map_err(|e| e.to_string())?;
            Ok(format!("Menú instalado. Abre el juego y pulsa {abre}.{}", aviso_abierto(Path::new(&carpeta))))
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
        for js in [PLUGIN_JS, MENU_TYRANO, include_str!("../recursos/REX_Corregir.js"), include_str!("../recursos/REX_Corregir_tyrano.js")] {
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
    fn teclas_del_menu() {
        let t = Tecla::leer("Insert").unwrap();
        assert_eq!(t, AjustesMenu::default().tecla);
        let t = Tecla::leer("Ctrl+Shift+K").unwrap();
        assert_eq!((t.c, t.ctrl, t.alt, t.shift, t.py.as_str()), (75, true, false, true, "ctrl_shift_K_k"));
        assert_eq!(Tecla::leer("F8").map(|t| (t.c, t.py)), Some((119, "K_F8".into())));
        for mala in ["K", "Shift+K", "Enter", " ", "ArrowUp", "F13", "", "Ctrl+Ñ", "Meta+K"] {
            assert!(Tecla::leer(mala).is_none(), "{mala}");
        }
    }

    /// Las marcas siguen en los tres menús, y lo elegido llega a cada uno sin romperlo.
    #[test]
    fn los_ajustes_llegan_a_los_tres_menus() {
        let a = AjustesMenu { tecla: Tecla::leer("Ctrl+F9").unwrap(), posicion: "der".into(), pausar: false, ..Default::default() };
        for m in [PLUGIN_JS, MENU_TYRANO, MENU_RPY] {
            let t = con_ajustes(m, &a);
            assert!(t.contains(r#""n":"Ctrl+F9","py":"ctrl_K_F9"},"opacidad":95"#));
            assert!(!t.contains(MARCA_JS) && !t.contains(MARCA_PY));
            assert!(t.contains(r#""Dinero",["money""#) && !t.contains(PALABRAS_JS) && !t.contains(PALABRAS_PY));
            // Para probarlos con un motor de verdad (pruebas/menu_insert).
            if let Some(d) = std::env::var_os("REX_MENUS_SALIDA") {
                let n = if m == PLUGIN_JS { "REX_Menu.js" } else if m == MENU_RPY { "zzz_rex_menu.rpy" } else { TYRANO_JS };
                std::fs::write(Path::new(&d).join(n), con_ajustes(m, &AjustesMenu::default())).unwrap();
            }
        }
        let j = serde_json::to_string(&a).unwrap();
        for j in [j, palabras_json()] {
            assert!(!j.contains('\'') && !j.contains('\\'));
        }
    }

    /// Poner al día cambia el menú instalado, pero no lo pone donde no estaba.
    #[test]
    fn poner_al_dia_no_instala() {
        let d = std::env::temp_dir().join("rex_prueba_modmenu_dia");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("renpy")).unwrap();
        std::fs::create_dir_all(d.join("game")).unwrap();
        assert!(!poner_al_dia(&d) && !d.join("game/zzz_rex_menu.rpy").exists());
        std::fs::write(d.join("game/zzz_rex_menu.rpy"), "menú viejo").unwrap();
        std::fs::write(d.join("game/zzz_rex_menu.rpyc"), "x").unwrap();
        assert!(poner_al_dia(&d) && !d.join("game/zzz_rex_menu.rpyc").exists());
        assert!(!poner_al_dia(&d), "ya estaba al día");
        let _ = std::fs::remove_dir_all(&d);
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
            resumen: "Mod menu instalado".into(),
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
