//! Pasar juegos y partidas entre el celular y REX del PC (v0.39), lado del celular.
//! Habla con el puente del PC (src-tauri/src/puente.rs) por el Wi-Fi de casa. Las reglas (qué se
//! copia, dónde guarda cada motor) están en intercambio.rs, que es el mismo archivo del PC.
//! - Traer un juego: varios archivos a la vez; si el Wi-Fi se corta reintenta y sigue donde quedó.
//! - Partidas: se compara con la última vez que quedaron iguales. Si solo cambió un lado, gana ese;
//!   si cambiaron los dos, se pregunta. Siempre queda copia de la anterior (rex_copias/).
//! Firmado: CAZU

use crate::intercambio::{self as inter, Archivo, Estado, Partida};
use crate::juegos::{self, JuegoLocal};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// El mismo juego en la biblioteca del PC.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Enlace {
    pub id: String,
    pub nombre: String,
    /// Poner las partidas al día solo, antes y después de jugar.
    #[serde(default)]
    pub auto: bool,
    /// partida → firmas (celular, PC) de la última vez que quedaron iguales.
    #[serde(default)]
    pub base: HashMap<String, (String, String)>,
    /// Diferencias de versión que el usuario ya aceptó (si cambian, se vuelve a preguntar).
    #[serde(default)]
    pub acepta: Vec<String>,
}

/// Cómo llegar al PC (lo guarda la página al emparejar).
#[derive(Deserialize, Clone)]
pub struct Pc {
    pub base: String,
    pub llave: String,
}

static CANCELAR: AtomicBool = AtomicBool::new(false);
static OCUPADO: AtomicBool = AtomicBool::new(false);
const CANCELADO: &str = "Cancelado. Lo que ya pasó se guarda: si lo pides otra vez, sigue donde quedó.";

struct Turno;
impl Turno {
    fn tomar() -> Result<Self, String> {
        if OCUPADO.swap(true, Ordering::SeqCst) {
            return Err("Ya se está pasando un juego. Espera a que termine.".into());
        }
        CANCELAR.store(false, Ordering::SeqCst);
        Ok(Self)
    }
}
impl Drop for Turno {
    fn drop(&mut self) {
        // Si no, lo que se mire después (las partidas) seguiría saliendo «Cancelado».
        CANCELAR.store(false, Ordering::SeqCst);
        OCUPADO.store(false, Ordering::SeqCst);
    }
}

#[tauri::command]
pub fn transferencia_cancelar() {
    CANCELAR.store(true, Ordering::SeqCst);
}

/* ---------- hablar con el PC ---------- */

static CLIENTE: LazyLock<reqwest::Client> =
    LazyLock::new(|| reqwest::Client::builder().no_proxy().connect_timeout(Duration::from_secs(6)).read_timeout(Duration::from_secs(20)).tcp_nodelay(true).build().unwrap_or_default());

/// Para órdenes que el PC tarda en contestar (aceptar un juego allí, terminar de guardarlo): sin
/// el corte de 20 s sin noticias, que contaba también la espera de la respuesta.
static CON_PACIENCIA: LazyLock<reqwest::Client> =
    LazyLock::new(|| reqwest::Client::builder().no_proxy().connect_timeout(Duration::from_secs(6)).tcp_nodelay(true).build().unwrap_or_default());

/// Error que se arregla reintentando (Wi-Fi) o no (el PC dijo que no).
enum Fallo {
    Red(String),
    Fijo(String),
}
impl From<Fallo> for String {
    fn from(f: Fallo) -> String {
        match f {
            Fallo::Red(_) => "Se perdió la conexión con el PC. Revisa el Wi-Fi y pídelo otra vez: sigue donde quedó.".into(),
            Fallo::Fijo(e) => e,
        }
    }
}
fn red(e: reqwest::Error) -> Fallo {
    Fallo::Red(e.to_string())
}

fn url(pc: &Pc, ruta: &[&str], q: &[(&str, &str)]) -> Result<reqwest::Url, Fallo> {
    let mut u = reqwest::Url::parse(&pc.base).map_err(|_| Fallo::Fijo("La dirección del PC no es válida".into()))?;
    u.path_segments_mut().map_err(|_| Fallo::Fijo("La dirección del PC no es válida".into()))?.clear().extend(ruta);
    if !q.is_empty() {
        u.query_pairs_mut().extend_pairs(q);
    }
    Ok(u)
}

async fn respuesta(r: reqwest::Response) -> Result<Value, Fallo> {
    let codigo = r.status();
    let v: Value = serde_json::from_slice(&r.bytes().await.map_err(red)?).unwrap_or(Value::Null);
    if let Some(e) = v["error"].as_str() {
        return Err(Fallo::Fijo(e.into()));
    }
    if codigo == 404 || codigo == 405 || codigo == 403 {
        return Err(Fallo::Fijo("El REX del PC es más viejo que el del celular. Actualízalo para pasar juegos y partidas.".into()));
    }
    if !codigo.is_success() {
        return Err(Fallo::Red(format!("El PC respondió {codigo}")));
    }
    Ok(v["ok"].clone())
}

