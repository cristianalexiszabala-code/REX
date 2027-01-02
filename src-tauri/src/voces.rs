// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Subtítulos en español para las voces del juego, sin internet: con un atajo REX oye solo ese juego,
//! saca el texto en este PC (sherpa-onnx) y lo pone traducido encima. Nada se graba ni se guarda el sonido.
//! Oír y mostrar el subtítulo son de rex-pantalla; aquí van los modelos y la cadena.
//!
//! Tres hilos para que traducir no frene el oído: `Oido` → «rex-voces-texto» (detector de voz y modelo)
//! → «rex-voces-traducir» → «rex-voces», que es el único que muestra, y atiende el atajo y el juego.
//! Con «doblar», además dice la traducción en voz alta (voces_doblar.rs).

use crate::pantalla::Atajo;
use crate::voces_doblar::{self as doblar, Dicho, Hablador};
use crate::traduccion::memoria::Memoria;
use crate::traduccion::proveedores::{self, Config, Fallo as FalloTr};
use rex_pantalla::{self as rp, Rect, Ventana};
use serde::{Deserialize, Serialize};
use sherpa_onnx::{OfflineRecognizer, OfflineRecognizerConfig, SileroVadModelConfig, SpeakerEmbeddingExtractor, SpeakerEmbeddingExtractorConfig, VadModelConfig, VoiceActivityDetector};
use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

// ─────────────── modelos ───────────────

struct Modelo {
    idioma: &'static str,
    carpeta: &'static str,
    /// sha256 del .tar.bz2 oficial de k2-fsa.
    huella: &'static str,
    archivos: &'static [&'static str],
}

const MODELOS: [Modelo; 2] = [
    Modelo {
        idioma: "ja",
        carpeta: "sherpa-onnx-nemo-parakeet-tdt_ctc-0.6b-ja-35000-int8",
        huella: "13ee279abd77f397022a67d0f80ce6a28ce22c60e95c94dbf60b5d13ca948a1c",
        archivos: &["model.int8.onnx", "model.int8.weights", "tokens.txt"],
    },
    Modelo {
        idioma: "en",
        carpeta: "sherpa-onnx-nemo-parakeet_tdt_transducer_110m-en-36000-int8",
        huella: "f628312e9fdf8686374cb01a69425c41732529d540860311f16f37cbc32cfe9b",
        archivos: &["encoder.int8.onnx", "decoder.int8.onnx", "joiner.int8.onnx", "tokens.txt"],
    },
];
/// La voz para doblar: no es un idioma de origen y no usa el detector de voz.
const DOBLAJE: Modelo = Modelo { idioma: "doblaje", carpeta: doblar::CARPETA, huella: doblar::HUELLA, archivos: doblar::ARCHIVOS };
const DE_DONDE: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/";
const VAD: &str = "silero_vad.onnx";
const VAD_HUELLA: &str = "9e2449e1087496d8d4caba907f23e0bd3f78d91fa552479bb9c23ac09cbb1fd6";

fn modelo(idioma: &str) -> Result<&'static Modelo, String> {
    MODELOS.iter().find(|m| m.idioma == idioma).ok_or_else(|| "Las voces pueden estar en japonés o en inglés.".into())
}

/// Los idiomas y, además, la voz para doblar.
fn descargable(cual: &str) -> Result<&'static Modelo, String> {
    if cual == DOBLAJE.idioma { Ok(&DOBLAJE) } else { modelo(cual) }
}

fn carpeta(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("modelos").join("voces"))
}

fn completo(base: &Path, m: &Modelo) -> bool {
    let suelto = if m.idioma == DOBLAJE.idioma { doblar::HABLANTE } else { VAD };
    base.join(suelto).exists() && m.archivos.iter().all(|f| base.join(m.carpeta).join(f).exists())
}

// ─────────────── comandos ───────────────

/// La clave del traductor vive solo aquí, en memoria.
#[derive(Deserialize, Clone)]
pub struct Cfg {
    proveedor: Config,
    origen: String,
    destino: String,
    atajo: Atajo,
    #[serde(default)]
    arriba: bool,
    #[serde(default)]
    original: bool,
    #[serde(default)]
    doblar: bool,
    /// "auto", "mujer", "hombre" o "0".."9".
    #[serde(default)]
    voz: String,
    /// Volumen del juego mientras habla, 5 a 100 (en silencio total no se oiría la frase siguiente).
    #[serde(default = "treinta")]
    juego: u8,
    /// Solo vale con `doblar`.
    #[serde(default)]
    sin_subtitulos: bool,
}

fn treinta() -> u8 {
    30
}

#[derive(Serialize)]
pub struct Modelos {
    ja: bool,
    en: bool,
    doblaje: bool,
}

#[derive(Serialize)]
pub struct EstadoVoces {
    disponible: bool,
    encendido: bool,
    viendo: bool,
    modelos: Modelos,
    /// Idioma que se está bajando.
    descargando: Option<&'static str>,
    /// Frases dobladas desde que se abrió REX.
    dobladas: u32,
}

struct Sesion {
    cfg: Arc<Mutex<Cfg>>,
    tx: Sender<Orden>,
    teclas: Option<rp::Teclas>,
}

static SESION: Mutex<Option<Sesion>> = Mutex::new(None);
/// Sube al empezar, parar, cambiar o apagar: lo que venga de antes no se muestra.
pub(crate) static ESCUCHA: AtomicU64 = AtomicU64::new(0);
static OYENDO: AtomicBool = AtomicBool::new(false);
/// Para que «mirar el turno y mostrar» no se cruce con apagar.
static VISTA: Mutex<()> = Mutex::new(());
/// Se dobla: hace falta el tono de cada frase.
static DOBLAR: AtomicBool = AtomicBool::new(false);
/// Sube con cada «Probar voz», y así la anterior se calla.
static PRUEBA: AtomicU64 = AtomicU64::new(0);
/// 0 = nada; 1 o 2 = el modelo de MODELOS[n - 1] bajándose; 3 = la voz para doblar.
static BAJANDO: AtomicU8 = AtomicU8::new(0);
static CLIENTE: LazyLock<reqwest::Client> = LazyLock::new(|| reqwest::Client::builder().timeout(Duration::from_secs(30)).build().unwrap_or_default());

