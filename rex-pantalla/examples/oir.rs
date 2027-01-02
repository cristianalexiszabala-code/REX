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

    // Doblaje: el juego baja y vuelve, el otro programa ni se entera, y REX no se oye a sí mismo.
    let libro = std::env::temp_dir().join("rex_volumen_prueba.txt");
    let medir = |ms: u64| {
        std::thread::sleep(Duration::from_millis(400));
        todo.lock().unwrap().clear();
        std::thread::sleep(Duration::from_millis(ms));
        todo.lock().unwrap().clone()
    };
    let bajito = Bajito::poner(v.pid, 0.25, &libro).expect("bajar el juego");
    assert!(libro.exists(), "no se apuntó el volumen");
    let b = tono(&medir(1500), mio);
    println!("bajito, lo que oye REX: {b:.4} ({:.2} de lo de antes)", b / x);
    assert!((b / x - 1.0).abs() < 0.1, "con el juego bajito REX lo oye distinto");
    // Lo que suena de verdad: el volumen quedó apuntado y puesto.
    println!("mezclador: {}", std::fs::read_to_string(&libro).unwrap().trim());
    let pito: Vec<f32> = (0..88_200).map(|i| (i as f32 * 2500.0 * std::f32::consts::TAU / 44_100.0).sin() * 0.5).collect();
    todo.lock().unwrap().clear();
    let t = Instant::now();
    sonar(&pito, 44_100, || true).expect("sonar");
    let (d, m) = (t.elapsed(), todo.lock().unwrap().clone());
    println!("sonar 2 s: {d:?} · REX dentro de lo que oye: {:.5}", tono(&m, 2500.0));
    assert!((1.9..2.8).contains(&d.as_secs_f32()), "no sonó a su ritmo");
    assert!(tono(&m, 2500.0) < 0.002, "REX se oye a sí mismo");
    let t = Instant::now();
    sonar(&pito, 44_100, || t.elapsed().as_millis() < 300).expect("sonar");
    assert!(t.elapsed().as_millis() < 600, "no se calló al pedirlo");
    drop(bajito);
    assert!(!libro.exists(), "el apunte no se borró");
    let y = tono(&medir(1500), mio);
    println!("de vuelta: {y:.4}");
    assert!((y / x - 1.0).abs() < 0.1, "el juego no volvió a su volumen");
    // Como si REX hubiera muerto con el juego bajito.
    std::mem::forget(Bajito::poner(v.pid, 0.25, &libro).expect("bajar otra vez"));
    assert!(devolver_volumen(&libro) && !libro.exists(), "no lo devolvió tras un cierre a la fuerza");
    let y = tono(&medir(1500), mio);
    assert!((y / x - 1.0).abs() < 0.1, "el juego quedó bajito: {y:.4}");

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
