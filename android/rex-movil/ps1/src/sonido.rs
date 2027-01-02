//! Sonido sin cortes cuando el celular no alcanza la velocidad del juego. Si el juego va al 80 %, cada segundo faltan 200 ms de
//! sonido y el altavoz se queda callado muchas veces: se oye roto. Aquí el sonido se alarga repitiendo ondas enteras (5 a 20 ms)
//! donde mejor casan, sin cambiar el tono. A velocidad completa no se toca ni una muestra. Firmado: CAZU

const CRUCE: usize = 256;      // muestras que dura la unión
const ATRAS: (usize, usize) = (220, 900);
const TOPE: f64 = 2.5;         // por debajo del 40 % ya no hay con qué tapar

#[derive(Default)]
pub struct Parejo { antes: Vec<i16>, debe: f64, sono: f64, paso: f64, hora: i64, pub estira: f64 }

impl Parejo {
    /// `en`: lo que queda por sonar; `caben`: lo que le cabe al altavoz (en muestras); `ahora` en ns.
    pub fn pasar(&mut self, m: &[i16], en: f64, caben: f64, hz: f64, ahora: i64) -> Vec<i16> {
        let t = (ahora - self.hora) as f64 / 1e9;
        self.hora = ahora;
        // Primera vez, o vuelve de una pausa: no cuenta para la velocidad.
        if !(0.0..0.5).contains(&t) { (self.sono, self.paso) = (0.0, 0.0) } else {
            let olvida = (-t / 0.5).exp();
            self.sono = self.sono * olvida + (m.len() / 2) as f64 / hz;
            self.paso = self.paso * olvida + t;
        }
        let va = if self.paso < 0.1 { 1.0 } else { (self.sono / self.paso).clamp(0.3, 1.0) };
        // Con sonido de sobra no se alarga: si no, el ritmo del juego lo vería lleno y frenaría.
        let falta = ((0.6 - en / caben) / 0.15).clamp(0.0, 1.0);
        self.estira = if va > 0.985 && en / caben > 0.3 { 1.0 } else { (1.0 + (1.0 / va - 1.0 + 0.1) * falta).min(TOPE) };
        let mut r = Vec::with_capacity(m.len() * 2);
        if self.estira == 1.0 { self.debe = 0.0; r.extend_from_slice(m) } else { self.alargar(m, &mut r) }
        self.antes.extend_from_slice(m);
        let sobra = self.antes.len().saturating_sub(ATRAS.1 * 2);
        self.antes.drain(..sobra);
        r
    }

    fn alargar(&mut self, m: &[i16], r: &mut Vec<i16>) {
        let base = self.antes.len() / 2;
        let todo = [&self.antes[..], m].concat();
        let n = todo.len() / 2;
        let (mut i, mut cobrado) = (base, base); // `i`: lo que sigue por sonar
        while i < n {
            let hasta = (i + CRUCE).min(n);
            if hasta > cobrado { self.debe += (hasta - cobrado) as f64 * (self.estira - 1.0); cobrado = hasta }
            if self.debe < ATRAS.0 as f64 || i + CRUCE > n || i <= ATRAS.0 { r.extend_from_slice(&todo[i * 2..hasta * 2]); i = hasta; continue }
            let k = casa(&todo, i);
            for x in 0..CRUCE { for c in 0..2 {
                let (a, b, t) = (todo[(i + x) * 2 + c] as i32, todo[(i - k + x) * 2 + c] as i32, x as i32);
                r.push(((a * (CRUCE as i32 - t) + b * t) / CRUCE as i32) as i16);
            } }
            i = i + CRUCE - k;
            self.debe -= k as f64;
        }
    }
}