/// Los subtítulos de voces están encendidos.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn en_uso() -> bool {
    SESION.try_lock().map_or(true, |s| s.is_some())
}

/// Están encendidos y traducen con el traductor de este PC (para no quitárselo).
pub(crate) fn usa_local() -> bool {
    SESION.try_lock().map_or(true, |s| s.as_ref().is_some_and(|s| s.cfg.lock().map_or(true, |c| c.proveedor.tipo == "local")))
}

fn bajando() -> Option<&'static str> {
    match BAJANDO.load(Ordering::SeqCst) {
        3 => Some(DOBLAJE.idioma),
        n => MODELOS.get((n as usize).wrapping_sub(1)).map(|m| m.idioma),
    }
}

#[tauri::command(async)]
pub fn voces_estado(app: AppHandle) -> Result<EstadoVoces, String> {
    let base = carpeta(&app)?;
    Ok(EstadoVoces {
        disponible: cfg!(windows),
        encendido: SESION.lock().map(|s| s.is_some()).unwrap_or(false),
        viendo: OYENDO.load(Ordering::SeqCst),
        modelos: Modelos { ja: completo(&base, &MODELOS[0]), en: completo(&base, &MODELOS[1]), doblaje: completo(&base, &DOBLAJE) },
        descargando: bajando(),
        dobladas: doblar::DOBLADAS.load(Ordering::SeqCst),
    })
}

#[derive(Serialize, Clone)]
struct Avance {
    idioma: &'static str,
    hechos: u64,
    total: Option<u64>,
    fase: &'static str,
    error: Option<String>,
}

fn avisar_descarga(app: &AppHandle, idioma: &'static str, hechos: u64, total: Option<u64>, fase: &'static str, error: Option<String>) {
    let _ = app.emit("voces-descarga", Avance { idioma, hechos, total, fase, error });
}

/// Descarga el modelo de un idioma (y el detector de voz si falta) o, con "doblaje", la voz para doblar. Avisa con "voces-descarga".
#[tauri::command]
pub async fn voces_descargar(app: AppHandle, idioma: String) -> Result<(), String> {
    let m = descargable(&idioma)?;
    let n = match m.idioma {
        "ja" => 1,
        "en" => 2,
        _ => 3,
    };
    if BAJANDO.compare_exchange(0, n, Ordering::SeqCst, Ordering::SeqCst).is_err() {
        return Err("Ya se está descargando un modelo.".into());
    }
    let r = descargar(&app, m).await;
    BAJANDO.store(0, Ordering::SeqCst);
    avisar_descarga(&app, m.idioma, 0, None, if r.is_ok() { "lista" } else { "error" }, r.clone().err());
    r
}

async fn descargar(app: &AppHandle, m: &'static Modelo) -> Result<(), String> {
    let base = carpeta(app)?;
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let voz = m.idioma == DOBLAJE.idioma;
    if !voz && !base.join(VAD).exists() {
        let tmp = base.join("vad.parte");
        let url = format!("{DE_DONDE}{VAD}");
        crate::voz::bajar(&url, VAD_HUELLA, &tmp, "No pude descargar el modelo", "El detector de voz descargado no coincide con la huella conocida. No lo usé.", |_, _| {}).await?;
        std::fs::rename(&tmp, base.join(VAD)).map_err(|e| e.to_string())?;
    }
    // La voz son dos archivos con un solo avance: primero el que reconoce quién habla.
    const DOS: u64 = doblar::HABLANTE_BYTES + doblar::VOZ_BYTES;
    if voz && !base.join(doblar::HABLANTE).exists() {
        let tmp = base.join("hablante.parte");
        let url = format!("{}{}", doblar::HABLANTE_DE, doblar::HABLANTE);
        crate::voz::bajar(&url, doblar::HABLANTE_HUELLA, &tmp, "No pude descargar el modelo", "El modelo descargado no coincide con la huella conocida (dañado o cambiado). No lo usé.", |h, _| {
            avisar_descarga(app, m.idioma, h, Some(DOS), "bajando", None)
        })
        .await?;
        std::fs::rename(&tmp, base.join(doblar::HABLANTE)).map_err(|e| e.to_string())?;
    }
    if completo(&base, m) {
        return Ok(());
    }
    let tmp = base.join(format!("{}.tar.bz2.parte", m.idioma));
    let url = format!("{}{}.tar.bz2", if voz { doblar::DE_DONDE } else { DE_DONDE }, m.carpeta);
    let (hechos, total) = crate::voz::bajar(&url, m.huella, &tmp, "No pude descargar el modelo", "El modelo descargado no coincide con la huella conocida (dañado o cambiado). No lo usé.", |h, t| {
        let (h, t) = if voz { (h + doblar::HABLANTE_BYTES, Some(DOS)) } else { (h, t) };
        avisar_descarga(app, m.idioma, h, t, "bajando", None)
    })
    .await?;
    avisar_descarga(app, m.idioma, hechos, total, "descomprimiendo", None);
    tauri::async_runtime::spawn_blocking(move || instalar(&base, &tmp, m)).await.map_err(|e| e.to_string())?
}

/// Se abre en una carpeta aparte y se mueve al final: un corte no deja un modelo que parezca completo.
fn instalar(base: &Path, paquete: &Path, m: &Modelo) -> Result<(), String> {
    let aparte = base.join(format!("tmp_{}", m.idioma));
    let _ = std::fs::remove_dir_all(&aparte);
    let r = crate::voz::abrir_bz2(paquete, &aparte).map_err(|e| format!("No pude descomprimir el modelo: {e}")).and_then(|_| {
        let nuevo = aparte.join(m.carpeta);
        if !m.archivos.iter().all(|f| nuevo.join(f).exists()) {
            return Err("El modelo se descargó pero le faltan archivos.".to_string());
        }
        let _ = std::fs::remove_dir_all(nuevo.join("test_wavs"));
        let destino = base.join(m.carpeta);
        let _ = std::fs::remove_dir_all(&destino);
        std::fs::rename(&nuevo, &destino).map_err(|e| e.to_string())
    });
    let _ = std::fs::remove_file(paquete);
    let _ = std::fs::remove_dir_all(&aparte);
    r
}

