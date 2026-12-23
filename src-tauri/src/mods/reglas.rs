//! Gestor de mods: dónde va cada archivo de un mod según el motor (v0.40) — CAZU — GPL-3.0-or-later
//! No toca el disco del juego: mira nombres y devuelve un plan (archivo del mod → sitio en el juego).
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Familia { GtaV, Rdr2, RageViejo, GtaClasico, Unity, Unreal, RenPy, RpgMv, RpgViejo, KiriKiri, Bethesda, Cyberpunk, Witcher3, Otro }
use Familia::*;

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    /// (ruta dentro del mod, ruta dentro del juego), siempre con «/». «{orden}» se cambia por su turno.
    pub archivos: Vec<(String, String)>,
    /// RPG Maker MV/MZ: entradas para js/plugins.js (sin nombre repetido).
    pub plugins: Vec<serde_json::Value>,
    /// Cosas que el jugador debe saber de este mod.
    pub ojo: Vec<String>,
}

/// Programa que carga los mods de un juego. REX lo reconoce y enlaza su página; no lo trae dentro.
#[derive(Serialize, Clone, Debug)]
pub struct Cargador {
    pub id: &'static str,
    pub nombre: &'static str,
    pub para: &'static str,
    pub listo: bool,
    /// Un mod puesto lo necesita y no está.
    pub hace_falta: bool,
}

/// Únicas páginas que abre el gestor.
pub const PAGINAS: &[(&str, &str)] = &[
    ("scripthookv", "https://www.dev-c.com/gtav/scripthookv/"),
    ("scripthookrdr2", "https://www.dev-c.com/rdr2/scripthookrdr2/"),
    ("shvdn", "https://github.com/scripthookvdotnet/scripthookvdotnet/releases"),
    ("shvdn_enhanced", "https://github.com/Chiheb-Bacha/ScriptHookVDotNetEnhanced/releases"),
    ("openiv", "https://openiv.com/"),
    ("openrpf", "https://www.gta5-mods.com/tools/openrpf-openiv-asi-for-gta-v-enhanced"),
    ("lml", "https://www.lcpdfr.com/lml/wiki/"),
    ("asi", "https://github.com/ThirteenAG/Ultimate-ASI-Loader/releases"),
    ("modloader", "https://github.com/thelink2012/modloader/releases"),
    ("cleo", "https://cleo.li/"),
    ("bepinex", "https://github.com/BepInEx/BepInEx/releases"),
    ("melonloader", "https://github.com/LavaGang/MelonLoader/releases"),
    ("ue4ss", "https://github.com/UE4SS-RE/RE-UE4SS/releases"),
    ("rockstar_mods", "https://support.rockstargames.com/articles/5NVOAYjcTomO8v6SX2k76k/pc-single-player-mods"),
    ("rockstar_battleye", "https://support.rockstargames.com/articles/1nenwhZlVrJY6CTFeSS2Fx/grand-theft-auto-online-battleye-faq"),
    ("buscar_gta5", "https://www.gta5-mods.com/"),
    ("buscar_rdr2", "https://www.nexusmods.com/reddeadredemption2/mods/"),
    ("buscar", "https://www.nexusmods.com/"),
];

/// Familia por el motor que detectó motores.rs y por archivos que delatan juegos concretos.
pub fn familia(motor: &str, juego: &Path) -> Familia {
    let m = motor.to_lowercase();
    let hay = |r: &str| buscar(juego, r).is_some();
    if m.contains("rage") {
        return if m.contains("gta v") || hay("GTA5.exe") || hay("GTA5_Enhanced.exe") { GtaV } else if m.contains("redemption 2") || hay("RDR2.exe") { Rdr2 } else { RageViejo };
    }
    if m.contains("renderware") { return GtaClasico; }
    if hay("bin/x64/Cyberpunk2077.exe") { return Cyberpunk; }
    if hay("bin/x64/witcher3.exe") || hay("bin/x64_dx12/witcher3.exe") { return Witcher3; }
    if ["Data/Skyrim.esm", "Data/Fallout4.esm", "Data/FalloutNV.esm", "Data/Fallout3.esm", "Data/Oblivion.esm", "Data/Starfield.esm"].iter().any(|r| hay(r)) { return Bethesda; }
    if m.starts_with("unity") { return Unity; }
    if m.starts_with("unreal") { return Unreal; }
    if m.starts_with("ren'py") { return RenPy; }
    if m.starts_with("rpg maker mv") || m.starts_with("rpg maker mz") { return RpgMv; }
    if m.starts_with("rpg maker") { return RpgViejo; }
    if m.starts_with("kirikiri") { return KiriKiri; }
    Otro
}

