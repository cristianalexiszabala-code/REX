// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Qué versión del juego hay en una carpeta. Es el único sitio que la lee: lo usan la ficha
//! del juego y los parches de traducción. Va de lo más seguro (lo que dice el propio juego) a lo
//! menos (el número de compilación de Steam). No escribe ni ejecuta nada.

use object::read::pe::{ImageNtHeaders, PeFile, ResourceDirectoryEntryData};
use object::LittleEndian as LE;
use regex::Regex;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Version {
    /// «1.2», «0.39.8b»… o «compilación 123456» si solo se sabe la de Steam.
    pub version: String,
    /// De dónde salió: juego | titulo | carpeta | exe | steam.
    pub de: &'static str,
}

/// Versión del juego de esta carpeta, o None si no la dice en ningún lado.
pub fn leer(carpeta: &Path) -> Option<Version> {
    let v = |version: String, de| Version { version, de };
    let unity = datos_unity(carpeta);
    if let Some(x) = unity.as_deref().and_then(de_unity).or_else(|| de_renpy(carpeta)).or_else(|| de_paquete(carpeta)) {
        return Some(v(x, "juego"));
    }
    if let Some(x) = titulo(carpeta).and_then(|t| en_texto(&t)) {
        return Some(v(x, "titulo"));
    }
    if let Some(x) = de_carpeta(carpeta) {
        return Some(v(x, "carpeta"));
    }
    // En Unity el .exe lleva la versión del motor, no la del juego.
    if unity.is_none() {
        let exe = crate::biblioteca::buscar_exe(carpeta).map(PathBuf::from);
        if let Some(x) = exe.as_deref().and_then(de_exe) {
            return Some(v(x, "exe"));
        }
    }
    de_steam(carpeta).map(|n| v(format!("compilación {n}"), "steam"))
}

#[tauri::command(async)]
pub fn juego_version(carpeta: String) -> Option<Version> {
    leer(Path::new(&carpeta))
}

