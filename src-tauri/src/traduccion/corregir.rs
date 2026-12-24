//! Corregir la traducción dentro del juego (F8): RPG Maker MV/MZ, Ren'Py y TyranoScript.
//! El juego guarda lo corregido en un .json suyo (sirve con REX cerrado) y REX lo pasa a la
//! memoria de traducción como «manual», que ninguna traducción automática pisa. · CAZU
use super::memoria::Memoria;
use super::{consola, escribir_juego, novelas, Juego};
use serde_json::{json, Value};
use std::cell::RefCell;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub(super) const PLUGIN: &str = "REX_Corregir";
const MV_JS: &str = include_str!("../../recursos/REX_Corregir.js");
const TYRANO_JS: &str = include_str!("../../recursos/REX_Corregir_tyrano.js");
const RPY: &str = include_str!("../../recursos/zzz_rex_traductor_f8.rpy");

const MAPA: &str = "REX_Corregir_textos.json";
const HECHAS: &str = "REX_correcciones.json";
const TYRANO_ARCHIVO: &str = "REX_Corregir_tyrano.js";
pub(super) const TYRANO_LINEA: &str = "<script src=\"./data/others/REX_Corregir_tyrano.js\"></script><!--REX-->";
const RPY_ARCHIVO: &str = "zzz_rex_traductor_f8.rpy";
const RPY_IDIOMAS: &str = "rex_corregir.json";
const RPY_HECHAS: &str = "rex_correcciones.json";

/// Anota cada par (original, traducción) mientras se escribe la traducción, sin extraer otra vez.
#[derive(Default)]
pub struct Anotador(RefCell<(Vec<(String, Option<String>)>, HashSet<String>)>);

impl Anotador {
    pub fn buscar(&self, texto: &str, buscar: &dyn Fn(&str) -> Option<String>) -> Option<String> {
        let t = buscar(texto);
        let mut g = self.0.borrow_mut();
        if g.1.insert(texto.to_string()) {
            g.0.push((texto.to_string(), t.clone()));
        }
        t
    }

    fn mapa(&self, origen: &str, destino: &str) -> String {
        let pares: Vec<Value> = self
            .0
            .borrow()
            .0
            .iter()
            .map(|(o, t)| match t {
                Some(t) => json!([o, t]),
                None => json!([o]),
            })
            .collect();
        json!({ "origen": origen, "destino": destino, "pares": pares }).to_string()
    }
}

/// Dónde va el corrector en cada motor.
pub enum Destino {
    /// La carpeta data de RPG Maker MV/MZ.
    Rpg(PathBuf),
    /// La carpeta con index.html y data/.
    Tyrano(PathBuf),
    /// La carpeta game/.
    RenPy(PathBuf),
}

/// None: este motor no tiene corrector (o es un Tyrano dentro de package.nw).
pub fn destino(j: &Juego) -> Option<Destino> {
    match j {
        Juego::Rpg(data) => Some(Destino::Rpg(data.clone())),
        Juego::RenPy(r) => Some(Destino::RenPy(r.game.clone())),
        Juego::Novela(novelas::Juego::Tyrano(novelas::Tyrano::Carpeta { scenario, .. })) => {
            Some(Destino::Tyrano(scenario.parent()?.parent()?.to_path_buf()))
        }
        // El asar se saca a resources/app al traducir: desde ahí son archivos sueltos.
        Juego::Novela(novelas::Juego::Tyrano(novelas::Tyrano::Asar(a))) => Some(Destino::Tyrano(a.with_file_name("app"))),
        _ => None,
    }
}

impl Destino {
    fn carpeta(&self) -> Option<PathBuf> {
        match self {
            Destino::Rpg(data) => Some(data.parent()?.join("js").join("plugins")),
            Destino::Tyrano(raiz) => Some(raiz.join("data").join("others")),
            Destino::RenPy(game) => Some(game.clone()),
        }
    }

    fn script(&self) -> Option<PathBuf> {
        let n = match self {
            Destino::Rpg(_) => format!("{PLUGIN}.js"),
            Destino::Tyrano(_) => TYRANO_ARCHIVO.into(),
            Destino::RenPy(_) => RPY_ARCHIVO.into(),
        };
        Some(self.carpeta()?.join(n))
    }

    pub fn puesto(&self) -> bool {
        self.script().is_some_and(|p| p.is_file())
    }
}

/// La tecla del corrector: F8, o F6 si el menú de trucos ya usa F8.
pub fn tecla() -> &'static str {
    tecla_si(&crate::modmenu::tecla().n)
}