async fn llamar(pc: &Pc, cmd: &str, args: Value, segundos: u64) -> Result<Value, Fallo> {
    let r = CON_PACIENCIA
        .post(url(pc, &["api", "llamar", cmd], &[])?)
        .bearer_auth(&pc.llave)
        .header("content-type", "application/json")
        .timeout(Duration::from_secs(segundos))
        .body(args.to_string())
        .send()
        .await
        .map_err(red)?;
    let r = respuesta(r).await;
    // Un PC viejo contesta «Eso no se puede pedir» a los comandos que no conoce.
    match r {
        Err(Fallo::Fijo(e)) if e.starts_with("Eso no se puede pedir") => Err(Fallo::Fijo("El REX del PC es más viejo que el del celular. Actualízalo para pasar juegos y partidas.".into())),
        r => r,
    }
}

/// Una orden al PC, para otros módulos.
pub(crate) async fn pedir(pc: &Pc, cmd: &str, args: Value) -> Result<Value, String> {
    Ok(llamar(pc, cmd, args, 120).await?)
}
/// Manda un paquete al PC, para otros módulos.
pub(crate) async fn mandar(pc: &Pc, ruta: &[&str], q: &[(&str, &str)], b: Vec<u8>) -> Result<Value, String> {
    let x = CLIENTE.post(url(pc, ruta, q)?).bearer_auth(&pc.llave).timeout(Duration::from_secs(120)).body(b).send().await.map_err(red)?;
    Ok(respuesta(x).await?)
}

/// Repite lo que falle por el Wi-Fi, esperando cada vez un poco más (unos 45 s en total).
async fn con_reintentos<T, F, Fu>(mut f: F) -> Result<T, Fallo>
where
    F: FnMut() -> Fu,
    Fu: std::future::Future<Output = Result<T, Fallo>>,
{
    let mut espera = 1;
    loop {
        if CANCELAR.load(Ordering::SeqCst) {
            return Err(Fallo::Fijo(CANCELADO.into()));
        }
        match f().await {
            Err(Fallo::Red(e)) if espera > 16 => return Err(Fallo::Red(e)),
            Err(Fallo::Red(_)) => tokio::time::sleep(Duration::from_secs(espera)).await,
            r => return r,
        }
        espera *= 2;
    }
}

/// Reparte los archivos entre varias conexiones (muchos juegos traen miles de archivos chicos).
async fn en_paralelo<F, Fu>(lista: Vec<Archivo>, f: F) -> Result<(), String>
where
    F: Fn(Archivo) -> Fu + Clone + Send + Sync + 'static,
    Fu: std::future::Future<Output = Result<(), Fallo>> + Send,
{
    let cola = Arc::new(Mutex::new(VecDeque::from(lista)));
    let parar = Arc::new(AtomicBool::new(false));
    let mut tareas = vec![];
    for _ in 0..4 {
        let (cola, f, parar) = (cola.clone(), f.clone(), parar.clone());
        tareas.push(tauri::async_runtime::spawn(async move {
            while !parar.load(Ordering::SeqCst) {
                let Some(a) = cola.lock().unwrap().pop_front() else { break };
                if let Err(e) = con_reintentos(|| f(a.clone())).await {
                    parar.store(true, Ordering::SeqCst);
                    return Err(String::from(e));
                }
            }
            Ok(())
        }));
    }
    let mut r = Ok(());
    for t in tareas {
        let x = t.await.map_err(|e| e.to_string())?;
        if r.is_ok() {
            r = x;
        }
    }
    r
}

/* ---------- contarle el avance al PC ---------- */

/// Solo el celular sabe cómo va un envío: se lo cuenta al PC (`inter_pase`) para que lo dibuje.
/// Desde aquí y no desde la página (con la pantalla apagada la página se frena). Nunca frena ni hace
/// fallar el envío: cada aviso va en una tarea suelta y nunca hay dos a la vez.
struct Canal {
    pc: Pc,
    id: String,
    sentido: &'static str,
    nombre: String,
    hechos: Arc<AtomicU64>,
    total: u64,
    /// El PC no entiende el aviso (REX viejo): no se insiste en este envío.
    mudo: AtomicBool,
    turno: Arc<tokio::sync::Mutex<()>>,
    ultimo: AtomicU64,
}
impl Canal {
    async fn contar(&self, fase: &str) {
        if self.mudo.load(Ordering::Relaxed) {
            return;
        }
        let h = self.hechos.load(Ordering::Relaxed).min(self.total);
        let a = json!({ "id": self.id, "sentido": self.sentido, "fase": fase, "nombre": self.nombre, "hechos": h, "total": self.total });
        if let Err(Fallo::Fijo(_)) = llamar(&self.pc, "inter_pase", a, 3).await {
            self.mudo.store(true, Ordering::Relaxed);
        }
    }
    fn pasando(self: &Arc<Self>) {
        let t = ahora_ms();
        if t.saturating_sub(self.ultimo.load(Ordering::Relaxed)) < 700 {
            return;
        }
        let Ok(turno) = self.turno.clone().try_lock_owned() else { return };
        self.ultimo.store(t, Ordering::Relaxed);
        let c = self.clone();
        tauri::async_runtime::spawn(async move {
            c.contar("pasando").await;
            drop(turno);
        });
    }
}

/// Un envío que el PC está mirando. Al soltarlo se le manda el final: «error» salvo que se haya
/// llamado a `listo()`, así también vale para lo cancelado y para cada `?`.
struct Envio {
    canal: Arc<Canal>,
    fin: &'static str,
}
impl Envio {
    fn listo(mut self) {
        self.fin = "listo";
    }
}
impl Drop for Envio {
    fn drop(&mut self) {
        let (c, fin) = (self.canal.clone(), self.fin);
        tauri::async_runtime::spawn(async move {
            // Espera al «pasando» que esté en camino, para que no llegue después del final.
            let _turno = c.turno.lock().await;
            c.contar(fin).await;
        });
    }
}

