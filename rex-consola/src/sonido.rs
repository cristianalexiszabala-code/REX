// REX Consola — CAZU — GPL-3.0-or-later
// Sonido con cpal: cola compartida y cambio de frecuencia simple (lineal).
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub struct Sonido {
    cola: Arc<Mutex<VecDeque<i16>>>,
    razon: f64, // muestras del núcleo por muestra de la tarjeta
    limite: usize,
    _flujo: cpal::Stream,
}

impl Sonido {
    pub fn abrir(frecuencia_nucleo: f64) -> Option<Self> {
        let disp = cpal::default_host().default_output_device()?;
        let cfg = disp.default_output_config().ok()?;
        let canales = cfg.channels() as usize;
        let frec = cfg.sample_rate().0 as f64;
        let cola = Arc::new(Mutex::new(VecDeque::<i16>::with_capacity(32768)));
        let c2 = cola.clone();
        let mut ultimo = [0f32; 2];
        let mut sacar = move |canales: usize, n: usize, poner: &mut dyn FnMut(usize, f32)| {
            let mut q = c2.lock().unwrap();
            for m in 0..n / canales {
                if q.len() >= 2 {
                    ultimo = [q.pop_front().unwrap() as f32 / 32768.0, q.pop_front().unwrap() as f32 / 32768.0];
                }
                for c in 0..canales { poner(m * canales + c, ultimo[c.min(1)]); }
            }
        };
        let formato = cfg.sample_format();
        let conf: cpal::StreamConfig = cfg.into();
        // La mayoría de tarjetas usan f32; algunas en Windows piden i16.
        let flujo = match formato {
            cpal::SampleFormat::I16 => disp.build_output_stream(&conf,
                move |s: &mut [i16], _| { let n = s.len(); sacar(canales, n, &mut |i, v| s[i] = (v * 32767.0) as i16) },
                |e| eprintln!("sonido: {e}"), None),
            _ => disp.build_output_stream(&conf,
                move |s: &mut [f32], _| { let n = s.len(); sacar(canales, n, &mut |i, v| s[i] = v) },
                |e| eprintln!("sonido: {e}"), None),
        }.ok()?;
        flujo.play().ok()?;
        Some(Sonido { cola, razon: frecuencia_nucleo.max(8000.0) / frec, limite: (frec * 0.08) as usize * 2, _flujo: flujo })
    }

    /// Pasa el sonido de un cuadro a la frecuencia de la tarjeta y lo pone en la cola.
    pub fn empujar(&self, muestras: &[i16], rapido: bool) {
        let entrada = muestras.len() / 2;
        if entrada == 0 { return; }
        let mut q = self.cola.lock().unwrap();
        if rapido && q.len() > self.limite { return; } // en modo rápido se salta sonido
        let mut pos = 0.0;
        while (pos as usize) < entrada {
            let i = pos as usize;
            let j = (i + 1).min(entrada - 1);
            let t = pos - i as f64;
            for c in 0..2 {
                let a = muestras[i * 2 + c] as f64;
                let b = muestras[j * 2 + c] as f64;
                q.push_back((a + (b - a) * t) as i16);
            }
            pos += self.razon;
        }
    }

    /// Qué tan llena está la cola, de 0 a 100 (100 = lo más que se deja juntar).
    pub fn nivel(&self) -> u32 { self.cola.lock().map(|q| (q.len() * 100 / self.limite.max(1)).min(100) as u32).unwrap_or(50) }
    /// En pausa: que no quede sonando lo último.
    pub fn callar(&self) { if let Ok(mut q) = self.cola.lock() { q.clear() } }

    pub fn lleno(&self) -> bool { self.cola.lock().map(|q| q.len() > self.limite).unwrap_or(false) }
}
