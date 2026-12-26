//! Cambiar la partida guardada sin abrir el juego: PS1 (la tarjeta de REX), PSP y PS2 (lo guardado dentro
//! de REX y, si se eligió su carpeta, lo de PPSSPP sin cifrar y las tarjetas de ARMSX2). Antes de escribir, siempre una copia.
//! Los formatos están en ps1/src/guardadas.rs. Firmado: CAZU
use crate::play::{aparte, fd, orden};
use rex_ps1::guardadas::{self as g, Tipo, Zona};
use rex_ps1::partidas;
use rex_ps1::vivo::{a_crudo, buscar_ficha, con_siete, Buscador, Pide, Ram, DECIMAL, SIETE};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

type R<T> = Result<T, String>;
const MAX: u64 = 70 << 20;

/// Qué juego y qué partida. `cual` = «ruta|zona», tal como lo dio `guardadas_lista`.
#[derive(Deserialize, Clone)]
pub struct Juego {
    consola: String,
    /// Nombre del archivo del juego sin extensión (PS1).
    id: String,
    serie: String,
    #[serde(default)]
    cual: String,
}

struct Sitio {
    tipo: Tipo,
    consola: String,
    /// PS1 y lo guardado dentro de REX: en `propio`. Lo demás: ruta dentro de la carpeta elegida.
    ruta: String,
    zona: String,
    propio: Option<PathBuf>,
    copias: PathBuf,
    /// Dentro de REX: las copias de la carpeta entera que deja el juego al guardar.
    auto: Option<PathBuf>,
}

fn datos(app: &AppHandle) -> R<PathBuf> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?;
    // En el PC todo lo de consolas va en una carpeta aparte.
    Ok(if cfg!(target_os = "android") { d } else { d.join("consolas") })
}

fn ruta_buena(r: &str) -> bool {
    r.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
}

fn sitio(app: &AppHandle, j: &Juego) -> R<Sitio> {
    let (ruta, zona) = j.cual.split_once('|').ok_or("Elige primero la partida")?;
    let (ruta, zona) = (ruta.to_string(), zona.to_string());
    if j.consola == "ps1" {
        let dir = datos(app)?.join("ps1/partidas");
        let id = partidas::limpio(&j.id);
        // La misma carpeta de copias que usa el juego.
        return Ok(Sitio { tipo: Tipo::Ps1, consola: j.consola.clone(), ruta, zona, propio: Some(dir.join(format!("{id}.mcr"))), copias: dir.join("copias").join(id), auto: None });
    }
    if !["ps2", "psp"].contains(&j.consola.as_str()) || !ruta_buena(&ruta) {
        return Err("No sé abrir esa partida".into());
    }
    // «rex:…» = lo guardado al jugar dentro de REX: archivos sueltos, sin SAF.
    let propio = match ruta.strip_prefix("rex:") {
        Some(r) if ruta_buena(r) => Some(raiz_rex(&datos(app)?, &j.consola).join(r)),
        Some(_) => return Err("No sé abrir esa partida".into()),
        None => None,
    };
    let tipo = if j.consola == "ps2" && !zona.is_empty() { Tipo::Ps2 } else { Tipo::Archivo };
    let marca: String = format!("{}-{ruta}", j.consola).chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
    let auto = match ruta.strip_prefix("rex:").and_then(|r| r.split_once('/')) {
        Some((carpeta, _)) => Some(copias_auto(&datos(app)?, &j.consola).join(carpeta)),
        None => None,
    };
    Ok(Sitio { tipo, consola: j.consola.clone(), ruta, zona, propio, auto, copias: datos(app)?.join("guardadas_copias").join(partidas::limpio(&marca)) })
}

/// El mismo sitio donde el motor deja sus copias (ps1/src/partidas.rs, `Carpetas`).
pub(crate) fn copias_auto(datos: &Path, consola: &str) -> PathBuf {
    datos.join(consola).join("partidas/copias")
}

fn nanos() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos())
}

/// [(nombre, segundos)] de la más nueva a la más vieja: las de REX y las «auto:» del juego.
fn todas_las_copias(s: &Sitio) -> Vec<(String, u64)> {
    let mut r = g::copias(&s.copias);
    if let (Some(a), Some(p)) = (&s.auto, &s.propio) {
        let archivo = p.file_name().unwrap_or_default();
        r.extend(g::copias(a).into_iter().filter(|c| a.join(&c.0).join(archivo).is_file()).map(|(n, t)| (format!("auto:{n}"), t)));
        r.sort_by_key(|c| std::cmp::Reverse(c.1));
    }
    r
}

