//! Juegos Unity de Windows en el teléfono. REX no los ejecuta: los deja completos (con .exe y .dll)
//! donde los lee GameNative (Wine + FEX/Box64, app aparte y libre) y le pide abrir ESE juego.
//! Con permiso de archivos van a GameNative/CustomGames: GameNative los ve solo y los pasa a su
//! memoria interna al abrirlos (en la compartida, Wine puede tumbar el servicio de archivos de Android).
//! Sin permiso van a Descargas/REX y el jugador los agrega a mano una vez.
//! Firmado: CAZU
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Juego Unity de Windows encontrado en un .zip.
#[derive(Debug, PartialEq, Clone)]
pub struct EnZip {
    /// Carpeta del .exe dentro del zip.
    pub base: PathBuf,
    /// Nombre del .exe sin extensión (el mismo de su carpeta «Nombre_Data»).
    pub nombre: String,
}

/// Unity para Windows = «Nombre.exe» junto a «Nombre_Data/» con globalgamemanagers, mainData o data.unity3d.
pub fn en_zip(rutas: &[PathBuf]) -> Option<EnZip> {
    let bajo = |p: &Path| p.to_string_lossy().to_lowercase();
    let exes: std::collections::HashSet<String> = rutas.iter().map(|p| bajo(p)).filter(|n| n.ends_with(".exe")).collect();
    rutas
        .iter()
        .filter_map(|p| {
            let n = bajo(Path::new(p.file_name()?));
            if !matches!(n.as_str(), "globalgamemanagers" | "maindata" | "data.unity3d") {
                return None;
            }
            let datos = p.parent()?;
            let carpeta = datos.file_name()?.to_string_lossy();
            let corte = carpeta.len().checked_sub(5)?;
            if !carpeta.get(corte..)?.eq_ignore_ascii_case("_data") {
                return None;
            }
            let nombre = carpeta[..corte].to_string();
            let base = datos.parent()?.to_path_buf();
            exes.contains(&bajo(&base.join(format!("{nombre}.exe")))).then_some(EnZip { base, nombre })
        })
        .min_by_key(|u| u.base.components().count())
}

/// Lo que REX sabe del juego sin abrirlo.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub zip: EnZip,
    /// Tamaño ya descomprimido.
    pub bytes: u64,
    /// Trae el Direct3D 12 de Unity: juego 3D moderno y pesado.
    pub dx12: bool,
    /// Otros .exe que harían dudar a GameNative (él solo elige si hay uno).
    pub varios: bool,
}

/// Unity trae este vigilante aparte: no hace falta para jugar, gasta memoria y, al haber dos .exe,
/// GameNative no sabe cuál abrir.
fn vigilante(p: &Path) -> bool {
    p.file_name().is_some_and(|n| {
        let n = n.to_string_lossy().to_lowercase();
        n.starts_with("unitycrashhandler") && n.ends_with(".exe")
    })
}

pub fn plan(archivos: &[(PathBuf, u64)]) -> Option<Plan> {
    let zip = en_zip(&archivos.iter().map(|a| a.0.clone()).collect::<Vec<_>>())?;
    let (mut bytes, mut dx12, mut exes) = (0, false, 0);
    for (p, n) in archivos {
        let Ok(rel) = p.strip_prefix(&zip.base) else { continue };
        if vigilante(rel) {
            continue;
        }
        bytes += n;
        let bajo = rel.to_string_lossy().to_lowercase();
        dx12 |= bajo.ends_with("d3d12core.dll");
        // Como GameNative: mira la carpeta y las que están justo dentro, menos los desinstaladores.
        let nombre = bajo.rsplit('/').next().unwrap_or("");
        exes += (rel.components().count() <= 2 && nombre.ends_with(".exe") && !nombre.starts_with("unins")) as u32;
    }
    Some(Plan { zip, bytes, dx12, varios: exes > 1 })
}

/// Lo que recibe la página cuando el archivo es un Unity y el jugador aún no ha dicho que sí.
pub fn aviso(p: &Plan) -> String {
    format!("ES_UNITY:{}", serde_json::json!({ "nombre": p.zip.nombre, "bytes": p.bytes, "dx12": p.dx12 }))
}

/// Queda en la ficha del juego.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Datos {
    /// Número con el que GameNative reconoce el juego (va también en su archivo .gamenative).
    pub app_id: i32,
    pub dx12: bool,
    pub varios: bool,
}

