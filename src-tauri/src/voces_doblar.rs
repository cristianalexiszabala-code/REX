// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Doblaje de las voces: dice la traducción con una voz de IA (Supertonic 3, en este PC), una por personaje
//! (voces_quien.rs), y mientras habla baja solo el juego. No se graba sonido ni texto.
//!
//! Dos hilos: «rex-voces-hablar» carga el modelo y genera la frase siguiente mientras «rex-voces-altavoz»
//! dice la actual. Al soltar el `Hablador` acaban los dos y devuelven la RAM y el volumen.

use crate::voces::ESCUCHA;
use rex_pantalla as rp;
use sherpa_onnx::{GenerationConfig, OfflineTts, OfflineTtsConfig, OfflineTtsModelConfig, OfflineTtsSupertonicModelConfig};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, MutexGuard, TryLockError};
use std::time::Duration;

/// El que reconoce quién habla (3D-Speaker): un .onnx suelto que se baja junto con la voz.
pub(crate) const HABLANTE: &str = "3dspeaker_speech_campplus_sv_zh_en_16k-common_advanced.onnx";
pub(crate) const HABLANTE_DE: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/speaker-recongition-models/";
pub(crate) const HABLANTE_HUELLA: &str = "53cab20ba8f2eb2f6e2d89ecc18e88ef3222169b61b4419cbc13666744a4574b";
pub(crate) const HABLANTE_BYTES: u64 = 28_281_165;
pub(crate) const VOZ_BYTES: u64 = 128_774_318;
pub(crate) const DE_DONDE: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models/";
pub(crate) const CARPETA: &str = "sherpa-onnx-supertonic-3-tts-int8-2026-05-11";
pub(crate) const HUELLA: &str = "82fa96f91c4ef8abaae3a14a3f4153facf88bed821d1f7331cec2700f432c427";
pub(crate) const ARCHIVOS: &[&str] = &[
    "duration_predictor.int8.onnx",
    "text_encoder.int8.onnx",
    "vector_estimator.int8.onnx",
    "vocoder.int8.onnx",
    "tts.json",
    "unicode_indexer.bin",
    "voice.bin",
];

/// Frases dobladas desde que se abrió REX.
pub(crate) static DOBLADAS: AtomicU32 = AtomicU32::new(0);
/// Lo tiene quien toque el volumen de un juego: el altavoz mientras haya un `Bajito`.
static VOLUMEN: Mutex<()> = Mutex::new(());

// ─────────────── reglas (sin Windows, con pruebas) ───────────────

/// El modelo habla 31 idiomas; el chino no.
pub(crate) fn habla(destino: &str) -> bool {
    const SI: &str = "en ko ja ar bg cs da de el es et fi fr hi hr hu id it lt lv nl pl pt ro ru sk sl sv tr uk vi";
    SI.split(' ').any(|i| i == corto(destino))
}

fn corto(destino: &str) -> &str {
    destino.split(['-', '_']).next().unwrap_or(destino)
}

/// Fuera lo que no se lee (música, asteriscos, comillas, acotaciones). None si no queda ninguna letra.
fn limpiar(texto: &str) -> Option<String> {
    let (mut s, mut dentro) = (String::new(), 0usize);
    for c in texto.chars() {
        match c {
            '(' | '[' | '（' | '【' => dentro += 1,
            ')' | ']' | '）' | '】' => dentro = dentro.saturating_sub(1),
            '♪' | '♫' | '♬' | '*' | '"' | '“' | '”' | '„' | '«' | '»' | '「' | '」' | '『' | '』' => {}
            _ if dentro == 0 => s.push(c),
            _ => {}
        }
    }
    let s: String = s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(300).collect();
    s.chars().any(char::is_alphabetic).then_some(s)
}

/// Deprisa si la traducción es más larga que lo que duró la original, o si hay otra esperando.
fn velocidad(letras: usize, duro: f32, esperando: bool) -> f32 {
    let v = (1.1 * (letras as f32 / 15.0) / (1.25 * duro.max(0.1))).clamp(1.05, 1.45);
    if esperando { v.max(1.3) } else { v }
}

fn normalizar(m: &mut [f32]) {
    let pico = m.iter().fold(0.0f32, |p, x| p.max(x.abs()));
    if pico > 0.001 {
        m.iter_mut().for_each(|x| *x *= 0.85 / pico);
    }
}

/// La frase de «Probar voz», en el idioma de destino si la tengo.
fn muestra(destino: &str) -> (&'static str, &'static str) {
    match corto(destino) {
        "en" => ("en", "This is how the voice will sound in your games."),
        "pt" => ("pt", "É assim que a voz vai soar nos seus jogos."),
        "fr" => ("fr", "Voici comment la voix sonnera dans vos jeux."),
        "de" => ("de", "So wird die Stimme in deinen Spielen klingen."),
        "it" => ("it", "Ecco come suonerà la voce nei tuoi giochi."),
        "ja" => ("ja", "ゲームではこのような声になります。"),
        "ko" => ("ko", "게임에서는 이런 목소리로 들립니다."),
        _ => ("es", "Así va a sonar la voz en tus juegos."),
    }
}