/// Busca una ruta relativa sin distinguir mayúsculas (en Linux el disco sí las distingue).
pub fn buscar(base: &Path, rel: &str) -> Option<PathBuf> {
    let mut p = base.to_path_buf();
    for parte in rel.split('/').filter(|x| !x.is_empty()) {
        let directo = p.join(parte);
        p = if directo.exists() { directo } else {
            fs::read_dir(&p).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(parte))?.path()
        };
    }
    Some(p)
}

/// Ruta relativa segura: sin «..», sin unidad, sin flujos «:» ni nombres raros de Windows.
pub fn segura(rel: &str) -> bool {
    !rel.is_empty() && rel.split('/').all(|p| {
        let raiz = p.split('.').next().unwrap_or("").to_lowercase();
        !p.is_empty() && p != "." && p != ".." && !p.ends_with([' ', '.']) && !p.contains(['\\', ':', '*', '?', '"', '<', '>', '|', '\0'])
            && !["con", "prn", "aux", "nul"].contains(&raiz.as_str())
    })
}

fn ext(r: &str) -> String { nombre_de(r).rsplit_once('.').map(|x| x.1.to_lowercase()).unwrap_or_default() }
fn nombre_de(r: &str) -> &str { r.rsplit('/').next().unwrap_or(r) }
fn raiz_de(r: &str) -> String { let n = nombre_de(r); n.rsplit_once('.').map_or(n, |x| x.0).to_lowercase() }
fn carpeta_de(r: &str) -> &str { r.rsplit_once('/').map_or("", |x| x.0) }
fn bajo<'a>(r: &'a str, dir: &str) -> Option<&'a str> { if dir.is_empty() { Some(r) } else { r.strip_prefix(dir)?.strip_prefix('/') } }

/// Léeme, licencias, capturas y restos: nunca van al juego.
fn sobra(r: &str) -> bool {
    let b = r.to_lowercase();
    let n = raiz_de(r);
    b.starts_with("__macosx/") || b.contains("/__macosx/") || b.split('/').any(|p| p == "fomod" || p == "sdk")
        || ["thumbs.db", "desktop.ini", ".ds_store"].contains(&nombre_de(&b))
        || matches!(ext(r).as_str(), "url" | "md" | "pdf" | "rtf" | "html" | "htm" | "docx" | "h" | "lib" | "cpp" | "pdb")
        || ["readme", "license", "licence", "changelog", "credits", "leeme", "install", "instructions"].iter().any(|x| n.starts_with(x)) && matches!(ext(r).as_str(), "txt" | "")
}

/// Quita la carpeta que envuelve todo («Mi mod v1.2/…»).
fn envoltura(l: &[String]) -> String {
    let mut pre = String::new();
    loop {
        let mut it = l.iter().filter_map(|r| bajo(r, &pre));
        let Some((a, _)) = it.next().and_then(|r| r.split_once('/')) else { return pre };
        if !it.all(|r| r.split_once('/').is_some_and(|(b, _)| b == a)) { return pre; }
        let a = a.to_string();
        pre = if pre.is_empty() { a } else { format!("{pre}/{a}") };
    }
}

/// Unreal: («Proyecto», «Proyecto/Binaries/Win64»).
pub fn unreal(juego: &Path) -> Option<(String, String)> {
    let mut dirs = vec![String::new()];
    for _ in 0..3 {
        let mut nuevos = Vec::new();
        for d in &dirs {
            let real = if d.is_empty() { juego.to_path_buf() } else { juego.join(d) };
            if real.join("Content").join("Paks").is_dir() {
                let bin = ["Win64", "WinGDK", "Win32"].iter().find(|b| real.join("Binaries").join(b).is_dir()).unwrap_or(&"Win64");
                let con = |r: &str| if d.is_empty() { r.to_string() } else { format!("{d}/{r}") };
                return Some((d.clone(), con(&format!("Binaries/{bin}"))));
            }
            for e in fs::read_dir(&real).into_iter().flatten().flatten().filter(|e| e.path().is_dir()) {
                let n = e.file_name().to_string_lossy().into_owned();
                if n != "Engine" { nuevos.push(if d.is_empty() { n } else { format!("{d}/{n}") }); }
            }
        }
        dirs = nuevos;
    }
    None
}

fn www(juego: &Path) -> &'static str { if juego.join("www/js/plugins.js").is_file() { "www/" } else { "" } }

