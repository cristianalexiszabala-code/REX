//! Puente de REX con el teléfono y la tele (Android).
//!
//! El PC hace todo el trabajo (cheats, biblioteca, traducciones). El teléfono es
//! un control remoto ligero que habla con este puente por la red de la casa.
//!
//! Seguridad (regla de REX: avisa, el usuario decide):
//! - Apagado por defecto. Se enciende desde Ajustes.
//! - Solo acepta equipos de la red local (192.168.x, 10.x, 172.16-31.x, etc.).
//! - Emparejar pide un PIN de 6 cifras que se ve en el PC. Caduca a los 5 minutos.
//!   5 fallos desde una misma IP = 60 s bloqueada esa IP (los demás siguen pudiendo);
//!   20 fallos en total = PIN nuevo.
//! - Cada teléfono recibe una llave propia; en disco solo se guarda su huella SHA-256.
//!   La llave caduca tras 30 días sin usarse y nunca va en la URL (va en la cabecera;
//!   para los avisos en vivo se usa un boleto de un solo uso que dura 60 s).
//! - Solo se pueden pedir los comandos de la lista PERMITIDOS. Lo que da control del PC
//!   (emparejar Moonlight) siempre se confirma en el PC.
//!
//! Firmado: CAZU

use axum::{
    body::Body,
    extract::{ConnectInfo, DefaultBodyLimit, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    response::{
        sse::{Event, KeepAlive, Sse},
        IntoResponse, Response,
    },
    routing::{get, post},
    Json, Router,
};
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    convert::Infallible,
    future::Future,
    net::{IpAddr, SocketAddr},
    path::PathBuf,
    pin::Pin,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio::sync::{broadcast, oneshot};
use tokio_stream::{wrappers::BroadcastStream, StreamExt};
use tower_http::{
    compression::CompressionLayer,
    cors::{Any, CorsLayer},
    services::ServeDir,
    set_header::SetResponseHeaderLayer,
};

/// Puerto fijo para que el QR y la app del teléfono lo encuentren.
pub const PUERTO: u16 = 47800;

/// Comandos de REX que el teléfono puede pedir. Nada más pasa.
pub const PERMITIDOS: &[&str] = &[
    // biblioteca y jugar
    "biblioteca_listar",
    "juego_lanzar",
    "biblioteca_editar",
    // trucos por memoria (juego abierto)
    "mem_procesos",
    "mem_abrir",
    "mem_estado",
    "mem_buscar",
    "mem_siguiente",
    "mem_poner",
    "mem_leer",
    "mem_cerrar",
    "mem_trucos",
    "mem_trucos_guardar",
    // editores de guardados
    // mando del celular encima de Moonlight (mando.rs; el PC tiene que permitirlo)
    "mando_abrir",
    "mando_cerrar",
    "mando_modo",
    "cheats_listar",
    "cheats_leer",
    "cheats_guardar",
    "cheats_deshacer",
    "cheats_ficha",
    "cheats_ficha_guardar",
    // traducciones (ver y controlar, no configurar claves)
    "traduccion_analizar",
    "traduccion_pausar",
    "traduccion_cancelar",
    // menú en vivo dentro del juego (Insert)
    "modmenu_estado",
    // monitor y streaming
    "monitor_visible",
    "streaming_estado",
    "streaming_revisar",
    "streaming_pedir_preparar",
    "streaming_espera_pin",
    // Prueba de Wi-Fi: el teléfono mide y el PC muestra el resultado.
    "wifi_medido",
    // Solo PIDE emparejar Moonlight: el PC pregunta antes (revisión v6, P2).
    "streaming_pedir_pin",
    // juegos y partidas entre PC y celular (intercambio_pc.rs). Recibir un juego se pregunta en el PC.
    "inter_info",
    "inter_psp_lista",
    "inter_psp_leer",
    "inter_consolas",
    "inter_consola_lista",
    "inter_consola_leer",
    "inter_partidas",
    "inter_recibir_pedir",
    "inter_recibir_fin",
    // Solo dibuja: cómo va un envío que hace el celular (rex-pase-pc.js).
    "inter_pase",
];

/// Tiempos de seguridad.
const PIN_DURA: Duration = Duration::from_secs(5 * 60);
const LLAVE_DURA_DIAS: u64 = 30;
/// Aviso interno: cierra los avisos en vivo al apagar (no se manda a nadie).
const FIN: &str = "__fin";
const BOLETO_DURA: Duration = Duration::from_secs(60);

/// Quien de verdad ejecuta los comandos (REX en el PC, o el simulador).
pub type Despacho =
    Arc<dyn Fn(String, Value) -> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>> + Send + Sync>;

#[derive(Serialize, Deserialize, Clone)]
pub struct Dispositivo {
    pub nombre: String,
    /// Huella SHA-256 de la llave (la llave nunca se guarda).
    huella: String,
    pub desde: u64,
    pub ultima_vez: u64,
}

struct Intentos {
    fallos: u32,
    hasta: Option<Instant>,
}

pub struct Puente {
    pub nombre_pc: String,
    pub version: String,
    pin: Mutex<(String, Instant)>,
    /// Fallos por IP (un vecino no puede bloquear al dueño) y el total.
    intentos: Mutex<(HashMap<IpAddr, Intentos>, u32)>,
    /// Boletos de un solo uso para /api/eventos (EventSource no deja poner cabeceras).
    boletos: Mutex<Vec<(String, Instant)>>,
    dispositivos: Mutex<Vec<Dispositivo>>,
    archivo: PathBuf,
    eventos: broadcast::Sender<(String, Value)>,
    despacho: Despacho,
    apagar: Mutex<Option<oneshot::Sender<()>>>,
}

fn ahora() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn azar(n: usize) -> Vec<u8> {
    let mut b = vec![0u8; n];
    getrandom::getrandom(&mut b).expect("sin azar del sistema");
    b
}

fn nuevo_pin() -> String {
    let b = azar(4);
    format!("{:06}", u32::from_le_bytes([b[0], b[1], b[2], b[3]]) % 1_000_000)
}

fn huella(llave: &str) -> String {
    let h = Sha256::digest(llave.as_bytes());
    h.iter().map(|b| format!("{b:02x}")).collect()
}

/// Solo la red de la casa (y el mismo PC).
pub fn es_local(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => v.is_private() || v.is_loopback() || v.is_link_local(),
        IpAddr::V6(v) => {
            if let Some(v4) = v.to_ipv4_mapped() {
                return v4.is_private() || v4.is_loopback() || v4.is_link_local();
            }
            let s = v.segments()[0];
            v.is_loopback() || (s & 0xfe00) == 0xfc00 || (s & 0xffc0) == 0xfe80
        }
    }
}

