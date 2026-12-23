//! Juegos de Android en el PC (v0.39) — CAZU — GPL-3.0-or-later
//! - Guarda los .apk/.apks/.xapk del usuario (los que agrega o los que manda el celular).
//! - Los instala y abre con el emulador de Android que tenga (LDPlayer, MuMu o BlueStacks) por adb,
//!   el puente oficial de Android que cada emulador ya trae. REX no los baja: son programas cerrados.
//! - «Por cable»: juega lo instalado en el celular en una ventana del PC con scrcpy (libre).
//! REX no quita licencias ni anti-trampas: si un juego las revisa, puede no abrir en un emulador.
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/* ---------- lista de juegos ---------- */

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct JuegoApk {
    pub paquete: String,
    pub nombre: String,
    /// Nombre del archivo dentro de la carpeta de REX.
    pub archivo: String,
    pub bytes: u64,
    /// Solo trae código para ARM: el emulador lo traduce (más lento, y algunos no abren).
    pub solo_arm: bool,
    /// Por qué puede no abrir en un emulador: «licencia» o el nombre del anti-trampas.
    #[serde(default)]
    pub avisos: Vec<String>,
    /// Versión de esta revisión (los juegos guardados antes se revisan al jugar).
    #[serde(default)]
    pub revisado: u8,
}

/// Protecciones conocidas por su biblioteca. REX solo avisa: no las toca.
const PROTECCIONES: &[(&str, &str)] = &[
    ("libpairipcore.so", "licencia"),
    ("libtersafe.so", "ACE de Tencent"), ("libtersafe2.so", "ACE de Tencent"), ("libtprt.so", "ACE de Tencent"), ("libanogs.so", "ACE de Tencent"),
    ("libnethtprotect.so", "NetEase Protect"),
    ("libxigncode.so", "XIGNCODE3"),
    ("libngpscv.so", "nProtect AppGuard"), ("libcompatible.so", "nProtect AppGuard"),
    ("libcovault-appsec.so", "AppSealing"),
];

fn avisos_de(nombres: &[String], manifiesto: &[u8]) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let mut suma = |a: &str| if !v.iter().any(|x| x == a) { v.push(a.into()) };
    // Permiso con el que un juego pregunta a Google Play si se compró (en UTF-8 o UTF-16).
    let permiso = b"com.android.vending.CHECK_LICENSE";
    let ancho: Vec<u8> = permiso.iter().flat_map(|c| [*c, 0]).collect();
    if manifiesto.windows(permiso.len()).any(|w| w == permiso) || manifiesto.windows(ancho.len()).any(|w| w == ancho) { suma("licencia"); }
    for n in nombres {
        let corto = n.rsplit('/').next().unwrap_or(n).to_lowercase();
        if let Some(p) = PROTECCIONES.iter().find(|p| p.0 == corto) { suma(p.1); }
    }
    v
}

pub(crate) fn carpeta(app: &AppHandle) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?.join("juegos_android");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

pub(crate) fn paquete_valido(p: &str) -> bool {
    p.contains('.') && !p.contains("..") && p.len() < 200 && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

fn abrir_zip(p: &Path) -> Result<zip::ZipArchive<std::fs::File>, String> {
    let f = std::fs::File::open(p).map_err(|e| format!("No pude abrir el archivo: {e}"))?;
    zip::ZipArchive::new(f).map_err(|_| "Ese archivo no es un juego de Android (.apk, .apks o .xapk)".to_string())
}

/// Lee una entrada del zip sin pasar de `tope` bytes.
fn leer<R: Read + std::io::Seek>(z: &mut zip::ZipArchive<R>, n: &str, tope: u64) -> Option<Vec<u8>> {
    let mut v = Vec::new();
    z.by_name(n).ok()?.take(tope).read_to_end(&mut v).ok()?;
    Some(v)
}

/// Partes .apk de un .apks/.xapk (solo las de la raíz).
fn partes<R: Read + std::io::Seek>(z: &zip::ZipArchive<R>) -> Vec<String> {
    z.file_names().filter(|n| n.to_lowercase().ends_with(".apk") && !n.contains(['/', '\\', ':'])).map(String::from).collect()
}

fn arquitecturas<'a>(nombres: impl Iterator<Item = &'a str>) -> (bool, bool) {
    nombres.fold((false, false), |(arm, x86), n| {
        let n = n.replace('-', "_");
        (arm || n.starts_with("lib/arm") || n.contains("config.arm"), x86 || n.starts_with("lib/x86") || n.contains("config.x86"))
    })
}