fn tecla_si(menu: &str) -> &'static str {
    if menu == "F8" {
        "F6"
    } else {
        "F8"
    }
}

fn contenido(d: &Destino, tecla: &str) -> String {
    let c = if tecla == "F6" { 117 } else { 119 };
    match d {
        Destino::Rpg(_) | Destino::Tyrano(_) => {
            let j = json!({ "tecla": { "c": c, "n": tecla } }).to_string();
            let base = if matches!(d, Destino::Rpg(_)) { MV_JS } else { TYRANO_JS };
            base.replacen("/*REX_AJUSTES*/{}", &j, 1)
        }
        Destino::RenPy(_) => {
            let j = json!({ "tecla": format!("K_{tecla}"), "n": tecla }).to_string();
            RPY.replacen("loads('{}')", &format!("loads('{j}')"), 1)
        }
    }
}

/// Pone el corrector con el mapa de frases. Si falla, la traducción queda igual de bien.
pub fn poner(d: &Destino, origen: &str, destino: &str, a: &Anotador) {
    if let Err(e) = poner_en(d, origen, destino, a, tecla()) {
        consola(format!("⚠ No pude poner el corrector de frases ({}): {e}", tecla()));
    }
}

fn poner_en(d: &Destino, origen: &str, destino: &str, a: &Anotador, tecla: &str) -> Result<(), String> {
    let (Some(dir), Some(script)) = (d.carpeta(), d.script()) else { return Ok(()) };
    match d {
        Destino::Rpg(data) => {
            let pj = data.parent().unwrap_or(data).join("js").join("plugins.js");
            if !pj.is_file() {
                return Ok(());
            }
            let original = fs::read(&pj).map_err(|e| e.to_string())?;
            let (antes, mut lista, despues) = crate::plugins_js::leer_plugins(&pj)?;
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            escribir_juego(&script, contenido(d, tecla))?;
            escribir_juego(&dir.join(MAPA), a.mapa(origen, destino))?;
            // Al final de la lista: así queda después de REX_Ajuste.
            lista.retain(|v| v["name"] != PLUGIN);
            lista.push(json!({ "name": PLUGIN, "status": true, "description": "REX: corregir la traducción mientras juegas", "parameters": {} }));
            crate::plugins_js::escribir_plugins(&pj, &antes, &lista, &despues)?;
            if crate::plugins_js::leer_plugins(&pj).is_err() {
                fs::write(&pj, original).map_err(|e| e.to_string())?;
                let _ = fs::remove_file(&script);
                let _ = fs::remove_file(dir.join(MAPA));
                return Err("plugins.js no quedaba legible; lo dejé como estaba".into());
            }
        }
        Destino::Tyrano(raiz) => {
            let html = raiz.join("index.html");
            let t = fs::read_to_string(&html).map_err(|e| e.to_string())?;
            let fin = t.rfind("</body>").ok_or("no encuentro dónde ponerlo en index.html")?;
            fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
            escribir_juego(&script, contenido(d, tecla))?;
            escribir_juego(&dir.join(MAPA), a.mapa(origen, destino))?;
            if !t.contains(TYRANO_LINEA) {
                escribir_juego(&html, format!("{}{TYRANO_LINEA}\n{}", &t[..fin], &t[fin..]))?;
            }
        }
        Destino::RenPy(game) => {
            escribir_juego(&script, contenido(d, tecla))?;
            escribir_juego(&game.join(RPY_IDIOMAS), json!({ "origen": origen, "destino": destino }).to_string())?;
            let _ = fs::remove_file(script.with_extension("rpyc"));
        }
    }
    Ok(())
}

/// Quita el corrector (al deshacer). Las correcciones ya deben estar importadas.
pub fn quitar(d: &Destino) {
    let (Some(dir), Some(script)) = (d.carpeta(), d.script()) else { return };
    match d {
        Destino::Rpg(data) => {
            let pj = data.parent().unwrap_or(data).join("js").join("plugins.js");
            if let Ok((antes, mut lista, despues)) = crate::plugins_js::leer_plugins(&pj) {
                let n = lista.len();
                lista.retain(|v| v["name"] != PLUGIN);
                if lista.len() != n {
                    let _ = crate::plugins_js::escribir_plugins(&pj, &antes, &lista, &despues);
                }
            }
            let _ = fs::remove_file(dir.join(MAPA));
        }
        Destino::Tyrano(raiz) => {
            let html = raiz.join("index.html");
            if let Ok(t) = fs::read_to_string(&html) {
                if t.contains(TYRANO_LINEA) {
                    let _ = escribir_juego(&html, sin_linea(&t));
                }
            }
            let _ = fs::remove_file(dir.join(MAPA));
        }
        Destino::RenPy(game) => {
            let _ = fs::remove_file(game.join(RPY_IDIOMAS));
            let _ = fs::remove_file(script.with_extension("rpyc"));
        }
    }
    let _ = fs::remove_file(script);
}

