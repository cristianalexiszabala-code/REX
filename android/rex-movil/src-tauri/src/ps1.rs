//! PlayStation 1, PSP y PS2 dentro de REX: baja el núcleo libre, y abre la pantalla del juego (kotlin/RexPs1.kt), que
//! corre en un proceso aparte: si un juego falla, REX no se cierra. El motor está en el crate rex-ps1.
//! Firmado: CAZU
use serde_json::{json, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Emitter, Manager};

/// Un motor libre de libretro que corre dentro de REX. `sistema`: archivos propios del emulador (no la BIOS).
struct Motor { consola: &'static str, archivo: &'static str, sistema: &'static str, seña: &'static str, nombre: &'static str }
const MOTORES: &[Motor] = &[
    Motor { consola: "ps1", archivo: "pcsx_rearmed_libretro_android.so", sistema: "", seña: "", nombre: "PlayStation 1" },
    Motor { consola: "psp", archivo: "ppsspp_libretro_android.so", sistema: "PPSSPP", seña: "bios/PPSSPP/compat.ini", nombre: "PSP" },
    // Play! trae su propio arranque: no pide la BIOS de la consola.
    Motor { consola: "ps2", archivo: "play_libretro_android.so", sistema: "", seña: "", nombre: "PlayStation 2" },
];
/// El PSP nuestro: PPSSPP compilado por REX. Su `nombre` es el que ve la gente; se cambia solo aquí. Comparte carpeta, partidas, ajustes y trucos con el de siempre.
const PSP_REX: Motor = Motor { consola: "psp", archivo: "rexpsp_libretro_android.so", sistema: "PPSSPP", seña: "bios/PPSSPP/compat.ini", nombre: "PSREX" };
/// El PS2 nuestro: Play! compilado por REX (android/ps2). Sin BIOS. Comparte carpeta, partidas (también las rápidas), ajustes y trucos con Play!.
const PS2_REX: Motor = Motor { consola: "ps2", archivo: "rexps2_libretro_android.so", sistema: "", seña: "", nombre: "PS2REX" };
fn es_rex(m: &Motor) -> bool { m.archivo == PSP_REX.archivo || m.archivo == PS2_REX.archivo }
/// `cual`: «rex» o nada (el de siempre). Solo cuenta en PSP y PS2.
fn motor(consola: &Option<String>, cual: &Option<String>) -> Result<&'static Motor, String> {
    let c = consola.as_deref().unwrap_or("ps1");
    match (c, cual.as_deref()) { ("psp", Some("rex")) => return Ok(&PSP_REX), ("ps2", Some("rex")) => return Ok(&PS2_REX), _ => {} }
    MOTORES.iter().find(|m| m.consola == c).ok_or_else(|| "Esa consola no se juega dentro de REX".into())
}

fn carpeta(app: &AppHandle, m: &Motor) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join(m.consola))
}
fn abi() -> Option<&'static str> {
    match std::env::consts::ARCH { "aarch64" => Some("arm64-v8a"), "arm" => Some("armeabi-v7a"), "x86_64" => Some("x86_64"), _ => None }
}
/// PS2 y el PSP nuestro necesitan un celular de 64 bits.
fn puede_en(m: &Motor, abi: &str) -> bool { abi != "armeabi-v7a" || (m.consola != "ps2" && !es_rex(m)) }
fn puede(m: &Motor) -> bool { abi().is_some_and(|a| puede_en(m, a)) }
/// Donde quedan los motores que compila REX.
fn de_rex(m: &Motor, abi: &str) -> String { format!("https://github.com/cristianalexiszabala-code/REX/releases/latest/download/rex{}-{abi}.zip", m.consola) }
fn direccion(m: &Motor, abi: &str) -> String {
    if es_rex(m) { return de_rex(m, abi) }
    format!("https://buildbot.libretro.com/nightly/android/latest/{abi}/{}.zip", m.archivo)
}
fn listo(dir: &Path, m: &Motor) -> bool { dir.join(m.archivo).is_file() && (m.seña.is_empty() || dir.join(m.seña).is_file()) }

/// Se sube cuando cambia android/psp (igual que en el PC, emu_juego.rs): a quien tenga uno anterior se le ofrece actualizarlo.
const PSREX_V: &str = "4";
/// Lo mismo con android/ps2.
const PS2REX_V: &str = "2";
/// Y con android/ps1. Su archivo se llama igual que el de libretro: sin marca, es el de antes o el de ellos.
const PS1_V: &str = "2";
/// Dónde se apunta qué versión se bajó, y cuál es la de ahora.
fn marca(m: &Motor) -> Option<(&'static str, &'static str)> {
    if m.archivo == PSP_REX.archivo { Some(("rexpsp.version", PSREX_V)) } else if m.archivo == PS2_REX.archivo { Some(("rexps2.version", PS2REX_V)) } else if m.consola == "ps1" { Some(("rexps1.version", PS1_V)) } else { None }
}
fn viejo(dir: &Path, m: &Motor) -> bool {
    marca(m).is_some_and(|(nombre, v)| dir.join(m.archivo).is_file() && std::fs::read_to_string(dir.join(nombre)).map_or(true, |x| x.trim() != v))
}

