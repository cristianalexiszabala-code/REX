//! Qué imágenes tiene el juego, y cómo se le ponen y se le quitan las mejoradas.
use crate::directx;
use crate::imagen::Modo;
use crate::plugins_js::{escribir_plugins, leer_plugins};
use crate::rpa::{en_rpa, recorrer, Fuente};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::path::{Path, PathBuf};

const RPY: &str = include_str!("../../src-tauri/recursos/zzz_rex_texturas.rpy");
const PLUGIN: &str = include_str!("../../src-tauri/recursos/REX_Texturas.js");
const NOMBRE: &str = "REX_Texturas";
/// Marca de que la carpeta rex_hd es de REX (solo se borra si está).
const MARCA: &str = "rex.json";
/// Las que no se pudieron redibujar, una por renglón.
const NO: &str = "no.txt";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Motor { Renpy, Mv, Mz, Tyrano, Godot, Directx }

pub struct Textura {
    /// Ruta dentro del juego, como la pide el motor («images/bg uni.jpg», «img/tilesets/A1.png»).
    pub clave: String,
    pub modo: Modo,
    pub(crate) fuente: Fuente,
    pub(crate) tapada: bool,
}

pub struct Juego {
    pub motor: Motor,
    /// game/ en Ren'Py; la carpeta que tiene js/ y data/ en RPG Maker.
    pub raiz: PathBuf,
    pub texturas: Vec<Textura>,
    /// Solo en DirectX: el programa del juego y de dónde sale la .dll de REX.
    pub sitio: Option<directx::Sitio>,
    pub dll: Option<PathBuf>,
}

/// Lo más que puede gastar el gancho, en MB: memoria de la gráfica (él la baja según la que haya)
/// y disco para anotar.
const MEMORIA_MB: u32 = 2048;
const VISTAS_MB: u32 = 1500;
/// Filtro anisotrópico que pone el gancho (suelos y paredes vistos de lado).
const FILTRO: u32 = 8;

impl Textura {
    /// La imagen entera, lista para redibujar.
    pub fn imagen(&self) -> Option<image::RgbaImage> {
        if self.modo == Modo::Grafica { return directx::abrir(&self.fuente.archivo); }
        Some(image::ImageReader::new(std::io::Cursor::new(self.bytes().ok()?)).with_guessed_format().ok()?.decode().ok()?.into_rgba8())
    }

    /// (en las de la gráfica, si es la mejorada se dice cuánto medía la original)
    pub fn medidas_rxt(&self) -> Option<(u32, u32)> {
        let c = directx::medir(&self.fuente.archivo)?;
        let n = if self.fuente.archivo.parent()?.ends_with("mejoradas") { 2 } else { 1 };
        Some((c.ancho / n, c.alto / n))
    }

    pub fn bytes(&self) -> Result<Vec<u8>, String> { self.primeros(u64::MAX) }

    /// El archivo donde está (en Ren'Py puede ser el .rpa que la trae).
    pub fn archivo(&self) -> &Path { &self.fuente.archivo }

    /// ¿La imagen es un archivo suelto, y no un trozo de un .rpa?
    pub fn suelta(&self) -> bool { self.fuente.desde == 0 && self.fuente.prefijo.is_empty() && ext(&self.fuente.archivo.to_string_lossy()) != "rpa" }

    /// RPG Maker con la imagen tapada (.rpgmvp, .png_).
    pub fn tapada(&self) -> bool { self.tapada }

