//! Reconoce QUÉ juego es (no solo su motor): número de Steam, código RJ de DLsite o id de GOG.
//! Con eso pide a la tienda el nombre real, la portada y si el juego ya trae español oficial.
//! Todo es solo lectura; sin internet REX sigue igual (solo se queda con el número).
use crate::biblioteca::{self, Estado, Juego};
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use std::time::Duration;
use tauri::AppHandle;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Ficha {
    /// steam | dlsite | gog ("" = se buscó y no se reconoció)
    pub tienda: String,
    pub id: String,
    /// Nombre oficial según la tienda.
    #[serde(default)]
    pub nombre: Option<String>,
    /// Some(true) si la tienda dice que el juego ya viene en español.
    #[serde(default)]
    pub espanol: Option<bool>,
    #[serde(default)]
    pub url: Option<String>,
    /// Cuándo se consultó la tienda (0 = aún no, p. ej. sin internet).
    #[serde(default)]
    pub revisado: u64,
}

/// "steam:123" (lo que deja el importador de tiendas) -> ("steam", "123").
fn de_tienda(t: &str) -> Option<(String, String)> {
    let (a, b) = t.split_once(':')?;
    matches!(a, "steam" | "gog" | "rockstar").then(|| (a.to_string(), b.to_string()))
}

/// Código de DLsite (RJ/VJ/BJ + 6 u 8 cifras) en la ruta del juego.
pub fn codigo_dlsite(ruta: &Path) -> Option<String> {
    let re = regex::Regex::new(r"(?i)(?:^|[^A-Z0-9])([RVB]J\d{8}|[RVB]J\d{6})(?:[^0-9]|$)").ok()?;
    ruta.components().rev().take(4).find_map(|c| {
        let s = c.as_os_str().to_string_lossy();
        re.captures(&s).map(|m| m[1].to_uppercase())
    })
}

/// Número de Steam: steam_appid.txt, o el appmanifest de la biblioteca de Steam que tiene esta carpeta.
pub fn appid_steam(carpeta: &Path) -> Option<String> {
    let mut dirs = vec![carpeta.to_path_buf()];
    if let Ok(rd) = fs::read_dir(carpeta) {
        dirs.extend(rd.flatten().map(|e| e.path()).filter(|p| p.is_dir()));
    }
    for d in &dirs {
        if let Ok(t) = fs::read_to_string(d.join("steam_appid.txt")) {
            let n: String = t.trim().chars().take_while(|c| c.is_ascii_digit()).collect();
            if !n.is_empty() && n != "480" {
                return Some(n); // 480 = Spacewar, el número de prueba de Steam
            }
        }
    }
    // …/steamapps/common/<carpeta>
    let comun = carpeta.parent()?;
    if !comun.file_name()?.to_string_lossy().eq_ignore_ascii_case("common") {
        return None;
    }
    let steamapps = comun.parent()?;
    let nombre = carpeta.file_name()?.to_string_lossy().to_lowercase();
    for e in fs::read_dir(steamapps).ok()?.flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) {
            continue;
        }
        let Ok(t) = fs::read_to_string(e.path()) else { continue };
        if crate::tiendas::vdf_valores(&t, "installdir").iter().any(|d| d.to_lowercase() == nombre) {
            return crate::tiendas::vdf_valores(&t, "appid").into_iter().next();
        }
    }
    None
}

/// Id de GOG: goggame-<id>.info en la carpeta del juego.
pub fn id_gog(carpeta: &Path) -> Option<String> {
    fs::read_dir(carpeta).ok()?.flatten().find_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        let id = n.strip_prefix("goggame-")?.strip_suffix(".info")?;
        id.chars().all(|c| c.is_ascii_digit()).then(|| id.to_string())
    })
}

/// Solo mira el disco (rápido, sin internet).
pub fn detectar(carpeta: &Path, tienda: Option<&str>) -> Option<Ficha> {
    let (t, id) = tienda
        .and_then(de_tienda)
        .or_else(|| appid_steam(carpeta).map(|i| ("steam".into(), i)))
        .or_else(|| id_gog(carpeta).map(|i| ("gog".into(), i)))
        .or_else(|| codigo_dlsite(carpeta).map(|i| ("dlsite".into(), i)))?;
    Some(Ficha { tienda: t, id, ..Default::default() })
}

fn cliente() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .user_agent("REX")
        .build()
        .map_err(|e| e.to_string())
}

