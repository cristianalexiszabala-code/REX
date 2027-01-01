//! Prueba de verdad en Windows: `oir <título de la ventana> <tono que debe oír> <tono de otro programa> <foto.bmp>`.
//! Falla si no oye al «juego», si se cuela el otro programa, si no llegan ceros al callar o si el subtítulo no sale.

#[cfg(not(windows))]
fn main() {}

/// Fuerza de un tono (Goertzel), de 0 a ~1.
#[cfg(windows)]
fn tono(m: &[f32], hz: f64) -> f64 {
    let w = 2.0 * std::f64::consts::PI * hz / rex_pantalla::HZ as f64;
    let (mut a, mut b) = (0.0, 0.0);
    for (i, s) in m.iter().enumerate() {
        a += *s as f64 * (w * i as f64).cos();
        b += *s as f64 * (w * i as f64).sin();
    }
    (a * a + b * b).sqrt() * 2.0 / m.len().max(1) as f64
}

#[cfg(windows)]
fn main() {
    use rex_pantalla::*;
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{HSTRING, w};

    let a: Vec<String> = std::env::args().collect();
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let h = unsafe { FindWindowW(None, &HSTRING::from(a[1].as_str())) }.expect("no está la ventana");
    let v = ventana(h.0 as isize).expect("ventana sin datos");
    let (mio, otro): (f64, f64) = (a[2].parse().unwrap(), a[3].parse().unwrap());

    let todo = Arc::new(Mutex::new(Vec::<f32>::new()));
    let t2 = todo.clone();
    let t = Instant::now();
    let oido = Oido::abrir(v.pid, move |m| t2.lock().unwrap().extend_from_slice(m)).expect("oír el juego");
    println!("abrir: {:?}", t.elapsed());
    std::thread::sleep(Duration::from_secs(4));
    let m = todo.lock().unwrap().clone();
    let (x, y) = (tono(&m, mio), tono(&m, otro));
    println!("{} muestras en 4 s · juego {x:.4} · otro programa {y:.4}", m.len());
    assert!((56_000..=72_000).contains(&m.len()), "ritmo malo");
    assert!(x > 0.02, "no oye al juego");
    assert!(y < x / 50.0, "se cuela el otro programa");

    subtitular(v.rect, "¡Prueba de subtítulo! El rey demonio despertó otra vez y nadie en el pueblo quiso creerme.", false);
    std::thread::sleep(Duration::from_millis(500));
    unsafe {
        let capa = FindWindowW(w!("REXSubtitulos"), None).expect("subtítulo");
        assert!(IsWindowVisible(capa).as_bool());
        let _ = SetWindowDisplayAffinity(capa, WDA_NONE);
        std::thread::sleep(Duration::from_millis(400));
        let f = capturar(v.id, v.rect).expect("foto");
        let mut b = Vec::new();
        b.extend_from_slice(b"BM");
        for n in [54 + f.px.len() as u32, 0, 54, 40, f.w as u32, (-f.h) as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            b.extend_from_slice(&n.to_le_bytes());
        }
        b.extend_from_slice(&f.px);
        std::fs::write(&a[4], b).unwrap();
        quitar_subtitulo();
        std::thread::sleep(Duration::from_millis(300));
        assert!(!IsWindowVisible(capa).as_bool(), "el subtítulo no se quitó");
        let _ = PostMessageW(Some(h), WM_CLOSE, Default::default(), Default::default());
    }
    std::thread::sleep(Duration::from_secs(3)); // el juego ya no está
    todo.lock().unwrap().clear();
    std::thread::sleep(Duration::from_secs(2));
    let m = todo.lock().unwrap().clone();
    let pico = m.iter().fold(0f32, |a, s| a.max(s.abs()));
    println!("callado: {} muestras en 2 s · pico {pico} · ¿sigue la ventana? {}", m.len(), ventana(v.id).is_some());
    assert!((24_000..=40_000).contains(&m.len()), "al callar tiene que seguir el ritmo");
    assert!(pico < 0.001, "al callar tiene que llegar silencio");
    drop(oido);
    println!("BIEN");
}
