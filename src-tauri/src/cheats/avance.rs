//! Avance del jugador en un juego. Solo LEE y solo cuenta lo que está guardado de verdad:
//! logros de Steam, misiones o cofres. Sin esos datos no hay porcentaje: van nivel, lugar y tiempo.

use super::{misiones, perfiles, rpgmaker, unity};
use serde::Serialize;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Debug, PartialEq)]
pub struct Medida {
    /// "logros" | "misiones" | "cofres"
    pub que: &'static str,
    pub hechas: u64,
    pub total: u64,
}

#[derive(Serialize, Debug, Default)]
pub struct Avance {
    /// De la que mejor cuenta el avance a la que menos.
    pub medidas: Vec<Medida>,
    /// Quien va primero en el grupo, y su nivel.
    pub nivel: Option<(String, i64)>,
    pub lugar: Option<String>,
    /// Tiempo que cuenta la propia partida.
    pub segundos: Option<u64>,
    /// Fecha de la última partida guardada.
    pub partida: Option<u64>,
    /// Cambia cuando cambian los archivos leídos: sirve para no repetir el cálculo.
    pub sello: u64,
    /// true si `sello` es el que ya tenía la interfaz: lo demás va vacío.
    pub igual: bool,
}

/// Lee el avance. `visto` es el sello de la última vez: si nada cambió, no se vuelve a calcular.
#[tauri::command]
pub async fn juego_avance(carpeta: String, visto: Option<u64>) -> Result<Avance, String> {
    tauri::async_runtime::spawn_blocking(move || leer(Path::new(&carpeta), &crate::tiendas::steam_raices(), visto))
        .await
        .map_err(|e| format!("Fallo interno: {e}"))
}

enum Partida {
    Rpg(PathBuf, PathBuf, rpgmaker::Version),
    Pff(PathBuf),
    Renpy(PathBuf),
    /// Solo se sabe cuándo se guardó.
    Fecha,
}

fn leer(carpeta: &Path, steam: &[PathBuf], visto: Option<u64>) -> Avance {
    let partida = buscar(carpeta);
    let logros = crate::identificar::appid_steam(carpeta).and_then(|id| logros_steam(steam, &id));
    let mut a = Avance { partida: partida.as_ref().map(|p| p.1), ..Default::default() };
    a.sello = a.partida.unwrap_or(0).max(logros.as_ref().map_or(0, |l| l.1));
    if a.sello > 0 && visto == Some(a.sello) {
        a.igual = true;
        return a;
    }
    a.medidas.extend(logros.map(|l| l.0));
    match partida.map(|p| p.0) {
        Some(Partida::Rpg(save, archivo, v)) => rpg(&mut a, &save, &archivo, v),
        Some(Partida::Pff(archivo)) => pff(&mut a, &archivo),
        Some(Partida::Renpy(archivo)) => a.segundos = renpy_segundos(&archivo),
        _ => {}
    }
    a
}

/// El archivo más nuevo de `dir` cuyo nombre acepta `vale`.
fn mas_nuevo(dir: &Path, vale: impl Fn(&str) -> bool) -> Option<(PathBuf, u64)> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter(|e| vale(&e.file_name().to_string_lossy()))
        .filter_map(|e| Some((e.path(), super::fecha_de(&e.metadata().ok()?))))
        .max_by_key(|x| x.1)
}

fn buscar(carpeta: &Path) -> Option<(Partida, u64)> {
    if let Some((p, dir)) = perfiles::detectar(carpeta) {
        let (f, t) = mas_nuevo(&dir, |n| p.es_partida(n))?;
        return Some((if p == perfiles::Perfil::PriceForFreedom { Partida::Pff(f) } else { Partida::Fecha }, t));
    }
    if let Some(j) = unity::detectar(carpeta) {
        return unity::ultima_partida(&j).map(|t| (Partida::Fecha, t));
    }
    if let Some((save, v)) = rpgmaker::carpeta_save(carpeta) {
        let ext = if v == rpgmaker::Version::Mz { ".rmmzsave" } else { ".rpgsave" };
        let numero = |n: &str| n.strip_prefix("file").and_then(|n| n.strip_suffix(ext)).is_some_and(|n| n.parse::<u32>().is_ok());
        let (f, t) = mas_nuevo(&save, numero)?;
        return Some((Partida::Rpg(save, f, v), t));
    }
    let (f, t) = mas_nuevo(&carpeta.join("game").join("saves"), |n| n.ends_with(".save"))?;
    Some((Partida::Renpy(f), t))
}