/// El archivo de una copia de la lista (nunca uno que venga inventado).
fn ruta_copia(s: &Sitio, nombre: &str) -> R<PathBuf> {
    if !todas_las_copias(s).iter().any(|c| c.0 == nombre) { return Err("Esa copia ya no está".into()) }
    Ok(match (nombre.strip_prefix("auto:"), &s.auto, &s.propio) {
        (Some(n), Some(a), Some(p)) => a.join(n).join(p.file_name().unwrap_or_default()),
        _ => s.copias.join(nombre),
    })
}

/// Una copia «auto» es la carpeta entera: se arma aparte y se cambia de una, sin mezclar. La de ahora
/// (si el juego no la borró) queda entera como una copia más.
fn volver_carpeta(de: &Path, carpeta: &Path, copias: &Path) -> R<()> {
    let mal = |e: std::io::Error| format!("No pude volver a la copia: {e}");
    let padre = carpeta.parent().ok_or("Partida rara")?;
    // Fuera de la carpeta de partidas: ni el juego ni la lista la ven a medias.
    let nueva = padre.parent().ok_or("Partida rara")?.join("rex.nueva");
    let _ = std::fs::remove_dir_all(&nueva);
    std::fs::create_dir_all(&nueva).map_err(mal)?;
    for f in std::fs::read_dir(de).map_err(mal)?.flatten().filter(|f| f.path().is_file()) {
        partidas::escribir(&nueva.join(f.file_name()), &std::fs::read(f.path()).map_err(mal)?)?;
    }
    let copia = copias.join(format!("{:020}", nanos()));
    let habia = carpeta.exists();
    if habia {
        std::fs::create_dir_all(copias).map_err(mal)?;
        std::fs::rename(carpeta, &copia).map_err(mal)?;
    } else {
        std::fs::create_dir_all(padre).map_err(mal)?;
    }
    std::fs::rename(&nueva, carpeta).map_err(|e| {
        if habia { let _ = std::fs::rename(&copia, carpeta); }
        mal(e)
    })
}

fn de_la_carpeta(para: &str, ruta: &str) -> R<Vec<u8>> {
    let mut v = Vec::new();
    fd(json!({ "que": "fd_en", "para": para, "ruta": ruta, "modo": "r" }))?.take(MAX).read_to_end(&mut v).map_err(|e| format!("No pude leer: {e}"))?;
    Ok(v)
}

fn leer(s: &Sitio) -> R<Vec<u8>> {
    match &s.propio {
        Some(p) => std::fs::read(p).map_err(|_| "Este juego todavía no tiene partida guardada: juégalo y guarda una vez.".into()),
        None => de_la_carpeta(&s.consola, &s.ruta),
    }
}

fn escribir(s: &Sitio, d: &[u8]) -> R<()> {
    match &s.propio {
        Some(p) => partidas::escribir(p, d),
        None => {
            let mut f = fd(json!({ "que": "fd_en", "para": s.consola, "ruta": s.ruta, "modo": "wt" }))?;
            f.write_all(d).and_then(|_| f.sync_all()).map_err(|e| format!("No pude guardar: {e}"))
        }
    }
}

/// Copia, escribe y vuelve a leer; si no quedó igual, deja lo de antes.
fn reemplazar(s: &Sitio, antes: &[u8], nuevo: &[u8]) -> R<()> {
    crate::play::puede_cambiar(&s.consola)?;
    g::copiar(&s.copias, antes, if s.tipo == Tipo::Ps1 { "mcr" } else { "bak" })?;
    let fallo = escribir(s, nuevo).and_then(|_| if leer(s)? == nuevo { Ok(()) } else { Err("La partida no quedó bien escrita".into()) });
    fallo.map_err(|e| {
        let volvio = escribir(s, antes).is_ok();
        format!("{e}. {}", if volvio { "Quedó como estaba." } else { "Usa «Volver a una copia»." })
    })
}

fn zona(archivo: &[u8], s: &Sitio) -> R<Zona> {
    g::leer(s.tipo, archivo)?.into_iter().find(|z| s.tipo == Tipo::Archivo || z.nombre == s.zona).ok_or_else(|| "Esa partida no está ahí".into())
}