impl Puente {
    pub fn nuevo(nombre_pc: String, version: String, archivo: PathBuf, despacho: Despacho) -> Arc<Self> {
        let dispositivos = std::fs::read(&archivo)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        let (tx, _) = broadcast::channel(256);
        Arc::new(Self {
            nombre_pc,
            version,
            pin: Mutex::new((nuevo_pin(), Instant::now())),
            intentos: Mutex::new((HashMap::new(), 0)),
            boletos: Mutex::new(vec![]),
            dispositivos: Mutex::new(dispositivos),
            archivo,
            eventos: tx,
            despacho,
            apagar: Mutex::new(None),
        })
    }

    /// PIN que REX muestra en el PC (y en el QR).
    /// Si ya pasaron 5 minutos, sale uno nuevo (el panel del PC lo muestra solo).
    pub fn pin(&self) -> String {
        let mut g = self.pin.lock().unwrap();
        if g.1.elapsed() > PIN_DURA {
            *g = (nuevo_pin(), Instant::now());
        }
        g.0.clone()
    }

    pub fn nuevo_pin(&self) -> String {
        let p = nuevo_pin();
        *self.pin.lock().unwrap() = (p.clone(), Instant::now());
        p
    }

    /// Olvida todos los teléfonos (por si se pierde uno).
    pub fn olvidar_todos(&self) {
        let mut d = self.dispositivos.lock().unwrap();
        d.clear();
        self.guardar(&d);
    }

    fn nuevo_boleto(&self) -> String {
        let b = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(azar(24));
        let mut v = self.boletos.lock().unwrap();
        v.retain(|(_, t)| t.elapsed() < BOLETO_DURA);
        v.push((b.clone(), Instant::now()));
        b
    }

    fn usar_boleto(&self, b: Option<&String>) -> bool {
        let Some(b) = b else { return false };
        let mut v = self.boletos.lock().unwrap();
        v.retain(|(_, t)| t.elapsed() < BOLETO_DURA);
        let antes = v.len();
        v.retain(|(x, _)| x != b);
        v.len() < antes
    }

    /// Manda un aviso en vivo a los teléfonos (progreso, juego cerrado, etc.).
    pub fn avisar(&self, nombre: &str, datos: Value) {
        let _ = self.eventos.send((nombre.to_string(), datos));
    }

