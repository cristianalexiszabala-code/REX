//! Juegos Android en el teléfono: elegir entre los instalados, abrirlos, instalar un .apk
//! descargado y copiar uno a un solo archivo .apks para mandarlo al PC. La parte de Android
//! está en kotlin/RexApps.kt. REX no quita licencias ni protecciones: copia lo que hay.
//! Firmado: CAZU
use serde_json::Value;
use std::io::Write;
use std::path::Path;

fn paquete_valido(p: &str) -> bool {
    p.contains('.') && p.len() < 256 && p.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

async fn aparte<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

/// Apps instaladas que se pueden abrir: [{paquete, nombre, juego, bytes, icono}].
#[tauri::command]
pub async fn apk_lista() -> Result<Value, String> {
    aparte(|| serde_json::from_str(&puente::texto("lista", None)?).map_err(|e| e.to_string())).await
}

/// Abre un juego instalado; false = ya no está.
#[tauri::command]
pub fn apk_abrir(paquete: String) -> Result<bool, String> {
    if !paquete_valido(&paquete) {
        return Err("App no válida".into());
    }
    crate::abrir::abrir(&paquete)
}

/// Instala un .apk/.apks/.xapk elegido por el jugador (Android pide confirmar).
#[tauri::command]
pub async fn apk_instalar(ruta: String) -> Result<(), String> {
    aparte(move || puente::nada("instalar", &ruta)).await
}

#[tauri::command]
pub fn apk_estado() -> Result<String, String> {
    puente::estado()
}

/// Junta el juego instalado en un solo archivo y lo manda al PC (allí se pregunta antes).
#[tauri::command]
pub async fn apk_enviar(app: tauri::AppHandle, pc: crate::enlace::Pc, paquete: String) -> Result<Value, String> {
    use tauri::Manager;
    if !paquete_valido(&paquete) {
        return Err("App no válida".into());
    }
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?.join("rex_envio");
    let raiz = dir.clone();
    let (nombre, archivo) = aparte(move || {
        let v: Value = serde_json::from_str(&puente::texto("archivos", Some(&paquete))?).map_err(|e| e.to_string())?;
        let rutas: Vec<String> = v["rutas"].as_array().into_iter().flatten().filter_map(|r| r.as_str().map(String::from)).collect();
        // Solo queda la última copia: los juegos pesan mucho.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let r = format!("{paquete}.apks");
        let nombre = v["nombre"].as_str().unwrap_or(&paquete).to_string();
        empacar(&rutas, &paquete, &nombre, &dir.join(&r))?;
        let b = std::fs::metadata(dir.join(&r)).map_err(|e| e.to_string())?.len();
        let m = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
        Ok((nombre, crate::intercambio::Archivo { r, b, m }))
    })
    .await?;
    let r = crate::enlace::llevar_carpeta(&app, &pc, &raiz, &nombre, "apk", vec![archivo]).await;
    let _ = std::fs::remove_dir_all(&raiz);
    r
}

/// .apks = zip sin comprimir con cada .apk y un rex.json con el nombre.
fn empacar(rutas: &[String], paquete: &str, nombre: &str, destino: &Path) -> Result<(), String> {
    let fallo = |e: std::io::Error| format!("No pude copiar el juego: {e}");
    let mut z = zip::ZipWriter::new(std::fs::File::create(destino).map_err(fallo)?);
    let op = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored).large_file(true);
    z.start_file("rex.json", op).map_err(|e| e.to_string())?;
    z.write_all(serde_json::json!({ "paquete": paquete, "nombre": nombre }).to_string().as_bytes()).map_err(fallo)?;
    for (i, r) in rutas.iter().enumerate() {
        let n = if i == 0 { "base.apk".into() } else { Path::new(r).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or(format!("parte{i}.apk")) };
        z.start_file(n, op).map_err(|e| e.to_string())?;
        std::io::copy(&mut std::fs::File::open(r).map_err(fallo)?, &mut z).map_err(fallo)?;
    }
    z.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(not(target_os = "android"))]
pub(crate) mod puente {
    const NO: &str = "Solo en Android";
    pub fn texto(_: &str, _: Option<&str>) -> Result<String, String> { Err(NO.into()) }
    pub fn nada(_: &str, _: &str) -> Result<(), String> { Err(NO.into()) }
    pub fn estado() -> Result<String, String> { Err(NO.into()) }
}

#[cfg(target_os = "android")]
pub(crate) mod puente {
    use jni::objects::{JClass, JObject, JString, JValue};
    use jni::JNIEnv;

    /// Desde un hilo de Rust, Java solo ve las clases del sistema: la nuestra se pide al
    /// cargador de la app.
    fn clase<'a>(env: &mut JNIEnv<'a>, ctx: &JObject) -> jni::errors::Result<JClass<'a>> {
        let cl = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
        let n = env.new_string("com.cazu.rex.movil.RexApps")?;
        Ok(env.call_method(&cl, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&n)])?.l()?.into())
    }

    fn leer(env: &mut JNIEnv, o: JObject) -> jni::errors::Result<String> {
        let s = JString::from(o);
        let t = env.get_string(&s)?;
        Ok(t.into())
    }

    pub fn texto(metodo: &str, arg: Option<&str>) -> Result<String, String> {
        crate::capa::android::con_env(|env, ctx| {
            let c = clase(env, ctx)?;
            let o = match arg {
                Some(a) => {
                    let a = env.new_string(a)?;
                    env.call_static_method(&c, metodo, "(Landroid/content/Context;Ljava/lang/String;)Ljava/lang/String;", &[JValue::Object(ctx), JValue::Object(&a)])?
                }
                None => env.call_static_method(&c, metodo, "(Landroid/content/Context;)Ljava/lang/String;", &[JValue::Object(ctx)])?,
            };
            leer(env, o.l()?)
        })
    }

    pub fn nada(metodo: &str, arg: &str) -> Result<(), String> {
        crate::capa::android::con_env(|env, ctx| {
            let c = clase(env, ctx)?;
            let a = env.new_string(arg)?;
            env.call_static_method(&c, metodo, "(Landroid/content/Context;Ljava/lang/String;)V", &[JValue::Object(ctx), JValue::Object(&a)])?;
            Ok(())
        })
    }

    pub fn estado() -> Result<String, String> {
        crate::capa::android::con_env(|env, ctx| {
            let c = clase(env, ctx)?;
            let o = env.call_static_method(&c, "estado", "()Ljava/lang/String;", &[])?.l()?;
            leer(env, o)
        })
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn paquetes() {
        assert!(paquete_valido("com.a.b_c"));
        assert!(!paquete_valido("../x") && !paquete_valido("a/b.c") && !paquete_valido("hola"));
    }

    #[test]
    fn empaca_partes() {
        let d = std::env::temp_dir().join(format!("rex_apk_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        for n in ["base.apk", "split_config.arm64_v8a.apk"] { std::fs::write(d.join(n), n).unwrap(); }
        let r = |n: &str| d.join(n).to_string_lossy().into_owned();
        let z = d.join("a.b.apks");
        empacar(&[r("base.apk"), r("split_config.arm64_v8a.apk")], "a.b", "Juego", &z).unwrap();
        let mut a = zip::ZipArchive::new(std::fs::File::open(&z).unwrap()).unwrap();
        assert_eq!(a.len(), 3);
        assert!(a.by_name("split_config.arm64_v8a.apk").is_ok() && a.by_name("rex.json").is_ok());
        let _ = std::fs::remove_dir_all(&d);
    }
}
