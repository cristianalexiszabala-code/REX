//! Importar a la Biblioteca los juegos instalados con Steam, GOG, Epic (v0.38) y Rockstar (v0.40, rockstar.rs) — CAZU — GPL-3.0-or-later
//! Solo LEE lo que cada tienda deja en el disco (no se conecta a nada ni pide cuentas):
//! - Steam: libraryfolders.vdf (todas las bibliotecas) + appmanifest_*.acf (nombre e installdir).
//!   Portada: la imagen que Steam ya guardó en appcache/librarycache.
//! - GOG: registro de Windows (GOG.com\Games) o, en Linux, Heroic (gog_store/installed.json).
//! - Epic: manifiestos *.item de ProgramData o, en Linux, Heroic (legendary/installed.json).
use crate::biblioteca::{self, Estado, Juego};
use base64::Engine;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

/// Un juego encontrado en una tienda (antes de pasar a la biblioteca).
#[derive(Debug, Clone, PartialEq)]
pub struct Instalado {
    pub tienda: &'static str,
    pub nombre: String,
    pub carpeta: PathBuf,
    pub exe: Option<PathBuf>,
    pub portada: Option<PathBuf>,
    /// "steam:<appid>", "gog:<id>", "epic:<AppName>", "rockstar:<título>" (se guarda en Juego.tienda).
    pub id: Option<String>,
}

#[derive(Serialize)]
pub struct Resultado {
    agregados: Vec<Juego>,
    /// Cuántos juegos vio en cada tienda (aunque ya estuvieran en la biblioteca).
    steam: usize,
    gog: usize,
    epic: usize,
    rockstar: usize,
    /// ¿Está el Rockstar Games Launcher? (aunque no tenga juegos)
    launcher_rockstar: bool,
    /// Juegos que la tienda dice tener pero que REX no pudo leer como juego.
    saltados: Vec<String>,
}

/* ---------- Steam ---------- */

/// Textos entre comillas de un .vdf/.acf (las llaves no van entre comillas).
fn vdf_textos(t: &str) -> Vec<String> {
    let mut v = Vec::new();
    let mut it = t.chars();
    while let Some(c) = it.next() {
        if c != '"' { continue; }
        let mut s = String::new();
        while let Some(c) = it.next() {
            match c {
                '\\' => { if let Some(n) = it.next() { s.push(n); } }
                '"' => break,
                _ => s.push(c),
            }
        }
        v.push(s);
    }
    v
}

/// Todos los valores de una clave (sin distinguir mayúsculas).
pub(crate) fn vdf_valores(t: &str, clave: &str) -> Vec<String> {
    let x = vdf_textos(t);
    x.windows(2).filter(|w| w[0].eq_ignore_ascii_case(clave)).map(|w| w[1].clone()).collect()
}

/// Herramientas de Steam que no son juegos (redistribuibles, Proton, runtimes).
fn steam_no_juego(appid: &str, nombre: &str) -> bool {
    const IDS: &[&str] = &["228980", "1070560", "1391110", "1628350", "1493710", "2180100", "250820", "1826330"];
    let n = nombre.to_lowercase();
    IDS.contains(&appid) || n.starts_with("proton") || n.starts_with("steam linux runtime") || n.contains("redistributable") || n.starts_with("steamvr")
}

pub fn steam_raices() -> Vec<PathBuf> {
    let mut v = Vec::new();
    #[cfg(windows)]
    if let Some(p) = reg_valor(r"HKCU\Software\Valve\Steam", "SteamPath") { v.push(PathBuf::from(p.replace('/', "\\"))); }
    #[cfg(windows)]
    for p in [r"C:\Program Files (x86)\Steam", r"C:\Program Files\Steam"] { v.push(PathBuf::from(p)); }
    #[cfg(not(windows))]
    if let Some(h) = std::env::var_os("HOME").map(PathBuf::from) {
        for p in [".steam/steam", ".local/share/Steam", ".var/app/com.valvesoftware.Steam/.local/share/Steam"] { v.push(h.join(p)); }
    }
    v
}