fn ahora_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Avance en bytes, como mucho 5 avisos por segundo.
#[derive(Clone)]
struct Avance {
    app: AppHandle,
    hechos: Arc<AtomicU64>,
    total: u64,
    ultimo: Arc<AtomicU64>,
    canal: Option<Arc<Canal>>,
}
impl Avance {
    fn nuevo(app: &AppHandle, total: u64, hechos: u64) -> Self {
        Self { app: app.clone(), hechos: Arc::new(hechos.into()), total, ultimo: Arc::new(0.into()), canal: None }
    }
    /// Empieza a contarle este envío al PC. El final sale solo al soltar lo que devuelve.
    fn al_pc(&mut self, pc: &Pc, sentido: &'static str, nombre: &str) -> Envio {
        let canal = Arc::new(Canal {
            pc: pc.clone(),
            id: format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)),
            sentido,
            nombre: nombre.into(),
            hechos: self.hechos.clone(),
            total: self.total,
            mudo: false.into(),
            turno: Arc::new(tokio::sync::Mutex::new(())),
            ultimo: 0.into(),
        });
        canal.pasando();
        self.canal = Some(canal.clone());
        Envio { canal, fin: "error" }
    }
    fn sumar(&self, n: u64) {
        let h = self.hechos.fetch_add(n, Ordering::Relaxed) + n;
        if let Some(c) = &self.canal {
            c.pasando();
        }
        let t = ahora_ms();
        // El último trozo se avisa siempre: de ahí sale «Terminando de guardar».
        if h >= self.total || t.saturating_sub(self.ultimo.load(Ordering::Relaxed)) > 200 {
            self.ultimo.store(t, Ordering::Relaxed);
            let _ = self.app.emit("traer-avance", json!({ "hechos": h.min(self.total), "total": self.total }));
        }
    }
    fn restar(&self, n: u64) {
        self.hechos.fetch_sub(n, Ordering::Relaxed);
    }
}

fn disco(e: std::io::Error) -> Fallo {
    let t = e.to_string().to_lowercase();
    Fallo::Fijo(if t.contains("no space") || t.contains("os error 28") { "No hay espacio en el teléfono. Libera espacio y pídelo otra vez: sigue donde quedó.".into() } else { format!("No pude guardar en el teléfono: {e}") })
}

/* ---------- traer un juego del PC ---------- */

fn con_sufijo(p: &Path, s: &str) -> PathBuf {
    let mut n = p.file_name().unwrap_or_default().to_os_string();
    n.push(s);
    p.with_file_name(n)
}

async fn bajar(pc: &Pc, id: &str, a: &Archivo, destino: &Path, av: &Avance) -> Result<(), Fallo> {
    let p = destino.join(&a.r);
    let parte = con_sufijo(&p, ".parte");
    fs::create_dir_all(p.parent().unwrap_or(destino)).map_err(disco)?;
    let mut tengo = fs::metadata(&parte).map(|m| m.len()).unwrap_or(0);
    // La fecha de lo que quedó a medias es la del archivo del PC: si allí cambió (una traducción
    // nueva), se empieza de cero en vez de pegar dos versiones.
    if tengo > a.b || !fs::metadata(&parte).is_ok_and(|m| inter::ms(&m).abs_diff(a.m) < 2000) {
        tengo = 0;
    }
    let mut ped = CLIENTE.get(url(pc, &["api", "juego", id, "archivo"], &[("r", &a.r)])?).bearer_auth(&pc.llave);
    if tengo > 0 && tengo < a.b {
        ped = ped.header("range", format!("bytes={tengo}-"));
    }
    let mut r = ped.send().await.map_err(red)?;
    if !r.status().is_success() {
        return Err(match respuesta(r).await {
            Err(e) => e,
            Ok(_) => Fallo::Red("respuesta rara".into()),
        });
    }
    let sigue = r.status() == 206;
    let mut f = fs::OpenOptions::new().create(true).write(true).append(sigue).truncate(!sigue).open(&parte).map_err(disco)?;
    let mut van = if sigue { tengo } else { 0 };
    av.sumar(van);
    let resultado = loop {
        if CANCELAR.load(Ordering::SeqCst) {
            break Err(Fallo::Fijo(CANCELADO.into()));
        }
        match r.chunk().await {
            Ok(Some(c)) => {
                if let Err(e) = f.write_all(&c) {
                    break Err(disco(e));
                }
                van += c.len() as u64;
                av.sumar(c.len() as u64);
            }
            Ok(None) if van == a.b => break Ok(()),
            Ok(None) if van > a.b => {
                // El archivo cambió en el PC mientras se copiaba.
                let _ = fs::remove_file(&parte);
                break Err(Fallo::Fijo(format!("«{}» cambió en el PC mientras se copiaba. Pídelo otra vez.", a.r)));
            }
            Ok(None) => break Err(Fallo::Red("se cortó".into())),
            Err(e) => break Err(red(e)),
        }
    };
    drop(f);
    if let Err(e) = resultado {
        inter::poner_fecha(&parte, a.m);
        av.restar(van);
        return Err(e);
    }
    inter::poner_fecha(&parte, a.m);
    fs::rename(&parte, &p).map_err(disco)
}

