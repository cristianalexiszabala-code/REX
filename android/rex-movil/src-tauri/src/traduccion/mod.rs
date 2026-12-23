//! Traducción de juegos con el MISMO traductor de REX para PC (en Android sin el traductor "local").
//! Proveedores, memoria, protección, revisor de calidad, glosario/contexto y el bucle de lotes
//! se comparten con src-tauri/src/traduccion/ (#[path]): un arreglo allá llega aquí. · CAZU
//! 1) Saca los textos del juego.  2) Busca cada uno en la memoria de traducción.
//! 3) Envía los que faltan por lotes, valida LÍNEA POR LÍNEA y guarda las buenas al instante.
//! 4) Reintenta solo las que fallan (máx. 2 veces, luego una por una).
//! 5) "Aplicar" escribe el juego con copia de seguridad; "Deshacer" la restaura.

#[path = "../../../../../src-tauri/src/traduccion/ajuste.rs"]
mod ajuste;
#[path = "../../../../../src-tauri/src/traduccion/calidad.rs"]
pub mod calidad;
#[path = "../../../../../src-tauri/src/traduccion/filtro.rs"]
pub mod filtro;
#[path = "../../../../../src-tauri/src/traduccion/lotes.rs"]
mod lotes;
#[path = "../../../../../src-tauri/src/traduccion/kag.rs"]
pub mod kag;
#[path = "../../../../../src-tauri/src/traduccion/xp3.rs"]
pub mod xp3;
#[path = "../../../../../src-tauri/src/traduccion/novelas.rs"]
#[allow(dead_code)]
pub mod novelas;
#[path = "../../../../../src-tauri/src/traduccion/alicesoft.rs"]
#[allow(dead_code)]
pub mod alicesoft;
#[path = "../../../../../src-tauri/src/traduccion/alicesoft_fuente.rs"]
#[allow(dead_code)]
mod alicesoft_fuente;
#[path = "../../../../../src-tauri/src/traduccion/memoria.rs"]
pub mod memoria;
#[path = "../../../../../src-tauri/src/traduccion/pistas.rs"]
pub mod pistas;
#[path = "../../../../../src-tauri/src/traduccion/proteccion.rs"]
pub mod proteccion;
#[path = "../../../../../src-tauri/src/traduccion/proveedores.rs"]
pub mod proveedores;
#[path = "../../../../../src-tauri/src/traduccion/rpgviejo.rs"]
#[allow(dead_code)]
pub mod rpgviejo;
#[path = "../../../../../src-tauri/src/traduccion/rpgmaker.rs"]
pub mod rpgmaker;
pub mod tyrano;

use memoria::Memoria;
use proveedores::Config;
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex as StdMutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

/// Escritura segura de archivos del juego: escribe «<nombre>.rex-tmp» y luego lo renombra encima.
/// Si REX se cierra o se va la luz a mitad, el archivo original queda entero.
pub(crate) fn escribir_seguro(destino: &Path, datos: impl AsRef<[u8]>) -> std::io::Result<()> {
    let mut nombre = destino.file_name().unwrap_or_default().to_os_string();
    nombre.push(".rex-tmp");
    let tmp = destino.with_file_name(nombre);
    fs::write(&tmp, datos)?;
    fs::rename(&tmp, destino).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Igual que `escribir_seguro`, pero con un mensaje que dice la causa real si falla.
pub(crate) fn escribir_juego(destino: &Path, datos: impl AsRef<[u8]>) -> Result<(), String> {
    escribir_seguro(destino, datos).map_err(|e| format!("No pude escribir {}: {}", destino.display(), por_que(&e)))
}

/// Explica en palabras simples por qué no se dejó escribir.
pub(crate) fn por_que(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::StorageFull => format!("el teléfono está lleno ({e})."),
        _ => e.to_string(),
    }
}

