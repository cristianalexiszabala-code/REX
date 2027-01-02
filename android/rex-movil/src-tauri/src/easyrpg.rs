//! RPG Maker 2000/2003 en el teléfono con EasyRPG Player (versión web, GPL-3.0).
//!
//! El reproductor (index.html + index.js + index.wasm, unos 6 MB) NO va dentro del APK:
//! se baja una vez, cuando el usuario abre su primer juego 2000/2003, desde la Release
//! de REX en GitHub (`easyrpg-web.zip`, la arma el flujo android.yml). Así el APK sigue
//! pequeño y quien no tiene estos juegos no gasta espacio.
//!
//! El juego se sirve en /<id>/games/default/… con su `index.json` (el mismo que hace la
//! herramienta gencache de EasyRPG), generado aquí al vuelo.
//! Firmado: CAZU
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager, Runtime};

pub const MODULO: &str = "easyrpg";

/// Módulos que se bajan aparte (no van dentro del APK).
pub struct Modulo {
    pub nombre: &'static str,
    url: &'static str,
    /// Archivos que tiene que traer sí o sí; el primero marca la carpeta raíz dentro del zip.
    necesarios: &'static [&'static str],
    titulo: &'static str,
}
pub const EASYRPG: Modulo = Modulo {
    nombre: MODULO,
    url: "https://github.com/cristianalexiszabala-code/REX/releases/download/motores/easyrpg-web.zip",
    necesarios: &["index.wasm", "index.html", "index.js"],
    titulo: "EasyRPG listo: ya puedes jugar RPG Maker 2000/2003",
};
/// RPG Maker XP/VX/VX Ace: mkxp-z (libretro, GPL-2.0+) con Nostalgist.js (MIT). Unos 45 MB.
pub const MKXPZ: Modulo = Modulo {
    nombre: "mkxpz",
    url: "https://github.com/cristianalexiszabala-code/REX/releases/download/motores/mkxpz-web.zip",
    necesarios: &["mkxp-z_libretro.wasm", "mkxp-z_libretro.js", "nostalgist.umd.js", "index.html"],
    titulo: "Listo: ya puedes jugar RPG Maker XP, VX y VX Ace",
};
/// Ren'Py 8 (Python 3) y Ren'Py 7 (Python 2, también juegos 6.x): Ren'Py Web oficial (MIT). 18 MB (8) y 9 MB (7).
pub const RENPY8: Modulo = Modulo {
    nombre: "renpy8",
    url: "https://github.com/cristianalexiszabala-code/REX/releases/download/motores/renpy8-web.zip",
    necesarios: &["renpy.wasm", "renpy.data", "renpy.js", "renpy-pre.js", "index.html", "motor/main.py"],
    titulo: "Listo: ya puedes jugar Ren'Py",
};
pub const RENPY7: Modulo = Modulo {
    nombre: "renpy7",
    url: "https://github.com/cristianalexiszabala-code/REX/releases/download/motores/renpy7-web.zip",
    necesarios: &["index.wasm", "index.js", "pyapp.data", "index.html", "motor/main.py"],
    titulo: "Listo: ya puedes jugar Ren'Py (juegos antiguos)",
};
/// Kirikiri/KAG: Kirikiri SDL2 (MIT) con la capa de compatibilidad de su KAG3 y la fuente Ume. Unos 5 MB.
pub const KIRIKIRI: Modulo = Modulo {
    nombre: "kirikiri",
    url: "https://github.com/cristianalexiszabala-code/REX/releases/download/motores/kirikiri-web.zip",
    necesarios: &["krkrsdl2.wasm", "krkrsdl2.js", "rex/KAGParser.tjs", "rex/PolyfillInitialize.tjs", "rex/MenuItem_stub.tjs", "rex/font.ttf"],
    titulo: "Listo: ya puedes jugar novelas Kirikiri",
};
/// AliceSoft System 4 (Evenicle, Rance 01/02/VI…): xsystem4 (GPL-2.0+) con la letra VL Gothic. Unos 5 MB.
pub const ALICESOFT: Modulo = Modulo {
    nombre: "alicesoft",
    url: "https://github.com/cristianalexiszabala-code/REX/releases/download/motores/alicesoft-web.zip",
    necesarios: &["xsystem4.wasm", "xsystem4.js", "xsystem4.data"],
    titulo: "Listo: ya puedes jugar los de AliceSoft",
};
pub fn modulo(n: Option<&str>) -> &'static Modulo {
    match n {
        Some("mkxpz") => &MKXPZ,
        Some("renpy8") => &RENPY8,
        Some("renpy7") => &RENPY7,
        Some("kirikiri") => &KIRIKIRI,
        Some("alicesoft") => &ALICESOFT,
        _ => &EASYRPG,
    }
}