/// Donde guardan los motores de REX (los mismos sitios que usa el juego).
pub(crate) fn raiz_rex(datos: &Path, consola: &str) -> PathBuf {
    if consola == "psp" {
        return datos.join("psp/nucleo/PSP/SAVEDATA");
    }
    let n = datos.join("ps2/nucleo");
    let a = n.join("Play Data Files/vfs/mc0");
    if !a.is_dir() && n.join("vfs/mc0").is_dir() { n.join("vfs/mc0") } else { a }
}

/* ---------------- lista ---------------- */

#[derive(Serialize)]
pub struct Partida {
    cual: String,
    titulo: String,
    nombre: String,
    bytes: u64,
    /// Segundos desde 1970; 0 = no se sabe.
    fecha: u64,
    protegida: bool,
    /// El juego la borró: solo quedan sus copias.
    borrada: bool,
}

#[derive(Deserialize)]
struct En {
    nombre: String,
    carpeta: bool,
    #[serde(default)]
    bytes: u64,
    #[serde(default)]
    fecha: u64,
}

fn listar(para: &str, ruta: &str) -> R<Option<Vec<En>>> {
    serde_json::from_value(orden(json!({ "que": "listar", "para": para, "ruta": ruta }))?).map_err(|e| e.to_string())
}

fn alnum(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_uppercase()
}

/// ¿La carpeta de la partida es de este juego? («BASLUS-21328…» ↔ serie «SLUS-21328»).
fn del_juego(carpeta: &str, serie: &str, todas: bool) -> bool {
    let serie = alnum(serie);
    todas || (!serie.is_empty() && alnum(carpeta).contains(&serie))
}

/// Los archivos sueltos de una carpeta de partida.
fn sueltos(r: &mut Vec<Partida>, para: &str, dir: &str, titulo: &str) -> R<()> {
    let sfo = if para == "psp" { de_la_carpeta(para, &format!("{dir}/PARAM.SFO")).unwrap_or_default() } else { Vec::new() };
    for f in listar(para, dir)?.unwrap_or_default().into_iter().filter(|f| !f.carpeta && g::es_de_partida(&f.nombre) && f.bytes > 0 && f.bytes <= MAX) {
        let ruta = format!("{dir}/{}", f.nombre);
        let protegida = g::protegida(&sfo, &f.nombre);
        r.push(Partida { cual: format!("{ruta}|"), titulo: titulo.to_string(), nombre: f.nombre, bytes: f.bytes, fecha: f.fecha, protegida, borrada: false });
    }
    Ok(())
}

fn lista_ps2(j: &Juego, todas: bool) -> R<Vec<Partida>> {
    let tarjetas = listar("ps2", "memcards")?.ok_or("En esa carpeta no veo «memcards». Elige la carpeta de datos de ARMSX2 y guarda una vez en el juego.")?;
    let mut r = Vec::new();
    for t in tarjetas.into_iter().filter(|t| t.nombre.to_ascii_lowercase().ends_with(".ps2")) {
        let ruta = format!("memcards/{}", t.nombre);
        if t.carpeta {
            for d in listar("ps2", &ruta)?.unwrap_or_default().into_iter().filter(|d| d.carpeta && del_juego(&d.nombre, &j.serie, todas)) {
                sueltos(&mut r, "ps2", &format!("{ruta}/{}", d.nombre), &d.nombre)?;
            }
        } else if t.bytes <= MAX {
            let Ok(zonas) = de_la_carpeta("ps2", &ruta).and_then(|a| g::leer(Tipo::Ps2, &a)) else { continue };
            for z in zonas.into_iter().filter(|z| del_juego(z.nombre.split('/').next().unwrap_or(""), &j.serie, todas)) {
                r.push(Partida { cual: format!("{ruta}|{}", z.nombre), titulo: z.titulo, nombre: z.nombre, bytes: z.bytes.len() as u64, fecha: t.fecha, protegida: false, borrada: false });
            }
        }
    }
    Ok(r)
}

fn lista_psp(j: &Juego, todas: bool) -> R<Vec<Partida>> {
    let base = if listar("psp", "PSP/SAVEDATA")?.is_some() { "PSP/SAVEDATA" } else { "SAVEDATA" };
    let carpetas = listar("psp", base)?.ok_or("No veo partidas de PSP en esa carpeta. Elige la carpeta de PPSSPP (la que tiene «PSP» dentro) y guarda una vez en el juego.")?;
    let mut r = Vec::new();
    for d in carpetas.into_iter().filter(|d| d.carpeta && del_juego(&d.nombre, &j.serie, todas)) {
        let dir = format!("{base}/{}", d.nombre);
        let titulo = de_la_carpeta("psp", &format!("{dir}/PARAM.SFO")).ok().and_then(|b| {
            let campos = crate::play_disco::sfo(&b);
            ["SAVEDATA_TITLE", "TITLE"].iter().find_map(|k| campos.iter().find(|c| c.0 == *k && !c.1.is_empty()).map(|c| c.1.clone()))
        }).unwrap_or_else(|| d.nombre.clone());
        sueltos(&mut r, "psp", &dir, &titulo)?;
    }
    Ok(r)
}