#[tauri::command(async)]
pub fn voces_borrar(app: AppHandle, idioma: String) -> Result<(), String> {
    let m = descargable(&idioma)?;
    if SESION.lock().map(|s| s.is_some()).unwrap_or(true) {
        return Err("Apaga los subtítulos antes de borrar el modelo.".into());
    }
    if bajando().is_some() {
        return Err("Espera a que termine la descarga.".into());
    }
    let base = carpeta(&app)?;
    let dir = base.join(m.carpeta);
    if dir.exists() {
        std::fs::remove_dir_all(dir).map_err(|e| e.to_string())?;
    }
    if m.idioma == DOBLAJE.idioma {
        let _ = std::fs::remove_file(base.join(doblar::HABLANTE));
    }
    // Sin ningún modelo, el detector de voz ya no sirve.
    if !MODELOS.iter().any(|m| base.join(m.carpeta).exists()) {
        let _ = std::fs::remove_file(base.join(VAD));
    }
    Ok(())
}

/// Deja listo el atajo: no empieza a oír. Llamarlo otra vez cambia la configuración.
#[tauri::command(async)]
pub fn voces_encender(app: AppHandle, cfg: Cfg) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("Los subtítulos de voces solo funcionan en Windows.".into());
    }
    let m = modelo(&cfg.origen)?;
    if cfg.origen == cfg.destino {
        return Err("El idioma de las voces y el de destino son el mismo".into());
    }
    if cfg.doblar && !doblar::habla(&cfg.destino) {
        return Err("La voz de IA no habla ese idioma: apaga el doblaje o elige otro idioma.".into());
    }
    crate::pantalla::revisar_atajo(&cfg.atajo)?;
    if !completo(&carpeta(&app)?, m) {
        return Err("Primero descarga el modelo de ese idioma.".into());
    }
    if cfg.doblar && !completo(&carpeta(&app)?, &DOBLAJE) {
        return Err("Primero descarga la voz para doblar.".into());
    }
    let mut s = SESION.lock().map_err(|e| e.to_string())?;
    if let Some(sesion) = s.as_mut() {
        let antes = sesion.cfg.lock().map_err(|e| e.to_string())?.atajo.clone();
        if antes != cfg.atajo || sesion.teclas.is_none() {
            sesion.teclas = None; // si no, la tecla propia saldría como ocupada
            match escuchar(&cfg.atajo, sesion.tx.clone()) {
                Ok(t) => sesion.teclas = Some(t),
                Err(e) => {
                    sesion.teclas = escuchar(&antes, sesion.tx.clone()).ok();
                    return Err(e);
                }
            }
        }
        DOBLAR.store(cfg.doblar, Ordering::SeqCst);
        *sesion.cfg.lock().map_err(|e| e.to_string())? = cfg;
        let _ = sesion.tx.send(Orden::Nueva);
        return Ok(());
    }
    let (tx, rx) = std::sync::mpsc::channel();
    let teclas = escuchar(&cfg.atajo, tx.clone())?;
    DOBLAR.store(cfg.doblar, Ordering::SeqCst);
    let cfg = Arc::new(Mutex::new(cfg));
    let (texto_tx, texto_rx) = std::sync::mpsc::channel();
    let t = Traductor { cfg: cfg.clone(), tx: tx.clone(), memoria: crate::traduccion::ruta_memoria(&app).ok().and_then(|r| Memoria::abrir(&r).ok()) };
    std::thread::Builder::new().name("rex-voces-traducir".into()).spawn(move || t.trabajar(texto_rx)).map_err(|e| e.to_string())?;
    let o = Obrero { app, cfg: cfg.clone(), tx: tx.clone(), textos: texto_tx, motor: None, hablador: None, oido: None, juego: None, recuerdo: None, puesto: None, avisado: false, sin_voz: false, parado: Instant::now() };
    std::thread::Builder::new().name("rex-voces".into()).spawn(move || o.trabajar(rx)).map_err(|e| e.to_string())?;
    *s = Some(Sesion { cfg, tx, teclas: Some(teclas) });
    Ok(())
}

/// Quita el atajo, el subtítulo, el oído y los modelos.
#[tauri::command(async)]
pub fn voces_apagar(app: AppHandle) {
    let Some(sesion) = SESION.lock().ok().and_then(|mut s| s.take()) else { return };
    ESCUCHA.fetch_add(1, Ordering::SeqCst);
    OYENDO.store(false, Ordering::SeqCst);
    let _ = sesion.tx.send(Orden::Salir);
    let local = sesion.cfg.lock().map(|c| c.proveedor.tipo == "local").unwrap_or(false);
    drop(sesion);
    quitar();
    if local && !app.state::<crate::traduccion::Control>().corriendo.load(Ordering::SeqCst) && !crate::pantalla::usa_local() {
        proveedores::soltar_local();
    }
}

/// «Repartir las voces otra vez»: olvida qué voz tenía cada personaje en todos los juegos.
#[tauri::command(async)]
pub fn voces_repartir(app: AppHandle) -> Result<(), String> {
    let datos = app.path().app_data_dir().map_err(|e| e.to_string())?;
    crate::voces_quien::repartir(&datos).map_err(|e| e.to_string())
}

/// Dice una frase de muestra. Con «auto» usa la voz 0.
#[tauri::command]
pub async fn voces_probar(app: AppHandle, voz: String, destino: String) -> Result<(), String> {
    if !doblar::habla(&destino) {
        return Err("La voz de IA no habla ese idioma.".into());
    }
    let base = carpeta(&app)?;
    if !completo(&base, &DOBLAJE) {
        return Err("Primero descarga la voz para doblar.".into());
    }
    let n = PRUEBA.fetch_add(1, Ordering::SeqCst) + 1;
    tauri::async_runtime::spawn_blocking(move || doblar::probar(&base, &voz, &destino, || PRUEBA.load(Ordering::SeqCst) == n)).await.map_err(|e| e.to_string())?
}