/// Carpeta de un programa instalado con Steam, en cualquiera de sus bibliotecas.
pub fn steam_programa(dir: &str) -> Option<PathBuf> {
    steam_raices().into_iter().find_map(|raiz| {
        let t = fs::read_to_string(raiz.join("steamapps").join("libraryfolders.vdf")).unwrap_or_default();
        std::iter::once(raiz)
            .chain(vdf_valores(&t, "path").into_iter().map(PathBuf::from))
            .map(|l| l.join("steamapps").join("common").join(dir))
            .find(|d| d.is_dir())
    })
}

/// Juegos de Steam a partir de su carpeta principal (la que tiene steamapps/).
pub fn steam_en(raiz: &Path) -> Vec<Instalado> {
    let mut libs = vec![raiz.to_path_buf()];
    if let Ok(t) = fs::read_to_string(raiz.join("steamapps").join("libraryfolders.vdf")) {
        libs.extend(vdf_valores(&t, "path").into_iter().map(PathBuf::from));
    }
    let mut vistos = Vec::<PathBuf>::new();
    let mut v = Vec::new();
    for lib in libs {
        let apps = lib.join("steamapps");
        let Ok(c) = fs::canonicalize(&apps) else { continue };
        if vistos.contains(&c) { continue; }
        vistos.push(c);
        for e in fs::read_dir(&apps).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if !(n.starts_with("appmanifest_") && n.ends_with(".acf")) { continue; }
            let Ok(t) = fs::read_to_string(e.path()) else { continue };
            let uno = |k| vdf_valores(&t, k).into_iter().next().unwrap_or_default();
            let (appid, nombre, dir) = (uno("appid"), uno("name"), uno("installdir"));
            if dir.is_empty() || steam_no_juego(&appid, &nombre) { continue; }
            let carpeta = apps.join("common").join(&dir);
            if !carpeta.is_dir() { continue; }
            v.push(Instalado {
                tienda: "Steam",
                nombre: if nombre.is_empty() { dir } else { nombre },
                carpeta,
                exe: None,
                portada: steam_portada(raiz, &appid),
                id: Some(format!("steam:{appid}")),
            });
        }
    }
    v
}

/// Portada vertical que Steam ya bajó (formato viejo y nuevo de librarycache).
fn steam_portada(raiz: &Path, appid: &str) -> Option<PathBuf> {
    steam_cache(raiz, appid, &["library_600x900.jpg", "library_600x900_2x.jpg", "header.jpg"])
}

/// La primera de esas imágenes que Steam tenga guardada en el PC.
pub fn steam_cache(raiz: &Path, appid: &str, nombres: &[&str]) -> Option<PathBuf> {
    let c = raiz.join("appcache").join("librarycache");
    for n in nombres {
        let viejo = c.join(format!("{appid}_{n}"));
        if viejo.is_file() { return Some(viejo); }
        let dir = c.join(appid);
        if dir.join(n).is_file() { return Some(dir.join(n)); }
        // En el formato nuevo a veces va dentro de una subcarpeta con un código.
        for s in fs::read_dir(&dir).into_iter().flatten().flatten() {
            if s.path().join(n).is_file() { return Some(s.path().join(n)); }
        }
    }
    None
}

/* ---------- GOG y Epic ---------- */

#[cfg(windows)]
pub(crate) fn reg(args: &[&str]) -> Option<String> {
    use std::os::windows::process::CommandExt;
    let o = std::process::Command::new("reg").args(args).creation_flags(0x0800_0000).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}

#[cfg(windows)]
pub(crate) fn reg_valor(clave: &str, valor: &str) -> Option<String> {
    reg_bloques(&reg(&["query", clave, "/v", valor])?).into_iter().next()?.1.into_iter().find(|(k, _)| k.eq_ignore_ascii_case(valor)).map(|x| x.1)
}

