//! medias <a.ppm> <b.ppm> <sale.ppm> [verdad.ppm]: la imagen que REX pinta entre dos, y cuánto se parece a la de verdad.
use rex_ps1::grafica::{Grafica, Pedido};
fn leer(f: &str) -> (u32, u32, Vec<u8>) {
    let b = std::fs::read(f).unwrap();
    let mut c = b.splitn(4, |x| x.is_ascii_whitespace());
    let mut n = || std::str::from_utf8(c.next().unwrap()).unwrap().to_string();
    let (_, w, h): (_, u32, u32) = (n(), n().parse().unwrap(), n().parse().unwrap());
    (w, h, b[b.len() - (w * h * 3) as usize..].to_vec())
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ((w, h, x), (_, _, y)) = (leer(&a[1]), leer(&a[2]));
    let mut g = Grafica::nueva(&unsafe { std::mem::zeroed::<Pedido>() }, w, h).unwrap();
    // PARTE=.33: en qué parte del camino (de fábrica, la mitad).
    let parte = std::env::var("PARTE").ok().and_then(|x| x.parse().ok()).unwrap_or(0.5);
    let t = std::time::Instant::now();
    let r = g.probar_medias(w, h, parte, [&x, &y]).unwrap();
    println!("en {:?}, error de la gráfica {}", t.elapsed(), g.error());
    if let Some(v) = a.get(4) {
        let v = leer(v).2;
        let db = |r: &dyn Fn(usize) -> f64| { let e = (0..v.len()).map(|i| (r(i) - v[i] as f64).powi(2)).sum::<f64>() / v.len() as f64; 10.0 * (65025.0 / e.max(1e-9)).log10() };
        println!("parecido a la de verdad: REX {:.1} dB · mezclar sin más {:.1} dB · repetir {:.1} dB", db(&|i| r[i] as f64), db(&|i| (x[i] as f64 + y[i] as f64) / 2.0), db(&|i| y[i] as f64));
    }
    std::fs::write(&a[3], [format!("P6 {w} {h} 255\n").as_bytes(), &r].concat()).unwrap();
}
