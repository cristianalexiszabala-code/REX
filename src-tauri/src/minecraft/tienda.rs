//! Mods, texturas y shaders de Modrinth para Minecraft Java — CAZU — GPL-3.0-or-later
//! Los mods van a `.minecraft/rex/<versión>/mods`, sin tocar `.minecraft/mods`.
//! La red entra por el trait `Red`, para poder probar todo con respuestas de ejemplo.
use super::fabric::escribir;
use crate::historial::nucleo::copiar;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha512};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const API: &str = "https://api.modrinth.com/v2";
pub const FABRIC: &str = "https://meta.fabricmc.net/v2";
const CDN: &str = "https://cdn.modrinth.com/";
const TOPE: usize = 40;
const FABRIC_API: &str = "P7dR8mSH";
/// El botón «Más FPS».
pub const FPS: [&str; 6] = ["fabric-api", "sodium", "lithium", "ferrite-core", "entityculling", "immediatelyfast"];

pub trait Red {
    fn texto(&self, url: &str) -> Result<String, String>;
    fn bajar(&self, id: &str, nombre: &str, url: &str, destino: &Path) -> Result<(), String>;
    fn json(&self, url: &str) -> Result<Value, String> { serde_json::from_str(&self.texto(url)?).map_err(|_| "La página de mods respondió algo que no entiendo".into()) }
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Tipo { Mod, Textura, Shader }
impl Tipo {
    pub fn de(s: &str) -> Tipo { match s { "resourcepack" | "textura" => Tipo::Textura, "shader" => Tipo::Shader, _ => Tipo::Mod } }
    fn cargador(self) -> &'static str { match self { Tipo::Mod => "fabric", Tipo::Textura => "minecraft", Tipo::Shader => "iris" } }
    fn carpeta(self, mc: &Path, v: &str) -> PathBuf { match self { Tipo::Mod => mc.join("rex").join(v).join("mods"), Tipo::Textura => mc.join("resourcepacks"), Tipo::Shader => mc.join("shaderpacks") } }
}

/// Una cosa puesta por REX (una línea de rex.json).
#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Puesto {
    pub proyecto: String,
    pub tipo: Option<Tipo>,
    /// Id de la versión en Modrinth (vacío si el archivo lo trajo el jugador).
    pub version: String,
    pub numero: String,
    pub archivo: String,
    pub sha512: String,
    pub titulo: String,
    pub icono: String,
    /// Lo pidió el jugador; si no, llegó porque otro lo necesita.
    pub pedido: bool,
    pub necesita: Vec<String>,
    pub choca: Vec<String>,
    /// El archivo ya estaba antes de REX: al quitarlo no se borra.
    pub ajeno: bool,
}
impl Puesto { fn tipo(&self) -> Tipo { self.tipo.unwrap_or(Tipo::Mod) } }

/// Versiones de Java desde la 1.14 (sin versiones de prueba). Se usa también como nombre de carpeta.
pub fn version_ok(v: &str) -> bool {
    let n: Vec<_> = v.split('.').map(|x| if !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()) { x.parse::<u32>().ok() } else { None }).collect();
    (2..=3).contains(&n.len()) && n.iter().all(Option::is_some) && (n[0] >= Some(26) || (n[0] == Some(1) && n[1] >= Some(14)))
}
/// De la más nueva a la más vieja.
pub fn ordenar(v: &mut Vec<String>) {
    let k = |s: &String| s.split('.').map(|x| x.parse::<u32>().unwrap_or(0)).collect::<Vec<_>>();
    v.sort_by(|a, b| k(b).cmp(&k(a)));
    v.dedup();
}
fn id_ok(s: &str) -> bool { !s.is_empty() && s.len() <= 64 && s.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) }