/// Cuánto hay que volver atrás desde `i` para que la onda siga como iba.
fn casa(t: &[i16], i: usize) -> usize {
    let mono = |p: usize| t[p * 2] as i64 + t[p * 2 + 1] as i64;
    let parecido = |k: usize, salto: usize| {
        let (mut ab, mut bb) = (0i64, 1i64);
        for x in (0..CRUCE).step_by(salto) { let (a, b) = (mono(i + x), mono(i + x - k)); ab += a * b; bb += b * b }
        ab as f64 / (bb as f64).sqrt()
    };
    let mejor = |l: &mut dyn Iterator<Item = usize>, salto| l.map(|k| (parecido(k, salto), k)).fold((f64::MIN, ATRAS.0), |a, b| if b.0 > a.0 { b } else { a }).1;
    let tope = ATRAS.1.min(i);
    let k = mejor(&mut (ATRAS.0..=tope).step_by(4), 4);
    mejor(&mut (k.saturating_sub(3).max(ATRAS.0)..=(k + 3).min(tope)), 1)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    const HZ: f64 = 44100.0;

    /// El lazo de RexPs1.kt con reloj simulado y un altavoz que saca 20 ms de golpe, como Android.
    /// `tarda(n)`: lo que le cuesta al celular hacer el cuadro n, en ms. Devuelve (ms callados por segundo, cortes, mayor salto, muestras puestas y dadas).
    fn lazo(tarda: impl Fn(u32) -> f64, parejo: bool, crece: bool) -> (f64, u32, i32, usize, usize) {
        let cuadro = 1e9 / 60.0;
        let (mut caben, mut ahora, mut sig, mut medio) = (HZ / 60.0 * 8.0, 0f64, 0f64, cuadro);
        let (mut puso, mut sono, mut golpe, mut callado, mut cortes, mut corto) = (0f64, 0f64, 0f64, 0f64, 0u32, false);
        let (mut p, mut todo, mut dio, mut fase, mut sobra) = (Parejo::default(), vec![], 0, 0f64, 0f64);
        let mut vistos = 0;
        for n in 0..1800u32 {
            macro_rules! suena { () => { while ahora - golpe >= 2e7 { golpe += 2e7; if n > 8 { let q = HZ * 0.02; let d = q.min(puso - sono); sono += d; if d < q { callado += q - d; if !corto { cortes += 1 } } corto = d < q } } } }
            suena!();
            if crece && n % 60 == 0 && cortes > vistos { vistos = cortes; caben = (caben + HZ / 30.0).min(HZ / 60.0 * 16.0) }
            let en = puso - sono;
            sig = f64::max(sig + medio * (1.0 + ((en / caben - 0.7) * 0.1).clamp(-0.05, 0.05)), ahora - medio * 4.0);
            ahora += tarda(n) * 1e6;
            sobra += HZ / 60.0; let c = sobra as usize; sobra -= c as f64;
            let s: Vec<i16> = (0..c).flat_map(|_| { fase += 0.0627; let v = (fase.sin() * 6000.0 + (fase * 2.52).sin() * 3000.0) as i16; [v, v] }).collect();
            if sig > ahora { ahora = sig }
            medio = (medio + (c as f64 * 1e9 / HZ - medio) * 0.05).clamp(5e6, 1e8);
            suena!();
            let d = if parejo { p.pasar(&s, puso - sono, caben, HZ, ahora as i64) } else { s };
            let falta = d.len() as f64 / 2.0 - (caben - (puso - sono));
            if falta > 0.0 { ahora += falta / HZ * 1e9; suena!() }
            puso += d.len() as f64 / 2.0; dio += c;
            todo.extend(d.iter().step_by(2).copied());
        }
        let salto = todo.windows(2).map(|w| (w[1] as i32 - w[0] as i32).abs()).max().unwrap();
        (callado / HZ * 1e3 / (ahora / 1e9), cortes, salto, todo.len(), dio)
    }

    #[test]
    fn a_velocidad_completa_no_toca_nada() {
        let (callado, cortes, _, puso, dio) = lazo(|_| 9.0, true, true);
        assert_eq!((callado, cortes, puso), (0.0, 0, dio));
    }

    #[test]
    fn lento_no_se_corta() {
        for v in [97.0, 95.0, 90.0, 80.0, 65.0, 50.0] {
            let (a, b) = (lazo(|_| 1666.7 / v, false, false), lazo(|_| 1666.7 / v, true, true));
            println!("al {v} %: antes {:.0} ms callados por segundo y {} cortes en 30 s; ahora {:.1} y {}; salto {} → {}", a.0, a.1, b.0, b.1, a.2, b.2);
            assert!(b.1 <= 3 && b.0 < 5.0, "al {v} %: {b:?}");
            assert!(b.2 < 1100, "hay un chasquido al {v} %: {}", b.2);
        }
    }

    #[test]
    fn tirones_sueltos() {
        // Un cuadro largo cada 3 s, como al guardar o al preparar la gráfica.
        for t in [80.0, 120.0, 160.0] {
            let f = |n: u32| if n % 180 == 100 { t } else { 9.0 };
            let (a, b) = (lazo(f, false, false), lazo(f, true, true));
            println!("tirón de {t} ms: antes {} cortes, ahora {}", a.1, b.1);
            assert!(b.1 <= a.1 && b.1 <= 4, "{b:?}");
        }
    }

    #[test]
    fn vuelve_a_la_normalidad() {
        let (.., puso, dio) = lazo(|n| if n < 300 { 25.0 } else { 9.0 }, true, true);
        let (.., otra, suya) = lazo(|n| if n < 300 { 25.0 } else { 9.0 }, true, false);
        // Lo alargado es lo de los primeros 300 cuadros (la mitad de más) y poco más: después no se queda alargando.
        for (p, d) in [(puso, dio), (otra, suya)] { let mas = (p - d) as f64 / 735.0; assert!((100.0..200.0).contains(&mas), "{mas} cuadros de más") }
    }
}