fn segundos(m: &std::fs::Metadata) -> u64 {
    m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs())
}

/// Las partidas guardadas dentro de REX: una carpeta por partida, con archivos sueltos.
fn lista_rex(raiz: &Path, copias: &Path, j: &Juego, todas: bool) -> Vec<Partida> {
    let mut r = Vec::new();
    for d in std::fs::read_dir(raiz).into_iter().flatten().flatten() {
        let carpeta = d.file_name().to_string_lossy().into_owned();
        if !d.path().is_dir() || !del_juego(&carpeta, &j.serie, todas) { continue }
        let sfo = std::fs::read(d.path().join("PARAM.SFO")).unwrap_or_default();
        let titulo = titulo_sfo(&sfo).unwrap_or_else(|| carpeta.clone());
        for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten() {
            let (Ok(m), nombre) = (f.metadata(), f.file_name().to_string_lossy().into_owned()) else { continue };
            if !m.is_file() || !g::es_de_partida(&nombre) || m.len() == 0 || m.len() > MAX { continue }
            let protegida = j.consola == "psp" && g::protegida(&sfo, &nombre);
            r.push(Partida { cual: format!("rex:{carpeta}/{nombre}|"), titulo: titulo.clone(), nombre, bytes: m.len(), fecha: segundos(&m), protegida, borrada: false });
        }
    }
    // Las que el juego borró y aún tienen copia: una entrada por carpeta, con la copia más nueva.
    for d in std::fs::read_dir(copias).into_iter().flatten().flatten() {
        let carpeta = d.file_name().to_string_lossy().into_owned();
        if raiz.join(&carpeta).exists() || !del_juego(&carpeta, &j.serie, todas) { continue }
        for (copia, fecha) in g::copias(&d.path()) {
            let de = d.path().join(copia);
            let hallado = std::fs::read_dir(&de).into_iter().flatten().flatten().find_map(|f| {
                let (m, nombre) = (f.metadata().ok()?, f.file_name().to_string_lossy().into_owned());
                (m.is_file() && g::es_de_partida(&nombre) && m.len() > 0 && m.len() <= MAX).then(|| (nombre, m.len()))
            });
            let Some((nombre, bytes)) = hallado else { continue };
            let titulo = titulo_sfo(&std::fs::read(de.join("PARAM.SFO")).unwrap_or_default()).unwrap_or_else(|| carpeta.clone());
            r.push(Partida { cual: format!("rex:{carpeta}/{nombre}|"), titulo, nombre, bytes, fecha, protegida: false, borrada: true });
            break;
        }
    }
    r.sort_by_key(|p| std::cmp::Reverse(p.fecha));
    r
}

fn titulo_sfo(b: &[u8]) -> Option<String> {
    let campos = crate::play_disco::sfo(b);
    ["SAVEDATA_TITLE", "TITLE"].iter().find_map(|k| campos.iter().find(|c| c.0 == *k && !c.1.is_empty()).map(|c| c.1.clone()))
}

fn carpeta_elegida(consola: &str) -> bool {
    orden(json!({ "que": "estado" })).is_ok_and(|e| e[consola].as_str().is_some_and(|x| !x.is_empty()))
}

/// Lo de dentro de REX y, si se eligió la carpeta del otro emulador, también lo suyo.
fn lista_con_rex(app: &AppHandle, j: &Juego, todas: bool) -> R<Vec<Partida>> {
    let d = datos(app)?;
    let mut r = lista_rex(&raiz_rex(&d, &j.consola), &copias_auto(&d, &j.consola), j, todas);
    if carpeta_elegida(&j.consola) {
        let (fuera, de) = if j.consola == "psp" { (lista_psp(j, todas), "PPSSPP") } else { (lista_ps2(j, todas), if cfg!(target_os = "android") { "ARMSX2" } else { "PCSX2" }) };
        match fuera {
            Ok(l) => r.extend(l.into_iter().map(|mut p| { p.titulo = format!("{} ({de})", p.titulo); p })),
            Err(e) if r.is_empty() => return Err(e),
            Err(_) => {}
        }
    }
    Ok(r)
}