/// El nombre viene de internet: solo el nombre, sin rutas, y de la clase esperada.
pub fn nombre_seguro(n: &str, tipo: Tipo) -> Result<String, String> {
    let n = n.rsplit(['/', '\\']).next().unwrap_or("").trim();
    let ext = if tipo == Tipo::Mod { ".jar" } else { ".zip" };
    if n.len() > 180 || n.starts_with('.') || n.chars().any(|c| c.is_control() || "<>:\"|?*".contains(c)) || !n.to_ascii_lowercase().ends_with(ext) {
        return Err(format!("El archivo tiene un nombre que no acepto (esperaba un {ext})"));
    }
    Ok(n.to_string())
}

/// La primera versión estable; si no hay, la más nueva.
pub fn elegir_version(lista: &Value) -> Option<&Value> {
    let l = lista.as_array()?;
    l.iter().find(|v| v["version_type"] == "release").or_else(|| l.first())
}
/// El archivo principal, o el primero.
pub fn elegir_archivo(v: &Value) -> Option<&Value> {
    let f = v["files"].as_array()?;
    f.iter().find(|a| a["primary"] == true).or_else(|| f.first())
}

fn url(base: &str, params: &[(&str, &str)]) -> Result<String, String> {
    reqwest::Url::parse_with_params(base, params).map(Into::into).map_err(|e| e.to_string())
}

/// Buscar (sin texto salen los más bajados).
pub fn buscar(red: &dyn Red, texto: &str, tipo: Tipo, v: &str, desde: u32) -> Result<Value, String> {
    let clase = match tipo { Tipo::Mod => "mod", Tipo::Textura => "resourcepack", Tipo::Shader => "shader" };
    let mut f = vec![vec![format!("project_type:{clase}")], vec![format!("versions:{v}")]];
    if tipo == Tipo::Mod { f.push(vec!["categories:fabric".into()]); }
    let u = url(&format!("{API}/search"), &[("query", texto), ("index", if texto.is_empty() { "downloads" } else { "relevance" }), ("limit", "20"), ("offset", &desde.to_string()), ("facets", &json!(f).to_string())])?;
    let r = red.json(&u)?;
    let l: Vec<Value> = r["hits"].as_array().into_iter().flatten().map(|h| json!({
        "proyecto": h["project_id"], "titulo": h["title"], "texto": h["description"], "descargas": h["downloads"], "icono": h["icon_url"],
    })).collect();
    Ok(json!({ "lista": l, "total": r["total_hits"] }))
}

/* ---------- lo puesto ---------- */
fn ficha_ruta(mc: &Path, v: &str) -> PathBuf { mc.join("rex").join(v).join("rex.json") }
pub fn leer(mc: &Path, v: &str) -> Result<Vec<Puesto>, String> {
    match fs::read(ficha_ruta(mc, v)) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(vec![]),
        Err(e) => Err(format!("No pude leer la lista de mods: {e}")),
        // Una lista dañada no se pisa: se perdería qué es de REX.
        Ok(b) => serde_json::from_slice::<Vec<Puesto>>(&b).map_err(|_| "La lista de mods de REX está dañada (rex.json)".into())
            .map(|l| l.into_iter().filter(|p| nombre_seguro(&p.archivo, p.tipo()).is_ok_and(|n| n == p.archivo)).collect()),
    }
}
fn guardar(mc: &Path, v: &str, l: &[Puesto]) -> Result<(), String> {
    let r = ficha_ruta(mc, v);
    fs::create_dir_all(r.parent().unwrap_or(mc)).map_err(|e| e.to_string())?;
    escribir(&r, &serde_json::to_vec_pretty(l).map_err(|e| e.to_string())?)
}
fn apagado(r: &Path) -> PathBuf { let mut s = r.as_os_str().to_owned(); s.push(".apagado"); s.into() }
fn ruta_de(mc: &Path, v: &str, p: &Puesto) -> PathBuf { p.tipo().carpeta(mc, v).join(&p.archivo) }
fn esta(mc: &Path, v: &str, p: &Puesto) -> bool { let r = ruta_de(mc, v, p); r.is_file() || (p.tipo() == Tipo::Mod && apagado(&r).is_file()) }

