//! Jugar CUALQUIER juego del PC en el teléfono o la tele.
//! REX no reinventa la transmisión: usa Sunshine (en el PC, envía imagen y sonido con la GPU)
//! y Moonlight (en el teléfono/tele, gratis). Aquí REX lo deja todo listo:
//! - instala Sunshine con winget (Windows pide permiso: REX avisa, el usuario decide);
//! - guarda el usuario de la web de Sunshine en el Administrador de credenciales de Windows
//!   (nunca en un archivo ni en la pantalla);
//! - el PIN de Moonlight se escribe en la app REX del teléfono y REX se lo pasa a Sunshine;
//! - pone los juegos de la biblioteca de REX en la lista de Moonlight (con portada).
//! Firmado: CAZU

use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::Duration;

const WEB: &str = "https://localhost:47990";
const SERVICIO: &str = "REX-Sunshine";

#[derive(Serialize, Default)]
pub struct Estado {
    pub instalado: bool,
    pub corriendo: bool,
    /// REX ya tiene un usuario de Sunshine guardado y funciona.
    pub cuenta: bool,
    pub telefonos: Vec<String>,
    pub mensaje: String,
}

pub fn exe() -> Option<PathBuf> {
    let base = std::env::var("ProgramFiles").unwrap_or_else(|_| r"C:\Program Files".into());
    [PathBuf::from(&base).join(r"Sunshine\sunshine.exe"), PathBuf::from(r"C:\Program Files (x86)\Sunshine\sunshine.exe")]
        .into_iter()
        .find(|p| p.is_file())
}

fn corriendo() -> bool {
    std::net::TcpStream::connect_timeout(&"127.0.0.1:47990".parse().unwrap(), Duration::from_millis(400)).is_ok()
}

/* ---------- cuenta (Administrador de credenciales de Windows) ---------- */

fn cuenta() -> Option<(String, String)> {
    let e = keyring::Entry::new(SERVICIO, "rex").ok()?;
    let s = e.get_password().ok()?;
    let (u, c) = s.split_once('\n')?;
    Some((u.to_string(), c.to_string()))
}

fn guardar_cuenta(usuario: &str, clave: &str) -> Result<(), String> {
    keyring::Entry::new(SERVICIO, "rex")
        .and_then(|e| e.set_password(&format!("{usuario}\n{clave}")))
        .map_err(|e| format!("No pude guardar la cuenta en Windows: {e}"))
}

/// Cliente solo para la web local de Sunshine (su certificado es propio, por eso se acepta aquí y solo aquí).
/// Uno solo para toda la app (reutiliza conexiones; revisión v6, P9).
fn cliente() -> reqwest::Client {
    static C: std::sync::LazyLock<reqwest::Client> = std::sync::LazyLock::new(|| {
        reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .timeout(Duration::from_secs(10))
            .build()
            .expect("cliente http")
    });
    C.clone()
}

async fn api(metodo: reqwest::Method, ruta: &str, cuerpo: Option<Value>, espera: Duration) -> Result<Value, String> {
    let (u, c) = cuenta().ok_or("Falta la cuenta de Sunshine")?;
    let mut r = cliente().request(metodo, format!("{WEB}{ruta}")).basic_auth(u, Some(c)).timeout(espera);
    if let Some(b) = cuerpo {
        r = r.json(&b);
    }
    let r = r.send().await.map_err(|_| "Sunshine no responde. ¿Está abierto?".to_string())?;
    if r.status() == reqwest::StatusCode::UNAUTHORIZED {
        return Err("La cuenta de Sunshine que tiene REX ya no sirve. Escríbela otra vez.".into());
    }
    r.json().await.map_err(|e| e.to_string())
}

pub async fn estado() -> Estado {
    let mut e = Estado { instalado: exe().is_some(), corriendo: corriendo(), ..Default::default() };
    if !e.instalado {
        e.mensaje = "Falta Sunshine en el PC.".into();
        return e;
    }
    if !e.corriendo {
        e.mensaje = "Sunshine está instalado pero cerrado.".into();
        return e;
    }
    match api(reqwest::Method::GET, "/api/clients/list", None, Duration::from_secs(5)).await {
        Ok(v) => {
            e.cuenta = true;
            e.telefonos = v["named_certs"].as_array().into_iter().flatten().filter_map(|x| x["name"].as_str().map(String::from)).collect();
            e.mensaje = "Listo para jugar desde el teléfono.".into();
        }
        Err(m) => e.mensaje = m,
    }
    e
}

/// Instala Sunshine con winget. Windows muestra su aviso de permisos.
pub async fn instalar() -> Result<String, String> {
    if exe().is_some() {
        return Ok("Sunshine ya está instalado.".into());
    }
    let r = tokio::process::Command::new("winget")
        .args(["install", "--id", "LizardByte.Sunshine", "-e", "--silent", "--accept-source-agreements", "--accept-package-agreements"])
        .status()
        .await
        .map_err(|_| "No encontré winget. Instala Sunshine desde app.lizardbyte.dev".to_string())?;
    if r.success() && exe().is_some() {
        Ok("Sunshine instalado.".into())
    } else {
        Err("No se pudo instalar Sunshine (¿cancelaste el permiso de Windows?).".into())
    }
}

