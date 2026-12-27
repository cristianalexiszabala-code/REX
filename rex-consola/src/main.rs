// REX Consola — CAZU — GPL-3.0-or-later
// Reproductor de consolas en Rust: carga un núcleo libretro (.dll/.so) y una ROM del usuario.
// Uso: rex-consola <nucleo> <rom> [--sistema DIR] [--guardados DIR]
// Ratón: lápiz de la Nintendo DS.
// Teclas: flechas, Z=B X=A A=Y S=X Q=L W=R Enter=Start RShift=Select,
//         F5 guardar estado, F9 cargar estado, Espacio (mantener) = rápido, Esc = salir.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod juego;
mod nucleo;
mod pantalla;
mod pixeles;
mod sonido;

use minifb::{Key, KeyRepeat, MouseButton, MouseMode, Scale, ScaleMode, Window, WindowOptions};
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Some(p) = arg_valor(&args, "--pedido") {
        pantalla::nitida();
        if let Err(e) = juego::correr(&p) {
            println!("{}", serde_json::json!({ "evento": "fin", "error": e }));
            std::process::exit(1);
        }
        return;
    }
    if let Err(e) = correr() {
        eprintln!("REX Consola: {e}");
        // La ventana no tiene consola: REX lee este archivo para mostrar el error.
        if let Some(g) = arg_valor(&std::env::args().collect::<Vec<_>>(), "--guardados") {
            let _ = std::fs::write(g.join("rex-consola-error.txt"), &e);
        }
        std::process::exit(1);
    }
}

fn arg_valor(args: &[String], nombre: &str) -> Option<PathBuf> {
    args.iter().position(|a| a == nombre).and_then(|i| args.get(i + 1)).map(PathBuf::from)
}

