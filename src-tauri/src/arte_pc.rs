//! Portada, fondo y logo de cada juego de la biblioteca. Orden: lo que puso la persona, lo que trae el
//! juego, lo que Steam ya guardó en el PC y, si se deja, Steam y VNDB por internet (solo se manda el nombre).
//! La portada vive en biblioteca.json; el fondo y el logo, en arte/<id>/ para no cargar la lista con ellos.
//! Firmado: CAZU
use crate::arte_titulo;
use crate::biblioteca::{self, Estado, Juego};
use crate::sinopsis_red::{huella, para_buscar};
use crate::traduccion::escribir_seguro;
use base64::Engine;
use object::read::pe::{ImageNtHeaders, PeFile, ResourceDirectory, ResourceDirectoryEntryData, ResourceDirectoryTable};
use object::LittleEndian as LE;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager, State};

type R<T> = Result<T, String>;
const TOPE: usize = 10 << 20;
/// La portada va dentro de biblioteca.json: más que esto la haría pesada (la página además la achica).
const TOPE_PORTADA: usize = 3 << 20;

/// De dónde salió cada imagen: juego | steam | vndb | gog | dlsite | mia | quitada | "" (no hay).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Marca {
    portada: String,
    fondo: String,
    logo: String,
    /// Cuándo se buscó en el disco (0 = nunca) y si ya se miró en internet.
    buscado: u64,
    internet: bool,
    /// Sube con cada cambio, para que la página no enseñe la vieja.
    v: u64,
}

#[derive(Serialize)]
pub struct Resultado {
    juego: Juego,
    arte: Marca,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Img {
    mini: String,
    grande: String,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct Opcion {
    nombre: String,
    sitio: &'static str,
    portadas: Vec<Img>,
    fondos: Vec<Img>,
    logos: Vec<Img>,
}

/// Una imagen encontrada y de dónde salió.
type Hallada = Option<(Vec<u8>, String)>;

#[derive(Default)]
struct Halladas {
    portada: Hallada,
    fondo: Hallada,
    logo: Hallada,
}

/* ---------------- guardado ---------------- */

static GUARDA: Mutex<()> = Mutex::new(());

fn base(app: &AppHandle) -> R<PathBuf> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("arte"))
}

fn marcas(b: &Path) -> BTreeMap<String, Marca> {
    fs::read(b.join("arte.json")).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
}

fn guardar_marcas(b: &Path, m: &BTreeMap<String, Marca>) -> R<()> {
    fs::create_dir_all(b).map_err(|e| e.to_string())?;
    escribir_seguro(&b.join("arte.json"), serde_json::to_vec(m).map_err(|e| e.to_string())?).map_err(|e| format!("No pude guardar la imagen: {e}"))
}

fn ruta(b: &Path, id: &str, tipo: &str) -> R<PathBuf> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) || !matches!(tipo, "fondo" | "logo") {
        return Err("Imagen no válida".into());
    }
    Ok(b.join(id).join(tipo))
}

fn guardar_imagen(b: &Path, id: &str, tipo: &str, datos: &[u8]) -> R<()> {
    let p = ruta(b, id, tipo)?;
    fs::create_dir_all(p.parent().unwrap()).map_err(|e| e.to_string())?;
    escribir_seguro(&p, datos).map_err(|e| format!("No pude guardar la imagen: {e}"))
}

/// Al quitar un juego de la biblioteca.
pub fn olvidar(app: &AppHandle, id: &str) {
    let Ok(b) = base(app) else { return };
    let _g = GUARDA.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = marcas(&b);
    if m.remove(id).is_some() {
        let _ = guardar_marcas(&b, &m);
    }
    if let Ok(p) = ruta(&b, id, "fondo") {
        let _ = fs::remove_dir_all(p.parent().unwrap());
    }
}

fn medida(b: &[u8]) -> Option<(usize, usize)> {
    imagesize::blob_size(b).ok().map(|t| (t.width, t.height))
}

/// Solo imágenes que la página sabe abrir (nada de SVG: puede traer programa).
fn tipo_de(b: &[u8]) -> Option<&'static str> {
    Some(match b {
        [0x89, b'P', b'N', b'G', ..] => "png",
        [0xFF, 0xD8, 0xFF, ..] => "jpeg",
        [b'G', b'I', b'F', b'8', ..] => "gif",
        [b'B', b'M', ..] => "bmp",
        [0, 0, 1, 0, ..] => "x-icon",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "webp",
        _ => return None,
    })
}

fn a_url(b: &[u8]) -> Option<String> {
    Some(format!("data:image/{};base64,{}", tipo_de(b)?, base64::engine::general_purpose::STANDARD.encode(b)))
}

fn de_url(d: &str) -> R<Vec<u8>> {
    let (cab, cuerpo) = d.split_once(";base64,").ok_or("Eso no es una imagen")?;
    if !cab.starts_with("data:image/") || cuerpo.len() > TOPE * 4 / 3 + 4 {
        return Err("La imagen no sirve o es muy grande".into());
    }
    let b = base64::engine::general_purpose::STANDARD.decode(cuerpo).map_err(|_| "La imagen está dañada")?;
    tipo_de(&b).ok_or("Ese tipo de imagen no sirve: usa PNG, JPG, WebP o GIF")?;
    Ok(b)
}