pub fn sha512(r: &Path) -> Result<String, String> {
    let mut f = fs::File::open(r).map_err(|e| e.to_string())?;
    let (mut h, mut b) = (Sha512::new(), vec![0; 65536]);
    loop { let n = f.read(&mut b).map_err(|e| e.to_string())?; if n == 0 { break; } h.update(&b[..n]); }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/* ---------- instalar ---------- */
/// Qué versión de un proyecto sirve para esa versión del juego. `fija`: la que otro pide en concreto.
fn version_de(red: &dyn Red, proyecto: &str, tipo: Tipo, v: &str, fija: Option<&str>) -> Result<Option<Value>, String> {
    if let Some(id) = fija.filter(|i| id_ok(i)) {
        let x = red.json(&format!("{API}/version/{id}"))?;
        let tiene = |k: &str, q: &str| x[k].as_array().is_some_and(|a| a.iter().any(|y| y == q));
        if tiene("game_versions", v) && tiene("loaders", tipo.cargador()) { return Ok(Some(x)); }
    }
    if !id_ok(proyecto) { return Err("Proyecto no válido".into()); }
    let u = url(&format!("{API}/project/{proyecto}/version"), &[("loaders", &json!([tipo.cargador()]).to_string()), ("game_versions", &json!([v]).to_string())])?;
    Ok(elegir_version(&red.json(&u)?).cloned())
}

#[derive(Clone)]
struct Plan { tipo: Tipo, ver: Value, fija: bool, pedido: bool }

/// Junta lo pedido y todo lo que necesita, sin repetir y con tope. No baja ni cambia nada.
/// Un proyecto pedido sin versión para este juego se salta y se devuelve en la segunda lista.
fn planear(red: &dyn Red, v: &str, pedidos: &[(String, Tipo)]) -> Result<(HashMap<String, Plan>, Vec<String>), String> {
    let mut plan: HashMap<String, Plan> = HashMap::new();
    let mut faltan = Vec::new();
    let mut cola: Vec<(String, Tipo, Option<String>, bool)> = pedidos.iter().map(|(p, t)| (p.clone(), *t, None, true)).collect();
    let mut i = 0;
    while i < cola.len() {
        let (proyecto, tipo, fija, pedido) = cola[i].clone();
        i += 1;
        if i > TOPE * 4 { return Err("Este mod pide demasiadas cosas; no lo instalé".into()); }
        if let Some(a) = plan.get_mut(&proyecto) {
            a.pedido |= pedido;
            // Solo una versión concreta, todavía no puesta, cambia lo ya elegido.
            if a.fija || fija.as_deref().is_none_or(|f| a.ver["id"] == f) { a.fija |= fija.is_some(); continue; }
        }
        let Some(ver) = version_de(red, &proyecto, tipo, v, fija.as_deref())? else {
            if pedido { faltan.push(proyecto); continue; }
            return Err(format!("Falta algo que este necesita y no existe para Minecraft {v}; no lo instalé"));
        };
        // Lo pedido puede venir por su nombre corto («sodium»): se guarda siempre por su id.
        let real = ver["project_id"].as_str().filter(|s| id_ok(s)).unwrap_or(&proyecto).to_string();
        let antes = plan.get(&real).cloned();
        if antes.as_ref().is_some_and(|a| a.fija || fija.is_none()) { if let Some(a) = plan.get_mut(&real) { a.pedido |= pedido; } continue; }
        plan.insert(real, Plan { tipo, ver: ver.clone(), fija: fija.is_some(), pedido: pedido || antes.is_some_and(|a| a.pedido) });
        if plan.len() > TOPE { return Err("Este mod pide demasiadas cosas; no lo instalé".into()); }
        for d in ver["dependencies"].as_array().into_iter().flatten().filter(|d| d["dependency_type"] == "required") {
            let vid = d["version_id"].as_str().filter(|s| id_ok(s));
            let pid = match (d["project_id"].as_str(), vid) {
                (Some(p), _) => p.to_string(),
                (None, Some(x)) => red.json(&format!("{API}/version/{x}"))?["project_id"].as_str().unwrap_or("").to_string(),
                _ => continue, // Dependencia de un archivo suelto fuera de Modrinth: no se puede seguir.
            };
            // Fabric API nueva sirve para lo que pide una vieja: no hay que bajar de versión.
            let vid = vid.filter(|_| pid != FABRIC_API);
            cola.push((pid, Tipo::Mod, vid.map(String::from), false));
        }
    }
    Ok((plan, faltan))
}

fn lista_deps(v: &Value, clase: &str) -> Vec<String> {
    v["dependencies"].as_array().into_iter().flatten().filter(|d| d["dependency_type"] == clase).filter_map(|d| d["project_id"].as_str().map(String::from)).collect()
}

pub struct Hecho { pub puestos: Vec<String>, pub faltan: Vec<String> }

/// Instala lo pedido con lo que necesite. Primero baja y comprueba todo; si algo falla, no cambia nada.
/// `actualizar`: también cambia de versión lo que ya estaba puesto.
pub fn instalar(red: &dyn Red, mc: &Path, v: &str, pedidos: &[(String, Tipo)], actualizar: bool) -> Result<Hecho, String> {
    if !version_ok(v) { return Err("Esa versión no sirve para mods".into()); }
    let mut lista = leer(mc, v)?;
    let (plan, faltan) = planear(red, v, pedidos)?;
    // ¿Alguno choca con otro?
    let puestos: HashSet<&str> = lista.iter().filter(|p| ruta_de(mc, v, p).is_file()).map(|p| p.proyecto.as_str()).collect();
    for (id, x) in &plan {
        let choca = lista_deps(&x.ver, "incompatible");
        let con = choca.iter().find(|c| puestos.contains(c.as_str()) || plan.contains_key(*c)).cloned()
            .or_else(|| lista.iter().find(|p| p.choca.contains(id) && ruta_de(mc, v, p).is_file()).map(|p| p.proyecto.clone()));
        if let Some(c) = con {
            let otro = lista.iter().find(|p| p.proyecto == c).map(|p| p.titulo.clone()).unwrap_or_else(|| "otro de los que pide".into());
            return Err(format!("No lo instalé: no se lleva bien con «{otro}». Apágalo o quítalo primero."));
        }
    }
    let tmp = mc.join("rex").join(v).join("bajando");
    fs::create_dir_all(&tmp).map_err(|e| format!("No pude crear la carpeta: {e}"))?;
    let r = (|| {
        // 1) Bajar y comprobar.
        let mut nuevos = Vec::new();
        for (id, x) in &plan {
            let viejo = lista.iter().find(|p| &p.proyecto == id).cloned();
            if let Some(p) = &viejo {
                let mismo = p.version == x.ver["id"].as_str().unwrap_or("");
                if esta(mc, v, p) && (mismo || !(actualizar || x.fija)) { continue; }
            }
            let sin = || "Ese proyecto no trae un archivo que pueda usar".to_string();
            let a = elegir_archivo(&x.ver).ok_or_else(sin)?;
            let archivo = nombre_seguro(a["filename"].as_str().ok_or_else(sin)?, x.tipo)?;
            let enlace = a["url"].as_str().filter(|u| u.starts_with(CDN)).ok_or("El archivo no viene de la página oficial de Modrinth; no lo bajé")?;
            let huella = a["hashes"]["sha512"].as_str().ok_or_else(sin)?.to_ascii_lowercase();
            if nuevos.iter().any(|(n, _, _): &(Puesto, PathBuf, Option<Puesto>)| n.archivo == archivo && n.tipo() == x.tipo) || lista.iter().any(|p| &p.proyecto != id && p.tipo() == x.tipo && p.archivo == archivo) {
                return Err(format!("Dos cosas distintas usan el nombre «{archivo}»; no lo instalé"));
            }
            let info = red.json(&format!("{API}/project/{id}")).unwrap_or_default();
            let titulo = info["title"].as_str().unwrap_or(&archivo).to_string();
            let mut p = Puesto {
                proyecto: id.clone(), tipo: Some(x.tipo), version: x.ver["id"].as_str().unwrap_or("").into(), numero: x.ver["version_number"].as_str().unwrap_or("").into(),
                archivo: archivo.clone(), sha512: huella.clone(), titulo: titulo.clone(), icono: info["icon_url"].as_str().filter(|u| u.starts_with(CDN)).unwrap_or("").into(),
                pedido: x.pedido || viejo.as_ref().is_some_and(|p| p.pedido), necesita: lista_deps(&x.ver, "required"), choca: lista_deps(&x.ver, "incompatible"), ajeno: false,
            };
            let destino = x.tipo.carpeta(mc, v).join(&archivo);
            let mio = viejo.as_ref().is_some_and(|o| o.archivo == archivo);
            if destino.is_file() && !mio {
                // Ya está el mismo archivo (puesto a mano o desde otra versión): se usa tal cual.
                if sha512(&destino)? != huella { return Err(format!("Ya tienes otro archivo llamado «{archivo}». Cámbiale el nombre o bórralo y prueba otra vez.")); }
                p.ajeno = !de_rex(mc, x.tipo, &archivo);
                nuevos.push((p, PathBuf::new(), viejo));
                continue;
            }
            let t = tmp.join(&archivo);
            red.bajar(&format!("mc-{id}"), &titulo, enlace, &t)?;
            if sha512(&t)? != huella { return Err(format!("«{titulo}» llegó dañado o cambiado y lo borré. Prueba otra vez.")); }
            nuevos.push((p, t, viejo));
        }
        // 2) Poner cada cosa en su sitio.
        let mut hechos = Vec::new();
        for (p, t, viejo) in nuevos {
            let destino = ruta_de(mc, v, &p);
            let estaba_apagado = viejo.as_ref().is_some_and(|o| o.tipo() == Tipo::Mod && apagado(&ruta_de(mc, v, o)).is_file());
            if !t.as_os_str().is_empty() {
                fs::create_dir_all(p.tipo().carpeta(mc, v)).map_err(|e| e.to_string())?;
                fs::rename(&t, &destino).map_err(|e| format!("No pude poner «{}». ¿Está Minecraft abierto? ({e})", p.titulo))?;
            }
            if let Some(o) = viejo.filter(|o| !o.ajeno) {
                let r = ruta_de(mc, v, &o);
                let _ = fs::remove_file(apagado(&r));
                if o.archivo != p.archivo && !usado_en_otra(mc, v, &o) { cambiar_textura(mc, &o.archivo, Some(&p.archivo)); let _ = fs::remove_file(r); }
            }
            if estaba_apagado { let _ = fs::rename(&destino, apagado(&destino)); }
            hechos.push(p.titulo.clone());
            lista.retain(|o| o.proyecto != p.proyecto);
            lista.push(p);
            guardar(mc, v, &lista)?;
        }
        for p in lista.iter_mut() { if plan.get(&p.proyecto).is_some_and(|x| x.pedido) { p.pedido = true; } }
        guardar(mc, v, &lista)?;
        // Lo que se acaba de pedir queda encendido, con lo que necesita.
        for id in plan.keys() { encender_mod(mc, v, &lista, id)?; }
        Ok(hechos)
    })();
    let _ = fs::remove_dir_all(&tmp);
    Ok(Hecho { puestos: r?, faltan })
}

fn versiones_rex(mc: &Path) -> Vec<String> { fs::read_dir(mc.join("rex")).into_iter().flatten().flatten().filter_map(|e| e.file_name().into_string().ok()).filter(|v| version_ok(v)).collect() }
fn de_rex(mc: &Path, t: Tipo, archivo: &str) -> bool { versiones_rex(mc).iter().any(|v| leer(mc, v).unwrap_or_default().iter().any(|p| p.tipo() == t && p.archivo == archivo && !p.ajeno)) }
/// Las texturas y shaders se comparten entre versiones: no borrar lo que otra sigue usando.
fn usado_en_otra(mc: &Path, v: &str, p: &Puesto) -> bool {
    p.tipo() != Tipo::Mod && versiones_rex(mc).iter().filter(|o| *o != v).any(|o| leer(mc, o).unwrap_or_default().iter().any(|q| q.tipo() == p.tipo() && q.archivo == p.archivo))
}

/// Enciende un mod y los que necesita.
fn encender_mod(mc: &Path, v: &str, lista: &[Puesto], id: &str) -> Result<(), String> {
    let (mut cola, mut vistos) = (vec![id.to_string()], HashSet::new());
    while let Some(id) = cola.pop() {
        if !vistos.insert(id.clone()) { continue; }
        let Some(p) = lista.iter().find(|p| p.proyecto == id) else { continue };
        cola.extend(p.necesita.clone());
        let r = ruta_de(mc, v, p);
        if p.tipo() == Tipo::Mod && !r.is_file() && apagado(&r).is_file() { fs::rename(apagado(&r), r).map_err(|e| format!("No pude encender «{}». ¿Está Minecraft abierto? ({e})", p.titulo))?; }
    }
    Ok(())
}

/* ---------- options.txt (texturas encendidas) ---------- */
fn texturas_de(opciones: &str) -> Vec<String> { opciones.lines().find_map(|l| l.strip_prefix("resourcePacks:")).and_then(|j| serde_json::from_str(j).ok()).unwrap_or_default() }
/// Devuelve options.txt con esa textura puesta (la última, que manda) o quitada; lo demás queda igual.
pub fn opciones_textura(opciones: &str, archivo: &str, si: bool) -> String {
    let nombre = format!("file/{archivo}");
    let mut l = texturas_de(opciones);
    l.retain(|x| x != &nombre);
    if si { if l.is_empty() { l.push("vanilla".into()); } l.push(nombre); }
    let nueva = format!("resourcePacks:{}", serde_json::to_string(&l).unwrap_or_default());
    let fin = if opciones.contains("\r\n") { "\r\n" } else { "\n" };
    let mut hay = false;
    let mut v: Vec<&str> = opciones.lines().map(|x| if x.starts_with("resourcePacks:") { hay = true; nueva.as_str() } else { x }).collect();
    if !hay { v.push(&nueva); }
    v.join(fin) + fin
}
fn escribir_opciones(mc: &Path, t: &str) -> Result<(), String> {
    let r = mc.join("options.txt");
    copiar(&r)?;
    escribir(&r, t.as_bytes())
}
/// Quita (o cambia por otra) una textura encendida, si lo estaba.
fn cambiar_textura(mc: &Path, viejo: &str, nuevo: Option<&str>) {
    let Ok(t) = fs::read_to_string(mc.join("options.txt")) else { return };
    if !texturas_de(&t).contains(&format!("file/{viejo}")) { return; }
    let mut n = opciones_textura(&t, viejo, false);
    if let Some(x) = nuevo { n = opciones_textura(&n, x, true); }
    let _ = escribir_opciones(mc, &n);
}

/* ---------- lista, encender, quitar ---------- */
#[derive(Serialize)]
pub struct Fila {
    proyecto: String, tipo: Tipo, titulo: String, icono: String, numero: String,
    /// None: los shaders se eligen dentro del juego.
    activo: Option<bool>,
    falta: bool, propio: bool, de_internet: bool,
    lo_usan: Vec<String>,
    /// Lo que quedaría sin uso si se quita esto.
    sobran: Vec<String>,
}

/// Lo que llegó solo por `id` y nadie más necesita.
fn sobran(lista: &[Puesto], id: &str) -> Vec<String> {
    let mut fuera: HashSet<&str> = HashSet::from([id]);
    loop {
        let suyas: HashSet<&str> = lista.iter().filter(|p| fuera.contains(p.proyecto.as_str())).flat_map(|p| p.necesita.iter().map(String::as_str)).collect();
        let Some(p) = lista.iter().find(|p| !p.pedido && suyas.contains(p.proyecto.as_str()) && !fuera.contains(p.proyecto.as_str())
            && !lista.iter().any(|o| !fuera.contains(o.proyecto.as_str()) && o.necesita.contains(&p.proyecto))) else { break };
        fuera.insert(&p.proyecto);
    }
    lista.iter().filter(|p| p.proyecto != id && fuera.contains(p.proyecto.as_str())).map(|p| p.proyecto.clone()).collect()
}

pub fn filas(mc: &Path, v: &str) -> Result<Vec<Fila>, String> {
    let lista = leer(mc, v)?;
    let encendidas = texturas_de(&fs::read_to_string(mc.join("options.txt")).unwrap_or_default());
    let titulo = |id: &String| lista.iter().find(|p| &p.proyecto == id).map(|p| p.titulo.clone()).unwrap_or_default();
    Ok(lista.iter().map(|p| Fila {
        proyecto: p.proyecto.clone(), tipo: p.tipo(), titulo: p.titulo.clone(), icono: p.icono.clone(), numero: p.numero.clone(),
        activo: match p.tipo() { Tipo::Mod => Some(ruta_de(mc, v, p).is_file()), Tipo::Textura => Some(encendidas.contains(&format!("file/{}", p.archivo))), Tipo::Shader => None },
        falta: !esta(mc, v, p), propio: p.pedido, de_internet: !p.version.is_empty(),
        lo_usan: lista.iter().filter(|o| o.necesita.contains(&p.proyecto) && ruta_de(mc, v, o).is_file()).map(|o| o.titulo.clone()).collect(),
        sobran: sobran(&lista, &p.proyecto).iter().map(titulo).collect(),
    }).collect())
}

/// `jugando`: hay un Minecraft Java en marcha. Devuelve un mensaje si el jugador tiene que hacer algo.
pub fn encender(mc: &Path, v: &str, id: &str, si: bool, jugando: bool) -> Result<Option<String>, String> {
    let lista = leer(mc, v)?;
    let p = lista.iter().find(|p| p.proyecto == id).ok_or("Eso ya no está en la lista")?;
    if jugando { return Err("Cierra Minecraft y prueba otra vez.".into()); }
    let r = ruta_de(mc, v, p);
    match p.tipo() {
        Tipo::Mod if si => encender_mod(mc, v, &lista, id)?,
        Tipo::Mod => if r.is_file() { fs::rename(&r, apagado(&r)).map_err(|e| format!("No pude apagarlo: {e}"))?; },
        Tipo::Textura => {
            let Ok(t) = fs::read_to_string(mc.join("options.txt")) else { return Ok(Some("Abre Minecraft y elígela en Opciones > Paquetes de recursos.".into())) };
            escribir_opciones(mc, &opciones_textura(&t, &p.archivo, si))?;
        }
        Tipo::Shader => return Ok(Some("Los shaders se eligen dentro del juego: pulsa la tecla O.".into())),
    }
    Ok(None)
}

pub fn quitar(mc: &Path, v: &str, id: &str, con_sobrantes: bool, jugando: bool) -> Result<(), String> {
    let mut lista = leer(mc, v)?;
    if jugando { return Err("Cierra Minecraft y prueba otra vez.".into()); }
    let mut fuera = vec![id.to_string()];
    if con_sobrantes { fuera.extend(sobran(&lista, id)); }
    for id in fuera {
        let Some(p) = lista.iter().find(|p| p.proyecto == id).cloned() else { continue };
        if !p.ajeno && !usado_en_otra(mc, v, &p) {
            let r = ruta_de(mc, v, &p);
            if p.tipo() == Tipo::Textura { cambiar_textura(mc, &p.archivo, None); }
            for f in [apagado(&r), r] {
                if f.is_file() { fs::remove_file(&f).map_err(|e| format!("No pude quitar «{}». ¿Está Minecraft abierto? ({e})", p.titulo))?; }
            }
        }
        lista.retain(|o| o.proyecto != id);
        guardar(mc, v, &lista)?;
    }
    Ok(())
}

/* ---------- un archivo que el jugador ya bajó ---------- */
pub fn reconocer(ruta: &Path) -> Result<Tipo, String> {
    let f = fs::File::open(ruta).map_err(|e| format!("No pude abrir ese archivo: {e}"))?;
    let z = zip::ZipArchive::new(f).map_err(|_| "Ese archivo no es un mod, textura ni shader de Minecraft Java")?;
    let n: Vec<&str> = z.file_names().collect();
    let hay = |x: &str| n.contains(&x);
    if hay("fabric.mod.json") { return Ok(Tipo::Mod); }
    if hay("META-INF/mods.toml") || hay("META-INF/neoforge.mods.toml") || hay("mcmod.info") { return Err("Ese mod es para Forge o NeoForge. REX usa Fabric: busca la versión «Fabric» del mismo mod.".into()); }
    if n.iter().any(|x| x.starts_with("shaders/")) { return Ok(Tipo::Shader); }
    if hay("pack.mcmeta") { return Ok(Tipo::Textura); }
    Err("No reconozco ese archivo. Si es un .zip con carpetas dentro, sácalo y elige el de adentro.".into())
}

pub fn agregar_archivo(mc: &Path, v: &str, ruta: &Path) -> Result<String, String> {
    if !version_ok(v) { return Err("Esa versión no sirve para mods".into()); }
    let tipo = reconocer(ruta)?;
    let archivo = nombre_seguro(&ruta.file_name().unwrap_or_default().to_string_lossy(), tipo)?;
    let mut lista = leer(mc, v)?;
    let huella = sha512(ruta)?;
    let destino = tipo.carpeta(mc, v).join(&archivo);
    let mut ajeno = false;
    if destino.is_file() {
        if sha512(&destino)? != huella { return Err(format!("Ya tienes otro archivo llamado «{archivo}».")); }
        ajeno = !de_rex(mc, tipo, &archivo);
    } else {
        fs::create_dir_all(tipo.carpeta(mc, v)).map_err(|e| e.to_string())?;
        fs::copy(ruta, &destino).map_err(|e| format!("No pude copiarlo: {e}"))?;
    }
    if lista.iter().any(|p| p.tipo() == tipo && p.archivo == archivo) { return Ok(archivo); }
    let titulo = archivo.rsplit_once('.').map_or(archivo.as_str(), |x| x.0).to_string();
    lista.push(Puesto { proyecto: format!("archivo:{archivo}"), tipo: Some(tipo), archivo, sha512: huella, titulo: titulo.clone(), pedido: true, ajeno, ..Default::default() });
    guardar(mc, v, &lista)?;
    Ok(titulo)
}

/// Lo que el jugador pidió y vino de Modrinth: se actualiza todo junto, para respetar qué versión exige cada uno.
pub fn para_actualizar(mc: &Path, v: &str) -> Result<Vec<(String, Tipo)>, String> {
    Ok(leer(mc, v)?.iter().filter(|p| !p.version.is_empty() && p.pedido).map(|p| (p.proyecto.clone(), p.tipo())).collect())
}