/* ---------------- traer de PPSSPP ---------------- */

/// Pone en `destino` la partida `archivos` (nombre, contenido), si la de REX no es más nueva.
/// La que había se guarda entera en `copia`. false = no se tocó.
fn traer(destino: &Path, copias: &Path, fecha: u64, archivos: &[(String, Vec<u8>)]) -> R<bool> {
    let mal = |e: std::io::Error| format!("No pude copiar: {e}");
    let hay = std::fs::read_dir(destino).into_iter().flatten().flatten().filter_map(|f| f.metadata().ok()).map(|m| segundos(&m)).max();
    if hay.is_some_and(|h| h >= fecha) { return Ok(false) }
    let nueva = destino.with_extension("nueva");
    let _ = std::fs::remove_dir_all(&nueva);
    std::fs::create_dir_all(&nueva).map_err(mal)?;
    for (n, d) in archivos {
        std::fs::write(nueva.join(n), d).map_err(mal)?;
    }
    // La que había queda como una copia más, fechada: sale en «Volver a una copia».
    let copia = copias.join(format!("{:020}", nanos()));
    let habia = destino.exists();
    if habia {
        std::fs::create_dir_all(copias).map_err(mal)?;
        std::fs::rename(destino, &copia).map_err(mal)?;
    }
    if let Err(e) = std::fs::rename(&nueva, destino) {
        if habia { let _ = std::fs::rename(&copia, destino); }
        return Err(mal(e));
    }
    Ok(true)
}

/// «Traer mis partidas de PPSSPP»: {traidas, saltadas} (saltadas: en REX ya había una igual o más nueva).
#[tauri::command]
pub async fn guardadas_traer(app: AppHandle) -> R<Value> {
    aparte(move || {
        let base = if listar("psp", "PSP/SAVEDATA")?.is_some() { "PSP/SAVEDATA" } else { "SAVEDATA" };
        let carpetas = listar("psp", base)?.ok_or("No veo partidas en esa carpeta. Elige la de PPSSPP (la que tiene «PSP» dentro).")?;
        let d = datos(&app)?;
        let (mut traidas, mut saltadas) = (0, 0);
        for c in carpetas.into_iter().filter(|c| c.carpeta && ruta_buena(&c.nombre)) {
            let dir = format!("{base}/{}", c.nombre);
            let suyos: Vec<En> = listar("psp", &dir)?.unwrap_or_default().into_iter().filter(|f| !f.carpeta && ruta_buena(&f.nombre) && f.bytes <= MAX).collect();
            let fecha = suyos.iter().map(|f| f.fecha).max().unwrap_or(0);
            let archivos = suyos.iter().map(|f| Ok((f.nombre.clone(), de_la_carpeta("psp", &format!("{dir}/{}", f.nombre))?))).collect::<R<Vec<_>>>()?;
            if archivos.is_empty() { continue }
            let copia = copias_auto(&d, "psp").join(&c.nombre);
            if traer(&raiz_rex(&d, "psp").join(&c.nombre), &copia, fecha, &archivos)? { traidas += 1 } else { saltadas += 1 }
        }
        Ok(json!({ "traidas": traidas, "saltadas": saltadas }))
    })
    .await
}