const GAMENATIVE: &str = "app.gamenative";
/// Donde GameNative busca juegos solo (CustomGameScanner.scanRootPaths, 1.4.2).
const RAIZ_GN: &str = "/storage/emulated/0/GameNative/CustomGames";
const RAIZ_REX: &str = "/storage/emulated/0/Download/REX";

/// Carpeta que otras apps pueden leer. Desde Android 11 una app puede crear en Descargas sin permisos.
pub fn carpeta_publica() -> Option<PathBuf> {
    cfg!(target_os = "android").then(|| PathBuf::from(if archivos_de(None) { RAIZ_GN } else { RAIZ_REX }))
}

fn puente(metodo: &str, arg: &str) -> Result<String, String> {
    crate::apk::puente::texto(metodo, Some(arg))
}

/// ¿La app (None = REX) puede leer y escribir todos los archivos?
fn archivos_de(paquete: Option<&str>) -> bool {
    puente("archivosDe", paquete.unwrap_or("")).is_ok_and(|r| r == "1")
}

/// Bytes libres donde está `p` (None = no se pudo saber).
fn libres(p: &Path) -> Option<u64> {
    let p = p.ancestors().find(|a| a.exists())?;
    puente("libres", &p.to_string_lossy()).ok()?.parse().ok()
}

/// Falta de espacio dicha antes de empezar, no a la mitad.
fn hay_sitio(libres: Option<u64>, bytes: u64, copia: bool) -> Result<(), String> {
    // GameNative copia el juego a su memoria antes de borrar el de aquí: por un momento hay dos.
    let pide = bytes * if copia { 2 } else { 1 } + 300_000_000;
    match libres {
        Some(l) if l < pide => Err(format!(
            "No hay espacio: este juego necesita {:.1} GB libres{} y quedan {:.1} GB. Libera espacio y prueba otra vez.",
            pide as f64 / 1e9,
            if copia { " mientras se prepara" } else { "" },
            l as f64 / 1e9
        )),
        _ => Ok(()),
    }
}

/// Carpeta nueva para el juego, si cabe.
pub fn destino(publica: &Path, p: &Plan) -> Result<PathBuf, String> {
    hay_sitio(libres(publica), p.bytes, publica == Path::new(RAIZ_GN))?;
    crear_destino(publica, &p.zip.nombre)
}

/// Con el juego ya descomprimido: quita el vigilante y le deja a GameNative su número.
pub fn terminar(carpeta: &Path, p: &Plan) -> Result<Datos, String> {
    for e in std::fs::read_dir(carpeta).map_err(|e| e.to_string())?.flatten() {
        if vigilante(&e.path()) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let d = Datos { app_id: numero(), dx12: p.dx12, varios: p.varios };
    marcar(carpeta, d.app_id)?;
    Ok(d)
}

fn numero() -> i32 {
    let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_micros() as u64).unwrap_or(7);
    (n % 2_000_000_000) as i32 + 1
}

fn marcar(carpeta: &Path, app_id: i32) -> Result<(), String> {
    std::fs::write(carpeta.join(".gamenative"), format!("{{\"appId\":{app_id}}}")).map_err(|e| e.to_string())
}

/// Crea una carpeta nueva para el juego (nunca reutiliza una que ya exista).
pub fn crear_destino(publica: &Path, nombre: &str) -> Result<PathBuf, String> {
    let limpio: String = nombre.chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).take(60).collect();
    let limpio = limpio.trim_matches(|c: char| c == '.' || c.is_whitespace());
    let limpio = if limpio.is_empty() { "Juego" } else { limpio };
    let fallo = |e: std::io::Error| format!("No pude crear la carpeta en Descargas/REX (hace falta Android 11 o más nuevo): {e}");
    std::fs::create_dir_all(publica).map_err(fallo)?;
    for i in 1..100 {
        let d = publica.join(if i == 1 { limpio.to_string() } else { format!("{limpio} {i}") });
        match std::fs::create_dir(&d) {
            Ok(()) => return Ok(d),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(fallo(e)),
        }
    }
    Err("Ya hay muchas copias de ese juego en Descargas/REX. Borra alguna.".into())
}

/* ---------------- ¿el teléfono aguanta este juego? ---------------- */

/// (gráfica, RAM de la caja) para que ande algo y para que ande bien. Índices de celular.rs:
/// 100 = Adreno 650. Criterio propio y prudente: falta calibrarlo con celulares reales.
const PIDE: [(&str, (u32, u32), (u32, u32)); 3] = [
    ("ligero", (8, 4), (25, 6)),
    ("medio", (25, 6), (60, 8)),
    ("pesado", (80, 8), (170, 12)),
];