fn igual_en_disco(p: &Path, a: &Archivo) -> bool {
    // Android guarda la fecha con menos detalle en algunas tarjetas: 2 s de margen.
    fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() == a.b && inter::ms(&m).abs_diff(a.m) < 2000)
}

/// Copia al teléfono un juego de la biblioteca del PC. Si ya estaba (`local`), trae solo lo que cambió
/// (por ejemplo, la traducción que se puso en el PC) y no toca las partidas.
#[tauri::command]
pub async fn juego_traer(app: AppHandle, estado: tauri::State<'_, juegos::Abierto>, pc: Pc, id: String, local: Option<String>) -> Result<JuegoLocal, String> {
    let _t = Turno::tomar()?;
    let info = con_reintentos(|| llamar(&pc, "inter_info", json!({ "id": id }), 60)).await?;
    let lista: Vec<Archivo> = serde_json::from_value(info["archivos"].clone()).map_err(|_| "El PC mandó una lista que no entiendo".to_string())?;
    if let Some(m) = lista.iter().find(|a| !inter::ruta_ok(&a.r)) {
        return Err(format!("El PC mandó una ruta no válida: {}", m.r));
    }
    let nombre = info["nombre"].as_str().unwrap_or("Juego").to_string();
    let dir = juegos::dir_juegos(&app)?;
    let anterior = local.as_deref().map(|l| juegos::leer_meta(&dir, l)).transpose()?;
    if anterior.as_ref().is_some_and(|j| j.motor == "renpy") {
        return Err("Los juegos Ren'Py se transforman al llegar: para actualizarlo, bórralo del teléfono y envíalo otra vez.".into());
    }
    // Mientras llega vive en «trayendo_<id del PC>»: si se corta, la próxima vez sigue desde ahí.
    let clave: String = id.chars().filter(char::is_ascii_alphanumeric).collect();
    let destino = anterior.as_ref().map(|j| PathBuf::from(&j.carpeta)).unwrap_or_else(|| dir.join(format!("trayendo_{clave}")));
    fs::create_dir_all(&destino).map_err(|e| e.to_string())?;
    let total: u64 = lista.iter().map(|a| a.b).sum();
    let todos = lista.clone();
    let faltan: Vec<Archivo> = lista.into_iter().filter(|a| !igual_en_disco(&destino.join(&a.r), a)).collect();
    let mut av = Avance::nuevo(&app, total, total - faltan.iter().map(|a| a.b).sum::<u64>());
    let cambio = !faltan.is_empty();
    let envio = cambio.then(|| av.al_pc(&pc, "al-celular", &nombre));
    {
        let (pc, id, destino, av) = (pc.clone(), id.clone(), destino.clone(), av.clone());
        en_paralelo(faltan, move |a| {
            let (pc, id, destino, av) = (pc.clone(), id.clone(), destino.clone(), av.clone());
            async move { bajar(&pc, &id, &a, &destino, &av).await }
        })
        .await?;
    }
    if let Some(mut j) = anterior {
        if cambio {
            crate::carpeta::reponer_ajustes(Path::new(&j.web));
            *estado.0.lock().unwrap() = None;
            if let Ok(p) = crate::rgss::cache_juego(&app, &j.id) {
                let _ = fs::remove_file(p);
            }
        }
        j.bytes = juegos::tam_carpeta(&destino);
        let base = j.pc.take().filter(|e| e.id == id);
        j.pc = Some(base.unwrap_or(Enlace { id, nombre, auto: true, base: HashMap::new(), acepta: vec![] }));
        juegos::escribir_meta(&dir, &j)?;
        envio.map(Envio::listo);
        return Ok(j);
    }
    // Restos de otro intento (el juego cambió en el PC entre medias).
    let sobran: Vec<String> = inter::listar_juego(&destino, "", "").into_iter().map(|a| a.r).filter(|r| !todos.iter().any(|a| a.r == *r)).collect();
    for r in sobran {
        let _ = fs::remove_file(destino.join(r));
    }
    let (motor, web) = juegos::detectar(&destino)?;
    let nuevo = format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0));
    let fin = dir.join(&nuevo);
    let web = fin.join(web.strip_prefix(&destino).unwrap_or(Path::new("")));
    fs::rename(&destino, &fin).map_err(|e| e.to_string())?;
    let j = JuegoLocal {
        id: nuevo,
        nombre: nombre.clone(),
        motor,
        carpeta: fin.to_string_lossy().into(),
        web: web.to_string_lossy().trim_end_matches('/').into(),
        bytes: total,
        agregado: juegos::ahora(),
        pc: Some(Enlace { id, nombre, auto: true, base: HashMap::new(), acepta: vec![] }),
        ..Default::default()
    };
    juegos::escribir_meta(&dir, &j)?;
    envio.map(Envio::listo);
    Ok(j)
}

/* ---------- llevar un juego al PC ---------- */

const TROZO: usize = 4 << 20;

