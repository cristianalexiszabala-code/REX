//! Partidas al día con REX cerrado: lo que hace falta para que la vuelta (al_dia.rs) corra sola al llegar
//! al wifi de la casa. La llama RexAlDia.kt desde su propio proceso, sin página ni Tauri: aquí nada puede
//! pedir la pantalla. También: un solo proceso a la vez, saber si hay un juego abierto y comprobar que el
//! equipo que contesta es de verdad el PC de la persona antes de darle la llave. Firmado: CAZU
use crate::enlace::Pc;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::Path;
use std::time::Duration;

/// Mientras viva, ningún otro proceso de REX pone partidas al día (Android lo suelta si el proceso muere).
pub struct Cerrojo(#[allow(dead_code)] std::fs::File);
pub fn cerrojo(datos: &Path) -> Option<Cerrojo> {
    let f = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(datos.join("al_dia.turno")).ok()?;
    f.try_lock().ok()?;
    Some(Cerrojo(f))
}

/// Lo llama el visor al abrir (true) y al cerrar un juego: queda anotado qué proceso lo tiene abierto.
pub fn juego(datos: &Path, abierto: bool) {
    let f = datos.join("juego_abierto");
    let _ = if abierto { std::fs::write(f, std::process::id().to_string()) } else { std::fs::remove_file(f) };
}
/// ¿Hay un juego del visor abierto? Si REX se cerró a la fuerza, la nota vieja no cuenta.
pub fn hay_juego(datos: &Path) -> bool {
    std::fs::read_to_string(datos.join("juego_abierto")).ok().and_then(|p| p.trim().parse::<u32>().ok()).is_some_and(vivo)
}
fn vivo(pid: u32) -> bool {
    pid == std::process::id() || std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|b| !cfg!(target_os = "android") || b.starts_with(b"com.cazu.rex"))
}

fn sha(b: &str) -> String { Sha256::digest(b.as_bytes()).iter().map(|x| format!("{x:02x}")).collect() }

/// ¿Contesta el PC emparejado? Se le pone un reto que solo sabe responder quien ya conoce este teléfono: en
/// otro wifi, un equipo ajeno con la misma dirección nunca llega a ver la llave.
pub async fn es_mi_pc(pc: &Pc) -> bool {
    let mut azar = [0u8; 16];
    if getrandom::getrandom(&mut azar).is_err() { return false }
    let reto: String = azar.iter().map(|x| format!("{x:02x}")).collect();
    let huella = sha(&pc.llave);
    let Ok(c) = reqwest::Client::builder().no_proxy().connect_timeout(Duration::from_secs(3)).timeout(Duration::from_secs(6)).build() else { return false };
    let Ok(r) = c.post(format!("{}/api/soy", pc.base)).json(&json!({ "quien": &sha(&huella)[..16], "reto": reto })).send().await else { return false };
    r.json::<serde_json::Value>().await.is_ok_and(|v| v["prueba"] == json!(sha(&format!("REX|{huella}|{reto}"))))
}

/// El PC emparejado, aunque el router le haya dado otra dirección. Solo lo busca si el teléfono está en la
/// misma red de siempre: con REX cerrado no se recorren redes ajenas.
pub async fn encontrar_pc(pc: &Pc) -> Option<Pc> {
    if es_mi_pc(pc).await { return Some(pc.clone()) }
    let red = |b: &str| b.trim_start_matches("http://").rsplit_once('.').map(|x| x.0.to_string());
    let b = crate::red::buscar_pc().await.ok()?;
    if b.mi_ip.as_deref().and_then(red) != red(&pc.base) { return None }
    for e in b.encontrados.into_iter().filter(|e| e.base != pc.base) {
        let otro = Pc { base: e.base, llave: pc.llave.clone() };
        if es_mi_pc(&otro).await { return Some(otro) }
    }
    None
}

/// Enciende o apaga la tarea de Android (cada 15 min con wifi, y al llegar a uno). Se puede llamar siempre.
#[cfg(target_os = "android")]
pub fn programar(si: bool) -> Result<(), String> {
    use jni::objects::{JClass, JValue};
    crate::capa::android::con_env(|env, ctx| {
        let cl = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?.l()?;
        let n = env.new_string("com.cazu.rex.movil.RexAlDia")?;
        let c: JClass = env.call_method(&cl, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&n)])?.l()?.into();
        env.call_static_method(&c, "programar", "(Landroid/content/Context;Z)V", &[JValue::Object(ctx), JValue::Bool(si.into())])?;
        Ok(())
    })
}
#[cfg(not(target_os = "android"))]
pub fn programar(_: bool) -> Result<(), String> { Ok(()) }

#[cfg(target_os = "android")]
mod android {
    use jni::objects::{JClass, JString};
    use jni::sys::jboolean;
    use jni::JNIEnv;
    use std::sync::atomic::{AtomicBool, Ordering};

    static PARAR: AtomicBool = AtomicBool::new(false);

    /// Una vuelta. true = terminó (con o sin cambios); false = no se pudo y vale la pena repetir luego.
    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_AlDiaNativo_ronda(mut env: JNIEnv, _: JClass, datos: JString) -> jboolean {
        let Ok(datos) = env.get_string(&datos).map(String::from) else { return 1 };
        PARAR.store(false, Ordering::SeqCst);
        // Un fallo aquí no puede cruzar a Java.
        std::panic::catch_unwind(|| {
            let datos = std::path::PathBuf::from(datos);
            let ocupado = || PARAR.load(Ordering::SeqCst) || super::hay_juego(&datos);
            let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return false };
            rt.block_on(crate::al_dia::ronda(&datos, None, &ocupado)).is_ok()
        }).unwrap_or(true).into()
    }
    /// Android pide parar (se fue el wifi): se termina lo que esté a medias y no se empieza otra partida.
    #[no_mangle]
    pub extern "system" fn Java_com_cazu_rex_movil_AlDiaNativo_parar(_: JNIEnv, _: JClass) { PARAR.store(true, Ordering::SeqCst) }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn un_turno_y_un_juego() {
        let d = std::env::temp_dir().join(format!("rex_fondo_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let a = cerrojo(&d);
        assert!(a.is_some() && cerrojo(&d).is_none());
        drop(a);
        assert!(cerrojo(&d).is_some());
        assert!(!hay_juego(&d));
        juego(&d, true);
        assert!(hay_juego(&d));
        juego(&d, false);
        assert!(!hay_juego(&d));
        std::fs::write(d.join("juego_abierto"), "4294967290").unwrap();
        assert!(!hay_juego(&d), "de un proceso que ya no existe");
        let _ = std::fs::remove_dir_all(&d);
    }
}