    /// Cuántos teléfonos están escuchando avisos ahora mismo.
    pub fn escuchando(&self) -> usize {
        self.eventos.receiver_count()
    }

    pub fn dispositivos(&self) -> Vec<Dispositivo> {
        self.dispositivos.lock().unwrap().clone()
    }

    /// Quita un teléfono emparejado (deja de funcionar su llave).
    pub fn olvidar(&self, desde: u64) {
        let mut d = self.dispositivos.lock().unwrap();
        d.retain(|x| x.desde != desde);
        self.guardar(&d);
    }

    fn guardar(&self, d: &[Dispositivo]) {
        if let Ok(b) = serde_json::to_vec_pretty(d) {
            let tmp = self.archivo.with_extension("tmp");
            if std::fs::write(&tmp, b).is_ok() {
                let _ = std::fs::rename(tmp, &self.archivo);
            }
        }
    }

    fn autorizado(&self, llave: Option<&str>) -> bool {
        let Some(l) = llave.filter(|l| l.len() >= 32) else { return false };
        let h = huella(l);
        let mut d = self.dispositivos.lock().unwrap();
        // Llaves que no se usan hace 30 días dejan de valer (revisión v6, P4).
        let antes = d.len();
        d.retain(|x| ahora().saturating_sub(x.ultima_vez) < LLAVE_DURA_DIAS * 86_400);
        if d.len() != antes {
            let copia = d.clone();
            self.guardar(&copia);
        }
        if let Some(x) = d.iter_mut().find(|x| x.huella == h) {
            // Guardar la "última vez" como mucho una vez por minuto (menos escrituras).
            if ahora().saturating_sub(x.ultima_vez) > 60 {
                x.ultima_vez = ahora();
                let copia = d.clone();
                drop(d);
                self.guardar(&copia);
            }
            return true;
        }
        false
    }

    /// Enciende el puente. Devuelve la dirección donde escucha.
    pub async fn encender(self: &Arc<Self>, carpeta_movil: PathBuf) -> Result<SocketAddr, String> {
        if self.apagar.lock().unwrap().is_some() {
            return Err("El puente ya está encendido".into());
        }
        let cors = CorsLayer::new()
            .allow_origin(Any)
            .allow_methods([Method::GET, Method::POST])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);
        // La app del teléfono (HTML/JS/CSS) se guarda en caché; la API nunca.
        let estaticos = Router::new()
            .fallback_service(ServeDir::new(carpeta_movil).precompressed_gzip())
            .layer(SetResponseHeaderLayer::overriding(
                header::CACHE_CONTROL,
                HeaderValue::from_static("no-cache"),
            ));
        let app = Router::new()
            .route("/api/hola", get(hola))
            .route("/api/soy", post(soy))
            .route("/api/emparejar", post(emparejar))
            .route("/api/llamar/{cmd}", post(llamar))
            .route("/api/portada/{id}", get(portada))
            .route("/api/medir", get(medir_red))
            .route("/api/juego/{id}/archivo", get(archivo_juego))
            .route("/api/partida/{id}", get(partida_leer).post(partida_poner).layer(DefaultBodyLimit::max(65 << 20)))
            .route("/api/psp/{carpeta}", post(psp_poner).layer(DefaultBodyLimit::max(34 << 20)))
            .route("/api/consola/{consola}/{carpeta}", post(consola_poner).layer(DefaultBodyLimit::max(34 << 20)))
            .route("/api/recibir/{token}", post(recibir).layer(DefaultBodyLimit::max(TROZO_MAX)))
            .route("/api/boleto", post(boleto))
            .route("/api/eventos", get(eventos))
            .route("/ollama/{*resto}", post(ollama).get(ollama))
            .merge(estaticos)
            .layer(CompressionLayer::new())
            .layer(cors)
            .with_state(self.clone());

