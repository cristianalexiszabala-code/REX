//! «¿Por qué no abre?»: busca las causas de siempre y dice qué hacer con cada una. Mira lo que
//! el .exe necesita (Visual C++, DirectX, .NET, RTP), si le falta algún archivo suyo, si la ruta
//! da problemas y lo último que Windows anotó al cerrarse. Solo mira: los arreglos los elige el usuario.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Hallazgo {
    /// mal = seguramente es esto · ojo = puede ser · bien = revisado y en orden.
    nivel: &'static str,
    titulo: String,
    texto: String,
    /// (texto del botón, qué hace): un id de ENLACES o «desbloquear».
    boton: Option<(&'static str, &'static str)>,
}

fn h(nivel: &'static str, titulo: impl Into<String>, texto: impl Into<String>, boton: Option<(&'static str, &'static str)>) -> Hallazgo {
    Hallazgo { nivel, titulo: titulo.into(), texto: texto.into(), boton }
}

/// Páginas oficiales. La interfaz manda el id, nunca una dirección.
const ENLACES: &[(&str, &str)] = &[
    ("vc", "https://learn.microsoft.com/cpp/windows/latest-supported-vc-redist"),
    ("directx", "https://www.microsoft.com/download/details.aspx?id=35"),
    ("net", "https://dotnet.microsoft.com/download/dotnet"),
    ("net35", "https://learn.microsoft.com/dotnet/framework/install/dotnet-35-windows"),
    ("netfx", "https://dotnet.microsoft.com/download/dotnet-framework"),
    ("rtp", "https://www.rpgmakerweb.com/run-time-package"),
    ("wine", "https://www.winehq.org"),
];

pub struct Pe {
    pub bits: u8,
    /// Nombres de DLL en minúsculas.
    pub dlls: Vec<String>,
}

pub fn pe(p: &Path) -> Option<Pe> {
    let cache = object::ReadCache::new(fs::File::open(p).ok()?);
    match object::FileKind::parse(&cache).ok()? {
        object::FileKind::Pe32 => leer_pe::<object::pe::ImageNtHeaders32>(&cache, 32),
        object::FileKind::Pe64 => leer_pe::<object::pe::ImageNtHeaders64>(&cache, 64),
        _ => None,
    }
}

fn leer_pe<P: object::read::pe::ImageNtHeaders>(cache: &object::ReadCache<fs::File>, bits: u8) -> Option<Pe> {
    let f = object::read::pe::PeFile::<P, _>::parse(cache).ok()?;
    let mut dlls = Vec::new();
    // Solo las que Windows carga sí o sí al abrir; las diferidas pueden faltar sin problema.
    if let Ok(Some(t)) = f.import_table() {
        if let Ok(mut it) = t.descriptors() {
            while let Ok(Some(d)) = it.next() {
                if let Ok(n) = t.name(d.name.get(object::LittleEndian)) {
                    dlls.push(String::from_utf8_lossy(n).to_lowercase());
                }
            }
        }
    }
    Some(Pe { bits, dlls })
}

/// Si falta esta DLL, qué hay que instalar.
fn receta(dll: &str, bits: u8) -> Hallazgo {
    let arq = if bits == 32 { "x86" } else { "x64" };
    let vc = |v: &str| h("mal", format!("Falta Visual C++ {v}"), format!("El juego pide {dll} y Windows no lo tiene. Instala Visual C++ {v} ({arq}) desde la página de Microsoft."), Some(("Abrir la página de Microsoft", "vc")));
    match dll {
        d if d.starts_with("vcruntime14") || d.starts_with("msvcp14") || d.starts_with("concrt14") || d == "ucrtbase.dll" || d.starts_with("vcomp14") || d.starts_with("mfc14") => vc("2015-2022"),
        "msvcr120.dll" | "msvcp120.dll" => vc("2013"),
        "msvcr110.dll" | "msvcp110.dll" => vc("2012"),
        "msvcr100.dll" | "msvcp100.dll" | "mfc100.dll" | "mfc100u.dll" => vc("2010"),
        "msvcr90.dll" | "msvcp90.dll" | "mfc90.dll" | "mfc90u.dll" => vc("2008"),
        "msvcr80.dll" | "msvcp80.dll" | "mfc80.dll" | "mfc80u.dll" => vc("2005"),
        d if ["d3dx", "xinput", "xaudio2", "x3daudio", "d3dcompiler", "xactengine", "xapofx", "dxerr"].iter().any(|p| d.starts_with(p)) => h(
            "mal",
            "Faltan piezas viejas de DirectX",
            format!("El juego pide {dll}, que Windows ya no trae. Instala «DirectX End-User Runtimes (junio de 2010)» de Microsoft."),
            Some(("Abrir la página de Microsoft", "directx")),
        ),
        _ => h("mal", format!("Falta el archivo {dll}"), "El juego lo necesita y no está en su carpeta ni en Windows. Puede que la descarga quedara incompleta o que el antivirus lo haya quitado: mira su historial y vuelve a descomprimir el juego.", None),
    }
}

