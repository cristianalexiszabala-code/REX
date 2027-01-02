//! Voz de REX sin internet: Kokoro (Apache-2.0) con sherpa-onnx. Voz oficial: Alex (em_alex, sid 29).
//! El modelo (~350 MB) se descarga una vez a la carpeta de datos de REX, con progreso en pantalla.

use serde::Serialize;
use sherpa_onnx::{GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsKokoroModelConfig, OfflineTtsModelConfig};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use tauri::{AppHandle, Emitter, Manager};

const URL: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/kokoro-multi-lang-v1_0.tar.bz2";
/// Huella sha256 del archivo oficial (349 886 476 bytes): si no coincide, no se descomprime.
const HUELLA: &str = "60703707bc05ccd48d60e1eb723f38b07d6e474795a0b6a588d7220400e0f7a4";
const CARPETA: &str = "kokoro-multi-lang-v1_0";
const ARCHIVOS: &[&str] = &["model.onnx", "voices.bin", "tokens.txt", "espeak-ng-data", "dict", "lexicon-us-en.txt", "lexicon-zh.txt"];

static MOTOR: OnceLock<Mutex<Option<OfflineTts>>> = OnceLock::new();
static DESCARGANDO: AtomicBool = AtomicBool::new(false);
/// Segundos (reloj del sistema) de la última vez que habló; 0 = nunca.
static ULTIMO_USO: AtomicU64 = AtomicU64::new(0);
static VIGILANDO: AtomicBool = AtomicBool::new(false);
/// Tras este rato sin hablar, la voz suelta su RAM (~410-480 MB). Volver a cargarla tarda ~1 s.
const SOLTAR_TRAS_SEG: u64 = 180;

fn ahora() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Suelta el modelo de voz si no está hablando justo ahora (al jugar o tras un rato sin uso).
pub fn soltar() {
    if let Some(m) = MOTOR.get() {
        if let Ok(mut g) = m.try_lock() {
            *g = None;
        }
    }
}

/// Un solo hilo que cada 30 s mira si la voz lleva 3 min sin hablar y la suelta.
fn vigilar() {
    if VIGILANDO.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| loop {
        std::thread::sleep(std::time::Duration::from_secs(30));
        let u = ULTIMO_USO.load(Ordering::Relaxed);
        if u != 0 && ahora().saturating_sub(u) >= SOLTAR_TRAS_SEG {
            soltar();
            ULTIMO_USO.store(0, Ordering::Relaxed);
        }
    });
}

fn datos(app: &AppHandle) -> Result<PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}
fn modelo(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(datos(app)?.join("modelos").join(CARPETA))
}
fn completo(dir: &Path) -> bool {
    ARCHIVOS.iter().all(|f| dir.join(f).exists())
}

#[derive(Serialize)]
pub struct EstadoVoz {
    lista: bool,
    descargando: bool,
    megas: u64,
}

#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn voz_estado(app: AppHandle) -> Result<EstadoVoz, String> {
    Ok(EstadoVoz { lista: completo(&modelo(&app)?), descargando: DESCARGANDO.load(Ordering::SeqCst), megas: 350 })
}

#[derive(Serialize, Clone)]
struct Avance {
    hechos: u64,
    total: Option<u64>,
    fase: &'static str,
    error: Option<String>,
}

/// Descarga y descomprime el modelo. Avisa con el evento "voz-descarga".
#[tauri::command]
pub async fn voz_descargar(app: AppHandle) -> Result<(), String> {
    if DESCARGANDO.swap(true, Ordering::SeqCst) {
        return Err("La voz ya se está descargando".into());
    }
    let r = descargar(&app).await;
    DESCARGANDO.store(false, Ordering::SeqCst);
    let _ = app.emit("voz-descarga", Avance { hechos: 0, total: None, fase: if r.is_ok() { "lista" } else { "error" }, error: r.clone().err() });
    r
}

/// Abre un .tar.bz2 dentro de REX: el tar.exe de Windows 10 no siempre sabe.
pub(crate) fn abrir_bz2(arch: &Path, donde: &Path) -> std::io::Result<()> {
    let f = std::io::BufReader::new(std::fs::File::open(arch)?);
    tar::Archive::new(bzip2::read::MultiBzDecoder::new(f)).unpack(donde)
}