async fn subir(pc: &Pc, token: &str, raiz: &Path, a: &Archivo, av: &Avance) -> Result<(), Fallo> {
    let mut f = fs::File::open(raiz.join(&a.r)).map_err(|e| Fallo::Fijo(format!("No pude leer {}: {e}", a.r)))?;
    let (mut desde, total, m) = (0u64, a.b.to_string(), a.m.to_string());
    let r = loop {
        if CANCELAR.load(Ordering::SeqCst) {
            break Err(Fallo::Fijo(CANCELADO.into()));
        }
        let mut b = Vec::with_capacity(TROZO.min(a.b as usize));
        if let Err(e) = f.seek(SeekFrom::Start(desde)).and_then(|_| (&mut f).take(TROZO as u64).read_to_end(&mut b)) {
            break Err(Fallo::Fijo(e.to_string()));
        }
        let n = b.len() as u64;
        if n == 0 && a.b > 0 {
            break Err(Fallo::Fijo(format!("«{}» cambió mientras se enviaba. Prueba otra vez.", a.r)));
        }
        let d = desde.to_string();
        let u = match url(pc, &["api", "recibir", token], &[("r", &a.r), ("desde", &d), ("total", &total), ("m", &m)]) {
            Ok(u) => u,
            Err(e) => break Err(e),
        };
        let r = match CLIENTE.post(u).bearer_auth(&pc.llave).body(b).send().await {
            Ok(r) => respuesta(r).await,
            Err(e) => Err(red(e)),
        };
        match r {
            Ok(_) => {}
            // No cuadra lo que tiene el PC con lo que creemos: ese archivo empieza de nuevo.
            Err(Fallo::Fijo(e)) if e == "SIGUE_DESDE_CERO" => break Err(Fallo::Red(e)),
            Err(e) => break Err(e),
        }
        desde += n;
        av.sumar(n);
        if desde >= a.b {
            break Ok(());
        }
    };
    if r.is_err() {
        av.restar(desde);
    }
    r
}

/// Manda una carpeta al PC (allí se pregunta antes). `motor` = "apk" guarda el .apk tal cual.
pub async fn llevar_carpeta(app: &AppHandle, pc: &Pc, raiz: &Path, nombre: &str, motor: &str, lista: Vec<Archivo>) -> Result<Value, String> {
    let _t = Turno::tomar()?;
    let total: u64 = lista.iter().map(|a| a.b).sum();
    let _ = app.emit("traer-avance", json!({ "hechos": 0, "total": total, "espera": true }));
    let r = llamar(pc, "inter_recibir_pedir", json!({ "nombre": nombre, "motor": motor, "bytes": total, "archivos": lista.len() }), 100).await?;
    let token = r["token"].as_str().ok_or("El PC no contestó bien")?.to_string();
    let tengo: Vec<Archivo> = serde_json::from_value(r["tengo"].clone()).unwrap_or_default();
    let tengo: HashMap<String, (u64, u64)> = tengo.into_iter().map(|a| (a.r, (a.b, a.m))).collect();
    let faltan: Vec<Archivo> = lista.into_iter().filter(|a| !tengo.get(&a.r).is_some_and(|(b, m)| *b == a.b && m.abs_diff(a.m) < 2000)).collect();
    let mut av = Avance::nuevo(app, total, total - faltan.iter().map(|a| a.b).sum::<u64>());
    let envio = (!faltan.is_empty()).then(|| av.al_pc(pc, "al-pc", nombre));
    {
        let (pc, token, raiz) = (pc.clone(), token.clone(), raiz.to_path_buf());
        en_paralelo(faltan, move |a| {
            let (pc, token, raiz, av) = (pc.clone(), token.clone(), raiz.clone(), av.clone());
            async move { subir(&pc, &token, &raiz, &a, &av).await }
        })
        .await?;
    }
    let r = llamar(pc, "inter_recibir_fin", json!({ "token": token }), 300).await?;
    envio.map(Envio::listo);
    Ok(r)
}

/// Copia al PC un juego del teléfono y lo deja enlazado para pasar partidas.
#[tauri::command]
pub async fn juego_llevar(app: AppHandle, pc: Pc, id: String) -> Result<Value, String> {
    let dir = juegos::dir_juegos(&app)?;
    let j = juegos::leer_meta(&dir, &id)?;
    let raiz = PathBuf::from(&j.carpeta);
    let web = Path::new(&j.web).strip_prefix(&raiz).map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
    let (r2, m2) = (raiz.clone(), j.motor.clone());
    let lista = tauri::async_runtime::spawn_blocking(move || inter::listar_juego(&r2, &m2, &web)).await.map_err(|e| e.to_string())?;
    if lista.is_empty() {
        return Err("La carpeta del juego está vacía".into());
    }
    let r = llevar_carpeta(&app, &pc, &raiz, &j.nombre, &j.motor, lista).await?;
    // Se vuelve a leer: pudo cambiar (nombre, portada) mientras se enviaba.
    let mut j = juegos::leer_meta(&dir, &id)?;
    j.pc = Some(Enlace { id: r["id"].as_str().unwrap_or("").into(), nombre: r["nombre"].as_str().unwrap_or("").into(), auto: true, base: HashMap::new(), acepta: vec![] });
    juegos::escribir_meta(&dir, &j)?;
    Ok(r)
}

/// Une (o separa, con `pc_id` vacío) un juego del teléfono con uno del PC, o cambia «al día solo».
#[tauri::command]
pub fn juego_enlazar(app: AppHandle, id: String, pc_id: Option<String>, nombre: Option<String>, auto: Option<bool>) -> Result<JuegoLocal, String> {
    enlazar_en(&datos(&app)?, &id, pc_id, nombre, auto)
}