fn libro(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_data_dir().map_err(|e| e.to_string())?.join("volumen_juegos.txt"))
}

/// Si REX se cerró de golpe mientras doblaba, el juego quedó bajito: se le devuelve cuando esté abierto.
pub fn al_abrir(app: &AppHandle) {
    let Ok(libro) = libro(app) else { return };
    if !libro.exists() {
        return;
    }
    let _ = std::thread::Builder::new().name("rex-voces-volumen".into()).spawn(move || {
        while !doblar::devolver(&libro) {
            std::thread::sleep(Duration::from_secs(30));
        }
    });
}

fn escuchar(a: &Atajo, tx: Sender<Orden>) -> Result<rp::Teclas, String> {
    let tx = Mutex::new(tx);
    rp::Teclas::escuchar(vec![(a.ctrl, a.alt, a.shift, a.c)], move |_| {
        if let Ok(tx) = tx.lock() {
            let _ = tx.send(Orden::Atajo(rp::ventana_delante()));
        }
    })
    .map_err(|_| format!("Otro programa ya usa este atajo: {}. Cámbialo y vuelve a encender.", a.n))
}

// ─────────────── reglas (sin Windows, con pruebas) ───────────────

/// Fuera lo que no dice nada: menos de 2 letras, y en japonés los soplidos de 1 o 2 kana (あ, うん).
fn sirve(texto: &str, origen: &str) -> bool {
    let letras: Vec<char> = texto.chars().filter(|c| c.is_alphabetic()).collect();
    let kana = |c: &char| matches!(c, '\u{3041}'..='\u{30ff}' | '\u{ff66}'..='\u{ff9f}');
    let n = letras.len();
    n >= 2 && !(origen == "ja" && n <= 2 && letras.iter().all(kana))
}

/// Cuánto se queda un subtítulo.
fn dura(texto: &str) -> Duration {
    Duration::from_millis((texto.chars().count() as u64 * 70).clamp(2000, 7000))
}

/// El mismo texto dos veces seguidas en menos de 3 s no se repite.
#[derive(Default)]
struct Repetido(Option<(String, Instant)>);

impl Repetido {
    fn es(&mut self, texto: &str, ahora: Instant) -> bool {
        let igual = self.0.as_ref().is_some_and(|(t, cuando)| t == texto && ahora.duration_since(*cuando) < Duration::from_secs(3));
        self.0 = Some((texto.into(), ahora));
        igual
    }
}

/// Mejor ir al día que completo: si hay más de 2 esperando, se tiran las más viejas.
pub(crate) fn encolar<T>(cola: &mut VecDeque<T>, x: T) {
    cola.push_back(x);
    while cola.len() > 2 {
        cola.pop_front();
    }
}

// ─────────────── del sonido al texto ───────────────

const VENTANA: usize = 512;

/// Lo que se usa con cada modelo: de 2 a 4 hilos.
pub(crate) fn hilos() -> i32 {
    std::thread::available_parallelism().map(|n| n.get() / 4).unwrap_or(2).clamp(2, 4) as i32
}

/// Una frase oída. El tono y la huella de voz solo se miden si se dobla.
struct Oida {
    texto: String,
    tono: Option<f32>,
    huella: Option<Vec<f32>>,
    /// Segundos que duró.
    duro: f32,
}

/// Detector de voz + modelo. Pesan (~850 MB en japonés, ~320 en inglés): viven solo mientras se usan.
struct Oyente {
    vad: VoiceActivityDetector,
    rec: OfflineRecognizer,
    resto: Vec<f32>,
    /// El que reconoce quién habla; se carga la primera vez que se dobla.
    hablante: Option<SpeakerEmbeddingExtractor>,
    base: PathBuf,
}

impl Oyente {
    fn crear(base: &Path, idioma: &str) -> Result<Self, String> {
        let m = modelo(idioma)?;
        let dir = base.join(m.carpeta);
        let p = |f: &str| Some(dir.join(f).to_string_lossy().into_owned());
        let vad = VadModelConfig {
            silero_vad: SileroVadModelConfig {
                model: Some(base.join(VAD).to_string_lossy().into_owned()),
                threshold: 0.4,
                // Con menos, una pausa corta parte la frase y se traduce mal.
                min_silence_duration: 0.5,
                min_speech_duration: 0.2,
                window_size: VENTANA as i32,
                max_speech_duration: 8.0,
            },
            sample_rate: rp::HZ as i32,
            num_threads: 1,
            ..Default::default()
        };
        let vad = VoiceActivityDetector::create(&vad, 30.0).ok_or("No pude cargar el detector de voz. Borra el modelo y descárgalo otra vez.")?;
        let mut c = OfflineRecognizerConfig::default();
        if idioma == "ja" {
            c.model_config.nemo_ctc.model = p("model.int8.onnx");
        } else {
            c.model_config.transducer.encoder = p("encoder.int8.onnx");
            c.model_config.transducer.decoder = p("decoder.int8.onnx");
            c.model_config.transducer.joiner = p("joiner.int8.onnx");
            c.model_config.model_type = Some("nemo_transducer".into());
        }
        c.model_config.tokens = p("tokens.txt");
        c.model_config.num_threads = hilos();
        let rec = OfflineRecognizer::create(&c).ok_or("No pude cargar el modelo de voz. Borra el modelo y descárgalo otra vez.")?;
        Ok(Oyente { vad, rec, resto: Vec::new(), hablante: None, base: base.to_path_buf() })
    }