/// Carpetas que, si vienen en el mod, dicen dónde va: (nombre, qué se pone delante, si la carpeta se conserva).
fn anclas(f: Familia, juego: &Path) -> Vec<(String, String, bool)> {
    let mut v: Vec<(String, String, bool)> = Vec::new();
    let mut a = |l: &[&str], pre: &str| v.extend(l.iter().map(|n| (n.to_string(), pre.to_string(), true)));
    match f {
        // Los .rpf del juego nunca se pisan: OpenIV/OpenRPF leen la copia de «mods».
        GtaV => { a(&["mods", "scripts", "plugins", "lspdfr", "menyoostuff"], ""); a(&["update", "x64", "common"], "mods/"); }
        Rdr2 => a(&["lml", "scripts"], ""),
        RageViejo => a(&["plugins", "scripts", "update", "pc", "common"], ""),
        GtaClasico => a(&["modloader", "cleo", "scripts", "models", "data", "audio", "anim", "text"], ""),
        Unity => a(&["bepinex", "melonloader", "mods", "plugins", "userdata", "userlibs", "doorstop_libs", "dotnet"], ""),
        Unreal => if let Some((p, bin)) = unreal(juego) {
            let pre = if p.is_empty() { String::new() } else { format!("{p}/") };
            a(&["content", "binaries"], &pre); a(&["paks"], &format!("{pre}Content/")); a(&["~mods", "logicmods"], &format!("{pre}Content/Paks/")); a(&["ue4ss"], &format!("{bin}/"));
        },
        RenPy => a(&["game"], ""),
        RpgMv => { let w = www(juego); a(&["js", "img", "audio", "data", "fonts", "movies", "effects", "icon", "css"], w); v.push(("www".into(), w.into(), false)); }
        RpgViejo => a(&["data", "graphics", "audio", "fonts", "movies", "charset", "chipset", "faceset", "picture", "system", "music", "sound"], ""),
        Bethesda => a(&["data"], ""),
        Cyberpunk => a(&["archive", "bin", "r6", "red4ext", "engine", "mods"], ""),
        Witcher3 => a(&["mods", "dlc", "bin", "content"], ""),
        KiriKiri | Otro => {}
    }
    if f != Unity { return v; }
    // «plugins» suelto es de BepInEx; «Mods» es de MelonLoader.
    for x in &mut v { if x.0 == "plugins" && !juego.join("MelonLoader").is_dir() { x.1 = "BepInEx/".into(); } }
    v
}

const PROXY: &[&str] = &["dinput8", "dsound", "version", "winmm", "winhttp", "xinput1_3", "xinput1_4", "xinput9_1_0", "d3d9", "d3d11", "dxgi", "dwmapi", "vorbisfile", "bink2w64"];
/// Van dentro de un .rpf: solo OpenIV o CodeWalker los pueden meter.
const DE_RPF: &[&str] = &["ytd", "yft", "ydr", "ydd", "ymt", "ymap", "ytyp", "ybn", "ycd", "awc", "wtd", "wft", "wdr", "wdd", "gfx", "meta", "ymf"];