    /// Solo el comienzo: para medir miles de imágenes sin leer el juego entero.
    pub fn primeros(&self, n: u64) -> Result<Vec<u8>, String> {
        let mut b = self.fuente.leer(0, n).map_err(|e| e.to_string())?;
        if self.tapada && b.len() > 32 {
            // RPG Maker solo tapa los 16 primeros bytes, que en todo PNG son los mismos.
            b.drain(..16);
            b[..16].copy_from_slice(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
        }
        Ok(b)
    }
}

pub(crate) fn suelto(p: &Path) -> Fuente {
    Fuente { archivo: p.to_path_buf(), desde: 0, largo: fs::metadata(p).map(|m| m.len()).unwrap_or(0), prefijo: vec![] }
}

fn ext(s: &str) -> String {
    s.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default()
}

/// Busca el juego en la carpeta o hasta dos niveles adentro (carpetas de más al descomprimir).
fn raiz(carpeta: &Path, nivel: u8) -> Option<(Motor, PathBuf)> {
    for r in [carpeta.to_path_buf(), carpeta.join("www")] {
        if r.join("js/rmmz_core.js").is_file() { return Some((Motor::Mz, r)); }
        if r.join("js/rpg_core.js").is_file() { return Some((Motor::Mv, r)); }
        if r.join("index.html").is_file() && r.join("tyrano").is_dir() && r.join("data/scenario").is_dir() { return Some((Motor::Tyrano, r)); }
    }
    if carpeta.join("renpy").is_dir() && carpeta.join("game").is_dir() {
        return Some((Motor::Renpy, carpeta.join("game")));
    }
    if crate::godot::detectar(carpeta).is_some() { return Some((Motor::Godot, carpeta.to_path_buf())); }
    if nivel == 0 { return None; }
    let mut d: Vec<_> = fs::read_dir(carpeta).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    d.sort();
    d.iter().find_map(|p| raiz(p, nivel - 1))
}

pub fn abrir(carpeta: &Path) -> Option<Juego> {
    let (motor, raiz) = raiz(carpeta, 2)?;
    let mut texturas = match motor {
        Motor::Renpy => de_renpy(&raiz),
        Motor::Tyrano => crate::tyrano::texturas(&raiz),
        Motor::Godot => crate::godot::texturas(&raiz),
        _ => de_rpgmaker(&raiz),
    };
    if let Ok(no) = fs::read_to_string(raiz.join("rex_hd").join(NO)) {
        let no: std::collections::HashSet<&str> = no.lines().collect();
        texturas.retain(|t| !no.contains(t.clave.as_str()));
    }
    texturas.sort_by(|a, b| a.clave.cmp(&b.clave));
    Some(Juego { motor, raiz, texturas, sitio: None, dll: None })
}

/// Como `abrir`, pero con las imágenes que pueden traer texto: en RPG Maker MV/MZ la lista es otra.
pub fn abrir_para_texto(carpeta: &Path) -> Option<Juego> {
    let mut j = abrir(carpeta)?;
    if matches!(j.motor, Motor::Mv | Motor::Mz) {
        const CARPETAS: &[&str] = &["pictures", "titles1", "titles2", "system", "parallaxes", "battlebacks1", "battlebacks2", "tilesets", "enemies"];
        // De system: ventanas, iconos y dibujitos sueltos no traen texto que traducir.
        const NO: &[&str] = &["window", "iconset", "balloon", "states", "buttonset"];
        j.texturas = de_rpgmaker_en(&j.raiz, CARPETAS);
        j.texturas.retain(|t| {
            let Some(n) = t.clave.strip_prefix("img/system/") else { return true };
            let n = n.to_lowercase();
            !(NO.iter().any(|x| n == format!("{x}.png")) || n.starts_with("shadow") || n.starts_with("weapons"))
        });
        j.texturas.sort_by(|a, b| a.clave.cmp(&b.clave));
    }
    Some(j)
}

/// Un juego de DirectX 11 o 9. `dll` = la de REX para ese juego (su DirectX, 32 o 64 bits).
pub fn abrir_directx(sitio: directx::Sitio, dll: Option<PathBuf>) -> Juego {
    let hd = sitio.carpeta.join("rex_hd");
    let mut m = BTreeMap::new();
    for d in ["vistas", "mejoradas"] {
        for e in fs::read_dir(hd.join(d)).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            // Las vacías son las que ya se miraron y no son dibujos.
            if n.ends_with(".rxt") && e.metadata().is_ok_and(|m| m.len() > 20) { m.insert(n, e.path()); }
        }
    }
    let texturas = m.into_iter().map(|(clave, p)| Textura { clave, modo: Modo::Grafica, fuente: suelto(&p), tapada: false }).collect();
    Juego { motor: Motor::Directx, raiz: sitio.carpeta.clone(), texturas, sitio: Some(sitio), dll }
}

