//! Prueba de verdad en Windows: `prueba <título de la ventana> <idioma> <texto que debe leer> <carpeta de fotos>`.
//! Sale con error si no lee el texto, si los carteles salen en la captura o si un atajo no llega.

#[cfg(not(windows))]
fn main() {}

#[cfg(windows)]
fn main() {
    use rex_pantalla::*;
    use std::time::{Duration, Instant};
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext};
    use windows::Win32::UI::Input::KeyboardAndMouse::{KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, keybd_event};
    use windows::Win32::UI::WindowsAndMessaging::*;
    use windows::core::{HSTRING, w};

    let a: Vec<String> = std::env::args().collect();
    let _ = unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let h = unsafe { FindWindowW(None, &HSTRING::from(a[1].as_str())) }.expect("no está la ventana");
    let v = ventana(h.0 as isize).expect("ventana sin datos");
    println!("ventana {:?} · lectores {:?}", v.rect, instalados());

    let t = Instant::now();
    let foto = capturar(v.id, v.rect).expect("captura");
    println!("captura {}x{}: {:?}", foto.w, foto.h, t.elapsed());
    guardar(&foto, &format!("{}/{}_juego.bmp", a[4], a[2]));
    let t = Instant::now();
    let huella1 = huella(&foto);
    println!("huella: {:?}", t.elapsed());
    let mut leido = vec![];
    for _ in 0..2 {
        let t = Instant::now();
        leido = leer(&foto, &a[2]).expect("lector");
        println!("lector: {:?}", t.elapsed());
    }
    for l in &leido {
        println!("  {:?} «{}»", l.rect, l.texto);
    }
    let junto: String = leido.iter().map(|l| l.texto.as_str()).collect::<Vec<_>>().join(" ");
    assert!(junto.contains(&a[3]), "no leyó «{}»", a[3]);

    let carteles = leido
        .iter()
        .map(|l| Cartel {
            rect: Rect { x: v.rect.x + l.rect.x, y: v.rect.y + l.rect.y, ..l.rect },
            texto: "El rey demonio despertó otra vez y nadie en el pueblo quiso creerme.".into(),
            letra: l.rect.h,
        })
        .collect();
    let esconde = se_esconde_de_capturas();
    mostrar(v.rect, carteles);
    std::thread::sleep(Duration::from_millis(500));
    assert!(viendo());
    let con = capturar(v.id, v.rect).expect("captura con carteles");
    let c = cambio(&huella1, &huella(&con));
    println!("se esconde de capturas: {esconde} · cambio con carteles: {c}");
    assert!(!esconde || c < 0.003, "los carteles salen en la captura");
    // Para la foto de prueba sí se dejan ver.
    unsafe {
        let capa = FindWindowW(w!("REXCarteles"), None).expect("capa");
        let _ = SetWindowDisplayAffinity(capa, WDA_NONE);
    }
    std::thread::sleep(Duration::from_millis(500));
    let con = capturar(v.id, v.rect).expect("captura visible");
    assert!(cambio(&huella1, &huella(&con)) > 0.003, "los carteles no se ven");
    guardar(&con, &format!("{}/{}_carteles.bmp", a[4], a[2]));
    ocultar();
    std::thread::sleep(Duration::from_millis(400));
    let sin = cambio(&huella1, &huella(&capturar(v.id, v.rect).expect("captura al final")));
    println!("cambio tras ocultar: {sin}");
    assert!(!viendo() && sin < 0.003);

    let (tx, rx) = std::sync::mpsc::channel();
    for _ in 0..2 {
        // Dos veces: al soltarlo, el mismo atajo queda libre enseguida.
        let tx = tx.clone();
        let teclas = Teclas::escuchar(vec![(false, true, false, 0x54), (false, true, false, 0x59)], move |n| tx.send(n).unwrap());
        let _t = teclas.unwrap_or_else(|m| panic!("atajos ocupados: {m:?}"));
        let k = |vk, f: KEYBD_EVENT_FLAGS| unsafe { keybd_event(vk, 0, f, 0) };
        let baja = KEYBD_EVENT_FLAGS(0);
        k(0x12, baja);
        k(0x59, baja);
        k(0x59, KEYEVENTF_KEYUP);
        k(0x12, KEYEVENTF_KEYUP);
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)), Ok(1), "el atajo no llegó");
    }
    println!("TODO BIEN");
}

#[cfg(windows)]
fn guardar(i: &rex_pantalla::Imagen, ruta: &str) {
    let mut b = b"BM".to_vec();
    b.extend((54 + i.px.len() as u32).to_le_bytes());
    b.extend([0; 4]);
    b.extend(54u32.to_le_bytes());
    b.extend(40u32.to_le_bytes());
    b.extend(i.w.to_le_bytes());
    b.extend((-i.h).to_le_bytes());
    b.extend([1, 0, 32, 0]);
    b.extend([0; 24]);
    b.extend(&i.px);
    std::fs::write(ruta, b).expect("no pude guardar la foto");
}