fn rpg(a: &mut Avance, save: &Path, archivo: &Path, v: rpgmaker::Version) {
    let Some(g) = fs::read(archivo).ok().and_then(|b| rpgmaker::decodificar(&b, v).ok()) else { return };
    let lista = |x: &Value| x.as_array().or_else(|| x["@a"].as_array()).cloned().unwrap_or_default();
    if let Some(primero) = lista(&g["party"]["_actors"]).first().and_then(Value::as_u64) {
        let actores = lista(&g["actors"]["_data"]);
        if let Some(x) = actores.get(primero as usize) {
            a.nivel = x["_level"].as_i64().map(|n| (x["_name"].as_str().unwrap_or("").to_string(), n));
        }
    }
    a.segundos = g["system"]["_framesOnSave"].as_u64().map(|f| f / 60).filter(|s| *s > 0);
    let Some(data) = save.parent().map(|p| p.join("data")) else { return };
    // Solo el nombre que el juego enseña; el del editor puede ser «MAP012» o contar de más.
    a.lugar = g["map"]["_mapId"]
        .as_u64()
        .and_then(|id| fs::read_to_string(data.join(format!("Map{id:03}.json"))).ok())
        .and_then(|t| serde_json::from_str::<Value>(t.trim_start_matches('\u{feff}')).ok())
        .and_then(|m| m["displayName"].as_str().map(|s| s.trim().to_string()))
        .filter(|s| !s.is_empty() && !s.contains('\\'));
    if let Ok(i) = crate::que_falta::nucleo::analizar(&data, &g, None, false) {
        if i.total > 0 {
            a.medidas.push(Medida { que: "cofres", hechas: i.tomados as u64, total: i.total as u64 });
        }
    }
}

fn pff(a: &mut Avance, archivo: &Path) {
    let Some(e) = fs::read(archivo).ok().and_then(|b| perfiles::estado_pff(&b).ok()) else { return };
    let i = misiones::informe(&e);
    let visibles = i.misiones.iter().filter(|m| !m.interna);
    let (hechas, total) = visibles.fold((0, 0), |(h, t), m| (h + (m.estado == "hecha") as u64, t + 1));
    if total > 0 {
        a.medidas.push(Medida { que: "misiones", hechas, total });
    }
}

/// Ren'Py guarda un «json» dentro de cada .save; las versiones nuevas anotan ahí el tiempo jugado.
fn renpy_segundos(archivo: &Path) -> Option<u64> {
    let mut z = zip::ZipArchive::new(fs::File::open(archivo).ok()?).ok()?;
    let v: Value = serde_json::from_reader(z.by_name("json").ok()?).ok()?;
    v["_game_runtime"].as_f64().filter(|s| *s >= 1.0).map(|s| s as u64)
}