/// Nivel (0 no, 1 justo, 2 bien) y qué le falta: "64bits", "ram", "grafica" o "".
pub fn nivel(gpu: Option<u32>, adreno: bool, ram: u32, arm64: bool, bytes: u64, dx12: bool) -> (u8, &'static str, &'static str) {
    let i = if dx12 || bytes >= 3_000_000_000 { 2 } else if bytes >= 700_000_000 { 1 } else { 0 };
    let (peso, min, bien) = PIDE[i];
    if !arm64 {
        return (0, "64bits", peso);
    }
    let falta = |(g, r): (u32, u32)| if ram < r { "ram" } else if gpu.is_some_and(|x| x < g) { "grafica" } else { "" };
    let f = falta(min);
    if !f.is_empty() {
        return (0, f, peso);
    }
    let f = falta(bien);
    // Los controladores de Windows que usa GameNative (Turnip) son para Adreno: en las demás hay más fallos.
    if f.is_empty() && adreno { (2, "", peso) } else { (1, if f.is_empty() { "grafica" } else { f }, peso) }
}

#[derive(Serialize)]
pub struct Veredicto {
    nivel: u8,
    falta: &'static str,
    peso: &'static str,
    grafica: String,
    ram: u32,
    /// REX puede dejar el juego directo en GameNative.
    archivos: bool,
    /// GameNative está instalado / puede leer los archivos.
    gamenative: bool,
    gamenative_archivos: bool,
    /// Hay sitio para prepararlo (true también si no se pudo saber).
    cabe: bool,
}

#[tauri::command]
pub fn unity_veredicto(renderer: String, bytes: u64, dx12: bool) -> Veredicto {
    let (grafica, gpu) = crate::celular::gpu(&renderer);
    let ram = crate::celular::ram_caja(ram_mb());
    let (nivel, falta, peso) = nivel(gpu, grafica.to_lowercase().contains("adreno"), ram, std::env::consts::ARCH == "aarch64", bytes, dx12);
    let archivos = archivos_de(None);
    let raiz = Path::new(if archivos { RAIZ_GN } else { RAIZ_REX });
    Veredicto {
        nivel, falta, peso, grafica, ram, archivos,
        gamenative: crate::abrir::app_instalada(GAMENATIVE.into()).unwrap_or(false),
        gamenative_archivos: archivos_de(Some(GAMENATIVE)),
        cabe: hay_sitio(libres(raiz), bytes, archivos).is_ok(),
    }
}

/// Abre el ajuste de Android «acceso a todos los archivos» de REX o de GameNative. El jugador decide.
#[tauri::command]
pub fn unity_permiso(gamenative: bool) -> Result<(), String> {
    crate::apk::puente::nada("pedirArchivos", if gamenative { GAMENATIVE } else { "" })
}

/// Argumentos del propio Unity (manual: «Player command line arguments»). Es lo único por juego que se
/// manda: con container_config, GameNative 1.4.2 cambiaría lo demás por valores que no son de este celular.
fn argumentos(modo: &str) -> &'static str {
    match modo {
        "ligero" => "-screen-width 960 -screen-height 540 -screen-fullscreen 1",
        "estable" => "-force-d3d11 -force-gfx-direct",
        "ligero-estable" => "-screen-width 960 -screen-height 540 -screen-fullscreen 1 -force-d3d11 -force-gfx-direct",
        _ => "",
    }
}