async fn json(c: &reqwest::Client, url: &str) -> Result<serde_json::Value, String> {
    let r = c.get(url).send().await.map_err(|e| format!("Sin conexión con la tienda: {e}"))?;
    if !r.status().is_success() {
        return Err(format!("La tienda respondió {}", r.status()));
    }
    r.json().await.map_err(|e| e.to_string())
}

/// Baja una imagen y la deja como data:image/...;base64 (como las demás portadas).
async fn imagen(c: &reqwest::Client, url: &str) -> Option<String> {
    let r = c.get(url).send().await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    let tipo = r
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("image/jpeg")
        .to_string();
    if !tipo.starts_with("image/") {
        return None;
    }
    let b = r.bytes().await.ok()?;
    if b.is_empty() || b.len() > 4_000_000 {
        return None;
    }
    Some(format!("data:{tipo};base64,{}", base64::engine::general_purpose::STANDARD.encode(&b)))
}

fn tiene_espanol(idiomas: &str) -> bool {
    let l = idiomas.to_lowercase();
    l.contains("spanish") || l.contains("español")
}

/// Pide a la tienda nombre, portada e idiomas. Devuelve la ficha completa y la portada (si hay).
pub async fn consultar(mut f: Ficha) -> Result<(Ficha, Option<String>), String> {
    let c = cliente()?;
    let mut portada = None;
    // El Launcher de Rockstar no publica fichas: el nombre y la portada salen de Steam.
    let propia = crate::rockstar::steam_de(&f.id).filter(|_| f.tienda == "rockstar").map(|n| {
        (std::mem::replace(&mut f.tienda, "steam".into()), std::mem::replace(&mut f.id, n.into()))
    });
    match f.tienda.as_str() {
        "steam" => {
            let v = json(&c, &format!("https://store.steampowered.com/api/appdetails?appids={}&l=spanish", f.id)).await?;
            let d = &v[&f.id]["data"];
            f.nombre = d["name"].as_str().map(str::to_string);
            f.espanol = d["supported_languages"].as_str().map(tiene_espanol);
            f.url = Some(format!("https://store.steampowered.com/app/{}/", f.id));
            portada = imagen(&c, &format!("https://cdn.cloudflare.steamstatic.com/steam/apps/{}/library_600x900.jpg", f.id)).await;
            if portada.is_none() {
                if let Some(u) = d["header_image"].as_str() {
                    portada = imagen(&c, u).await;
                }
            }
        }
        "gog" => {
            let v = json(&c, &format!("https://api.gog.com/products/{}", f.id)).await?;
            f.nombre = v["title"].as_str().map(str::to_string);
            f.espanol = v["languages"].as_object().map(|m| m.contains_key("es") || m.contains_key("es_mx"));
            f.url = v["links"]["product_card"].as_str().map(str::to_string);
            if let Some(u) = v["images"]["logo2x"].as_str() {
                let u = if u.starts_with("//") { format!("https:{u}") } else { u.to_string() };
                portada = imagen(&c, &u).await;
            }
        }
        "dlsite" => {
            let sitio = match &f.id[..2] {
                "VJ" => "pro",
                "BJ" => "books",
                _ => "maniax",
            };
            let v = json(&c, &format!("https://www.dlsite.com/{sitio}/product/info/ajax?product_id={}", f.id)).await?;
            let d = &v[&f.id];
            f.nombre = d["work_name"].as_str().map(str::to_string);
            f.url = Some(format!("https://www.dlsite.com/{sitio}/work/=/product_id/{}.html", f.id));
            if let Some(u) = d["work_image"].as_str() {
                let u = if u.starts_with("//") { format!("https:{u}") } else { u.to_string() };
                portada = imagen(&c, &u).await;
            }
        }
        _ => return Ok((f, None)),
    }
    if let Some((t, i)) = propia {
        (f.tienda, f.id) = (t, i);
    }
    f.revisado = biblioteca::ahora();
    Ok((f, portada))
}