fn lista_ps1(app: &AppHandle, j: &Juego) -> R<Vec<Partida>> {
    let s = sitio(app, &Juego { cual: "|".into(), ..j.clone() })?;
    let a = leer(&s)?;
    let fecha = s.propio.as_ref().and_then(|p| p.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    Ok(g::leer(Tipo::Ps1, &a)?.into_iter()
        .map(|z| Partida { cual: format!("|{}", z.nombre), titulo: z.titulo, nombre: z.nombre, bytes: z.bytes.len() as u64, fecha, protegida: false, borrada: false })
        .collect())
}

#[tauri::command]
pub async fn guardadas_lista(app: AppHandle, juego: Juego, todas: bool) -> R<Vec<Partida>> {
    aparte(move || match juego.consola.as_str() {
        "ps1" => lista_ps1(&app, &juego),
        "ps2" | "psp" => lista_con_rex(&app, &juego, todas),
        _ => Err("Todavía no sé cambiar partidas de esa consola".into()),
    })
    .await
}

/// Lo que REX tiene guardado de ese juego: la partida y sus copias (PS1 y PSP; en PS2 la tarjeta es de todos).
fn de_un_juego(datos: &Path, j: &Juego) -> (usize, Vec<PathBuf>) {
    let (id, serie) = (partidas::limpio(&j.id), alnum(&j.serie));
    match j.consola.as_str() {
        "ps1" if !id.is_empty() => {
            let d = datos.join("ps1/partidas");
            let v: Vec<PathBuf> = [d.join(format!("{id}.mcr")), d.join("copias").join(&id)].into_iter().filter(|p| p.exists()).collect();
            (v.iter().filter(|p| p.is_file()).count(), v)
        }
        // Sin una serie de verdad no se sabe de quién es la partida: no se toca ninguna.
        "psp" if serie.len() >= 8 => {
            let suyas = |r: PathBuf| -> Vec<PathBuf> {
                std::fs::read_dir(r).into_iter().flatten().flatten().filter(|d| d.path().is_dir() && del_juego(&d.file_name().to_string_lossy(), &j.serie, false)).map(|d| d.path()).collect()
            };
            let mut v = suyas(raiz_rex(datos, "psp"));
            let n = v.len();
            v.extend(suyas(copias_auto(datos, "psp")));
            (n, v)
        }
        _ => (0, vec![]),
    }
}

/// Borra las partidas de un juego guardadas dentro de REX (con `contar`, solo dice cuántas son).
#[tauri::command]
pub async fn guardadas_borrar(app: AppHandle, juego: Juego, contar: bool) -> R<usize> {
    aparte(move || {
        let (n, v) = de_un_juego(&datos(&app)?, &juego);
        if !contar {
            for p in v {
                if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) }.map_err(|e| format!("No pude borrar las partidas: {e}"))?;
            }
        }
        Ok(n)
    })
    .await
}

/* ---------------- buscar y cambiar ---------------- */

/// Lo que se veía en una copia anterior, para quedarse solo con los sitios que cambiaron así.
#[derive(Deserialize)]
pub struct Antes {
    copia: String,
    valor: f64,
}

fn buscar(hoy: &mut [u8], antes: Option<(&mut [u8], f64)>, valor: f64, tipo: u8) -> R<Value> {
    if !matches!(tipo, 0 | 1 | 2 | 4 | DECIMAL) {
        return Err("Tamaño desconocido".into());
    }
    let mut b = Buscador::default();
    if let Some((viejo, v)) = antes {
        b.buscar(&mut Ram(viejo), tipo, Pide::Igual(v))?;
    }
    let cuantos = b.buscar(&mut Ram(hoy), tipo, Pide::Igual(valor))?;
    let lista: Vec<Value> = b.ver(&mut Ram(hoy), 30)?.into_iter().map(|(d, v, t)| json!({ "d": d, "valor": v, "tipo": t })).collect();
    Ok(json!({ "cuantos": cuantos, "lista": lista }))
}

#[tauri::command]
pub async fn guardadas_buscar(app: AppHandle, juego: Juego, valor: f64, tipo: u8, antes: Option<Antes>) -> R<Value> {
    aparte(move || {
        let s = sitio(&app, &juego)?;
        let mut hoy = zona(&leer(&s)?, &s)?.bytes;
        match antes {
            None => buscar(&mut hoy, None, valor, tipo),
            Some(a) => {
                let p = ruta_copia(&s, &a.copia)?;
                let mut viejo = zona(&std::fs::read(p).map_err(|e| e.to_string())?, &s)?.bytes;
                if viejo.len() != hoy.len() {
                    return Err("Esa copia es de otra forma: busca sin ella".into());
                }
                buscar(&mut hoy, Some((&mut viejo, a.valor)), valor, tipo)
            }
        }
    })
    .await
}

/// Una ficha (las estadísticas de un jugador): 3 o más números seguidos.
#[tauri::command]
pub async fn guardadas_ficha(app: AppHandle, juego: Juego, valores: Vec<u32>) -> R<Value> {
    aparte(move || {
        if valores.len() < 3 || valores.len() > 40 {
            return Err("Escribe de 3 a 40 números de la ficha, en orden".into());
        }
        let s = sitio(&app, &juego)?;
        let mut b = zona(&leer(&s)?, &s)?.bytes;
        let l: Vec<Value> = buscar_ficha(&mut Ram(&mut b), &valores, 30)?.into_iter()
            .map(|(d, sep, tipo)| json!({ "d": d, "sep": sep, "tipo": tipo }))
            .collect();
        Ok(json!(l))
    })
    .await
}

#[derive(Deserialize)]
pub struct Cambio {
    d: u32,
    tipo: u8,
    valor: f64,
}

