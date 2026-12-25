//! PlayStation 1 dentro de REX: baja el núcleo libre, y abre la pantalla del juego (kotlin/RexPs1.kt), que
//! corre en un proceso aparte: si un juego falla, REX no se cierra. El motor está en el crate rex-ps1.
//! Firmado: CAZU
use serde_json::{json, Value};
use std::io::Read;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const ARCHIVO: &str = "pcsx_rearmed_libretro_android.so";

fn carpeta(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("ps1"))
}
fn abi() -> Option<&'static str> {
    match std::env::consts::ARCH { "aarch64" => Some("arm64-v8a"), "arm" => Some("armeabi-v7a"), "x86_64" => Some("x86_64"), _ => None }
}

#[tauri::command]
pub fn ps1_estado(app: AppHandle) -> Result<Value, String> {
    Ok(json!({ "listo": carpeta(&app)?.join(ARCHIVO).is_file(), "sirve": cfg!(target_os = "android") && abi().is_some() }))
}

/// Todos los ajustes con su explicación, para que el jugador los vea y los mueva.
#[tauri::command]
pub fn ps1_opciones() -> Value { json!(rex_ps1::opciones::OPCIONES) }

/// Baja PCSX-ReARMed (GPL-2.0 o posterior) de libretro, un poco más de 1 MB comprimido.
#[tauri::command]
pub async fn ps1_bajar(app: AppHandle) -> Result<(), String> {
    let abi = abi().ok_or("Este teléfono no puede con el emulador de PS1")?;
    let url = format!("https://buildbot.libretro.com/nightly/android/latest/{abi}/{ARCHIVO}.zip");
    let mal = |_| "No pude bajar el emulador de PS1 (¿hay internet?)".to_string();
    let r = reqwest::Client::new().get(url).send().await.and_then(|r| r.error_for_status()).map_err(mal)?;
    let zip = r.bytes().await.map_err(mal)?;
    let dir = carpeta(&app)?;
    tauri::async_runtime::spawn_blocking(move || rex_ps1::partidas::escribir(&dir.join(ARCHIVO), &nucleo_del_zip(&zip)?)).await.map_err(|e| e.to_string())?
}

/// libretro no publica huellas: al menos el zip debe traer solo el núcleo, de tamaño razonable y ser un programa.
fn nucleo_del_zip(zip: &[u8]) -> Result<Vec<u8>, String> {
    const TOPE: u64 = 32 << 20;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(zip)).map_err(|_| "El emulador se bajó dañado. Prueba otra vez.")?;
    if z.len() != 1 { return Err("La descarga trae archivos de más; no la uso".into()) }
    let f = z.by_index(0).map_err(|e| e.to_string())?;
    if f.name() != ARCHIVO || f.size() > TOPE { return Err("La descarga no es el emulador de PS1; no la uso".into()) }
    let mut b = Vec::new();
    f.take(TOPE).read_to_end(&mut b).map_err(|e| e.to_string())?;
    if !b.starts_with(b"\x7fELF") { return Err("La descarga no es el emulador de PS1; no la uso".into()) }
    Ok(b)
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct Archivo { nombre: String, uri: String }