/// Decide dónde va cada archivo. `leer` da el contenido de un archivo del mod (solo se usa con .dll y .js).
pub fn planear(f: Familia, juego: &Path, nombre: &str, archivos: &[String], destino: Option<&str>, leer: &dyn Fn(&str) -> Vec<u8>) -> Result<Plan, String> {
    let mut p = Plan::default();
    let utiles: Vec<String> = archivos.iter().filter(|r| {
        // manifest.json e icon.png son la ficha de Thunderstore (Unity), no parte del mod.
        if destino.is_some() { !r.contains("__MACOSX/") } else { !sobra(r) && !(f == Unity && matches!(nombre_de(r), "manifest.json" | "icon.png")) }
    }).cloned().collect();
    if archivos.iter().any(|r| r.to_lowercase().ends_with("fomod/moduleconfig.xml")) {
        p.ojo.push("Este mod trae un instalador con opciones. REX puso todo junto: si ves cosas repetidas, elige tú solo la carpeta de la opción que quieras.".into());
    }
    if archivos.iter().any(|r| ext(r) == "oiv" || (nombre_de(r).eq_ignore_ascii_case("assembly.xml") && matches!(f, GtaV | RageViejo))) {
        return Err("Es un paquete de OpenIV (.oiv): cambia cosas dentro de los archivos del juego y solo OpenIV sabe ponerlo. Ábrelo con OpenIV › Tools › Package Installer y elige instalar en la carpeta «mods».".into());
    }
    if utiles.is_empty() { return Err("Ese archivo no trae nada que se pueda poner en el juego.".into()); }
    if let Some(x) = utiles.iter().find(|r| !segura(r)) { return Err(format!("El mod trae una ruta no válida ({x}). No lo puse.")); }
    let pre = envoltura(&utiles);
    let nom: String = { let s: String = nombre.chars().map(|c| if c.is_alphanumeric() || " -_.+()[]".contains(c) { c } else { '_' }).collect(); let s = s.trim_matches([' ', '.']).to_string(); if s.is_empty() { "mod".into() } else { s } };

    if let Some(d) = destino {
        let d = d.trim_matches('/');
        for r in &utiles {
            let resto = bajo(r, &pre).unwrap_or(r);
            p.archivos.push((r.clone(), if d.is_empty() { resto.into() } else { format!("{d}/{resto}") }));
        }
        return Ok(p);
    }

    let anc = anclas(f, juego);
    // Carpetas que ya existen en el juego también orientan (menos en RAGE: sus archivos no se pisan).
    let del_juego: Vec<String> = if matches!(f, GtaV | Rdr2) { vec![] } else {
        fs::read_dir(juego).into_iter().flatten().flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).collect()
    };
    let por_ancla = |r: &str| -> Option<String> {
        let partes: Vec<&str> = r.split('/').collect();
        (0..partes.len().saturating_sub(1)).find_map(|i| {
            let b = partes[i].to_lowercase();
            if let Some((_, pre, queda)) = anc.iter().find(|a| a.0 == b) {
                return Some(format!("{pre}{}", partes[if *queda { i } else { i + 1 }..].join("/")));
            }
            del_juego.iter().any(|d| d.to_lowercase() == b).then(|| partes[i..].join("/"))
        })
    };

    // Mods que son una carpeta completa: se reconocen por su archivo principal y van juntos.
    let mut unidades: Vec<(String, String)> = Vec::new(); // (carpeta del mod, sitio en el juego)
    let unidad = |u: &mut Vec<(String, String)>, dir: &str, sitio: String| if !u.iter().any(|(d, _)| d == dir) { u.push((dir.to_string(), sitio)) };
    let de = |dir: &str| if dir.is_empty() { nom.clone() } else { nombre_de(dir).to_string() };
    for r in &utiles {
        let (b, dir) = (r.to_lowercase(), carpeta_de(r));
        match f {
            Rdr2 if nombre_de(&b) == "install.xml" && !b.split('/').any(|x| x == "lml") => unidad(&mut unidades, dir, format!("lml/{}", de(dir))),
            // El propio UE4SS: va entero junto al .exe.
            Unreal if utiles.iter().any(|x| nombre_de(x).eq_ignore_ascii_case("ue4ss.dll")) => if let Some((_, bin)) = unreal(juego) { unidad(&mut unidades, &pre, bin) },
            Unreal => if let Some((_, bin)) = unreal(juego) {
                if (b.ends_with("scripts/main.lua") || b.ends_with("dlls/main.dll")) && !b.contains("ue4ss/") {
                    let raiz = carpeta_de(dir);
                    let base = if juego.join(&bin).join("Mods").join("mods.txt").is_file() { "Mods" } else { "ue4ss/Mods" };
                    unidad(&mut unidades, raiz, format!("{bin}/{base}/{}", de(raiz)));
                }
            },
            Witcher3 if b.contains("/content/") && !b.split('/').any(|x| x == "mods" || x == "dlc") => {
                if let Some(d) = r.split('/').position(|x| x.to_lowercase().starts_with("mod")) {
                    let raiz = r.split('/').take(d + 1).collect::<Vec<_>>().join("/");
                    unidad(&mut unidades, &raiz, format!("Mods/{}", nombre_de(&raiz)));
                }
            }
            _ => {}
        }
    }
    let hay_dll = |marca: &[u8]| utiles.iter().filter(|r| ext(r) == "dll").any(|r| leer(r).windows(marca.len()).any(|w| w == marca));
    if f == Unity && unidades.is_empty() && !utiles.iter().any(|r| por_ancla(r).is_some()) && utiles.iter().any(|r| ext(r) == "dll" && !PROXY.contains(&raiz_de(r).as_str())) {
        if hay_dll(b"MelonLoader") { unidad(&mut unidades, &pre, "Mods".into()); } else { unidad(&mut unidades, &pre, format!("BepInEx/plugins/{nom}")); }
    }
    if f == GtaClasico && juego.join("modloader").is_dir() && unidades.is_empty() && !utiles.iter().any(|r| r.to_lowercase().split('/').any(|x| x == "modloader")) {
        unidad(&mut unidades, &pre, format!("modloader/{nom}"));
    }
    unidades.sort_by_key(|(d, _)| std::cmp::Reverse(d.len()));

    let lista = juego_por_nombre(juego, f);
    let bin_ue = if f == Unreal { unreal(juego) } else { None };
    let (mut sin_sitio, mut en_rpf, mut plugins_js) = (Vec::new(), 0, None);
    for r in &utiles {
        let (e, b) = (ext(r), r.to_lowercase());
        // Algo suelto dentro de una carpeta «x.rpf/»: es un cambio dentro del paquete.
        if matches!(f, GtaV | Rdr2 | RageViejo) && carpeta_de(&b).split('/').any(|x| x.ends_with(".rpf")) { en_rpf += 1; continue; }
        if let Some((d, sitio)) = unidades.iter().find(|(d, _)| bajo(r, d).is_some()) {
            p.archivos.push((r.clone(), format!("{sitio}/{}", bajo(r, d).unwrap())));
            continue;
        }
        let n = nombre_de(r);
        let suelto: Option<String> = match f {
            _ if f == RpgMv && b.ends_with("js/plugins.js") => { plugins_js = Some(r.clone()); continue; }
            GtaV if e == "rpf" && por_ancla(r).is_none() => {
                if n.eq_ignore_ascii_case("dlc.rpf") {
                    let paquete = if carpeta_de(r).is_empty() { nom.clone() } else { nombre_de(carpeta_de(r)).to_string() };
                    p.ojo.push(format!("Falta un paso con OpenIV: añadir «dlcpacks:/{paquete}/» a dlclist.xml, en mods/update/update.rpf › common › data."));
                    Some(format!("mods/update/x64/dlcpacks/{paquete}/dlc.rpf"))
                } else {
                    let v: Vec<&String> = lista.iter().filter(|x| nombre_de(x).eq_ignore_ascii_case(n) && !x.to_lowercase().starts_with("mods/")).collect();
                    (v.len() == 1).then(|| format!("mods/{}", v[0]))
                }
            }
            _ => None,
        };
        let suelto = suelto.or_else(|| por_ancla(r)).or_else(|| match f {
            GtaV | Rdr2 | RageViejo | GtaClasico if e == "asi" => Some(n.into()),
            GtaV | RageViejo if matches!(e.as_str(), "cs" | "vb") => Some(format!("scripts/{n}")),
            GtaV | Rdr2 | RageViejo | GtaClasico if e == "dll" => {
                let s = raiz_de(r);
                let raiz = PROXY.contains(&s.as_str()) || s.starts_with("scripthook") || utiles.iter().any(|x| ext(x) == "asi") || f != GtaV;
                Some(if raiz { n.into() } else { format!("scripts/{n}") })
            }
            // La configuración va al lado de su .asi o su .dll.
            GtaV | Rdr2 | RageViejo | GtaClasico if matches!(e.as_str(), "ini" | "cfg" | "xml" | "json" | "toml") => Some(if f == GtaV && !utiles.iter().any(|x| ext(x) == "asi") && utiles.iter().any(|x| ext(x) == "dll" && !PROXY.contains(&raiz_de(x).as_str())) && !utiles.iter().any(|x| raiz_de(x).starts_with("scripthook")) { format!("scripts/{n}") } else { n.into() }),
            GtaClasico if matches!(e.as_str(), "cs" | "cm" | "cleo") => Some(format!("cleo/{n}")),
            Unity if e == "dll" || matches!(e.as_str(), "ini" | "cfg") || n == ".doorstop_version" => Some(n.into()),
            Unreal if matches!(e.as_str(), "pak" | "utoc" | "ucas" | "sig") => bin_ue.as_ref().map(|(pr, _)| format!("{}Content/Paks/~mods/{{orden}}_{nom}/{n}", if pr.is_empty() { String::new() } else { format!("{pr}/") })),
            Unreal if e == "dll" || e == "ini" => bin_ue.as_ref().map(|(_, bin)| format!("{bin}/{n}")),
            RenPy if matches!(e.as_str(), "rpa" | "rpy" | "rpyc" | "rpym" | "rpymc") => Some(format!("game/{}", bajo(r, &pre).unwrap_or(n))),
            RpgMv if e == "js" => Some(format!("{}js/plugins/{n}", www(juego))),
            KiriKiri if matches!(e.as_str(), "xp3" | "tpm" | "dll") => Some(n.into()),
            Bethesda if matches!(e.as_str(), "esp" | "esm" | "esl" | "bsa" | "ba2") => Some(format!("Data/{n}")),
            Bethesda if ["meshes/", "textures/", "scripts/", "sound/", "music/", "interface/", "skse/", "f4se/", "materials/", "strings/", "video/"].iter().any(|d| bajo(&b, &pre.to_lowercase()).is_some_and(|x| x.starts_with(d))) => Some(format!("Data/{}", bajo(r, &pre).unwrap_or(n))),
            Cyberpunk if e == "archive" || e == "xl" => Some(format!("archive/pc/mod/{n}")),
            _ => None,
        });
        let suelto = suelto.or_else(|| {
            // Último recurso: el juego ya tiene UN archivo con ese nombre, así que lo reemplaza (en GTA V nunca: es un paquete enorme).
            if f == GtaV { return None; }
            let mut v = lista.iter().filter(|x| nombre_de(x).eq_ignore_ascii_case(n));
            let u = v.next()?;
            v.next().is_none().then(|| u.clone())
        });
        match suelto {
            Some(d) if segura(&d.replace("{orden}", "0")) => p.archivos.push((r.clone(), d)),
            _ if DE_RPF.contains(&e.as_str()) && matches!(f, GtaV | Rdr2 | RageViejo) => en_rpf += 1,
            _ => sin_sitio.push(r.clone()),
        }
    }

    if f == RpgMv { p.plugins = plugins_de(&p.archivos, www(juego), plugins_js.as_deref(), leer); }
    if f == Unreal {
        // UE4SS solo carga la carpeta si está apuntada en mods.txt o si lleva dentro un enabled.txt.
        let faltan: Vec<String> = unidades.iter().filter(|(_, s)| s.contains("/Mods/") || s.contains("ue4ss/")).filter(|(d, _)| !utiles.iter().any(|r| bajo(&r.to_lowercase(), &d.to_lowercase()) == Some("enabled.txt"))).map(|(_, s)| s.clone()).collect();
        p.archivos.extend(faltan.into_iter().map(|s| (String::new(), format!("{s}/enabled.txt"))));
    }
    if en_rpf > 0 {
        let t = "va dentro de los paquetes .rpf del juego. Eso se hace con OpenIV o CodeWalker, sobre una copia en la carpeta «mods»";
        if p.archivos.is_empty() { return Err(format!("Este mod {t}. Mira si su página ofrece una versión .asi, {}o un .rpf ya armado.", if f == Rdr2 { "para LML " } else { "" })); }
        p.ojo.push(format!("Una parte de este mod ({en_rpf} archivos) {t}. REX puso el resto."));
    }
    if p.archivos.is_empty() {
        return Err(if utiles.iter().any(|r| matches!(ext(r).as_str(), "zip" | "rar" | "7z")) { "Dentro hay otro archivo comprimido. Extráelo y elige el de adentro.".into() }
            else if utiles.iter().any(|r| matches!(ext(r).as_str(), "xdelta" | "bps" | "ips" | "vcdiff")) { "Es un parche que modifica un archivo por dentro (.xdelta): necesita su propio programa.".into() }
            else { "No reconozco dónde va este mod. Mira su página: si dice en qué carpeta va, puedes elegirla tú.".into() });
    }
    if !sin_sitio.is_empty() {
        p.ojo.push(format!("No puse {} porque no sé dónde va{}: {}.", if sin_sitio.len() == 1 { "1 archivo".into() } else { format!("{} archivos", sin_sitio.len()) }, if sin_sitio.len() == 1 { "" } else { "n" }, sin_sitio.iter().take(3).map(|r| nombre_de(r)).collect::<Vec<_>>().join(", ")));
    }
    if f == RpgViejo && fs::read_dir(juego).into_iter().flatten().flatten().any(|e| matches!(ext(&e.file_name().to_string_lossy()).as_str(), "rgssad" | "rgss2a" | "rgss3a")) {
        p.ojo.push("El juego trae sus archivos en un paquete cerrado (.rgss): puede que no lea los sueltos de este mod.".into());
    }
    if f == Bethesda && p.archivos.iter().any(|(_, d)| matches!(ext(d).as_str(), "esp" | "esm" | "esl")) {
        p.ojo.push("Actívalo también en el menú de mods o complementos del propio juego.".into());
    }
    p.ojo.dedup();
    // Dos archivos del mod al mismo sitio (opciones distintas): gana el primero.
    let mut vistos = std::collections::HashSet::new();
    let antes = p.archivos.len();
    p.archivos.retain(|(_, d)| vistos.insert(d.to_lowercase()));
    if p.archivos.len() < antes { p.ojo.push("El mod trae varias versiones del mismo archivo; REX puso la primera. Si quieres otra, agrega solo esa carpeta.".into()); }
    Ok(p)
}