/// Abre el juego dentro de GameNative. "abierto"; "falta" = no está instalado;
/// "a_mano" = está en Descargas/REX y hay que agregarlo allá una vez.
/// `agregado` = el jugador dice que ya lo agregó.
#[tauri::command]
pub async fn unity_abrir(app: tauri::AppHandle, id: String, modo: String, agregado: bool) -> Result<&'static str, String> {
    if !crate::abrir::app_instalada(GAMENATIVE.into())? {
        return Ok("falta");
    }
    let dir = crate::juegos::dir_juegos(&app)?;
    let mut j = crate::juegos::buscar_juego(&app, &id)?;
    let c = PathBuf::from(&j.carpeta);
    // Los de antes de la v0.45 no tenían número: se les pone, y se les quita el vigilante.
    if j.unity.is_none() && c.is_dir() {
        let v = crate::intercambio::listar_todo(&c).into_iter().map(|a| (PathBuf::from(a.r), a.b)).collect::<Vec<_>>();
        let p = plan(&v).ok_or("Al juego le faltan archivos. Bórralo y agrégalo otra vez.")?;
        j.unity = Some(terminar(&c, &p)?);
        crate::juegos::escribir_meta(&dir, &j)?;
    }
    let u = j.unity.clone().ok_or("El juego ya no está donde REX lo dejó. Bórralo y agrégalo otra vez.")?;
    if c.starts_with(RAIZ_REX) && !agregado {
        if !archivos_de(None) {
            return Ok("a_mano");
        }
        if c.is_dir() {
            // Mismo almacenamiento: mover es cambiarle el nombre, no copia nada.
            hay_sitio(libres(&c), j.bytes, false)?;
            let nombre = c.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let nueva = crear_destino(Path::new(RAIZ_GN), &nombre)?;
            std::fs::rename(&c, &nueva).map_err(|e| format!("No pude pasar el juego a GameNative: {e}"))?;
            j.carpeta = nueva.to_string_lossy().into();
            j.web = j.carpeta.clone();
            crate::juegos::escribir_meta(&dir, &j)?;
        }
    }
    let pedido = serde_json::json!({ "app_id": u.app_id, "args": argumentos(&modo) }).to_string();
    crate::apk::puente::nada("abrirUnity", &pedido)?;
    Ok("abierto")
}

/* ---------------- Unity para navegador (corre dentro de REX) ---------------- */

/// Los juegos Unity Web vienen comprimidos (Build/x.wasm.br, x.data.gz) y esperan que un servidor diga
/// «Content-Encoding»; el visor de Android no lo entiende en las páginas que sirve la app. Se dejan ya
/// descomprimidos con el MISMO nombre, que es el que busca el juego.
pub fn abrir_web(web: &Path) -> Result<(), String> {
    for e in std::fs::read_dir(web.join("Build")).into_iter().flatten().flatten() {
        let p = e.path();
        let Some(ext) = p.extension().map(|x| x.to_string_lossy().to_lowercase()).filter(|x| x == "br" || x == "gz") else { continue };
        let tmp = p.with_extension("rextmp");
        let r = (|| {
            let f = std::io::BufReader::new(std::fs::File::open(&p)?);
            let mut sale = std::fs::File::create(&tmp)?;
            if ext == "gz" {
                std::io::copy(&mut flate2::read::MultiGzDecoder::new(f), &mut sale)?;
            } else {
                std::io::copy(&mut brotli_decompressor::Decompressor::new(f, 1 << 16), &mut sale)?;
            }
            std::fs::rename(&tmp, &p)
        })();
        if let Err(e) = r {
            let _ = std::fs::remove_file(&tmp);
            // Ya venía sin comprimir: se deja como está.
            if matches!(e.kind(), std::io::ErrorKind::InvalidInput | std::io::ErrorKind::InvalidData | std::io::ErrorKind::UnexpectedEof) {
                continue;
            }
            return Err(format!("No pude preparar el juego: {e}"));
        }
    }
    Ok(())
}

