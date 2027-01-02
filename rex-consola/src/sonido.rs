// REX Consola — CAZU — GPL-3.0-or-later
// Sonido con cpal: cola compartida y cambio de frecuencia simple (lineal), sin costuras entre un cuadro y el siguiente.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

pub struct Sonido {
    cola: Arc<Mutex<VecDeque<i16>>>,
    razon: f64, // muestras del núcleo por muestra de la tarjeta
    limite: usize,
    costura: Mutex<Costura>,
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
        // Si se vacía, espera a juntar 20 ms: mejor un silencio corto que un chasquido por cada cuadro.
        let (mut espera, junta) = (true, (frec * 0.02) as usize * 2);
        let mut sacar = move |canales: usize, n: usize, poner: &mut dyn FnMut(usize, f32)| {
            let mut q = c2.lock().unwrap();
            if espera && q.len() >= junta { espera = false }
            for m in 0..n / canales {
                if !espera && q.len() >= 2 {
                    ultimo = [q.pop_front().unwrap() as f32 / 32768.0, q.pop_front().unwrap() as f32 / 32768.0];
                } else {
                    espera = true;
                    ultimo = ultimo.map(|x| x * 0.995); // se apaga suave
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
        Some(Sonido { cola, razon: frecuencia_nucleo.max(8000.0) / frec, limite: (frec * 0.08) as usize * 2, costura: Default::default(), _flujo: flujo })
    }

    /// Pasa el sonido de un cuadro a la frecuencia de la tarjeta y lo pone en la cola.
    pub fn empujar(&self, muestras: &[i16], rapido: bool) {
        let entrada = muestras.len() / 2;
        if entrada == 0 { return; }
        let mut q = self.cola.lock().unwrap();
        if rapido && q.len() > self.limite { return; } // en modo rápido se salta sonido
        self.costura.lock().unwrap().pasar(muestras, self.razon, &mut q);
    }

    /// Qué tan llena está la cola, de 0 a 100 (100 = 120 ms). La meta es la mitad.
    pub fn nivel(&self) -> u32 { self.cola.lock().map(|q| (q.len() * 100 / (self.limite * 3 / 2).max(1)).min(100) as u32).unwrap_or(50) }
    /// En pausa: que no quede sonando lo último.
    pub fn callar(&self) { if let Ok(mut q) = self.cola.lock() { q.clear() } }

    pub fn lleno(&self) -> bool { self.cola.lock().map(|q| q.len() > self.limite).unwrap_or(false) }
}

/// Dónde quedó el cambio de frecuencia: empezar de cero en cada cuadro dejaba un chasquido en cada unión.
#[derive(Default)]
struct Costura { pos: f64, antes: [i16; 2] }

impl Costura {
    /// `pos` va desde la última muestra del cuadro anterior (0) hasta la última de este.
    fn pasar(&mut self, m: &[i16], razon: f64, q: &mut VecDeque<i16>) {
        let n = m.len() / 2;
        while self.pos < n as f64 {
            let (i, t) = (self.pos as usize, self.pos.fract());
            for c in 0..2 {
                let a = if i == 0 { self.antes[c] } else { m[(i - 1) * 2 + c] } as f64;
                q.push_back((a + (m[i * 2 + c] as f64 - a) * t) as i16);
            }
            self.pos += razon;
        }
        self.pos -= n as f64;
        self.antes = [m[n * 2 - 2], m[n * 2 - 1]];
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn da_lo_mismo_por_partes_que_de_una() {
        let m: Vec<i16> = (0..4410).flat_map(|i| { let v = ((i as f64 * 0.0627).sin() * 9000.0) as i16; [v, -v] }).collect();
        let (mut una, mut partes) = (VecDeque::new(), VecDeque::new());
        Costura::default().pasar(&m, 0.91875, &mut una);
        let mut c = Costura::default();
        for t in m.chunks(734) { c.pasar(t, 0.91875, &mut partes) }
        assert_eq!(una.len(), partes.len());
        assert!((una.len() as i64 / 2 - 4800).abs() < 3);
        let v: Vec<i16> = partes.iter().step_by(2).copied().collect();
        assert!(v.windows(2).skip(2).all(|w| (w[1] as i32 - w[0] as i32).abs() < 560), "hay un salto");
    }
}
