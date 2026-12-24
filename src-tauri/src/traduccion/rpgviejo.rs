//! RPG Maker XP, VX, VX Ace, 2000 y 2003 con rvpacker-txt-rs-lib (WTFPL).
//! La librería saca los textos a archivos .txt («Original<#>Traducción») y luego
//! reconstruye los archivos del juego con lo que pongamos después del <#>.
//! Siempre se lee del ORIGINAL (la copia en REX_original), así aplicar dos veces no mezcla idiomas.
//! De los guiones (Scripts) solo cambian los textos de menús conocidos (ver guiones.rs).

use super::guiones;
use super::rpgmaker::{self, Linea};
use encoding_rs::Encoding;
use rvpacker_txt_rs_lib::{EngineType, FileFlags, Mode, Processor};
use std::fs;
use std::path::{Path, PathBuf};

/// Carpeta (dentro del juego) con los archivos originales.
pub const CARPETA_RESPALDO: &str = "REX_original";
const LISTA: &str = "rex_respaldo.json";
const SEP: &str = "<#>";
const SALTO: &str = "\\#";
const COMENTARIO: &str = "<!>";
const NOMBRE_VISIBLE: &str = "<!>IN-GAME DISPLAYED NAME: ";

#[derive(Clone, Debug)]
pub struct Juego {
    pub motor: EngineType,
    /// Raíz del juego (donde está Game.exe o RPG_RT.exe).
    pub raiz: PathBuf,
    /// Carpeta con los datos: Data/ en XP/VX/VX Ace, la raíz en 2000/2003.
    pub data: PathBuf,
}

/// Nombre del motor para mostrarlo en pantalla.
pub fn nombre(m: EngineType) -> &'static str {
    match m {
        EngineType::XP => "RPG Maker XP",
        EngineType::VX => "RPG Maker VX",
        EngineType::VXAce => "RPG Maker VX Ace",
        EngineType::RM2K => "RPG Maker 2000/2003",
        _ => "RPG Maker",
    }
}

fn existe_sin_mayus(dir: &Path, nombre: &str) -> Option<PathBuf> {
    fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.file_name()
            .map(|n| n.to_string_lossy().eq_ignore_ascii_case(nombre))
            .unwrap_or(false)
    })
}

/// Busca un juego XP/VX/VX Ace (Data/System.*) o 2000/2003 (RPG_RT.ldb).
pub fn detectar(carpeta: &Path) -> Option<Juego> {
    if existe_sin_mayus(carpeta, "RPG_RT.ldb").is_some() {
        return Some(Juego {
            motor: EngineType::RM2K,
            raiz: carpeta.to_path_buf(),
            data: carpeta.to_path_buf(),
        });
    }
    let data = existe_sin_mayus(carpeta, "Data").filter(|p| p.is_dir())?;
    for (archivo, motor) in [
        ("System.rvdata2", EngineType::VXAce),
        ("System.rvdata", EngineType::VX),
        ("System.rxdata", EngineType::XP),
    ] {
        if existe_sin_mayus(&data, archivo).is_some() {
            return Some(Juego { motor, raiz: carpeta.to_path_buf(), data });
        }
    }
    None
}

/// Juegos XP/VX/VX Ace empaquetados: los datos están dentro de un .rgssad/.rgss2a/.rgss3a.
pub fn empaquetado(carpeta: &Path) -> Option<String> {
    ["Game.rgssad", "Game.rgss2a", "Game.rgss3a"]
        .iter()
        .find(|n| existe_sin_mayus(carpeta, n).is_some())
        .map(|n| n.to_string())
}

/// Códigos de página para 2000/2003 (no guardan en qué idioma están escritos).
fn codigo_pagina(idioma: &str) -> Option<&'static Encoding> {
    Some(match idioma.split('-').next().unwrap_or(idioma) {
        "ja" => encoding_rs::SHIFT_JIS,
        "zh" if idioma == "zh-Hant" => encoding_rs::BIG5,
        "zh" => encoding_rs::GBK,
        "ko" => encoding_rs::EUC_KR,
        "ru" | "uk" => encoding_rs::WINDOWS_1251,
        "pl" | "cs" | "hu" => encoding_rs::WINDOWS_1250,
        "tr" => encoding_rs::WINDOWS_1254,
        "es" | "en" | "pt" | "fr" | "de" | "it" | "nl" | "id" | "ca" | "gl" => {
            encoding_rs::WINDOWS_1252
        }
        _ => return None,
    })
}

