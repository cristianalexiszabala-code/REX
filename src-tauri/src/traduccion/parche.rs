//! Parches de traducción para compartir (v0.41) — CAZU
//! Junta lo que la traducción cambió en el juego (cada motor lo deja en un sitio) y se lo pasa a
//! rex-parche-nucleo, que hace el .exe genérico o el .rexparche. También pone y quita parches de otros.
use super::{ajuste, godot, juego_de, memoria::Memoria, novelas, plugins_texto, reaplicar, respaldo_de, rpgviejo, ruta_huellas, ruta_memoria, textos_unicos, unity, wolf, Control, Juego};
use rex_parche_nucleo::{contenedor, crear::{self, Cambio, Receta}, instalar, segura, Datos, Plugin};
use serde::Serialize;
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager};

type R<T> = Result<T, String>;
const GENERICO: &str = "rex-parche.exe";

fn rel(raiz: &Path, p: &Path) -> String { p.strip_prefix(raiz).unwrap_or(p).to_string_lossy().replace('\\', "/") }

/// Todos los archivos de una carpeta (rutas relativas con «/»), sin copias viejas.
fn todos(base: &Path) -> Vec<String> {
    let (mut v, mut pila) = (Vec::new(), vec![base.to_path_buf()]);
    while let Some(d) = pila.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { pila.push(p); } else if !p.extension().is_some_and(|x| x.eq_ignore_ascii_case("bak") || x.eq_ignore_ascii_case("rextmp")) { v.push(rel(base, &p)); }
        }
    }
    v.sort();
    v
}

/// Archivos de una copia original (`copia`) frente a los del juego (`vivo`).
fn desde_copia(raiz: &Path, copia: &Path, vivo: &Path) -> Vec<Cambio> {
    todos(copia).into_iter().filter(|n| n != super::LISTA).filter_map(|n| {
        let nuevo = vivo.join(&n);
        nuevo.is_file().then(|| Cambio { ruta: rel(raiz, &nuevo), nuevo, original: Some(copia.join(&n)), base: None })
    }).collect()
}
fn nuevo(raiz: &Path, r: &str) -> Option<Cambio> {
    let p = raiz.join(r);
    p.is_file().then(|| Cambio { ruta: r.into(), nuevo: p, original: None, base: None })
}

/// Lo que la traducción de REX cambió en este juego. `tmp`: para los archivos que hay que retocar.
fn receta(j: &Juego, carpeta: &Path, tmp: &Path) -> R<(PathBuf, Receta)> {
    let mut r = Receta::default();
    let mut raiz = carpeta.to_path_buf();
    match j {
        Juego::Rpg(data) => {
            // Si eligió www/ o data/, el parche se hace desde la carpeta del juego igual.
            let padre = data.parent().unwrap_or(carpeta);
            raiz = if padre.file_name().is_some_and(|n| n.eq_ignore_ascii_case("www")) { padre.parent().unwrap_or(padre) } else { padre }.to_path_buf();
            r.cambios = desde_copia(&raiz, &respaldo_de(data), data);
            r.parcial = true;
            let js = rel(&raiz, &padre.join("js"));
            if let Some(c) = nuevo(&raiz, &format!("{js}/plugins/{}.js", ajuste::AJUSTE)) {
                r.cambios.push(c);
                r.plugin = Some(Plugin { ruta: format!("{js}/plugins.js"), nombre: ajuste::AJUSTE.into(), entrada: ajuste::entrada(), textos: plugins_texto::leer_anotado(data) });
            }
        }
        Juego::Alice(a) => {
            raiz = a.raiz.clone();
            r.cambios = todos(&a.respaldo()).into_iter().filter_map(|n| {
                let vivo = n.strip_suffix(".original")?.to_string();
                Some(Cambio { nuevo: raiz.join(&vivo), ruta: vivo, original: Some(a.respaldo().join(&n)), base: None })
            }).filter(|c| c.nuevo.is_file()).collect();
        }
        Juego::Viejo(v) => {
            raiz = v.raiz.clone();
            r.cambios = desde_copia(&raiz, &raiz.join(rpgviejo::CARPETA_RESPALDO), &v.data);
            r.parcial = true;
        }
        Juego::RenPy(p) => {
            raiz = p.game.parent().unwrap_or(carpeta).to_path_buf();
            let g = rel(&raiz, &p.game);
            r.cambios = ["zzz_rex_traductor.rpy", "rex_traduccion.json"].iter().filter_map(|n| nuevo(&raiz, &format!("{g}/{n}"))).collect();
            if r.cambios.len() < 2 { r.cambios.clear(); }
            // Los crea el propio lector al jugar; el .rpyc seguiría traduciendo aunque se borre el .rpy.
            r.restos = ["zzz_rex_traductor.rpyc", "rex_textos.json", "rex_pantallas.txt"].iter().map(|n| format!("{g}/{n}")).collect();
        }
        Juego::Novela(n) => novela(n, &raiz, tmp, &mut r),
        Juego::Wolf(w) => {
            raiz = w.raiz.clone();
            let res = raiz.join(wolf::CARPETA_RESPALDO);
            r.cambios = desde_copia(&raiz, &res.join(wolf::SUB), &raiz);
            r.parcial = true;
            let emp = res.join(wolf::EMPACADO);
            let paquetes: Vec<(String, PathBuf)> = todos(&emp).into_iter().filter(|n| n.to_lowercase().ends_with(".wolf")).map(|n| (n.clone(), emp.join(n))).collect();
            if !paquetes.is_empty() {
                let creadas = fs::read_to_string(emp.join("creadas.txt")).unwrap_or_default().lines().filter(|l| !l.is_empty()).map(|l| l.replace('\\', "/")).collect();
                let exe = tmp.join("UberWolfCli.exe");
                super::escribir_seguro(&exe, wolf::bajar_uberwolf()?).map_err(|e| e.to_string())?;
                r.wolf = Some((paquetes, creadas, exe));
                r.parcial = false;
            }
        }
        Juego::Unity(u) => { raiz = u.raiz.clone(); de_unity(&raiz, tmp, &mut r)?; }
        Juego::Godot(g) => { raiz = g.raiz.clone(); r.cambios = g.para_parche(tmp)?; r.restos = vec![godot::TEXTOS.into()]; }
    }
    if let Some(p) = rex_parche_nucleo::empaquetado::original(&raiz) {
        r.paquete = Some(p);
        r.parcial = false;
    }
    if r.cambios.is_empty() {
        return Err("Este juego todavía no tiene una traducción de REX puesta. Primero pulsa «Traducir» y luego «Aplicar al juego».".into());
    }
    Ok((raiz, r))
}