/// Un ícono suelto hace de portada solo si no hay nada mejor.
fn es_icono(portada: &str) -> bool {
    de_url(portada).ok().and_then(|b| medida(&b)).is_some_and(|(w, h)| w.max(h) <= 256)
}

/* ---------------- en el disco ---------------- */

/// El motor como lo llama `arte_titulo`; None: ahí no hay pantalla de título que sacar.
fn motor_titulo(motor: &str) -> Option<&'static str> {
    const M: &[(&str, &str)] = &[
        ("RPG Maker MZ", "rpgmaker-mz"), ("RPG Maker MV", "rpgmaker-mv"), ("RPG Maker VX Ace", "rpgmaker-vxace"), ("RPG Maker VX", "rpgmaker-vx"),
        ("RPG Maker XP", "rpgmaker-xp"), ("RPG Maker 2000", "rpgmaker-2k"), ("Ren'Py", "renpy"), ("KiriKiri", "kirikiri"),
        ("Tyrano", "html"), ("HTML", "html"), ("NW.js", "html"), ("Electron", "html"), ("Wolf RPG", "html"), ("GameMaker", "html"),
    ];
    M.iter().find(|(n, _)| motor.starts_with(n)).map(|x| x.1)
}

/// La pantalla de título, mirando también una carpeta más adentro (muchos .zip traen una).
fn titulo(carpeta: &Path, motor: &str) -> Option<Vec<u8>> {
    let m = motor_titulo(motor)?;
    if matches!(m, "html" | "kirikiri") {
        return arte_titulo::titulo(carpeta, carpeta, m);
    }
    let mut raices = vec![carpeta.to_path_buf()];
    let mut dentro: Vec<PathBuf> = fs::read_dir(carpeta).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    dentro.sort();
    raices.extend(dentro);
    raices.iter().find_map(|r| match m {
        "rpgmaker-mv" | "rpgmaker-mz" => [r.join("www"), r.clone()].iter().find_map(|w| arte_titulo::titulo(r, w, m)),
        // Sin game/ no es la raíz de un Ren'Py, y buscar por nombre en cada carpeta sería lento.
        "renpy" => r.join("game").is_dir().then(|| arte_titulo::titulo(r, r, m))?,
        _ => arte_titulo::titulo(r, r, m),
    })
}

/// El ícono del juego: el .png que trae o el de su .exe.
fn icono(carpeta: &Path, exe: Option<&str>) -> Option<Vec<u8>> {
    let suelto = ["www/icon/icon.png", "icon/icon.png", "game/gui/window_icon.png", "tyrano/images/system/icon.png", "icon.png"]
        .iter()
        .find_map(|r| fs::read(carpeta.join(r)).ok().filter(|b| b.len() < TOPE && medida(b).is_some_and(|(w, _)| w >= 32)));
    suelto.or_else(|| icono_exe(Path::new(exe?)))
}

fn icono_exe(exe: &Path) -> Option<Vec<u8>> {
    let cache = object::ReadCache::new(fs::File::open(exe).ok()?);
    match object::FileKind::parse(&cache).ok()? {
        object::FileKind::Pe32 => icono_pe::<object::pe::ImageNtHeaders32>(&cache),
        object::FileKind::Pe64 => icono_pe::<object::pe::ImageNtHeaders64>(&cache),
        _ => None,
    }
}

/// Lo que cuelga de un tipo de recurso (y de un id, si se pide).
fn rama<'a>(dir: ResourceDirectory<'a>, tipo: u16, id: Option<u16>) -> Option<&'a object::pe::ImageResourceDataEntry> {
    let tabla = |t: &ResourceDirectoryTable<'a>, id: Option<u16>| {
        t.entries.iter().find(|e| id.is_none() || e.name_or_id().id() == id).and_then(|e| e.data(dir).ok())
    };
    let mut d = tabla(&dir.root().ok()?, Some(tipo))?;
    let mut pide = id;
    for _ in 0..3 {
        match d {
            ResourceDirectoryEntryData::Data(x) => return Some(x),
            ResourceDirectoryEntryData::Table(t) => d = tabla(&t, pide.take())?,
        }
    }
    None
}