/// `consola`: «ps1» (si no se dice), «psp» o «ps2». `motor`: «rex» para el PSP o el PS2 nuestros.
#[tauri::command]
pub fn ps1_estado(app: AppHandle, consola: Option<String>, motor: Option<String>) -> Result<Value, String> {
    let m = self::motor(&consola, &motor)?;
    let dir = carpeta(&app, m)?;
    Ok(json!({ "listo": listo(&dir, m), "viejo": viejo(&dir, m), "sirve": cfg!(target_os = "android") && puede(m), "nombre": m.nombre }))
}

/// Todos los ajustes con su explicación, para que el jugador los vea y los mueva.
#[tauri::command]
pub fn ps1_opciones(consola: Option<String>) -> Value {
    json!(rex_ps1::vivo::Consola::de(consola.as_deref().unwrap_or("ps1")).map(rex_ps1::opciones::de).unwrap_or_default())
}

/// Lo último que la persona cambió con ese juego abierto: `{calidad, ajustes}`, o null.
#[tauri::command]
pub fn ps1_ajustes(app: AppHandle, consola: Option<String>, id: String) -> Result<Value, String> {
    let f = carpeta(&app, motor(&consola, &None)?)?.join("ajustes").join(format!("{}.json", rex_ps1::partidas::limpio(&id)));
    Ok(std::fs::read(f).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null))
}

/// Paquete de texturas HD de ese juego de PSP (PPSSPP y PSREX comparten la carpeta).
#[tauri::command]
pub fn psp_texturas(app: AppHandle, serie: String) -> bool {
    carpeta(&app, &MOTORES[1]).is_ok_and(|d| crate::play_texturas::hay(&d, &serie))
}
#[tauri::command]
pub async fn psp_texturas_poner(app: AppHandle, uri: String, serie: String, reemplazar: bool) -> Result<usize, String> {
    use tauri::Emitter;
    if !uri_buena(&uri) { return Err("REX no puede abrir ese archivo".into()) }
    let d = carpeta(&app, &MOTORES[1])?;
    crate::play::aparte(move || {
        let libre = crate::play::orden(json!({ "que": "propia" }))?["libre"].as_u64().unwrap_or(u64::MAX);
        let mut visto = 0;
        crate::play_texturas::poner(crate::play::abrir_uri(&uri)?.into(), &d, &serie, reemplazar, libre, &mut |hechos, total| {
            let va = hechos * 100 / total.max(1);
            if va != visto { visto = va; let _ = app.emit("texturas-avance", va); }
        })
    }).await
}
#[tauri::command]
pub fn psp_texturas_quitar(app: AppHandle, serie: String) -> Result<(), String> {
    crate::play_texturas::quitar(&carpeta(&app, &MOTORES[1])?, &serie)
}

/// Si el último juego se cerró solo: cuál fue y por qué. RexPs1.kt deja «abriendo.json» mientras el juego está a la vista.
#[tauri::command]
pub fn ps1_caida(app: AppHandle) -> Option<Value> {
    MOTORES.iter().find_map(|m| {
        let dir = carpeta(&app, m).ok()?;
        let marca = dir.join("abriendo.json");
        let mut v: Value = serde_json::from_slice(&std::fs::read(&marca).ok()?).ok()?;
        let pid = v["pid"].as_i64()?;
        // Sigue abierto: la página se ve un momento mientras entra el juego.
        if std::fs::read_to_string(format!("/proc/{pid}/cmdline")).is_ok_and(|c| c.contains(":ps1")) { return None }
        let _ = std::fs::remove_file(&marca);
        let salida = crate::play::orden(json!({ "que": "salida", "pid": pid })).unwrap_or(Value::Null);
        let dijo = std::fs::read(dir.join("ultimo.txt")).ok().map(|b| String::from_utf8_lossy(&b).trim().to_string()).unwrap_or_default();
        let _ = std::fs::remove_file(dir.join("ultimo.txt"));
        // La persona la quitó de la lista de apps, o Android la detuvo a mano: no es una falla.
        if salida["motivo"] == "persona" { return None }
        v["consola"] = json!(m.consola);
        v["motivo"] = salida["motivo"].clone();
        v["detalle"] = json!([dijo.as_str(), salida["detalle"].as_str().unwrap_or("")].iter().filter(|x| !x.is_empty()).copied().collect::<Vec<_>>().join("\n"));
        Some(v)
    })
}
/// La dirección de este celular en el wifi, para invitar a jugar.
#[tauri::command]
pub fn amigos_ip() -> Option<String> {
    rex_ps1::amigos::mis_ip().first().map(|ip| ip.to_string())
}
/// Quién está invitando en esta red.
#[tauri::command]
pub async fn amigos_buscar() -> Result<Vec<Value>, String> {
    tauri::async_runtime::spawn_blocking(|| rex_ps1::amigos::buscar(std::time::Duration::from_millis(1500))
        .map(|l| l.into_iter().map(|(ip, juego)| json!({ "ip": ip.to_string(), "juego": juego })).collect()))
        .await.map_err(|e| e.to_string())?
}