/// Archivos del juego (hasta 60 000) para saber a cuál reemplaza uno con el mismo nombre.
fn juego_por_nombre(juego: &Path, f: Familia) -> Vec<String> {
    if f == Rdr2 { return vec![]; }
    let (mut v, mut pila) = (Vec::new(), vec![(juego.to_path_buf(), String::new(), 0)]);
    while let Some((d, rel, prof)) = pila.pop() {
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let r = if rel.is_empty() { n.clone() } else { format!("{rel}/{n}") };
            match e.file_type() {
                Ok(t) if t.is_dir() => if prof < 8 && n != "rex_copias" { pila.push((e.path(), r, prof + 1)); },
                Ok(t) if t.is_file() => v.push(r),
                _ => {}
            }
            if v.len() >= 60_000 { return v; }
        }
    }
    v
}

/// Entradas de plugins.js: las que trae el mod o, si no trae, una por cada .js con sus valores de fábrica.
fn plugins_de(archivos: &[(String, String)], w: &str, propio: Option<&str>, leer: &dyn Fn(&str) -> Vec<u8>) -> Vec<serde_json::Value> {
    let del_mod: Vec<serde_json::Value> = propio.and_then(|p| {
        let t = String::from_utf8_lossy(&leer(p)).into_owned();
        serde_json::from_str(t.get(t.find('[')?..=t.rfind(']')?)?).ok()
    }).unwrap_or_default();
    let dir = format!("{w}js/plugins/").to_lowercase();
    archivos.iter().filter_map(|(o, d)| {
        let b = d.to_lowercase();
        let n = b.strip_prefix(&dir).filter(|r| !r.contains('/') && r.ends_with(".js"))?;
        let nombre = &nombre_de(d)[..n.len() - 3];
        Some(del_mod.iter().find(|v| v["name"] == nombre).cloned().unwrap_or_else(|| {
            serde_json::json!({ "name": nombre, "status": true, "description": "", "parameters": parametros(&String::from_utf8_lossy(&leer(o))) })
        }))
    }).collect()
}

