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
pub fn pantalla_girar(ventana: tauri::WebviewWindow, modo: String) -> Result<(), String> {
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
        // Solo la Activity gira; `con_env` da la aplicación.
        ventana.with_webview(move |w| w.jni_handle().exec(move |env, act, _| {
            if env.call_method(act, "setRequestedOrientation", "(I)V", &[jni::objects::JValue::Int(v)]).is_err() { let _ = env.exception_clear(); }
        })).map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (v, ventana);
        Err("Solo en Android".into())
    }
}

/// Esconder las barras de Android al jugar. requestFullscreen no lo logra: wry no pone la vista completa.
#[tauri::command]
pub fn pantalla_completa(ventana: tauri::WebviewWindow, si: bool) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        ventana.with_webview(move |w| w.jni_handle().exec(move |env, act, _| {
            if esconder_barras(env, act, si).is_err() { let _ = env.exception_clear(); }
        })).map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = (ventana, si);
        Ok(())
    }
}

#[cfg(target_os = "android")]
fn esconder_barras(env: &mut jni::JNIEnv, act: &jni::objects::JObject, si: bool) -> jni::errors::Result<()> {
    // La función está en kotlin/completa.txt (preparar_android.ps1 la mete en MainActivity).
    env.call_method(act, "rexCompleta", "(Z)V", &[jni::objects::JValue::Bool(si.into())])?;
    Ok(())
}

/// Los WebView viejos dicen 0 en env(safe-area-inset-*) y las barras de Android tapaban la cabecera y las
/// pestañas. Se mide cuánto tapan de verdad y se deja en --sis-arriba y --sis-abajo (app.css usa el mayor).
#[tauri::command]
pub fn barras_medir(ventana: tauri::WebviewWindow) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        ventana.with_webview(|w| w.jni_handle().exec(|env, act, web| {
            if medir_barras(env, act, web).is_err() { let _ = env.exception_clear(); }
        })).map_err(|e| e.to_string())
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = ventana;
        Ok(())
    }
}

#[cfg(target_os = "android")]
fn medir_barras(env: &mut jni::JNIEnv, act: &jni::objects::JObject, web: &jni::objects::JObject) -> jni::errors::Result<()> {
    use jni::objects::{JObject, JValue};
    let v = env.call_method(act, "getWindow", "()Landroid/view/Window;", &[])?.l()?;
    let raiz = env.call_method(&v, "getDecorView", "()Landroid/view/View;", &[])?.l()?;
    let m = env.call_method(&raiz, "getRootWindowInsets", "()Landroid/view/WindowInsets;", &[])?.l()?;
    if m.is_null() { return Ok(()) }
    // «Stable»: las barras, sin contar el teclado.
    let arriba = env.call_method(&m, "getStableInsetTop", "()I", &[])?.i()?;
    let abajo = env.call_method(&m, "getStableInsetBottom", "()I", &[])?.i()?;
    let alto = env.call_method(&raiz, "getHeight", "()I", &[])?.i()?;
    let mio = env.call_method(web, "getHeight", "()I", &[])?.i()?;
    let sitio = env.new_int_array(2)?;
    env.call_method(web, "getLocationInWindow", "([I)V", &[JValue::Object(&sitio)])?;
    let mut xy = [0i32; 2];
    env.get_int_array_region(&sitio, 0, &mut xy)?;
    let (t, b) = tapado(arriba, abajo, alto, xy[1], mio);
    let js = env.new_string(format!("(e=>{{e.setProperty('--sis-arriba',{t}/devicePixelRatio+'px');e.setProperty('--sis-abajo',{b}/devicePixelRatio+'px')}})(document.documentElement.style)"))?;
    env.call_method(web, "evaluateJavascript", "(Ljava/lang/String;Landroid/webkit/ValueCallback;)V", &[JValue::Object(&js), JValue::Object(&JObject::null())])?;
    Ok(())
}