/// Carpetas de Windows donde se busca una DLL de 32 o 64 bits.
fn carpetas_windows(bits: u8) -> Vec<PathBuf> {
    let win = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()));
    let mut v = vec![win.join(if bits == 32 { "SysWOW64" } else { "System32" }), win.clone()];
    v.extend(std::env::var_os("PATH").iter().flat_map(std::env::split_paths));
    v
}

/// Visual C++ 2005 y 2008 no están en System32 sino en WinSxS.
fn en_winsxs(dll: &str, bits: u8, win: &Path) -> bool {
    let v = if dll.contains("90") { "vc90" } else if dll.contains("80") { "vc80" } else { return false };
    let ini = format!("{}_microsoft.{v}.", if bits == 32 { "x86" } else { "amd64" });
    fs::read_dir(win.join("WinSxS")).into_iter().flatten().flatten().any(|e| {
        let n = e.file_name().to_string_lossy().to_lowercase();
        n.starts_with(&ini) && e.path().join(dll).is_file()
    })
}

fn faltan_dlls(p: &Pe, junto: &Path, sistema: &[PathBuf]) -> Vec<Hallazgo> {
    let mut v: Vec<Hallazgo> = Vec::new();
    for d in &p.dlls {
        // «api-ms-win-…» no son archivos: Windows las resuelve por dentro.
        if d.starts_with("api-ms-") || d.starts_with("ext-ms-") || junto.join(d).is_file() || sistema.iter().any(|s| s.join(d).is_file()) {
            continue;
        }
        if sistema.get(1).is_some_and(|w| en_winsxs(d, p.bits, w)) {
            continue;
        }
        let r = receta(d, p.bits);
        if !v.iter().any(|x| x.titulo == r.titulo) {
            v.push(r);
        }
    }
    v
}

/// Archivos del propio motor sin los que el juego no puede abrir.
fn faltan_del_juego(exe: &Path) -> Vec<Hallazgo> {
    let (Some(dir), Some(base)) = (exe.parent(), exe.file_stem().map(|s| s.to_string_lossy().into_owned())) else { return Vec::new() };
    let mut f: Vec<String> = Vec::new();
    let hay = |n: &str| dir.join(n).exists();
    if dir.join(format!("{base}_Data")).is_dir() {
        // Unity 2017 y antes no traían UnityPlayer.dll: solo se echa de menos si el .exe lo pide.
        if !hay("UnityPlayer.dll") && pe(exe).is_some_and(|p| p.dlls.iter().any(|d| d == "unityplayer.dll")) {
            f.push("UnityPlayer.dll".into());
        }
        if dir.join(format!("{base}_Data/il2cpp_data")).is_dir() && !hay("GameAssembly.dll") {
            f.push("GameAssembly.dll".into());
        }
        if !dir.join(format!("{base}_Data/globalgamemanagers")).is_file() && !dir.join(format!("{base}_Data/data.unity3d")).is_file() && !dir.join(format!("{base}_Data/mainData")).is_file() {
            f.push(format!("{base}_Data/globalgamemanagers"));
        }
    }
    if hay("renpy") && !hay("lib") {
        f.push("la carpeta lib de Ren'Py".into());
    }
    if (hay("www") || hay("nw_100_percent.pak")) && hay("package.json") && !hay("nw.dll") && !hay("node.dll") {
        f.push("nw.dll".into());
    }
    if let Some(l) = ini(dir, "Library") {
        if !dir.join(l.replace('\\', "/")).is_file() {
            f.push(l);
        }
    }
    if f.is_empty() {
        return Vec::new();
    }
    vec![h(
        "mal",
        format!("Al juego le falta {}", f.join(", ")),
        "Es un archivo del propio juego. O la descarga quedó incompleta, o el antivirus lo quitó. En Seguridad de Windows, Protección contra virus, Historial de protección, puedes ver si lo apartó. Si no está ahí, vuelve a descomprimir el juego.",
        None,
    )]
}