fn aplicar(b: &mut [u8], cambios: &[Cambio]) -> R<()> {
    for c in cambios {
        if c.tipo == SIETE {
            let x = b.get_mut(c.d as usize).ok_or("Ese sitio está fuera de la partida")?;
            *x = con_siete(c.valor, *x)?;
            continue;
        }
        if !matches!(c.tipo, 1 | 2 | 4 | DECIMAL) {
            return Err("Tamaño desconocido".into());
        }
        let n = if c.tipo == DECIMAL { 4 } else { c.tipo as usize };
        let v = a_crudo(c.valor, c.tipo)?.to_le_bytes();
        let d = c.d as usize;
        b.get_mut(d..d + n).ok_or("Ese sitio está fuera de la partida")?.copy_from_slice(&v[..n]);
    }
    Ok(())
}

#[tauri::command]
pub async fn guardadas_cambiar(app: AppHandle, juego: Juego, cambios: Vec<Cambio>) -> R<()> {
    aparte(move || {
        let s = sitio(&app, &juego)?;
        let antes = leer(&s)?;
        let mut datos = zona(&antes, &s)?.bytes;
        aplicar(&mut datos, &cambios)?;
        let nombre = if s.tipo == Tipo::Archivo { "" } else { &s.zona };
        reemplazar(&s, &antes, &g::poner(s.tipo, &antes, nombre, &datos)?)
    })
    .await
}

#[tauri::command]
pub async fn guardadas_copias(app: AppHandle, juego: Juego) -> R<Value> {
    aparte(move || Ok(json!(todas_las_copias(&sitio(&app, &juego)?).into_iter().map(|(c, f)| json!({ "copia": c, "fecha": f })).collect::<Vec<_>>()))).await
}