/// Datos del juego leídos del propio archivo.
pub fn analizar(p: &Path) -> Result<JuegoApk, String> {
    const MALO: &str = "Ese archivo no es un juego de Android (.apk, .apks o .xapk)";
    let bytes = std::fs::metadata(p).map_err(|e| e.to_string())?.len();
    let mut z = abrir_zip(p)?;
    let mut nombre = p.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut arq = arquitecturas(z.file_names());
    let mut nombres: Vec<String> = z.file_names().map(String::from).collect();
    let manifiesto = if let Some(m) = leer(&mut z, "AndroidManifest.xml", 8 << 20) {
        m
    } else {
        for (archivo, campo) in [("rex.json", "nombre"), ("manifest.json", "name")] {
            let v: Option<serde_json::Value> = leer(&mut z, archivo, 1 << 20).and_then(|t| serde_json::from_slice(&t).ok());
            if let Some(n) = v.as_ref().and_then(|v| v[campo].as_str()) { nombre = n.chars().take(120).collect(); break; }
        }
        let mut ps = partes(&z);
        // El principal suele ser base.apk; si no, el más grande.
        ps.sort_by_key(|n| (n != "base.apk", std::cmp::Reverse(z.by_name(n).map(|e| e.size()).unwrap_or(0))));
        let base = ps.first().ok_or(MALO)?.clone();
        // Se saca a un temporal: un juego puede pesar varios GB y no cabe en memoria.
        let tmp = std::env::temp_dir().join(format!("rex_apk_{}_{}.apk", std::process::id(), Instant::now().elapsed().as_nanos() as u64 ^ bytes));
        let r = (|| {
            std::io::copy(&mut z.by_name(&base).map_err(|e| e.to_string())?, &mut std::fs::File::create(&tmp).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
            let mut b = abrir_zip(&tmp)?;
            let (a, x) = arquitecturas(b.file_names());
            arq = (arq.0 || a, arq.1 || x);
            nombres.extend(b.file_names().map(String::from));
            leer(&mut b, "AndroidManifest.xml", 8 << 20).ok_or(MALO.to_string())
        })();
        let _ = std::fs::remove_file(&tmp);
        r?
    };
    let paquete = paquete_de(&manifiesto).filter(|p| paquete_valido(p)).ok_or("No pude leer qué juego es: el archivo está dañado o protegido")?;
    // En los juegos por partes, las bibliotecas van en la parte del procesador.
    for n in partes(&z).into_iter().filter(|n| n.contains("config.arm") || n.contains("config.x86")) {
        let tmp = std::env::temp_dir().join(format!("rex_apk_p_{}_{bytes}.apk", std::process::id()));
        let copiado = z.by_name(&n).ok().and_then(|mut e| std::io::copy(&mut e, &mut std::fs::File::create(&tmp).ok()?).ok());
        if let (Some(_), Ok(p)) = (copiado, abrir_zip(&tmp)) { nombres.extend(p.file_names().map(String::from)); }
        let _ = std::fs::remove_file(&tmp);
    }
    Ok(JuegoApk { archivo: String::new(), solo_arm: arq.0 && !arq.1, avisos: avisos_de(&nombres, &manifiesto), revisado: 1, paquete, nombre, bytes })
}

/// `package` del AndroidManifest.xml binario (AXML).
fn paquete_de(b: &[u8]) -> Option<String> {
    let u16_ = |i: usize| b.get(i..i + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize);
    let u32_ = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
    if u16_(0)? != 3 { return None; }
    let (mut i, mut textos) = (u16_(2)?, None);
    while i + 8 <= b.len() {
        let (tipo, cab, largo) = (u16_(i)?, u16_(i + 2)?, u32_(i + 4)?);
        if largo < 8 { return None; }
        if tipo == 1 { textos = Some((i, cab)); }
        if tipo == 0x0102 {
            let (base, cab) = textos?;
            let texto = |n: usize| -> Option<String> {
                if n >= u32_(base + 8)? { return None; }
                let mut p = base.checked_add(u32_(base + 20)?)?.checked_add(u32_(base + cab + n * 4)?)?;
                if u32_(base + 16)? & 0x100 != 0 {
                    // UTF-8: largo en letras y luego en bytes (1 o 2 bytes cada uno).
                    p += if b.get(p)? & 0x80 != 0 { 2 } else { 1 };
                    let l = *b.get(p)? as usize;
                    let (l, s) = if l & 0x80 != 0 { ((l & 0x7f) << 8 | *b.get(p + 1)? as usize, 2) } else { (l, 1) };
                    String::from_utf8(b.get(p + s..p + s + l)?.to_vec()).ok()
                } else {
                    let l = u16_(p)?;
                    let v: Vec<u16> = b.get(p + 2..p + 2 + l * 2)?.chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                    String::from_utf16(&v).ok()
                }
            };
            let (ini, paso, n) = (i + 16 + u16_(i + 24)?, u16_(i + 26)?, u16_(i + 28)?);
            return (0..n).map(|k| ini + k * paso).find_map(|a| (texto(u32_(a + 4)?)? == "package").then(|| texto(u32_(a + 8)?))?);
        }
        i = i.checked_add(largo)?;
    }
    None
}

fn listar(d: &Path) -> Vec<JuegoApk> {
    let mut v: Vec<JuegoApk> = std::fs::read_dir(d).into_iter().flatten().flatten()
        .filter(|f| f.path().extension().is_some_and(|e| e == "json"))
        .filter_map(|f| serde_json::from_slice(&std::fs::read(f.path()).ok()?).ok())
        .filter(|j: &JuegoApk| paquete_valido(&j.paquete) && !j.archivo.contains(['/', '\\', ':']) && d.join(&j.archivo).is_file())
        .collect();
    v.sort_by_key(|j| j.nombre.to_lowercase());
    v
}

/// Copia el juego a la carpeta de REX (si ya estaba, lo reemplaza cuando la copia terminó).
fn guardar(d: &Path, origen: &Path) -> Result<JuegoApk, String> {
    let mut j = analizar(origen)?;
    let ext = origen.extension().map(|e| e.to_string_lossy().to_lowercase()).filter(|e| ["apk", "apks", "xapk"].contains(&e.as_str())).unwrap_or("apks".into());
    j.archivo = format!("{}.{ext}", j.paquete);
    let (part, destino) = (d.join(format!("{}.part", j.paquete)), d.join(&j.archivo));
    let viejo = listar(d).into_iter().find(|v| v.paquete == j.paquete);
    let _ = std::fs::remove_file(&part);
    // En el mismo disco basta un enlace: no gasta el espacio dos veces.
    if let Err(e) = std::fs::hard_link(origen, &part).or_else(|_| std::fs::copy(origen, &part).map(|_| ())) {
        let _ = std::fs::remove_file(&part);
        return Err(format!("No pude copiar el juego: {e}"));
    }
    std::fs::rename(&part, &destino).map_err(|e| e.to_string())?;
    if let Some(v) = viejo.filter(|v| v.archivo != j.archivo) { let _ = std::fs::remove_file(d.join(v.archivo)); }
    std::fs::write(d.join(format!("{}.json", j.paquete)), serde_json::to_vec(&j).unwrap_or_default()).map_err(|e| e.to_string())?;
    Ok(j)
}

/* ---------- emuladores ---------- */

pub struct Emu {
    id: &'static str,
    nombre: &'static str,
    web: &'static str,
    /// Programas que arrancan el Android (se usa el primero que exista) y su argumento.
    abre: &'static [(&'static str, &'static [&'static str])],
    adb: &'static str,
    puertos: &'static [u16],
    /// Carpetas habituales en cualquier disco.
    donde: &'static [&'static str],
}