    /// Sonido a 16 kHz. Llama a `al_texto` por cada frase que termine.
    fn oir(&mut self, muestras: &[f32], al_texto: &mut impl FnMut(Oida)) {
        self.resto.extend_from_slice(muestras);
        let enteras = self.resto.len() / VENTANA * VENTANA;
        for v in self.resto[..enteras].chunks(VENTANA) {
            self.vad.accept_waveform(v);
            while let Some(frase) = self.vad.front() {
                let s = self.rec.create_stream();
                s.accept_waveform(rp::HZ as i32, frase.samples());
                self.rec.decode(&s);
                let dobla = DOBLAR.load(Ordering::SeqCst);
                let tono = if dobla { rp::tono_de_voz(frase.samples(), rp::HZ) } else { None };
                let huella = if dobla { huella(&mut self.hablante, &self.base, frase.samples()) } else { None };
                let duro = frase.samples().len() as f32 / rp::HZ as f32;
                drop(frase);
                self.vad.pop();
                if let Some(r) = s.get_result() {
                    al_texto(Oida { texto: r.text.trim().to_string(), tono, huella, duro });
                }
            }
        }
        self.resto.drain(..enteras);
    }

    fn olvidar(&mut self) {
        self.resto.clear();
        self.vad.reset();
        self.vad.clear();
    }
}

/// 192 números que distinguen una voz de otra, de largo 1.
fn huella(quien: &mut Option<SpeakerEmbeddingExtractor>, base: &Path, muestras: &[f32]) -> Option<Vec<f32>> {
    if quien.is_none() {
        let modelo = base.join(doblar::HABLANTE);
        if !modelo.exists() {
            return None;
        }
        let c = SpeakerEmbeddingExtractorConfig { model: Some(modelo.to_string_lossy().into_owned()), num_threads: 1, ..Default::default() };
        *quien = SpeakerEmbeddingExtractor::create(&c);
    }
    let q = quien.as_ref()?;
    let s = q.create_stream()?;
    s.accept_waveform(rp::HZ as i32, muestras);
    s.input_finished();
    if !q.is_ready(&s) {
        return None;
    }
    let mut v = q.compute(&s)?;
    let largo = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    v.iter_mut().for_each(|x| *x /= largo.max(1e-9));
    Some(v)
}

/// Lo que llega al hilo del modelo: sonido con el número de escucha en que se oyó.
type Sonido = (u64, Vec<f32>);

struct Motor {
    idioma: String,
    tx: SyncSender<Sonido>,
    listo: Arc<AtomicBool>,
}