/// Vuelve a una copia (guardando antes la de ahora). Ojo: vuelve la tarjeta entera.
#[tauri::command]
pub async fn guardadas_volver(app: AppHandle, juego: Juego, copia: String) -> R<()> {
    aparte(move || {
        let s = sitio(&app, &juego)?;
        let ruta = ruta_copia(&s, &copia)?;
        crate::play::puede_cambiar(&juego.consola)?;
        if let (true, Some(p), Some(a)) = (copia.starts_with("auto:"), &s.propio, &s.auto) {
            return volver_carpeta(ruta.parent().ok_or("Copia rara")?, p.parent().ok_or("Partida rara")?, a);
        }
        let vieja = std::fs::read(ruta).map_err(|e| e.to_string())?;
        // Si el juego la borró, no hay nada que guardar antes.
        if let Some(p) = s.propio.as_ref().filter(|p| !p.exists()) {
            std::fs::create_dir_all(p.parent().ok_or("Partida rara")?).map_err(|e| e.to_string())?;
            return escribir(&s, &vieja);
        }
        let antes = leer(&s)?;
        reemplazar(&s, &antes, &vieja)
    })
    .await
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_las_partidas_de_ese_juego() {
        let d = std::env::temp_dir().join(format!("rex_suyas_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        for c in ["ps1/partidas/copias/FIFA", "psp/nucleo/PSP/SAVEDATA/ULUS10041DATA", "psp/nucleo/PSP/SAVEDATA/ULES00999DATA", "psp/partidas/copias/ULUS10041DATA"] {
            std::fs::create_dir_all(d.join(c)).unwrap();
        }
        std::fs::write(d.join("ps1/partidas/FIFA.mcr"), b"x").unwrap();
        std::fs::write(d.join("ps1/partidas/PES.mcr"), b"x").unwrap();
        let j = |c: &str, id: &str, s: &str| Juego { consola: c.into(), id: id.into(), serie: s.into(), cual: String::new() };
        let (n, v) = de_un_juego(&d, &j("ps1", "FIFA", ""));
        assert_eq!((n, v), (1, vec![d.join("ps1/partidas/FIFA.mcr"), d.join("ps1/partidas/copias/FIFA")]));
        let (n, v) = de_un_juego(&d, &j("psp", "x", "ULUS-10041"));
        assert_eq!((n, v), (1, vec![d.join("psp/nucleo/PSP/SAVEDATA/ULUS10041DATA"), d.join("psp/partidas/copias/ULUS10041DATA")]));
        for otro in [j("psp", "x", ""), j("psp", "x", "ULUS"), j("ps2", "x", "SLUS-20001"), j("ps1", "Otro", "")] {
            assert_eq!(de_un_juego(&d, &otro), (0, vec![]));
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn busca_comparando_y_cambia() {
        let mut viejo = vec![0u8; 4096];
        let mut hoy = viejo.clone();
        viejo[100..104].copy_from_slice(&500u32.to_le_bytes());
        hoy[100..104].copy_from_slice(&350u32.to_le_bytes());
        hoy[200..204].copy_from_slice(&350u32.to_le_bytes());
        assert_eq!(buscar(&mut hoy, None, 350.0, 0).unwrap()["cuantos"], 2);
        let r = buscar(&mut hoy, Some((&mut viejo, 500.0)), 350.0, 0).unwrap();
        assert_eq!((r["cuantos"].as_u64(), r["lista"][0]["d"].as_u64()), (Some(1), Some(100)));
        aplicar(&mut hoy, &[Cambio { d: 100, tipo: 4, valor: 999999.0 }]).unwrap();
        assert_eq!(hoy[100..104], 999999u32.to_le_bytes());
        assert!(aplicar(&mut hoy, &[Cambio { d: 4095, tipo: 4, valor: 1.0 }]).is_err());
        assert!(aplicar(&mut hoy, &[Cambio { d: 0, tipo: 1, valor: 300.0 }]).is_err());
    }

    #[test]
    fn lo_de_rex_y_traer_sin_pisar() {
        let d = std::env::temp_dir().join(format!("rex_guardadas_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let destino = raiz_rex(&d, "psp").join("ULUS10537DATA00");
        let copia = d.join("copias/ULUS10537DATA00");
        let a = |x: &str| vec![("DATA.BIN".to_string(), x.as_bytes().to_vec())];
        assert!(traer(&destino, &copia, 100, &a("uno")).unwrap());
        // La de REX (recién escrita) es más nueva: no se toca.
        assert!(!traer(&destino, &copia, 100, &a("dos")).unwrap());
        assert!(traer(&destino, &copia, u64::MAX, &a("tres")).unwrap());
        assert_eq!(std::fs::read(destino.join("DATA.BIN")).unwrap(), b"tres");
        let vieja = copia.join(&g::copias(&copia)[0].0);
        assert_eq!(std::fs::read(vieja.join("DATA.BIN")).unwrap(), b"uno");
        // Volver a esa copia guarda antes la de ahora.
        std::fs::write(destino.join("DESPUES.BIN"), "nuevo").unwrap();
        volver_carpeta(&vieja, &destino, &copia).unwrap();
        assert_eq!(std::fs::read(destino.join("DATA.BIN")).unwrap(), b"uno");
        // La carpeta se cambia entera: lo creado después no se mezcla, y queda en la copia.
        assert!(!destino.join("DESPUES.BIN").exists());
        assert!(copia.join(&g::copias(&copia)[0].0).join("DESPUES.BIN").is_file());
        assert_eq!(g::copias(&copia).len(), 2);
        volver_carpeta(&copia.join(&g::copias(&copia)[0].0), &destino, &copia).unwrap();
        // Lo que volvió trae el archivo de más; se quita para lo que sigue.
        std::fs::remove_file(destino.join("DESPUES.BIN")).unwrap();
        let j = Juego { consola: "psp".into(), id: String::new(), serie: "ULUS10537".into(), cual: String::new() };
        let copias = d.join("copias");
        let l = lista_rex(&raiz_rex(&d, "psp"), &copias, &j, false);
        assert_eq!((l.len(), l[0].cual.as_str(), l[0].borrada), (1, "rex:ULUS10537DATA00/DATA.BIN|", false));
        // El juego la borra: sigue en la lista y se puede volver a la copia.
        std::fs::remove_dir_all(&destino).unwrap();
        let l = lista_rex(&raiz_rex(&d, "psp"), &copias, &j, false);
        assert_eq!((l.len(), l[0].borrada), (1, true));
        volver_carpeta(&copia.join(&g::copias(&copia)[0].0), &destino, &copia).unwrap();
        assert!(destino.join("DATA.BIN").is_file());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn partidas_del_juego_y_rutas() {
        assert!(del_juego("BASLUS-21328FIFA", "SLUS-21328", false) && del_juego("ULUS10537DATA00", "ULUS10537", false));
        assert!(!del_juego("BASLUS-21328", "SLUS-99999", false) && !del_juego("X", "", false) && del_juego("X", "", true));
        assert!(ruta_buena("memcards/Mcd001.ps2") && !ruta_buena("../x") && !ruta_buena("a//b"));
    }
}