/// Abre un juego. `archivos` son el principal y sus vecinos (.cue + .bin).
#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub fn ps1_jugar(app: AppHandle, archivos: Vec<Archivo>, principal: String, titulo: String, id: String, calidad: String,
    ajustes: Option<std::collections::HashMap<String, String>>) -> Result<(), String> {
    let dir = carpeta(&app)?;
    let nucleo = dir.join(ARCHIVO);
    if !nucleo.is_file() { return Err("Falta bajar el emulador de PS1".into()) }
    if !archivos.iter().any(|a| a.nombre == principal) { return Err("No encuentro el archivo del juego".into()) }
    if archivos.iter().any(|a| !a.uri.starts_with("content://")) { return Err("REX no puede abrir ese archivo".into()) }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    abrir_pantalla(&pedido(&nucleo, &dir, archivos, principal, titulo, id, calidad, ajustes.unwrap_or_default()).to_string())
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
    use rex_ps1::memoria::{self, Pide};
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
        let f = if c.formato == 1 { 2 } else { 4 }; // RGBX_8888 o RGB_565
        unsafe {
            if w.geo != (c.ancho, c.alto, f) {
                if ANativeWindow_setBuffersGeometry(w.v, c.ancho as i32, c.alto as i32, f) != 0 { return }
                w.geo = (c.ancho, c.alto, f);
            }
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
            let p: Pedido = serde_json::from_str(&texto(&mut env, &pedido)).map_err(|e| e.to_string())?;
            let mut g = PARTIDA.lock().unwrap_or_else(|e| e.into_inner());
            g.0 = None;
            poner_pintor(Some(Box::new(pintar)));
            g.0 = Some(Partida::abrir(p, lista)?);
            Ok(())
        })();
        sale(&env, &r.err().unwrap_or_default())
    }

    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_superficie(env: JNIEnv, _: JClass, s: JObject) {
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
    pub extern "system" fn Java_com_cazu_rex_movil_Ps1Nativo_cuadro(env: JNIEnv, _: JClass, botones: jint, lx: jint, ly: jint, rx: jint, ry: jint, lleno: jint) -> jshortArray {
        let g = PARTIDA.lock().unwrap_or_else(|e| e.into_inner());
        let s = g.0.as_ref().map(|p| p.cuadro(botones as u16, [lx as i16, ly as i16, rx as i16, ry as i16], lleno.max(0) as u32)).unwrap_or_default();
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
        let r = match g.0.as_mut() { Some(p) => orden(p, &que, &v), None => Err("El juego no está abierto".into()) };
        sale(&env, &r.unwrap_or_else(|e| json!({ "error": e })).to_string())
    }

    fn orden(p: &mut Partida, que: &str, v: &Value) -> Result<Value, String> {
        let n = |k: &str| v[k].as_u64().unwrap_or(0) as u32;
        let bien = Ok(json!({}));
        match que {
            "tarjeta" => p.guardar_tarjeta().map(|g| json!({ "guardo": g })),
            "tarjeta_sacar" => { p.guardar_tarjeta()?; std::fs::write(v["ruta"].as_str().unwrap_or(""), p.tarjeta().unwrap_or_default()).map_err(|e| e.to_string())?; bien }
            "tarjeta_meter" => { let d = std::fs::read(v["ruta"].as_str().unwrap_or("")).map_err(|e| e.to_string())?; p.meter_tarjeta(&d)?; bien }
            "rapidas" => Ok(json!((0..5).map(|i| p.hay_rapida(i)).collect::<Vec<_>>())),
            "guardar" => { p.guardar_rapida(n("n"))?; bien }
            "cargar" => { p.cargar_rapida(n("n"))?; bien }
            "reiniciar" => { p.reiniciar(); bien }
            "discos" => { let (a, b) = p.discos(); Ok(json!({ "puesto": a, "cuantos": b })) }
            "disco" => if p.cambiar_disco(n("n")) { bien } else { Err("No pude cambiar el disco".into()) },
            "palancas" => { p.palancas(v["si"].as_bool().unwrap_or(false)); bien }
            "aviso" => Ok(json!({ "aviso": p.aviso() })),
            "opciones" => Ok(json!(rex_ps1::opciones::OPCIONES)),
            "ajustes" => { p.cambiar_ajustes(v["calidad"].as_str().unwrap_or("").into(), serde_json::from_value(v["ajustes"].clone()).unwrap_or_default()); bien }
            "buscar" => {
                let pide = match v["pide"].as_str() { Some("subio") => Pide::Subio, Some("bajo") => Pide::Bajo, Some("cambio") => Pide::Cambio, Some("igualito") => Pide::Igualito, _ => Pide::Igual(n("valor")) };
                let ram = p.ram()?;
                let c = p.buscador.buscar(ram, n("ancho") as usize, pide);
                Ok(json!({ "cuantos": c }))
            }
            "buscar_nuevo" => { p.buscador.reiniciar(); bien }
            "resultados" => { let ram = p.ram()?; Ok(json!({ "empezada": p.buscador.empezada(), "ancho": p.buscador.ancho(), "cuantos": p.buscador.cuantos(), "lista": p.buscador.ver(ram, 30) })) }
            "ficha" => {
                let vs: Vec<u32> = v["valores"].as_array().into_iter().flatten().filter_map(|x| x.as_u64().map(|x| x as u32)).collect();
                if vs.len() < 3 { return Err("Escribe al menos 3 números seguidos de la ficha".into()) }
                Ok(json!(memoria::buscar_ficha(p.ram()?, &vs, 12)))
            }
            "poner" => { memoria::poner(p.ram()?, n("d"), n("ancho") as usize, n("valor"))?; bien }
            "codigo" => Ok(json!({ "codigo": memoria::hacer_codigo(n("d"), n("ancho") as usize, n("valor")) })),
            "trucos" => Ok(json!(p.trucos())),
            "trucos_poner" => { p.poner_trucos(serde_json::from_value(v.clone()).map_err(|e| e.to_string())?)?; bien }
            _ => Err("Orden desconocida".into()),
        }
    }
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn solo_el_nucleo() {
        let zip = |n: &[(&str, &[u8])]| {
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
            for (n, d) in n { w.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap(); std::io::Write::write_all(&mut w, d).unwrap(); }
            w.finish().unwrap().into_inner()
        };
        assert!(super::nucleo_del_zip(&zip(&[(super::ARCHIVO, b"\x7fELFx")])).is_ok());
        assert!(super::nucleo_del_zip(&zip(&[(super::ARCHIVO, b"MZ")])).is_err());
        assert!(super::nucleo_del_zip(&zip(&[(super::ARCHIVO, b"\x7fELF"), ("x", b"")])).is_err());
        assert!(super::nucleo_del_zip(b"nada").is_err());
    }
}