fn re(celda: &'static OnceLock<Regex>, patron: &str) -> &'static Regex {
    celda.get_or_init(|| Regex::new(patron).expect("patrón de versión"))
}

/// «Mi juego v1.2», «Ver.1_03», «Game-0.5.1-pc». Sin la «v» solo vale si trae puntos («Fallout 4» no es la 4).
fn en_texto(t: &str) -> Option<String> {
    static CON: OnceLock<Regex> = OnceLock::new();
    static SIN: OnceLock<Regex> = OnceLock::new();
    let con = re(&CON, r"(?i)(?:^|[^a-z0-9])(?:version|ver|v)[\s._]{0,2}(\d+(?:[._]\d+)*[a-z]?)(?:$|[^a-z0-9])");
    let sin = re(&SIN, r"(?i)(?:^|[^a-z0-9.])(\d+(?:\.\d+)+[a-z]?)(?:$|[^a-z0-9])");
    let c = con.captures(t).or_else(|| sin.captures(t))?;
    Some(c[1].replace('_', "."))
}

fn de_carpeta(carpeta: &Path) -> Option<String> {
    let nombre = |p: &Path| p.file_name().map(|n| n.to_string_lossy().into_owned());
    let propio = nombre(carpeta)?;
    en_texto(&propio).or_else(|| {
        // «Mi juego v1.2/Mi juego»: la de afuera solo cuenta si es del mismo juego.
        let fuera = nombre(carpeta.parent()?)?;
        (propio.chars().count() > 3 && fuera.to_lowercase().starts_with(&propio.to_lowercase())).then(|| en_texto(&fuera))?
    })
}

fn json(p: &Path) -> Option<serde_json::Value> {
    let t = fs::read_to_string(p).ok()?;
    serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()
}

/// RPG Maker: muchos autores ponen la versión en el título de la ventana.
fn titulo(carpeta: &Path) -> Option<String> {
    for r in ["www/data/System.json", "data/System.json"] {
        if let Some(t) = json(&carpeta.join(r)).and_then(|j| j["gameTitle"].as_str().map(str::to_string)) {
            return Some(t);
        }
    }
    for r in ["Game.ini", "RPG_RT.ini"] {
        if let Ok(b) = fs::read(carpeta.join(r)) {
            let t = String::from_utf8(b).unwrap_or_else(|e| encoding_rs::SHIFT_JIS.decode(e.as_bytes()).0.into_owned());
            let l = t.lines().find_map(|l| l.split_once('=').filter(|(k, _)| matches!(k.trim().to_lowercase().as_str(), "title" | "gametitle")));
            if let Some((_, v)) = l {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

fn de_renpy(carpeta: &Path) -> Option<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    let game = carpeta.join("game");
    let limpia = |s: &str| Some(s.trim().to_string()).filter(|s| !s.is_empty() && s.chars().count() <= 40);
    if let Some(v) = json(&game.join("cache/build_info.json")).and_then(|j| limpia(j["version"].as_str()?)) {
        return Some(v);
    }
    let t = fs::read_to_string(game.join("options.rpy")).ok()?;
    let c = re(&R, r#"(?m)^\s*(?:define\s+|\$\s*)?config\.version\s*=\s*["']([^"'\n]+)["']"#).captures(&t)?;
    limpia(&c[1])
}

/// package.json (NW.js y Electron). Los números de fábrica no dicen nada del juego.
fn de_paquete(carpeta: &Path) -> Option<String> {
    ["package.json", "resources/app/package.json"].iter().find_map(|r| {
        let v = json(&carpeta.join(r))?["version"].as_str()?.trim().to_string();
        (!v.is_empty() && v.len() <= 40 && !["1.0.0", "0.0.0", "0.0.1", "0.1.0"].contains(&v.as_str())).then_some(v)
    })
}

fn datos_unity(carpeta: &Path) -> Option<PathBuf> {
    fs::read_dir(carpeta).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.is_dir()
            && p.file_name().is_some_and(|n| n.to_string_lossy().ends_with("_Data"))
            && ["globalgamemanagers", "data.unity3d", "app.info", "il2cpp_data", "Managed"].iter().any(|f| p.join(f).exists())
    })
}

/// Unity guarda la versión en globalgamemanagers, poco después del nombre del juego (app.info).
/// Cada texto va con su largo delante (4 bytes) y alineado a 4.
fn de_unity(datos: &Path) -> Option<String> {
    static R: OnceLock<Regex> = OnceLock::new();
    let info = fs::read_to_string(datos.join("app.info")).ok()?;
    let producto = info.lines().nth(1)?.trim();
    let f = datos.join("globalgamemanagers");
    if producto.is_empty() || fs::metadata(&f).ok()?.len() > 64 << 20 {
        return None;
    }
    let b = fs::read(f).ok()?;
    let mut aguja = (producto.len() as u32).to_le_bytes().to_vec();
    aguja.extend_from_slice(producto.as_bytes());
    let ini = b.windows(aguja.len()).position(|w| w == aguja)? + aguja.len();
    let forma = re(&R, r"^[vV]?\d+(?:\.\d+)+[\w.\- ]*$");
    let mut i = ini.next_multiple_of(4);
    let fin = b.len().min(i + 8192);
    while i + 4 <= fin {
        let n = u32::from_le_bytes(b[i..i + 4].try_into().ok()?) as usize;
        if (3..=32).contains(&n) {
            if let Some(t) = b.get(i + 4..i + 4 + n).and_then(|x| std::str::from_utf8(x).ok()).filter(|t| forma.is_match(t)) {
                return Some(t.trim_start_matches(['v', 'V']).trim().to_string());
            }
        }
        i += 4;
    }
    None
}

/// Programas de motor: su .exe trae la versión del motor.
const MOTORES: &[&str] = &[
    "nwjs", "nw.js", "electron", "chromium", "rgss", "rpg maker", "rpgツクール", "rpg_rt", "enterbrain", "kadokawa", "wolf rpg", "wolfrpg",
    "kirikiri", "吉里吉里", "tvp(", "godot engine", "++ue", "unreal", "ren'py", "python", "openjdk", "java(tm)", "adobe", "flash player", "system4", "alicesoft",
];

fn de_exe(exe: &Path) -> Option<String> {
    let cache = object::ReadCache::new(fs::File::open(exe).ok()?);
    let b = match object::FileKind::parse(&cache).ok()? {
        object::FileKind::Pe32 => recurso_version::<object::pe::ImageNtHeaders32>(&cache),
        object::FileKind::Pe64 => recurso_version::<object::pe::ImageNtHeaders64>(&cache),
        _ => None,
    }?;
    let datos: String = ["ProductName", "FileDescription", "CompanyName", "InternalName", "ProductVersion"]
        .iter()
        .filter_map(|k| texto_version(&b, k))
        .collect::<Vec<_>>()
        .join("\n")
        .to_lowercase();
    if MOTORES.iter().any(|m| datos.contains(m)) {
        return None;
    }
    let p = b.windows(4).position(|w| w == [0xBD, 0x04, 0xEF, 0xFE])?;
    let n = |o: usize| Some(u16::from_le_bytes(b.get(p + o..p + o + 2)?.try_into().ok()?));
    let ver = |o: usize| Some([n(o + 2)?, n(o)?, n(o + 6)?, n(o + 4)?]);
    // Unreal deja aquí la del motor (4.27, 5.3…) si el autor no la cambió.
    let unreal = exe.parent().is_some_and(|d| d.join("Engine").is_dir() || d.ends_with("Binaries/Win64"));
    [ver(8)?, ver(16)?].into_iter().find(|v| !matches!(v, [0 | 1, 0, 0, 0]) && !(unreal && matches!(v[0], 4 | 5))).map(|v| {
        let largo = v.iter().rposition(|x| *x != 0).map_or(2, |i| (i + 1).max(2));
        v[..largo].iter().map(u16::to_string).collect::<Vec<_>>().join(".")
    })
}

fn recurso_version<Pe: ImageNtHeaders>(cache: &object::ReadCache<fs::File>) -> Option<Vec<u8>> {
    let pe = PeFile::<Pe, _>::parse(cache).ok()?;
    let sec = pe.section_table();
    let dir = pe.data_directories().resource_directory(cache, &sec).ok()??;
    let mut tabla = dir.root().ok()?;
    let mut primera = true;
    // Tipo 16 (RT_VERSION) → nombre → idioma → datos.
    for _ in 0..4 {
        let e = tabla.entries.iter().find(|e| !primera || e.name_or_id().id() == Some(16))?;
        primera = false;
        match e.data(dir).ok()? {
            ResourceDirectoryEntryData::Table(t) => tabla = t,
            ResourceDirectoryEntryData::Data(d) => {
                let b = sec.pe_data_at(cache, d.offset_to_data.get(LE))?;
                return Some(b[..b.len().min(d.size.get(LE) as usize)].to_vec());
            }
        }
    }
    None
}

/// Un texto del recurso de versión: [largo, largo del valor, tipo] + clave + valor, todo en UTF-16.
fn texto_version(b: &[u8], clave: &str) -> Option<String> {
    let u: Vec<u16> = b.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let k: Vec<u16> = clave.encode_utf16().chain([0]).collect();
    let p = u.windows(k.len()).position(|w| w == k)?;
    if *u.get(p.checked_sub(2)?)? == 0 {
        return None;
    }
    let v = u[p + k.len()..].iter().copied().skip_while(|c| *c == 0).take_while(|c| *c != 0).collect::<Vec<_>>();
    Some(String::from_utf16_lossy(&v))
}

/// …/steamapps/common/<juego> → …/steamapps/appmanifest_N.acf
fn de_steam(carpeta: &Path) -> Option<String> {
    static DIR: OnceLock<Regex> = OnceLock::new();
    static NUM: OnceLock<Regex> = OnceLock::new();
    let comun = carpeta.parent()?;
    if !comun.file_name()?.eq_ignore_ascii_case("common") {
        return None;
    }
    let nombre = carpeta.file_name()?.to_string_lossy().to_lowercase();
    fs::read_dir(comun.parent()?).ok()?.flatten().filter(|e| e.file_name().to_string_lossy().starts_with("appmanifest_")).find_map(|e| {
        let t = fs::read_to_string(e.path()).ok()?;
        let d = re(&DIR, r#""installdir"\s+"([^"]+)""#).captures(&t)?;
        (d[1].to_lowercase() == nombre).then(|| re(&NUM, r#""buildid"\s+"(\d+)""#).captures(&t).map(|c| c[1].to_string()))?
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn carpeta(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_version_{}", std::process::id())).join(n);
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn poner(d: &Path, r: &str, t: impl AsRef<[u8]>) {
        let p = d.join(r);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, t).unwrap();
    }

    #[test]
    fn en_nombres() {
        for (t, v) in [
            ("Mi juego v1.2", Some("1.2")), ("Game-0.5.1-pc", Some("0.5.1")), ("勇者の旅Ver1.03", Some("1.03")), ("Juego_v1_2_Win", Some("1.2")),
            ("Quest (Version 2.0b)", Some("2.0b")), ("Fallout 4", None), ("Forever 2", None), ("RJ01012345", None), ("Left 4 Dead 2", None), ("MMV2", None),
        ] {
            assert_eq!(en_texto(t).as_deref(), v, "{t}");
        }
    }

    #[test]
    fn por_motor() {
        let d = carpeta("renpy");
        poner(&d, "game/options.rpy", "define config.name = _(\"X\")\ndefine config.version = \"0.7.2\"\n");
        assert_eq!(leer(&d), Some(Version { version: "0.7.2".into(), de: "juego" }));

        let d = carpeta("mv");
        poner(&d, "package.json", r#"{"name":"","version":"1.0.0"}"#);
        poner(&d, "www/data/System.json", "\u{feff}{\"gameTitle\":\"Lost Forest Ver.1.4\"}");
        assert_eq!(leer(&d), Some(Version { version: "1.4".into(), de: "titulo" }));

        let d = carpeta("unity");
        poner(&d, "Peach_Data/app.info", "Empresa\nPeach Hills");
        let mut b = b"2021.3.16f1\0".to_vec();
        for t in ["Empresa", "Peach Hills", "", "0.8.3"] {
            b.extend((t.len() as u32).to_le_bytes());
            b.extend(t.as_bytes());
            b.resize(b.len().next_multiple_of(4), 0);
            b.extend([1, 0, 0, 0]);
        }
        poner(&d, "Peach_Data/globalgamemanagers", &b);
        assert_eq!(leer(&d), Some(Version { version: "0.8.3".into(), de: "juego" }));

        assert_eq!(leer(&carpeta("nada")), None);
    }

    #[test]
    fn por_steam_y_carpeta_de_afuera() {
        let d = carpeta("steamapps");
        poner(&d, "common/Mi Juego/a.txt", "");
        poner(&d, "appmanifest_10.acf", "\"AppState\"\n{\n\t\"installdir\"\t\t\"Mi Juego\"\n\t\"buildid\"\t\t\"987\"\n}");
        assert_eq!(leer(&d.join("common/Mi Juego")), Some(Version { version: "compilación 987".into(), de: "steam" }));
        let d = carpeta("Aventura v3.1/Aventura");
        assert_eq!(leer(&d), Some(Version { version: "3.1".into(), de: "carpeta" }));
    }

    /// El propio Windows trae un .exe con versión: comprueba la lectura del recurso de verdad.
    #[cfg(windows)]
    #[test]
    fn por_exe() {
        let raiz = std::env::var("SystemRoot").unwrap();
        let v = de_exe(&Path::new(&raiz).join("System32/notepad.exe")).expect("versión del Bloc de notas");
        assert!(v.starts_with("10.") || v.starts_with("6."), "{v}");
    }
}