/// Lo que cada barra tapa de la página: nada si Android ya la dejó entre las barras o si el teclado la encogió.
#[cfg(any(target_os = "android", test))]
fn tapado(arriba: i32, abajo: i32, alto: i32, y: i32, mio: i32) -> (i32, i32) {
    ((arriba - y).max(0), (y + mio - (alto - abajo)).clamp(0, abajo.max(0)))
}

#[cfg(test)]
mod pruebas_barras {
    #[test]
    fn solo_cuenta_lo_que_tapa() {
        assert_eq!(super::tapado(60, 126, 2160, 0, 2160), (60, 126)); // la página ocupa todo
        assert_eq!(super::tapado(60, 126, 2160, 60, 1974), (0, 0)); // Android ya la puso entre las barras
        assert_eq!(super::tapado(60, 126, 2160, 0, 1300), (60, 0)); // teclado abierto
        assert_eq!(super::tapado(0, 0, 1080, 0, 1080), (0, 0)); // sin barras
    }
}

/// Un error de Android, con su causa en palabras y el texto real al final (para que baste una captura).
pub(crate) fn en_claro(que: &str) -> String {
    let hay = |l: &[&str]| l.iter().any(|x| que.contains(x));
    let dice = if hay(&["SecurityException", "Permission Denial"]) { "Android ya no le da permiso a REX para esto. Si es un juego, ábrelo otra vez con «Abrir un juego»." }
        else if hay(&["FileNotFound", "ENOENT"]) { "REX ya no encuentra ese archivo. ¿Lo moviste o lo borraste?" }
        else if hay(&["ActivityNotFound"]) { "Tu celular no tiene una app para abrir esto." }
        else { "Android no dejó hacerlo. Prueba otra vez; si sigue, manda una captura de este mensaje." };
    format!("{dice} ({})", que.chars().take(220).collect::<String>())
}

/// Grados de la batería, como en el contador de las consolas. None = este aparato no lo dice.
pub(crate) fn temperatura() -> Option<f64> {
    #[cfg(target_os = "android")]
    return android::temperatura().ok().filter(|t| *t > 0).map(|t| f64::from(t) / 10.0);
    #[cfg(not(target_os = "android"))]
    None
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
        // Una excepción de Java sin limpiar cerraría la app. Se dice cuál fue: «Java exception was thrown» no ayuda a nadie.
        let que = env.exception_occurred().ok().filter(|x| !x.is_null());
        let _ = env.exception_clear();
        let que = que.and_then(|x| {
            let t = env.call_method(&x, "toString", "()Ljava/lang/String;", &[]).and_then(|t| t.l()).ok()?;
            env.get_string(&t.into()).ok().map(String::from)
        });
        let _ = env.exception_clear();
        r.map_err(|e| super::en_claro(&que.unwrap_or_else(|| e.to_string())))
    }

    /// Décimas de grado de la batería (aviso fijo ACTION_BATTERY_CHANGED: no pide permisos ni deja nada escuchando).
    pub fn temperatura() -> Result<i32, String> {
        con_env(|env, act| {
            let accion = env.new_string("android.intent.action.BATTERY_CHANGED")?;
            let filtro = env.new_object("android/content/IntentFilter", "(Ljava/lang/String;)V", &[JValue::Object(&accion)])?;
            let i = env
                .call_method(
                    act,
                    "registerReceiver",
                    "(Landroid/content/BroadcastReceiver;Landroid/content/IntentFilter;)Landroid/content/Intent;",
                    &[JValue::Object(&JObject::null()), JValue::Object(&filtro)],
                )?
                .l()?;
            if i.is_null() {
                return Ok(0);
            }
            let clave = env.new_string("temperature")?;
            env.call_method(&i, "getIntExtra", "(Ljava/lang/String;I)I", &[JValue::Object(&clave), JValue::Int(0)])?.i()
        })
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