        let oyente = tokio::net::TcpListener::bind(("0.0.0.0", PUERTO))
            .await
            .map_err(|e| format!("No pude abrir el puerto {PUERTO}: {e}"))?;
        let dir = oyente.local_addr().map_err(|e| e.to_string())?;
        let (tx, rx) = oneshot::channel::<()>();
        *self.apagar.lock().unwrap() = Some(tx);
        // «Apagar» llega una sola vez; un watch deja que cada vuelta del bucle lo escuche.
        let (parar_tx, mut parar) = tokio::sync::watch::channel(false);
        tokio::spawn(async move {
            let _ = rx.await;
            let _ = parar_tx.send(true);
        });
        // Si el servidor se cae (error de red, Wi-Fi que se va y vuelve), se levanta solo
        // en el mismo puerto: el teléfono se reconecta sin tocar nada en el PC.
        tokio::spawn(async move {
            let mut oyente = Some(oyente);
            let mut espera = 1u64;
            loop {
                let o = match oyente.take() {
                    Some(o) => o,
                    None => match tokio::net::TcpListener::bind(("0.0.0.0", PUERTO)).await {
                        Ok(o) => {
                            crate::registro::anotar("INFO", "Puente del teléfono levantado de nuevo");
                            espera = 1;
                            o
                        }
                        Err(e) => {
                            crate::registro::anotar("ERROR", &format!("Puente del teléfono: no pude reabrir el puerto {PUERTO}: {e}"));
                            tokio::select! {
                                _ = parar.wait_for(|v| *v) => break,
                                _ = tokio::time::sleep(Duration::from_secs(espera)) => {}
                            }
                            espera = (espera * 2).min(30);
                            continue;
                        }
                    },
                };
                let mut p2 = parar.clone();
                let r = axum::serve(o, app.clone().into_make_service_with_connect_info::<SocketAddr>())
                    .with_graceful_shutdown(async move {
                        let _ = p2.wait_for(|v| *v).await;
                    })
                    .await;
                if *parar.borrow() {
                    break;
                }
                crate::registro::anotar("ERROR", &format!("Puente del teléfono se cayó ({r:?}); lo levanto otra vez"));
                tokio::select! {
                    _ = parar.wait_for(|v| *v) => break,
                    _ = tokio::time::sleep(Duration::from_secs(1)) => {}
                }
            }
        });
        Ok(dir)
    }

    pub fn apagar(&self) {
        if let Some(tx) = self.apagar.lock().unwrap().take() {
            let _ = tx.send(());
            // Los avisos en vivo no terminan nunca: sin esto, un teléfono seguía conectado con el puente apagado.
            let _ = self.eventos.send((FIN.to_string(), Value::Null));
        }
    }

    pub fn encendido(&self) -> bool {
        self.apagar.lock().unwrap().is_some()
    }
}

type Estado = State<Arc<Puente>>;

fn error(codigo: StatusCode, texto: &str) -> Response {
    (codigo, Json(json!({ "error": texto }))).into_response()
}

/// La llave solo se acepta en la cabecera (nunca en la URL: queda en historiales y registros).
/// "Bearer <llave>" o, para el traductor del teléfono, "Basic" con usuario rex.
fn llave_de(h: &HeaderMap) -> Option<String> {
    let v = h.get(header::AUTHORIZATION)?.to_str().ok()?;
    if let Some(l) = v.strip_prefix("Bearer ") {
        return Some(l.to_string());
    }
    let b = base64::engine::general_purpose::STANDARD.decode(v.strip_prefix("Basic ")?).ok()?;
    let s = String::from_utf8(b).ok()?;
    s.strip_prefix("rex:").map(String::from)
}

macro_rules! solo_local {
    ($ip:expr) => {
        if !es_local($ip.ip()) {
            return error(StatusCode::FORBIDDEN, "Solo funciona en la red de tu casa");
        }
    };
}

async fn hola(State(p): Estado, ConnectInfo(ip): ConnectInfo<SocketAddr>) -> Response {
    solo_local!(ip);
    Json(json!({ "app": "REX", "pc": p.nombre_pc, "version": p.version })).into_response()
}

#[derive(Deserialize)]
struct Reto {
    quien: String,
    reto: String,
}

/// «¿Eres mi PC?»: el teléfono lo pregunta antes de dar su llave (android/…/fondo.rs). `quien` es un trozo de la
/// huella de la huella: no sirve para entrar, y a un teléfono que no está emparejado no se le contesta nada útil.
async fn soy(State(p): Estado, ConnectInfo(ip): ConnectInfo<SocketAddr>, Json(d): Json<Reto>) -> Response {
    solo_local!(ip);
    if d.reto.len() != 32 || !d.reto.bytes().all(|c| c.is_ascii_hexdigit()) {
        return error(StatusCode::BAD_REQUEST, "Reto no válido");
    }
    let h = p.dispositivos.lock().unwrap().iter().map(|x| x.huella.clone()).find(|h| huella(h)[..16] == d.quien);
    match h {
        Some(h) => Json(json!({ "prueba": huella(&format!("REX|{h}|{}", d.reto)) })).into_response(),
        None => error(StatusCode::NOT_FOUND, "Este PC no conoce ese teléfono"),
    }
}