/// PS3 necesita un procesador ARM v8.1 o más nuevo (instrucciones atómicas LSE).
#[tauri::command]
pub fn ps3_puede() -> bool {
    #[cfg(all(target_os = "android", target_arch = "aarch64"))]
    { std::arch::is_aarch64_feature_detected!("lse") }
    #[cfg(not(all(target_os = "android", target_arch = "aarch64")))]
    { false }
}

/// Baja el motor de libretro: PCSX-ReARMed (1 MB) o PPSSPP (8 MB y 10 MB de letras y ajustes por juego).
/// Avisa por «ps1-baja» con el porcentaje.
#[tauri::command]
pub async fn ps1_bajar(app: AppHandle, consola: Option<String>, motor: Option<String>) -> Result<(), String> {
    let m = self::motor(&consola, &motor)?;
    let abi = abi().filter(|_| puede(m)).ok_or_else(|| format!("Este teléfono no puede con el emulador de {}", m.nombre))?;
    let dir = carpeta(&app, m)?;
    let partes = if m.sistema.is_empty() { 1 } else { 2 };
    if !dir.join(m.archivo).is_file() || viejo(&dir, m) {
        // PS1: el mismo motor en la versión que REX compila y prueba (android/ps1); si no está, el de libretro.
        let nuestro = if m.consola == "ps1" { traer(&app, m, &de_rex(m, abi), 0, partes).await.ok() } else { None };
        if m.consola == "ps1" && nuestro.is_none() && dir.join(m.archivo).is_file() { return Err("No pude bajar el motor nuevo de PS1. Puedes seguir jugando con el que tienes".into()) }
        let es_nuestro = m.consola != "ps1" || nuestro.is_some();
        let zip = match nuestro { Some(z) => z, None => traer(&app, m, &direccion(m, abi), 0, partes).await? };
        let (a, d) = (dir.join(m.archivo), dir.clone());
        en_hilo(move || {
            let mut so = nucleo_del_zip(&zip, m)?;
            if m.consola == "psp" && !es_rex(m) { rex_ps1::nucleo::preparar_psp(&mut so); }
            rex_ps1::partidas::escribir(&a, &so)?;
            if let Some((nombre, v)) = marca(m).filter(|_| es_nuestro) { rex_ps1::partidas::escribir(&d.join(nombre), v.as_bytes())?; }
            Ok(())
        }).await?;
    }
    if !listo(&dir, m) {
        let zip = traer(&app, m, &format!("https://buildbot.libretro.com/assets/system/{}.zip", m.sistema), 1, partes).await?;
        en_hilo(move || sistema_del_zip(&zip, m, &dir.join("bios"))).await?;
    }
    Ok(())
}
async fn en_hilo(f: impl FnOnce() -> Result<(), String> + Send + 'static) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}
async fn traer(app: &AppHandle, m: &Motor, url: &str, parte: u64, partes: u64) -> Result<Vec<u8>, String> {
    let mal = |_| format!("No pude bajar el emulador de {} (¿hay internet?)", m.nombre);
    let r = reqwest::Client::new().get(url).send().await.map_err(mal)?;
    // La versión nueva puede estar a medio subir: el internet no tiene la culpa.
    if es_rex(m) && r.status() == reqwest::StatusCode::NOT_FOUND { return Err(format!("{} todavía no está listo para bajar. Mientras tanto, usa {}.", m.nombre, if m.consola == "ps2" { "Play!" } else { "PPSSPP" })) }
    let mut r = r.error_for_status().map_err(mal)?;
    let total = r.content_length().unwrap_or(10 << 20).max(1);
    let (mut b, mut antes) = (Vec::new(), 101);
    while let Some(c) = r.chunk().await.map_err(mal)? {
        b.extend_from_slice(&c);
        if b.len() > 64 << 20 { return Err("La descarga es demasiado grande; no la uso".into()) }
        let pct = (parte * 100 + (b.len() as u64 * 100 / total).min(100)) / partes;
        if pct != antes { antes = pct; let _ = app.emit("ps1-baja", json!({ "consola": m.consola, "motor": es_rex(m).then_some("rex"), "pct": pct })); }
    }
    Ok(b)
}

/// libretro no publica huellas: al menos el zip debe traer solo el núcleo, de tamaño razonable y ser un programa.
fn nucleo_del_zip(zip: &[u8], m: &Motor) -> Result<Vec<u8>, String> {
    const TOPE: u64 = 64 << 20;
    let no = || format!("La descarga no es el emulador de {}; no la uso", m.nombre);
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip)).map_err(|_| "El emulador se bajó dañado. Prueba otra vez.")?;
    if z.len() != 1 { return Err("La descarga trae archivos de más; no la uso".into()) }
    let f = z.by_index(0).map_err(|e| e.to_string())?;
    if f.name() != m.archivo || f.size() > TOPE { return Err(no()) }
    let mut b = Vec::new();
    f.take(TOPE).read_to_end(&mut b).map_err(|e| e.to_string())?;
    if !b.starts_with(b"\x7fELF") { return Err(no()) }
    Ok(b)
}
/// Los archivos propios del emulador, todos bajo su carpeta. La seña va de última: si algo falla, se repite.
fn sistema_del_zip(zip: &[u8], m: &Motor, a: &Path) -> Result<(), String> {
    let mal = |e: std::io::Error| format!("No pude guardar el emulador: {e}");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip)).map_err(|_| "El emulador se bajó dañado. Prueba otra vez.")?;
    let (mut ultimo, mut queda) = (None, 128u64 << 20);
    for i in 0..z.len() {
        let f = z.by_index(i).map_err(|e| e.to_string())?;
        let Some(r) = f.enclosed_name().filter(|r| r.starts_with(m.sistema)) else { return Err("La descarga trae archivos de más; no la uso".into()) };
        if f.is_dir() { continue }
        let mut b = Vec::new();
        f.take(queda).read_to_end(&mut b).map_err(mal)?;
        queda -= b.len() as u64;
        if Path::new("bios").join(&r) == Path::new(m.seña) { ultimo = Some(b); continue }
        let r = a.join(r);
        if let Some(d) = r.parent() { std::fs::create_dir_all(d).map_err(mal)? }
        std::fs::write(r, b).map_err(mal)?;
    }
    let seña = a.parent().unwrap_or(a).join(m.seña);
    rex_ps1::partidas::escribir(&seña, &ultimo.ok_or("La descarga vino incompleta. Prueba otra vez.")?)
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct Archivo { nombre: String, uri: String }