fn novela(n: &novelas::Juego, raiz: &Path, tmp: &Path, r: &mut Receta) {
    use novelas::{Tyrano, KRKR, MARCA, PUESTO, RESPALDO, SUELTA};
    match n {
        novelas::Juego::Tyrano(Tyrano::Carpeta { scenario, juego }) => {
            r.cambios = desde_copia(raiz, &juego.join(RESPALDO).join("scenario"), scenario);
            r.parcial = true;
        }
        novelas::Juego::Tyrano(Tyrano::Nw(nw)) => {
            let o = nw.with_file_name(RESPALDO).join("package.nw");
            if o.is_file() { r.cambios.push(Cambio { ruta: rel(raiz, nw), nuevo: nw.clone(), original: Some(o), base: None }); }
        }
        novelas::Juego::Tyrano(Tyrano::Asar(a)) => {
            // resources/app sale entera de app.asar: el parche dice de dónde copiar, sin llevar el juego dentro.
            let app = a.with_file_name("app");
            if !app.join(MARCA).is_file() { return; }
            let suelto = a.with_file_name("app.asar.unpacked");
            for n in todos(&app) {
                // El corrector de frases (F8) no va en el parche.
                if n.rsplit('/').next().is_some_and(|f| f.starts_with("REX_Corre")) { continue; }
                let u = suelto.join(&n);
                let de = if u.is_file() { u } else { a.clone() };
                let mut nuevo = app.join(&n);
                if n == "index.html" {
                    if let Ok(t) = fs::read_to_string(&nuevo) {
                        let limpio = tmp.join("index.html");
                        if t.contains(super::corregir::TYRANO_LINEA) && fs::write(&limpio, super::corregir::sin_linea(&t)).is_ok() { nuevo = limpio; }
                    }
                }
                r.cambios.push(Cambio { ruta: rel(raiz, &app.join(&n)), nuevo, original: None, base: Some((rel(raiz, &de), de)) });
            }
        }
        novelas::Juego::Kirikiri(k) => {
            let marca = fs::read_to_string(k.juego.join(MARCA)).unwrap_or_default();
            let nombre = marca.lines().next().unwrap_or("").trim();
            if nombre.to_lowercase().ends_with(".xp3") { r.cambios.extend(nuevo(raiz, nombre)); }
            let copias = k.juego.join(RESPALDO).join(KRKR);
            // Los guiones extraídos jugando no están en el PC de los demás: van enteros.
            for s in todos(&copias.join(SUELTA)) { r.cambios.extend(nuevo(raiz, &format!("{SUELTA}/{s}"))); }
            if !r.cambios.is_empty() && fs::read_to_string(copias.join(PUESTO)).unwrap_or_default().lines().any(|l| l == "version.dll") {
                r.cambios.extend(nuevo(raiz, "version.dll"));
            }
        }
    }
}