/// Un juego que REX sabe traducir en el teléfono (los mismos módulos del PC).
enum Juego {
    /// RPG Maker MV/MZ o TyranoBuilder: la carpeta de datos.
    Datos(PathBuf),
    /// AliceSoft System 4: el .ain y sus fuentes.
    Alice(alicesoft::Juego),
    /// RPG Maker XP, VX, VX Ace, 2000 y 2003.
    Viejo(rpgviejo::Juego),
    /// Kirikiri: la traducción va en un patch.xp3, sin tocar el juego.
    Novela(novelas::Juego),
}

fn juego_de(carpeta: &str) -> Result<Juego, String> {
    let c = Path::new(carpeta);
    if let Some(d) = rpgmaker::carpeta_data(c).or_else(|| tyrano::carpeta_scenario(c)) {
        return Ok(Juego::Datos(d));
    }
    if let Some(j) = alicesoft::detectar(c) {
        return Ok(Juego::Alice(j));
    }
    if let Some(j) = rpgviejo::detectar(c) {
        return Ok(Juego::Viejo(j));
    }
    if let Some(p) = rpgviejo::empaquetado(c) {
        return Err(format!("Este juego trae sus textos empaquetados en «{p}» y REX no puede sacarlos en el teléfono. Tradúcelo en el PC y pásalo con «Enviar al teléfono»."));
    }
    match novelas::detectar(c) {
        Some(j @ novelas::Juego::Kirikiri(_)) => Ok(Juego::Novela(j)),
        _ => Err("En el teléfono REX traduce RPG Maker (MV/MZ, VX Ace, VX, XP, 2000/2003), TyranoBuilder, Kirikiri y AliceSoft. Los de Ren'Py tradúcelos en el PC y pásalos al teléfono.".into()),
    }
}

/// Todas las líneas que se pueden traducir (con repetidas).
fn lineas(j: &Juego, origen: &str) -> Result<Vec<String>, String> {
    Ok(match j {
        Juego::Datos(d) => extraer(d)?.into_iter().map(|l| l.texto).collect(),
        Juego::Alice(a) => a.textos()?.into_iter().filter(|t| alicesoft::traducible(t)).collect(),
        Juego::Viejo(v) => v.textos(origen)?,
        Juego::Novela(n) => n.textos()?,
    })
}

fn hay_respaldo(j: &Juego) -> bool {
    match j {
        Juego::Datos(d) => respaldo_de(d).is_dir(),
        Juego::Alice(a) => a.tiene_respaldo(),
        Juego::Viejo(v) => v.tiene_respaldo(),
        Juego::Novela(n) => n.traducido(),
    }
}