/// ¿La web de Sunshine ya tiene usuario? Sin usuario, Sunshine manda todo a /welcome.
pub async fn tiene_cuenta_web() -> Result<bool, String> {
    let r = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|e| e.to_string())?
        .get(format!("{WEB}/api/apps"))
        .send()
        .await
        .map_err(|_| "Sunshine no responde. ¿Está abierto?".to_string())?;
    Ok(!r.status().is_redirection())
}

/// Crea la cuenta de la web de Sunshine para REX, SOLO si Sunshine todavía no tiene una
/// (revisión v6, P7): nunca reemplaza la cuenta del usuario y la contraseña ya no pasa por
/// la línea de comandos ni pide permisos de administrador. Usa la misma página de
/// bienvenida de Sunshine (POST /api/password), que solo se puede usar desde este PC.
pub async fn crear_cuenta() -> Result<String, String> {
    exe().ok_or("Primero instala Sunshine")?;
    if tiene_cuenta_web().await? {
        return Err("Sunshine ya tiene una cuenta. Escribe tu usuario y contraseña de Sunshine abajo (REX no la cambia).".into());
    }
    let mut b = [0u8; 18];
    getrandom::getrandom(&mut b).map_err(|e| e.to_string())?;
    let clave: String = b.iter().map(|x| format!("{x:02x}")).collect();
    let r = cliente()
        .post(format!("{WEB}/api/password"))
        .json(&json!({ "newUsername": "rex", "newPassword": clave, "confirmNewPassword": clave }))
        .send()
        .await
        .map_err(|_| "Sunshine no responde. ¿Está abierto?".to_string())?;
    let v: Value = r.json().await.unwrap_or(Value::Null);
    if v["status"].as_bool() != Some(true) && v["status"].as_str() != Some("true") {
        return Err(format!("Sunshine no aceptó la cuenta nueva: {}", v["error"].as_str().unwrap_or("sin detalle")));
    }
    guardar_cuenta("rex", &clave)?;
    Ok("Cuenta de Sunshine lista (guardada en el Administrador de credenciales de Windows).".into())
}

/// El usuario ya tenía Sunshine: REX guarda su cuenta tras comprobarla.
pub async fn usar_cuenta(usuario: String, clave: String) -> Result<String, String> {
    let r = cliente()
        .get(format!("{WEB}/api/apps"))
        .basic_auth(&usuario, Some(&clave))
        .send()
        .await
        .map_err(|_| "Sunshine no responde. ¿Está abierto?".to_string())?;
    if !r.status().is_success() {
        return Err("Usuario o contraseña de Sunshine incorrectos.".into());
    }
    guardar_cuenta(&usuario, &clave)?;
    Ok("Cuenta guardada.".into())
}

/// PIN que muestra Moonlight en el teléfono al agregar el PC.
pub async fn pin(pin: String, nombre: String) -> Result<String, String> {
    if pin.len() != 4 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err("El PIN de Moonlight tiene 4 números.".into());
    }
    let nombre: String = nombre.chars().filter(|c| !c.is_control()).take(40).collect();
    let v = api(reqwest::Method::POST, "/api/pin", Some(json!({ "pin": pin, "name": nombre })), Duration::from_secs(40)).await?;
    if v["status"].as_bool() == Some(true) || v["status"].as_str() == Some("true") {
        Ok("¡Emparejado! Ya puedes jugar desde Moonlight.".into())
    } else {
        Err("Sunshine no aceptó el PIN. En Moonlight toca tu PC otra vez y escribe el PIN nuevo.".into())
    }
}

/// Pone en Moonlight los juegos de REX que aún no están (con su portada si es PNG).
/// `juegos`: (nombre, exe, carpeta, portada PNG en disco).
pub async fn sincronizar(juegos: Vec<(String, String, String, Option<PathBuf>)>) -> Result<String, String> {
    let actuales = api(reqwest::Method::GET, "/api/apps", None, Duration::from_secs(10)).await?;
    let ya: std::collections::HashSet<String> =
        actuales["apps"].as_array().into_iter().flatten().filter_map(|a| a["name"].as_str().map(|s| s.to_lowercase())).collect();
    let mut n = 0;
    for (nombre, exe, carpeta, portada) in juegos {
        if ya.contains(&nombre.to_lowercase()) {
            continue;
        }
        let mut app = json!({
            "name": nombre, "output": "", "index": -1,
            "exclude-global-prep-cmd": false, "elevated": false, "auto-detach": true, "wait-all": true,
            "exit-timeout": 5, "prep-cmd": [], "detached": [], "cmd": format!("\"{exe}\""), "working-dir": carpeta,
        });
        if let Some(p) = portada {
            app["image-path"] = json!(p.to_string_lossy());
        }
        api(reqwest::Method::POST, "/api/apps", Some(app), Duration::from_secs(10)).await?;
        n += 1;
    }
    Ok(if n == 0 { "Tus juegos ya estaban en Moonlight.".into() } else { format!("{n} juego(s) agregados a Moonlight.") })
}