/// Baja un archivo a `tmp` avisando cada 2 MB y comprueba su huella sha256. Devuelve (bytes bajados, total que anunció el servidor).
/// Lo usan la voz y los modelos de los subtítulos (voces.rs).
pub(crate) async fn bajar(url: &str, esperada: &str, tmp: &Path, no_pude: &str, mala: &str, avance: impl Fn(u64, Option<u64>)) -> Result<(u64, Option<u64>), String> {
    let mut resp = reqwest::get(url).await.map_err(|e| format!("{no_pude}: {e}"))?.error_for_status().map_err(|e| e.to_string())?;
    let total = resp.content_length();
    let mut f = std::fs::File::create(tmp).map_err(|e| e.to_string())?;
    let (mut hechos, mut ultimo) = (0u64, 0u64);
    let mut suma = <sha2::Sha256 as sha2::Digest>::new();
    while let Some(trozo) = resp.chunk().await.map_err(|e| format!("La descarga se cortó: {e}"))? {
        std::io::Write::write_all(&mut f, &trozo).map_err(|e| e.to_string())?;
        sha2::Digest::update(&mut suma, &trozo);
        hechos += trozo.len() as u64;
        if hechos - ultimo > 2 << 20 {
            ultimo = hechos;
            avance(hechos, total);
        }
    }
    drop(f);
    if total.is_some_and(|t| t != hechos) {
        return Err("La descarga quedó incompleta; inténtalo de nuevo".into());
    }
    let huella: String = sha2::Digest::finalize(suma).iter().map(|x| format!("{x:02x}")).collect();
    if huella != esperada {
        let _ = std::fs::remove_file(tmp);
        return Err(mala.into());
    }
    Ok((hechos, total))
}

async fn descargar(app: &AppHandle) -> Result<(), String> {
    let base = datos(app)?.join("modelos");
    std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let tmp = base.join("kokoro.tar.bz2.parte");
    let (hechos, total) = bajar(URL, HUELLA, &tmp, "No pude descargar la voz", "La voz descargada no coincide con la huella conocida (dañada o cambiada). No la usé.", |hechos, total| {
        let _ = app.emit("voz-descarga", Avance { hechos, total, fase: "bajando", error: None });
    })
    .await?;
    let _ = app.emit("voz-descarga", Avance { hechos, total, fase: "descomprimiendo", error: None });
    let (b, t) = (base.clone(), tmp.clone());
    tauri::async_runtime::spawn_blocking(move || -> Result<(), String> {
        let r = abrir_bz2(&t, &b);
        let _ = std::fs::remove_file(&t);
        r.map_err(|e| format!("No pude descomprimir la voz: {e}"))?;
        if !completo(&b.join(CARPETA)) {
            return Err("La voz se descargó pero no se pudo descomprimir".into());
        }
        Ok(())
    })
    .await
    .map_err(|e| e.to_string())?
}

fn crear(dir: &Path) -> Result<OfflineTts, String> {
    let p = |f: &str| Some(dir.join(f).to_string_lossy().into_owned());
    let lexicon = format!("{},{}", dir.join("lexicon-us-en.txt").display(), dir.join("lexicon-zh.txt").display());
    let hilos = std::thread::available_parallelism().map(|n| n.get() / 2).unwrap_or(2).clamp(1, 6) as i32;
    let cfg = OfflineTtsConfig {
        model: OfflineTtsModelConfig {
            kokoro: OfflineTtsKokoroModelConfig {
                model: p("model.onnx"),
                voices: p("voices.bin"),
                tokens: p("tokens.txt"),
                data_dir: p("espeak-ng-data"),
                dict_dir: p("dict"),
                lexicon: Some(lexicon),
                lang: Some("es".into()),
                length_scale: 1.0,
            },
            num_threads: hilos,
            ..Default::default()
        },
        max_num_sentences: 1,
        ..Default::default()
    };
    OfflineTts::create(&cfg).ok_or_else(|| "No pude cargar la voz de REX".into())
}