/// Salida de `reg query /s` → [(clave, [(nombre, valor)])].
pub fn reg_bloques(t: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut v: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for l in t.lines() {
        if l.starts_with("HKEY_") { v.push((l.trim().to_string(), Vec::new())); continue; }
        let l = l.trim();
        if let (Some(b), Some(i)) = (v.last_mut(), l.find("    REG_")) {
            let resto = &l[i + 4..];
            let valor = resto.split_once("    ").map(|x| x.1.trim()).unwrap_or("");
            b.1.push((l[..i].trim().to_string(), valor.to_string()));
        }
    }
    v
}

pub fn gog_de_registro(t: &str) -> Vec<Instalado> {
    reg_bloques(t).into_iter().filter_map(|(clave, vals)| {
        let get = |k: &str| vals.iter().find(|(n, _)| n.eq_ignore_ascii_case(k)).map(|x| x.1.clone()).filter(|s| !s.is_empty());
        let carpeta = PathBuf::from(get("path")?);
        Some(Instalado { tienda: "GOG", nombre: get("gameName").unwrap_or_default(), exe: get("exe").map(PathBuf::from), carpeta, portada: None,
            id: clave.rsplit('\\').next().filter(|x| !x.is_empty()).map(|x| format!("gog:{x}")) })
    }).collect()
}

fn gog() -> Vec<Instalado> {
    let mut v = Vec::new();
    #[cfg(windows)]
    for k in [r"HKLM\SOFTWARE\WOW6432Node\GOG.com\Games", r"HKLM\SOFTWARE\GOG.com\Games"] {
        if let Some(t) = reg(&["query", k, "/s"]) { v.extend(gog_de_registro(&t)); }
    }
    // Heroic (Linux, y también existe en Windows).
    for f in heroic("gog_store/installed.json") {
        let Ok(j) = serde_json::from_str::<serde_json::Value>(&f) else { continue };
        for g in j["installed"].as_array().into_iter().flatten() {
            if let Some(p) = g["install_path"].as_str() {
                let carpeta = PathBuf::from(p);
                let nombre = carpeta.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                v.push(Instalado { tienda: "GOG", nombre, carpeta, exe: None, portada: None, id: g["appName"].as_str().map(|x| format!("gog:{x}")) });
            }
        }
    }
    v
}

/// Un manifiesto .item de Epic (JSON).
pub fn epic_item(t: &str) -> Option<Instalado> {
    let j: serde_json::Value = serde_json::from_str(t).ok()?;
    if j["bIsIncompleteInstall"].as_bool() == Some(true) { return None; }
    // Los complementos de Unreal Engine no son juegos.
    if let Some(c) = j["AppCategories"].as_array() {
        if !c.iter().any(|x| x.as_str() == Some("games")) { return None; }
    }
    let carpeta = PathBuf::from(j["InstallLocation"].as_str()?);
    let exe = j["LaunchExecutable"].as_str().filter(|s| !s.is_empty()).map(|e| carpeta.join(e));
    Some(Instalado { tienda: "Epic", nombre: j["DisplayName"].as_str().unwrap_or_default().to_string(), carpeta, exe, portada: None,
        id: j["AppName"].as_str().map(|x| format!("epic:{x}")) })
}

fn epic() -> Vec<Instalado> {
    let mut v = Vec::new();
    let pd = std::env::var_os("PROGRAMDATA").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\ProgramData"));
    let dir = pd.join("Epic").join("EpicGamesLauncher").join("Data").join("Manifests");
    if cfg!(windows) {
        for e in fs::read_dir(dir).into_iter().flatten().flatten() {
            if e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("item")) {
                if let Some(i) = fs::read_to_string(e.path()).ok().and_then(|t| epic_item(&t)) { v.push(i); }
            }
        }
    }
    for f in heroic("legendaryConfig/legendary/installed.json") {
        let Ok(serde_json::Value::Object(m)) = serde_json::from_str::<serde_json::Value>(&f) else { continue };
        for (app, g) in &m {
            let Some(p) = g["install_path"].as_str() else { continue };
            let carpeta = PathBuf::from(p);
            let exe = g["executable"].as_str().filter(|s| !s.is_empty()).map(|e| carpeta.join(e));
            v.push(Instalado { tienda: "Epic", nombre: g["title"].as_str().unwrap_or_default().to_string(), carpeta, exe, portada: None, id: Some(format!("epic:{app}")) });
        }
    }
    v
}