/// El dibujo más grande del primer grupo de íconos (el que enseña Windows), como un .ico de uno solo.
fn icono_pe<Pe: ImageNtHeaders>(cache: &object::ReadCache<fs::File>) -> Option<Vec<u8>> {
    let pe = PeFile::<Pe, _>::parse(cache).ok()?;
    let sec = pe.section_table();
    let dir = pe.data_directories().resource_directory(cache, &sec).ok()??;
    let leer = |e: &object::pe::ImageResourceDataEntry| {
        let b = sec.pe_data_at(cache, e.offset_to_data.get(LE))?;
        b.get(..e.size.get(LE) as usize)
    };
    let grupo = leer(rama(dir, 14, None)?)?;
    let lado = |b: u8| if b == 0 { 256 } else { b as u32 };
    // Cada ficha: ancho, alto, colores, 0, planos, bits, tamaño (4) e id (2).
    let mejor = grupo.get(6..)?.chunks_exact(14).max_by_key(|f| (lado(f[0]), u16::from_le_bytes([f[6], f[7]])))?;
    if lado(mejor[0]) < 32 {
        return None;
    }
    let datos = leer(rama(dir, 3, Some(u16::from_le_bytes([mejor[12], mejor[13]])))?)?;
    // Los de 256 suelen venir en PNG: así, tal cual, se ven en cualquier parte.
    if datos.starts_with(b"\x89PNG") {
        return Some(datos.to_vec());
    }
    let mut r = vec![0, 0, 1, 0, 1, 0];
    r.extend(&mejor[..8]);
    r.extend((datos.len() as u32).to_le_bytes());
    r.extend(22u32.to_le_bytes());
    r.extend(datos);
    Some(r)
}

fn de_steam(raices: &[PathBuf], appid: &str, nombres: &[&str]) -> Option<Vec<u8>> {
    let p = raices.iter().find_map(|r| crate::tiendas::steam_cache(r, appid, nombres))?;
    fs::read(p).ok().filter(|b| b.len() < TOPE && tipo_de(b).is_some())
}

/// Lo que hay sin salir del PC. El ícono del juego va aparte: solo si no hay un logo de verdad.
fn en_disco(j: &Juego, appid: Option<&str>, raices: &[PathBuf]) -> Halladas {
    let carpeta = Path::new(&j.carpeta);
    let suyo = |b: Vec<u8>| (b, "juego".to_string());
    let steam = |n: &[&str]| de_steam(raices, appid?, n).map(|b| (b, "steam".to_string()));
    let titulo = titulo(carpeta, j.motor.as_deref().unwrap_or("")).map(suyo);
    let con_cubierta = ["cover.png", "cover.jpg"].iter().any(|n| carpeta.join(n).is_file());
    Halladas {
        portada: steam(&["library_600x900_2x.jpg", "library_600x900.jpg"]).or_else(|| titulo.clone().filter(|t| !con_cubierta && t.0.len() <= TOPE_PORTADA)),
        fondo: steam(&["library_hero.jpg"]).or(titulo),
        logo: steam(&["logo.png"]),
    }
}

/* ---------------- en internet ---------------- */

const CDN: &str = "https://shared.akamai.steamstatic.com/store_item_assets/";

/// Nombres de carpeta que no dicen qué juego es: buscarlos daría la imagen de otro.
fn generico(n: &str) -> bool {
    let h = huella(n);
    h.chars().count() < 3 || matches!(h.as_str(), "game" | "juego" | "www" | "app" | "demo" | "test" | "build" | "release" | "windows" | "windowsnoeditor" | "win64" | "win32" | "nuevacarpeta" | "newfolder" | "rpgmaker" | "project" | "bin" | "data")
}

fn cliente() -> R<reqwest::Client> {
    reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(6))
        .timeout(Duration::from_secs(15))
        // Steam a veces manda de un servidor suyo a otro; fuera de sus sitios no se sigue.
        .redirect(reqwest::redirect::Policy::custom(|a| if a.previous().len() < 4 && sitio_ok(a.url().as_str()).is_some() { a.follow() } else { a.stop() }))
        .user_agent(concat!("REX/", env!("CARGO_PKG_VERSION")))
        .build()
        .map_err(|e| e.to_string())
}

async fn pedir(r: reqwest::RequestBuilder) -> R<Value> {
    r.send().await.and_then(|r| r.error_for_status()).map_err(|e| e.without_url().to_string())?.json().await.map_err(|e| e.without_url().to_string())
}

/// Solo se baja de los sitios donde se busca.
fn sitio_ok(url: &str) -> Option<&'static str> {
    let u = reqwest::Url::parse(url).ok().filter(|u| u.scheme() == "https")?;
    match u.host_str()? {
        "t.vndb.org" => Some("vndb"),
        h if h.ends_with(".steamstatic.com") => Some("steam"),
        _ => None,
    }
}

/// Ok(None): esa dirección no tiene imagen. Err: falló la conexión.
async fn bajar(c: &reqwest::Client, url: &str) -> R<Option<(Vec<u8>, String)>> {
    let sitio = sitio_ok(url).ok_or("REX solo baja imágenes de Steam y VNDB")?;
    let mut r = c.get(url).send().await.map_err(|e| e.without_url().to_string())?;
    if r.status().is_server_error() || r.status().as_u16() == 429 {
        return Err(format!("respondió {}", r.status()));
    }
    if !r.status().is_success() {
        return Ok(None);
    }
    let mut b = Vec::new();
    while let Some(t) = r.chunk().await.map_err(|e| e.without_url().to_string())? {
        b.extend_from_slice(&t);
        if b.len() > TOPE {
            return Ok(None);
        }
    }
    Ok((tipo_de(&b).is_some() && medida(&b).is_some()).then(|| (b, sitio.to_string())))
}

