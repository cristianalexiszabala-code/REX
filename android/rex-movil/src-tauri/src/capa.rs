//! Mando de REX encima de Moonlight: abre/cierra el servicio Kotlin RexCapa (kotlin/RexCapa.kt)
//! y el permiso «Mostrar sobre otras apps». El mando habla con el PC por UDP desde Kotlin.
//! Firmado: CAZU

/// ¿Android ya dejó a REX mostrarse encima de otras apps?
#[tauri::command]
pub fn capa_permiso() -> bool {
    #[cfg(target_os = "android")]
    {
        android::con_env(|env, ctx| {
            env.call_static_method(
                "android/provider/Settings",
                "canDrawOverlays",
                "(Landroid/content/Context;)Z",
                &[jni::objects::JValue::Object(ctx)],
            )?
            .z()
        })
        .unwrap_or(false)
    }
    #[cfg(not(target_os = "android"))]
    {
        false
    }
}

/// Abre la pantalla de Android donde se da el permiso (solo para REX).
#[tauri::command]
pub fn capa_pedir_permiso() -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        android::pedir_permiso()
    }
    #[cfg(not(target_os = "android"))]
    {
        Err("Solo en Android".into())
    }
}

/// Pone el mando y la burbuja encima de todo. `puerto`/`clave` vienen de `mando_abrir` del PC.
#[tauri::command]
pub fn capa_abrir(base: String, llave: String, puerto: i32, clave: String, salida: Option<String>) -> Result<(), String> {
    if !(base.starts_with("http://") || base.starts_with("https://")) {
        return Err("Dirección del PC rara".into());
    }
    #[cfg(target_os = "android")]
    {
        android::servicio(
            "com.cazu.rex.CAPA_ABRIR",
            &[("base", &base), ("llave", &llave), ("clave", &clave), ("salida", salida.as_deref().unwrap_or(""))],
            puerto,
        )
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (llave, puerto, clave, salida);
        Err("Solo en Android".into())
    }
}

#[tauri::command]
pub fn capa_cerrar() -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        android::servicio("com.cazu.rex.CAPA_CERRAR", &[], 0)
    }
    #[cfg(not(target_os = "android"))]
    {
        Ok(())
    }
}

/// v0.41 (pedido de Qol): girar la pantalla al jugar sin tocar nada. El WebView no deja usar
/// screen.orientation.lock, así que se le pide a la Activity. modo: horizontal (gira sola entre
/// los dos lados), izquierda, derecha, vertical o auto (como esté el teléfono).
#[tauri::command]
pub fn pantalla_girar(modo: String) -> Result<(), String> {
    // Valores de ActivityInfo.SCREEN_ORIENTATION_*.
    let v = match modo.as_str() {
        "horizontal" => 6, // SENSOR_LANDSCAPE
        "izquierda" => 0,  // LANDSCAPE: el puerto de carga queda a la derecha
        "derecha" => 8,    // REVERSE_LANDSCAPE: el puerto de carga queda a la izquierda
        "vertical" => 7,   // SENSOR_PORTRAIT
        _ => -1,           // UNSPECIFIED
    };
    #[cfg(target_os = "android")]
    {
        android::con_env(|env, act| env.call_method(act, "setRequestedOrientation", "(I)V", &[jni::objects::JValue::Int(v)]).map(|_| ()))
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = v;
        Err("Solo en Android".into())
    }
}

#[cfg(target_os = "android")]
pub(crate) mod android {
    use jni::objects::{JObject, JValue};
    use jni::{JNIEnv, JavaVM};

    const CLASE: &str = "com.cazu.rex.movil.RexCapa";
    const NEW_TASK: i32 = 0x1000_0000;

    pub fn con_env<T>(f: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>) -> Result<T, String> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.map_err(|e| e.to_string())?;
        let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
        let actividad = unsafe { JObject::from_raw(ctx.context().cast()) };
        let r = f(&mut env, &actividad);
        // Una excepción de Java sin limpiar cerraría la app.
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_describe();
            let _ = env.exception_clear();
        }
        r.map_err(|e| e.to_string())
    }

    pub fn pedir_permiso() -> Result<(), String> {
        con_env(|env, act| {
            let pkg = env.call_method(act, "getPackageName", "()Ljava/lang/String;", &[])?.l()?;
            let pkg = jni::objects::JString::from(pkg);
            let pkg = env.get_string(&pkg)?.to_string_lossy().into_owned();
            let uri_s = env.new_string(format!("package:{pkg}"))?;
            let uri = env
                .call_static_method("android/net/Uri", "parse", "(Ljava/lang/String;)Landroid/net/Uri;", &[JValue::Object(&uri_s)])?
                .l()?;
            let accion = env.new_string("android.settings.action.MANAGE_OVERLAY_PERMISSION")?;
            let intent = env.new_object(
                "android/content/Intent",
                "(Ljava/lang/String;Landroid/net/Uri;)V",
                &[JValue::Object(&accion), JValue::Object(&uri)],
            )?;
            env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(NEW_TASK)])?;
            env.call_method(act, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
            Ok(())
        })
    }

    /// Manda un Intent al servicio (por nombre: no hace falta cargar la clase Kotlin desde Rust).
    pub fn servicio(accion: &str, extras: &[(&str, &str)], puerto: i32) -> Result<(), String> { servicio_de(CLASE, accion, extras, puerto) }

    pub fn servicio_de(clase: &str, accion: &str, extras: &[(&str, &str)], puerto: i32) -> Result<(), String> {
        con_env(|env, act| {
            let intent = env.new_object("android/content/Intent", "()V", &[])?;
            let clase = env.new_string(clase)?;
            env.call_method(
                &intent,
                "setClassName",
                "(Landroid/content/Context;Ljava/lang/String;)Landroid/content/Intent;",
                &[JValue::Object(act), JValue::Object(&clase)],
            )?;
            let a = env.new_string(accion)?;
            env.call_method(&intent, "setAction", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&a)])?;
            for (k, v) in extras {
                let (k, v) = (env.new_string(k)?, env.new_string(v)?);
                env.call_method(
                    &intent,
                    "putExtra",
                    "(Ljava/lang/String;Ljava/lang/String;)Landroid/content/Intent;",
                    &[JValue::Object(&k), JValue::Object(&v)],
                )?;
            }
            let k = env.new_string("puerto")?;
            env.call_method(&intent, "putExtra", "(Ljava/lang/String;I)Landroid/content/Intent;", &[JValue::Object(&k), JValue::Int(puerto)])?;
            // Abrir = servicio en primer plano (Android 8+); cerrar = aviso normal al servicio.
            let metodo = if accion.ends_with("ABRIR") { "startForegroundService" } else { "startService" };
            env.call_method(act, metodo, "(Landroid/content/Intent;)Landroid/content/ComponentName;", &[JValue::Object(&intent)])?;
            Ok(())
        })
    }
}
