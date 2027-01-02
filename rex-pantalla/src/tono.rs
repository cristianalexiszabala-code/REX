//! Lo agudo que habla alguien, para que el doblaje le ponga una voz parecida.

/// Tono medio de la voz en Hz (hombre ~80-165, mujer ~165-300). None si no se distingue (susurros, mucha música).
pub fn tono_de_voz(muestras: &[f32], hz: u32) -> Option<f32> {
    // A ~4 kHz sobra para el tono y cuesta 16 veces menos.
    let paso = (hz / 4000).max(1) as usize;
    let m: Vec<f32> = muestras.chunks_exact(paso).map(|c| c.iter().sum::<f32>() / paso as f32).collect();
    let hz = hz as f32 / paso as f32;
    let (corto, largo) = ((hz / 400.0) as usize, (hz / 70.0) as usize);
    let marco = largo * 2;
    let fuerza = |v: &[f32]| (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt();
    let marcos: Vec<&[f32]> = m.windows(marco + largo).step_by(marco / 2).collect();
    let tope = marcos.iter().map(|v| fuerza(v)).fold(0.0, f32::max);
    let mut tonos = Vec::new();
    for v in marcos.iter().filter(|v| tope > 0.001 && fuerza(v) > tope * 0.25) {
        let parecido: Vec<f32> = (0..=largo)
            .map(|d| {
                let (a, b) = (&v[..marco], &v[d..d + marco]);
                let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
                for (x, y) in a.iter().zip(b) {
                    ab += x * y;
                    aa += x * x;
                    bb += y * y;
                }
                ab / (aa * bb).sqrt().max(1e-9)
            })
            .collect();
        let mejor = parecido[corto..].iter().copied().fold(0.0, f32::max);
        if mejor < 0.6 {
            continue;
        }
        // El primer pico casi tan alto como el mejor: así no sale una octava por debajo.
        if let Some(d) = (corto.max(1)..largo).find(|&d| parecido[d] > mejor * 0.9 && parecido[d] >= parecido[d - 1] && parecido[d] >= parecido[d + 1]) {
            tonos.push(hz / d as f32);
        }
    }
    if tonos.len() < 4 {
        return None;
    }
    tonos.sort_by(f32::total_cmp);
    Some(tonos[tonos.len() / 2])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Algo como una cuerda vocal: varios armónicos, con un poco de ruido.
    fn voz(hz: f32) -> Vec<f32> {
        (0..32000)
            .map(|i| {
                let t = i as f32 / 16000.0;
                let s: f32 = (1..12).map(|k| (std::f32::consts::TAU * hz * k as f32 * t).sin() / k as f32).sum();
                s * 0.2 + ((i * 7919 % 1000) as f32 / 1000.0 - 0.5) * 0.05
            })
            .collect()
    }

    #[test]
    fn distingue_graves_y_agudas() {
        for hz in [90.0, 120.0, 200.0, 280.0] {
            let t = tono_de_voz(&voz(hz), 16000).unwrap();
            assert!((t / hz - 1.0).abs() < 0.08, "{hz} -> {t}");
        }
        assert_eq!(tono_de_voz(&[0.0; 16000], 16000), None);
        assert_eq!(tono_de_voz(&[], 16000), None);
    }
}