async fn la_primera(c: &reqwest::Client, l: &[Img], tope: usize) -> R<Hallada> {
    for i in l.iter().take(5) {
        if let Some(x) = bajar(c, &i.grande).await?.filter(|x| x.0.len() <= tope) {
            return Ok(Some(x));
        }
    }
    Ok(None)
}

fn igual(u: String) -> Img {
    Img { mini: u.clone(), grande: u }
}

/// Las imágenes de un juego de Steam. `item`: su ficha nueva (los juegos recientes traen un código en la
/// dirección); `d`: la de siempre, con capturas. Las direcciones clásicas van detrás, por si falta alguna.
fn opcion_steam(id: &str, nombre: &str, item: &Value, d: &Value) -> Opcion {
    let a = &item["assets"];
    let u = |k: &str| {
        let (f, n) = (a["asset_url_format"].as_str()?, a[k].as_str()?);
        Some(format!("{CDN}{}", f.replace("${FILENAME}", n)))
    };
    let vieja = |n: &str| format!("{CDN}steam/apps/{id}/{n}");
    let chica = u("library_capsule").unwrap_or_else(|| vieja("library_600x900.jpg"));
    let mut portadas = vec![Img { grande: u("library_capsule_2x").unwrap_or_else(|| vieja("library_600x900_2x.jpg")), mini: chica.clone() }, igual(chica)];
    portadas.extend(d["header_image"].as_str().map(|x| igual(x.into())));
    let hero = u("library_hero").unwrap_or_else(|| vieja("library_hero.jpg"));
    let mut fondos = vec![Img { grande: u("library_hero_2x").unwrap_or_else(|| hero.clone()), mini: hero }];
    fondos.extend(d["screenshots"].as_array().into_iter().flatten().take(8).filter_map(|s| {
        Some(Img { mini: s["path_thumbnail"].as_str()?.into(), grande: s["path_full"].as_str()?.into() })
    }));
    let logos = vec![igual(u("logo_2x").or_else(|| u("logo")).unwrap_or_else(|| vieja("logo.png")))];
    Opcion { nombre: nombre.into(), sitio: "Steam", portadas, fondos, logos }
}

async fn detalles(c: &reqwest::Client, id: &str) -> R<Value> {
    let mut v = pedir(c.get("https://store.steampowered.com/api/appdetails").query(&[("appids", id), ("l", "english"), ("cc", "US")])).await?;
    Ok(v[id]["data"].take())
}

async fn fichas(c: &reqwest::Client, ids: &[String]) -> Vec<Value> {
    let q = json!({ "ids": ids.iter().filter_map(|i| i.parse::<u64>().ok()).map(|i| json!({ "appid": i })).collect::<Vec<_>>(),
        "context": { "language": "english", "country_code": "US" }, "data_request": { "include_assets": true } });
    // Si falla quedan las direcciones clásicas.
    pedir(c.get("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/").query(&[("input_json", q.to_string())]))
        .await
        .ok()
        .and_then(|v| v["response"]["store_items"].as_array().cloned())
        .unwrap_or_default()
}

async fn steam(c: &reqwest::Client, juegos: Vec<(String, String)>) -> R<Vec<Opcion>> {
    let ids: Vec<String> = juegos.iter().map(|x| x.0.clone()).collect();
    let fichas = fichas(c, &ids).await;
    let mut r = vec![];
    for (id, nombre) in juegos {
        let d = detalles(c, &id).await?;
        let nada = Value::Null;
        let item = fichas.iter().find(|f| f["appid"].as_u64().is_some_and(|n| n.to_string() == id)).unwrap_or(&nada);
        r.push(opcion_steam(&id, d["name"].as_str().unwrap_or(&nombre), item, &d));
    }
    Ok(r)
}

async fn en_steam(c: &reqwest::Client, n: &str) -> R<Vec<(String, String)>> {
    let v = pedir(c.get("https://store.steampowered.com/api/storesearch/").query(&[("term", n), ("l", "english"), ("cc", "US")])).await?;
    Ok(v["items"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| Some((x["id"].as_u64()?.to_string(), x["name"].as_str()?.to_string())))
        .filter(|(_, n)| !["soundtrack", "artbook", "art book", "wallpaper"].iter().any(|p| n.to_lowercase().contains(p)))
        .collect())
}

