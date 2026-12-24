//! Mirar y cambiar la carpeta de un juego del teléfono (v0.39):
//! - analizar: motor, tamaño por tipo, qué le falta y qué se puede hacer con él;
//! - explorar: ver carpetas, leer y editar textos, cambiar imágenes (siempre con copia del original);
//! - ajustes del juego (RPG Maker MV/MZ): experiencia y oro x2/x5, tiendas gratis, etc.
//! Firmado: CAZU

use crate::intercambio as inter;
use crate::juegos::{self, Abierto, JuegoLocal};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::fs;
use std::path::{Path, PathBuf};
use tauri::AppHandle;

const ORIGINALES: &str = ".rex_original";
const AJUSTES: &str = ".rex_ajustes.json";
const TEXTO_MAX: u64 = 1 << 20;

fn juego(app: &AppHandle, id: &str) -> Result<(JuegoLocal, PathBuf), String> {
    let j = juegos::buscar_juego(app, id)?;
    let r = PathBuf::from(&j.carpeta);
    Ok((j, r))
}

fn ruta(raiz: &Path, r: &str) -> Result<PathBuf, String> {
    if (!r.is_empty() && !inter::ruta_ok(r)) || r.split('/').any(|p| p.starts_with(".rex")) {
        return Err("Ruta no válida".into());
    }
    Ok(raiz.join(r))
}

fn ext(r: &str) -> String {
    r.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default()
}

fn clase(r: &str) -> &'static str {
    match ext(r).as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" => "imagen",
        "rpgmvp" | "png_" | "rpgmvo" | "ogg_" | "rpgmvm" | "m4a_" => "cifrado",
        "ogg" | "mp3" | "wav" | "m4a" | "opus" | "mid" | "flac" | "wma" => "audio",
        "webm" | "mp4" | "ogv" | "mkv" | "avi" | "mpg" => "video",
        "json" | "txt" | "ini" | "js" | "rpy" | "ks" | "csv" | "tjs" | "html" | "css" | "md" | "xml" | "yaml" | "yml" => "texto",
        _ => "otro",
    }
}

/* ---------- analizar ---------- */

#[tauri::command(async)]
pub fn carpeta_analizar(app: AppHandle, id: String) -> Result<Value, String> {
    let (j, raiz) = juego(&app, &id)?;
    Ok(analizar(&j, &raiz))
}

fn analizar(j: &JuegoLocal, raiz: &Path) -> Value {
    let web = Path::new(&j.web);
    let l = inter::listar_todo(raiz);
    let mut tipos: std::collections::BTreeMap<&str, (u64, u64)> = Default::default();
    for a in &l {
        let t = tipos.entry(clase(&a.r)).or_default();
        t.0 += 1;
        t.1 += a.b;
    }
    let mut notas: Vec<Value> = vec![];
    let mut nota = |ok: bool, t: String| notas.push(json!({ "ok": ok, "t": t }));
    let n = inter::partidas(web, &j.motor).len();
    nota(true, if n == 0 { "Todavía no hay partidas guardadas".into() } else { format!("{n} {} en la carpeta", if n == 1 { "partida guardada" } else { "partidas guardadas" }) });
    if let Some((c, _)) = tipos.get("cifrado") {
        nota(true, format!("{c} imágenes o sonidos cifrados por el juego: se ven bien al jugar, pero no se pueden cambiar uno por uno"));
    }
    if crate::rgss::es_rgss(&j.motor) {
        if let Some(r) = crate::rgss::rtp_del_juego(web) {
            nota(false, format!("Usa el RTP «{r}». Si al jugar falta un gráfico o un sonido, agrégalo con «🧩 Agregar RTP»"));
        }
        if l.iter().any(|a| ext(&a.r).starts_with("rgss")) {
            nota(true, "Los datos vienen empaquetados (.rgssad/.rgss3a): se juega normal, pero no se ven aquí".into());
        }
    }
    let vacios = l.iter().filter(|a| a.b == 0 && clase(&a.r) != "otro").count();
    if vacios > 0 {
        nota(false, format!("{vacios} archivos están vacíos: la descarga pudo quedar incompleta"));
    }
    if matches!(j.motor.as_str(), "rpgmaker-mv" | "rpgmaker-mz") {
        let datos = ["System.json", "Actors.json", "Items.json", "MapInfos.json"];
        let faltan: Vec<&str> = datos.into_iter().filter(|d| !web.join("data").join(d).is_file()).collect();
        if !faltan.is_empty() {
            nota(false, format!("Faltan datos del juego: {}", faltan.join(", ")));
        }
        let malos: Vec<String> = l
            .iter()
            .filter(|a| a.r.contains("data/") && ext(&a.r) == "json" && a.b < 20 << 20)
            .filter(|a| fs::read(raiz.join(&a.r)).ok().is_some_and(|b| serde_json::from_slice::<serde::de::IgnoredAny>(b.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&b)).is_err()))
            .map(|a| a.r.rsplit('/').next().unwrap_or("").to_string())
            .take(5)
            .collect();
        if !malos.is_empty() {
            nota(false, format!("Archivos de datos dañados: {}", malos.join(", ")));
        }
    }
    let hay = |c: &str| tipos.contains_key(c);
    json!({
        "archivos": l.len(),
        "bytes": l.iter().map(|a| a.b).sum::<u64>(),
        "tipos": tipos.iter().map(|(k, (n, b))| json!({ "t": k, "n": n, "b": b })).collect::<Vec<_>>(),
        "notas": notas,
        "ajustes": matches!(j.motor.as_str(), "rpgmaker-mv" | "rpgmaker-mz"),
        "textos": hay("texto"),
        "imagenes": hay("imagen"),
    })
}

