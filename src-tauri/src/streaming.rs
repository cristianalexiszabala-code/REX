//! Jugar CUALQUIER juego del PC en el teléfono o la tele.
//! REX no reinventa la transmisión: usa Sunshine (en el PC, envía imagen y sonido con la GPU)
//! y Moonlight (en el teléfono/tele, gratis). Aquí REX lo deja todo listo:
//! - instala Sunshine con winget (Windows pide permiso: REX avisa, el usuario decide);
//! - guarda el usuario de la web de Sunshine en el Administrador de credenciales de Windows
//!   (nunca en un archivo ni en la pantalla);
//! - el PIN de Moonlight se escribe en la pantalla Conectar del PC (o, como antes, en la app
//!   REX del teléfono) y REX se lo pasa a Sunshine;
//! - Sunshine nuevo (>= v2026.516) exige la cabecera Origin (CSRF) y (>= v2026.906) el
//!   pairing_id del pedido de Moonlight (GET /api/pin): REX manda ambos y sigue sirviendo
//!   con Sunshine viejo.
//! - pone los juegos de la biblioteca de REX en la lista de Moonlight (con portada).
//! Firmado: CAZU

use serde::Serialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::time::Duration;

const WEB: &str = "https://localhost:47990";
/// Sunshine >= v2026.516 rechaza los POST sin CSRF salvo que el Origin sea localhost.
const ORIGEN: &str = "https://localhost:47990";
const SERVICIO: &str = "REX-Sunshine";

#[derive(Serialize, Default)]
pub struct Estado {
    pub instalado: bool,
    pub corriendo: bool,
    /// REX ya tiene un usuario de Sunshine guardado y funciona.
    pub cuenta: bool,
    pub telefonos: Vec<String>,
    pub mensaje: String,
    /// Windows: ViGEmBus instalado. Sin él, Sunshine no puede crear el mando virtual y el
    /// control conectado al celular no llega al juego del PC (solo la pantalla táctil).
    pub mandos: bool,
}