/// Unity: BepInEx + XUnity + los textos. En el PC de los demás no hay REX, así que XUnity solo lee el archivo.
fn de_unity(raiz: &Path, tmp: &Path, r: &mut Receta) -> R<()> {
    let v: serde_json::Value = fs::read_to_string(raiz.join(unity::LISTA)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let lista = |q: &str| v[q].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect::<Vec<_>>();
    let mut rutas: HashSet<String> = lista("archivos").into_iter().chain(lista("respaldos")).collect();
    let textos: Vec<String> = todos(&raiz.join("BepInEx/Translation")).into_iter().filter(|n| n.to_lowercase().ends_with(".txt")).map(|n| format!("BepInEx/Translation/{n}")).collect();
    if !textos.iter().any(|t| fs::metadata(raiz.join(t)).is_ok_and(|m| m.len() > 0)) { return Ok(()); }
    rutas.extend(textos);
    rutas.insert(unity::CONFIG.into());
    // Si BepInEx ya estaba antes de REX, también hace falta en el otro PC.
    for c in ["BepInEx/core", "dotnet"] { rutas.extend(todos(&raiz.join(c)).into_iter().map(|n| format!("{c}/{n}"))); }
    for n in ["winhttp.dll", "doorstop_config.ini", ".doorstop_version"] { rutas.insert(n.into()); }
    let mut rutas: Vec<String> = rutas.into_iter().filter(|n| { let b = n.to_lowercase(); !b.ends_with(".log") && !b.ends_with("changelog.txt") }).collect();
    rutas.sort();
    for n in &rutas {
        let Some(mut c) = nuevo(raiz, n) else { continue };
        if n == unity::CONFIG {
            let t = unity::config_sin_rex(&fs::read_to_string(&c.nuevo).map_err(|e| e.to_string())?);
            c.nuevo = tmp.join("AutoTranslatorConfig.ini");
            fs::write(&c.nuevo, t).map_err(|e| e.to_string())?;
        }
        r.cambios.push(c);
    }
    // Lo que BepInEx genera al jugar.
    r.restos = ["BepInEx/", "dotnet/"].map(String::from).to_vec();
    Ok(())
}

/// «gemini:gemini-2.5-flash» → «Gemini (gemini-2.5-flash)».
pub(super) fn bonito(p: &str) -> Option<String> {
    let (tipo, modelo) = p.split_once(':').unwrap_or((p, ""));
    let n = match tipo {
        "" | "glosario" | "x" => return None,
        "compartida" => return Some(format!("Traducción de {modelo}")),
        "manual" => "Corregida a mano",
        "ollama" => "Ollama", "openai" => "IA compatible con OpenAI", "mistral" => "Mistral", "cerebras" => "Cerebras", "openrouter" => "OpenRouter",
        "azure" => "Azure", "deepl" => "DeepL", "google" => "Google", "libre" => "LibreTranslate", "local" => "REX sin IA",
        "catalogo" => "Traducción importada", "unity-vivo" => "REX en vivo", t => t,
    };
    // El modelo ya dice de quién es (gemini-…, deepseek-…): sobra el «compatible».
    Some(if modelo.is_empty() { n.into() } else if tipo == "openai" { modelo.into() } else { format!("{n} ({modelo})") })
}

pub(super) fn motor(j: &Juego) -> String {
    match j {
        Juego::Rpg(d) => if d.parent().is_some_and(|p| p.join("js").join("rmmz_core.js").is_file()) { "RPG Maker MZ" } else { "RPG Maker MV" },
        Juego::Alice(_) => "AliceSoft System 4",
        Juego::Viejo(v) => rpgviejo::nombre(v.motor),
        Juego::RenPy(_) => "Ren'Py",
        Juego::Novela(n) => n.motor(),
        Juego::Wolf(_) => "Wolf RPG Editor",
        Juego::Godot(g) => if g.version == 3 { "Godot 3" } else { "Godot 4" },
        Juego::Unity(u) => if u.il2cpp { "Unity (IL2CPP)" } else { "Unity (Mono)" },
    }.into()
}

struct Tmp(PathBuf);
impl Tmp {
    fn nuevo() -> R<Self> {
        let d = std::env::temp_dir().join(format!("rex_parche_{}_{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)));
        fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        Ok(Tmp(d))
    }
}
impl Drop for Tmp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

fn generico(app: &AppHandle) -> Option<PathBuf> {
    [std::env::current_exe().ok().map(|e| e.with_file_name(GENERICO)), app.path().resource_dir().ok().map(|d| d.join(GENERICO))].into_iter().flatten().find(|p| p.is_file())
}

pub(super) fn libre(app: &AppHandle) -> R<()> {
    if app.state::<Control>().corriendo.load(Ordering::SeqCst) { return Err("Espera a que termine (o cancela) la traducción".into()); }
    Ok(())
}
pub(super) async fn aparte<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

#[derive(Serialize)]
pub struct Propuesta {
    datos: Datos,
    archivos: usize,
    /// Este REX trae el programa genérico (en Linux y Mac solo sale el .rexparche).
    exe: bool,
}

/// Si hay frases corregidas jugando que aún no están en los datos, se aplica primero (si no, el parche saldría sin ellas).
async fn con_correcciones(app: &AppHandle, carpeta: &str, origen: &str, destino: &str) -> R<()> {
    if super::corregir::archivo(Path::new(carpeta)).is_none() { return Ok(()); }
    let (o, d) = reaplicar::huella(&ruta_huellas(app)?, carpeta).map(|h| (h.origen, h.destino)).unwrap_or((origen.into(), destino.into()));
    super::traduccion_aplicar(app.clone(), carpeta.into(), o, d).await.map(|_| ())
}

/// Rellena la ficha con lo que REX ya sabe, para que el usuario solo la revise.
#[tauri::command]
pub async fn parche_preparar(app: AppHandle, carpeta: String, origen: String, destino: String) -> R<Propuesta> {
    libre(&app)?;
    con_correcciones(&app, &carpeta, &origen, &destino).await?;
    let (mem, huellas, exe) = (ruta_memoria(&app)?, ruta_huellas(&app)?, generico(&app).is_some());
    aparte(move || {
        let tmp = Tmp::nuevo()?;
        let j = juego_de(&carpeta)?;
        let (raiz, r) = receta(&j, Path::new(&carpeta), &tmp.0)?;
        // Los idiomas con que se aplicó, no los que estén elegidos ahora.
        let (origen, destino) = reaplicar::huella(&huellas, &carpeta).map(|h| (h.origen, h.destino)).unwrap_or((origen, destino));
        let m = Memoria::abrir(&mem)?;
        let (mut quien, mut n): (BTreeMap<String, usize>, u64) = Default::default();
        for t in textos_unicos(&j, &origen).unwrap_or_default() {
            if let Some(p) = m.quien(&origen, &destino, &t) { n += 1; if let Some(b) = bonito(&p) { *quien.entry(b).or_default() += 1; } }
        }
        let mut quien: Vec<(String, usize)> = quien.into_iter().collect();
        quien.sort_by_key(|x| std::cmp::Reverse(x.1));
        let datos = Datos {
            version_juego: crate::version_juego::leer(&raiz).map(|v| v.version).unwrap_or_default(),
            motor: motor(&j), origen, destino, textos: n,
            herramienta: quien.into_iter().take(2).map(|x| x.0).collect::<Vec<_>>().join(" + "),
            version_parche: "1.0".into(),
            ..Default::default()
        };
        Ok(Propuesta { datos, archivos: r.cambios.len(), exe })
    }).await
}

#[derive(Serialize)]
pub struct Hecho { ruta: String, bytes: u64, archivos: usize }

/// Crea el parche en `salida` (.exe o .rexparche). Con `original`, compara dos carpetas
/// (`original` y `carpeta`, ya traducida) y sirve para traducciones que no hizo REX.
#[tauri::command]
pub async fn parche_crear(app: AppHandle, carpeta: String, original: Option<String>, datos: Datos, salida: String) -> R<Hecho> {
    libre(&app)?;
    let salida = PathBuf::from(salida);
    let exe = salida.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe"));
    let gen = if exe { Some(generico(&app).ok_or("Este REX no trae el programa del parche. Guárdalo como .rexparche.")?) } else { None };
    if original.is_none() { con_correcciones(&app, &carpeta, &datos.origen, &datos.destino).await?; }
    aparte(move || {
        let tmp = Tmp::nuevo()?;
        let c = PathBuf::from(&carpeta);
        let (raiz, mut r) = match &original {
            Some(o) => {
                let o = PathBuf::from(o);
                let (a, b) = (fs::canonicalize(&o).map_err(|e| e.to_string())?, fs::canonicalize(&c).map_err(|e| e.to_string())?);
                if a.starts_with(&b) || b.starts_with(&a) { return Err("Elige dos carpetas distintas: la del juego original y la del traducido.".into()); }
                let cambios = crear::entre_carpetas(&o, &c).map_err(|e| e.to_string())?;
                (o, Receta { cambios, ..Default::default() })
            }
            None => receta(&juego_de(&carpeta)?, &c, &tmp.0)?,
        };
        let limpio = |t: String, n: usize| t.trim().chars().filter(|c| *c == '\n' || !c.is_control()).take(n).collect::<String>();
        r.datos = Datos {
            juego: limpio(datos.juego, 120), version_juego: limpio(datos.version_juego, 60), motor: limpio(datos.motor, 60), herramienta: limpio(datos.herramienta, 120), autor: limpio(datos.autor, 60),
            version_parche: limpio(datos.version_parche, 30), notas: limpio(datos.notas, 1500), contacto: limpio(datos.contacto, 200), origen: limpio(datos.origen, 12), destino: limpio(datos.destino, 12),
            textos: datos.textos, fecha: crate::biblioteca::ahora(), rex: env!("CARGO_PKG_VERSION").into(),
        };
        if r.datos.juego.is_empty() { return Err("Escribe el nombre del juego.".into()); }
        let raro = r.cambios.iter().find(|c| !segura(&c.ruta)).map(|c| c.ruta.clone());
        if let Some(x) = raro { return Err(format!("El juego tiene un archivo con un nombre que no puede ir en un parche: {x}")); }
        // El .exe del juego se guarda para reconocerlo, salvo que la traducción lo cambie.
        let propios: HashSet<String> = r.cambios.iter().filter(|c| c.original.is_none() && c.base.is_none()).map(|c| c.ruta.clone()).collect();
        r.anclas = crear::anclas(&raiz, &propios);
        // Con todo en un solo .exe, el que tienen los demás es el original, no el que dejó REX.
        if let Some((n, p)) = &r.paquete { r.anclas.iter_mut().filter(|a| a.0 == *n).for_each(|a| a.1 = p.clone()); }
        let (f, bytes) = crear::crear(r, gen.as_deref(), &salida, &|n, t| { if n % 50 == 0 || n == t { let _ = app.emit("parche-avance", (n, t)); } }).map_err(|e| e.to_string())?;
        Ok(Hecho { ruta: salida.to_string_lossy().into_owned(), bytes, archivos: f.archivos.len() })
    }).await
}

#[derive(Serialize)]
pub struct Abierto { datos: Datos, programas: bool, archivos: usize, revision: Option<instalar::Revision> }

/// Lee un parche (.exe o .rexparche) y, si hay carpeta, mira si encaja con ese juego.
#[tauri::command]
pub async fn parche_abrir(ruta: String, carpeta: Option<String>) -> R<Abierto> {
    aparte(move || {
        let p = contenedor::abrir(Path::new(&ruta)).map_err(|e| e.to_string())?;
        let revision = carpeta.map(|c| {
            let c = instalar::buscar(&p.ficha, Path::new(&c));
            instalar::recuperar(&c)?;
            instalar::comprobar(&p.ficha, &c, &|_, _| {})
        }).transpose().map_err(|e| e.to_string())?;
        Ok(Abierto { datos: p.ficha.datos.clone(), programas: p.ficha.trae_programas(), archivos: p.ficha.archivos.len(), revision })
    }).await
}

#[tauri::command]
pub async fn parche_aplicar(app: AppHandle, ruta: String, carpeta: String, parcial: bool) -> R<usize> {
    libre(&app)?;
    aparte(move || {
        let p = contenedor::abrir(Path::new(&ruta)).map_err(|e| e.to_string())?;
        instalar::aplicar(&p, Path::new(&carpeta), parcial, &|n, t| { if n % 50 == 0 || n == t { let _ = app.emit("parche-avance", (n, t)); } }).map_err(|e| e.to_string())
    }).await
}

/// Quita un parche. Devuelve cuántos archivos dejó como están porque cambiaron después.
#[tauri::command]
pub async fn parche_quitar(app: AppHandle, carpeta: String) -> R<usize> {
    libre(&app)?;
    aparte(move || instalar::quitar(Path::new(&carpeta)).map(|v| v.len()).map_err(|e| e.to_string())).await
}

#[cfg(test)]
#[path = "parche_pruebas.rs"]
mod pruebas;