// ─────────────── el modelo ───────────────

pub(crate) struct Voz(OfflineTts);

impl Voz {
    pub(crate) fn crear(base: &Path) -> Result<Self, String> {
        let dir = base.join(CARPETA);
        let p = |f: &str| Some(dir.join(f).to_string_lossy().into_owned());
        let cfg = OfflineTtsConfig {
            model: OfflineTtsModelConfig {
                supertonic: OfflineTtsSupertonicModelConfig {
                    duration_predictor: p("duration_predictor.int8.onnx"),
                    text_encoder: p("text_encoder.int8.onnx"),
                    vector_estimator: p("vector_estimator.int8.onnx"),
                    vocoder: p("vocoder.int8.onnx"),
                    tts_json: p("tts.json"),
                    unicode_indexer: p("unicode_indexer.bin"),
                    voice_style: p("voice.bin"),
                },
                num_threads: crate::voces::hilos(),
                ..Default::default()
            },
            max_num_sentences: 1,
            ..Default::default()
        };
        OfflineTts::create(&cfg).map(Voz).ok_or_else(|| "No pude cargar la voz del doblaje. Bórrala y descárgala otra vez.".into())
    }

    /// (sonido de un canal, Hz).
    pub(crate) fn decir(&self, texto: &str, sid: u8, velocidad: f32, idioma: &str) -> Result<(Vec<f32>, u32), String> {
        let c = GenerationConfig {
            sid: sid as i32,
            speed: velocidad,
            num_steps: 5,
            extra: Some(HashMap::from([("lang".to_string(), corto(idioma).into())])),
            ..Default::default()
        };
        let a = self.0.generate_with_config(texto, &c, None::<fn(&[f32], f32) -> bool>).ok_or("No pude generar la voz del doblaje.")?;
        let mut m = a.samples().to_vec();
        if m.is_empty() {
            return Err("No pude generar la voz del doblaje.".into());
        }
        normalizar(&mut m);
        Ok((m, a.sample_rate() as u32))
    }
}

/// «Probar voz»: dice la frase de muestra. Vuelve al acabar o cuando `seguir` dé false.
pub(crate) fn probar(base: &Path, pref: &str, destino: &str, seguir: impl Fn() -> bool) -> Result<(), String> {
    let (idioma, frase) = muestra(destino);
    let sid = match pref {
        "hombre" => 7,
        _ => pref.parse::<u8>().ok().filter(|n| *n < 10).unwrap_or(0),
    };
    let (m, hz) = Voz::crear(base)?.decir(frase, sid, 1.1, idioma)?;
    rp::sonar(&m, hz, seguir)
}

// ─────────────── los hilos ───────────────

/// Una frase que doblar.
pub(crate) struct Dicho {
    /// Número de escucha: si ya cambió, no se dice.
    pub n: u64,
    /// Traducción.
    pub texto: String,
    /// Tono, segundos y huella de voz de la frase original.
    pub tono: Option<f32>,
    pub duro: f32,
    pub huella: Option<Vec<f32>>,
    /// Donde se recuerdan los personajes de este juego.
    pub recuerdo: Option<PathBuf>,
    pub pid: u32,
    pub destino: String,
    pub voz: String,
    /// Volumen del juego mientras habla, 5 a 100.
    pub juego: u8,
}

struct Audio {
    n: u64,
    pid: u32,
    juego: u8,
    texto: String,
    muestras: Vec<f32>,
    hz: u32,
}

/// Qué falló: (escucha, frase que se quedó sin decir), o None si no cargó el modelo.
pub(crate) type Fallo = Arc<dyn Fn(Option<(u64, String)>, String) + Send + Sync>;

pub(crate) struct Hablador(Sender<Dicho>);

impl Hablador {
    pub(crate) fn arrancar(base: PathBuf, libro: PathBuf, fallo: Fallo) -> Result<Self, String> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new().name("rex-voces-hablar".into()).spawn(move || generar(&base, libro, rx, fallo)).map_err(|e| e.to_string())?;
        Ok(Hablador(tx))
    }

    pub(crate) fn decir(&self, d: Dicho) {
        let _ = self.0.send(d);
    }
}