/// Un valor del Game.ini de RPG Maker XP/VX/Ace.
fn ini(dir: &Path, clave: &str) -> Option<String> {
    let b = fs::read(dir.join("Game.ini")).ok()?;
    String::from_utf8_lossy(&b).lines().find_map(|l| {
        let (k, v) = l.split_once('=')?;
        (k.trim().eq_ignore_ascii_case(clave) && !v.trim().is_empty()).then(|| v.trim().to_string())
    })
}

fn rtp(dir: &Path) -> Vec<Hallazgo> {
    let pide: Vec<String> = ["RTP", "RTP1", "RTP2", "RTP3"].iter().filter_map(|k| ini(dir, k)).collect();
    pide.into_iter()
        .filter(|n| !hay_rtp(n))
        .map(|n| h("mal", format!("Falta el RTP de RPG Maker «{n}»"), "Son los dibujos y sonidos comunes de RPG Maker. Se instalan una vez y sirven para todos los juegos que los piden.", Some(("Abrir la página de RPG Maker", "rtp"))))
        .collect()
}

#[cfg(windows)]
fn hay_rtp(n: &str) -> bool {
    use std::os::windows::process::CommandExt;
    [r"HKLM\SOFTWARE\WOW6432Node\Enterbrain", r"HKLM\SOFTWARE\Enterbrain", r"HKCU\SOFTWARE\Enterbrain"].iter().any(|k| {
        ["RGSS", "RGSS2", "RGSS3"].iter().any(|r| {
            std::process::Command::new("reg")
                .args(["query", &format!(r"{k}\{r}\RTP"), "/v", n])
                .creation_flags(0x0800_0000)
                .output()
                .is_ok_and(|s| s.status.success())
        })
    })
}
#[cfg(not(windows))]
fn hay_rtp(_: &str) -> bool {
    true
}

/// .NET: el moderno lo dice el archivo «runtimeconfig.json»; el clásico se ve en el .exe.
fn net(exe: &Path, p: &Pe) -> Vec<Hallazgo> {
    let mut v = Vec::new();
    if let Some(j) = fs::read(exe.with_extension("runtimeconfig.json")).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok()) {
        let o = &j["runtimeOptions"];
        let marcos: Vec<&serde_json::Value> = o["frameworks"].as_array().map(|a| a.iter().collect()).unwrap_or_else(|| vec![&o["framework"]]);
        for m in marcos {
            let (Some(n), Some(ver)) = (m["name"].as_str(), m["version"].as_str()) else { continue };
            let mayor = format!("{}.", ver.split('.').next().unwrap_or(ver));
            let raiz = std::env::var_os(if p.bits == 32 { "ProgramFiles(x86)" } else { "ProgramFiles" }).map(PathBuf::from).unwrap_or_default();
            if !fs::read_dir(raiz.join("dotnet/shared").join(n)).into_iter().flatten().flatten().any(|e| e.file_name().to_string_lossy().starts_with(&mayor)) {
                v.push(h("mal", format!("Falta .NET {}", mayor.trim_end_matches('.')), format!("El juego necesita {n} {ver} ({}). En la página elige esa versión y «Desktop Runtime».", if p.bits == 32 { "x86" } else { "x64" }), Some(("Abrir la página de .NET", "net"))));
            }
        }
    } else if p.dlls.iter().any(|d| d == "mscoree.dll") {
        let viejo = fs::read(exe).is_ok_and(|b| b.windows(10).any(|w| w == b"v2.0.50727"));
        let win = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into()));
        let hay = |c: &str| win.join("Microsoft.NET/Framework").join(c).join("mscorlib.dll").is_file();
        if viejo && !hay("v2.0.50727") {
            v.push(h("mal", "Falta .NET Framework 3.5", "El juego es de esa época. Actívalo en Windows: busca «Activar o desactivar las características de Windows» y marca .NET Framework 3.5.", Some(("Ver cómo se activa", "net35"))));
        } else if !viejo && !hay("v4.0.30319") {
            v.push(h("mal", "Falta .NET Framework 4", "Instálalo desde la página de Microsoft.", Some(("Abrir la página de Microsoft", "netfx"))));
        }
    }
    v
}