#[derive(Deserialize)]
struct Pedido {
    pin: String,
    #[serde(default)]
    dispositivo: String,
}

async fn emparejar(State(p): Estado, ConnectInfo(ip): ConnectInfo<SocketAddr>, Json(d): Json<Pedido>) -> Response {
    solo_local!(ip);
    {
        let mut g = p.intentos.lock().unwrap();
        let (por_ip, total) = &mut *g;
        let i = por_ip.entry(ip.ip()).or_insert(Intentos { fallos: 0, hasta: None });
        if let Some(h) = i.hasta {
            if Instant::now() < h {
                return error(StatusCode::TOO_MANY_REQUESTS, "Muchos intentos. Espera un minuto.");
            }
            i.hasta = None;
            i.fallos = 0;
        }
        if d.pin.trim() != p.pin() {
            i.fallos += 1;
            if i.fallos >= 5 {
                i.hasta = Some(Instant::now() + Duration::from_secs(60));
            }
            *total += 1;
            if *total >= 20 {
                // Alguien prueba PINs al azar: se cambia el PIN.
                *total = 0;
                drop(g);
                p.nuevo_pin();
            }
            return error(StatusCode::UNAUTHORIZED, "PIN incorrecto. Míralo en REX del PC (cambia cada 5 minutos).");
        }
        i.fallos = 0;
    }
    let llave = base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(azar(32));
    let nombre: String = d.dispositivo.chars().filter(|c| !c.is_control()).take(40).collect();
    let nuevo = Dispositivo {
        nombre: if nombre.is_empty() { "Teléfono".into() } else { nombre },
        huella: huella(&llave),
        desde: ahora(),
        ultima_vez: ahora(),
    };
    {
        let mut ds = p.dispositivos.lock().unwrap();
        ds.push(nuevo.clone());
        let copia = ds.clone();
        drop(ds);
        p.guardar(&copia);
    }
    // El PIN usado ya no vale: el siguiente teléfono necesita uno nuevo.
    p.nuevo_pin();
    p.avisar("puente-emparejado", json!({ "nombre": nuevo.nombre }));
    Json(json!({ "llave": llave, "pc": p.nombre_pc })).into_response()
}

async fn llamar(
    State(p): Estado,
    ConnectInfo(ip): ConnectInfo<SocketAddr>,
    Path(cmd): Path<String>,
    h: HeaderMap,
    cuerpo: Option<Json<Value>>,
) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    if !PERMITIDOS.contains(&cmd.as_str()) {
        return error(StatusCode::FORBIDDEN, "Eso no se puede pedir desde el teléfono");
    }
    let mut args = cuerpo.map(|Json(v)| v).unwrap_or(json!({}));
    // La IP del teléfono la pone el puente (el mando solo acepta paquetes de esa IP).
    if let Some(o) = args.as_object_mut() {
        o.insert("__ip".into(), json!(ip.ip().to_string()));
    }
    match (p.despacho)(cmd.clone(), args).await {
        Ok(v) => Json(json!({ "ok": v })).into_response(),
        Err(e) => {
            crate::registro::anotar("ERROR", &format!("[teléfono] {cmd}: {e}"));
            Json(json!({ "error": e })).into_response()
        }
    }
}

/// Portadas aparte (y con caché) para que la lista de juegos pese poco.
async fn portada(
    State(p): Estado,
    ConnectInfo(ip): ConnectInfo<SocketAddr>,
    Path(id): Path<String>,
    h: HeaderMap,
) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    let Ok(v) = (p.despacho)("portada".into(), json!({ "id": id })).await else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let Some(datos) = v.as_str() else { return StatusCode::NOT_FOUND.into_response() };
    // data:image/png;base64,....
    let Some((cab, b64)) = datos.split_once(",") else { return StatusCode::NOT_FOUND.into_response() };
    let tipo = cab.trim_start_matches("data:").trim_end_matches(";base64").to_ascii_lowercase();
    // Solo fotos: un SVG o HTML servido desde el puente podría ejecutar código en la web del
    // teléfono (mismo origen) y leer su llave.
    if !matches!(tipo.as_str(), "image/png" | "image/jpeg" | "image/jpg" | "image/webp" | "image/gif" | "image/avif" | "image/bmp") {
        return StatusCode::NOT_FOUND.into_response();
    }
    let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let etag = format!("\"{}\"", &huella(b64)[..16]);
    if h.get(header::IF_NONE_MATCH).and_then(|v| v.to_str().ok()) == Some(etag.as_str()) {
        return StatusCode::NOT_MODIFIED.into_response();
    }
    Response::builder()
        .header(header::CONTENT_TYPE, tipo)
        .header(header::CACHE_CONTROL, "private, max-age=86400")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::ETAG, etag)
        .body(Body::from(bytes))
        .unwrap()
}