/// `@param Nombre` + `@default valor` de la cabecera del plugin (solo el primer bloque, sin traducciones ni @command).
fn parametros(js: &str) -> serde_json::Map<String, serde_json::Value> {
    let mut m = serde_json::Map::new();
    let bloque = js.find("/*:").map(|i| &js[i..]).unwrap_or("");
    let bloque = &bloque[..bloque.find("*/").unwrap_or(bloque.len())];
    let mut actual: Option<String> = None;
    for l in bloque.lines() {
        let l = l.trim_start_matches([' ', '\t', '*', '/', ':']).trim_end();
        if let Some(n) = l.strip_prefix("@param ") { actual = Some(n.trim().into()); m.insert(n.trim().into(), "".into()); }
        else if l.starts_with("@command") { actual = None; }
        else if let (Some(d), Some(n)) = (l.strip_prefix("@default"), &actual) { m.insert(n.clone(), d.trim().into()); }
    }
    m
}

/// Qué programas de mods usa este juego, cuáles están y cuáles faltan. `puestos`: rutas (en minúsculas) de los mods encendidos.
pub fn cargadores(f: Familia, motor: &str, juego: &Path, puestos: &[String]) -> Vec<Cargador> {
    let hay = |l: &[&str]| l.iter().any(|r| buscar(juego, r).is_some());
    let usa = |c: &dyn Fn(&str) -> bool| puestos.iter().any(|p| c(p));
    let c = |id, nombre, para, listo: bool, pide: bool| Cargador { id, nombre, para, listo, hace_falta: pide && !listo };
    let asi = |p: &str| p.ends_with(".asi");
    let hay_asi = hay(&["dinput8.dll", "dsound.dll", "version.dll", "winmm.dll", "xinput1_3.dll", "xinput1_4.dll", "xinput9_1_0.dll", "vorbisfile.dll", "d3d9.dll"]);
    match f {
        GtaV => {
            let e = motor.contains("Enhanced") || hay(&["GTA5_Enhanced.exe"]);
            vec![
                c("scripthookv", "Script Hook V", "Para mods .asi y menús. Trae su propio cargador.", hay(&["ScriptHookV.dll"]) && hay_asi, usa(&asi) || usa(&|p| p.starts_with("scripts/"))),
                c(if e { "shvdn_enhanced" } else { "shvdn" }, if e { "Script Hook V .NET Enhanced" } else { "Script Hook V .NET" }, "Para los mods de la carpeta «scripts».", hay(&["ScriptHookVDotNet.asi"]), usa(&|p| p.starts_with("scripts/"))),
                if e { c("openrpf", "OpenRPF", "Para los .rpf de la carpeta «mods» (autos, texturas, mapas).", hay(&["OpenRPF.asi"]), usa(&|p| p.starts_with("mods/"))) }
                else { c("openiv", "OpenIV", "Para los .rpf de la carpeta «mods» (autos, texturas, mapas). En OpenIV: Tools › ASI Manager.", hay(&["OpenIV.asi"]), usa(&|p| p.starts_with("mods/"))) },
            ]
        }
        Rdr2 => vec![
            c("scripthookrdr2", "Script Hook RDR2", "Para mods .asi. Trae su propio cargador.", hay(&["ScriptHookRDR2.dll"]) && hay_asi, usa(&asi)),
            c("lml", "Lenny's Mod Loader", "Para los mods de la carpeta «lml» (ropa, texturas, datos).", hay(&["vfs.asi", "lml/mods.xml"]), usa(&|p| p.starts_with("lml/"))),
        ],
        RageViejo => vec![c("asi", "Ultimate ASI Loader", "Para mods .asi.", hay_asi, usa(&asi))],
        GtaClasico => vec![
            c("asi", "Ultimate ASI Loader", "Para mods .asi.", hay_asi, usa(&asi)),
            c("cleo", "CLEO", "Para los scripts de la carpeta «cleo».", hay(&["CLEO.asi"]), usa(&|p| p.starts_with("cleo/"))),
            c("modloader", "Mod Loader", "Pone mods sin cambiar los archivos del juego.", hay(&["modloader.asi", "modloader"]), usa(&|p| p.starts_with("modloader/"))),
        ],
        Unity => {
            let (b, m) = (hay(&["BepInEx/core"]), hay(&["MelonLoader"]));
            let mut v = vec![c("bepinex", "BepInEx", "El cargador más usado en Unity. Si tradujiste el juego con REX, ya está puesto.", b, usa(&|p| p.starts_with("bepinex/plugins") || p.starts_with("bepinex/patchers")))];
            if m || usa(&|p| p.starts_with("mods/")) { v.push(c("melonloader", "MelonLoader", "Para los mods de la carpeta «Mods».", m, true)); }
            v
        }
        Unreal => {
            let d = unreal(juego).map(|x| x.1).unwrap_or_default();
            vec![c("ue4ss", "UE4SS", "Solo para mods con scripts. Los .pak no lo necesitan.", hay(&[&format!("{d}/ue4ss/UE4SS.dll"), &format!("{d}/UE4SS.dll")]), usa(&|p| p.contains("/mods/") && !p.contains("/~mods/") && p.contains("/binaries/") || p.contains("/logicmods/")))]
        }
        _ => vec![],
    }
}

