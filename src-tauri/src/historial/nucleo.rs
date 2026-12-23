//! REX · Historial de cambios con «Deshacer» (idea 5.1) · Firmado: CAZU
//!
//! Cada vez que REX cambia algo (una partida, la traducción de un juego, un ajuste de
//! Windows, el mod menu, OptiScaler) anota una línea en `historial.jsonl`, dentro de la
//! carpeta de datos de REX. Cada línea dice qué se hizo y CÓMO volver atrás.
//!
//! Reglas:
//! - Anotar nunca hace fallar la acción principal (si no se puede escribir, se ignora).
//! - Deshacer siempre guarda antes una copia de lo actual, así deshacer también se puede deshacer.
//! - El archivo es de solo añadir: una línea por cambio, fácil de leer y difícil de dañar.
//!
//! Este archivo no depende de Tauri: se prueba solo con `cargo test`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

/// Un archivo que REX cambió y la copia de cómo estaba antes.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Copia {
    pub archivo: String,
    pub copia: String,
}

/// Cómo volver atrás un cambio.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "como", rename_all = "snake_case")]
pub enum Reversa {
    /// Poner otra vez estas copias (partidas, archivos sueltos).
    Archivos { copias: Vec<Copia> },
    /// Quitar la traducción (volver a data_original_REX).
    TraduccionQuitar { carpeta: String },
    /// Volver a poner la traducción.
    TraduccionPoner { carpeta: String, origen: Option<String>, destino: Option<String> },
    /// Ajustes de Windows: volver a como estaban.
    PcVolver,
    /// Ajustes de Windows: volver a aplicarlos.
    PcPoner { acciones: Vec<String> },
    MenuQuitar { carpeta: String },
    MenuPoner { carpeta: String },
    OptiQuitar { exe: String },
    OptiPoner { exe: String },
    /// Mods del juego (v0.40): volver a los que estaban encendidos y a su orden.
    Mods { carpeta: String, antes: crate::mods::nucleo::Foto },
    /// No se puede deshacer (solo queda anotado).
    Ninguna,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Entrada {
    pub id: String,
    /// Segundos desde 1970.
    pub fecha: u64,
    /// cheat | traduccion | pc | modmenu | optiscaler | mods | otro
    pub tipo: String,
    /// Carpeta del juego (vacía para cambios del PC).
    #[serde(default)]
    pub carpeta: String,
    /// Nombre corto del juego (la UI lo cambia por el de la biblioteca si lo tiene).
    #[serde(default)]
    pub juego: String,
    pub resumen: String,
    #[serde(default)]
    pub detalles: Vec<String>,
    pub reversa: Reversa,
    /// Si esta línea es un «Deshacer», el id de la línea que deshizo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deshace: Option<String>,
}

/// Lo que se manda a la interfaz.
#[derive(Serialize, Clone, Debug)]
pub struct Linea {
    #[serde(flatten)]
    pub e: Entrada,
    /// Fecha en que se deshizo (si se deshizo).
    pub deshecha: Option<u64>,
    /// Se puede pulsar «Deshacer».
    pub puede: bool,
    /// Por qué no se puede (para el tooltip).
    pub motivo: Option<String>,
    /// Hay cambios más nuevos en lo mismo (la UI avisa antes de deshacer).
    pub hay_nuevos: bool,
}

/// Datos que pasa cada parte de REX al anotar.
pub struct Nueva {
    pub tipo: &'static str,
    pub carpeta: String,
    pub resumen: String,
    pub detalles: Vec<String>,
    pub reversa: Reversa,
}

const MAX_LINEAS: usize = 3000;
const DEJAR_LINEAS: usize = 2000;
static ESCRIBIR: Mutex<()> = Mutex::new(());
static CONTADOR: AtomicU32 = AtomicU32::new(0);

pub fn ahora() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn nuevo_id() -> String {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{ms:x}-{:x}", CONTADOR.fetch_add(1, Ordering::Relaxed))
}

pub fn nombre_juego(carpeta: &str) -> String {
    Path::new(carpeta)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// Añade una línea al historial. Devuelve el id (o None si no se pudo escribir).
pub fn anotar_en(ruta: &Path, n: Nueva, deshace: Option<String>) -> Option<Entrada> {
    let e = Entrada {
        id: nuevo_id(),
        fecha: ahora(),
        tipo: n.tipo.into(),
        juego: nombre_juego(&n.carpeta),
        carpeta: n.carpeta,
        resumen: n.resumen,
        detalles: n.detalles,
        reversa: n.reversa,
        deshace,
    };
    let _g = ESCRIBIR.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(d) = ruta.parent() {
        let _ = fs::create_dir_all(d);
    }
    let mut f = fs::OpenOptions::new().create(true).append(true).open(ruta).ok()?;
    let mut linea = serde_json::to_string(&e).ok()?;
    linea.push('\n');
    f.write_all(linea.as_bytes()).ok()?;
    drop(f);
    recortar(ruta);
    Some(e)
}

/// Si el historial crece mucho, deja las últimas líneas (con .bak del completo).
fn recortar(ruta: &Path) {
    let Ok(t) = fs::read_to_string(ruta) else { return };
    let n = t.lines().count();
    if n <= MAX_LINEAS {
        return;
    }
    let _ = fs::copy(ruta, ruta.with_extension("jsonl.bak"));
    let resto: String = t.lines().skip(n - DEJAR_LINEAS).map(|l| format!("{l}\n")).collect();
    let tmp = ruta.with_extension("jsonl.tmp");
    if fs::write(&tmp, &resto).is_ok() && fs::rename(&tmp, ruta).is_ok() {
        // v10 #6: las copias que solo salían en las líneas quitadas ya no se pueden usar: se borran.
        let quedan: std::collections::HashSet<String> = resto
            .lines()
            .filter_map(|l| serde_json::from_str::<Entrada>(l).ok())
            .flat_map(|e| copias_de(&e))
            .collect();
        for l in t.lines().take(n - DEJAR_LINEAS) {
            for c in serde_json::from_str::<Entrada>(l).ok().map(|e| copias_de(&e)).unwrap_or_default() {
                if !quedan.contains(&c) {
                    borrar_copia(Path::new(&c));
                }
            }
        }
    }
}

fn copias_de(e: &Entrada) -> Vec<String> {
    match &e.reversa {
        Reversa::Archivos { copias } => copias.iter().map(|c| c.copia.clone()).collect(),
        _ => vec![],
    }
}

/// Borra una copia solo si de verdad es una copia del historial (…/rex_copias/historial/*.bak).
fn borrar_copia(c: &Path) {
    let es_copia = c.extension().is_some_and(|x| x == "bak")
        && c.parent().is_some_and(|d| d.ends_with(Path::new("rex_copias").join("historial")));
    if es_copia {
        let _ = fs::remove_file(c);
    }
}

/// Copias que se guardan como mucho por archivo; las más viejas se borran (v10 #6).
const MAX_COPIAS: usize = 20;

/// Deja solo las `MAX_COPIAS` copias más nuevas de `nombre` en `dir`.
fn podar(dir: &Path, nombre: &str) {
    let Ok(l) = fs::read_dir(dir) else { return };
    let pre = format!("{nombre}.");
    let mut v: Vec<PathBuf> = l
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                // nombre.<13 cifras de ms><3 cifras>.bak
                n.strip_prefix(&pre).and_then(|r| r.strip_suffix(".bak")).is_some_and(|r| r.len() == 16 && r.bytes().all(|b| b.is_ascii_digit()))
            })
        })
        .collect();
    if v.len() <= MAX_COPIAS {
        return;
    }
    v.sort();
    for p in &v[..v.len() - MAX_COPIAS] {
        borrar_copia(p);
    }
}