/* ---------- explorar ---------- */

#[tauri::command(async)]
pub fn carpeta_listar(app: AppHandle, id: String, r: String) -> Result<Vec<Value>, String> {
    let (_, raiz) = juego(&app, &id)?;
    listar(&raiz, &r)
}

fn listar(raiz: &Path, r: &str) -> Result<Vec<Value>, String> {
    let mut v: Vec<(bool, String, Value)> = fs::read_dir(ruta(raiz, r)?)
        .map_err(|_| "No encontré esa carpeta".to_string())?
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().to_string();
            let t = e.file_type().ok()?;
            if n.starts_with(".rex") || n == "rex_copias" || t.is_symlink() {
                return None;
            }
            let rel = if r.is_empty() { n.clone() } else { format!("{r}/{n}") };
            let b = e.metadata().map(|m| m.len()).unwrap_or(0);
            let c = if t.is_dir() { "carpeta" } else { clase(&n) };
            Some((t.is_file(), n.to_lowercase(), json!({ "n": n, "r": rel, "t": c, "b": b, "cambiado": raiz.join(ORIGINALES).join(&rel).is_file() })))
        })
        .collect();
    v.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    Ok(v.into_iter().map(|x| x.2).collect())
}

#[tauri::command(async)]
pub fn archivo_leer(app: AppHandle, id: String, r: String) -> Result<Value, String> {
    let (_, raiz) = juego(&app, &id)?;
    let p = ruta(&raiz, &r)?;
    let largo = fs::metadata(&p).map_err(|_| "Ese archivo ya no está".to_string())?.len();
    match clase(&r) {
        "imagen" if largo < 12 << 20 => {
            let mime = match ext(&r).as_str() {
                "jpg" => "jpeg".to_string(),
                e => e.to_string(),
            };
            let b = fs::read(&p).map_err(|e| e.to_string())?;
            let medida = imagesize::size(&p).ok().map(|d| format!("{} × {}", d.width, d.height));
            Ok(json!({ "tipo": "imagen", "datos": format!("data:image/{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(b)), "medida": medida }))
        }
        "texto" => {
            if largo > TEXTO_MAX {
                return Err("Ese archivo es muy grande para editarlo en el teléfono (más de 1 MB).".into());
            }
            let b = fs::read(&p).map_err(|e| e.to_string())?;
            match String::from_utf8(b) {
                Ok(t) => Ok(json!({ "tipo": "texto", "texto": t, "editable": true })),
                Err(e) => {
                    // Se puede leer, pero guardarlo en otra codificación rompería el juego.
                    let b = e.into_bytes();
                    let (t, _, malo) = encoding_rs::SHIFT_JIS.decode(&b);
                    let t = if malo { encoding_rs::WINDOWS_1252.decode(&b).0 } else { t };
                    Ok(json!({ "tipo": "texto", "texto": t, "editable": false }))
                }
            }
        }
        _ => Err("Ese tipo de archivo no se puede abrir aquí.".into()),
    }
}

/// La primera vez que se toca un archivo, su original queda en .rex_original/.
fn guardar_original(raiz: &Path, r: &str) -> Result<(), String> {
    let o = raiz.join(ORIGINALES).join(r);
    if o.is_file() {
        return Ok(());
    }
    fs::create_dir_all(o.parent().unwrap_or(raiz)).map_err(|e| e.to_string())?;
    fs::copy(raiz.join(r), o).map(|_| ()).map_err(|e| format!("No pude hacer la copia del original: {e}"))
}

fn escribir(p: &Path, b: &[u8]) -> Result<(), String> {
    let tmp = p.with_extension("rextmp");
    fs::write(&tmp, b).and_then(|_| fs::rename(&tmp, p)).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("No pude guardar el cambio: {e}")
    })
}

/// XP/VX y Ren'Py juegan con un paquete hecho a partir de la carpeta: hay que rehacerlo.
fn rehacer(app: &AppHandle, j: &JuegoLocal, estado: &Abierto) {
    *estado.0.lock().unwrap() = None;
    if let Ok(p) = crate::rgss::cache_juego(app, &j.id) {
        let _ = fs::remove_file(p);
    }
    if j.motor == "renpy" {
        let _ = fs::remove_file(crate::renpy::game_zip(Path::new(&j.web)));
    }
}

#[tauri::command(async)]
pub fn archivo_guardar(app: AppHandle, estado: tauri::State<'_, Abierto>, id: String, r: String, texto: String) -> Result<String, String> {
    let (j, raiz) = juego(&app, &id)?;
    guardar_texto(&raiz, &r, &texto)?;
    rehacer(&app, &j, &estado);
    Ok("Guardado. El original quedó a salvo.".into())
}

fn guardar_texto(raiz: &Path, r: &str, texto: &str) -> Result<(), String> {
    let p = ruta(raiz, r)?;
    if clase(r) != "texto" || !p.is_file() {
        return Err("Solo se pueden cambiar archivos de texto que ya existen".into());
    }
    if ext(r) == "json" {
        if let Err(e) = serde_json::from_str::<serde::de::IgnoredAny>(texto.trim_start_matches('\u{feff}')) {
            return Err(format!("El JSON quedó mal escrito en la línea {} (falta o sobra una coma, comilla o llave). No guardé nada para no dañar el juego.", e.line()));
        }
    }
    guardar_original(raiz, r)?;
    escribir(&p, texto.as_bytes())
}

/// Cambia una imagen del juego por otra (la página la manda ya en el formato y tamaño del original).
#[tauri::command(async)]
pub fn archivo_imagen(app: AppHandle, estado: tauri::State<'_, Abierto>, id: String, r: String, datos: String) -> Result<String, String> {
    let (j, raiz) = juego(&app, &id)?;
    let p = ruta(&raiz, &r)?;
    let b = datos.split_once(";base64,").and_then(|(_, d)| base64::engine::general_purpose::STANDARD.decode(d).ok()).ok_or("Esa imagen no se pudo leer")?;
    let bien = match ext(&r).as_str() {
        "png" => b.starts_with(b"\x89PNG"),
        "jpg" | "jpeg" => b.starts_with(b"\xff\xd8"),
        "webp" => b.get(8..12) == Some(b"WEBP"),
        _ => false,
    };
    if !bien || !p.is_file() {
        return Err("Solo se pueden cambiar imágenes PNG, JPG o WEBP del juego".into());
    }
    guardar_original(&raiz, &r)?;
    escribir(&p, &b)?;
    rehacer(&app, &j, &estado);
    Ok("Imagen cambiada. El original quedó a salvo.".into())
}

#[tauri::command(async)]
pub fn archivo_original(app: AppHandle, estado: tauri::State<'_, Abierto>, id: String, r: String) -> Result<String, String> {
    let (j, raiz) = juego(&app, &id)?;
    let (p, o) = (ruta(&raiz, &r)?, raiz.join(ORIGINALES).join(&r));
    if !o.is_file() {
        return Err("Ese archivo está como vino".into());
    }
    fs::rename(&o, &p).map_err(|e| e.to_string())?;
    rehacer(&app, &j, &estado);
    Ok("Volvió al original".into())
}

/* ---------- ajustes del juego (RPG Maker MV/MZ) ---------- */

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Ajustes {
    exp: f64,
    oro: f64,
    tiendas_gratis: bool,
    /// Ventaja contra enemigos normales: baja su vida a la mitad.
    enemigos_debiles: bool,
}
impl Default for Ajustes {
    fn default() -> Self {
        Self { exp: 1.0, oro: 1.0, tiendas_gratis: false, enemigos_debiles: false }
    }
}

/// `.rex_ajustes.json`: lo elegido y los números de fábrica. Se guardan números sueltos y no el
/// archivo entero: así, si después se traduce el juego, quitar los ajustes no borra la traducción.
#[derive(Serialize, Deserialize, Default)]
struct Guardado {
    ajustes: Ajustes,
    /// archivo → id → campo → valor original
    fabrica: Map<String, Value>,
}

fn leer_ajustes(web: &Path) -> Guardado {
    fs::read(web.join(AJUSTES)).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

#[tauri::command(async)]
pub fn ajustes_leer(app: AppHandle, id: String) -> Result<Ajustes, String> {
    Ok(leer_ajustes(Path::new(&juego(&app, &id)?.0.web)).ajustes)
}

#[tauri::command(async)]
pub fn ajustes_poner(app: AppHandle, estado: tauri::State<'_, Abierto>, id: String, ajustes: Ajustes) -> Result<String, String> {
    let (j, _) = juego(&app, &id)?;
    if !matches!(j.motor.as_str(), "rpgmaker-mv" | "rpgmaker-mz") {
        return Err("Estos ajustes son para RPG Maker MV y MZ".into());
    }
    poner_ajustes(Path::new(&j.web), ajustes)?;
    *estado.0.lock().unwrap() = None;
    Ok("Listo. Se nota la próxima vez que abras el juego.".into())
}

/// Tras traer otra vez el juego del PC sus datos llegan de fábrica: se vuelve a poner lo elegido
/// (antes la pantalla decía «experiencia x5» y el juego ya no la tenía).
pub(crate) fn reponer_ajustes(web: &Path) {
    let a = leer_ajustes(web).ajustes;
    if a != Ajustes::default() {
        let _ = fs::remove_file(web.join(AJUSTES));
        let _ = poner_ajustes(web, a);
    }
}

fn poner_ajustes(web: &Path, a: Ajustes) -> Result<(), String> {
    let a = Ajustes { exp: a.exp.clamp(1.0, 100.0), oro: a.oro.clamp(1.0, 100.0), ..a };
    let mut g = leer_ajustes(web);
    let mut nuevos: Vec<(PathBuf, String)> = vec![];
    for archivo in ["Enemies.json", "Items.json", "Weapons.json", "Armors.json"] {
        let p = web.join("data").join(archivo);
        let Ok(t) = fs::read_to_string(&p) else { continue };
        let mut v: Value = serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|e| format!("{archivo} está dañado: {e}"))?;
        let fab = g.fabrica.entry(archivo).or_insert_with(|| json!({}));
        for x in v.as_array_mut().into_iter().flatten().filter(|x| x.is_object()) {
            let id = x["id"].to_string();
            let mut poner = |x: &mut Value, campo: &str, f: &dyn Fn(f64) -> f64| {
                let lugar = if campo == "params/0" { x.pointer_mut("/params/0") } else { x.get_mut(campo) };
                let Some(lugar) = lugar.filter(|l| l.is_number()) else { return };
                let orig = fab[&id].get(campo).cloned().unwrap_or_else(|| lugar.clone());
                let o = orig.as_f64().unwrap_or(0.0);
                let n = f(o);
                *lugar = if n == o { orig.clone() } else { json!(n.round() as i64) };
                if !fab[&id].is_object() {
                    fab[&id] = json!({});
                }
                fab[&id][campo] = orig;
            };
            if archivo == "Enemies.json" {
                poner(x, "exp", &|o| o * a.exp);
                poner(x, "gold", &|o| o * a.oro);
                poner(x, "params/0", &|o| if a.enemigos_debiles { (o / 2.0).max(1.0) } else { o });
            } else {
                poner(x, "price", &|o| if a.tiendas_gratis { 0.0 } else { o });
            }
        }
        nuevos.push((p, serde_json::to_string(&v).map_err(|e| e.to_string())?));
    }
    if nuevos.is_empty() {
        return Err("No encontré los datos del juego (carpeta data)".into());
    }
    // Primero los números de fábrica: si algo falla a mitad, siempre se puede volver.
    g.ajustes = a;
    escribir(&web.join(AJUSTES), &serde_json::to_vec(&g).map_err(|e| e.to_string())?)?;
    for (p, t) in nuevos {
        escribir(&p, t.as_bytes())?;
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_carp_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("data")).unwrap();
        d
    }

    #[test]
    fn ajustes_ida_y_vuelta_sin_perder_la_traduccion() {
        let d = tmp("aj");
        let leer = |f: &str| -> Value { serde_json::from_slice(&fs::read(d.join("data").join(f)).unwrap()).unwrap() };
        fs::write(d.join("data/Enemies.json"), r#"[null,{"id":1,"name":"Slime","exp":7,"gold":3,"params":[101,0]}]"#).unwrap();
        fs::write(d.join("data/Items.json"), r#"[null,{"id":1,"name":"Potion","price":50}]"#).unwrap();
        poner_ajustes(&d, Ajustes { exp: 5.0, oro: 2.0, tiendas_gratis: true, enemigos_debiles: true }).unwrap();
        poner_ajustes(&d, Ajustes { exp: 2.0, oro: 2.0, tiendas_gratis: true, enemigos_debiles: true }).unwrap();
        assert_eq!(leer("Enemies.json")[1], json!({"id":1,"name":"Slime","exp":14,"gold":6,"params":[51,0]}));
        assert_eq!(leer("Items.json")[1]["price"], 0);
        // Se traduce después…
        fs::write(d.join("data/Items.json"), r#"[null,{"id":1,"name":"Poción","price":0}]"#).unwrap();
        poner_ajustes(&d, Ajustes::default()).unwrap();
        assert_eq!(leer("Items.json")[1], json!({"id":1,"name":"Poción","price":50}));
        assert_eq!(leer("Enemies.json")[1], json!({"id":1,"name":"Slime","exp":7,"gold":3,"params":[101,0]}));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn explora_edita_y_no_se_sale() {
        let d = tmp("ex");
        fs::write(d.join("data/a.json"), "{}").unwrap();
        assert!(listar(&d, "..").is_err() && listar(&d, ".rex_original").is_err());
        assert!(guardar_texto(&d, "data/a.json", "{\"a\":").is_err());
        assert!(guardar_texto(&d, "data/nuevo.json", "{}").is_err());
        guardar_texto(&d, "data/a.json", "{\"a\":1}").unwrap();
        guardar_texto(&d, "data/a.json", "{\"a\":2}").unwrap();
        assert_eq!(fs::read_to_string(d.join(".rex_original/data/a.json")).unwrap(), "{}");
        let l = listar(&d, "data").unwrap();
        assert_eq!((l.len(), l[0]["cambiado"].as_bool()), (1, Some(true)));
        assert_eq!(listar(&d, "").unwrap().len(), 1);
        let _ = fs::remove_dir_all(d);
    }
}
