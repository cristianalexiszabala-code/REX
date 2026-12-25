//! Abrir otra app del teléfono (Moonlight, GameNative) directo, sin pasar por la tienda.
//! El WebView no entiende «intent://» y Moonlight no tiene enlace propio: se pide a Android
//! el «intent de inicio» del paquete. Solo paquetes de la lista (nada que venga de la web).
//! Firmado: CAZU

const PERMITIDOS: [&str; 8] = [
    "com.limelight", "app.gamenative",
    // Emuladores de PlayStation (play.rs).
    "org.ppsspp.ppssppgold", "org.ppsspp.ppsspp", "com.armsx2", "come.nanodata.armsx2", "com.armsx3", "com.armsx3.play",
];

/// true = se abrió; false = no está instalada (la página abre su descarga).
#[tauri::command]
pub fn abrir_app(paquete: String) -> Result<bool, String> {
    if !PERMITIDOS.contains(&paquete.as_str()) {
        return Err("App no permitida".into());
    }
    abrir(&paquete)
}

pub(crate) fn abrir(paquete: &str) -> Result<bool, String> {
    #[cfg(target_os = "android")]
    {
        android::abrir(paquete)
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = paquete;
        Ok(false)
    }
}

/// ¿Está instalada? (para saltarse el paso «instala Moonlight»).
#[tauri::command]
pub fn app_instalada(paquete: String) -> Result<bool, String> {
    if !PERMITIDOS.contains(&paquete.as_str()) {
        return Err("App no permitida".into());
    }
    #[cfg(target_os = "android")]
    {
        android::instalada(&paquete)
    }
    #[cfg(not(target_os = "android"))]
    {
        Ok(false)
    }
}

/// Abre Moonlight ya dentro del PC (`uuid`) y, si se dice, de una de sus apps («Desktop»).
/// Usa la misma puerta que los accesos directos de Moonlight (ShortcutTrampoline).
#[tauri::command]
pub fn moonlight_directo(uuid: String, app: Option<String>) -> Result<bool, String> {
    if uuid.len() != 36 || !uuid.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
        return Err("REX no sabe cuál es tu PC en Moonlight".into());
    }
    #[cfg(target_os = "android")]
    {
        android::moonlight(&uuid, app.as_deref())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        Ok(false)
    }
}

#[cfg(target_os = "android")]
mod android {
    use jni::objects::{JObject, JValue};
    use jni::JavaVM;

    const FLAG_ACTIVITY_NEW_TASK: i32 = 0x1000_0000;

    fn con_env<T>(f: impl FnOnce(&mut jni::JNIEnv, *mut std::ffi::c_void) -> jni::errors::Result<T>) -> Result<T, String> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.map_err(|e| e.to_string())?;
        let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
        let r = f(&mut env, ctx.context());
        // Una excepción de Java sin limpiar cerraría la app.
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        r.map_err(|e| e.to_string())
    }

    pub fn abrir(paquete: &str) -> Result<bool, String> {
        con_env(|env, c| intentar(env, c, paquete))
    }

    pub fn instalada(paquete: &str) -> Result<bool, String> {
        con_env(|env, c| Ok(!intento_inicio(env, c, paquete)?.is_null()))
    }

    fn intento_inicio<'a>(env: &mut jni::JNIEnv<'a>, contexto: *mut std::ffi::c_void, paquete: &str) -> jni::errors::Result<JObject<'a>> {
        let actividad = unsafe { JObject::from_raw(contexto.cast()) };
        let pm = env
            .call_method(&actividad, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?
            .l()?;
        let nombre = env.new_string(paquete)?;
        env.call_method(&pm, "getLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&nombre)])?.l()
    }

    pub fn moonlight(uuid: &str, app: Option<&str>) -> Result<bool, String> {
        const PAQUETE: &str = "com.limelight";
        if !instalada(PAQUETE)? {
            return Ok(false);
        }
        con_env(|env, c| {
            let actividad = unsafe { JObject::from_raw(c.cast()) };
            let accion = env.new_string("android.intent.action.VIEW")?;
            let intent = env.new_object("android/content/Intent", "(Ljava/lang/String;)V", &[JValue::Object(&accion)])?;
            let (paquete, clase) = (env.new_string(PAQUETE)?, env.new_string("com.limelight.ShortcutTrampoline")?);
            env.call_method(
                &intent,
                "setClassName",
                "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
                &[JValue::Object(&paquete), JValue::Object(&clase)],
            )?;
            for (k, v) in [("UUID", Some(uuid)), ("AppName", app)] {
                let Some(v) = v else { continue };
                let (k, v) = (env.new_string(k)?, env.new_string(v)?);
                env.call_method(
                    &intent,
                    "putExtra",
                    "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
                    &[JValue::Object(&k), JValue::Object(&v)],
                )?;
            }
            env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(FLAG_ACTIVITY_NEW_TASK)])?;
            env.call_method(&actividad, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
            Ok(true)
        })
    }

    fn intentar(env: &mut jni::JNIEnv, contexto: *mut std::ffi::c_void, paquete: &str) -> jni::errors::Result<bool> {
        let intent = intento_inicio(env, contexto, paquete)?;
        if intent.is_null() {
            return Ok(false);
        }
        let actividad = unsafe { JObject::from_raw(contexto.cast()) };
        env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(FLAG_ACTIVITY_NEW_TASK)])?;
        env.call_method(&actividad, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
        Ok(true)
    }
}