pub fn dir_de<R: Runtime>(app: &AppHandle<R>, m: &Modulo) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("modulos").join(m.nombre))
}
pub fn dir_modulo<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    dir_de(app, &EASYRPG)
}

pub fn listo_de(dir: &Path, m: &Modulo) -> bool {
    m.necesarios.iter().all(|n| dir.join(n).is_file())
}
pub fn listo(dir: &Path) -> bool {
    listo_de(dir, &EASYRPG)
}

/// Igual que gencache (formato 2): claves en minúsculas; los archivos sin extensión,
/// salvo en la carpeta principal y los .ini/.po; "_dirname" con el nombre real de cada carpeta.
pub fn indice(raiz: &Path) -> Value {
    fn carpeta(p: &Path, prof: u32, primera: bool) -> Map<String, Value> {
        let mut r = Map::new();
        if prof == 0 {
            return r;
        }
        if !primera {
            r.insert("_dirname".into(), json!(p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()));
        }
        let Ok(rd) = fs::read_dir(p) else { return r };
        for e in rd.flatten() {
            let real = e.file_name().to_string_lossy().into_owned();
            if real == "_dirname" {
                continue;
            }
            let baja = real.to_lowercase();
            let ruta = e.path();
            if ruta.is_dir() {
                let dentro = carpeta(&ruta, prof - 1, false);
                if !dentro.is_empty() {
                    r.insert(baja, Value::Object(dentro));
                }
            } else if ruta.is_file() {
                let mantener = primera || baja.ends_with(".ini") || baja.ends_with(".po");
                let clave = if mantener {
                    if sin_ext(&baja) == "exfont" { "exfont".to_string() } else { baja }
                } else {
                    sin_ext(&baja).to_string()
                };
                r.insert(clave, json!(real));
            }
        }
        r
    }
    fn sin_ext(n: &str) -> &str {
        n.rfind('.').map_or(n, |i| &n[..i])
    }
    json!({ "metadata": { "version": 2, "date": "rex" }, "cache": Value::Object(carpeta(raiz, 4, true)) })
}

#[derive(Serialize, Clone)]
struct Avance {
    hechos: u64,
    total: u64,
    listo: bool,
}

#[tauri::command]
pub fn modulo_estado(app: AppHandle, modulo: Option<String>) -> Result<bool, String> {
    let m = self::modulo(modulo.as_deref());
    Ok(listo_de(&dir_de(&app, m)?, m))
}

/// Los motores viven en la Release fija «motores», para que la de cada versión solo traiga lo que se instala.
/// Si ahí todavía no está (404), se baja de la última versión, como antes.
pub(crate) async fn de_motores(url: &str) -> String {
    if url.contains("/releases/download/motores/") {
        if let Ok(r) = reqwest::Client::new().head(url).send().await {
            if r.status() == reqwest::StatusCode::NOT_FOUND { return url.replace("/releases/download/motores/", "/releases/latest/download/") }
        }
    }
    url.to_string()
}

/// Baja el módulo una vez (con avance) y lo deja en datos de la app.
#[tauri::command]
pub async fn modulo_bajar(app: AppHandle, modulo: Option<String>) -> Result<String, String> {
    let m = self::modulo(modulo.as_deref());
    let dir = dir_de(&app, m)?;
    if listo_de(&dir, m) {
        return Ok(m.titulo.into());
    }
    let mut r = reqwest::Client::new()
        .get(de_motores(m.url).await)
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| "No pude bajarlo (¿hay internet?).".to_string())?;
    let total = r.content_length().unwrap_or(0);
    let tmp = dir.with_extension("zip.part");
    fs::create_dir_all(dir.parent().unwrap()).map_err(|e| e.to_string())?;
    let mut f = fs::File::create(&tmp).map_err(|e| e.to_string())?;
    let mut hechos = 0u64;
    while let Some(trozo) = r.chunk().await.map_err(|_| "Se cortó la descarga. Prueba otra vez.".to_string())? {
        f.write_all(&trozo).map_err(|e| e.to_string())?;
        hechos += trozo.len() as u64;
        let _ = app.emit("modulo-avance", Avance { hechos, total, listo: false });
    }
    drop(f);
    let r = instalar_zip_de(&tmp, &dir, m);
    let _ = fs::remove_file(&tmp);
    r?;
    let _ = app.emit("modulo-avance", Avance { hechos, total, listo: true });
    Ok(m.titulo.into())
}