/// Ren'Py: las imágenes tal como vienen dentro de los .rpa, aunque un archivo suelto las tape.
pub fn en_los_rpa(game: &Path) -> BTreeMap<String, Textura> {
    en_rpa(game.parent().unwrap_or(game)).0.into_iter().map(|(clave, fuente)| (clave.clone(), Textura { clave, modo: Modo::Entera, fuente, tapada: false })).collect()
}

fn de_renpy(game: &Path) -> Vec<Textura> {
    let sirve = |n: &str| {
        let m = n.to_lowercase();
        matches!(ext(&m).as_str(), "png" | "jpg" | "jpeg" | "webp") && !m.starts_with("rex_hd/") && !m.starts_with("rex_img/") && !m.starts_with("cache/") && !m.starts_with("saves/") && !m.contains('@')
    };
    // Primero los .rpa; un archivo suelto con el mismo nombre manda, como en Ren'Py.
    let mut m: BTreeMap<String, Fuente> = en_rpa(game.parent().unwrap_or(game)).0.into_iter().filter(|(n, _)| sirve(n)).collect();
    recorrer(game, game, &mut |rel, p| if sirve(rel) { m.insert(rel.to_string(), suelto(p)); });
    m.into_iter().map(|(clave, fuente)| Textura { clave, modo: Modo::Entera, fuente, tapada: false }).collect()
}

fn de_rpgmaker(raiz: &Path) -> Vec<Textura> {
    // img/system y img/faces van por otro camino dentro del juego (las copia a sus ventanas): no ganarían.
    const CARPETAS: &[&str] = &["animations", "battlebacks1", "battlebacks2", "characters", "enemies", "parallaxes", "pictures", "sv_actors", "sv_enemies", "tilesets", "titles1", "titles2"];
    de_rpgmaker_en(raiz, CARPETAS)
}