/* ---------- juegos y partidas (v0.39) ---------- */

/// Cada trozo de un juego que llega del celular (así, si se corta, se retoma desde el último).
const TROZO_MAX: usize = 9 << 20;

type Params = Query<HashMap<String, String>>;

/// Manda un archivo con soporte de «seguir donde quedó» (Range).
async fn mandar_archivo(p: &Arc<Puente>, cmd: &str, id: String, q: &HashMap<String, String>, h: HeaderMap) -> Response {
    let r = q.get("r").cloned().unwrap_or_default();
    let ruta = match (p.despacho)(cmd.into(), json!({ "id": id, "r": r })).await {
        Ok(v) => v.as_str().unwrap_or("").to_string(),
        Err(e) => return error(StatusCode::NOT_FOUND, &e),
    };
    let mut req = axum::http::Request::new(Body::empty());
    if let Some(x) = h.get(header::RANGE) {
        req.headers_mut().insert(header::RANGE, x.clone());
    }
    match tower_http::services::ServeFile::new_with_mime(&ruta, &"application/octet-stream".parse().unwrap()).try_call(req).await {
        Ok(mut r) => {
            // Nunca como página: el celular lo guarda, no lo abre.
            r.headers_mut().insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
            r.headers_mut().insert(header::CONTENT_DISPOSITION, HeaderValue::from_static("attachment"));
            r.into_response()
        }
        Err(e) => error(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// Prueba de Wi-Fi: manda datos al azar (hasta 200 MB) hasta que el teléfono corta. Sin comprimir,
/// para que la cuenta sea de verdad.
async fn medir_red(State(p): Estado, ConnectInfo(ip): ConnectInfo<SocketAddr>, h: HeaderMap) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    let trozo = axum::body::Bytes::from(azar(256 << 10));
    let datos = tokio_stream::iter((0..800).map(move |_| Ok::<_, std::io::Error>(trozo.clone())));
    let cab = [(header::CONTENT_TYPE, "application/octet-stream"), (header::CONTENT_ENCODING, "identity"), (header::CACHE_CONTROL, "no-store")];
    (cab, axum::body::Body::from_stream(datos)).into_response()
}

async fn archivo_juego(State(p): Estado, ConnectInfo(ip): ConnectInfo<SocketAddr>, Path(id): Path<String>, Query(q): Params, h: HeaderMap) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    mandar_archivo(&p, "inter_ruta", id, &q, h).await
}

async fn partida_leer(State(p): Estado, ConnectInfo(ip): ConnectInfo<SocketAddr>, Path(id): Path<String>, Query(q): Params, h: HeaderMap) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    mandar_archivo(&p, "inter_partida_ruta", id, &q, h).await
}

async fn partida_poner(
    State(p): Estado,
    ConnectInfo(ip): ConnectInfo<SocketAddr>,
    Path(id): Path<String>,
    Query(q): Params,
    h: HeaderMap,
    cuerpo: axum::body::Bytes,
) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    let n: String = azar(8).iter().map(|b| format!("{b:02x}")).collect();
    let tmp = std::env::temp_dir().join(format!("rex_partida_{n}"));
    if let Err(e) = tokio::fs::write(&tmp, &cuerpo).await {
        return error(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
    }
    let m: u64 = q.get("m").and_then(|x| x.parse().ok()).unwrap_or(0);
    let r = (p.despacho)("inter_partida_poner".into(), json!({ "id": id, "r": q.get("r"), "m": m, "espera": q.get("espera"), "tmp": tmp })).await;
    let _ = tokio::fs::remove_file(&tmp).await;
    match r {
        Ok(v) => Json(json!({ "ok": v })).into_response(),
        Err(e) => Json(json!({ "error": e })).into_response(),
    }
}