fn correr() -> Result<(), String> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        return Err("uso: rex-consola <nucleo> <rom> [--sistema DIR] [--guardados DIR]".into());
    }
    let rom = PathBuf::from(&args[2]);
    let base = rom.parent().map(|p| p.to_path_buf()).unwrap_or_default();
    let sistema = arg_valor(&args, "--sistema").unwrap_or_else(|| base.clone());
    let guardados = arg_valor(&args, "--guardados").unwrap_or_else(|| base.join("REX_guardados"));
    let _ = std::fs::create_dir_all(&guardados);

    let mut n = nucleo::Nucleo::cargar(&PathBuf::from(&args[1]), &sistema, &guardados)?;
    let av = n.abrir_juego(&rom)?;
    let nombre = rom.file_stem().and_then(|s| s.to_str()).unwrap_or("juego").to_string();
    // Con la extensión: «Tetris.nes» y «Tetris.gb» no comparten partida. La primera vez se
    // aprovecha la partida guardada con el nombre de antes (sin extensión).
    let ext = rom.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let elegir = |fin: &str| {
        let (p, viejo) = (guardados.join(format!("{nombre}.{ext}.{fin}")), guardados.join(format!("{nombre}.{fin}")));
        let leer = if p.exists() { p.clone() } else { viejo };
        (p, leer)
    };
    let (srm, srm_leer) = elegir("srm");
    let (estado, _) = elegir("state");
    n.cargar_sram(&srm_leer);

    // Prueba sin ventana: REX_CONSOLA_PRUEBA=<cuadros> corre el juego y guarda una captura .ppm.
    if let Some(cuadros) = std::env::var("REX_CONSOLA_PRUEBA").ok().and_then(|v| v.parse::<u32>().ok()) {
        let mut muestras = 0;
        for i in 0..cuadros {
            nucleo::poner_botones(0, if i % 120 < 10 { 1 << 3 } else { 0 }); // pulsa Start de vez en cuando
            n.correr_cuadro();
            muestras += nucleo::sacar_sonido().len() / 2;
        }
        let (buf, w, h) = nucleo::cuadro_ultimo().ok_or("el núcleo no dibujó nada")?;
        let mut ppm = format!("P6 {w} {h} 255\n").into_bytes();
        for p in &buf { ppm.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]); }
        std::fs::write(guardados.join(format!("{nombre}_captura.ppm")), ppm).map_err(|e| e.to_string())?;
        n.guardar_estado(&estado);
        println!("núcleo={} imagen={w}x{h} fps={:.2} sonido={} Hz muestras={muestras} estado={}",
            n.nombre, av.timing.fps, av.timing.sample_rate, estado.exists());
        n.guardar_sram(&srm);
        return Ok(());
    }

    let audio = sonido::Sonido::abrir(av.timing.sample_rate);
    let mut mandos = gilrs::Gilrs::new().ok();

    let (w, h) = (av.geometry.base_width.max(1) as usize, av.geometry.base_height.max(1) as usize);
    // Lo más grande que quepa en 1280×720: con aumento fijo, las dos pantallas de la DS se salían.
    let aumento = (1280.0 / w as f64).min(720.0 / h as f64).max(1.0);
    let mut ventana = Window::new(
        &format!("REX Consola — {nombre} ({})", n.nombre),
        (w as f64 * aumento) as usize, (h as f64 * aumento) as usize,
        WindowOptions { resize: true, scale: Scale::X1, scale_mode: ScaleMode::AspectRatioStretch, ..Default::default() },
    ).map_err(|e| e.to_string())?;

    let cuadro = Duration::from_secs_f64(1.0 / av.timing.fps.clamp(10.0, 240.0));
    let mut siguiente = Instant::now();
    let mut imagen = (w, h);
    let sin_limpiar = guardados.join("pixeles_originales");
    let mut limpia = !sin_limpiar.exists();
    let mut ultimo_guardado = Instant::now();
    let mut fallo = Ok(());
    while ventana.is_open() && !ventana.is_key_down(Key::Escape) {
        // Entrada: teclado = jugador 1; cada mando conectado = un jugador (hasta 4), en el orden
        // en que se conectaron. Se puede enchufar o quitar un mando con el juego abierto.
        let mut b = [teclado(&ventana), 0, 0, 0];
        if let Some(g) = mandos.as_mut() {
            while g.next_event().is_some() {}
            for (i, (_, m)) in g.gamepads().take(4).enumerate() { b[i] |= mando(&m); }
        }
        for (p, x) in b.into_iter().enumerate() { nucleo::poner_botones(p, x); }
        // Ratón = lápiz de la Nintendo DS (clic izquierdo = tocar).
        let raton = ventana.get_mouse_pos(MouseMode::Pass).and_then(|(x, y)| punto(x, y, ventana.get_size(), imagen));
        nucleo::poner_puntero(raton, ventana.get_mouse_down(MouseButton::Left));
        if ventana.is_key_pressed(Key::F5, KeyRepeat::No) { n.guardar_estado(&estado); }
        if ventana.is_key_pressed(Key::F9, KeyRepeat::No) { n.cargar_estado(&elegir("state").1); }
        // F6: imagen limpia o los píxeles tal cual. Se acuerda para todos los juegos.
        if ventana.is_key_pressed(Key::F6, KeyRepeat::No) {
            limpia = !limpia;
            let _ = if limpia { std::fs::remove_file(&sin_limpiar) } else { std::fs::write(&sin_limpiar, "") };
        }
        let rapido = ventana.is_key_down(Key::Space);

        n.correr_cuadro();
        if let Some(a) = &audio { a.empujar(&nucleo::sacar_sonido(), rapido); } else { nucleo::sacar_sonido(); }
        if let Some((buf, fw, fh)) = nucleo::cuadro() {
            imagen = (fw, fh);
            // Si la ventana falla se sale por abajo, para no perder la partida.
            let lista = if limpia { pixeles::limpiar(&buf, fw, fh, ventana.get_size()) } else { None };
            let (buf, fw, fh) = lista.unwrap_or((buf, fw, fh));
            if let Err(e) = ventana.update_with_buffer(&buf, fw, fh) { fallo = Err(e.to_string()); break; }
        } else {
            ventana.update();
        }
        // La partida del cartucho se guarda sola si cambió: si se va la luz no se pierde todo.
        if ultimo_guardado.elapsed().as_secs() >= 5 {
            ultimo_guardado = Instant::now();
            n.guardar_sram(&srm);
        }
        // Ritmo: el sonido marca el paso; si no hay sonido, el reloj.
        if !rapido && audio.as_ref().is_none_or(|a| !a.lleno()) {
            siguiente += cuadro;
            let ahora = Instant::now();
            if siguiente > ahora { std::thread::sleep(siguiente - ahora); } else { siguiente = ahora; }
        } else {
            siguiente = Instant::now();
            while audio.as_ref().is_some_and(|a| a.lleno()) && !rapido { std::thread::sleep(Duration::from_millis(1)); }
        }
    }
    n.guardar_sram(&srm);
    fallo
}