/// Cómo se explica, en una frase, dónde quedan los mods y qué hace el orden.
pub fn explicar(f: Familia) -> (&'static str, &'static str) {
    let normal = "Si dos mods cambian lo mismo, gana el que está más arriba.";
    match f {
        GtaV => ("Mods .asi, scripts y paquetes .rpf. Los .rpf van a la carpeta «mods»: los originales no se tocan.", normal),
        Rdr2 => ("Mods .asi y mods para Lenny's Mod Loader.", "Si dos mods de LML cambian lo mismo, el orden se elige en lml/mods.xml, no aquí."),
        RageViejo | GtaClasico => ("Mods .asi, scripts y archivos que reemplazan a los del juego.", normal),
        Unity => ("Mods de BepInEx o MelonLoader (.dll).", "En Unity el orden casi nunca importa: cada mod se carga por su cuenta."),
        Unreal => ("Mods .pak y mods de UE4SS.", normal),
        RenPy => ("Archivos .rpa o .rpy. Van a la carpeta «game».", normal),
        RpgMv => ("Plugins .js, imágenes, música y datos. REX también los enciende en la lista de plugins.", "Si dos mods cambian lo mismo, gana el que está más arriba. Los plugins se cargan de abajo hacia arriba."),
        RpgViejo => ("Imágenes, música y datos que reemplazan a los del juego.", normal),
        KiriKiri => ("Parches .xp3.", normal),
        Bethesda => ("Complementos .esp y .esm, y archivos de la carpeta «Data».", "Si dos mods cambian el mismo archivo, gana el que está más arriba. El orden de los .esp se elige en el juego."),
        Cyberpunk | Witcher3 => ("Mods con las carpetas del juego.", normal),
        Otro => ("REX no conoce un sistema de mods para este motor: pone los archivos que ya existen en el juego con el mismo nombre, o en la carpeta que tú elijas.", normal),
    }
}