/// Problemas de la ruta y de la carpeta. `ruta` es la del .exe.
fn por_ruta(ruta: &str, viejo: bool) -> Vec<Hallazgo> {
    let mut v = Vec::new();
    let bajo = ruta.to_lowercase().replace('/', "\\");
    if ruta.chars().count() > 200 {
        v.push(h("ojo", "La ruta es muy larga", format!("Tiene {} letras y Windows falla cerca de 260. Mueve el juego a una carpeta corta, como C:\\Juegos.", ruta.chars().count()), None));
    }
    let raras: String = ruta.chars().filter(|c| !c.is_ascii()).take(8).collect();
    if !raras.is_empty() {
        v.push(h(if viejo { "mal" } else { "ojo" }, "La ruta tiene letras especiales", format!("Lleva «{raras}». {} Prueba a renombrar la carpeta solo con letras sin tilde.", if viejo { "Los juegos de este motor suelen fallar con eso." } else { "Algunos juegos fallan con tildes, eñes o letras japonesas." }), None));
    }
    if ruta.contains(['!', '%', '#']) {
        v.push(h("ojo", "La ruta tiene un signo raro", "Los signos !, % y # rompen algunos juegos. Quítalos del nombre de la carpeta.", None));
    }
    if bajo.contains("\\temp\\") || bajo.contains(".zip\\") || bajo.contains(".rar\\") {
        v.push(h("mal", "El juego está dentro de un comprimido", "Lo abriste sin descomprimir, así que le faltan sus archivos. Descomprímelo en una carpeta y agrégalo de nuevo.", None));
    }
    if bajo.contains("\\onedrive") {
        v.push(h("ojo", "El juego está en OneDrive", "OneDrive puede quitar archivos del PC para ahorrar espacio o bloquearlos mientras sube. Muévelo a una carpeta normal.", None));
    }
    if bajo.contains("\\program files") || bajo.contains("\\archivos de programa") {
        v.push(h("ojo", "Está en Archivos de programa", "Ahí Windows no deja que el juego guarde sin permiso de administrador. Si se cierra al guardar, muévelo a otra carpeta.", None));
    }
    v
}

fn sin_escribir(dir: &Path) -> bool {
    let p = dir.join(format!(".rex_{}", std::process::id()));
    let r = fs::write(&p, b"");
    let _ = fs::remove_file(&p);
    r.is_err()
}

/// Lo que Windows anotó las últimas veces que el juego se cerró solo.
#[cfg(windows)]
fn ultimo_fallo(nombre: &str) -> Option<Hallazgo> {
    use std::os::windows::process::CommandExt;
    let s = std::process::Command::new("wevtutil")
        .args(["qe", "Application", "/q:*[System[Provider[@Name='Application Error'] and TimeCreated[timediff(@SystemTime) <= 604800000]]]", "/c:30", "/rd:true", "/f:xml"])
        .creation_flags(0x0800_0000)
        .output()
        .ok()?;
    fallo_de(&String::from_utf8_lossy(&s.stdout), nombre)
}

/// El evento 1000 trae, en orden: programa, versión, fecha, módulo que falló, versión, fecha, código…
#[cfg_attr(not(windows), allow(dead_code))]
fn fallo_de(xml: &str, nombre: &str) -> Option<Hallazgo> {
    let re = regex::Regex::new(r"<Data(?: [^>]*)?>([^<]*)</Data>").ok()?;
    for ev in xml.split("<Event ").skip(1) {
        let d: Vec<&str> = re.captures_iter(ev).filter_map(|c| c.get(1)).map(|m| m.as_str()).collect();
        if !d.first().is_some_and(|n| n.eq_ignore_ascii_case(nombre)) {
            continue;
        }
        let (modulo, codigo) = (d.get(3).copied().unwrap_or("?"), d.get(6).copied().unwrap_or("?").trim_start_matches("0x").to_lowercase());
        let m = modulo.to_lowercase();
        let porque = if ["nvoglv", "nvwgf", "nvd3d", "atio", "atid", "amdvlk", "amdxx", "aticfx", "igd", "igc", "ig9", "ig1", "ig7"].iter().any(|x| m.starts_with(x)) {
            "El fallo fue en el controlador de la gráfica. Actualízalo desde la página de su marca."
        } else {
            match codigo.as_str() {
                "c0000135" => "Le faltó una DLL al abrir.",
                "c000007b" => "Mezcla archivos de 32 y 64 bits. Suele arreglarse reinstalando Visual C++ y DirectX.",
                "c0000022" => "Windows no le dio permiso para leer un archivo. Mira si el antivirus lo bloquea.",
                "c000001d" => "Usa instrucciones que tu procesador no tiene.",
                "c0000142" => "Una DLL no pudo arrancar. Prueba a reiniciar el PC.",
                _ => "Si lo buscas en internet, usa ese archivo y ese código.",
            }
        };
        return Some(h("ojo", "Windows anotó que el juego se cerró solo", format!("Falló en {modulo}, con el código {codigo}. {porque}"), None));
    }
    None
}