pub const EMUS: &[Emu] = &[
    Emu { id: "ldplayer", nombre: "LDPlayer", web: "https://www.ldplayer.net/", abre: &[("ldconsole.exe", &["launch", "--index", "0"])], adb: "adb.exe", puertos: &[5555],
        donde: &["LDPlayer/LDPlayer14", "LDPlayer/LDPlayer9", "Program Files/LDPlayer/LDPlayer14", "Program Files/LDPlayer/LDPlayer9"] },
    Emu { id: "mumu", nombre: "MuMu Player", web: "https://www.mumuplayer.com/", abre: &[("MuMuNxDevice.exe", &["-v", "0"]), ("MuMuPlayer.exe", &["-v", "0"])], adb: "adb.exe", puertos: &[16384, 7555],
        donde: &["Program Files/Netease/MuMuPlayer", "Program Files/Netease/MuMuPlayerGlobal-12.0", "Program Files/Netease/MuMuPlayer-12.0", "Program Files/Netease/MuMu Player 12"] },
    Emu { id: "bluestacks", nombre: "BlueStacks 5", web: "https://www.bluestacks.com/bluestacks-5.html", abre: &[("HD-Player.exe", &[])], adb: "HD-Adb.exe", puertos: &[5555],
        donde: &["Program Files/BlueStacks_nxt"] },
];