/// Mods puestos a mano (REX no los toca, solo cuenta que están).
pub fn ajenos(f: Familia, juego: &Path, nuestros: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut v = Vec::new();
    let mut mirar = |dir: &str, vale: &dyn Fn(&str, bool) -> bool| {
        let Some(d) = (if dir.is_empty() { Some(juego.to_path_buf()) } else { buscar(juego, dir) }) else { return };
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let rel = if dir.is_empty() { n.clone() } else { format!("{dir}/{n}") }.to_lowercase();
            if vale(&n.to_lowercase(), e.path().is_dir()) && !nuestros(&rel) { v.push(n); }
        }
    };
    let asi = |n: &str, d: bool| !d && n.ends_with(".asi");
    match f {
        GtaV => { mirar("", &asi); mirar("scripts", &|n, d| !d && (n.ends_with(".dll") || n.ends_with(".cs"))); mirar("mods", &|n, d| !d && n.ends_with(".rpf")); }
        Rdr2 => { mirar("", &asi); mirar("lml", &|_, d| d); }
        RageViejo => mirar("", &asi),
        GtaClasico => { mirar("", &asi); mirar("modloader", &|n, d| d && !n.starts_with('.')); }
        Unity => { mirar("BepInEx/plugins", &|n, d| (d || n.ends_with(".dll")) && !n.starts_with("xunity")); mirar("Mods", &|n, d| !d && n.ends_with(".dll")); }
        Unreal => if let Some((p, _)) = unreal(juego) { let pre = if p.is_empty() { String::new() } else { format!("{p}/") }; mirar(&format!("{pre}Content/Paks/~mods"), &|n, d| d || n.ends_with(".pak")); },
        Cyberpunk => mirar("archive/pc/mod", &|n, _| n.ends_with(".archive")),
        Witcher3 => mirar("Mods", &|_, d| d),
        _ => {}
    }
    v.sort();
    v
}