/// Una partida de PSP entera (un zip) que manda el celular: ?serie=…
async fn psp_poner(
    State(p): Estado,
    ConnectInfo(ip): ConnectInfo<SocketAddr>,
    Path(carpeta): Path<String>,
    Query(q): Params,
    h: HeaderMap,
    cuerpo: axum::body::Bytes,
) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    let n: String = azar(8).iter().map(|b| format!("{b:02x}")).collect();
    let tmp = std::env::temp_dir().join(format!("rex_psp_{n}"));
    if let Err(e) = tokio::fs::write(&tmp, &cuerpo).await {
        return error(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
    }
    let r = (p.despacho)("inter_psp_poner".into(), json!({ "carpeta": carpeta, "serie": q.get("serie"), "tmp": tmp })).await;
    let _ = tokio::fs::remove_file(&tmp).await;
    match r {
        Ok(v) => Json(json!({ "ok": v })).into_response(),
        Err(e) => Json(json!({ "error": e })).into_response(),
    }
}

/// Una partida de consola entera (un zip): ?serie=…&espera=…&m=fecha
async fn consola_poner(
    State(p): Estado,
    ConnectInfo(ip): ConnectInfo<SocketAddr>,
    Path((consola, carpeta)): Path<(String, String)>,
    Query(q): Params,
    h: HeaderMap,
    cuerpo: axum::body::Bytes,
) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    let n: String = azar(8).iter().map(|b| format!("{b:02x}")).collect();
    let tmp = std::env::temp_dir().join(format!("rex_consola_{n}"));
    if let Err(e) = tokio::fs::write(&tmp, &cuerpo).await {
        return error(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
    }
    let r = (p.despacho)("inter_consola_poner".into(), json!({ "consola": consola, "carpeta": carpeta, "serie": q.get("serie"), "espera": q.get("espera"), "m": q.get("m"), "tmp": tmp })).await;
    let _ = tokio::fs::remove_file(&tmp).await;
    match r {
        Ok(v) => Json(json!({ "ok": v })).into_response(),
        Err(e) => Json(json!({ "error": e })).into_response(),
    }
}

/// Un trozo de un archivo de un juego que manda el celular: ?r=ruta&desde=0&total=…&m=fecha.
/// Se escribe en «archivo.parte» y toma su nombre cuando está completo.
async fn recibir(
    State(p): Estado,
    ConnectInfo(ip): ConnectInfo<SocketAddr>,
    Path(token): Path<String>,
    Query(q): Params,
    h: HeaderMap,
    cuerpo: axum::body::Bytes,
) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    let num = |k: &str| q.get(k).and_then(|x| x.parse::<u64>().ok()).unwrap_or(0);
    let (desde, total, m) = (num("desde"), num("total"), num("m"));
    let ruta = match (p.despacho)("inter_recibir_ruta".into(), json!({ "token": token, "r": q.get("r") })).await {
        Ok(v) => PathBuf::from(v.as_str().unwrap_or("")),
        Err(e) => return Json(json!({ "error": e })).into_response(),
    };
    let r = tokio::task::spawn_blocking(move || -> Result<(), String> {
        use std::io::Write;
        let mut n = ruta.file_name().unwrap_or_default().to_os_string();
        n.push(".parte");
        let parte = ruta.with_file_name(n);
        let espacio = |e: std::io::Error| format!("El PC no pudo guardar el archivo (¿sin espacio?): {e}");
        let mut f = std::fs::OpenOptions::new().create(true).append(desde > 0).write(true).truncate(desde == 0).open(&parte).map_err(espacio)?;
        let hay = f.metadata().map(|m| m.len()).unwrap_or(0);
        if hay != desde || desde + cuerpo.len() as u64 > total {
            return Err("SIGUE_DESDE_CERO".into());
        }
        f.write_all(&cuerpo).map_err(espacio)?;
        if desde + cuerpo.len() as u64 == total {
            if m > 0 {
                let _ = f.set_modified(std::time::UNIX_EPOCH + Duration::from_millis(m));
            }
            drop(f);
            std::fs::rename(&parte, &ruta).map_err(espacio)?;
        }
        Ok(())
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));
    match r {
        Ok(()) => Json(json!({ "ok": true })).into_response(),
        Err(e) => Json(json!({ "error": e })).into_response(),
    }
}

/// Boleto de un solo uso (60 s) para abrir los avisos en vivo sin poner la llave en la URL.
async fn boleto(State(p): Estado, ConnectInfo(ip): ConnectInfo<SocketAddr>, h: HeaderMap) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    Json(json!({ "boleto": p.nuevo_boleto() })).into_response()
}