#[derive(Serialize)]
pub struct EstadoEmu { id: &'static str, nombre: &'static str, web: &'static str, instalado: bool }

/// Busca un archivo en la carpeta y hasta dos niveles más adentro (MuMu lo pone en nx_main o nx_device).
fn hallar(d: &Path, nombre: &str) -> Option<PathBuf> {
    let mut capa = vec![d.to_path_buf()];
    for _ in 0..3 {
        if let Some(p) = capa.iter().map(|c| c.join(nombre)).find(|p| p.is_file()) { return Some(p); }
        capa = capa.iter().flat_map(|c| std::fs::read_dir(c).into_iter().flatten().flatten()).map(|f| f.path()).filter(|p| p.is_dir()).collect();
    }
    None
}

fn sirve(d: &Path, e: &Emu) -> bool { hallar(d, e.adb).is_some() && e.abre.iter().any(|a| hallar(d, a.0).is_some()) }

#[cfg(windows)]
fn ubicar(app: &AppHandle, e: &Emu) -> Option<PathBuf> {
    let elegida = carpeta(app).ok().and_then(|d| std::fs::read_to_string(d.join(format!("{}.ruta", e.id))).ok()).map(|t| PathBuf::from(t.trim()));
    let discos = (b'C'..=b'Z').map(|l| PathBuf::from(format!("{}:/", l as char))).filter(|p| p.is_dir());
    let fijas = discos.flat_map(|d| e.donde.iter().map(move |x| d.join(x)));
    elegida.into_iter().chain(fijas).chain(del_registro(e)).find(|d| sirve(d, e))
}
#[cfg(not(windows))]
fn ubicar(_: &AppHandle, _: &Emu) -> Option<PathBuf> { None }

/// Carpeta que cada instalador deja en el registro de Windows.
#[cfg(windows)]
fn del_registro(e: &Emu) -> Vec<PathBuf> {
    let claves: &[&str] = match e.id {
        "ldplayer" => &[r"HKCU\Software\XuanZhi", r"HKLM\SOFTWARE\WOW6432Node\XuanZhi"],
        "bluestacks" => &[r"HKLM\SOFTWARE\BlueStacks_nxt"],
        _ => &[r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall", r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"],
    };
    claves.iter().filter_map(|c| correr(&mut Command::new("reg"), &["query", c, "/s"], 15).ok())
        .flat_map(|t| crate::tiendas::reg_bloques(&t)).flat_map(|b| b.1)
        .filter(|(n, v)| ["installdir", "installlocation"].contains(&n.to_lowercase().as_str()) && (e.id != "mumu" || v.to_lowercase().contains("mumu")))
        .map(|(_, v)| PathBuf::from(v.trim_matches('"'))).collect()
}

/// Corre un programa sin ventana y con tiempo máximo; devuelve lo que escribió.
fn correr(c: &mut Command, args: &[&str], segundos: u64) -> Result<String, String> {
    use std::process::Stdio;
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    let mut h = c.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    // adb deja un servidor vivo que hereda las tuberías: no se espera a que se cierren.
    let (tx, rx) = std::sync::mpsc::channel();
    fn lector(mut s: impl Read + Send + 'static, tx: std::sync::mpsc::Sender<Vec<u8>>) {
        std::thread::spawn(move || { let mut b = [0u8; 4096]; while let Ok(n) = s.read(&mut b) { if n == 0 || tx.send(b[..n].to_vec()).is_err() { break; } } });
    }
    if let Some(s) = h.stdout.take() { lector(s, tx.clone()); }
    if let Some(s) = h.stderr.take() { lector(s, tx); }
    let (fin, mut v) = (Instant::now() + Duration::from_secs(segundos), Vec::new());
    let bien = loop {
        while let Ok(x) = rx.try_recv() { v.extend(x); }
        if let Some(s) = h.try_wait().map_err(|e| e.to_string())? { break s.success(); }
        if Instant::now() > fin { let _ = h.kill(); let _ = h.wait(); return Err("El programa tardó demasiado".into()); }
        std::thread::sleep(Duration::from_millis(30));
    };
    while let Ok(x) = rx.recv_timeout(Duration::from_millis(200)) { v.extend(x); }
    let t = String::from_utf8_lossy(&v).trim().to_string();
    if bien { Ok(t) } else { Err(t) }
}

/// BlueStacks: (instancia, puerto, adb encendido) de bluestacks.conf.
fn bluestacks(conf: &str) -> Option<(String, u16, bool)> {
    let val = |k: &str| conf.lines().find_map(|l| l.trim().strip_prefix(k)?.strip_prefix('=').map(|v| v.trim_matches('"').to_string()));
    let inst = conf.lines().find_map(|l| l.trim().strip_prefix("bst.instance.")?.split_once(".status.adb_port=").map(|x| x.0.to_string()))?;
    let puerto = val(&format!("bst.instance.{inst}.status.adb_port"))?.parse().ok()?;
    Some((inst, puerto, val("bst.enable_adb_access").as_deref() == Some("1")))
}

/// De qué emulador es un programa, por su ruta o nombre.
fn familia(exe: &str) -> Option<&'static str> {
    let x = exe.to_lowercase();
    if x.contains("bluestacks") || x.contains("hd-player") { Some("bluestacks") }
    else if x.contains("mumu") || x.contains("nemu") { Some("mumu") }
    else if x.contains("ldplayer") || x.contains("ld9box") || x.contains("ldvbox") || x.contains("dnplayer") { Some("ldplayer") }
    else { None }
}

/// PID que escucha en ese puerto, según `netstat -ano`.
fn pid_del_puerto(netstat: &str, puerto: u16) -> Option<u32> {
    let fin = format!(":{puerto}");
    netstat.lines().map(|l| l.split_whitespace().collect::<Vec<_>>())
        .find(|p| p.len() >= 5 && p[0] == "TCP" && p[1].ends_with(&fin) && (p[2] == "0.0.0.0:0" || p[2] == "[::]:0"))
        .and_then(|p| p.last()?.parse().ok())
}

/// Emulador que tiene ahora mismo ese puerto (LDPlayer y BlueStacks usan los dos el 5555).
fn dueno(puerto: u16) -> Option<&'static str> {
    let pid = sysinfo::Pid::from_u32(pid_del_puerto(&correr(&mut Command::new("netstat"), &["-ano", "-p", "TCP"], 10).ok()?, puerto)?);
    let mut s = sysinfo::System::new().ok()?;
    s.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
    let p = s.process(pid)?;
    p.exe().and_then(|e| familia(&e.to_string_lossy())).or_else(|| familia(&p.name().to_string_lossy()))
}