pub(super) fn sin_linea(html: &str) -> String {
    html.replace(&format!("{TYRANO_LINEA}\n"), "").replace(TYRANO_LINEA, "")
}

/// Carpetas donde puede haber algo del corrector, sin detectar el motor.
fn posibles(carpeta: &Path) -> Vec<Destino> {
    let mut v = Vec::new();
    if let Some(data) = super::rpgmaker::carpeta_data(carpeta) {
        v.push(Destino::Rpg(data));
    }
    // Eligieron la carpeta www/data o data.
    if carpeta.join("System.json").is_file() {
        v.push(Destino::Rpg(carpeta.to_path_buf()));
    }
    let es_game = carpeta.file_name().is_some_and(|n| n.eq_ignore_ascii_case("game"));
    v.push(Destino::RenPy(if es_game { carpeta.to_path_buf() } else { carpeta.join("game") }));
    let mut bases = vec![carpeta.to_path_buf(), carpeta.join("resources").join("app")];
    bases.extend(fs::read_dir(carpeta).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()));
    v.extend(bases.into_iter().map(Destino::Tyrano));
    v
}

/// El archivo de correcciones que dejó el juego, si hay.
pub fn archivo(carpeta: &Path) -> Option<PathBuf> {
    posibles(carpeta)
        .iter()
        .filter_map(|d| {
            let n = if matches!(d, Destino::RenPy(_)) { RPY_HECHAS } else { HECHAS };
            Some(d.carpeta()?.join(n))
        })
        .find(|p| p.is_file())
}

/// Lo que se pasó a la memoria, para poder borrar el archivo cuando ya esté puesto.
pub struct Importado {
    ruta: PathBuf,
    contenido: Vec<u8>,
    pub cuantas: usize,
}

impl Importado {
    /// Solo si el juego no escribió nada nuevo mientras tanto.
    pub fn borrar(&self) {
        if fs::read(&self.ruta).is_ok_and(|c| c == self.contenido) {
            let _ = fs::remove_file(&self.ruta);
        }
    }
}

/// Guarda las correcciones en la memoria con los idiomas del archivo. Si está dañado, lo deja.
pub fn importar(carpeta: &Path, m: &Memoria) -> Option<Importado> {
    let ruta = archivo(carpeta)?;
    let contenido = fs::read(&ruta).ok()?;
    let v: Value = serde_json::from_str(std::str::from_utf8(&contenido).ok()?.trim_start_matches('\u{feff}')).ok()?;
    let texto = |x: &Value| x.as_str().filter(|s| !s.is_empty()).map(String::from);
    let (origen, destino) = (texto(&v["origen"])?, texto(&v["destino"])?);
    let pares: Vec<(String, String)> = v["lista"]
        .as_array()?
        .iter()
        .filter_map(|c| Some((texto(&c["o"])?, texto(&c["t"])?)))
        .collect();
    // «Volver a como estaba» en una frase sin traducir: se olvida la corrección y sigue pendiente.
    let (olvidar, pares): (Vec<_>, Vec<_>) = pares.into_iter().partition(|(o, t)| o == t && v["lista"].as_array().is_some_and(|l| l.iter().any(|c| c["o"] == o.as_str() && c["a"] == t.as_str())));
    for (o, _) in &olvidar {
        m.olvidar_manual(&origen, &destino, o).ok()?;
    }
    let cuantas = m.guardar_muchos(&origen, &destino, &pares, "manual").ok()?;
    Some(Importado { ruta, contenido, cuantas })
}

/// Actualiza el script de un juego que ya lo tiene (tecla o versión nueva). Nunca lo instala.
pub fn poner_al_dia(carpeta: &Path) {
    poner_al_dia_con(carpeta, tecla());
}

fn poner_al_dia_con(carpeta: &Path, tecla: &str) {
    for d in posibles(carpeta) {
        let Some(f) = d.script() else { continue };
        let t = contenido(&d, tecla);
        if fs::read_to_string(&f).is_ok_and(|viejo| viejo != t) && escribir_juego(&f, t).is_ok() && matches!(d, Destino::RenPy(_)) {
            let _ = fs::remove_file(f.with_extension("rpyc"));
        }
    }
}

#[cfg(test)]
#[path = "corregir_pruebas.rs"]
mod pruebas;