#[tauri::command(async)]
pub fn diagnostico_juego(carpeta: String, exe: Option<String>, motor: Option<String>) -> Vec<Hallazgo> {
    let Some(exe) = exe.map(PathBuf::from) else {
        return vec![h("mal", "No sé cuál es el .exe", "Quita el juego de la biblioteca y agrégalo eligiendo la carpeta donde está el .exe.", None)];
    };
    if !Path::new(&carpeta).is_dir() {
        return vec![h("mal", "La carpeta del juego no está", "La moviste, le cambiaste el nombre o el disco está desconectado.", None)];
    }
    let mut v = Vec::new();
    match exe.metadata() {
        Err(_) => {
            v.push(h("mal", "El .exe ya no está", "Lo moviste, lo borraste o lo quitó el antivirus. Mira el Historial de protección en Seguridad de Windows.", None));
            return v;
        }
        Ok(m) if m.len() < 1024 => v.push(h("mal", "El .exe está vacío o roto", "Vuelve a descomprimir el juego.", None)),
        _ => {}
    }
    let junto = exe.parent().unwrap_or(Path::new(&carpeta)).to_path_buf();
    let motor = motor.unwrap_or_default().to_lowercase();
    let viejo = ["xp", "vx", "2000", "2003", "alicesoft", "kirikiri", "wolf"].iter().any(|m| motor.contains(m));
    let es_exe = exe.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
    v.extend(faltan_del_juego(&exe));
    if es_exe {
        match pe(&exe) {
            None => v.push(h("mal", "El .exe no es válido", "Está dañado o no es un programa de Windows de 32 o 64 bits (los muy viejos, de 16 bits, ya no abren en Windows de 64).", None)),
            #[cfg(windows)]
            Some(p) => {
                let s = carpetas_windows(p.bits);
                v.extend(faltan_dlls(&p, &junto, &s));
                let motor_dll = junto.join("UnityPlayer.dll");
                if let Some(u) = pe(&motor_dll) {
                    v.extend(faltan_dlls(&u, &junto, &s));
                }
                v.extend(net(&exe, &p));
                v.extend(rtp(&junto));
            }
            #[cfg(not(windows))]
            Some(p) => {
                let _ = (carpetas_windows(p.bits), net as fn(&Path, &Pe) -> Vec<Hallazgo>, rtp as fn(&Path) -> Vec<Hallazgo>);
                let hay = std::env::var_os("PATH").is_some_and(|x| std::env::split_paths(&x).any(|d| d.join("wine").is_file() || d.join("umu-run").is_file()));
                if !hay {
                    v.push(h("mal", "Falta Wine", "Este juego es de Windows. Para abrirlo aquí instala Wine, o agrégalo a Steam como juego ajeno con Proton.", Some(("Abrir la página de Wine", "wine"))));
                }
            }
        }
    }
    v.extend(por_ruta(&exe.to_string_lossy(), viejo));
    if sin_escribir(&junto) {
        v.push(h("ojo", "El juego no puede escribir en su carpeta", "No podrá guardar partidas ahí. Muévelo a una carpeta tuya o quítale «solo lectura» en Propiedades.", None));
    }
    if crate::descargas::libre(&junto).is_some_and(|l| l < 500 << 20) {
        v.push(h("ojo", "Queda muy poco espacio en ese disco", "Menos de 500 MB. Muchos juegos se cierran al no poder guardar.", None));
    }
    #[cfg(windows)]
    {
        if fs::read_to_string(format!("{}:Zone.Identifier", exe.display())).is_ok_and(|t| t.contains("ZoneId=3") || t.contains("ZoneId=4")) {
            v.push(h("ojo", "Windows lo tiene marcado como bajado de internet", "SmartScreen puede frenarlo. Si confías en de dónde lo bajaste, puedes quitarle la marca; es lo mismo que «Desbloquear» en Propiedades.", Some(("Quitar la marca", "desbloquear"))));
        }
        if let Some(f) = exe.file_name().and_then(|n| ultimo_fallo(&n.to_string_lossy())) {
            v.push(f);
        }
    }
    v.sort_by_key(|x| x.nivel != "mal");
    // Con dos programas que piden lo mismo (el .exe y UnityPlayer) basta decirlo una vez.
    let mut vistos = std::collections::HashSet::new();
    v.retain(|x| vistos.insert(x.titulo.clone()));
    if !v.iter().any(|x| x.nivel == "mal") {
        v.push(h("bien", "Tiene todo lo que pide", "Revisé el .exe, sus archivos, la ruta y los permisos. Si aun así no abre, prueba a reiniciar el PC, a actualizar la gráfica o a abrirlo sin otros programas encima.", None));
    }
    v
}