/// Avisos en vivo (Server-Sent Events): sin preguntar cada segundo, menos batería.
async fn eventos(
    State(p): Estado,
    ConnectInfo(ip): ConnectInfo<SocketAddr>,
    Query(q): Query<HashMap<String, String>>,
    h: HeaderMap,
) -> Response {
    solo_local!(ip);
    if !p.usar_boleto(q.get("boleto")) && !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    let rx = BroadcastStream::new(p.eventos.subscribe());
    let flujo = rx.filter_map(|m| m.ok()).take_while(|(n, _)| n != FIN).map(|(nombre, datos)| {
        Ok::<_, Infallible>(Event::default().event(nombre).data(datos.to_string()))
    });
    Sse::new(flujo)
        // Con nombre (no un comentario): la página lo ve y sabe que la conexión sigue viva.
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(10)).event(Event::default().event("latido").data("1")))
        .into_response()
}

/// La IA del PC (Ollama) para traducir juegos en el teléfono, sin abrir Ollama a la red:
/// el teléfono emparejado le habla al puente y el puente a Ollama en 127.0.0.1.
/// El traductor del teléfono pone la llave como usuario:contraseña de la dirección base
/// (http://rex:LLAVE@pc:47800/ollama) y llega aquí como cabecera "Basic", no en la ruta.
async fn ollama(
    State(p): Estado,
    ConnectInfo(ip): ConnectInfo<SocketAddr>,
    Path(resto): Path<String>,
    h: HeaderMap,
    metodo: Method,
    cuerpo: axum::body::Bytes,
) -> Response {
    solo_local!(ip);
    if !p.autorizado(llave_de(&h).as_deref()) {
        return error(StatusCode::UNAUTHORIZED, "Este teléfono no está emparejado");
    }
    if !matches!(resto.as_str(), "api/chat" | "api/tags" | "api/version" | "api/generate") {
        return error(StatusCode::FORBIDDEN, "Eso no se puede pedir a Ollama desde el teléfono");
    }
    static CLIENTE: std::sync::LazyLock<reqwest::Client> = std::sync::LazyLock::new(reqwest::Client::new);
    let cliente = CLIENTE.clone();
    let url = format!("http://127.0.0.1:11434/{resto}");
    let pedido = if metodo == Method::POST {
        cliente.post(url).header(header::CONTENT_TYPE, "application/json").body(cuerpo.to_vec())
    } else {
        cliente.get(url)
    };
    match pedido.timeout(Duration::from_secs(300)).send().await {
        Ok(r) => {
            let codigo = StatusCode::from_u16(r.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
            let b = r.bytes().await.unwrap_or_default();
            (codigo, [(header::CONTENT_TYPE, "application/json")], b.to_vec()).into_response()
        }
        Err(_) => error(StatusCode::BAD_GATEWAY, "Ollama no responde en el PC. Ábrelo."),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn red_local() {
        assert!(es_local("192.168.1.20".parse().unwrap()));
        assert!(es_local("10.0.0.3".parse().unwrap()));
        assert!(es_local("127.0.0.1".parse().unwrap()));
        assert!(es_local("::ffff:192.168.0.9".parse().unwrap()));
        assert!(es_local("fe80::1".parse().unwrap()));
        assert!(!es_local("8.8.8.8".parse().unwrap()));
        assert!(!es_local("2001:4860::8888".parse().unwrap()));
    }

    #[test]
    fn llave_solo_en_cabecera() {
        let mut h = HeaderMap::new();
        assert_eq!(llave_de(&h), None);
        h.insert(header::AUTHORIZATION, HeaderValue::from_static("Bearer abc"));
        assert_eq!(llave_de(&h).as_deref(), Some("abc"));
        // "rex:xyz" en Base64
        h.insert(header::AUTHORIZATION, HeaderValue::from_static("Basic cmV4Onh5eg=="));
        assert_eq!(llave_de(&h).as_deref(), Some("xyz"));
        h.insert(header::AUTHORIZATION, HeaderValue::from_static("Basic b3RybzpseXo="));
        assert_eq!(llave_de(&h), None);
    }

    #[test]
    fn boleto_de_un_uso() {
        let d: Despacho = Arc::new(|_, _| Box::pin(async { Ok(Value::Null) }));
        let p = Puente::nuevo("PC".into(), "1".into(), std::env::temp_dir().join("rex_boleto.json"), d);
        let b = p.nuevo_boleto();
        assert!(p.usar_boleto(Some(&b)));
        assert!(!p.usar_boleto(Some(&b)));
        assert!(!p.usar_boleto(Some(&"falso".to_string())));
    }

    #[test]
    fn pin_de_6() {
        for _ in 0..50 {
            let p = nuevo_pin();
            assert_eq!(p.len(), 6);
            assert!(p.chars().all(|c| c.is_ascii_digit()));
        }
    }
}