fn datos(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

pub(crate) fn enlazar_en(datos: &Path, id: &str, pc_id: Option<String>, nombre: Option<String>, auto: Option<bool>) -> Result<JuegoLocal, String> {
    let dir = datos.join("juegos");
    let mut j = juegos::leer_meta(&dir, id)?;
    // Separar o apagar queda dicho: REX no vuelve a unirlo solo. Unirlo a mano lo olvida.
    if pc_id.as_deref() == Some("") || auto == Some(false) {
        j.no_unir = true;
    } else if pc_id.is_some() || auto == Some(true) {
        j.no_unir = false;
    }
    if let Some(p) = pc_id {
        // `auto` empieza apagado al unir a mano: la primera vez se ve qué va a cambiar.
        j.pc = (!p.is_empty()).then(|| Enlace { id: p, nombre: nombre.unwrap_or_default(), auto: false, base: HashMap::new(), acepta: vec![] });
    }
    if let (Some(a), Some(e)) = (auto, j.pc.as_mut()) {
        e.auto = a;
    }
    juegos::escribir_meta(&dir, &j)?;
    Ok(j)
}

/* ---------- partidas ---------- */

#[derive(Serialize)]
pub struct Fila {
    r: String,
    estado: Estado,
    cel: Option<u64>,
    pc: Option<u64>,
}

struct Lados {
    cel: HashMap<String, Partida>,
    pc: HashMap<String, Partida>,
    abierto: bool,
    /// En qué no coinciden las dos copias del juego y el usuario aún no aceptó.
    distinto: Vec<String>,
    global_pc: Option<String>,
}

async fn mirar(datos: &Path, pc: &Pc, j: &JuegoLocal) -> Result<(Lados, Vec<Fila>), String> {
    let e = j.pc.as_ref().ok_or("Primero une este juego con el del PC")?;
    let v = con_reintentos(|| llamar(pc, "inter_partidas", json!({ "id": e.id }), 60)).await?;
    if v["motor"].as_str() != Some(j.motor.as_str()) {
        return Err(format!("«{}» del PC es de otro motor: esas partidas no sirven aquí. Une este juego con el correcto.", e.nombre));
    }
    let lado = |l: Vec<Partida>| l.into_iter().map(|p| (p.r.clone(), p)).collect::<HashMap<_, _>>();
    let remotas: Vec<Partida> = serde_json::from_value(v["partidas"].clone()).map_err(|_| "El PC mandó una lista que no entiendo".to_string())?;
    let alla: inter::Huella = serde_json::from_value(v["huella"].clone()).unwrap_or_default();
    let l = Lados {
        distinto: vec![],
        cel: lado(partidas_de(datos, Path::new(&j.web), &j.motor)),
        // Windows no distingue mayúsculas; aquí sí: se usa el nombre tal como viene.
        pc: lado(remotas.into_iter().filter(|p| inter::es_partida(&j.motor, &p.r)).collect()),
        abierto: v["abierto"].as_bool().unwrap_or(false),
        global_pc: v["global"].as_str().filter(|r| inter::es_global(r)).map(String::from),
    };
    let mut nombres: Vec<&String> = l.cel.keys().chain(l.pc.keys()).collect();
    nombres.sort();
    nombres.dedup();
    let filas: Vec<Fila> = nombres
        .into_iter()
        .map(|r| {
            let (c, p) = (l.cel.get(r), l.pc.get(r));
            Fila { r: r.clone(), estado: inter::comparar(c.map(|x| x.h.as_str()), p.map(|x| x.h.as_str()), e.base.get(r)), cel: c.map(|x| x.m), pc: p.map(|x| x.m) }
        })
        .collect();
    let mut l = l;
    // Mirar la versión del juego lee sus datos: solo hace falta si hay algo que pasar.
    if filas.iter().any(|f| f.estado != Estado::Igual) {
        let d = inter::diferencias(&inter::huella(Path::new(&j.carpeta), Path::new(&j.web), &j.motor), &alla);
        if d != e.acepta {
            l.distinto = d;
        }
    }
    Ok((l, filas))
}

/// Las partidas del teléfono. Un archivo con el mismo tamaño y fecha no se vuelve a leer.
fn partidas_de(datos: &Path, web: &Path, motor: &str) -> Vec<Partida> {
    let guardado = datos.join("al_dia_firmas.json");
    let mut firmas: HashMap<String, (u64, u64, String)> = fs::read(&guardado).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let mut cambio = false;
    let r = inter::partidas_con(web, motor, &mut |p, m| {
        let (clave, largo, ms) = (p.to_string_lossy().into_owned(), m.len(), inter::ms(m));
        if let Some(x) = firmas.get(&clave).filter(|x| x.0 == largo && x.1 == ms) {
            return Some((x.2.clone(), largo));
        }
        let b = fs::read(p).ok()?;
        let h = inter::firma(&b);
        firmas.insert(clave, (largo, ms, h.clone()));
        cambio = true;
        Some((h, b.len() as u64))
    });
    if cambio {
        let _ = rex_ps1::partidas::escribir(&guardado, &serde_json::to_vec(&firmas).unwrap_or_default());
    }
    r
}

/// Qué pasaría al poner las partidas al día (no cambia nada).
#[tauri::command]
pub async fn partidas_comparar(app: AppHandle, pc: Pc, id: String) -> Result<Value, String> {
    let d = datos(&app)?;
    let j = juegos::leer_meta(&d.join("juegos"), &id)?;
    let (l, filas) = mirar(&d, &pc, &j).await?;
    Ok(json!({ "abierto": l.abierto, "filas": filas, "distinto": l.distinto }))
}

async fn leer_del_pc(pc: &Pc, id: &str, r: &str) -> Result<Vec<u8>, Fallo> {
    let x = CLIENTE.get(url(pc, &["api", "partida", id], &[("r", r)])?).bearer_auth(&pc.llave).timeout(Duration::from_secs(120)).send().await.map_err(red)?;
    if !x.status().is_success() {
        return Err(respuesta(x).await.err().unwrap_or(Fallo::Fijo("El PC no mandó la partida".into())));
    }
    Ok(x.bytes().await.map_err(red)?.to_vec())
}

async fn poner_en_pc(pc: &Pc, id: &str, r: &str, m: u64, espera: &str, b: Vec<u8>) -> Result<String, Fallo> {
    let m = m.to_string();
    let x = CLIENTE.post(url(pc, &["api", "partida", id], &[("r", r), ("m", &m), ("espera", espera)])?).bearer_auth(&pc.llave).timeout(Duration::from_secs(120)).body(b).send().await.map_err(red)?;
    Ok(respuesta(x).await?.as_str().unwrap_or("").to_string())
}

/// Pone al día las partidas. `solo`: "traer" (del PC), "llevar" (al PC) o nada (las dos).
/// `choque`: qué hacer si la misma partida avanzó en los dos: "pc", "celular", "nueva" o nada (se deja y se avisa).
#[tauri::command]
pub async fn partidas_al_dia(app: AppHandle, pc: Pc, id: String, solo: Option<String>, choque: Option<String>, versiones: Option<bool>) -> Result<Value, String> {
    let d = datos(&app)?;
    if !OCUPADO.load(Ordering::SeqCst) {
        CANCELAR.store(false, Ordering::SeqCst);
    }
    let _t = crate::al_dia::esperar_turno(&d).await;
    al_dia_en(&d, &pc, &id, solo, choque, versiones, &|| crate::al_dia::ocupado(&app)).await
}

/// `ocupado` = hay un juego abierto en el teléfono: se mira antes de cada escritura aquí.
pub(crate) async fn al_dia_en(datos: &Path, pc: &Pc, id: &str, solo: Option<String>, choque: Option<String>, versiones: Option<bool>, ocupado: &(dyn Fn() -> bool + Sync)) -> Result<Value, String> {
    let dir = datos.join("juegos");
    let j = juegos::leer_meta(&dir, id)?;
    let (l, filas) = mirar(datos, pc, &j).await?;
    // Con el juego abierto en el PC puede estar a medio guardar: ni se lee ni se escribe.
    if l.abierto {
        return Ok(json!({ "traidas": 0, "llevadas": 0, "choques": [], "abierto": true }));
    }
    // Copias de versiones distintas: no se toca nada hasta que el usuario lo acepte.
    let hay_que_pasar = filas.iter().any(|f| f.estado != Estado::Igual);
    if !l.distinto.is_empty() && hay_que_pasar && versiones != Some(true) {
        return Ok(json!({ "traidas": 0, "llevadas": 0, "choques": [], "abierto": false, "distinto": l.distinto, "cel": filas.iter().filter_map(|f| f.cel).max(), "pc": filas.iter().filter_map(|f| f.pc).max() }));
    }
    let web = PathBuf::from(&j.web);
    let e = j.pc.clone().ok_or("Primero une este juego con el del PC")?;
    let mut base = e.base.clone();
    let (mut traer, mut llevar, mut choques) = (vec![], vec![], vec![]);
    for f in &filas {
        let estado = match (f.estado, choque.as_deref()) {
            (Estado::Choque, Some("pc")) => Estado::Traer,
            (Estado::Choque, Some("celular")) => Estado::Llevar,
            (Estado::Choque, Some("nueva")) => if f.pc >= f.cel { Estado::Traer } else { Estado::Llevar },
            (x, _) => x,
        };
        match estado {
            Estado::Traer if solo.as_deref() != Some("llevar") => traer.push(f.r.clone()),
            Estado::Llevar if solo.as_deref() != Some("traer") => llevar.push(f.r.clone()),
            Estado::Choque => choques.push(f.r.clone()),
            Estado::Igual => {
                base.insert(f.r.clone(), (l.cel[&f.r].h.clone(), l.pc[&f.r].h.clone()));
            }
            _ => {}
        }
    }
    let (mut traidas, mut llevadas) = (vec![], vec![]);
    let resultado: Result<(), String> = async {
        for r in &traer {
            let p = &l.pc[r];
            let b = con_reintentos(|| leer_del_pc(pc, &e.id, r)).await?;
            if ocupado() || !sigue_igual(&web.join(r), l.cel.get(r).map(|x| x.h.as_str())) {
                continue;
            }
            // EasyRPG y Ren'Py guardan dentro del navegador y al entrar gana la fecha más nueva (rex-partidas.js): si la
            // del PC es de antes (se eligió esa, o los relojes no van iguales), volvería la del teléfono y pisaría la del PC.
            let fecha = fecha_al_traer(p.m, l.cel.get(r).map(|x| x.m));
            let h = inter::poner_partida(&web, &j.motor, r, &b, fecha)?;
            base.insert(r.clone(), (h, inter::firma(&b)));
            traidas.push(r.clone());
        }
        for r in &llevar {
            let p = &l.cel[r];
            let b = fs::read(web.join(r)).map_err(|e| e.to_string())?;
            // Vacía no reemplaza nada.
            if b.is_empty() {
                continue;
            }
            let antes = l.pc.get(r).map_or("-", |x| x.h.as_str());
            let h = con_reintentos(|| poner_en_pc(pc, &e.id, r, p.m, antes, b.clone())).await?;
            base.insert(r.clone(), (inter::firma(&b), h));
            llevadas.push(r.clone());
        }
        indice_mv(pc, &e.id, &j, &web, &l, &traidas, &llevadas, ocupado).await
    }
    .await;
    // Aunque algo falle a mitad, lo que ya quedó igual se recuerda.
    let mut j = juegos::leer_meta(&dir, id)?;
    if let Some(x) = j.pc.as_mut().filter(|x| x.id == e.id) {
        x.base = base;
        if !l.distinto.is_empty() && versiones == Some(true) {
            x.acepta = l.distinto.clone();
        }
        juegos::escribir_meta(&dir, &j)?;
    }
    resultado?;
    let fecha = |lado: &HashMap<String, Partida>| choques.iter().filter_map(|r| lado.get(r).map(|p| p.m)).max();
    Ok(json!({ "traidas": traidas.len(), "llevadas": llevadas.len(), "choques": choques, "abierto": false, "cel": fecha(&l.cel), "pc": fecha(&l.pc) }))
}

/// La fecha con la que queda aquí una partida del PC: siempre más nueva que la que reemplaza.
fn fecha_al_traer(pc: u64, habia: Option<u64>) -> u64 {
    pc.max(habia.map_or(0, |m| m + 3000))
}

/// ¿El archivo sigue como cuando se comparó (`None` = no estaba)?
fn sigue_igual(p: &Path, antes: Option<&str>) -> bool {
    match (fs::read(p), antes) {
        (Ok(b), Some(h)) => inter::firma(&b) == h,
        (Err(e), None) => e.kind() == std::io::ErrorKind::NotFound,
        _ => false,
    }
}

/// MV/MZ no muestran una partida si no está en su índice (global.*): se copia la casilla de cada una.
#[allow(clippy::too_many_arguments)]
async fn indice_mv(pc: &Pc, id: &str, j: &JuegoLocal, web: &Path, l: &Lados, traer: &[String], llevar: &[String], ocupado: &(dyn Fn() -> bool + Sync)) -> Result<(), String> {
    use crate::trucos::rpgmaker::{codificar, decodificar, Version};
    let (v, r) = match j.motor.as_str() {
        "rpgmaker-mv" => (Version::Mv, "save/global.rpgsave"),
        "rpgmaker-mz" => (Version::Mz, "save/global.rmmzsave"),
        _ => return Ok(()),
    };
    let casillas = |x: &[String]| x.iter().filter_map(|r| inter::casilla(r)).collect::<Vec<_>>();
    let (ct, cl) = (casillas(traer), casillas(llevar));
    if ct.is_empty() && cl.is_empty() {
        return Ok(());
    }
    let mio = fs::read(web.join(r)).ok();
    let del_cel = mio.as_deref().and_then(|b| decodificar(b, v).ok()).unwrap_or(json!([null]));
    let (del_pc, firma_pc) = match &l.global_pc {
        Some(g) => {
            let b = con_reintentos(|| leer_del_pc(pc, id, g)).await?;
            (decodificar(&b, v)?, inter::firma(&b))
        }
        None => (json!([null]), "-".to_string()),
    };
    if !ct.is_empty() && !ocupado() && sigue_igual(&web.join(r), mio.as_deref().map(inter::firma).as_deref()) {
        let mut n = del_cel.clone();
        inter::mezclar_global(&mut n, &del_pc, &ct);
        inter::poner_partida(web, &j.motor, r, &codificar(&n, v)?, 0)?;
    }
    if !cl.is_empty() {
        let mut n = del_pc;
        inter::mezclar_global(&mut n, &del_cel, &cl);
        let b = codificar(&n, v)?;
        con_reintentos(|| poner_en_pc(pc, id, r, 0, &firma_pc, b.clone())).await?;
    }
    Ok(())
}

/// Borra lo que quedó de un envío que no se va a terminar.
#[tauri::command]
pub fn transferencia_limpiar(app: AppHandle) -> Result<u64, String> {
    let _t = Turno::tomar()?;
    let mut n = 0;
    for e in fs::read_dir(app.path().app_data_dir().map_err(|e| e.to_string())?.join("juegos")).map_err(|e| e.to_string())?.flatten() {
        if e.file_name().to_string_lossy().starts_with("trayendo_") {
            n += juegos::tam_carpeta(&e.path());
            let _ = fs::remove_dir_all(e.path());
        }
    }
    Ok(n)
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn la_que_llega_queda_mas_nueva() {
        use super::fecha_al_traer as f;
        // rex-partidas.js da 2 s de margen: con menos, la del navegador ganaría.
        assert!(f(1_000, Some(50_000)) > 52_000);
        assert_eq!((f(90_000, Some(50_000)), f(90_000, None)), (90_000, 90_000));
    }
}