/// Steam deja en el disco cuántos logros lleva cada cuenta: no hace falta internet ni clave.
/// `userdata/<cuenta>/config/librarycache/achievement_progress.json` → mapCache: [[appid, {unlocked, total}]].
fn logros_steam(raices: &[PathBuf], appid: &str) -> Option<(Medida, u64)> {
    let id: u64 = appid.parse().ok()?;
    let mut mejor: Option<(Medida, u64)> = None;
    for r in raices {
        for cuenta in fs::read_dir(r.join("userdata")).into_iter().flatten().flatten() {
            let f = cuenta.path().join("config").join("librarycache").join("achievement_progress.json");
            let (Ok(t), Ok(m)) = (fs::read_to_string(&f), fs::metadata(&f)) else { continue };
            let Ok(v) = serde_json::from_str::<Value>(&t) else { continue };
            let fila = v["mapCache"].as_array().into_iter().flatten().find(|x| x[0].as_u64() == Some(id));
            let Some(d) = fila.map(|x| &x[1]).or_else(|| v["mapCache"].get(appid)) else { continue };
            let (Some(hechas), Some(total)) = (d["unlocked"].as_u64(), d["total"].as_u64()) else { continue };
            let fecha = super::fecha_de(&m);
            // Con varias cuentas en el PC, la que se usó de última.
            if total > 0 && hechas <= total && mejor.as_ref().is_none_or(|x| fecha > x.1) {
                mejor = Some((Medida { que: "logros", hechas, total }, fecha));
            }
        }
    }
    mejor
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;
    use std::io::Write;

    fn nueva(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_avance_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn logros_de_steam() {
        let d = nueva("steam");
        let juego = d.join("juego");
        fs::create_dir_all(&juego).unwrap();
        fs::write(juego.join("steam_appid.txt"), "12345").unwrap();
        let c = d.join("userdata/77/config/librarycache");
        fs::create_dir_all(&c).unwrap();
        let v = json!({"nVersion":2,"mapCache":[[9,{"unlocked":1,"total":2}],[12345,{"unlocked":12,"total":40,"percentage":30}]]});
        fs::write(c.join("achievement_progress.json"), v.to_string()).unwrap();
        let a = leer(&juego, &[d.clone()], None);
        assert_eq!(a.medidas, vec![Medida { que: "logros", hechas: 12, total: 40 }]);
        let b = leer(&juego, &[d.clone()], Some(a.sello));
        assert!(b.igual && b.medidas.is_empty());
        // Números imposibles: mejor nada que un porcentaje inventado.
        fs::write(c.join("achievement_progress.json"), r#"{"mapCache":[[12345,{"unlocked":5,"total":0}]]}"#).unwrap();
        assert!(leer(&juego, &[d], None).medidas.is_empty());
    }

    #[test]
    fn partida_de_rpg_maker() {
        let d = nueva("mz");
        for x in ["js", "data", "save"] {
            fs::create_dir_all(d.join(x)).unwrap();
        }
        fs::write(d.join("js/rmmz_core.js"), "").unwrap();
        fs::write(d.join("data/MapInfos.json"), r#"[null,{"id":1,"name":"MAP001"}]"#).unwrap();
        fs::write(d.join("data/Map001.json"), r#"{"displayName":"Puerto","width":5,"height":5,"events":[]}"#).unwrap();
        let g = json!({"party":{"_actors":[2]},"actors":{"_data":[null,null,{"_name":"Luna","_level":14}]},"system":{"_framesOnSave":216000},"map":{"_mapId":1}});
        fs::write(d.join("save/file1.rmmzsave"), rpgmaker::codificar(&g, rpgmaker::Version::Mz).unwrap()).unwrap();
        let a = leer(&d, &[], None);
        assert_eq!(a.nivel, Some(("Luna".into(), 14)));
        assert_eq!((a.lugar.as_deref(), a.segundos), (Some("Puerto"), Some(3600)));
        assert!(a.medidas.is_empty() && a.partida.is_some()); // sin cofres no hay porcentaje
    }

    #[test]
    fn partida_de_renpy_y_sin_datos() {
        let d = nueva("renpy");
        assert_eq!(leer(&d, &[], None).sello, 0);
        fs::create_dir_all(d.join("game/saves")).unwrap();
        let mut z = zip::ZipWriter::new(fs::File::create(d.join("game/saves/1-1-LT1.save")).unwrap());
        z.start_file("json", zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(br#"{"_save_name":"","_game_runtime":7265.5}"#).unwrap();
        z.finish().unwrap();
        let a = leer(&d, &[], None);
        assert_eq!((a.segundos, a.medidas.len(), a.partida.is_some()), (Some(7265), 0, true));
    }
}