/// Habla: devuelve un WAV. Las frases repetidas salen de la caché, así suenan al instante.
#[tauri::command]
pub async fn voz_decir(app: AppHandle, texto: String, sid: Option<i32>, velocidad: Option<f32>) -> Result<tauri::ipc::Response, String> {
    let texto: String = texto.trim().chars().take(600).collect();
    if texto.is_empty() {
        return Err("Nada que decir".into());
    }
    let dir = modelo(&app)?;
    if !completo(&dir) {
        return Err("La voz de REX aún no está descargada".into());
    }
    let sid = sid.unwrap_or(29).clamp(0, 52);
    let vel = velocidad.unwrap_or(0.95).clamp(0.5, 2.0);
    let cache = datos(&app)?.join("cache_voz");
    let clave = {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        (&texto, sid, (vel * 100.0) as i32).hash(&mut h);
        cache.join(format!("{:016x}.wav", h.finish()))
    };
    if let Ok(b) = std::fs::read(&clave) {
        return Ok(tauri::ipc::Response::new(b));
    }
    let b = tauri::async_runtime::spawn_blocking(move || -> Result<Vec<u8>, String> {
        let m = MOTOR.get_or_init(|| Mutex::new(None));
        let mut g = m.lock().map_err(|_| "La voz está ocupada")?;
        if g.is_none() {
            *g = Some(crear(&dir)?);
            vigilar();
        }
        ULTIMO_USO.store(ahora(), Ordering::Relaxed);
        let tts = g.as_ref().unwrap();
        let a = tts
            .generate_with_config(&texto, &GenerationConfig { sid, speed: vel, ..Default::default() }, None::<fn(&[f32], f32) -> bool>)
            .ok_or("No pude generar la voz")?;
        Ok(wav(a.samples(), a.sample_rate() as u32))
    })
    .await
    .map_err(|e| e.to_string())??;
    if std::fs::create_dir_all(&cache).is_ok() {
        limpiar_cache(&cache);
        let _ = std::fs::write(&clave, &b);
    }
    Ok(tauri::ipc::Response::new(b))
}

/// Deja como mucho 300 frases guardadas (borra las más viejas).
fn limpiar_cache(dir: &Path) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    let mut v: Vec<_> = rd.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    if v.len() > 300 {
        v.sort();
        for (_, p) in &v[..v.len() - 300] {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// WAV PCM de 16 bits, mono.
fn wav(muestras: &[f32], hz: u32) -> Vec<u8> {
    let datos = muestras.len() as u32 * 2;
    let mut b = Vec::with_capacity(44 + datos as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + datos).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    for v in [16u32.to_le_bytes(), [1, 0, 1, 0], hz.to_le_bytes(), (hz * 2).to_le_bytes(), [2, 0, 16, 0]] {
        b.extend_from_slice(&v);
    }
    b.extend_from_slice(b"data");
    b.extend_from_slice(&datos.to_le_bytes());
    for s in muestras {
        b.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    b
}

/// Carga el motor en segundo plano al abrir REX, así la intro no espera.
#[allow(dead_code)]
pub fn precargar(app: &AppHandle) {
    let Ok(dir) = modelo(app) else { return };
    if !completo(&dir) {
        return;
    }
    std::thread::spawn(move || {
        let m = MOTOR.get_or_init(|| Mutex::new(None));
        if let Ok(mut g) = m.lock() {
            if g.is_none() {
                *g = crear(&dir).ok();
            }
        }
    });
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn cabecera_wav() {
        let b = super::wav(&[0.0, 1.0, -1.0], 24000);
        assert_eq!(&b[..4], b"RIFF");
        assert_eq!(b.len(), 44 + 6);
        assert_eq!(i16::from_le_bytes([b[46], b[47]]), 32767);
    }
}

#[cfg(test)]
mod pruebas_bz2 {
    #[test]
    fn abre_tar_bz2() {
        let d = std::env::temp_dir().join(format!("rex_bz2_{}", std::process::id()));
        std::fs::create_dir_all(d.join("fuera")).unwrap();
        let datos = vec![7u8; 300_000];
        let mut c = tar::Header::new_gnu();
        c.set_size(datos.len() as u64);
        c.set_mode(0o644);
        let mut t = tar::Builder::new(bzip2::write::BzEncoder::new(std::fs::File::create(d.join("a.tar.bz2")).unwrap(), bzip2::Compression::fast()));
        t.append_data(&mut c, "voz/model.onnx", &datos[..]).unwrap();
        t.into_inner().unwrap().finish().unwrap();
        super::abrir_bz2(&d.join("a.tar.bz2"), &d.join("fuera")).unwrap();
        assert_eq!(std::fs::read(d.join("fuera/voz/model.onnx")).unwrap(), datos);
        let _ = std::fs::remove_dir_all(&d);
    }
}