/// `justo`: solo el del mismo nombre y sin nada subido de tono (se pone sola, sin que nadie la elija).
fn opciones_vndb(v: &Value, n: &str, justo: bool) -> Vec<Opcion> {
    let tope = if justo { 0.5 } else { 1.0 };
    let img = |x: &Value| {
        let apta = ["sexual", "violence"].iter().all(|k| x[k].as_f64().unwrap_or(9.0) <= tope);
        apta.then(|| Some(Img { mini: x["thumbnail"].as_str()?.into(), grande: x["url"].as_str()?.into() }))?
    };
    v["results"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|x| {
            let nombres = [&x["title"], &x["alttitle"]].into_iter().chain(x["titles"].as_array().into_iter().flatten().map(|t| &t["title"])).chain(x["aliases"].as_array().into_iter().flatten());
            !justo || nombres.filter_map(Value::as_str).any(|t| huella(t) == huella(n))
        })
        .map(|x| Opcion {
            nombre: x["title"].as_str().unwrap_or("").into(),
            sitio: "VNDB",
            portadas: img(&x["image"]).into_iter().collect(),
            fondos: x["screenshots"].as_array().into_iter().flatten().filter_map(img).take(8).collect(),
            logos: vec![],
        })
        .filter(|o| !o.portadas.is_empty() || !o.fondos.is_empty())
        .collect()
}

async fn en_vndb(c: &reqwest::Client, n: &str, justo: bool) -> R<Vec<Opcion>> {
    let q = json!({ "filters": ["search", "=", n], "sort": "searchrank", "results": 6,
        "fields": "title,alttitle,titles.title,aliases,image{url,thumbnail,sexual,violence},screenshots{url,thumbnail,sexual,violence}" });
    Ok(opciones_vndb(&pedir(c.post("https://api.vndb.org/kana/vn").json(&q)).await?, n, justo))
}

/// Lo que falte, del juego de Steam que ya se sabe que es o del que se llame exactamente igual.
/// Lo segundo: si se pudo mirar en todo (si no, otro día se vuelve a intentar).
async fn en_red(nombre: &str, appid: Option<String>, portada: bool, fondo: bool, logo: bool) -> R<(Halladas, bool)> {
    let (c, n, mut h) = (cliente()?, para_buscar(nombre), Halladas::default());
    let mut todo = true;
    let quien = match appid {
        Some(i) => Some((i, nombre.to_string())),
        None if generico(&n) => return Ok((h, true)),
        None => match en_steam(&c, &n).await {
            Ok(l) => l.into_iter().find(|x| huella(&x.1) == huella(&n)),
            Err(_) => { todo = false; None }
        },
    };
    let ops = match quien {
        Some(q) => steam(&c, vec![q]).await?,
        None if generico(&n) => vec![],
        None => en_vndb(&c, &n, true).await?,
    };
    if let Some(o) = ops.first() {
        for (falta, lista, tope, donde) in [(portada, &o.portadas, TOPE_PORTADA, &mut h.portada), (fondo, &o.fondos, TOPE, &mut h.fondo), (logo, &o.logos, TOPE, &mut h.logo)] {
            if falta {
                match la_primera(&c, lista, tope).await {
                    Ok(x) => *donde = x,
                    Err(_) => todo = false,
                }
            }
        }
    }
    Ok((h, todo))
}

/* ---------------- órdenes de la página ---------------- */

fn el_juego(app: &AppHandle, id: &str) -> R<Juego> {
    let e = app.state::<Estado>();
    let _g = e.0.lock().unwrap_or_else(|e| e.into_inner());
    biblioteca::leer(app)?.into_iter().find(|j| j.id == id).ok_or_else(|| "Ese juego ya no está en la biblioteca".into())
}

fn la_marca(app: &AppHandle, j: &Juego) -> R<Marca> {
    let b = base(app)?;
    let _g = GUARDA.lock().unwrap_or_else(|e| e.into_inner());
    Ok(con_portada(marcas(&b).remove(&j.id).unwrap_or_default(), j))
}

/// La portada también se cambia desde el Taller: manda lo que diga la biblioteca.
fn con_portada(mut m: Marca, j: &Juego) -> Marca {
    if j.portada_propia {
        m.portada = "mia".into();
    } else if m.portada == "mia" {
        m.portada.clear();
    }
    m
}

/// Cambia el juego y su marca a la vez.
fn cambiar(app: &AppHandle, id: &str, f: impl FnOnce(&Path, &mut Juego, &mut Marca) -> R<()>) -> R<Resultado> {
    let (e, b) = (app.state::<Estado>(), base(app)?);
    let _g = e.0.lock().unwrap_or_else(|e| e.into_inner());
    let _a = GUARDA.lock().unwrap_or_else(|e| e.into_inner());
    let (mut juegos, mut todas) = (biblioteca::leer(app)?, marcas(&b));
    let j = juegos.iter_mut().find(|j| j.id == id).ok_or("Ese juego ya no está en la biblioteca")?;
    let mut m = con_portada(todas.remove(id).unwrap_or_default(), j);
    let antes = (j.portada.clone(), j.portada_propia);
    f(&b, j, &mut m)?;
    m.v += 1;
    let juego = j.clone();
    if antes != (juego.portada.clone(), juego.portada_propia) {
        biblioteca::escribir(app, &juegos)?;
    }
    todas.insert(id.into(), m.clone());
    guardar_marcas(&b, &todas)?;
    Ok(Resultado { juego, arte: m })
}