/// Reconoce un juego de la biblioteca y guarda su ficha. Cambia el nombre la primera vez
/// que se reconoce y la portada si el jugador no eligió una propia.
#[tauri::command]
pub async fn biblioteca_identificar(app: AppHandle, estado: tauri::State<'_, Estado>, id: String) -> Result<Juego, String> {
    let j = {
        let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
        biblioteca::leer(&app)?.into_iter().find(|j| j.id == id).ok_or("Ese juego ya no está en la biblioteca")?
    };
    let carpeta = j.carpeta.clone();
    let tienda = j.tienda.clone();
    let encontrada = tauri::async_runtime::spawn_blocking(move || detectar(Path::new(&carpeta), tienda.as_deref()))
        .await
        .map_err(|e| e.to_string())?;
    let (ficha, portada) = match encontrada {
        None => (Ficha { revisado: biblioteca::ahora(), ..Default::default() }, None),
        Some(f) => match consultar(f.clone()).await {
            Ok(r) => r,
            Err(_) => (f, None), // sin internet: se guarda el número y se vuelve a intentar otro día
        },
    };
    let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
    let mut juegos = biblioteca::leer(&app)?;
    let j = juegos.iter_mut().find(|j| j.id == id).ok_or("Ese juego ya no está en la biblioteca")?;
    let primera = j.ficha.as_ref().map_or(true, |f| f.nombre.is_none());
    if primera {
        if let Some(n) = &ficha.nombre {
            j.nombre = n.clone();
        }
    }
    if let Some(p) = portada {
        if !j.portada_propia {
            j.portada = Some(p);
        }
    }
    j.ficha = Some(ficha);
    let copia = j.clone();
    biblioteca::escribir(&app, &juegos)?;
    Ok(copia)
}

/// Abre la página del juego en su tienda (solo direcciones de Steam, GOG o DLsite).
#[tauri::command(async)]
pub fn biblioteca_tienda_abrir(app: AppHandle, estado: tauri::State<Estado>, id: String) -> Result<(), String> {
    let url = {
        let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
        biblioteca::leer(&app)?.into_iter().find(|j| j.id == id).and_then(|j| j.ficha?.url)
    }
    .ok_or("Este juego no tiene página de tienda")?;
    const SITIOS: &[&str] = &["https://store.steampowered.com/", "https://www.gog.com/", "https://www.dlsite.com/"];
    if !SITIOS.iter().any(|s| url.starts_with(s)) || url.contains(['"', ' ', '&']) {
        return Err("Dirección de tienda no válida".into());
    }
    #[cfg(windows)]
    let r = std::process::Command::new("explorer").arg(&url).spawn();
    #[cfg(not(windows))]
    let r = std::process::Command::new("xdg-open").arg(&url).spawn();
    r.map(|_| ()).map_err(|e| format!("No pude abrir el navegador: {e}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn codigos_dlsite() {
        assert_eq!(codigo_dlsite(Path::new("D:/Juegos/RJ01012345 Mi juego/Game")).as_deref(), Some("RJ01012345"));
        assert_eq!(codigo_dlsite(Path::new("D:/Juegos/[rj123456]_juego")).as_deref(), Some("RJ123456"));
        assert_eq!(codigo_dlsite(Path::new("D:/Juegos/PROJECT12345")), None);
        assert_eq!(codigo_dlsite(Path::new("D:/Juegos/RJ1234567")), None); // 7 cifras no existe
    }

    #[test]
    fn steam_y_gog_en_disco() {
        let t = std::env::temp_dir().join(format!("rex_ident_{}", std::process::id()));
        let comun = t.join("steamapps/common/Mi Juego");
        fs::create_dir_all(&comun).unwrap();
        fs::write(t.join("steamapps/appmanifest_777.acf"), "\"AppState\"\n{\n\t\"appid\"\t\t\"777\"\n\t\"installdir\"\t\t\"Mi Juego\"\n}\n").unwrap();
        assert_eq!(appid_steam(&comun).as_deref(), Some("777"));
        fs::write(comun.join("steam_appid.txt"), "480\n").unwrap();
        assert_eq!(appid_steam(&comun).as_deref(), Some("777"), "480 es el de prueba");
        fs::write(comun.join("goggame-1207658924.info"), "{}").unwrap();
        assert_eq!(id_gog(&comun).as_deref(), Some("1207658924"));
        let f = detectar(&comun, Some("gog:55")).unwrap();
        assert_eq!((f.tienda.as_str(), f.id.as_str()), ("gog", "55"), "la tienda importada manda");
        assert!(detectar(&comun, Some("epic:Abc")).unwrap().tienda == "steam");
        let _ = fs::remove_dir_all(&t);
    }

    #[test]
    fn idiomas() {
        assert!(tiene_espanol("English<strong>*</strong>, Spanish - Spain"));
        assert!(tiene_espanol("Inglés, Español de España"));
        assert!(!tiene_espanol("English, Japanese"));
    }
}