/// Archivos de Heroic Games Launcher (normal y Flatpak / %APPDATA% en Windows).
fn heroic(rel: &str) -> Vec<String> {
    let mut bases = Vec::new();
    if let Some(a) = std::env::var_os("APPDATA") { bases.push(PathBuf::from(a).join("heroic")); }
    if let Some(h) = std::env::var_os("HOME").map(PathBuf::from) {
        bases.push(h.join(".config/heroic"));
        bases.push(h.join(".var/app/com.heroicgameslauncher.hgl/config/heroic"));
    }
    bases.into_iter().filter_map(|b| fs::read_to_string(b.join(rel)).ok()).collect()
}

/* ---------- a la biblioteca ---------- */

pub(crate) fn imagen(p: &Path) -> Option<String> {
    let d = fs::read(p).ok().filter(|d| !d.is_empty() && d.len() < 3_000_000)?;
    let tipo = if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png")) { "png" } else { "jpeg" };
    Some(format!("data:image/{tipo};base64,{}", base64::engine::general_purpose::STANDARD.encode(d)))
}

fn a_juego(i: &Instalado) -> Result<Juego, String> {
    let mut j = biblioteca::crear_juego(&i.carpeta)?;
    if !i.nombre.trim().is_empty() { j.nombre = i.nombre.trim().to_string(); }
    if let Some(e) = i.exe.as_ref().filter(|e| e.is_file()) { j.exe = Some(e.to_string_lossy().into_owned()); }
    // La portada de la tienda es mejor que un icono suelto de la carpeta.
    if let Some(p) = i.portada.as_deref().and_then(imagen) { j.portada = Some(p); }
    j.tienda = i.id.clone();
    Ok(j)
}