/// Pone lo encontrado donde sigue faltando: mientras se buscaba, la persona pudo poner lo suyo.
fn aplicar(b: &Path, j: &mut Juego, m: &mut Marca, h: Halladas) -> R<()> {
    if let Some((datos, de)) = h.portada.filter(|_| m.portada.is_empty()) {
        if let Some(u) = a_url(&datos) {
            j.portada = Some(u);
            m.portada = de;
        }
    }
    if let Some((datos, de)) = h.fondo.filter(|_| m.fondo.is_empty()) {
        guardar_imagen(b, &j.id, "fondo", &datos)?;
        m.fondo = de;
    }
    // El logo de verdad reemplaza al ícono.
    if let Some((datos, de)) = h.logo.filter(|_| matches!(m.logo.as_str(), "" | "juego")) {
        guardar_imagen(b, &j.id, "logo", &datos)?;
        m.logo = de;
    }
    Ok(())
}

async fn auto(app: AppHandle, id: String, internet: bool) -> R<Resultado> {
    let j = el_juego(&app, &id)?;
    let mut m = la_marca(&app, &j)?;
    let k = j.clone();
    let (ficha, disco, dibujo) = tauri::async_runtime::spawn_blocking(move || {
        let ficha = k.ficha.clone().filter(|f| !f.tienda.is_empty()).or_else(|| crate::identificar::detectar(Path::new(&k.carpeta), k.tienda.as_deref()));
        let appid = appid_de(ficha.as_ref());
        (ficha, en_disco(&k, appid.as_deref(), &crate::tiendas::steam_raices()), icono(Path::new(&k.carpeta), k.exe.as_deref()))
    })
    .await
    .map_err(|e| e.to_string())?;
    let appid = appid_de(ficha.as_ref());
    let de_tienda = ficha.filter(|f| f.revisado > 0 && !f.tienda.is_empty()).map(|f| if f.tienda == "rockstar" { "steam".into() } else { f.tienda });
    let mut r = cambiar(&app, &id, |b, j, m| {
        // La portada que ya bajó de su tienda se queda.
        let buena = j.portada.as_deref().is_some_and(|p| !es_icono(p));
        if let Some(t) = de_tienda.filter(|_| m.portada.is_empty() && buena) {
            m.portada = t;
        }
        let hay = !m.logo.is_empty();
        aplicar(b, j, m, disco)?;
        if m.portada.is_empty() && buena {
            m.portada = "juego".into();
        }
        if let Some(d) = dibujo.filter(|_| m.logo.is_empty() && !hay) {
            guardar_imagen(b, &j.id, "logo", &d)?;
            m.logo = "juego".into();
        }
        m.buscado = biblioteca::ahora();
        Ok(())
    })?;
    m = r.arte.clone();
    let faltan = (m.portada.is_empty(), m.fondo.is_empty(), matches!(m.logo.as_str(), "" | "juego"));
    if internet && !m.internet && (faltan.0 || faltan.1 || faltan.2) {
        let nombre = j.ficha.as_ref().and_then(|f| f.nombre.clone()).unwrap_or(j.nombre);
        // Sin conexión se queda lo del disco y otro día se vuelve a intentar.
        if let Ok((h, todo)) = en_red(&nombre, appid, faltan.0, faltan.1, faltan.2).await {
            r = cambiar(&app, &id, |b, j, m| {
                aplicar(b, j, m, h)?;
                m.internet = todo;
                Ok(())
            })?;
        }
    }
    Ok(r)
}

fn appid_de(f: Option<&crate::identificar::Ficha>) -> Option<String> {
    let f = f?;
    match f.tienda.as_str() {
        "steam" => Some(f.id.clone()),
        "rockstar" => crate::rockstar::steam_de(&f.id).map(Into::into),
        _ => None,
    }
    .filter(|i: &String| !i.is_empty() && i.chars().all(|c| c.is_ascii_digit()))
}

#[tauri::command(async)]
pub fn arte_lista(app: AppHandle, estado: State<Estado>) -> R<BTreeMap<String, Marca>> {
    let b = base(&app)?;
    let juegos = {
        let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
        biblioteca::leer(&app)?
    };
    let _a = GUARDA.lock().unwrap_or_else(|e| e.into_inner());
    let mut m = marcas(&b);
    Ok(juegos.iter().map(|j| (j.id.clone(), con_portada(m.remove(&j.id).unwrap_or_default(), j))).collect())
}

#[tauri::command(async)]
pub fn arte_leer(app: AppHandle, id: String, tipo: String) -> R<tauri::ipc::Response> {
    fs::read(ruta(&base(&app)?, &id, &tipo)?).map(tauri::ipc::Response::new).map_err(|_| "Ese juego no tiene esa imagen".into())
}

#[tauri::command]
pub async fn arte_auto(app: AppHandle, id: String, internet: bool) -> R<Resultado> {
    auto(app, id, internet).await
}