/// Un juego elegido con el selector de Android, o uno que REX descomprimió en su propia carpeta.
fn uri_buena(u: &str) -> bool {
    u.starts_with("content://") || (u.starts_with("file:///") && u.contains("/Android/data/com.cazu.rex.movil/files/") && !u.contains(".."))
}

fn crc(uri: &str, nombre: &str) -> Option<u32> {
    use crate::play_disco as d;
    let mut f = crate::play::abrir_uri(uri).ok()?;
    if nombre.to_ascii_lowercase().ends_with(".cso") { d::crc_ps2(&mut d::Cso::abrir(f).ok()?).ok() } else { d::crc_ps2(&mut f).ok() }
}

/// Abre un juego. `archivos` son el principal y sus vecinos (.cue + .bin).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn ps1_jugar(app: AppHandle, archivos: Vec<Archivo>, principal: String, titulo: String, id: String, calidad: String,
    ajustes: Option<std::collections::HashMap<String, String>>, serie: Option<String>, consola: Option<String>, motor: Option<String>) -> Result<(), String> {
    let m = self::motor(&consola, &motor)?;
    let dir = carpeta(&app, m)?;
    let nucleo = dir.join(m.archivo);
    if !listo(&dir, m) { return Err(format!("Falta bajar el emulador de {}", m.nombre)) }
    if !archivos.iter().any(|a| a.nombre == principal) { return Err("No encuentro el archivo del juego".into()) }
    if archivos.iter().any(|a| !uri_buena(&a.uri)) { return Err("REX no puede abrir ese archivo".into()) }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let a = archivos.iter().find(|a| a.nombre == principal).map(|a| a.uri.clone()).unwrap_or_default();
    if m.consola == "ps2" && [".iso", ".bin", ".img"].iter().any(|x| principal.to_ascii_lowercase().ends_with(x)) {
        if let Ok(mut f) = crate::play::abrir_uri(&a) { crate::play_disco::arranca_ps2(&mut f)? }
    }
    let mut p = pedido(&nucleo, &dir, archivos, principal, titulo, id, calidad, ajustes.unwrap_or_default());
    p["consola"] = json!(m.consola);
    marcar_motor(&mut p, m);
    let mut serie = serie.unwrap_or_default();
    if m.consola == "ps2" {
        // Sus listas de trucos van por serie y CRC del programa: «SLUS-21441_fe961d28».
        if let Some(c) = p["archivos"].as_array().into_iter().flatten().find(|a| a["nombre"] == p["principal"]).and_then(|a| crc(a["uri"].as_str()?, p["principal"].as_str()?)) { serie = format!("{serie}_{c:08x}") }
    }
    p["serie"] = json!(serie);
    abrir_pantalla(&p.to_string())
}
/// Las partidas rápidas de un motor de PSP pueden no abrir en el otro: cada uno guarda las suyas. Las de PS2 abren en los dos.
fn marcar_motor(p: &mut Value, m: &Motor) {
    if !es_rex(m) { return }
    p["motor"] = json!("rex");
    if m.consola == "psp" { p["rapidas"] = json!("rapidas_rex"); }
}
#[allow(clippy::too_many_arguments)]
fn pedido(nucleo: &Path, datos: &Path, archivos: Vec<Archivo>, principal: String, titulo: String, id: String, calidad: String, ajustes: std::collections::HashMap<String, String>) -> Value {
    json!({ "nucleo": nucleo, "datos": datos, "archivos": archivos, "principal": principal, "titulo": titulo, "id": id, "calidad": calidad, "ajustes": ajustes })
}