fn motivo(t: &str) -> String {
    let m = |c: &str| t.contains(c);
    if m("NO_MATCHING_ABIS") { "Este juego es solo para procesadores de celular (ARM) y este emulador no los traduce. Prueba con otro emulador o juega por cable.".into() }
    else if m("MISSING_SPLIT") { "A este juego le faltan partes: viene en varios .apk. Mándalo desde el celular con REX y llega completo.".into() }
    else if m("OLDER_SDK") { "El juego pide un Android más nuevo que el del emulador.".into() }
    else if m("INSUFFICIENT_STORAGE") { "El emulador no tiene espacio: agrándale el disco en sus ajustes.".into() }
    else if m("UPDATE_INCOMPATIBLE") || m("VERSION_DOWNGRADE") { "El emulador ya tiene otra versión de este juego. Desinstálala allí (se borra su partida) y vuelve a probar.".into() }
    else { format!("El emulador no pudo instalarlo: {}", t.lines().last().unwrap_or("sin detalle")) }
}

fn jugar(app: &AppHandle, id: &str, paquete: &str) -> Result<(), String> {
    let di = |t: &str| { let _ = app.emit("apk-pc", t); };
    let e = EMUS.iter().find(|e| e.id == id).ok_or("Emulador desconocido")?;
    let dir = carpeta(app)?;
    let j = listar(&dir).into_iter().find(|j| j.paquete == paquete).ok_or("Ese juego ya no está en REX")?;
    let casa = ubicar(app, e).ok_or_else(|| format!("No encuentro {}. Instálalo o elige su carpeta.", e.nombre))?;
    let adb = hallar(&casa, e.adb).ok_or("Al emulador le falta adb")?;
    let (exe, args) = e.abre.iter().find_map(|a| Some((hallar(&casa, a.0)?, a.1))).ok_or("No encuentro el programa del emulador")?;
    let mut args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let mut puertos = e.puertos.to_vec();
    if e.id == "bluestacks" {
        let conf = std::env::var("ProgramData").map(|p| PathBuf::from(p).join("BlueStacks_nxt/bluestacks.conf")).ok().and_then(|p| std::fs::read_to_string(p).ok());
        if let Some((inst, puerto, adb_si)) = conf.as_deref().and_then(bluestacks) {
            if !adb_si { return Err("En BlueStacks abre Ajustes › Avanzado, enciende «Android Debug Bridge (ADB)», guarda y vuelve a probar.".into()); }
            args = vec!["--instance".into(), inst];
            puertos = vec![puerto];
        }
    }
    if let Some(otro) = puertos.iter().filter_map(|p| dueno(*p)).find(|d| *d != e.id) {
        let otro = EMUS.iter().find(|x| x.id == otro).map_or(otro, |x| x.nombre);
        return Err(format!("{otro} está abierto y ocupa la misma conexión que {}. Ciérralo y vuelve a probar.", e.nombre));
    }
    let conectar = || puertos.iter().map(|p| format!("127.0.0.1:{p}")).find(|s| {
        correr(&mut Command::new(&adb), &["connect", s], 8).is_ok_and(|t| t.contains("connected to"))
            && correr(&mut Command::new(&adb), &["-s", s, "shell", "getprop", "sys.boot_completed"], 8).is_ok_and(|t| t.trim() == "1")
    });
    let mut serie = conectar();
    if serie.is_none() {
        di(&format!("Abriendo {}…", e.nombre));
        let mut c = Command::new(&exe);
        if let Some(p) = exe.parent() { c.current_dir(p); }
        c.args(&args).spawn().map_err(|x| format!("No pude abrir {}: {x}", e.nombre))?;
        let fin = Instant::now() + Duration::from_secs(180);
        while serie.is_none() {
            if Instant::now() > fin { return Err(format!("{} no terminó de arrancar. Ábrelo tú una vez: si avisa de la virtualización (VT), hay que encenderla en la BIOS.", e.nombre)); }
            std::thread::sleep(Duration::from_secs(2));
            serie = conectar();
        }
    }
    let serie = serie.unwrap_or_default();
    let archivo = dir.join(&j.archivo);
    // Marca de «este archivo ya se instaló aquí»: así solo se instala la primera vez.
    let marca = dir.join(format!("{}.{}.ok", j.paquete, e.id));
    let sello = std::fs::metadata(&archivo).ok().map(|m| format!("{} {:?}", m.len(), m.modified().ok())).unwrap_or_default();
    let puesto = correr(&mut Command::new(&adb), &["-s", &serie, "shell", "pm", "path", &j.paquete], 20).is_ok_and(|t| t.contains("package:"));
    if !puesto || std::fs::read_to_string(&marca).ok().as_deref() != Some(&sello) {
        di(&format!("Instalando «{}» en {}…", j.nombre, e.nombre));
        instalar(&adb, &serie, &archivo, &j.paquete)?;
        let _ = std::fs::write(&marca, sello);
    }
    di("Preparando las teclas…");
    let teclas = crate::emuladores::ruta_programa(app, "scrcpy").ok_or("Falta scrcpy".to_string())
        .and_then(|s| crate::apk_teclas::iniciar(app, &dir, &adb, &serie, Some(j.paquete.clone()), &s));
    di(&format!("Abriendo «{}»…", j.nombre));
    let r = correr(&mut Command::new(&adb), &["-s", &serie, "shell", "monkey", "-p", &j.paquete, "-c", "android.intent.category.LAUNCHER", "1"], 30);
    if r.as_ref().map_or_else(|e| e, |t| t).contains("No activities found") || r.is_err() { return Err("Quedó instalado, pero no pude abrirlo: ábrelo desde el emulador.".into()); }
    // El juego abre igual: sin teclas se juega con el ratón.
    if let Err(t) = teclas { di(&format!("El juego abrió, pero sin teclas ({t}). Puedes jugar con el ratón.")); }
    Ok(())
}