fn arrancar_motor(base: PathBuf, idioma: String, tx: Sender<Orden>, textos: Sender<Texto>) -> Result<Motor, String> {
    // Unos 20 s de sonido en cola como mucho: si el PC no da abasto, se pierde sonido y no crece la RAM.
    let (son_tx, son_rx) = std::sync::mpsc::sync_channel::<Sonido>(2000);
    let listo = Arc::new(AtomicBool::new(false));
    let (l, id) = (listo.clone(), idioma.clone());
    std::thread::Builder::new()
        .name("rex-voces-texto".into())
        .spawn(move || {
            let mut oyente = match Oyente::crear(&base, &id) {
                Ok(o) => o,
                Err(e) => {
                    let _ = tx.send(Orden::Rota(e));
                    return;
                }
            };
            l.store(true, Ordering::SeqCst);
            let _ = tx.send(Orden::Listo);
            let (mut escucha, mut repetido) = (0, Repetido::default());
            // Acaba solo, y suelta el modelo, cuando nadie le puede mandar más sonido.
            while let Ok((n, muestras)) = son_rx.recv() {
                if n != ESCUCHA.load(Ordering::SeqCst) {
                    continue;
                }
                if n != escucha {
                    escucha = n;
                    oyente.olvidar();
                    repetido = Repetido::default();
                }
                oyente.oir(&muestras, &mut |t| {
                    if sirve(&t.texto, &id) && !repetido.es(&t.texto, Instant::now()) {
                        let _ = textos.send((n, t));
                    }
                });
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(Motor { idioma, tx: son_tx, listo })
}

// ─────────────── traducir ───────────────

type Texto = (u64, Oida);

struct Traductor {
    cfg: Arc<Mutex<Cfg>>,
    tx: Sender<Orden>,
    memoria: Option<Memoria>,
}

impl Traductor {
    fn trabajar(self, rx: Receiver<Texto>) {
        let mut cola = VecDeque::new();
        loop {
            if cola.is_empty() {
                let Ok(t) = rx.recv() else { break };
                encolar(&mut cola, t);
            }
            while let Ok(t) = rx.try_recv() {
                encolar(&mut cola, t);
            }
            let Some((n, original)) = cola.pop_front() else { continue };
            if n != ESCUCHA.load(Ordering::SeqCst) {
                continue;
            }
            let Oida { texto: original, tono, huella, duro } = original;
            let orden = match self.traducir(n, &original) {
                Some(Ok(traducido)) => Orden::Frase { n, original, traducido, tono, huella, duro },
                Some(Err(e)) => Orden::Fallo(n, e),
                None => continue,
            };
            if self.tx.send(orden).is_err() {
                break;
            }
        }
    }

    /// Primero la memoria. None = ya no hace falta.
    fn traducir(&self, n: u64, texto: &str) -> Option<Result<String, String>> {
        let cfg = self.cfg.lock().unwrap_or_else(|e| e.into_inner()).clone();
        let (o, d) = (cfg.origen.as_str(), cfg.destino.as_str());
        if let Some(t) = self.memoria.as_ref().and_then(|m| m.buscar(o, d, texto)) {
            return Some(Ok(t));
        }
        let pedido = BTreeMap::from([("0".to_string(), texto.to_string())]);
        let r = tauri::async_runtime::block_on(async {
            let f = proveedores::traducir(&CLIENTE, &cfg.proveedor, o, d, &pedido);
            tokio::pin!(f);
            let inicio = Instant::now();
            loop {
                if let Ok(r) = tokio::time::timeout(Duration::from_millis(100), &mut f).await {
                    return Some(r.map_err(|e| match e {
                        FalloTr::Grave(m) | FalloTr::Leve(m) | FalloTr::Rota(m) => format!("El traductor falló: {m}"),
                        FalloTr::Esperar(s) => format!("El traductor pide esperar {s} segundos."),
                    }));
                }
                if ESCUCHA.load(Ordering::SeqCst) != n {
                    return None;
                }
                if inicio.elapsed() > Duration::from_secs(10) {
                    return Some(Err("El traductor tardó demasiado. Si es la primera vez, aún se está descargando: prueba en un momento.".into()));
                }
            }
        })?;
        Some(r.and_then(|mut m| {
            let t = m.remove("0").filter(|t| !t.trim().is_empty()).ok_or("El traductor no devolvió nada.")?;
            if let Some(m) = &self.memoria {
                let _ = m.guardar(o, d, texto, &t, "voces");
            }
            Ok(t)
        }))
    }
}

// ─────────────── el hilo que manda ───────────────

const CADA: Duration = Duration::from_millis(400);
/// Parado con el atajo, el modelo se queda este rato por si se vuelve a pulsar; luego devuelve su RAM.
const SOLTAR: Duration = Duration::from_secs(60);

enum Orden {
    Atajo(Option<Ventana>),
    /// Cambió la configuración.
    Nueva,
    /// El modelo terminó de cargar.
    Listo,
    /// El modelo no cargó.
    Rota(String),
    Frase { n: u64, original: String, traducido: String, tono: Option<f32>, huella: Option<Vec<f32>>, duro: f32 },
    /// Falló el doblaje: (escucha, frase sin decir), o None si no cargó la voz.
    SinVoz(Option<(u64, String)>, String),
    Fallo(u64, String),
    Salir,
}

/// El subtítulo que hay a la vista.
struct Puesto {
    texto: String,
    hasta: Instant,
    rect: Rect,
    /// Es el aviso de «Preparando…»: al cargar el modelo se cambia.
    preparando: bool,
}

struct Obrero {
    app: AppHandle,
    cfg: Arc<Mutex<Cfg>>,
    tx: Sender<Orden>,
    textos: Sender<Texto>,
    motor: Option<Motor>,
    /// Solo con «doblar».
    hablador: Option<Hablador>,
    oido: Option<rp::Oido>,
    /// Juego que se oye, o el último mientras el modelo siga cargado.
    juego: Option<Ventana>,
    /// Donde se recuerdan las voces de sus personajes.
    recuerdo: Option<PathBuf>,
    puesto: Option<Puesto>,
    /// Ya se dijo que el traductor falla.
    avisado: bool,
    /// Falló el doblaje: los subtítulos salen aunque se hayan quitado.
    sin_voz: bool,
    /// Desde cuándo está parado.
    parado: Instant,
}

fn quitar() {
    let _v = VISTA.lock().unwrap_or_else(|e| e.into_inner());
    rp::quitar_subtitulo();
}

impl Obrero {
    fn trabajar(mut self, rx: Receiver<Orden>) {
        loop {
            let mut espera = if self.juego.is_some() { CADA } else { Duration::from_secs(3600) };
            if let Some(p) = &self.puesto {
                espera = espera.min(p.hasta.saturating_duration_since(Instant::now()));
            }
            match rx.recv_timeout(espera) {
                Ok(Orden::Salir) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(o) => self.orden(o),
                Err(RecvTimeoutError::Timeout) => {}
            }
            self.tic();
        }
        // Al salir se sueltan el oído y el canal del modelo. Se quita otra vez por si «tic» lo repintó al apagar.
        self.parar();
        quitar();
    }

    fn cfg(&self) -> Cfg {
        self.cfg.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn orden(&mut self, orden: Orden) {
        match orden {
            Orden::Atajo(Some(v)) => {
                if self.oido.is_some() && self.juego.as_ref().is_some_and(|j| j.pid == v.pid) {
                    self.parar();
                    let n = ESCUCHA.load(Ordering::SeqCst);
                    self.juego = Some(v);
                    self.poner(n, "Subtítulos apagados", Duration::from_secs(2), false);
                } else {
                    self.empezar(v);
                }
            }
            Orden::Nueva => {
                self.avisado = false;
                let oia = self.oido.is_some();
                self.parar();
                self.ocultar();
                let cfg = self.cfg();
                if self.motor.as_ref().is_some_and(|m| m.idioma != cfg.origen) {
                    self.motor = None;
                }
                if !cfg.doblar {
                    self.hablador = None;
                }
                if let (true, Some(v)) = (oia, self.juego.clone()) {
                    self.empezar(v);
                }
            }
            Orden::Listo => {
                if self.oido.is_some() && self.puesto.as_ref().is_some_and(|p| p.preparando) {
                    self.poner(ESCUCHA.load(Ordering::SeqCst), "Escuchando las voces…", Duration::from_secs(2), false);
                }
            }
            Orden::Rota(e) => {
                self.parar();
                self.motor = None;
                self.error(ESCUCHA.load(Ordering::SeqCst), &e);
            }
            Orden::Frase { n, original, traducido, tono, huella, duro } => {
                let cfg = self.cfg();
                let mut doblada = false;
                if let (true, Some(h), Some(j)) = (cfg.doblar && n == ESCUCHA.load(Ordering::SeqCst), &self.hablador, &self.juego) {
                    h.decir(Dicho { n, texto: traducido.clone(), tono, duro, huella, recuerdo: self.recuerdo.clone(), pid: j.pid, destino: cfg.destino.clone(), voz: cfg.voz.clone(), juego: cfg.juego });
                    doblada = true;
                }
                if !(doblada && cfg.sin_subtitulos && !self.sin_voz) {
                    let texto = if cfg.original { format!("{original}\n{traducido}") } else { traducido };
                    self.poner(n, &texto, dura(&texto), false);
                }
            }
            Orden::SinVoz(frase, e) => {
                let primera = !std::mem::replace(&mut self.sin_voz, true);
                if primera {
                    let _ = self.app.emit("voces-aviso", &e);
                }
                match frase {
                    Some((n, t)) => {
                        let texto = if primera { format!("{e}\n{t}") } else { t };
                        self.poner(n, &texto, dura(&texto), false);
                    }
                    None => {
                        self.hablador = None;
                        self.poner(ESCUCHA.load(Ordering::SeqCst), &e, Duration::from_secs(5), false);
                    }
                }
            }
            Orden::Fallo(n, e) => {
                // Una sola vez, no en cada frase.
                if !self.avisado && n == ESCUCHA.load(Ordering::SeqCst) {
                    self.avisado = true;
                    self.error(n, &e);
                }
            }
            Orden::Atajo(None) | Orden::Salir => {}
        }
    }

    fn empezar(&mut self, v: Ventana) {
        self.parar();
        self.ocultar();
        self.avisado = false;
        self.sin_voz = false;
        let n = ESCUCHA.load(Ordering::SeqCst);
        let cfg = self.cfg();
        let origen = cfg.origen;
        self.juego = Some(v.clone());
        let datos = self.app.path().app_data_dir().ok();
        self.recuerdo = crate::mando::delante::exe(v.pid).zip(datos).map(|(exe, d)| crate::voces_quien::archivo(&d, &exe));
        if let Ok(l) = libro(&self.app) {
            doblar::devolver(&l);
        }
        if self.motor.as_ref().is_none_or(|m| m.idioma != origen) {
            self.motor = None;
            match carpeta(&self.app).and_then(|b| arrancar_motor(b, origen, self.tx.clone(), self.textos.clone())) {
                Ok(m) => self.motor = Some(m),
                Err(e) => return self.error(n, &e),
            }
        }
        // La voz se carga al empezar a oír, para que la primera frase no llegue tarde.
        if !cfg.doblar {
            self.hablador = None;
        } else if self.hablador.is_none() {
            let (tx, app) = (Mutex::new(self.tx.clone()), &self.app);
            let fallo: doblar::Fallo = Arc::new(move |frase, e| {
                if let Ok(tx) = tx.lock() {
                    let _ = tx.send(Orden::SinVoz(frase, e));
                }
            });
            match carpeta(app).and_then(|b| Hablador::arrancar(b, libro(app)?, fallo)) {
                Ok(h) => self.hablador = Some(h),
                Err(e) => {
                    let _ = self.tx.send(Orden::SinVoz(None, e));
                }
            }
        }
        let Some(motor) = &self.motor else { return };
        let (son, listo) = (motor.tx.clone(), motor.listo.load(Ordering::SeqCst));
        match rp::Oido::abrir(v.pid, move |m| drop(son.try_send((n, m.to_vec())))) {
            Ok(o) => {
                self.oido = Some(o);
                OYENDO.store(true, Ordering::SeqCst);
                let texto = if listo { "Escuchando las voces…" } else { "Preparando…" };
                // «Preparando…» se queda hasta que cargue el modelo.
                self.poner(n, texto, Duration::from_secs(if listo { 2 } else { 60 }), !listo);
            }
            Err(e) => self.error(n, &e),
        }
    }

    fn parar(&mut self) {
        ESCUCHA.fetch_add(1, Ordering::SeqCst);
        OYENDO.store(false, Ordering::SeqCst);
        self.oido = None;
        crate::voces_quien::guardar();
        self.parado = Instant::now();
    }

    fn ocultar(&mut self) {
        if self.puesto.take().is_some() {
            quitar();
        }
    }

    /// Solo con el juego delante, y solo si es de la escucha en curso.
    fn poner(&mut self, n: u64, texto: &str, cuanto: Duration, preparando: bool) {
        let Some(juego) = &self.juego else { return };
        let Some(d) = rp::ventana_delante().filter(|d| d.pid == juego.pid) else { return };
        let arriba = self.cfg().arriba;
        let _v = VISTA.lock().unwrap_or_else(|e| e.into_inner());
        if ESCUCHA.load(Ordering::SeqCst) != n {
            return;
        }
        rp::subtitular(d.rect, texto, arriba);
        self.puesto = Some(Puesto { texto: texto.into(), hasta: Instant::now() + cuanto, rect: d.rect, preparando });
        self.juego = Some(d);
    }

    /// Se dice en el juego y en REX.
    fn error(&mut self, n: u64, texto: &str) {
        let _ = self.app.emit("voces-aviso", texto);
        self.poner(n, texto, Duration::from_secs(5), false);
    }

    /// Quita lo vencido, sigue al juego si se mueve y suelta todo si se cierra.
    fn tic(&mut self) {
        if self.oido.is_none() && self.parado.elapsed() > SOLTAR {
            self.motor = None;
            self.hablador = None;
        }
        let Some(juego) = self.juego.clone() else { return };
        let delante = rp::ventana_delante().filter(|d| d.pid == juego.pid);
        if delante.is_none() && rp::ventana(juego.id).is_none() && crate::pantalla::proceso(juego.pid).is_none() {
            self.parar();
            self.ocultar();
            self.motor = None;
            self.hablador = None;
            self.juego = None;
            return;
        }
        let Some(p) = &mut self.puesto else { return };
        match delante {
            Some(d) if Instant::now() < p.hasta => {
                if d.rect != p.rect {
                    p.rect = d.rect;
                    let _v = VISTA.lock().unwrap_or_else(|e| e.into_inner());
                    rp::subtitular(d.rect, &p.texto, self.cfg.lock().map(|c| c.arriba).unwrap_or(false));
                }
            }
            _ => self.ocultar(),
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lo_que_no_dice_nada_se_ignora() {
        for (t, o, si) in [("", "en", false), ("I", "en", false), ("No.", "en", true), ("あ。", "ja", false), ("うん…", "ja", false), ("え?", "ja", false), ("はい、そうです。", "ja", true), ("何だ", "ja", true), ("魔王", "ja", true), ("123!", "en", false)] {
            assert_eq!(sirve(t, o), si, "{t}");
        }
    }

    #[test]
    fn cuanto_dura_un_subtitulo() {
        assert_eq!(dura("Sí."), Duration::from_secs(2));
        assert_eq!(dura(&"a".repeat(50)), Duration::from_millis(3500));
        assert_eq!(dura(&"a".repeat(500)), Duration::from_secs(7));
    }

    #[test]
    fn la_cola_tira_lo_viejo_y_no_repite() {
        let mut c = VecDeque::new();
        (1..=5).for_each(|i| encolar(&mut c, i));
        assert_eq!(c, [4, 5]);
        let (mut r, t) = (Repetido::default(), Instant::now());
        assert!(!r.es("hola", t));
        assert!(r.es("hola", t + Duration::from_secs(1)));
        assert!(!r.es("hola", t + Duration::from_secs(10)));
        assert!(!r.es("adiós", t + Duration::from_secs(10)));
    }

    #[test]
    fn un_corte_no_deja_un_modelo_a_medias() {
        let d = std::env::temp_dir().join(format!("rex_voces_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("roto.parte"), b"no es un bz2").unwrap();
        assert!(instalar(&d, &d.join("roto.parte"), &MODELOS[1]).is_err());
        assert!(!d.join(MODELOS[1].carpeta).exists() && !d.join("tmp_en").exists() && !d.join("roto.parte").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// De verdad: REX_VOCES_DIR (con silero_vad.onnx y la carpeta del modelo), REX_VOCES_IDIOMA y REX_VOCES_WAV (16 kHz).
    #[test]
    #[ignore = "necesita el modelo descargado"]
    fn un_wav_a_texto() {
        let v = |n: &str| std::env::var(n).unwrap_or_else(|_| panic!("falta {n}"));
        let mut o = Oyente::crear(Path::new(&v("REX_VOCES_DIR")), &v("REX_VOCES_IDIOMA")).unwrap();
        let w = sherpa_onnx::Wave::read(&v("REX_VOCES_WAV")).expect("wav");
        assert_eq!(w.sample_rate(), rp::HZ as i32, "el wav debe ir a 16 kHz");
        let mut muestras = w.samples().to_vec();
        muestras.resize(muestras.len() + rp::HZ as usize, 0.0);
        let (mut textos, inicio) = (Vec::new(), Instant::now());
        for trozo in muestras.chunks(160) {
            o.oir(trozo, &mut |t| textos.push(t.texto));
        }
        println!("{:?} en {:?}", textos, inicio.elapsed());
        assert!(!textos.is_empty());
        // REX_VOCES_TRADUCIR=es: también la traducción, frase a frase y con el traductor de este PC.
        let Ok(d) = std::env::var("REX_VOCES_TRADUCIR") else { return };
        let cfg = Config { tipo: "local".into(), url: String::new(), modelo: String::new(), clave: None, region: None, lote: 64, nube: None };
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        for t in textos {
            let inicio = Instant::now();
            let r = rt.block_on(proveedores::traducir(&CLIENTE, &cfg, &v("REX_VOCES_IDIOMA"), &d, &BTreeMap::from([("0".to_string(), t.clone())])));
            println!("{t} => {} en {:?}", r.map(|m| m["0"].clone()).unwrap_or_else(|_| "FALLÓ".into()), inicio.elapsed());
        }
    }

    /// De verdad, la cadena entera: como `un_wav_a_texto`, con la voz del doblaje dentro de REX_VOCES_DIR, a español,
    /// y deja en REX_VOCES_SALIDA un wav por frase.
    #[test]
    #[ignore = "necesita los modelos descargados"]
    fn un_wav_doblado() {
        let v = |n: &str| std::env::var(n).unwrap_or_else(|_| panic!("falta {n}"));
        let (base, idioma, salida) = (PathBuf::from(v("REX_VOCES_DIR")), v("REX_VOCES_IDIOMA"), PathBuf::from(v("REX_VOCES_SALIDA")));
        DOBLAR.store(true, Ordering::SeqCst);
        let mut o = Oyente::crear(&base, &idioma).unwrap();
        let w = sherpa_onnx::Wave::read(&v("REX_VOCES_WAV")).expect("wav");
        assert_eq!(w.sample_rate(), rp::HZ as i32, "el wav debe ir a 16 kHz");
        let mut muestras = w.samples().to_vec();
        muestras.resize(muestras.len() + rp::HZ as usize, 0.0);
        let (mut oidas, inicio) = (Vec::new(), Instant::now());
        for trozo in muestras.chunks(160) {
            o.oir(trozo, &mut |t| oidas.push(t));
        }
        println!("{} frases oídas en {:?}", oidas.len(), inicio.elapsed());
        assert!(!oidas.is_empty());
        let inicio = Instant::now();
        let voz = doblar::Voz::crear(&base).unwrap();
        println!("voz cargada en {:?}", inicio.elapsed());
        let cfg = Config { tipo: "local".into(), url: String::new(), modelo: String::new(), clave: None, region: None, lote: 64, nube: None };
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        for (i, f) in oidas.into_iter().enumerate() {
            let inicio = Instant::now();
            let r = rt.block_on(proveedores::traducir(&CLIENTE, &cfg, &idioma, "es", &BTreeMap::from([("0".to_string(), f.texto.clone())])));
            // Donde no se pueda bajar el traductor, se dobla una frase fija para probar la voz.
            let t = r.map(|m| m["0"].clone()).unwrap_or_else(|_| "Aquí no pude traducir, pero así suena la voz.".into());
            let tradujo = inicio.elapsed();
            let sid = crate::voces_quien::voz(None, f.huella.as_deref(), f.tono, f.duro, "auto");
            let inicio = Instant::now();
            let (m, hz) = voz.decir(&t, sid, 1.1, "es").unwrap();
            println!("{} => {t} | tono {:?}, voz {sid} | original {:.1} s, doblada {:.1} s | traducir {tradujo:?}, hablar {:?}", f.texto, f.tono, f.duro, m.len() as f32 / hz as f32, inicio.elapsed());
            assert!(sherpa_onnx::write(&salida.join(format!("doblada_{idioma}_{i}.wav")).to_string_lossy(), &m, hz as i32));
        }
    }
}