/// Saca el zip en una carpeta nueva y la cambia por la vieja solo si quedó completa.
pub fn instalar_zip(zip: &Path, dir: &Path) -> Result<(), String> {
    instalar_zip_de(zip, dir, &EASYRPG)
}
pub fn instalar_zip_de(zip: &Path, dir: &Path, m: &Modulo) -> Result<(), String> {
    let marca = m.necesarios[0];
    let nuevo = dir.with_extension("nuevo");
    let _ = fs::remove_dir_all(&nuevo);
    fs::create_dir_all(&nuevo).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(fs::File::open(zip).map_err(|e| e.to_string())?).map_err(|_| "El archivo del módulo está dañado".to_string())?;
    // La carpeta donde está index.wasm es la "raíz" del reproductor (venga o no dentro de otra).
    let mut prefijo: Option<PathBuf> = None;
    for i in 0..z.len() {
        let Ok(e) = z.by_index_raw(i) else { continue };
        if let Some(p) = e.enclosed_name().filter(|p| p.file_name().is_some_and(|n| n == marca)) {
            let padre = p.parent().map(Path::to_path_buf).unwrap_or_default();
            if prefijo.as_ref().is_none_or(|x| padre.components().count() < x.components().count()) {
                prefijo = Some(padre);
            }
        }
    }
    let prefijo = prefijo.ok_or("Al archivo del módulo le faltan piezas")?;
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = e.enclosed_name() else { continue };
        let Ok(rel) = rel.strip_prefix(&prefijo).map(Path::to_path_buf) else { continue };
        if e.is_dir() || rel.as_os_str().is_empty() {
            continue;
        }
        let destino = nuevo.join(&rel);
        if let Some(p) = destino.parent() {
            fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        let mut b = vec![];
        e.read_to_end(&mut b).map_err(|e| e.to_string())?;
        fs::write(&destino, b).map_err(|e| e.to_string())?;
    }
    if !listo_de(&nuevo, m) {
        let _ = fs::remove_dir_all(&nuevo);
        return Err("Al archivo del módulo le faltan piezas".into());
    }
    let _ = fs::remove_dir_all(dir);
    fs::rename(&nuevo, dir).map_err(|e| e.to_string())
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn indice_como_gencache() {
        let raiz = std::env::temp_dir().join(format!("rex_2k_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(raiz.join("CharSet")).unwrap();
        for (n, d) in [("RPG_RT.ldb", "x"), ("RPG_RT.ini", "x"), ("ExFont.png", "x"), ("CharSet/Hero1.png", "x"), ("CharSet/Mapa.ini", "x")] {
            fs::write(raiz.join(n), d).unwrap();
        }
        let v = indice(&raiz);
        let c = &v["cache"];
        assert_eq!(v["metadata"]["version"], 2);
        assert_eq!(c["rpg_rt.ldb"], "RPG_RT.ldb");
        assert_eq!(c["exfont"], "ExFont.png");
        assert_eq!(c["charset"]["_dirname"], "CharSet");
        assert_eq!(c["charset"]["hero1"], "Hero1.png");
        assert_eq!(c["charset"]["mapa.ini"], "Mapa.ini");
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn instala_el_reproductor() {
        let raiz = std::env::temp_dir().join(format!("rex_mod_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(&raiz).unwrap();
        let zp = raiz.join("e.zip");
        let mut z = zip::ZipWriter::new(fs::File::create(&zp).unwrap());
        for n in ["player/index.html", "player/index.js", "player/index.wasm", "player/LICENSE"] {
            z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"x").unwrap();
        }
        z.finish().unwrap();
        let d = raiz.join("easyrpg");
        instalar_zip(&zp, &d).unwrap();
        assert!(listo(&d) && d.join("LICENSE").is_file());
        let _ = fs::remove_dir_all(&raiz);
    }
}