fn de_rpgmaker_en(raiz: &Path, carpetas: &[&str]) -> Vec<Textura> {
    let lado = fs::read(raiz.join("data/System.json")).ok().and_then(|b| serde_json::from_slice::<Value>(&b).ok())
        .and_then(|s| s["tileSize"].as_u64()).filter(|t| (16..=96).contains(t) && t % 2 == 0).unwrap_or(48) as u32;
    // Los cuatro primeros conjuntos de un tileset (A1-A4) son piezas automáticas de media casilla.
    let mut modos: HashMap<String, Modo> = HashMap::new();
    if let Some(Value::Array(ts)) = fs::read(raiz.join("data/Tilesets.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
        for t in &ts {
            for (i, n) in t["tilesetNames"].as_array().into_iter().flatten().enumerate() {
                if let (Some(n), true) = (n.as_str(), i < 4) { modos.insert(n.to_lowercase(), Modo::Sueltas(lado / 2)); }
            }
        }
    }
    let mut v = vec![];
    for c in carpetas {
        recorrer(raiz, &raiz.join("img").join(c), &mut |rel, p| {
            let e = ext(rel);
            let tapada = matches!(e.as_str(), "rpgmvp" | "png_");
            if !tapada && e != "png" { return; }
            let sin = &rel[..rel.len() - e.len() - 1];
            let modo = if *c == "tilesets" {
                let n = sin.rsplit('/').next().unwrap_or(sin).to_lowercase();
                modos.get(&n).copied().unwrap_or(Modo::Casillas(lado))
            } else { Modo::Entera };
            v.push(Textura { clave: format!("{sin}.png"), modo, fuente: suelto(p), tapada });
        });
    }
    v
}

impl Juego {
    /// d3d11.dll o d3d9.dll, según con qué dibuje el juego.
    pub fn dll_directx(&self) -> &'static str { directx::dll(self.sitio.as_ref().map_or(11, |s| s.version)) }

    pub fn carpeta_hd(&self) -> PathBuf { self.raiz.join("rex_hd") }

    pub fn destino(&self, clave: &str) -> PathBuf {
        if self.motor == Motor::Directx { return self.carpeta_hd().join("mejoradas").join(clave); }
        self.carpeta_hd().join(format!("{clave}.webp"))
    }

    /// Ya no hace falta la copia anotada: o está la mejorada, o no era un dibujo (queda vacía
    /// para que el gancho no la vuelva a anotar).
    pub fn soltar(&self, t: &Textura, hecha: bool) {
        if self.motor != Motor::Directx { return; }
        let p = self.carpeta_hd().join("vistas").join(&t.clave);
        let _ = if hecha { fs::remove_file(p) } else { fs::write(p, b"") };
    }

    /// No se vuelven a intentar (hasta borrar las mejoradas de este juego).
    pub fn descartar(&self, v: &[&Textura]) {
        if self.motor == Motor::Directx { return v.iter().for_each(|t| self.soltar(t, false)); }
        if v.is_empty() { return; }
        let p = self.carpeta_hd().join(NO);
        let mut t = fs::read_to_string(&p).unwrap_or_default();
        for x in v { t += &x.clave; t.push('\n'); }
        let _ = fs::write(p, t);
    }

    /// Crea rex_hd con su marca. Si ya había una carpeta así que no es de REX, no la usa.
    pub fn preparar(&self) -> Result<(), String> {
        let d = self.carpeta_hd();
        if d.join(MARCA).is_file() { return Ok(()); }
        if d.exists() { return Err("El juego ya tiene una carpeta «rex_hd» que no es de REX".into()); }
        fs::create_dir_all(&d).and_then(|_| fs::write(d.join(MARCA), "{}")).map_err(|e| format!("No pude escribir en la carpeta del juego: {e}"))
    }

    pub fn hechas(&self) -> Vec<&Textura> { self.texturas.iter().filter(|t| self.destino(&t.clave).is_file()).collect() }

    pub fn puesto(&self) -> bool {
        match self.motor {
            Motor::Renpy => self.raiz.join("zzz_rex_texturas.rpy").is_file(),
            Motor::Directx => self.carpeta_hd().join("gancho.txt").is_file() && self.con_dll(),
            Motor::Tyrano => crate::tyrano::puesto(&self.raiz),
            Motor::Godot => crate::godot::puesto(&self.raiz),
            _ => leer_plugins(&self.raiz.join("js/plugins.js")).is_ok_and(|(_, l, _)| l.iter().any(|p| p["name"] == NOMBRE)),
        }
    }

    /// Solo Godot: abre el juego para saber qué imágenes tiene (hay que volver a `abrir` después).
    pub fn leer(&self, parar: &dyn Fn() -> bool) -> Result<(), String> {
        if self.motor != Motor::Godot { return Ok(()); }
        self.preparar()?;
        // Un juego grande tarda en abrir todas sus escenas.
        crate::godot::leer(&self.raiz, std::time::Duration::from_secs(300), parar)
    }

    /// ¿Está la .dll de REX junto al juego? La comparten las texturas y los rayos.
    fn con_dll(&self) -> bool { directx::es_nuestra(&self.raiz.join(self.dll_directx())) }

    /// La pieza de REX y dónde va, si ese sitio no lo ocupa otro programa.
    fn dll_libre(&self) -> Result<(&PathBuf, PathBuf), String> {
        let (de, a) = (self.dll.as_ref().ok_or("Falta la pieza de REX para juegos de DirectX. Reinstala REX.")?, self.raiz.join(self.dll_directx()));
        if a.exists() && !directx::es_nuestra(&a) { return Err(format!("Este juego ya tiene otra {} (un mod como ReShade o DXVK). REX no la reemplaza.", self.dll_directx())); }
        Ok((de, a))
    }

    fn copiar_dll(&self) -> Result<(), String> {
        let (de, a) = self.dll_libre()?;
        fs::copy(de, a).map(|_| ()).map_err(|e| format!("No pude escribir en la carpeta del juego: {e}. Ciérralo e inténtalo de nuevo."))
    }

    /// Qué tan fuerte lleva el ray tracing (0 = apagado). Solo DirectX.
    pub fn rayos(&self) -> u32 {
        if self.motor != Motor::Directx || !self.con_dll() { return 0; }
        fs::read_to_string(self.carpeta_hd().join("rayos.txt")).ok().and_then(|t| t.lines().find_map(|l| l.strip_prefix("nivel=")?.trim().parse().ok())).unwrap_or(0)
    }

    pub fn poner_rayos(&self, nivel: u32) -> Result<(), String> {
        if self.motor != Motor::Directx { return Err("El ray tracing es solo para juegos 3D de DirectX 9 y 11".into()); }
        if nivel > 0 { self.dll_libre()?; self.preparar()?; }
        let hd = self.carpeta_hd();
        let _ = fs::remove_file(hd.join("rayos_estado.txt"));
        if nivel > 0 {
            fs::write(hd.join("rayos.txt"), format!("nivel={}\n", nivel.min(3))).map_err(|e| e.to_string())?;
            return self.copiar_dll();
        }
        borrar(hd.join("rayos.txt"))?;
        if !self.puesto() && self.con_dll() { borrar(self.raiz.join(self.dll_directx()))?; }
        Ok(())
    }

    /// Le dice al juego que use las mejoradas que haya hasta ahora.
    pub fn poner(&self) -> Result<(), String> {
        if self.motor == Motor::Renpy {
            return fs::write(self.raiz.join("zzz_rex_texturas.rpy"), RPY).map_err(|e| e.to_string());
        }
        if self.motor == Motor::Directx {
            self.dll_libre()?;
            self.preparar()?;
            let hd = self.carpeta_hd();
            for d in ["vistas", "mejoradas"] { fs::create_dir_all(hd.join(d)).map_err(|e| e.to_string())?; }
            fs::write(hd.join("gancho.txt"), format!("memoria={MEMORIA_MB}\nvistas={VISTAS_MB}\nfiltro={FILTRO}\ndirectx={}\n", self.sitio.as_ref().map_or(11, |s| s.version))).map_err(|e| e.to_string())?;
            return self.copiar_dll();
        }
        if self.motor == Motor::Godot { return crate::godot::poner(&self.raiz); }
        if self.motor == Motor::Tyrano {
            let hechas: Vec<_> = self.hechas().iter().map(|t| (t.clave.as_str(), self.destino(&t.clave))).collect();
            return crate::tyrano::poner(&self.raiz, &hechas);
        }
        let lista: serde_json::Map<String, Value> = self.hechas().iter().map(|t| (t.clave.to_lowercase(), json!(format!("{}.webp", t.clave)))).collect();
        let (a, b) = (PLUGIN.find("/*REX_LISTA*/").ok_or("plantilla")?, PLUGIN.find("/*FIN*/").ok_or("plantilla")?);
        let js = format!("{}{}{}", &PLUGIN[..a], Value::Object(lista), &PLUGIN[b + 7..]);
        let pj = self.raiz.join("js/plugins.js");
        let (antes, mut l, despues) = leer_plugins(&pj)?;
        fs::write(self.raiz.join(format!("js/plugins/{NOMBRE}.js")), js).map_err(|e| e.to_string())?;
        if !l.iter().any(|p| p["name"] == NOMBRE) {
            l.push(json!({ "name": NOMBRE, "status": true, "description": "REX: texturas mejoradas", "parameters": {} }));
            escribir_plugins(&pj, &antes, &l, &despues)?;
        }
        Ok(())
    }

    /// Si REX trae una pieza más nueva que la que tiene puesta el juego, la cambia (con el juego
    /// abierto no se puede: será la próxima vez).
    pub fn al_dia(&self) {
        let rayos = self.rayos() > 0;
        if !self.puesto() && !rayos { return; }
        let viejo = match self.motor {
            Motor::Directx => self.dll.as_ref().is_some_and(|d| fs::read(d).ok().is_some_and(|b| fs::read(self.raiz.join(self.dll_directx())).ok() != Some(b))),
            Motor::Renpy => fs::read_to_string(self.raiz.join("zzz_rex_texturas.rpy")).ok().as_deref() != Some(RPY),
            _ => false,
        };
        if viejo { let _ = if rayos && !self.puesto() { self.copiar_dll() } else { self.poner() }; }
    }

    /// El juego vuelve a verse como siempre. Las imágenes hechas se conservan.
    pub fn quitar(&self) -> Result<(), String> {
        if self.motor == Motor::Renpy {
            borrar(self.raiz.join("zzz_rex_texturas.rpy"))?;
            return borrar(self.raiz.join("zzz_rex_texturas.rpyc"));
        }
        if self.motor == Motor::Directx {
            // Con los rayos puestos la .dll se queda: sin gancho.txt ya no toca las texturas.
            if self.rayos() == 0 && self.con_dll() { borrar(self.raiz.join(self.dll_directx()))?; }
            return borrar(self.carpeta_hd().join("gancho.txt"));
        }
        if self.motor == Motor::Godot { return crate::godot::quitar(&self.raiz); }
        if self.motor == Motor::Tyrano { return crate::tyrano::quitar(&self.raiz); }
        let pj = self.raiz.join("js/plugins.js");
        let (antes, mut l, despues) = leer_plugins(&pj)?;
        let n = l.len();
        l.retain(|p| p["name"] != NOMBRE);
        if l.len() != n { escribir_plugins(&pj, &antes, &l, &despues)?; }
        borrar(self.raiz.join(format!("js/plugins/{NOMBRE}.js")))
    }

    /// Quita todo y libera el espacio.
    pub fn borrar(&self) -> Result<(), String> {
        self.quitar()?;
        let (d, rayos) = (self.carpeta_hd(), self.rayos());
        if d.join(MARCA).is_file() { fs::remove_dir_all(&d).map_err(|e| e.to_string())?; }
        if rayos > 0 { self.poner_rayos(rayos)?; }
        Ok(())
    }
}

fn borrar(p: PathBuf) -> Result<(), String> {
    match fs::remove_file(&p) {
        Err(e) if p.exists() => Err(format!("No pude quitar {}: {e}. Cierra el juego e inténtalo de nuevo.", p.display())),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn carpeta(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_texturas_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn pon(d: &Path, rel: &str, b: &[u8]) {
        let p = d.join(rel);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b).unwrap();
    }

    #[test]
    fn rpg_maker_lista_pone_y_quita_sin_dejar_rastro() {
        let d = carpeta("mv");
        let plugins = "// Generated by RPG Maker.\nvar $plugins =\n[\n{\"name\":\"Otro\",\"status\":true,\"description\":\"\",\"parameters\":{}}\n];\n";
        pon(&d, "www/js/rpg_core.js", b"");
        pon(&d, "www/js/plugins.js", plugins.as_bytes());
        pon(&d, "www/js/plugins/Otro.js", b"");
        pon(&d, "www/data/Tilesets.json", br#"[null,{"tilesetNames":["Agua","","","","Piso","Cosas","","",""]}]"#);
        let png: Vec<u8> = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDRresto del png....".to_vec();
        let mut tapado = b"RPGMV\0\0\0\0\x03\x01\0\0\0\0\0".to_vec();
        tapado.extend(png.iter().enumerate().map(|(i, b)| if i < 16 { b ^ 0x5a } else { *b }));
        pon(&d, "www/img/tilesets/Agua.rpgmvp", &tapado);
        pon(&d, "www/img/tilesets/Cosas.png", &png);
        pon(&d, "www/img/pictures/Ana Feliz.png", &png);
        pon(&d, "www/img/system/Window.png", &png);
        let j = abrir(&d).unwrap();
        assert_eq!(j.motor, Motor::Mv);
        let v: Vec<_> = j.texturas.iter().map(|t| (t.clave.as_str(), t.modo)).collect();
        assert_eq!(v, [("img/pictures/Ana Feliz.png", Modo::Entera), ("img/tilesets/Agua.png", Modo::Sueltas(24)), ("img/tilesets/Cosas.png", Modo::Casillas(48))]);
        assert_eq!(j.texturas[1].bytes().unwrap(), png, "se destapa sin la llave");
        j.preparar().unwrap();
        pon(&d, "www/rex_hd/img/pictures/Ana Feliz.png.webp", b"x");
        j.poner().unwrap();
        j.poner().unwrap();
        assert!(j.puesto());
        let js = fs::read_to_string(d.join("www/js/plugins/REX_Texturas.js")).unwrap();
        assert!(js.contains(r#"{"img/pictures/ana feliz.png":"img/pictures/Ana Feliz.png.webp"}"#));
        j.borrar().unwrap();
        assert!(!j.puesto() && !j.carpeta_hd().exists() && !d.join("www/js/plugins/REX_Texturas.js").exists());
        assert_eq!(fs::read_to_string(d.join("www/js/plugins.js")).unwrap(), plugins);
    }

    #[test]
    fn tyrano_pone_y_quita_sin_dejar_rastro_y_convive_con_el_menu() {
        let d = carpeta("ty");
        let html = "<html><body>\r\n<script src=\"a.js\"></script>\n<script src=\"./data/others/REX_Menu_tyrano.js\"></script><!--REX-->\n</body></html>\n";
        pon(&d, "index.html", html.as_bytes());
        pon(&d, "tyrano/libs.js", b"");
        pon(&d, "data/scenario/first.ks", b"");
        pon(&d, "data/others/REX_Menu_tyrano.js", b"menu");
        image::RgbImage::new(4, 4).save({ pon(&d, "data/bgimage/x", b""); d.join("data/bgimage/Room Uno.png") }).unwrap();
        pon(&d, "data/fgimage/anim.png", b"\x89PNG....acTL....");
        pon(&d, "data/image/a.gif", b"GIF89a");
        let j = abrir(&d).unwrap();
        assert_eq!(j.motor, Motor::Tyrano);
        assert_eq!(j.texturas.iter().map(|t| t.clave.as_str()).collect::<Vec<_>>(), ["data/bgimage/Room Uno.png"]);
        j.preparar().unwrap();
        pon(&d, "rex_hd/data/bgimage/x", b"");
        image::RgbImage::new(8, 8).save(j.destino("data/bgimage/Room Uno.png")).unwrap();
        j.poner().unwrap();
        j.poner().unwrap();
        assert!(j.puesto());
        assert_eq!(fs::read_to_string(d.join("index.html")).unwrap().matches("REX-TEXTURAS").count(), 1);
        let js = fs::read_to_string(d.join("data/others/REX_Texturas_tyrano.js")).unwrap();
        assert!(js.contains(r#"{"data/bgimage/room uno.png":["data/bgimage/Room Uno.png.webp",4,4]}"#));
        j.borrar().unwrap();
        assert!(!j.puesto() && !j.carpeta_hd().exists());
        assert_eq!(fs::read_to_string(d.join("index.html")).unwrap(), html);
        assert!(d.join("data/others/REX_Menu_tyrano.js").is_file() && !d.join("data/others/REX_Texturas_tyrano.js").exists());
    }

    #[test]
    fn godot_convive_con_el_traductor_y_quita_sin_dejar_rastro() {
        let d = carpeta("godot");
        pon(&d, "juego.pck", b"GDPC\x02\0\0\0\x04\0\0\0resto");
        pon(&d, "rex_hd/rex.json", b"{}");
        pon(&d, "rex_hd/lista.json", br#"{"res://a.png":{},"res://../fuera":{}}"#);
        pon(&d, "rex_hd/originales/a.png.png", b"x");
        let j = abrir(&d).unwrap();
        assert_eq!(j.motor, Motor::Godot);
        assert_eq!(j.texturas.iter().map(|t| t.clave.as_str()).collect::<Vec<_>>(), ["a.png"]);
        let cfg = d.join("override.cfg");
        // Sin override.cfg propio, y con uno suyo (CRLF y sin salto final).
        j.poner().unwrap();
        assert!(j.puesto());
        j.quitar().unwrap();
        assert!(!cfg.exists());
        let suyo = "[display]\r\nwindow/size/width=800";
        fs::write(&cfg, suyo).unwrap();
        j.poner().unwrap();
        j.poner().unwrap();
        j.quitar().unwrap();
        assert_eq!(fs::read_to_string(&cfg).unwrap(), suyo);
        // El traductor puso su línea después: quitar las texturas no se la lleva.
        j.poner().unwrap();
        let con = crate::godot::con_linea(&fs::read_to_string(&cfg).unwrap(), "REXTraductor=\"*x\"");
        fs::write(&cfg, con).unwrap();
        j.quitar().unwrap();
        let t = fs::read_to_string(&cfg).unwrap();
        assert!(t.contains("REXTraductor=") && !t.contains("REXTexturas") && t.contains("width=800"));
    }

    /// Con un juego exportado de verdad: GODOT_JUEGO=carpeta cargo test godot_real -- --ignored
    #[test]
    #[ignore]
    fn godot_real() {
        let d = PathBuf::from(std::env::var("GODOT_JUEGO").unwrap());
        abrir(&d).unwrap().leer(&|| false).unwrap();
        assert!(!d.join("override.cfg").exists());
        let j = abrir(&d).unwrap();
        for t in &j.texturas {
            let im = image::load_from_memory(&t.bytes().unwrap()).unwrap().into_rgba8();
            let doble = image::imageops::resize(&im, im.width() * 2, im.height() * 2, image::imageops::FilterType::Nearest);
            fs::write(j.destino(&t.clave), &*webp::Encoder::from_rgba(&doble, doble.width(), doble.height()).encode_lossless()).unwrap();
        }
        j.poner().unwrap();
        println!("{} imágenes: {:?}", j.texturas.len(), j.texturas.iter().map(|t| &t.clave).collect::<Vec<_>>());
    }

    #[test]
    fn renpy_lista_y_respeta_una_carpeta_ajena() {
        let d = carpeta("rp");
        pon(&d, "Juego/renpy/x.py", b"");
        for f in ["images/bg uni.jpg", "gui/window.png", "cache/im-1.png", "images/a@2.png", "script.rpyc"] { pon(&d.join("Juego/game"), f, b"1"); }
        let j = abrir(&d).unwrap();
        assert_eq!(j.texturas.iter().map(|t| t.clave.as_str()).collect::<Vec<_>>(), ["gui/window.png", "images/bg uni.jpg"]);
        pon(&d, "Juego/game/rex_hd/mio.txt", b"no borrar");
        assert!(j.preparar().is_err());
        j.borrar().unwrap();
        assert!(d.join("Juego/game/rex_hd/mio.txt").is_file());
    }

    #[test]
    fn rayos_y_texturas_comparten_la_dll() {
        let d = std::env::temp_dir().join(format!("rex_rayos_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(d.join("juego")).unwrap();
        fs::write(d.join("rex.dll"), b"xx rex_gancho_buscar xx").unwrap();
        let j = abrir_directx(directx::Sitio { carpeta: d.join("juego"), exe: "a.exe".into(), de_64: true, version: 11 }, Some(d.join("rex.dll")));
        let dll = d.join("juego/d3d11.dll");
        j.poner_rayos(2).unwrap();
        assert!(j.rayos() == 2 && !j.puesto() && dll.is_file());
        j.poner().unwrap();
        j.quitar().unwrap();
        assert!(j.rayos() == 2 && !j.puesto() && dll.is_file());
        j.poner().unwrap();
        j.poner_rayos(0).unwrap();
        assert!(j.rayos() == 0 && j.puesto() && dll.is_file());
        j.quitar().unwrap();
        assert!(!dll.exists());
        j.poner_rayos(3).unwrap();
        j.borrar().unwrap();
        assert_eq!(j.rayos(), 3);
        j.poner_rayos(0).unwrap();
        assert!(!dll.exists());
        // La de otro programa no se toca.
        fs::write(&dll, b"reshade").unwrap();
        assert!(j.poner_rayos(1).is_err() && fs::read(&dll).unwrap() == b"reshade" && !d.join("juego/rex_hd/rayos.txt").exists());
        fs::remove_dir_all(&d).unwrap();
    }
}