/// Busca los juegos de Steam, GOG, Epic y Rockstar y añade a la biblioteca los que falten.
#[tauri::command]
pub async fn tiendas_importar(app: AppHandle) -> Result<Resultado, String> {
    let (instalados, cuenta, launcher_rockstar) = tauri::async_runtime::spawn_blocking(|| {
        let mut s = Vec::new();
        for r in steam_raices() { if r.join("steamapps").is_dir() { s = steam_en(&r); if !s.is_empty() { break; } } }
        let (g, e) = (gog(), epic());
        let (r, launcher) = crate::rockstar::instalados();
        let cuenta = (s.len(), g.len(), e.len(), r.len());
        (s.into_iter().chain(g).chain(e).chain(r).collect::<Vec<_>>(), cuenta, launcher)
    }).await.map_err(|e| e.to_string())?;

    let ya: Vec<String> = {
        let st = app.state::<Estado>();
        let _g = st.0.lock().unwrap_or_else(|e| e.into_inner());
        biblioteca::leer(&app)?.into_iter().map(|j| j.carpeta.to_lowercase()).collect()
    };
    let nuevos: Vec<Instalado> = instalados.into_iter()
        .filter(|i| i.carpeta.is_dir() && !ya.contains(&i.carpeta.to_string_lossy().to_lowercase()))
        .collect();
    let (juegos, saltados) = tauri::async_runtime::spawn_blocking(move || {
        let (mut ok, mut no) = (Vec::new(), Vec::new());
        for i in &nuevos {
            match a_juego(i) { Ok(j) => ok.push(j), Err(_) => no.push(format!("{} ({})", i.nombre, i.tienda)) }
        }
        (ok, no)
    }).await.map_err(|e| e.to_string())?;

    let st = app.state::<Estado>();
    let _g = st.0.lock().unwrap_or_else(|e| e.into_inner());
    let mut lista = biblioteca::leer(&app)?;
    let mut agregados = Vec::new();
    for j in juegos {
        if lista.iter().any(|x| x.carpeta.eq_ignore_ascii_case(&j.carpeta)) { continue; }
        lista.push(j.clone());
        agregados.push(j);
    }
    if !agregados.is_empty() { biblioteca::escribir(&app, &lista)?; }
    Ok(Resultado { agregados, steam: cuenta.0, gog: cuenta.1, epic: cuenta.2, rockstar: cuenta.3, launcher_rockstar, saltados })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_vdf_y_steam() {
        let d = std::env::temp_dir().join(format!("rex_prueba_steam_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let otra = d.join("Otra Biblio");
        fs::create_dir_all(d.join("steamapps/common/Hollow Knight")).unwrap();
        fs::create_dir_all(otra.join("steamapps/common/Celeste")).unwrap();
        fs::create_dir_all(d.join("steamapps/common/Steamworks Shared")).unwrap();
        fs::create_dir_all(d.join("appcache/librarycache/367520")).unwrap();
        fs::write(d.join("appcache/librarycache/367520/library_600x900.jpg"), b"jpg").unwrap();
        let ruta = otra.to_string_lossy().replace('\\', "\\\\");
        fs::write(d.join("steamapps/libraryfolders.vdf"), format!("\"libraryfolders\"\n{{\n\t\"0\"\n\t{{\n\t\t\"path\"\t\t\"{ruta}\"\n\t}}\n}}")).unwrap();
        fs::write(d.join("steamapps/appmanifest_367520.acf"), "\"AppState\"\n{\n\t\"appid\"\t\t\"367520\"\n\t\"name\"\t\t\"Hollow Knight\"\n\t\"installdir\"\t\t\"Hollow Knight\"\n}").unwrap();
        fs::write(d.join("steamapps/appmanifest_228980.acf"), "\"AppState\"{\"appid\" \"228980\" \"name\" \"Steamworks Common Redistributables\" \"installdir\" \"Steamworks Shared\"}").unwrap();
        fs::write(otra.join("steamapps/appmanifest_504230.acf"), "\"AppState\"{\"appid\" \"504230\" \"name\" \"Celeste\" \"installdir\" \"Celeste\"}").unwrap();
        let mut v = steam_en(&d);
        v.sort_by(|a, b| a.nombre.cmp(&b.nombre));
        assert_eq!(v.iter().map(|i| i.nombre.as_str()).collect::<Vec<_>>(), ["Celeste", "Hollow Knight"]);
        assert!(v[1].portada.as_ref().unwrap().ends_with("library_600x900.jpg"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn lee_gog_y_epic() {
        let t = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\GOG.com\\Games\\1207658924\r\n    exe    REG_SZ    C:\\GOG Games\\Witcher\\witcher.exe\r\n    gameName    REG_SZ    The Witcher\r\n    path    REG_SZ    C:\\GOG Games\\Witcher\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\WOW6432Node\\GOG.com\\Games\\2\r\n    gameName    REG_SZ    Sin carpeta\r\n";
        let g = gog_de_registro(t);
        assert_eq!(g.len(), 1);
        assert_eq!(g[0].nombre, "The Witcher");
        assert_eq!(g[0].carpeta, PathBuf::from("C:\\GOG Games\\Witcher"));
        assert_eq!(g[0].id.as_deref(), Some("gog:1207658924"));
        let e = epic_item(r#"{"DisplayName":"Hades","InstallLocation":"D:/Epic/Hades","LaunchExecutable":"x64/Hades.exe","AppCategories":["public","games","applications"]}"#).unwrap();
        assert_eq!(e.nombre, "Hades");
        assert!(e.exe.unwrap().ends_with("x64/Hades.exe"));
        assert!(epic_item(r#"{"DisplayName":"Plugin","InstallLocation":"D:/x","AppCategories":["plugins","engines"]}"#).is_none());
        assert!(epic_item(r#"{"DisplayName":"A medias","InstallLocation":"D:/x","bIsIncompleteInstall":true}"#).is_none());
    }
}