#[cfg(not(target_os = "android"))]
fn abrir_pantalla(_: &str) -> Result<(), String> { Err("Los juegos de PS1 se juegan en la app de Android".into()) }

#[cfg(target_os = "android")]
fn abrir_pantalla(pedido: &str) -> Result<(), String> {
    use jni::objects::JValue;
    crate::capa::android::con_env(|env, act| {
        let intent = env.new_object("android/content/Intent", "()V", &[])?;
        let clase = env.new_string("com.cazu.rex.movil.RexPs1")?;
        env.call_method(&intent, "setClassName", "(Landroid/content/Context;Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(act), JValue::Object(&clase)])?;
        let (k, v) = (env.new_string("pedido")?, env.new_string(pedido)?);
        env.call_method(&intent, "putExtra", "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&k), JValue::Object(&v)])?;
        // Lo que da tao es la aplicación, no la pantalla: sin NEW_TASK, Android lanza una excepción siempre.
        env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(0x1000_0000)])?;
        env.call_method(act, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
        Ok(())
    })
}

/// Lo que llama RexPs1.kt. Todo desde el hilo del juego, menos `superficie`.
#[cfg(target_os = "android")]
mod nativo {
    use jni::objects::{JClass, JIntArray, JObject, JObjectArray, JShortArray, JString};
    use jni::sys::{jdoubleArray, jint, jshortArray, jstring};
    use jni::JNIEnv;
    use rex_ps1::nucleo::{poner_pintor, Cuadro, Partida, Pedido};
    use serde_json::{json, Value};
    use std::ffi::c_void;
    use std::os::fd::FromRawFd;
    use std::sync::Mutex;

    #[repr(C)]
    struct Lienzo { ancho: i32, alto: i32, salto: i32, formato: i32, bits: *mut c_void, _r: [u32; 6] }
    #[link(name = "android")]
    extern "C" {
        fn ANativeWindow_fromSurface(env: *mut jni::sys::JNIEnv, s: jni::sys::jobject) -> *mut c_void;
        fn ANativeWindow_release(v: *mut c_void);
        fn ANativeWindow_setBuffersGeometry(v: *mut c_void, w: i32, h: i32, f: i32) -> i32;
        fn ANativeWindow_lock(v: *mut c_void, b: *mut Lienzo, r: *mut c_void) -> i32;
        fn ANativeWindow_unlockAndPost(v: *mut c_void) -> i32;
    }
    /// La ventana y el tamaño que se le pidió. Android escala hasta la pantalla con la gráfica: casi no cuesta.
    struct Ventana { v: *mut c_void, geo: (usize, usize, i32) }
    unsafe impl Send for Ventana {}
    static VENTANA: Mutex<Option<Ventana>> = Mutex::new(None);

    struct Guardada(Option<Partida>);
    unsafe impl Send for Guardada {}
    static PARTIDA: Mutex<Guardada> = Mutex::new(Guardada(None));

    fn pintar(c: Cuadro) {
        let mut g = VENTANA.lock().unwrap_or_else(|e| e.into_inner());
        let Some(w) = g.as_mut() else { return };
        // En cámara rápida, mostrar cada cuadro frena el juego a lo que refresca la pantalla.
        static ULTIMA: Mutex<Option<std::time::Instant>> = Mutex::new(None);
        {
            let mut u = ULTIMA.lock().unwrap_or_else(|e| e.into_inner());
            if rex_ps1::nucleo::sin_hora() && u.is_some_and(|t| t.elapsed().as_millis() < 15) { return }
            *u = Some(std::time::Instant::now());
        }
        let f = if c.formato == 1 { 2 } else { 4 }; // RGBX_8888 o RGB_565
        unsafe {
            if w.geo != (c.ancho, c.alto, f) {
                if ANativeWindow_setBuffersGeometry(w.v, c.ancho as i32, c.alto as i32, f) != 0 { return }
                w.geo = (c.ancho, c.alto, f);
            }
            rex_ps1::nucleo::esperar_hora();
            let mut b: Lienzo = std::mem::zeroed();
            if ANativeWindow_lock(w.v, &mut b, std::ptr::null_mut()) != 0 { return }
            if !b.bits.is_null() && b.formato == f {
                let (an, al) = (c.ancho.min(b.ancho as usize), c.alto.min(b.alto as usize));
                for y in 0..al {
                    let de = &c.datos[y * c.salto..];
                    if f == 4 {
                        let a = (b.bits as *mut u16).add(y * b.salto as usize);
                        if c.formato == 2 { std::ptr::copy_nonoverlapping(de.as_ptr(), a as *mut u8, an * 2) }
                        else { for x in 0..an { let p = u16::from_le_bytes([de[x * 2], de[x * 2 + 1]]); *a.add(x) = (p & 0x7FE0) << 1 | p & 0x1F } }
                    } else {
                        let a = (b.bits as *mut u8).add(y * b.salto as usize * 4);
                        for x in 0..an { let p = &de[x * 4..x * 4 + 4]; std::ptr::copy_nonoverlapping([p[2], p[1], p[0], 255].as_ptr(), a.add(x * 4), 4) }
                    }
                }
            }
            ANativeWindow_unlockAndPost(w.v);
        }
    }

    fn texto(env: &mut JNIEnv, s: &JString) -> String { env.get_string(s).map(|x| x.into()).unwrap_or_default() }
    fn sale(env: &JNIEnv, s: &str) -> jstring { env.new_string(s).map_or(std::ptr::null_mut(), |x| x.into_raw()) }

    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_abrir(mut env: JNIEnv, _: JClass, pedido: JString, nombres: JObjectArray, fds: JIntArray) -> jstring {
        let r = (|| -> Result<(), String> {
            let e = |e: jni::errors::Error| e.to_string();
            let n = env.get_array_length(&fds).map_err(e)?;
            let mut fd = vec![0; n as usize];
            env.get_int_array_region(&fds, 0, &mut fd).map_err(e)?;
            // Kotlin soltó los descriptores (detachFd): desde aquí los cierra Rust.
            let archivos: Vec<std::fs::File> = fd.iter().map(|x| unsafe { std::fs::File::from_raw_fd(*x) }).collect();
            let mut lista = vec![];
            for (i, f) in archivos.into_iter().enumerate() {
                let s = JString::from(env.get_object_array_element(&nombres, i as i32).map_err(e)?);
                lista.push((texto(&mut env, &s), f));
            }
            if let Ok(vm) = env.get_java_vm() { rex_ps1::nucleo::poner_java(vm.get_java_vm_pointer() as usize) }
            let p: Pedido = serde_json::from_str(&texto(&mut env, &pedido)).map_err(|e| e.to_string())?;
            let mut g = PARTIDA.lock().unwrap_or_else(|e| e.into_inner());
            g.0 = None;
            poner_pintor(Some(Box::new(pintar)));
            let j = Partida::abrir(p, lista)?;
            // PS1 dibuja sin la gráfica: solo pasa por ella si hay filtros de REX que ponerle. Si no se puede, sale como siempre.
            if rex_ps1::grafica::hay_repaso() || rex_ps1::grafica::hay_luz() { if let Err(e) = j.con_grafica_propia() { rex_ps1::nucleo::apuntar(&e) } }
            *PAREJO.lock().unwrap_or_else(|e| e.into_inner()) = None;
            g.0 = Some(j);
            Ok(())
        })();
        sale(&env, &r.err().unwrap_or_default())
    }

    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_superficie(env: JNIEnv, _: JClass, s: JObject) {
        // PSP dibuja con la gráfica: su ventana la lleva rex_ps1::grafica, que la suelta al cambiarla.
        rex_ps1::grafica::poner_ventana(if s.is_null() { 0 } else { unsafe { ANativeWindow_fromSurface(env.get_raw(), s.as_raw()) as usize } });
        let mut g = VENTANA.lock().unwrap_or_else(|e| e.into_inner());
        unsafe {
            if let Some(v) = g.take() { ANativeWindow_release(v.v) }
            if !s.is_null() {
                let v = ANativeWindow_fromSurface(env.get_raw(), s.as_raw());
                if !v.is_null() { *g = Some(Ventana { v, geo: (0, 0, 0) }) }
            }
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_av(env: JNIEnv, _: JClass) -> jdoubleArray {
        let g = PARTIDA.lock().unwrap_or_else(|e| e.into_inner());
        let (f, h, a) = g.0.as_ref().map_or((60.0, 44100.0, 1.333), |p| p.av());
        let Ok(r) = env.new_double_array(3) else { return std::ptr::null_mut() };
        let _ = env.set_double_array_region(&r, 0, &[f, h, a as f64]);
        r.into_raw()
    }

    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_hora(_: JNIEnv, _: JClass, ns: jni::sys::jlong) -> jni::sys::jlong { rex_ps1::nucleo::poner_hora(ns) }

    /// PS2: cuántas veces hubo que sacarlo de una carga larga.
    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_forzados(_: JNIEnv, _: JClass) -> jint { rex_ps1::nucleo::FORZADOS.load(std::sync::atomic::Ordering::Relaxed) as jint }

    static PAREJO: Mutex<Option<rex_ps1::sonido::Parejo>> = Mutex::new(None);
    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_parejo(env: JNIEnv, _: JClass, s: JShortArray, en: jint, caben: jint, hz: jint) -> jshortArray {
        let mut m = vec![0i16; env.get_array_length(&s).unwrap_or(0) as usize];
        if env.get_short_array_region(&s, 0, &mut m).is_err() { return std::ptr::null_mut() }
        let d = PAREJO.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(Default::default)
            .pasar(&m, en as f64, caben.max(1) as f64, hz.max(1) as f64, rex_ps1::sistema::ns());
        let Ok(r) = env.new_short_array(d.len() as i32) else { return std::ptr::null_mut() };
        let _ = env.set_short_array_region(&r, 0, &d);
        JShortArray::into_raw(r)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_segundo(_: JNIEnv, _: JClass, botones: jint, lx: jint, ly: jint, rx: jint, ry: jint) {
        Partida::segundo(botones as u16, [lx as i16, ly as i16, rx as i16, ry as i16]);
    }
    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_cuadro(env: JNIEnv, _: JClass, botones: jint, lx: jint, ly: jint, rx: jint, ry: jint, lleno: jint) -> jshortArray {
        let g = PARTIDA.lock().unwrap_or_else(|e| e.into_inner());
        let s = g.0.as_ref().map(|p| { p.rapido(botones >> 16 & 1 != 0); p.cuadro(botones as u16, [lx as i16, ly as i16, rx as i16, ry as i16], lleno.max(0) as u32) }).unwrap_or_default();
        let Ok(r) = env.new_short_array(s.len() as i32) else { return std::ptr::null_mut() };
        let _ = env.set_short_array_region(&r, 0, &s);
        JShortArray::into_raw(r)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_cerrar(_: JNIEnv, _: JClass) {
        PARTIDA.lock().unwrap_or_else(|e| e.into_inner()).0 = None;
    }

    /// Todo lo demás: orden y datos en JSON; vuelve {"error"} o lo pedido.
    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_orden(mut env: JNIEnv, _: JClass, que: JString, datos: JString) -> jstring {
        let (que, datos) = (texto(&mut env, &que), texto(&mut env, &datos));
        let v: Value = serde_json::from_str(&datos).unwrap_or(Value::Null);
        let mut g = PARTIDA.lock().unwrap_or_else(|e| e.into_inner());
        let r = match g.0.as_mut() { Some(p) => rex_ps1::ordenes::orden(p, &que, &v), None => Err("El juego no está abierto".into()) };
        sale(&env, &r.unwrap_or_else(|e| json!({ "error": e })).to_string())
    }

}

#[cfg(test)]
mod pruebas {
    #[test]
    fn eleccion_de_motor() {
        use super::*;
        let s = |x: &str| Some(x.to_string());
        let rex = motor(&s("psp"), &s("rex")).unwrap();
        assert_eq!(rex.archivo, "rexpsp_libretro_android.so");
        assert_eq!(motor(&s("psp"), &None).unwrap().archivo, "ppsspp_libretro_android.so");
        let dos = motor(&s("ps2"), &s("rex")).unwrap();
        assert_eq!((dos.archivo, dos.nombre), ("rexps2_libretro_android.so", "PS2REX"));
        assert_eq!(motor(&s("ps2"), &None).unwrap().archivo, "play_libretro_android.so");
        assert_eq!(direccion(dos, "arm64-v8a"), "https://github.com/cristianalexiszabala-code/REX/releases/latest/download/rexps2-arm64-v8a.zip");
        assert!(es_rex(dos) && puede_en(dos, "arm64-v8a") && !puede_en(dos, "armeabi-v7a"));
        let mut q = json!({});
        marcar_motor(&mut q, dos);
        assert_eq!(q, json!({ "motor": "rex" }));
        // En PS1 se ignora.
        assert_eq!(motor(&None, &s("rex")).unwrap().consola, "ps1");
        assert_eq!(direccion(rex, "arm64-v8a"), "https://github.com/cristianalexiszabala-code/REX/releases/latest/download/rexpsp-arm64-v8a.zip");
        assert!(puede_en(rex, "arm64-v8a") && puede_en(rex, "x86_64") && !puede_en(rex, "armeabi-v7a"));
        assert!(puede_en(motor(&s("psp"), &None).unwrap(), "armeabi-v7a"));
        let mut p = json!({});
        marcar_motor(&mut p, motor(&s("psp"), &None).unwrap());
        assert_eq!(p, json!({}));
        marcar_motor(&mut p, rex);
        assert_eq!(p, json!({ "motor": "rex", "rapidas": "rapidas_rex" }));
    }
    #[test]
    fn solo_el_nucleo() {
        let zip = |n: &[(&str, &[u8])]| {
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
            for (n, d) in n { w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); std::io::Write::write_all(&mut w, d).unwrap(); }
            w.finish().unwrap().into_inner()
        };
        assert!(super::nucleo_del_zip(&zip(&[(super::MOTORES[0].archivo, b"\x7fELFx")]), &super::MOTORES[0]).is_ok());
        assert!(super::nucleo_del_zip(&zip(&[(super::MOTORES[0].archivo, b"MZ")]), &super::MOTORES[0]).is_err());
        assert!(super::nucleo_del_zip(&zip(&[(super::MOTORES[0].archivo, b"\x7fELF"), ("x", b"")]), &super::MOTORES[0]).is_err());
        assert!(super::nucleo_del_zip(b"nada", &super::MOTORES[0]).is_err());
    }
    #[test]
    fn psrex_de_antes_se_actualiza() {
        let d = std::env::temp_dir().join(format!("rex_viejo_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert!(!super::viejo(&d, &super::PSP_REX), "sin motor no hay nada que actualizar");
        std::fs::write(d.join(super::PSP_REX.archivo), b"x").unwrap();
        assert!(super::viejo(&d, &super::PSP_REX), "los de la v0.48 no traen marca");
        std::fs::write(d.join("rexpsp.version"), super::PSREX_V).unwrap();
        assert!(!super::viejo(&d, &super::PSP_REX));
        assert!(!super::viejo(&d, &super::MOTORES[1]));
        assert!(super::MOTORES[0].consola == "ps1" && !super::viejo(&d, &super::MOTORES[0]));
        std::fs::write(d.join(super::MOTORES[0].archivo), b"x").unwrap();
        assert!(super::viejo(&d, &super::MOTORES[0]));
        std::fs::write(d.join(super::PS2_REX.archivo), b"x").unwrap();
        assert!(super::viejo(&d, &super::PS2_REX), "los de la v0.49 no traen marca");
        std::fs::write(d.join("rexps2.version"), super::PS2REX_V).unwrap();
        assert!(!super::viejo(&d, &super::PS2_REX));
        std::fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn sistema_y_rutas() {
        let zip = |n: &[&str]| {
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
            for n in n { w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); std::io::Write::write_all(&mut w, b"x").unwrap(); }
            w.finish().unwrap().into_inner()
        };
        let d = std::env::temp_dir().join(format!("rex_sis_{}", std::process::id()));
        let m = &super::MOTORES[1];
        assert!(super::sistema_del_zip(&zip(&["PPSSPP/a/b.txt"]), m, &d.join("bios")).is_err());
        assert!(super::sistema_del_zip(&zip(&["PPSSPP/compat.ini", "../x"]), m, &d.join("bios")).is_err());
        assert!(!d.join(m.seña).exists());
        super::sistema_del_zip(&zip(&["PPSSPP/compat.ini", "PPSSPP/a/b.txt"]), m, &d.join("bios")).unwrap();
        assert!(d.join(m.seña).is_file() && d.join("bios/PPSSPP/a/b.txt").is_file());
        let _ = std::fs::remove_dir_all(&d);
        assert!(super::uri_buena("content://x"));
        assert!(super::uri_buena("file:///storage/emulated/0/Android/data/com.cazu.rex.movil/files/juegos/a.iso"));
        assert!(!super::uri_buena("file:///data/data/com.cazu.rex.movil/x"));
        assert!(!super::uri_buena("file:///x/Android/data/com.cazu.rex.movil/files/../../y"));
    }
}