fn generar(base: &Path, libro: PathBuf, rx: Receiver<Dicho>, fallo: Fallo) {
    let voz = match Voz::crear(base) {
        Ok(v) => v,
        Err(e) => return fallo(None, e),
    };
    // Sin cola propia: mientras suena una frase se genera la siguiente, y esa espera aquí.
    let (son, son_rx) = std::sync::mpsc::sync_channel::<Audio>(0);
    let f = fallo.clone();
    if let Err(e) = std::thread::Builder::new().name("rex-voces-altavoz".into()).spawn(move || altavoz(&libro, son_rx, f)) {
        return fallo(None, e.to_string());
    }
    let mut cola = VecDeque::new();
    loop {
        if cola.is_empty() {
            let Ok(d) = rx.recv() else { break };
            crate::voces::encolar(&mut cola, d);
        }
        while let Ok(d) = rx.try_recv() {
            crate::voces::encolar(&mut cola, d);
        }
        let Some(d) = cola.pop_front() else { continue };
        if d.n != ESCUCHA.load(Ordering::SeqCst) {
            continue;
        }
        let Some(texto) = limpiar(&d.texto) else { continue };
        let sid = crate::voces_quien::voz(d.recuerdo.as_deref(), d.huella.as_deref(), d.tono, d.duro, &d.voz);
        let v = velocidad(texto.chars().filter(|c| c.is_alphabetic()).count(), d.duro, !cola.is_empty());
        match voz.decir(&texto, sid, v, &d.destino) {
            Ok((muestras, hz)) => {
                if son.send(Audio { n: d.n, pid: d.pid, juego: d.juego, texto: d.texto, muestras, hz }).is_err() {
                    break;
                }
            }
            Err(e) => fallo(Some((d.n, d.texto)), e),
        }
    }
}

fn altavoz(libro: &Path, rx: Receiver<Audio>, fallo: Fallo) {
    // El `Bajito` se suelta antes que el candado (van en ese orden) y siempre en este hilo.
    let mut bajo: Option<(u32, rp::Bajito, MutexGuard<'static, ()>)> = None;
    loop {
        let a = if bajo.is_some() {
            match rx.recv_timeout(Duration::from_millis(300)) {
                Ok(a) => a,
                Err(RecvTimeoutError::Timeout) => {
                    bajo = None;
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else {
            let Ok(a) = rx.recv() else { break };
            a
        };
        let sigue = || ESCUCHA.load(Ordering::SeqCst) == a.n;
        // Con otra ventana delante no se empiezan frases nuevas.
        if !sigue() || rp::ventana_delante().is_none_or(|v| v.pid != a.pid) {
            bajo = None;
            continue;
        }
        if bajo.as_ref().is_none_or(|b| b.0 != a.pid) {
            drop(bajo.take());
            let candado = VOLUMEN.lock().unwrap_or_else(|e| e.into_inner());
            // Si no se puede bajar el juego, habla igual.
            bajo = rp::Bajito::poner(a.pid, f32::from(a.juego.clamp(5, 100)) / 100.0, libro).ok().map(|b| (a.pid, b, candado));
        }
        match rp::sonar(&a.muestras, a.hz, sigue) {
            Ok(()) if sigue() => {
                DOBLADAS.fetch_add(1, Ordering::SeqCst);
            }
            Ok(()) => bajo = None,
            Err(e) => fallo(Some((a.n, a.texto)), e),
        }
    }
}

/// Devuelve el volumen de un juego que quedó bajito. false = falta algo, o se está doblando ahora.
pub(crate) fn devolver(libro: &Path) -> bool {
    let _candado = match VOLUMEN.try_lock() {
        Ok(c) => c,
        Err(TryLockError::Poisoned(c)) => c.into_inner(),
        Err(TryLockError::WouldBlock) => return false,
    };
    rp::devolver_volumen(libro)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn que_idiomas_habla() {
        assert!(habla("es") && habla("en") && habla("pt-BR") && habla("ja"));
        assert!(!habla("zh") && !habla("zh-CN") && !habla("th") && !habla(""));
    }

    #[test]
    fn solo_se_dice_lo_que_se_lee() {
        assert_eq!(limpiar("♪ «Hola» *suspira*  (risas) amigo").as_deref(), Some("Hola suspira amigo"));
        assert_eq!(limpiar("（笑）♪ 123…"), None);
        assert_eq!(limpiar(&"a".repeat(500)).map(|s| s.len()), Some(300));
    }

    #[test]
    fn va_deprisa_solo_si_hace_falta() {
        assert_eq!(velocidad(10, 3.0, false), 1.05);
        assert_eq!(velocidad(200, 2.0, false), 1.45);
        assert_eq!(velocidad(10, 3.0, true), 1.3);
        assert!((velocidad(60, 3.0, false) - 1.173).abs() < 0.01);
    }

    #[test]
    fn el_pico_queda_en_su_sitio() {
        let mut m = vec![0.1, -0.2];
        normalizar(&mut m);
        assert_eq!(m, [0.425, -0.85]);
    }
}