/// ¿Está el controlador ViGEmBus? Sunshine lo usa en Windows para los mandos de Moonlight.
pub fn hay_vigem() -> bool {
    if !cfg!(windows) {
        return true; // en Linux Sunshine usa uinput, no hace falta nada.
    }
    let win = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    PathBuf::from(win).join(r"System32\drivers\ViGEmBus.sys").is_file()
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
fn cabeceras() -> reqwest::header::HeaderMap {
    let mut h = reqwest::header::HeaderMap::new();
    h.insert(reqwest::header::ORIGIN, reqwest::header::HeaderValue::from_static(ORIGEN));
    h.insert(reqwest::header::REFERER, reqwest::header::HeaderValue::from_static("https://localhost:47990/"));
    h
}

fn cliente() -> reqwest::Client {
    static C: std::sync::LazyLock<reqwest::Client> = std::sync::LazyLock::new(|| {
        reqwest::Client::builder()
            .danger_accept_invalid_certs(true)
            .default_headers(cabeceras())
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
    let st = r.status();
    if st == reqwest::StatusCode::UNAUTHORIZED {
        return Err("La cuenta de Sunshine que tiene REX ya no sirve. Escríbela otra vez.".into());
    }
    if st == reqwest::StatusCode::NOT_FOUND {
        return Err(NO_EXISTE.into());
    }
    let v: Value = r.json().await.unwrap_or(Value::Null);
    if !st.is_success() {
        // Mostrar lo que dijo Sunshine (antes se perdía y solo salía "no aceptó").
        let d = v["error"].as_str().or(v["message"].as_str()).unwrap_or("sin detalle");
        return Err(format!("Sunshine respondió {}: {d}", st.as_u16()));
    }
    Ok(v)
}

/// Marca interna: la ruta no existe en este Sunshine (versión vieja).
const NO_EXISTE: &str = "Esta versión de Sunshine no tiene esa opción (actualiza Sunshine).";

pub async fn estado() -> Estado {
    let mut e = Estado { instalado: exe().is_some(), corriendo: corriendo(), mandos: hay_vigem(), ..Default::default() };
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

/// Enciende Sunshine y espera a que conteste (Windows pide permiso solo si estaba apagado).
pub async fn arrancar() -> Result<String, String> {
    exe().ok_or("Falta Sunshine en el PC.")?;
    // Recién instalado tarda unos segundos en abrir: primero se le da tiempo.
    for _ in 0..8 {
        if corriendo() {
            return Ok("Sunshine está encendido.".into());
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    tokio::task::spawn_blocking(crate::red_pc::arrancar_sunshine).await.map_err(|e| e.to_string())??;
    for _ in 0..20 {
        if corriendo() {
            return Ok("Sunshine está encendido.".into());
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    Err("Sunshine no terminó de abrir. Reinicia el PC y prueba otra vez.".into())
}

fn etiqueta(xml: &str, n: &str) -> Option<String> {
    let v = xml.split_once(&format!("<{n}>"))?.1.split_once(&format!("</{n}>"))?.0.trim();
    (!v.is_empty()).then(|| v.to_string())
}

/// Identidad de este PC para Moonlight: con ella el teléfono abre el juego directo, sin buscar el PC.
pub async fn identidad() -> Option<String> {
    let t = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(3))
        .build()
        .ok()?
        .get("http://127.0.0.1:47989/serverinfo?uniqueid=0123456789ABCDEF")
        .send()
        .await
        .ok()?
        .text()
        .await
        .ok()?;
    etiqueta(&t, "uniqueid").filter(|u| u.len() == 36 && uuid_valido(u))
}

/// Nombre de la entrada «escritorio» en Moonlight (la que no abre ningún programa).
pub async fn escritorio() -> Option<String> {
    let v = api(reqwest::Method::GET, "/api/apps", None, Duration::from_secs(5)).await.ok()?;
    nombre_escritorio(&v)
}

fn nombre_escritorio(v: &Value) -> Option<String> {
    let vacia = |a: &Value| a["cmd"].as_str().unwrap_or("").is_empty() && a["detached"].as_array().is_none_or(|d| d.is_empty());
    let l: Vec<&Value> = v["apps"].as_array()?.iter().filter(|a| vacia(a)).collect();
    l.iter().find(|a| a["name"] == "Desktop").or(l.first()).and_then(|a| a["name"].as_str()).map(String::from)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn lee_identidad_y_escritorio() {
        let x = "<root status_code=\"200\"><hostname>PC</hostname><uniqueid>5E0F2C1A-1111-2222-3333-444455556666</uniqueid><mac/></root>";
        assert_eq!(etiqueta(x, "uniqueid").unwrap().len(), 36);
        assert_eq!(etiqueta(x, "falta"), None);
        let a = json!({ "apps": [{ "name": "Steam", "detached": ["steam://open"] }, { "name": "Juego", "cmd": "x.exe" }, { "name": "Desktop" }] });
        assert_eq!(nombre_escritorio(&a).as_deref(), Some("Desktop"));
        assert_eq!(nombre_escritorio(&json!({ "apps": [{ "name": "Juego", "cmd": "x.exe" }] })), None);
    }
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

/// Instala ViGEmBus (mandos virtuales de Sunshine) con winget. Windows pide permiso.
pub async fn instalar_mandos() -> Result<String, String> {
    if hay_vigem() {
        return Ok("Los mandos ya están listos.".into());
    }
    let r = tokio::process::Command::new("winget")
        .args(["install", "--id", "ViGEm.ViGEmBus", "-e", "--silent", "--accept-source-agreements", "--accept-package-agreements"])
        .status()
        .await
        .map_err(|_| "No encontré winget. Instala ViGEmBus desde github.com/nefarius/ViGEmBus/releases".to_string())?;
    if r.success() && hay_vigem() {
        Ok("Mandos listos. Reinicia Sunshine (o el PC) para que los use.".into())
    } else {
        Err("No se pudo instalar ViGEmBus (¿cancelaste el permiso de Windows?).".into())
    }
}

/// ¿La web de Sunshine ya tiene usuario? Sin usuario, Sunshine manda todo a /welcome.
pub async fn tiene_cuenta_web() -> Result<bool, String> {
    let r = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .redirect(reqwest::redirect::Policy::none())
        .default_headers(cabeceras())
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

/// Un Moonlight que está esperando su PIN (solo Sunshine >= v2026.906 los lista).
#[derive(Serialize, Clone)]
pub struct Pendiente {
    pub id: String,
    pub nombre: String,
    pub ip: String,
}

/// Pedidos de emparejamiento abiertos. `None` = Sunshine viejo (no sabe listarlos).
pub async fn pendientes() -> Result<Option<Vec<Pendiente>>, String> {
    match api(reqwest::Method::GET, "/api/pin", None, Duration::from_secs(5)).await {
        Ok(v) => Ok(Some(
            v["pairings"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(|p| {
                    Some(Pendiente {
                        id: p["id"].as_str()?.to_string(),
                        nombre: p["name"].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(40).collect(),
                        ip: p["address"].as_str().unwrap_or("").to_string(),
                    })
                })
                .collect(),
        )),
        Err(e) if e == NO_EXISTE => Ok(None),
        Err(e) => Err(e),
    }
}

/// PIN que muestra Moonlight en el teléfono al agregar el PC.
/// `pedido`: pairing_id elegido en la pantalla Conectar; sin él, REX busca el pedido solo.
pub async fn pin(pin: String, nombre: String, pedido: Option<String>) -> Result<String, String> {
    if pin.len() != 4 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err("El PIN de Moonlight tiene 4 números.".into());
    }
    let mut nombre: String = nombre.chars().filter(|c| !c.is_control()).take(40).collect();
    let cuerpo = match pendientes().await? {
        // Sunshine viejo: como antes.
        None => json!({ "pin": pin, "name": if nombre.trim().is_empty() { "Moonlight".into() } else { nombre } }),
        Some(lista) => {
            let elegido = match pedido.filter(|p| p.len() == 32 && p.chars().all(|c| c.is_ascii_hexdigit())) {
                Some(id) => lista.into_iter().find(|p| p.id == id).ok_or("Ese pedido de Moonlight ya no está (caduca a los 5 minutos). En Moonlight toca tu PC otra vez.")?,
                None => match lista.len() {
                    0 => return Err("Moonlight todavía no pidió emparejar. En el celular abre Moonlight, toca tu PC y espera a que salgan 4 números.".into()),
                    1 => lista.into_iter().next().unwrap(),
                    // Varios: el de ese nombre o, si no, el más nuevo (Sunshine los ordena del más viejo
                    // al más nuevo). Antes daba error y el PIN «no entraba» al reintentar.
                    _ => {
                        let i = lista.iter().rposition(|p| !nombre.is_empty() && p.nombre.eq_ignore_ascii_case(&nombre)).unwrap_or(lista.len() - 1);
                        lista.into_iter().nth(i).unwrap()
                    }
                },
            };
            if nombre.trim().is_empty() {
                // Moonlight suele mandar el mismo nombre en todos los celulares («roth»): con la IP
                // se distingue cuál es cuál en la lista de emparejados.
                let generico = elegido.nombre.is_empty() || elegido.nombre.eq_ignore_ascii_case("roth");
                let ip = elegido.ip.trim_start_matches("::ffff:");
                nombre = match (generico, ip.is_empty()) {
                    (false, _) => elegido.nombre.clone(),
                    (true, false) => format!("Moonlight {ip}"),
                    (true, true) => "Moonlight".into(),
                };
            }
            json!({ "pairing_id": elegido.id, "pin": pin, "name": nombre })
        }
    };
    let v = api(reqwest::Method::POST, "/api/pin", Some(cuerpo), Duration::from_secs(40)).await?;
    if v["status"].as_bool() == Some(true) || v["status"].as_str() == Some("true") {
        Ok("¡Emparejado! Ya puedes jugar desde Moonlight.".into())
    } else {
        Err("No se emparejó: o los 4 números no eran esos, o Moonlight dejó de esperar (pasa si sales de Moonlight o tardas mucho). En Moonlight toca tu PC otra vez y escribe el PIN nuevo aquí en el PC, sin salir de Moonlight.".into())
    }
}

#[derive(Serialize, Clone)]
pub struct Cliente {
    pub nombre: String,
    pub uuid: String,
    /// false = desactivado en Sunshine: Moonlight dice «The client is not authorized».
    pub activo: bool,
}

/// Moonlight emparejados en Sunshine.
pub async fn clientes() -> Result<Vec<Cliente>, String> {
    let v = api(reqwest::Method::GET, "/api/clients/list", None, Duration::from_secs(5)).await?;
    Ok(v["named_certs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|c| {
            Some(Cliente {
                nombre: c["name"].as_str().unwrap_or("").chars().filter(|c| !c.is_control()).take(40).collect(),
                uuid: c["uuid"].as_str()?.to_string(),
                activo: c["enabled"].as_bool().unwrap_or(true),
            })
        })
        .collect())
}

fn uuid_valido(u: &str) -> bool {
    !u.is_empty() && u.len() <= 64 && u.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

/// Quita un Moonlight de Sunshine: tendrá que emparejarse otra vez con PIN.
pub async fn quitar_cliente(uuid: String) -> Result<String, String> {
    if !uuid_valido(&uuid) {
        return Err("Cliente no válido.".into());
    }
    api(reqwest::Method::POST, "/api/clients/unpair", Some(json!({ "uuid": uuid })), Duration::from_secs(10)).await?;
    Ok("Quitado. Ese celular tendrá que emparejarse otra vez (en Moonlight toca el PC).".into())
}

/// Cancela un pedido de Moonlight (Sunshine >= v2026.906).
pub async fn cancelar(pedido: String) -> Result<String, String> {
    if pedido.len() != 32 || !pedido.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("Pedido no válido.".into());
    }
    api(reqwest::Method::DELETE, "/api/pin", Some(json!({ "pairing_id": pedido })), Duration::from_secs(10)).await?;
    Ok("Pedido cancelado.".into())
}

/// (nombre en minúsculas, comando) de cada entrada de Moonlight, en el orden de Sunshine.
async fn lista_apps() -> Result<Vec<(String, String)>, String> {
    let v = api(reqwest::Method::GET, "/api/apps", None, Duration::from_secs(10)).await?;
    // Sin saltarse ninguna: la posición es la que se manda para cambiarla.
    Ok(v["apps"].as_array().into_iter().flatten().map(|a| (a["name"].as_str().unwrap_or("").to_lowercase(), a["cmd"].as_str().unwrap_or("").to_string())).collect())
}

/// Pone en Moonlight los juegos de REX que aún no están (con su portada si es PNG).
/// `juegos`: (id, nombre, exe, carpeta, portada PNG en disco).
/// CAZU v0.38.3: el juego se abre con «REX --jugar <id>» para que pase por el acelerador
/// (modo rendimiento); las apps viejas que abrían el .exe directo se cambian.
pub async fn sincronizar(juegos: Vec<(String, String, String, String, Option<PathBuf>)>) -> Result<String, String> {
    let mut ya = lista_apps().await?;
    let rex = std::env::current_exe().map_err(|e| e.to_string())?;
    let mut n = 0;
    for (id, nombre, exe, carpeta, portada) in juegos {
        let cmd = format!("\"{}\" --jugar {id}", rex.display());
        let index = match ya.iter().position(|(n, _)| *n == nombre.to_lowercase()) {
            // La que abría el .exe directo, o la de un REX que ahora está en otra carpeta.
            Some(i) if ya[i].1 == format!("\"{exe}\"") || (ya[i].1 != cmd && ya[i].1.ends_with(&format!("\" --jugar {id}"))) => i as i64,
            Some(_) => continue,
            None => -1,
        };
        let mut app = json!({
            "name": nombre, "output": "", "index": index,
            "exclude-global-prep-cmd": false, "elevated": false, "auto-detach": true, "wait-all": true,
            "exit-timeout": 5, "prep-cmd": [], "detached": [], "cmd": cmd, "working-dir": carpeta,
        });
        if let Some(p) = portada {
            app["image-path"] = json!(p.to_string_lossy());
        }
        api(reqwest::Method::POST, "/api/apps", Some(app), Duration::from_secs(10)).await?;
        n += 1;
        // Sunshine puede reordenar la lista al guardar: con posiciones viejas se cambiaría otro juego.
        ya = lista_apps().await?;
    }
    Ok(if n == 0 { "Tus juegos ya estaban en Moonlight.".into() } else { format!("{n} juego(s) agregados o actualizados en Moonlight (ahora se abren con REX).") })
}