/// Todas las entradas, de la más vieja a la más nueva. Las líneas dañadas se saltan.
pub fn leer(ruta: &Path) -> Vec<Entrada> {
    fs::read_to_string(ruta)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn clave(e: &Entrada) -> String {
    format!("{}|{}", e.tipo, e.carpeta)
}

/// Archivos que cambian estas copias (para saber si hay cambios más nuevos en lo mismo).
fn archivos_de(e: &Entrada) -> Vec<&str> {
    match &e.reversa {
        Reversa::Archivos { copias } => copias.iter().map(|c| c.archivo.as_str()).collect(),
        _ => vec![],
    }
}

/// Historial listo para mostrar: la más nueva primero.
pub fn listar(ruta: &Path, limite: usize, carpeta: Option<&str>) -> Vec<Linea> {
    let todas = leer(ruta);
    let mut deshechas: HashMap<&str, u64> = HashMap::new();
    for e in &todas {
        if let Some(d) = &e.deshace {
            deshechas.insert(d.as_str(), e.fecha);
        }
    }
    // Para cambios que no son archivos, solo se puede deshacer el último de cada cosa.
    let mut ultima: HashMap<String, &str> = HashMap::new();
    for e in &todas {
        ultima.insert(clave(e), e.id.as_str());
    }
    let mut v = Vec::new();
    for (i, e) in todas.iter().enumerate().rev() {
        if carpeta.is_some_and(|c| c != e.carpeta) {
            continue;
        }
        let deshecha = deshechas.get(e.id.as_str()).copied();
        let mut motivo = None;
        let mut hay_nuevos = false;
        if deshecha.is_some() {
            motivo = Some("Ya se deshizo".to_string());
        } else {
            match &e.reversa {
                Reversa::Ninguna => motivo = Some("Este cambio no se puede deshacer".into()),
                Reversa::Archivos { copias } => {
                    if let Some(c) = copias.iter().find(|c| !Path::new(&c.copia).exists()) {
                        motivo = Some(format!(
                            "La copia «{}» ya no está (se usó o se borró)",
                            Path::new(&c.copia).file_name().map(|n| n.to_string_lossy()).unwrap_or_default()
                        ));
                    }
                    let mios = archivos_de(e);
                    hay_nuevos = todas[i + 1..]
                        .iter()
                        .any(|o| archivos_de(o).iter().any(|a| mios.contains(a)));
                }
                _ => {
                    if ultima.get(&clave(e)).copied() != Some(e.id.as_str()) {
                        motivo = Some("Hay un cambio más nuevo de esto; deshaz ese primero".into());
                    }
                }
            }
        }
        v.push(Linea { e: e.clone(), deshecha, puede: motivo.is_none(), motivo, hay_nuevos });
        if v.len() >= limite {
            break;
        }
    }
    v
}

pub fn buscar(ruta: &Path, id: &str) -> Option<Linea> {
    listar(ruta, usize::MAX, None).into_iter().find(|l| l.e.id == id)
}

/// Idioma de la última traducción aplicada en un juego (para «volver a ponerla»).
pub fn ultima_traduccion(ruta: &Path, carpeta: &str) -> Option<(String, String)> {
    leer(ruta).into_iter().rev().find_map(|e| match e.reversa {
        Reversa::TraduccionQuitar { .. } if e.carpeta == carpeta => {
            let d = e.detalles.iter().find_map(|d| d.strip_prefix("idiomas:"))?.to_string();
            let (o, de) = d.split_once('>')?;
            Some((o.to_string(), de.to_string()))
        }
        _ => None,
    })
}

/* ---------------- copias de archivos ---------------- */

/// Carpeta de copias del historial junto al archivo: `<carpeta>/rex_copias/historial/`.
/// Va en una subcarpeta para no mezclarse con «Deshacer último» de la pestaña Cheats.
fn dir_copias(archivo: &Path) -> PathBuf {
    let padre = archivo.parent().unwrap_or(Path::new("."));
    if padre.file_name().is_some_and(|n| n == "rex_copias") {
        padre.join("historial")
    } else {
        padre.join("rex_copias").join("historial")
    }
}

/// Copia con fecha de un archivo, sin pisar ninguna otra.
pub fn copiar(archivo: &Path) -> Result<PathBuf, String> {
    let dir = dir_copias(archivo);
    fs::create_dir_all(&dir).map_err(|e| format!("No pude crear la carpeta de copias: {e}"))?;
    let nombre = archivo.file_name().ok_or("Archivo no válido")?.to_string_lossy().into_owned();
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let datos = fs::read(archivo).map_err(|e| format!("No pude leer «{nombre}»: {e}"))?;
    for n in 0..1000u32 {
        let destino = dir.join(format!("{nombre}.{ms:013}{n:03}.bak"));
        match fs::OpenOptions::new().write(true).create_new(true).open(&destino) {
            Ok(mut f) => {
                f.write_all(&datos).map_err(|e| format!("No pude hacer la copia: {e}"))?;
                drop(f);
                podar(&dir, &nombre);
                return Ok(destino);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("No pude hacer la copia: {e}")),
        }
    }
    Err("No pude hacer la copia".into())
}

/// Pone otra vez las copias. Antes guarda cómo están ahora (para poder deshacer el deshacer).
/// Si algo falla a mitad, vuelve a dejar los archivos ya tocados como estaban.
pub fn restaurar(copias: &[Copia]) -> Result<Vec<Copia>, String> {
    for c in copias {
        if !Path::new(&c.copia).exists() {
            return Err(format!("Falta la copia {}", c.copia));
        }
    }
    let mut nuevas = Vec::new();
    for c in copias {
        let destino = Path::new(&c.archivo);
        if destino.exists() {
            let ahora = copiar(destino)?;
            nuevas.push(Copia { archivo: c.archivo.clone(), copia: ahora.display().to_string() });
        }
    }
    for (i, c) in copias.iter().enumerate() {
        let destino = Path::new(&c.archivo);
        let tmp = destino.with_extension("rextmp");
        let r = fs::copy(&c.copia, &tmp)
            .and_then(|_| fs::rename(&tmp, destino))
            .map_err(|e| format!("No pude restaurar «{}»: {e}", c.archivo));
        if let Err(e) = r {
            let _ = fs::remove_file(&tmp);
            // Deshacer lo que ya se puso.
            for hecho in &copias[..i] {
                if let Some(n) = nuevas.iter().find(|n| n.archivo == hecho.archivo) {
                    let _ = fs::copy(&n.copia, &hecho.archivo);
                }
            }
            return Err(e);
        }
    }
    Ok(nuevas)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::fs;
    fn base(n: &str) -> std::path::PathBuf { let d = std::env::temp_dir().join(format!("rex_prueba_hi_{n}")); let _ = fs::remove_dir_all(&d); fs::create_dir_all(d.join("juego/save")).unwrap(); d }
    #[test]
    fn copias_con_tope_por_archivo() {
        let d = base("tope");
        let a = d.join("juego/save/file1.rpgsave");
        fs::write(&a, b"x").unwrap();
        for _ in 0..MAX_COPIAS + 5 {
            copiar(&a).unwrap();
        }
        let n = fs::read_dir(d.join("juego/save/rex_copias/historial")).unwrap().count();
        assert_eq!(n, MAX_COPIAS);
    }

    #[test]
    fn deshacer_y_rehacer_archivos() {
        let d = base("arch"); let log = d.join("datos/historial.jsonl");
        let partida = d.join("juego/save/file1.rmmzsave");
        fs::write(&partida, "antes").unwrap();
        let c = copiar(&partida).unwrap();
        assert!(c.starts_with(d.join("juego/save/rex_copias/historial")));
        fs::write(&partida, "con cheats").unwrap();
        let e = anotar_en(&log, Nueva { tipo: "cheat", carpeta: d.join("juego").display().to_string(), resumen: "Oro 99999".into(), detalles: vec![],
            reversa: Reversa::Archivos { copias: vec![Copia { archivo: partida.display().to_string(), copia: c.display().to_string() }] } }, None).unwrap();
        assert_eq!(e.juego, "juego");
        let l = listar(&log, 10, None); assert!(l[0].puede && !l[0].hay_nuevos);
        let nuevas = restaurar(match &l[0].e.reversa { Reversa::Archivos { copias } => copias, _ => unreachable!() }).unwrap();
        assert_eq!(fs::read_to_string(&partida).unwrap(), "antes");
        anotar_en(&log, Nueva { tipo: "cheat", carpeta: e.carpeta.clone(), resumen: "Deshecho".into(), detalles: vec![], reversa: Reversa::Archivos { copias: nuevas.clone() } }, Some(e.id.clone()));
        let l = listar(&log, 10, None);
        assert_eq!(l.len(), 2);
        assert!(l[0].puede, "el deshacer se puede deshacer");
        assert!(!l[1].puede && l[1].deshecha.is_some());
        restaurar(&nuevas).unwrap();
        assert_eq!(fs::read_to_string(&partida).unwrap(), "con cheats");
        // filtro por carpeta
        assert_eq!(listar(&log, 10, Some("otra")).len(), 0);
    }
    #[test]
    fn solo_el_ultimo_de_cada_cosa_y_lineas_danadas() {
        let d = base("ult"); let log = d.join("h.jsonl");
        let n = |r: &str| Nueva { tipo: "traduccion", carpeta: "C:/Juegos/Forestia".into(), resumen: r.into(), detalles: vec!["idiomas:en>es".into()], reversa: Reversa::TraduccionQuitar { carpeta: "C:/Juegos/Forestia".into() } };
        anotar_en(&log, n("primera"), None);
        fs::OpenOptions::new().append(true).open(&log).map(|mut f| std::io::Write::write_all(&mut f, b"{roto\n")).unwrap().unwrap();
        anotar_en(&log, n("segunda"), None);
        let l = listar(&log, 10, None);
        assert_eq!(l.len(), 2);
        assert!(l[0].puede && !l[1].puede);
        assert_eq!(ultima_traduccion(&log, "C:/Juegos/Forestia"), Some(("en".into(), "es".into())));
        // copia perdida → no se puede
        anotar_en(&log, Nueva { tipo: "cheat", carpeta: "x".into(), resumen: "r".into(), detalles: vec![], reversa: Reversa::Archivos { copias: vec![Copia { archivo: "a".into(), copia: "/no/existe.bak".into() }] } }, None);
        assert!(!listar(&log, 1, None)[0].puede);
    }
    #[test]
    fn hay_nuevos_en_la_misma_partida() {
        let d = base("nuevos"); let log = d.join("h.jsonl");
        let p = d.join("juego/save/file2.rpgsave"); fs::write(&p, "1").unwrap();
        let c1 = copiar(&p).unwrap(); fs::write(&p, "2").unwrap(); let c2 = copiar(&p).unwrap(); fs::write(&p, "3").unwrap();
        for c in [c1, c2] { anotar_en(&log, Nueva { tipo: "cheat", carpeta: "j".into(), resumen: "x".into(), detalles: vec![], reversa: Reversa::Archivos { copias: vec![Copia { archivo: p.display().to_string(), copia: c.display().to_string() }] } }, None); }
        let l = listar(&log, 10, None);
        assert!(!l[0].hay_nuevos && l[1].hay_nuevos && l[1].puede);
    }
}