#[tauri::command]
pub fn diagnostico_boton(que: String, exe: String) -> Result<String, String> {
    if que == "desbloquear" {
        let marca = format!("{exe}:Zone.Identifier");
        if !cfg!(windows) || !exe.to_lowercase().ends_with(".exe") {
            return Err("Solo existe en Windows".into());
        }
        return fs::remove_file(marca).map(|_| "Marca quitada".into()).map_err(|e| format!("No pude quitarla: {e}"));
    }
    let url = ENLACES.iter().find(|e| e.0 == que).ok_or("Enlace desconocido")?.1;
    let prog = if cfg!(windows) { "explorer" } else { "xdg-open" };
    std::process::Command::new(prog).arg(url).spawn().map(|_| String::new()).map_err(|_| format!("No pude abrir el navegador. La página es {url}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn dice_que_instalar_segun_la_dll() {
        let d = super::super::carpeta_prueba("diag");
        fs::write(d.join("propia.dll"), b"x").unwrap();
        let dlls = ["kernel32.dll", "propia.dll", "api-ms-win-crt-runtime-l1-1-0.dll", "vcruntime140.dll", "msvcp140.dll", "d3dx9_43.dll", "steam_api.dll"];
        let sis = d.join("sis");
        fs::create_dir_all(&sis).unwrap();
        fs::write(sis.join("kernel32.dll"), b"x").unwrap();
        let v = faltan_dlls(&Pe { bits: 32, dlls: dlls.map(String::from).to_vec() }, &d, &[sis]);
        let t: Vec<&str> = v.iter().map(|x| x.titulo.as_str()).collect();
        assert_eq!(t, ["Falta Visual C++ 2015-2022", "Faltan piezas viejas de DirectX", "Falta el archivo steam_api.dll"]);
        assert!(v[0].texto.contains("x86"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn rutas_y_archivos_del_juego() {
        let t = |r: &str, viejo| por_ruta(r, viejo).into_iter().map(|x| (x.nivel, x.titulo)).collect::<Vec<_>>();
        assert!(t(r"C:\Juegos\Forestia\Game.exe", true).is_empty());
        assert_eq!(t(r"C:\Juegos\夢\Game.exe", true)[0].0, "mal");
        assert_eq!(t(r"C:\Juegos\Año\Game.exe", false)[0].0, "ojo");
        assert_eq!(t(r"C:\Users\x\AppData\Local\Temp\Rar$1\Game.exe", false)[0].0, "mal");
        let d = super::super::carpeta_prueba("diag2");
        fs::write(d.join("Game.exe"), b"MZ").unwrap();
        fs::write(d.join("Game.ini"), "[Game]\r\nLibrary=RGSS301.dll\r\nRTP=\r\n").unwrap();
        assert!(faltan_del_juego(&d.join("Game.exe"))[0].titulo.contains("RGSS301.dll"));
        assert_eq!(ini(&d, "RTP"), None);
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn lee_el_ultimo_fallo_de_windows() {
        let ev = |n: &str, m: &str, c: &str| format!("<Event xmlns='x'><EventData><Data Name='AppName'>{n}</Data><Data>1</Data><Data>2</Data><Data>{m}</Data><Data>1</Data><Data>2</Data><Data>{c}</Data></EventData></Event>");
        let x = ev("otro.exe", "a.dll", "c0000005") + &ev("Game.exe", "atidxx64.dll", "0xc0000005");
        assert!(fallo_de(&x, "game.exe").unwrap().texto.contains("controlador de la gráfica"));
        assert!(fallo_de(&x, "nada.exe").is_none());
    }
}