pub struct Control {
    pub cancelar: AtomicBool,
    pub pausa: AtomicBool,
    pub corriendo: AtomicBool,
    /// Traducción de prueba: solo los primeros N textos del juego (0 = todos).
    pub prueba: std::sync::atomic::AtomicUsize,
}
impl Default for Control {
    fn default() -> Self {
        Control {
            cancelar: AtomicBool::new(false),
            pausa: AtomicBool::new(false),
            corriendo: AtomicBool::new(false),
            prueba: Default::default(),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct Progreso {
    total: usize,
    hechas: usize,
    desde_memoria: usize,
    fallidas: usize,
    reintentos: usize,
    frases_por_segundo: f64,
    segundos_restantes: Option<u64>,
    /// Algunas líneas recién traducidas para mostrarlas en pantalla.
    muestras: Vec<(String, String)>,
    mensaje: String,
    terminado: bool,
    /// El usuario la canceló: no está completa.
    cancelado: bool,
    /// Fue una prueba con el comienzo del juego.
    prueba: bool,
}

/// "Consola" en vivo: líneas de lo que va pasando y avance de descargas.
/// Sin ventana (en las pruebas) se imprime en la terminal.
type Salida = Arc<dyn Fn(&str, serde_json::Value) + Send + Sync>;
static SALIDA: LazyLock<StdMutex<Option<Salida>>> = LazyLock::new(Default::default);

fn conectar_consola(app: &AppHandle) {
    let app = app.clone();
    *SALIDA.lock().unwrap() = Some(Arc::new(move |ev, v| {
        let _ = app.emit(ev, v);
    }));
}

pub fn consola(texto: impl Into<String>) {
    let texto = texto.into();
    match SALIDA.lock().unwrap().clone() {
        Some(f) => f("traduccion-consola", serde_json::json!({ "texto": texto })),
        None => println!("[consola] {texto}"),
    }
}

/// Avance de la descarga de un modelo (traductor sin IA).
#[cfg_attr(not(feature = "local"), allow(dead_code))]
pub fn descarga(que: &str, hechos: u64, total: Option<u64>, listo: bool) {
    if let Some(f) = SALIDA.lock().unwrap().clone() {
        f(
            "traduccion-descarga",
            serde_json::json!({ "que": que, "hechos": hechos, "total": total, "listo": listo }),
        );
    }
}

fn corto(t: &str) -> String {
    let t = t.replace('\n', " ");
    if t.chars().count() > 60 {
        format!("{}…", t.chars().take(60).collect::<String>())
    } else {
        t
    }
}

fn ruta_memoria(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("memoria_traduccion.sqlite"))
}

fn extraer(data: &Path) -> Result<Vec<rpgmaker::Linea>, String> {
    if tyrano::es_scenario(data) { tyrano::extraer(data) } else { rpgmaker::extraer(data) }
}

/// ¿Este archivo de la carpeta se traduce? (.json en RPG Maker, .ks en Tyrano)
fn es_de_texto(data: &Path, nombre: &str) -> bool {
    let n = nombre.to_lowercase();
    if tyrano::es_scenario(data) { n.ends_with(".ks") } else { n.ends_with(".json") }
}

fn sin_repetir(v: Vec<String>) -> Vec<String> {
    let mut vistos = std::collections::HashSet::new();
    v.into_iter().filter(|t| vistos.insert(t.clone())).collect()
}

#[derive(Serialize)]
pub struct Analisis {
    lineas: usize,
    unicas: usize,
    ya_traducidas: usize,
    respaldo: bool,
    muestras: Vec<String>,
}

#[tauri::command]
pub async fn traduccion_analizar(
    app: AppHandle,
    carpeta: String,
    origen: String,
    destino: String,
) -> Result<Analisis, String> {
    let mem = ruta_memoria(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let juego = juego_de(&carpeta)?;
        let todas = lineas(&juego, &origen)?;
        let total = todas.len();
        let unicas = sin_repetir(todas);
        let m = Memoria::abrir(&mem)?;
        let ya = unicas
            .iter()
            .filter(|t| m.buscar(&origen, &destino, t).is_some())
            .count();
        Ok(Analisis {
            lineas: total,
            unicas: unicas.len(),
            ya_traducidas: ya,
            respaldo: hay_respaldo(&juego),
            muestras: unicas
                .iter()
                .filter(|t| t.len() > 12)
                .take(5)
                .cloned()
                .collect(),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn traduccion_probar(
    app: AppHandle,
    cfg: Config,
    origen: String,
    destino: String,
) -> Result<String, String> {
    conectar_consola(&app);
    proveedores::probar(&cfg, &origen, &destino).await
}

#[tauri::command]
pub fn traduccion_pausar(control: tauri::State<Control>, pausa: bool) {
    control.pausa.store(pausa, Ordering::SeqCst);
}

#[tauri::command]
pub fn traduccion_cancelar(control: tauri::State<Control>) {
    control.cancelar.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub async fn traduccion_iniciar(
    app: AppHandle,
    carpeta: String,
    cfg: Config,
    origen: String,
    destino: String,
    // Traductores de respaldo, en orden, si el principal falla (igual que en el PC).
    respaldo: Option<Vec<Config>>,
    // Traducción de prueba: solo los primeros N textos.
    prueba: Option<usize>,
) -> Result<(), String> {
    let mut cfgs = vec![cfg];
    for r in respaldo.unwrap_or_default() {
        if !cfgs.iter().any(|c| c.nombre() == r.nombre()) {
            cfgs.push(r);
        }
    }
    if origen == destino {
        return Err("El idioma de origen y el de destino son el mismo".into());
    }
    let control = app.state::<Control>();
    if control.corriendo.swap(true, Ordering::SeqCst) {
        return Err("Ya hay una traducción en marcha".into());
    }
    control.cancelar.store(false, Ordering::SeqCst);
    control.pausa.store(false, Ordering::SeqCst);
    control.prueba.store(prueba.unwrap_or(0), Ordering::SeqCst);
    let app2 = app.clone();
    tauri::async_runtime::spawn(async move {
        // Pase lo que pase (incluso un fallo inesperado), "corriendo" vuelve a false.
        struct Guardia(AppHandle);
        impl Drop for Guardia {
            fn drop(&mut self) {
                self.0
                    .state::<Control>()
                    .corriendo
                    .store(false, Ordering::SeqCst);
            }
        }
        let _g = Guardia(app2.clone());
        let r = trabajar(&app2, &carpeta, &cfgs, &origen, &destino).await;
        if let Err(e) = r {
            let _ = app2.emit(
                "traduccion-progreso",
                Progreso {
                    mensaje: e,
                    terminado: true,
                    ..Default::default()
                },
            );
        }
    });
    Ok(())
}

async fn trabajar(
    app: &AppHandle,
    carpeta: &str,
    cfgs: &[Config],
    origen: &str,
    destino: &str,
) -> Result<(), String> {
    let juego = juego_de(carpeta)?;
    let mem = Memoria::abrir(&ruta_memoria(app)?)?;
    let control = app.state::<Control>();
    conectar_consola(app);
    // Glosario (nombres del juego + rex_glosario.txt) y contexto (quién habla, menú…).
    let ayuda = match &juego {
        Juego::Datos(d) => pistas::DelJuego::de_lineas(&extraer(d)?, Path::new(carpeta)),
        _ => pistas::DelJuego { usuario: pistas::de_usuario(Path::new(carpeta)), ..Default::default() },
    };
    traducir_juego(&juego, &mem, cfgs, &ayuda, origen, destino, &control, |p| {
        let _ = app.emit("traduccion-progreso", p);
    })
    .await
}

/// Duerme en trozos cortos para que Cancelar responda enseguida. Devuelve true si se canceló.
async fn dormir(control: &Control, segundos: u64) -> bool {
    let fin = Instant::now() + Duration::from_secs(segundos);
    while Instant::now() < fin {
        if control.cancelar.load(Ordering::SeqCst) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    control.cancelar.load(Ordering::SeqCst)
}

/// Se completa cuando el usuario pulsa Cancelar (para cortar una petición en curso).
async fn hasta_cancelar(control: &Control) {
    while !control.cancelar.load(Ordering::SeqCst) {
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

fn cliente_para(cfg: &Config) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(if cfg.tipo == "ollama" { 240 } else { 90 }))
        .build()
        .map_err(|e| e.to_string())
}

/// El corazón de la traducción: el mismo bucle del PC (lotes.rs).
#[allow(clippy::too_many_arguments)]
async fn traducir_juego(
    juego: &Juego,
    mem: &Memoria,
    cfgs: &[Config],
    ayuda: &pistas::DelJuego,
    origen: &str,
    destino: &str,
    control: &Control,
    emitir: impl Fn(Progreso),
) -> Result<(), String> {
    lotes::traducir_textos(sin_repetir(lineas(juego, origen)?), mem, cfgs, ayuda, origen, destino, control, emitir).await
}

fn respaldo_de(data: &Path) -> PathBuf {
    data.with_file_name(format!(
        "{}_original_REX",
        data.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "data".into())
    ))
}

const LISTA: &str = "rex_respaldo.json";

/// Copia original del juego, hecha de forma segura: primero a una carpeta temporal,
/// se comprueba, y solo entonces toma su nombre definitivo. Lleva una lista de archivos y tamaños.
fn crear_respaldo(data: &Path) -> Result<(), String> {
    let respaldo = respaldo_de(data);
    if respaldo.is_dir() {
        return revisar_respaldo(&respaldo);
    }
    let tmp = respaldo.with_extension("tmp");
    let _ = fs::remove_dir_all(&tmp);
    copiar_carpeta(data, &tmp)?;
    let mut lista = serde_json::Map::new();
    for e in fs::read_dir(data).map_err(|e| e.to_string())?.flatten() {
        if e.path().is_file() {
            let n = e.file_name().to_string_lossy().into_owned();
            let tam = e.metadata().map(|m| m.len()).unwrap_or(0);
            if fs::metadata(tmp.join(&n)).map(|m| m.len()).ok() != Some(tam) {
                let _ = fs::remove_dir_all(&tmp);
                return Err(format!("La copia de seguridad de «{n}» salió incompleta. ¿Disco lleno o juego abierto? No se cambió nada."));
            }
            lista.insert(n, tam.into());
        }
    }
    fs::write(
        tmp.join(LISTA),
        serde_json::Value::Object(lista).to_string(),
    )
    .map_err(|e| e.to_string())?;
    fs::rename(&tmp, &respaldo).map_err(|e| format!("No pude terminar la copia de seguridad: {e}"))
}

/// Comprueba que la copia original está completa antes de usarla.
fn revisar_respaldo(respaldo: &Path) -> Result<(), String> {
    let Ok(texto) = fs::read_to_string(respaldo.join(LISTA)) else {
        // Copias hechas con REX 0.30 (sin lista): se aceptan si todos sus .json se leen bien,
        // y se crea la lista para la próxima vez.
        let mut lista = serde_json::Map::new();
        for e in fs::read_dir(respaldo).map_err(|e| e.to_string())?.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            let n = e.file_name().to_string_lossy().into_owned();
            if n.to_lowercase().ends_with(".json") {
                let b = fs::read(&p).map_err(|e| format!("{n}: {e}"))?;
                let b = b.strip_prefix(b"\xEF\xBB\xBF".as_slice()).unwrap_or(&b);
                serde_json::from_slice::<serde_json::Value>(b)
                    .map_err(|_| format!("La copia original está dañada («{n}» no es JSON válido). No la uso."))?;
            }
            lista.insert(n, serde_json::Value::from(p.metadata().map(|m| m.len()).unwrap_or(0)));
        }
        if lista.is_empty() {
            return Err("La copia original está vacía; no la uso.".into());
        }
        let _ = fs::write(respaldo.join(LISTA), serde_json::Value::Object(lista).to_string());
        return Ok(());
    };
    let lista: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&texto).map_err(|e| e.to_string())?;
    for (n, tam) in lista {
        if fs::metadata(respaldo.join(&n)).map(|m| m.len()).ok() != tam.as_u64() {
            return Err(format!("La copia original está dañada («{n}» no coincide). No la uso para no estropear el juego."));
        }
    }
    Ok(())
}

fn copiar_carpeta(de: &Path, a: &Path) -> Result<(), String> {
    fs::create_dir_all(a).map_err(|e| e.to_string())?;
    for e in fs::read_dir(de).map_err(|e| e.to_string())?.flatten() {
        let p = e.path();
        if p.is_file() && e.file_name() != LISTA {
            fs::copy(&p, a.join(e.file_name())).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    Ok(())
}

/// Escribe las traducciones en el juego. La primera vez copia data a data_original_REX.
#[tauri::command]
pub async fn traduccion_aplicar(
    app: AppHandle,
    carpeta: String,
    origen: String,
    destino: String,
) -> Result<String, String> {
    if app.state::<Control>().corriendo.load(Ordering::SeqCst) {
        return Err("Espera a que termine (o cancela) la traducción antes de aplicarla".into());
    }
    let mem = ruta_memoria(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let m = Memoria::abrir(&mem)?;
        let r = aplicar(&juego_de(&carpeta)?, &m, &origen, &destino);
        olvidar_paquete(&app, &carpeta);
        r
    })
    .await
    .map_err(|e| e.to_string())?
}

fn aplicar(j: &Juego, m: &Memoria, origen: &str, destino: &str) -> Result<String, String> {
    let buscar = |t: &str| m.buscar(origen, destino, t);
    match j {
        Juego::Datos(d) => aplicar_en(d, m, origen, destino),
        Juego::Alice(a) => aplicar_alicesoft(a, m, origen, destino),
        Juego::Viejo(v) => {
            let (n, aviso) = v.aplicar(origen, destino, &buscar)?;
            Ok(format!("Listo: {n} textos escritos en el juego. El original está guardado en «{}». {}", rpgviejo::CARPETA_RESPALDO, aviso.unwrap_or_default()).trim_end().to_string())
        }
        Juego::Novela(n) => Ok(format!("Listo: {} textos traducidos. Abre el juego para verlos. «Deshacer» lo deja como estaba.", n.aplicar(&buscar)?)),
    }
}

/// XP/VX/VX Ace corren desde un paquete en caché: al cambiar los textos hay que armarlo otra vez.
fn olvidar_paquete(app: &AppHandle, carpeta: &str) {
    let Ok(l) = crate::juegos::juegos_lista(app.clone()) else { return };
    for j in l.iter().filter(|j| j.carpeta == carpeta) {
        if let Ok(p) = crate::rgss::cache_juego(app, &j.id) {
            let _ = fs::remove_file(p);
        }
    }
}

fn aplicar_alicesoft(j: &alicesoft::Juego, m: &Memoria, origen: &str, destino: &str) -> Result<String, String> {
    // Las letras con tilde se dibujan en la fuente del juego solo si el destino las usa.
    let acentos = matches!(destino, "es" | "pt" | "fr" | "it" | "ca" | "gl");
    let r = alicesoft::aplicar(j, &|t| m.buscar(origen, destino, t), acentos)?;
    let mut msg = format!(
        "Listo: {} líneas escritas en {}. El original está guardado en «{}».",
        r.escritos,
        j.ain,
        alicesoft::CARPETA_RESPALDO
    );
    if r.fuentes > 0 {
        msg.push_str(" También agregué á é í ó ú ñ ¿ ¡ a la letra del juego.");
    } else if acentos {
        msg.push_str(" No encontré la fuente (.fnl) del juego: los acentos se escribieron sin tilde.");
    }
    if r.no_caben > 0 {
        msg.push_str(&format!(
            " {} línea(s) quedaron en el idioma original porque traían caracteres que el juego no puede mostrar ({}).",
            r.no_caben,
            r.sin_cambio.join(", ")
        ));
    }
    consola(msg.clone());
    Ok(msg)
}

fn aplicar_en(data: &Path, m: &Memoria, origen: &str, destino: &str) -> Result<String, String> {
    let respaldo = respaldo_de(data);
    crear_respaldo(data)?;
    let mut total = 0;
    // Siempre se traduce desde el ORIGINAL, así aplicar dos veces no mezcla idiomas.
    for e in fs::read_dir(&respaldo)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let nombre = e.file_name().to_string_lossy().into_owned();
        if !es_de_texto(data, &nombre) || nombre == LISTA {
            continue;
        }
        let destino_archivo = data.join(&nombre);
        fs::copy(e.path(), &destino_archivo).map_err(|e| e.to_string())?;
        total += if tyrano::es_scenario(data) {
            tyrano::reescribir(&destino_archivo, &nombre, &|t| m.buscar(origen, destino, t))?
        } else {
            rpgmaker::reescribir(&destino_archivo, &nombre, &|t| m.buscar(origen, destino, t))?
        };
    }
    let ajuste = match !tyrano::es_scenario(data) && ajuste::poner_ajuste(data).unwrap_or(false) {
        true => " Lo que no quepa en el cuadro pasa al renglón o a la caja siguiente.",
        false => "",
    };
    Ok(format!(
        "Listo: {total} textos escritos en el juego. El original está guardado en «{}».{ajuste}",
        respaldo.file_name().unwrap().to_string_lossy()
    ))
}

/// Vuelve a poner los archivos originales del juego.
#[tauri::command]
pub async fn traduccion_deshacer(app: AppHandle, carpeta: String) -> Result<String, String> {
    if app.state::<Control>().corriendo.load(Ordering::SeqCst) {
        return Err("Espera a que termine (o cancela) la traducción".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        let deshecho = match juego_de(&carpeta)? {
            Juego::Datos(d) => Err(d),
            Juego::Alice(a) => Ok(alicesoft::deshacer(&a)),
            Juego::Viejo(v) => Ok(v.deshacer()),
            Juego::Novela(n) => Ok(n.deshacer()),
        };
        let data = match deshecho {
            Err(d) => d,
            Ok(r) => {
                r?;
                olvidar_paquete(&app, &carpeta);
                return Ok("El juego volvió a su idioma original.".to_string());
            }
        };
        let respaldo = respaldo_de(&data);
        if !respaldo.is_dir() {
            return Err("No hay copia original: este juego nunca se tradujo con REX.".to_string());
        }
        revisar_respaldo(&respaldo)?;
        copiar_carpeta(&respaldo, &data)?;
        ajuste::quitar_ajuste(&data);
        Ok("El juego volvió a su idioma original.".to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    fn juego_falso(raiz: &Path) -> PathBuf {
        let data = raiz.join("www").join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(
            data.join("System.json"),
            json!({"gameTitle": "The Lost Forest", "terms": {"commands": ["Fight", "Escape"]}})
                .to_string(),
        )
        .unwrap();
        fs::write(
            data.join("Map001.json"),
            json!({"displayName": "Dark Forest", "events": [null, {"pages": [{"list": [
                {"code": 401, "parameters": ["Welcome back, \\N[1]. The door is locked."]},
                {"code": 401, "parameters": ["You found \\C[3]5 potions\\C[0]!"]},
                {"code": 102, "parameters": [["Open it", "Leave"]]}
            ]}]}]})
            .to_string(),
        )
        .unwrap();
        raiz.to_path_buf()
    }

    #[test]
    fn aplicar_y_deshacer() {
        let raiz = std::env::temp_dir().join(format!("rex_prueba_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        let data = rpgmaker::carpeta_data(&juego_falso(&raiz)).unwrap();
        let m = Memoria::abrir(&raiz.join("m.sqlite")).unwrap();
        m.guardar("en", "es", "Dark Forest", "Bosque Oscuro", "x")
            .unwrap();
        m.guardar("en", "es", "Leave", "Salir", "x").unwrap();
        aplicar_en(&data, &m, "en", "es").unwrap();
        let mapa = fs::read_to_string(data.join("Map001.json")).unwrap();
        assert!(
            mapa.contains("Bosque Oscuro") && mapa.contains("Salir") && mapa.contains("Open it")
        );
        // Aplicar dos veces parte del original, no de lo ya traducido.
        aplicar_en(&data, &m, "en", "es").unwrap();
        assert!(respaldo_de(&data).join("Map001.json").exists());
        assert!(!respaldo_de(&data).with_extension("tmp").exists());
        revisar_respaldo(&respaldo_de(&data)).unwrap();
        copiar_carpeta(&respaldo_de(&data), &data).unwrap();
        assert!(!data.join(LISTA).exists());
        assert!(fs::read_to_string(data.join("Map001.json"))
            .unwrap()
            .contains("Dark Forest"));
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn kirikiri_se_traduce_y_vuelve() {
        let raiz = std::env::temp_dir().join(format!("rex_tkrkr_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(&raiz).unwrap();
        let guion = b"*start\r\nThe door is locked.[l][r]\r\nWho goes there?[p]\r\n".to_vec();
        xp3::escribir(&raiz.join("data.xp3"), &[("scenario/first.ks".into(), guion)]).unwrap();
        let antes = fs::read(raiz.join("data.xp3")).unwrap();
        let j = juego_de(raiz.to_str().unwrap()).unwrap();
        assert_eq!(lineas(&j, "en").unwrap(), ["The door is locked.[l][r]", "Who goes there?[p]"]);
        let m = Memoria::abrir(&raiz.join("m.sqlite")).unwrap();
        assert!(aplicar(&j, &m, "en", "es").is_err() && !hay_respaldo(&j));
        m.guardar("en", "es", "Who goes there?[p]", "¿Quién anda ahí?[p]", "x").unwrap();
        aplicar(&j, &m, "en", "es").unwrap();
        assert!(hay_respaldo(&j) && raiz.join("patch.xp3").is_file());
        // El juego no se toca y, ya traducido, los textos siguen saliendo del original.
        assert_eq!(fs::read(raiz.join("data.xp3")).unwrap(), antes);
        assert_eq!(lineas(&j, "en").unwrap().len(), 2);
        let Juego::Novela(n) = &j else { panic!() };
        n.deshacer().unwrap();
        assert!(!hay_respaldo(&j) && !raiz.join("patch.xp3").exists());
        let _ = fs::remove_dir_all(&raiz);
    }

    /// Juego real de 2000/2003/XP/VX/Ace (se copia): `REX_JUEGO=<carpeta> cargo test -- --ignored juego_viejo_real --nocapture`
    #[test]
    #[ignore]
    fn juego_viejo_real() {
        let j = juego_de(&std::env::var("REX_JUEGO").unwrap()).unwrap();
        let v = sin_repetir(lineas(&j, "en").unwrap());
        let m = Memoria::abrir(&std::env::temp_dir().join(format!("rex_viejo_{}.sqlite", std::process::id()))).unwrap();
        for t in &v {
            m.guardar("en", "es", t, &format!("ñ {t}"), "x").unwrap();
        }
        println!("{} textos · {}", v.len(), aplicar(&j, &m, "en", "es").unwrap());
        assert!(hay_respaldo(&j));
    }

    /// Traducción real con Ollama: `cargo test -- --ignored con_ollama --nocapture`
    #[test]
    #[ignore]
    fn con_ollama() {
        let raiz = std::env::temp_dir().join(format!("rex_ollama_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        let data = rpgmaker::carpeta_data(&juego_falso(&raiz)).unwrap();
        let m = Memoria::abrir(&raiz.join("m.sqlite")).unwrap();
        let v = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
        let cfg = Config {
            tipo: v("REX_TIPO", "ollama"),
            url: v("REX_URL", "http://127.0.0.1:11434"),
            modelo: v("REX_MODELO", "qwen3.5:4b"),
            clave: std::env::var("REX_CLAVE").ok(),
            region: None,
            lote: 12,
            nube: None,
        };
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let ultimo = std::cell::RefCell::new(Progreso::default());
        rt.block_on(traducir_juego(
            &Juego::Datos(data.clone()),
            &m,
            &[cfg],
            &pistas::DelJuego::default(),
            "en",
            "es",
            &Control::default(),
            |p| {
                for (o, t) in &p.muestras {
                    println!("{o}  =>  {t}");
                }
                *ultimo.borrow_mut() = p;
            },
        ))
        .unwrap();
        let p = ultimo.into_inner();
        println!("{}", p.mensaje);
        assert_eq!(p.hechas + p.fallidas, p.total);
        aplicar_en(&data, &m, "en", "es").unwrap();
        println!("{}", fs::read_to_string(data.join("Map001.json")).unwrap());
        let _ = fs::remove_dir_all(&raiz);
    }
}

