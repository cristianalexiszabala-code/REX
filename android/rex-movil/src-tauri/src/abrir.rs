//! Abrir otra app del teléfono (Moonlight, GameNative) directo, sin pasar por la tienda.
//! El WebView no entiende «intent://» y Moonlight no tiene enlace propio: se pide a Android
//! el «intent de inicio» del paquete. Solo paquetes de la lista (nada que venga de la web).
//! Firmado: CAZU

const PERMITIDOS: [&str; 2] = ["com.limelight", "app.gamenative"];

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

#[cfg(target_os = "android")]
mod android {
    use jni::objects::{JObject, JValue};
    use jni::JavaVM;

    const FLAG_ACTIVITY_NEW_TASK: i32 = 0x1000_0000;

    pub fn abrir(paquete: &str) -> Result<bool, String> {
        let ctx = ndk_context::android_context();
        let vm = unsafe { JavaVM::from_raw(ctx.vm().cast()) }.map_err(|e| e.to_string())?;
        let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
        let r = intentar(&mut env, ctx.context(), paquete);
        // Una excepción de Java sin limpiar cerraría la app.
        if env.exception_check().unwrap_or(false) {
            let _ = env.exception_clear();
        }
        r.map_err(|e| e.to_string())
    }

    fn intentar(env: &mut jni::JNIEnv, contexto: *mut std::ffi::c_void, paquete: &str) -> jni::errors::Result<bool> {
        let actividad = unsafe { JObject::from_raw(contexto.cast()) };
        let pm = env
            .call_method(&actividad, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?
            .l()?;
        let nombre = env.new_string(paquete)?;
        let intent = env
            .call_method(&pm, "getLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&nombre)])?
            .l()?;
        if intent.is_null() {
            return Ok(false);
        }
        env.call_method(&intent, "addFlags", "(I)Landroid/content/Intent;", &[JValue::Int(FLAG_ACTIVITY_NEW_TASK)])?;
        env.call_method(&actividad, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
        Ok(true)
    }
}