/// Lo que hay en Steam y VNDB con ese nombre, para elegir.
#[tauri::command]
pub async fn arte_opciones(app: AppHandle, id: String, nombre: String) -> R<Vec<Opcion>> {
    let n = para_buscar(&nombre.chars().take(120).collect::<String>());
    if n.is_empty() {
        return Err("Escribe el nombre del juego".into());
    }
    let c = cliente()?;
    let suyo = appid_de(el_juego(&app, &id)?.ficha.as_ref());
    let por_steam = async {
        let mut l = en_steam(&c, &n).await?;
        if let Some(i) = suyo {
            // El que ya se sabe que es, primero.
            l.retain(|x| x.0 != i);
            l.insert(0, (i, n.clone()));
        }
        l.truncate(5);
        steam(&c, l).await
    };
    let (a, b) = tokio::join!(por_steam, en_vndb(&c, &n, false));
    match (a, b) {
        (Err(e), Err(_)) => Err(format!("No pude buscar imágenes en internet: {e}")),
        (a, b) => Ok(a.unwrap_or_default().into_iter().chain(b.unwrap_or_default()).collect()),
    }
}

/// Pone una imagen (de la persona o de `arte_opciones`), la quita o, sin nada, vuelve a la automática.
#[tauri::command]
pub async fn arte_poner(app: AppHandle, id: String, tipo: String, datos: Option<String>, url: Option<String>, quitar: Option<bool>, internet: Option<bool>) -> R<Resultado> {
    if !matches!(tipo.as_str(), "portada" | "fondo" | "logo") {
        return Err("Imagen no válida".into());
    }
    let nueva = match (datos, url) {
        (Some(d), _) => Some(de_url(&d)?),
        (_, Some(u)) => Some(bajar(&cliente()?, &u).await.map_err(|e| format!("No pude bajar la imagen: {e}"))?.ok_or("Esa imagen ya no está en su sitio")?.0),
        _ => None,
    };
    let quitar = quitar == Some(true);
    let volver = nueva.is_none() && !quitar;
    let r = cambiar(&app, &id, |b, j, m| {
        let de = if nueva.is_some() { "mia" } else if quitar { "quitada" } else { "" };
        if tipo == "portada" {
            j.portada = nueva.as_deref().and_then(a_url);
            // Quitada a propósito también es una elección: que nada la vuelva a poner.
            j.portada_propia = !volver;
            m.portada = de.into();
        } else {
            match &nueva {
                Some(n) => guardar_imagen(b, &id, &tipo, n)?,
                None => { let _ = fs::remove_file(ruta(b, &id, &tipo)?); }
            }
            *(if tipo == "fondo" { &mut m.fondo } else { &mut m.logo }) = de.into();
        }
        if volver {
            m.internet = false;
        }
        Ok(())
    })?;
    if volver {
        if tipo == "portada" {
            // La de siempre (cubierta, título o ícono), por si no aparece otra mejor.
            let carpeta = r.juego.carpeta.clone();
            let p = tauri::async_runtime::spawn_blocking(move || biblioteca::buscar_portada(Path::new(&carpeta))).await.map_err(|e| e.to_string())?;
            cambiar(&app, &id, |_, j, _| { if j.portada.is_none() { j.portada = p } Ok(()) })?;
        }
        return auto(app, id, internet == Some(true)).await;
    }
    Ok(r)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut b = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        b.extend(w.to_be_bytes());
        b.extend(h.to_be_bytes());
        b.extend([8, 6, 0, 0, 0, 0, 0, 0, 0]);
        b
    }
    fn carpeta(n: &str, archivos: &[(&str, Vec<u8>)]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_arte_pc_{}_{n}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        for (r, b) in archivos {
            fs::create_dir_all(d.join(r).parent().unwrap()).unwrap();
            fs::write(d.join(r), b).unwrap();
        }
        d
    }

    #[test]
    fn titulo_en_www_y_una_carpeta_adentro() {
        let t = png(816, 624);
        let sis = br#"{"title1Name":"Castillo"}"#.to_vec();
        let d = carpeta("mv", &[("Mi juego/www/data/System.json", sis), ("Mi juego/www/img/titles1/Castillo.png", t.clone())]);
        assert_eq!(titulo(&d, "RPG Maker MV"), Some(t.clone()));
        assert!(titulo(&d, "Unity (Mono)").is_none() && titulo(&d, "Ren'Py").is_none());
        let _ = fs::remove_dir_all(&d);
        let d = carpeta("rp", &[("game/gui/main_menu.png", t.clone())]);
        assert_eq!(titulo(&d, "Ren'Py"), Some(t));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn no_pisa_lo_de_la_persona() {
        let d = carpeta("aplicar", &[]);
        let mut j: Juego = serde_json::from_value(json!({ "id": "a1", "nombre": "X", "carpeta": "", "agregado": 0, "minutos_jugados": 0, "favorito": false, "acelerador": "normal", "portada": "mia", "portada_propia": true })).unwrap();
        let todo = || Halladas { portada: Some((png(600, 900), "steam".into())), fondo: Some((png(1920, 620), "steam".into())), logo: Some((png(640, 360), "steam".into())) };
        let mut m = con_portada(Marca { fondo: "quitada".into(), logo: "juego".into(), ..Default::default() }, &j);
        aplicar(&d, &mut j, &mut m, todo()).unwrap();
        assert_eq!((j.portada.as_deref(), m.portada.as_str(), m.fondo.as_str(), m.logo.as_str()), (Some("mia"), "mia", "quitada", "steam"));
        assert!(!ruta(&d, "a1", "fondo").unwrap().exists() && ruta(&d, "a1", "logo").unwrap().exists());
        j.portada_propia = false;
        let mut m = con_portada(m, &j);
        aplicar(&d, &mut j, &mut m, todo()).unwrap();
        assert!(j.portada.unwrap().starts_with("data:image/png;base64,") && m.portada == "steam");
        assert!(ruta(&d, "../x", "fondo").is_err() && ruta(&d, "a1", "../../x").is_err());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn solo_imagenes_y_solo_de_sus_sitios() {
        assert!(de_url("data:image/svg+xml;base64,PHN2Zz4=").is_err() && de_url("data:text/html;base64,AAAA").is_err());
        assert_eq!(de_url(&a_url(&png(1, 1)).unwrap()).unwrap(), png(1, 1));
        assert!(es_icono(&a_url(&png(256, 256)).unwrap()) && !es_icono(&a_url(&png(600, 900)).unwrap()));
        assert_eq!((sitio_ok("https://shared.akamai.steamstatic.com/a.jpg"), sitio_ok("https://t.vndb.org/cv/1.jpg")), (Some("steam"), Some("vndb")));
        for malo in ["http://t.vndb.org/a.jpg", "https://malosteamstatic.com/a.jpg", "https://t.vndb.org.malo.com/a.jpg", "https://localhost/a.jpg", "file:///c:/a.jpg"] {
            assert!(sitio_ok(malo).is_none(), "{malo}");
        }
        assert!(generico("Game") && generico("Nueva carpeta") && !generico("Portal 2"));
    }

    #[test]
    fn direcciones_de_steam_y_vndb() {
        let item = json!({ "appid": 7, "assets": { "asset_url_format": "steam/apps/7/${FILENAME}?t=9", "library_capsule": "abc/library_capsule.jpg", "library_hero": "def/library_hero.jpg" } });
        let d = json!({ "header_image": "https://x.steamstatic.com/h.jpg", "screenshots": [{ "path_thumbnail": "m", "path_full": "g" }] });
        let o = opcion_steam("7", "Siete", &item, &d);
        assert_eq!(o.portadas[1].grande, format!("{CDN}steam/apps/7/abc/library_capsule.jpg?t=9"));
        assert_eq!(o.fondos[0].grande, format!("{CDN}steam/apps/7/def/library_hero.jpg?t=9"));
        assert_eq!((o.fondos[1].grande.as_str(), o.logos[0].grande.as_str()), ("g", format!("{CDN}steam/apps/7/logo.png").as_str()));
        assert_eq!(opcion_steam("7", "", &Value::Null, &Value::Null).fondos[0].grande, format!("{CDN}steam/apps/7/library_hero.jpg"));
        let foto = |s: f64| json!({ "url": format!("u{s}"), "thumbnail": "t", "sexual": s, "violence": 0 });
        let v = json!({ "results": [{ "title": "Otra cosa", "image": foto(0.0) }, { "title": "Kanon", "alttitle": null, "aliases": ["カノン"], "image": foto(1.0), "screenshots": [foto(2.0), foto(0.0)] }] });
        let j = opciones_vndb(&v, "カノン", true);
        assert!(j.len() == 1 && j[0].portadas.is_empty() && j[0].fondos.len() == 1 && j[0].fondos[0].grande == "u0");
        let t = opciones_vndb(&v, "カノン", false);
        assert!(t.len() == 2 && t[1].portadas.len() == 1 && t[1].fondos.len() == 1);
    }

    /// Un .exe de verdad: REX_EXE=ruta cargo test icono_de_un_exe -- --ignored
    #[test]
    #[ignore]
    fn icono_de_un_exe() {
        let b = icono_exe(Path::new(&std::env::var("REX_EXE").unwrap())).expect("sin ícono");
        println!("{:?} {:?} {} bytes", tipo_de(&b), medida(&b), b.len());
        if let Ok(s) = std::env::var("REX_SALIDA") { fs::write(s, b).unwrap() }
    }

    /// Con internet: cargo test arte_en_los_sitios -- --ignored --nocapture
    #[tokio::test]
    #[ignore]
    async fn arte_en_los_sitios() {
        for (n, id) in [("Portal 2", None), ("Hollow Knight: Silksong", None), ("Katawa Shoujo", None), ("Planetarian", None), ("Celeste", Some("504230".to_string())), ("Kara no Shoujo", None)] {
            let r = en_red(n, id, true, true, true).await;
            let m = |h: &Hallada| h.as_ref().map(|x| (medida(&x.0), x.0.len(), x.1.clone()));
            match r {
                Ok((h, todo)) => println!("{n}: todo={todo}\n  portada {:?}\n  fondo {:?}\n  logo {:?}", m(&h.portada), m(&h.fondo), m(&h.logo)),
                Err(e) => println!("{n}: {e}"),
            }
        }
    }
}