impl Juego {
    fn respaldo(&self) -> PathBuf {
        self.raiz.join(CARPETA_RESPALDO)
    }

    pub fn tiene_respaldo(&self) -> bool {
        self.respaldo().join(LISTA).is_file()
    }

    /// Archivos de datos que la librería puede reescribir.
    fn archivos_datos(&self) -> Result<Vec<PathBuf>, String> {
        let exts: &[&str] = match self.motor {
            EngineType::RM2K => &["ldb", "lmt", "lmu"],
            EngineType::VXAce => &["rvdata2"],
            EngineType::VX => &["rvdata"],
            _ => &["rxdata"],
        };
        Ok(fs::read_dir(&self.data)
            .map_err(|e| e.to_string())?
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .map(|x| exts.iter().any(|e| x.to_string_lossy().eq_ignore_ascii_case(e)))
                        .unwrap_or(false)
            })
            .collect())
    }

    /// Copia los datos originales a REX_original (solo la primera vez), comprobando tamaños.
    pub fn crear_respaldo(&self) -> Result<(), String> {
        if self.tiene_respaldo() {
            return self.revisar_respaldo();
        }
        let dest = self.respaldo();
        let tmp = dest.with_extension("tmp");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
        let mut lista = serde_json::Map::new();
        for p in self.archivos_datos()? {
            let n = p.file_name().unwrap().to_string_lossy().into_owned();
            let tam = p.metadata().map(|m| m.len()).unwrap_or(0);
            fs::copy(&p, tmp.join(&n)).map_err(|e| format!("{n}: {e}"))?;
            if fs::metadata(tmp.join(&n)).map(|m| m.len()).ok() != Some(tam) {
                let _ = fs::remove_dir_all(&tmp);
                return Err(format!("La copia de seguridad de «{n}» salió incompleta. ¿Disco lleno o juego abierto? No se cambió nada."));
            }
            lista.insert(n, tam.into());
        }
        fs::write(tmp.join(LISTA), serde_json::Value::Object(lista).to_string())
            .map_err(|e| e.to_string())?;
        let _ = fs::remove_dir_all(&dest);
        fs::rename(&tmp, &dest).map_err(|e| format!("No pude terminar la copia de seguridad: {e}"))
    }

    fn revisar_respaldo(&self) -> Result<(), String> {
        let r = self.respaldo();
        let texto = fs::read_to_string(r.join(LISTA)).map_err(|e| e.to_string())?;
        let lista: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(&texto).map_err(|e| e.to_string())?;
        for (n, tam) in &lista {
            if fs::metadata(r.join(n)).map(|m| m.len()).ok() != tam.as_u64() {
                return Err(format!("La copia original está dañada («{n}» no coincide). No la uso para no estropear el juego."));
            }
        }
        Ok(())
    }

    /// De dónde se leen los textos: la copia original si existe, si no el juego.
    fn fuente(&self) -> PathBuf {
        if self.tiene_respaldo() {
            self.respaldo()
        } else {
            self.data.clone()
        }
    }

    fn trabajo(&self) -> PathBuf {
        let mut h: u64 = 1469598103934665603;
        for b in self.raiz.to_string_lossy().bytes() {
            h = (h ^ b as u64).wrapping_mul(1099511628211);
        }
        std::env::temp_dir().join(format!("rex_rpgviejo_{h:x}"))
    }

    fn procesador(&self, mode: Mode) -> Processor {
        let mut flags = FileFlags::Map | FileFlags::other();
        flags |= if self.motor == EngineType::RM2K {
            FileFlags::Database
        } else {
            FileFlags::System
        };
        Processor { mode, file_flags: flags, ..Default::default() }
    }

    /// Saca los .txt a una carpeta temporal. Prueba varias codificaciones si la primera no sirve.
    fn sacar(&self, origen: &str) -> Result<(PathBuf, Option<&'static Encoding>), String> {
        let dir = self.trabajo();
        let _ = fs::remove_dir_all(&dir);
        let mut candidatas: Vec<Option<&'static Encoding>> = Vec::new();
        if self.motor == EngineType::RM2K {
            candidatas.push(codigo_pagina(origen));
            candidatas.extend([Some(encoding_rs::SHIFT_JIS), Some(encoding_rs::WINDOWS_1252)]);
        } else {
            candidatas.extend([None, Some(encoding_rs::SHIFT_JIS)]);
        }
        let mut ultimo = String::new();
        for cod in candidatas {
            let mut p = self.procesador(Mode::Read { append: false, force: true });
            p.read_encoding = cod;
            // Si la codificación no es la buena, la librería falla: se prueba la siguiente.
            match p.process(self.motor, self.fuente(), &dir, None) {
                Ok(()) => return Ok((dir, cod)),
                Err(e) => ultimo = e.to_string(),
            }
            let _ = fs::remove_dir_all(&dir);
        }
        Err(format!("No pude leer los textos del juego: {ultimo}"))
    }

    /// El Scripts de XP/VX/Ace dentro de `carpeta`.
    fn guion(&self, carpeta: &Path) -> Option<PathBuf> {
        let n = match self.motor {
            EngineType::VXAce => "Scripts.rvdata2",
            EngineType::VX => "Scripts.rvdata",
            EngineType::XP => "Scripts.rxdata",
            _ => return None,
        };
        existe_sin_mayus(carpeta, n)
    }

    /// Todos los textos traducibles (con repetidos), en el orden de los archivos.
    #[allow(dead_code)] // lo usa el celular
    pub fn textos(&self, origen: &str) -> Result<Vec<String>, String> {
        Ok(self.lineas(origen)?.into_iter().map(|l| l.texto).collect())
    }

    /// Los textos con su contexto (quién habla, qué es), para el glosario y la pantalla.
    pub fn lineas(&self, origen: &str) -> Result<Vec<Linea>, String> {
        let (dir, _) = self.sacar(origen)?;
        let mut v = Vec::new();
        for txt in txts(&dir)? {
            let c = fs::read_to_string(&txt).map_err(|e| e.to_string())?;
            let nombre = txt.file_stem().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            lineas_de(&nombre, &c, &mut v);
        }
        let _ = fs::remove_dir_all(&dir);
        if let Some(p) = self.guion(&self.fuente()) {
            match fs::read(&p).ok().and_then(|b| guiones::textos(&b)) {
                Some(t) => v.extend(t.into_iter().map(|t| {
                    let mut l = linea("Scripts", String::new(), t);
                    l.seccion = "Guiones";
                    l
                })),
                None => super::consola("⚠ No entiendo el archivo de guiones: los menús escritos ahí se quedan como están."),
            }
        }
        Ok(v)
    }

    /// Escribe las traducciones en el juego. Devuelve cuántos textos se pusieron.
    pub fn aplicar(
        &self,
        origen: &str,
        destino: &str,
        buscar: &dyn Fn(&str) -> Option<String>,
    ) -> Result<(usize, Option<String>), String> {
        self.crear_respaldo()?;
        let (dir, leida) = self.sacar(origen)?;
        let mut puestos = 0;
        for txt in txts(&dir)? {
            let c = fs::read_to_string(&txt).map_err(|e| e.to_string())?;
            let nombre = txt.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            let eventos = matches!(nombre.as_str(), "maps.txt" | "commonevents.txt" | "troops.txt");
            let mut nuevo = String::with_capacity(c.len() * 2);
            for l in c.lines() {
                let linea = fuente_de(l)
                    .and_then(|src| {
                        let t = buscar(&src.replace(SALTO, "\n"))?;
                        let t = if eventos && !l.starts_with(NOMBRE_VISIBLE) { self.ajustar(src, &t) } else { t };
                        // El separador no puede aparecer dentro del texto traducido.
                        let t = t.replace(SEP, "<# >").replace("\r", "").replace('\n', SALTO);
                        puestos += 1;
                        let pre = if l.starts_with(NOMBRE_VISIBLE) { NOMBRE_VISIBLE } else { "" };
                        Some(format!("{pre}{src}{SEP}{t}"))
                    })
                    .unwrap_or_else(|| l.to_string());
                nuevo.push_str(&linea);
                nuevo.push('\n');
            }
            super::escribir_seguro(&txt, nuevo).map_err(|e| e.to_string())?;
        }
        let salida = dir.join("_salida");
        let _ = fs::remove_dir_all(&salida);
        let mut aviso = None;
        let mut p = self.procesador(Mode::Write);
        // 2000/2003 muestra el texto con el idioma de Windows: se escribe en esa página de códigos.
        p.read_encoding = leida;
        if self.motor == EngineType::RM2K {
            p.write_encoding = codigo_pagina(destino);
        }
        let primera = p.process(self.motor, self.fuente(), &dir, Some(&salida));
        if let Err(e) = primera {
            if p.write_encoding.is_none() {
                return Err(format!("No pude escribir el juego: {e}"));
            }
            // Letras que no caben en esa página: se escribe en UTF-8 y se avisa.
            let _ = fs::remove_dir_all(&salida);
            p.write_encoding = None;
            p.process(self.motor, self.fuente(), &dir, Some(&salida))
                .map_err(|e| format!("No pude escribir el juego: {e}"))?;
            aviso = Some("Algunas letras no caben en la codificación clásica: lo guardé en UTF-8. Si ves símbolos raros, activa «UTF-8 Beta» en la región de Windows.".into());
        }
        // Copiar lo reconstruido encima del juego.
        let hecho = if self.motor == EngineType::RM2K {
            salida.clone()
        } else {
            existe_sin_mayus(&salida, "Data").unwrap_or(salida.join("Data"))
        };
        for e in fs::read_dir(&hecho).map_err(|e| e.to_string())?.flatten() {
            let p = e.path();
            let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
            if p.is_file() && matches!(ext.as_str(), "ldb" | "lmt" | "lmu" | "rvdata2" | "rvdata" | "rxdata") {
                let nombre = e.file_name();
                let dest = existe_sin_mayus(&self.data, &nombre.to_string_lossy())
                    .unwrap_or(self.data.join(&nombre));
                fs::copy(&p, &dest).map_err(|e| format!("{}: {e}", dest.display()))?;
            }
        }
        let _ = fs::remove_dir_all(&dir);
        // Los menús de los guiones: siempre desde el original. Si algo no encaja, no se toca.
        if let (Some(de), Some(a)) = (self.guion(&self.fuente()), self.guion(&self.data)) {
            let original = fs::read(&de).map_err(|e| e.to_string())?;
            match guiones::traducir(&original, buscar) {
                Ok((nuevo, n)) => {
                    if fs::read(&a).ok().as_ref() != Some(&nuevo) {
                        super::escribir_seguro(&a, nuevo).map_err(|e| e.to_string())?;
                    }
                    puestos += n;
                }
                Err(e) => super::consola(format!("⚠ Los menús escritos en los guiones se quedan como están: {e}.")),
            }
        }
        Ok((puestos, aviso))
    }

    /// Diálogo traducido repartido al ancho del cuadro de mensajes. Los renglones originales dicen
    /// cuánto cabía (si eran largos, el cuadro no tenía cara). 2000/2003 no admite más de 4 renglones:
    /// se ensancha un poco y, si aún sobra, lo último va en el cuarto renglón.
    fn ajustar(&self, src: &str, t: &str) -> String {
        // Letras por renglón: con cara y sin cara.
        let (min, max) = match self.motor {
            EngineType::XP => (42, 44),
            EngineType::VX => (40, 50),
            EngineType::VXAce => (34, 42),
            _ => (36, 48),
        };
        let orig = src.split(SALTO).map(super::rpgmaker::ancho_visible).max().unwrap_or(0);
        let mut ancho = orig.clamp(min, max);
        loop {
            let mut l = super::rpgmaker::reajustar(t, ancho);
            if self.motor != EngineType::RM2K || l.len() <= 4 {
                return l.join("\n");
            }
            if ancho >= max + 6 {
                let resto = l.split_off(3).join(" ");
                l.push(resto);
                return l.join("\n");
            }
            ancho += 2;
        }
    }

    /// Vuelve a poner los archivos originales.
    pub fn deshacer(&self) -> Result<(), String> {
        if !self.tiene_respaldo() {
            return Err("No hay copia original: este juego nunca se tradujo con REX.".into());
        }
        self.revisar_respaldo()?;
        for e in fs::read_dir(self.respaldo()).map_err(|e| e.to_string())?.flatten() {
            if e.path().is_file() && e.file_name() != LISTA {
                fs::copy(e.path(), self.data.join(e.file_name())).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}

fn linea(archivo: &str, puntero: String, texto: String) -> Linea {
    Linea { archivo: archivo.into(), puntero, texto, resto: Vec::new(), ancho: 0, hablante: None, cara: None, trozo: None, seccion: "" }
}

/// Las líneas de un .txt de rvpacker, puestas como las de MV/MZ para que sirvan las mismas pistas.
fn lineas_de(txt: &str, contenido: &str, v: &mut Vec<Linea>) {
    let (archivo, seccion) = match txt {
        "actors" => ("Actors.json", "Objetos y habilidades"),
        "classes" => ("Classes.json", "Objetos y habilidades"),
        "items" => ("Items.json", "Objetos y habilidades"),
        "weapons" => ("Weapons.json", "Objetos y habilidades"),
        "armors" => ("Armors.json", "Objetos y habilidades"),
        "skills" => ("Skills.json", "Objetos y habilidades"),
        "states" => ("States.json", "Objetos y habilidades"),
        "enemies" => ("Enemies.json", "Objetos y habilidades"),
        "system" => ("System.json", "Menús"),
        "maps" => ("Map.json", "Diálogos"),
        "commonevents" => ("CommonEvents.json", "Diálogos"),
        "troops" => ("Troops.json", "Diálogos"),
        _ => ("", "Otros"),
    };
    let (mut id, mut nombre, mut n) = ("", "", 0usize);
    for l in contenido.lines() {
        if let Some((etiqueta, valor)) = l.strip_prefix(COMENTARIO).and_then(|x| x.split_once(SEP)) {
            match etiqueta {
                "ID" => (id, nombre) = (valor, ""),
                "NAME" => nombre = valor,
                _ => {}
            }
        }
        let Some(src) = fuente_de(l) else { continue };
        let t = src.replace(SALTO, "\n");
        if !rpgmaker::traducible(&t) {
            continue;
        }
        n += 1;
        let mut x = if l.starts_with(NOMBRE_VISIBLE) {
            linea(archivo, "/displayName".into(), t)
        } else if seccion == "Diálogos" {
            let mut x = linea(archivo, format!("/{id}/list/{n}/parameters/0"), t);
            // «【Nombre】», «Nombre:» o «\n<Nombre>» en el primer renglón: es quien habla.
            let primero = x.texto.lines().next().unwrap_or("");
            x.hablante = rpgmaker::caja_nombre(primero)
                .map(|c| c.0)
                .or_else(|| rpgmaker::nombre_solo(primero).filter(|_| x.texto.contains('\n')))
                .map(String::from);
            x
        } else {
            let campo = if t == nombre { "name" } else { "description" };
            linea(archivo, format!("/{id}/{campo}"), t)
        };
        x.seccion = seccion;
        v.push(x);
    }
}

fn txts(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut v: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().map(|x| x == "txt").unwrap_or(false))
        .collect();
    v.sort();
    Ok(v)
}

/// El texto original de una línea del .txt, si es traducible.
fn fuente_de(l: &str) -> Option<&str> {
    let resto = if let Some(r) = l.strip_prefix(NOMBRE_VISIBLE) {
        r
    } else if l.starts_with(COMENTARIO) {
        return None;
    } else {
        l
    };
    let (src, _) = resto.split_once(SEP)?;
    (!src.trim().is_empty()).then_some(src)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn copiar(de: &Path, a: &Path) {
        fs::create_dir_all(a).unwrap();
        for e in fs::read_dir(de).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                copiar(&p, &a.join(e.file_name()));
            } else {
                fs::copy(&p, a.join(e.file_name())).unwrap();
            }
        }
    }

    fn probar(fixture: &str, motor: EngineType, origen: &str) {
        let Ok(base) = std::env::var("RVP_FIXTURES") else {
            eprintln!("sin RVP_FIXTURES: me salto {fixture}");
            return;
        };
        let raiz = std::env::temp_dir().join(format!("rex_prueba_{fixture}"));
        let _ = fs::remove_dir_all(&raiz);
        copiar(&Path::new(&base).join(fixture), &raiz);
        let j = detectar(&raiz).expect("detecta el juego");
        assert_eq!(j.motor, motor);
        let textos = j.textos(origen).unwrap();
        assert!(!textos.is_empty(), "{fixture}: sin textos");
        let antes: Vec<Vec<u8>> = j.archivos_datos().unwrap().iter().map(|p| fs::read(p).unwrap()).collect();
        let (n, _) = j.aplicar(origen, "es", &|t| Some(format!("[ES] {t}"))).unwrap();
        assert!(n > 0);
        assert!(j.tiene_respaldo());
        // Tras aplicar, el juego se lee (desde el original) igual que antes, y los archivos cambiaron.
        let despues: Vec<Vec<u8>> = j.archivos_datos().unwrap().iter().map(|p| fs::read(p).unwrap()).collect();
        assert_ne!(antes, despues, "{fixture}: no cambió nada");
        assert_eq!(j.textos(origen).unwrap(), textos);
        // Una copia del juego ya traducido, sin el original, se lee en español.
        let copia = std::env::temp_dir().join(format!("rex_prueba_{fixture}_copia"));
        let _ = fs::remove_dir_all(&copia);
        copiar(&raiz, &copia);
        fs::remove_dir_all(copia.join(CARPETA_RESPALDO)).unwrap();
        let ya = detectar(&copia).unwrap().textos(origen).unwrap();
        let en_es = ya.iter().filter(|t| t.starts_with("[ES] ")).count();
        assert!(en_es * 10 >= ya.len() * 9, "{fixture}: solo {en_es} de {} traducidos", ya.len());
        // Aplicar dos veces no mezcla idiomas.
        j.aplicar(origen, "es", &|t| Some(format!("[ES] {t}"))).unwrap();
        j.deshacer().unwrap();
        let vuelta: Vec<Vec<u8>> = j.archivos_datos().unwrap().iter().map(|p| fs::read(p).unwrap()).collect();
        assert_eq!(antes, vuelta, "{fixture}: deshacer no dejó el original");
        eprintln!("{fixture}: {} textos, {} puestos", textos.len(), n);
    }

    #[test]
    fn xp() {
        probar("RMXP", EngineType::XP, "en");
    }
    #[test]
    fn vx() {
        probar("RMVX", EngineType::VX, "en");
    }
    #[test]
    fn vxace() {
        probar("RMVXACE", EngineType::VXAce, "en");
    }
    #[test]
    fn rm2k() {
        probar("RM2K", EngineType::RM2K, "en");
    }

    #[test]
    fn glosario_y_quien_habla() {
        let mut v = Vec::new();
        lineas_de("actors", "<!>ID<#>1\n<!>NAME<#>Harold\nHarold<#>\nA brave knight.<#>\n", &mut v);
        lineas_de("maps", "<!>ID<#>1\n【Alice】\\#Good morning to you.<#>\nFine, thank you.<#>\n", &mut v);
        let p = super::super::pistas::DelJuego::de_lineas(&v, Path::new("/no/existe"));
        assert_eq!(p.terminos, ["Harold", "Alice"]);
        assert_eq!(p.contexto["A brave knight."], "character description");
        assert_eq!(p.contexto["【Alice】\nGood morning to you."], "dialogue; speaker: Alice");
        assert!(p.contexto["Fine, thank you."].contains("previous line"));
    }

    #[test]
    fn guiones_se_aplican_y_se_deshacen() {
        let raiz = std::env::temp_dir().join(format!("rex_guion_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        let data = raiz.join("Data");
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("System.rvdata2"), b"x").unwrap();
        let original = guiones::pruebas::armar(&[("Vocab", "module Vocab\n  Attack = \"Attack\"\nend\n")], true);
        fs::write(data.join("Scripts.rvdata2"), &original).unwrap();
        let j = detectar(&raiz).unwrap();
        j.crear_respaldo().unwrap();
        // Lo que hace aplicar: desde la copia al juego.
        let de = j.guion(&j.fuente()).unwrap();
        let (nuevo, n) = guiones::traducir(&fs::read(de).unwrap(), &|_| Some("Atacar".into())).unwrap();
        assert_eq!(n, 1);
        fs::write(j.guion(&j.data).unwrap(), &nuevo).unwrap();
        assert_eq!(guiones::textos(&nuevo).unwrap(), ["Atacar"]);
        j.deshacer().unwrap();
        assert_eq!(fs::read(data.join("Scripts.rvdata2")).unwrap(), original);
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn lineas_txt() {
        assert_eq!(fuente_de("Hola<#>"), Some("Hola"));
        assert_eq!(fuente_de("<!>ID<#>2"), None);
        assert_eq!(fuente_de("<!>IN-GAME DISPLAYED NAME: City<#>"), Some("City"));
        assert_eq!(fuente_de("sin separador"), None);
    }
}