/// Punto de la ventana → coordenadas libretro (-32767..32767) dentro de la imagen, que se ve
/// centrada y sin deformar. None si está en los bordes negros.
fn punto(x: f32, y: f32, ventana: (usize, usize), imagen: (usize, usize)) -> Option<(i16, i16)> {
    let (vw, vh, w, h) = (ventana.0 as f32, ventana.1 as f32, imagen.0 as f32, imagen.1 as f32);
    let e = (vw / w).min(vh / h);
    let (px, py) = ((x - (vw - w * e) / 2.0) / (w * e), (y - (vh - h * e) / 2.0) / (h * e));
    let a = |v: f32| ((v * 2.0 - 1.0) * 32767.0) as i16;
    ((0.0..=1.0).contains(&px) && (0.0..=1.0).contains(&py)).then(|| (a(px), a(py)))
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn el_raton_cae_en_la_imagen() {
        // Dos pantallas de DS (256×384) en una ventana ancha: la imagen ocupa 480×720 en el centro.
        let v = (1280, 720);
        assert_eq!(super::punto(640.0, 360.0, v, (256, 384)), Some((0, 0)));
        assert_eq!(super::punto(880.0, 720.0, v, (256, 384)), Some((32767, 32767)));
        assert_eq!(super::punto(100.0, 360.0, v, (256, 384)), None);
    }
}

// Bits = ids libretro del joypad (B=0 Y=1 SELECT=2 START=3 ARRIBA=4 ABAJO=5 IZQ=6 DER=7 A=8 X=9 L=10 R=11 L2=12 R2=13 L3=14 R3=15).
fn teclado(v: &Window) -> u16 {
    const MAPA: [(Key, u16); 12] = [
        (Key::Z, 0), (Key::A, 1), (Key::RightShift, 2), (Key::Enter, 3), (Key::Up, 4), (Key::Down, 5),
        (Key::Left, 6), (Key::Right, 7), (Key::X, 8), (Key::S, 9), (Key::Q, 10), (Key::W, 11),
    ];
    MAPA.iter().filter(|(k, _)| v.is_key_down(*k)).fold(0, |b, (_, i)| b | 1 << i)
}

/// La palanca izquierda también es la cruz: en las consolas chicas no hay otra.
fn mando(m: &gilrs::Gamepad) -> u16 {
    use gilrs::Axis;
    let mut b = botones(m);
    let (x, y) = (m.value(Axis::LeftStickX), m.value(Axis::LeftStickY));
    if y > 0.5 { b |= 1 << 4 } if y < -0.5 { b |= 1 << 5 }
    if x < -0.5 { b |= 1 << 6 } if x > 0.5 { b |= 1 << 7 }
    b
}

fn botones(m: &gilrs::Gamepad) -> u16 {
    use gilrs::Button as Bt;
    // Botón de abajo del mando = B de SNES, derecho = A (como en RetroArch).
    let mapa: [(Bt, u16); 16] = [
        (Bt::South, 0), (Bt::West, 1), (Bt::Select, 2), (Bt::Start, 3), (Bt::DPadUp, 4), (Bt::DPadDown, 5),
        (Bt::DPadLeft, 6), (Bt::DPadRight, 7), (Bt::East, 8), (Bt::North, 9), (Bt::LeftTrigger, 10),
        (Bt::RightTrigger, 11), (Bt::LeftTrigger2, 12), (Bt::RightTrigger2, 13), (Bt::LeftThumb, 14), (Bt::RightThumb, 15),
    ];
    mapa.iter().filter(|(x, _)| m.is_pressed(*x)).fold(0u16, |b, (_, i)| b | 1 << i)
}