/// RAM que ve Android, en MB (0 = no se pudo leer).
pub fn ram_mb() -> u64 {
    std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|t| t.lines().find_map(|l| l.strip_prefix("MemTotal:")?.split_whitespace().next()?.parse::<u64>().ok()))
        .unwrap_or(0)
        / 1024
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn rutas(v: &[&str]) -> Vec<PathBuf> {
        v.iter().map(PathBuf::from).collect()
    }

    #[test]
    fn reconoce_unity_de_windows() {
        let u = en_zip(&rutas(&["X/Mi Juego.exe", "X/UnityPlayer.dll", "X/Mi Juego_Data/globalgamemanagers"])).unwrap();
        assert_eq!((u.base, u.nombre.as_str()), (PathBuf::from("X"), "Mi Juego"));
        // En la raíz del zip y con otras mayúsculas.
        assert_eq!(en_zip(&rutas(&["game.EXE", "Game_Data/data.unity3d"])).unwrap().base, PathBuf::new());
        // Unity de Linux/Mac, web, o sin el .exe: no.
        assert!(en_zip(&rutas(&["G.x86_64", "G_Data/globalgamemanagers"])).is_none());
        assert!(en_zip(&rutas(&["index.html", "Build/a.data"])).is_none());
        assert!(en_zip(&rutas(&["ñ/mainData", "a.exe"])).is_none());
    }

    #[test]
    fn plan_y_numero_para_gamenative() {
        let v: Vec<(PathBuf, u64)> = [("X/G.exe", 1), ("X/UnityCrashHandler64.exe", 100), ("X/G_Data/mainData", 5), ("otro.txt", 1000)].map(|(a, n)| (a.into(), n)).to_vec();
        let p = plan(&v).unwrap();
        assert_eq!((p.bytes, p.dx12, p.varios), (6, false, false));
        assert!(aviso(&p).starts_with("ES_UNITY:{") && aviso(&p).contains("\"bytes\":6"));
        let mas: Vec<(PathBuf, u64)> = v.into_iter().chain([("X/Launcher.exe".into(), 1), ("X/D3D12/D3D12Core.dll".into(), 1)]).collect();
        let p = plan(&mas).unwrap();
        assert!(p.dx12 && p.varios);
        let d = std::env::temp_dir().join(format!("rex_unity_fin_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for n in ["G.exe", "UnityCrashHandler64.exe"] { std::fs::write(d.join(n), n).unwrap(); }
        let u = terminar(&d, &p).unwrap();
        assert!(u.app_id > 0 && d.join("G.exe").is_file() && !d.join("UnityCrashHandler64.exe").exists());
        let g: serde_json::Value = serde_json::from_slice(&std::fs::read(d.join(".gamenative")).unwrap()).unwrap();
        assert_eq!(g["appId"], u.app_id);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn aguanta_o_no() {
        let mb = 1_000_000;
        // Snapdragon 680 (Adreno 610) con 8 GB: lo ligero justo, lo mediano no.
        assert_eq!(nivel(Some(9), true, 8, true, 300 * mb, false).0, 1);
        assert_eq!(nivel(Some(9), true, 8, true, 1500 * mb, false), (0, "grafica", "medio"));
        // Snapdragon 870 con 8 GB, y 8 Gen 2 con 12 GB.
        assert_eq!(nivel(Some(100), true, 8, true, 1500 * mb, false).0, 2);
        assert_eq!(nivel(Some(410), true, 12, true, 9000 * mb, true).0, 2);
        // Sin Adreno nunca «bien»; 32 bits o poca RAM, no.
        assert_eq!(nivel(Some(290), false, 12, true, 300 * mb, false).0, 1);
        assert_eq!(nivel(Some(100), true, 8, false, mb, false).1, "64bits");
        assert_eq!(nivel(None, false, 3, true, mb, false).1, "ram");
    }

    #[test]
    fn espacio() {
        assert!(hay_sitio(None, 1 << 40, true).is_ok());
        assert!(hay_sitio(Some(1_500_000_000), 1_000_000_000, false).is_ok());
        assert!(hay_sitio(Some(1_500_000_000), 1_000_000_000, true).unwrap_err().contains("2.3 GB"));
    }

    #[test]
    fn unity_web_descomprimido() {
        use std::io::Write;
        let d = std::env::temp_dir().join(format!("rex_unity_web_{}", std::process::id()));
        std::fs::create_dir_all(d.join("Build")).unwrap();
        let mut g = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast());
        g.write_all(b"datos").unwrap();
        std::fs::write(d.join("Build/a.data.gz"), g.finish().unwrap()).unwrap();
        // «hola» en brotli (bloque sin comprimir).
        std::fs::write(d.join("Build/a.wasm.br"), [0x8b, 0x01, 0x80, b'h', b'o', b'l', b'a', 0x03]).unwrap();
        std::fs::write(d.join("Build/a.framework.js.gz"), b"ya abierto").unwrap();
        abrir_web(&d).unwrap();
        let leer = |n: &str| std::fs::read(d.join("Build").join(n)).unwrap();
        assert_eq!(leer("a.data.gz"), b"datos");
        assert_eq!(leer("a.wasm.br"), b"hola");
        assert_eq!(leer("a.framework.js.gz"), b"ya abierto");
        abrir_web(&d).unwrap();
        assert_eq!(leer("a.data.gz"), b"datos");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn destino_nuevo_y_limpio() {
        let p = std::env::temp_dir().join(format!("rex_unity_dest_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        assert_eq!(crear_destino(&p, "A: B?").unwrap(), p.join("A_ B_"));
        assert_eq!(crear_destino(&p, "A: B?").unwrap(), p.join("A_ B_ 2"));
        assert_eq!(crear_destino(&p, "..").unwrap(), p.join("Juego"));
        let _ = std::fs::remove_dir_all(&p);
    }
}