fn instalar(adb: &Path, serie: &str, archivo: &Path, paquete: &str) -> Result<(), String> {
    let pasar = |r: Result<String, String>| match r { Ok(t) if !t.contains("Failure") => Ok(()), Ok(t) | Err(t) => Err(motivo(&t)) };
    let mut z = abrir_zip(archivo)?;
    if z.by_name("AndroidManifest.xml").is_ok() {
        return pasar(correr(&mut Command::new(adb).arg("-s").arg(serie).arg("install").arg("-r").arg(archivo), &[], 900));
    }
    let tmp = std::env::temp_dir().join(format!("rex_apk_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).map_err(|e| e.to_string())?;
    let r = (|| {
        let mut sacar = |n: &str, a: &str| -> Result<PathBuf, String> {
            let p = tmp.join(a);
            std::io::copy(&mut z.by_name(n).map_err(|e| e.to_string())?, &mut std::fs::File::create(&p).map_err(|e| e.to_string())?).map_err(|e| format!("No hay espacio para preparar el juego: {e}"))?;
            Ok(p)
        };
        let nombres = partes(&abrir_zip(archivo)?);
        let mut c = Command::new(adb);
        c.arg("-s").arg(serie).arg("install-multiple").arg("-r");
        for (i, n) in nombres.iter().enumerate() { c.arg(sacar(n, &format!("p{i}.apk"))?); }
        pasar(correr(&mut c, &[], 900))?;
        // Datos aparte de los .xapk (.obb).
        for n in abrir_zip(archivo)?.file_names().filter(|n| n.to_lowercase().ends_with(".obb")) {
            let corto = n.rsplit(['/', '\\']).next().unwrap_or(n);
            if !corto.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) { continue; }
            let p = sacar(n, "datos.obb")?;
            let destino = format!("/sdcard/Android/obb/{paquete}/{corto}");
            correr(Command::new(adb).arg("-s").arg(serie).arg("push").arg(&p).arg(destino), &[], 900).map_err(|t| format!("No pude copiar los datos del juego: {t}"))?;
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

/* ---------- por cable (scrcpy) ---------- */

/// Celulares conectados por USB: (serie, estado). Los emuladores y la red no cuentan.
fn celulares(t: &str) -> Vec<(String, String)> {
    t.lines().skip_while(|l| !l.starts_with("List of devices")).skip(1)
        .filter_map(|l| { let mut p = l.split_whitespace(); Some((p.next()?.to_string(), p.next()?.to_string())) })
        .filter(|(s, _)| !s.contains(':') && !s.starts_with("emulator-")).collect()
}

fn cable(app: &AppHandle) -> Result<(), String> {
    let exe = crate::emuladores::ruta_programa(app, "scrcpy").ok_or("FALTA_SCRCPY")?;
    let casa = exe.parent().ok_or("FALTA_SCRCPY")?.to_path_buf();
    let adb = casa.join(if cfg!(windows) { "adb.exe" } else { "adb" });
    let adb = if adb.is_file() { adb } else { PathBuf::from("adb") };
    let l = celulares(&correr(&mut Command::new(&adb), &["devices"], 20).map_err(|e| format!("No pude buscar el celular: {e}"))?);
    let Some((serie, _)) = l.iter().find(|x| x.1 == "device") else {
        return Err(if l.is_empty() {
            "No veo el celular. Conéctalo con un cable USB de datos y enciende la «Depuración USB»: Ajustes › Acerca del teléfono, toca 7 veces «Número de compilación»; luego Ajustes › Opciones de desarrollador › Depuración USB.".into()
        } else { "Mira el celular: acepta «¿Permitir depuración USB?» y vuelve a probar.".to_string() });
    };
    let mut c = Command::new(&exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c.current_dir(&casa).args(["-s", serie, "--stay-awake", "--window-title", "REX · tu celular"]).spawn().map_err(|e| format!("No pude abrir scrcpy: {e}"))?;
    if let Err(t) = crate::apk_teclas::iniciar(app, &carpeta(app)?, &adb, serie, None, &exe) { let _ = app.emit("apk-pc", format!("Tu celular está en pantalla, pero sin teclas ({t}). Usa el ratón.")); }
    Ok(())
}

/* ---------- comandos ---------- */

async fn aparte<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

#[derive(Serialize)]
pub struct EstadoApk { juegos: Vec<JuegoApk>, emuladores: Vec<EstadoEmu>, windows: bool, scrcpy: bool }

#[tauri::command]
pub async fn apk_pc_estado(app: AppHandle) -> Result<EstadoApk, String> {
    aparte(move || Ok(EstadoApk {
        juegos: listar(&carpeta(&app)?),
        emuladores: EMUS.iter().map(|e| EstadoEmu { id: e.id, nombre: e.nombre, web: e.web, instalado: ubicar(&app, e).is_some() }).collect(),
        windows: cfg!(windows),
        scrcpy: crate::emuladores::ruta_programa(&app, "scrcpy").is_some(),
    })).await
}

#[tauri::command]
pub async fn apk_pc_agregar(app: AppHandle, ruta: String) -> Result<JuegoApk, String> {
    aparte(move || guardar(&carpeta(&app)?, Path::new(&ruta))).await
}

/// Borra la copia de REX (no toca el emulador ni sus partidas).
#[tauri::command]
pub fn apk_pc_quitar(app: AppHandle, paquete: String) -> Result<(), String> {
    let d = carpeta(&app)?;
    let j = listar(&d).into_iter().find(|j| j.paquete == paquete).ok_or("Ese juego ya no está")?;
    std::fs::remove_file(d.join(&j.archivo)).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(d.join(format!("{paquete}.json")));
    let _ = std::fs::remove_file(d.join(format!("{paquete}.teclas")));
    for e in EMUS { let _ = std::fs::remove_file(d.join(format!("{paquete}.{}.ok", e.id))); }
    Ok(())
}

/// Avisos de un juego antes de abrirlo (revisa los que se guardaron con una versión vieja).
#[tauri::command]
pub async fn apk_pc_revisar(app: AppHandle, paquete: String) -> Result<Vec<String>, String> {
    aparte(move || {
        let d = carpeta(&app)?;
        let mut j = listar(&d).into_iter().find(|j| j.paquete == paquete).ok_or("Ese juego ya no está en REX")?;
        if j.revisado == 0 {
            let n = analizar(&d.join(&j.archivo))?;
            (j.avisos, j.revisado) = (n.avisos, n.revisado);
            let _ = std::fs::write(d.join(format!("{paquete}.json")), serde_json::to_vec(&j).unwrap_or_default());
        }
        Ok(j.avisos)
    }).await
}

#[tauri::command]
pub async fn apk_pc_jugar(app: AppHandle, emulador: String, paquete: String) -> Result<(), String> {
    aparte(move || jugar(&app, &emulador, &paquete)).await
}

#[tauri::command]
pub fn apk_pc_ubicar(app: AppHandle, emulador: String, carpeta_usuario: String) -> Result<(), String> {
    let e = EMUS.iter().find(|e| e.id == emulador).ok_or("Emulador desconocido")?;
    if !sirve(Path::new(&carpeta_usuario), e) { return Err(format!("No encontré {} en esa carpeta", e.nombre)); }
    std::fs::write(carpeta(&app)?.join(format!("{}.ruta", e.id)), carpeta_usuario).map_err(|e| e.to_string())
}

/// Abre la página oficial de un emulador (solo las de la lista).
#[tauri::command]
pub fn apk_pc_web(emulador: String) -> Result<(), String> {
    // El programa oficial de Google para jugar en el PC lo comprado en Play.
    let web = if emulador == "google" { "https://play.google.com/googleplaygames" } else { EMUS.iter().find(|e| e.id == emulador).ok_or("Emulador desconocido")?.web };
    let (p, a): (&str, &[&str]) = if cfg!(windows) { ("rundll32", &["url.dll,FileProtocolHandler", web]) } else { ("xdg-open", &[web]) };
    Command::new(p).args(a).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn apk_pc_cable(app: AppHandle) -> Result<(), String> {
    aparte(move || cable(&app)).await
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Write;

    #[test]
    fn quien_tiene_el_puerto() {
        let n = "  Proto  Local\r\n  TCP    127.0.0.1:5555   127.0.0.1:50100  ESTABLISHED  9\r\n  TCP    127.0.0.1:5555   0.0.0.0:0   LISTENING  4321\r\n  TCP    127.0.0.1:15555   0.0.0.0:0   LISTENING  7\r\n";
        assert_eq!(pid_del_puerto(n, 5555), Some(4321));
        assert_eq!(pid_del_puerto(n, 555), None);
        assert_eq!(familia(r"C:\Program Files\BlueStacks_nxt\HD-Player.exe"), Some("bluestacks"));
        assert_eq!(familia(r"C:\Program Files\ldplayer9box\Ld9BoxHeadless.exe"), Some("ldplayer"));
        assert_eq!(familia(r"C:\Windows\System32\svchost.exe"), None);
    }

    /// AXML mínimo: <manifest package="…"> con textos UTF-8 o UTF-16.
    fn axml(paquete: &str, utf8: bool) -> Vec<u8> {
        let (mut datos, mut pos) = (Vec::new(), Vec::new());
        for t in ["manifest", "package", paquete] {
            pos.push(datos.len() as u32);
            if utf8 { datos.extend([t.len() as u8, t.len() as u8]); datos.extend(t.bytes()); datos.push(0); }
            else { datos.extend((t.len() as u16).to_le_bytes()); datos.extend(t.encode_utf16().flat_map(|c| c.to_le_bytes())); datos.extend([0, 0]); }
        }
        while datos.len() % 4 != 0 { datos.push(0); }
        let w = |v: &mut Vec<u8>, l: &[u32]| l.iter().for_each(|x| v.extend(x.to_le_bytes()));
        let mut s = vec![1, 0, 28, 0];
        w(&mut s, &[28 + 12 + datos.len() as u32, 3, 0, if utf8 { 0x100 } else { 0 }, 28 + 12, 0]);
        w(&mut s, &pos);
        s.extend(datos);
        let mut e = vec![2, 1, 16, 0];
        w(&mut e, &[16 + 20 + 20, 1, u32::MAX, u32::MAX, 0]);
        e.extend([20, 0, 20, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
        w(&mut e, &[u32::MAX, 1, 2, 0x0300_0008, 2]);
        let mut b = vec![3, 0, 8, 0];
        w(&mut b, &[(8 + s.len() + e.len()) as u32]);
        b.extend(s); b.extend(e);
        b
    }
    fn zip_en(p: &Path, l: &[(&str, &[u8])]) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(p).unwrap());
        for (n, d) in l { z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(d).unwrap(); }
        z.finish().unwrap();
    }

    #[test]
    fn lee_el_paquete() {
        for u in [true, false] {
            let a = axml("com.cazu.juego", u);
            assert_eq!(paquete_de(&a).as_deref(), Some("com.cazu.juego"));
            // Cortado o dañado: nunca se cae.
            for n in 0..a.len() { let _ = paquete_de(&a[..n]); let mut b = a.clone(); b[n] = 0xff; let _ = paquete_de(&b); }
        }
    }

    #[test]
    fn guarda_apk_y_apks() {
        let d = std::env::temp_dir().join(format!("rex_apkpc_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let casa = d.join("casa");
        std::fs::create_dir_all(&casa).unwrap();
        let (apk, apks, malo) = (d.join("Mi juego.apk"), d.join("x.apks"), d.join("m.apk"));
        zip_en(&apk, &[("AndroidManifest.xml", &axml("com.a.b", true)), ("lib/arm64-v8a/libunity.so", b"x")]);
        zip_en(&apks, &[("rex.json", br#"{"nombre":"Bonito"}"#), ("base.apk", &std::fs::read(&apk).unwrap()), ("split_config.x86_64.apk", b"x"), ("../fuera.apk", b"x")]);
        zip_en(&malo, &[("a.txt", b"x")]);
        let j = guardar(&casa, &apk).unwrap();
        assert_eq!((j.paquete.as_str(), j.nombre.as_str(), j.solo_arm), ("com.a.b", "Mi juego", true));
        let k = guardar(&casa, &apks).unwrap();
        assert_eq!((k.nombre.as_str(), k.archivo.as_str(), k.solo_arm), ("Bonito", "com.a.b.apks", false));
        assert_eq!(listar(&casa), vec![k]);
        assert!(!casa.join("com.a.b.apk").exists());
        assert_eq!(partes(&abrir_zip(&apks).unwrap()).len(), 2);
        assert!(j.avisos.is_empty());
        // Protecciones: en la parte del procesador y en el manifiesto.
        let (parte, prot) = (d.join("p.apk"), d.join("prot.apks"));
        zip_en(&parte, &[("lib/arm64-v8a/libpairipcore.so", b"x"), ("lib/arm64-v8a/libtersafe.so", b"x")]);
        zip_en(&prot, &[("base.apk", &std::fs::read(&apk).unwrap()), ("split_config.arm64_v8a.apk", &std::fs::read(&parte).unwrap())]);
        assert_eq!(analizar(&prot).unwrap().avisos, ["licencia", "ACE de Tencent"]);
        assert_eq!(avisos_de(&[], b"..com.android.vending.CHECK_LICENSE.."), ["licencia"]);
        assert!(guardar(&casa, &malo).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn lee_bluestacks_y_celulares() {
        let c = "bst.enable_adb_access=\"1\"\nbst.instance.Pie64.status.adb_port=\"5565\"\n";
        assert_eq!(bluestacks(c), Some(("Pie64".into(), 5565, true)));
        assert!(!bluestacks(&c.replace("access=\"1\"", "access=\"0\"")).unwrap().2);
        let t = "* daemon started\nList of devices attached\nR58N\tdevice\n127.0.0.1:5555\tdevice\nemulator-5554\toffline\nZX1\tunauthorized\n";
        assert_eq!(celulares(t), vec![("R58N".into(), "device".into()), ("ZX1".into(), "unauthorized".into())]);
        assert!(motivo("Failure [INSTALL_FAILED_NO_MATCHING_ABIS: x]").contains("ARM"));
    }

    /// REX_APK=/ruta/a/un.apk cargo test apk_de_verdad -- --ignored
    #[test]
    #[ignore]
    fn apk_de_verdad() { println!("{:?}", analizar(Path::new(&std::env::var("REX_APK").unwrap())).unwrap()); }
}
