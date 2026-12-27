//! Prueba sin pantalla: correr <núcleo.so> <juego> <cuadros> <salida.ppm> [calidad]. Los archivos vecinos del juego también se ofrecen.
use rex_ps1::nucleo::{poner_pintor, Partida, Pedido};
use std::sync::{Arc, Mutex};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let juego = std::path::Path::new(&a[2]);
    let lista = std::fs::read_dir(juego.parent().unwrap()).unwrap().flatten().filter(|e| e.path().is_file())
        .map(|e| (e.file_name().to_string_lossy().into_owned(), std::fs::File::open(e.path()).unwrap())).collect();
    let p = Pedido { ruta: None, nucleo: a[1].clone().into(), datos: std::env::temp_dir().join("rex_ps1_datos"), rapidas: std::env::var("RAPIDAS").unwrap_or_default(), titulo: "Juego de prueba".into(), id: "prueba".into(), consola: std::env::var("CONSOLA").unwrap_or_default(),
        principal: juego.file_name().unwrap().to_string_lossy().into(), calidad: a.get(5).cloned().unwrap_or_default(), ajustes: std::env::var("AJUSTES").ok().map(|x| serde_json::from_str(&x).unwrap()).unwrap_or_default() };
    let ultimo = Arc::new(Mutex::new((vec![], 0usize, 0usize, 0u32)));
    let u = ultimo.clone();
    poner_pintor(Some(Box::new(move |c| {
        let mut o = vec![];
        for y in 0..c.alto { for x in 0..c.ancho {
            let i = y * c.salto + x * if c.formato == 1 { 4 } else { 2 };
            if c.formato == 1 { o.extend([c.datos[i + 2], c.datos[i + 1], c.datos[i]]) } else {
                let p = u16::from_le_bytes([c.datos[i], c.datos[i + 1]]);
                o.extend(if c.formato == 2 { [(p >> 11 << 3) as u8, (p >> 5 << 2) as u8, (p << 3) as u8] } else { [(p >> 10 << 3) as u8, (p >> 5 << 3) as u8, (p << 3) as u8] });
            }
        } }
        let n = u.lock().unwrap().3 + 1;
        *u.lock().unwrap() = (o, c.ancho, c.alto, n);
    })));
    let mut j = Partida::abrir(p, lista).expect("abrir");
    // PROPIA=1: PS1 también por la gráfica, como en el PC o con los filtros de REX.
    if std::env::var("PROPIA").is_ok() { j.con_grafica_propia().unwrap() }
    println!("av {:?} discos {:?}", j.av(), j.discos());
    // ENTRAR=1: «Seguir donde quedaste» nada más abrir, con lo que dejó la corrida anterior.
    if std::env::var("ENTRAR").is_ok() { let t = std::time::Instant::now(); println!("entrar {:?} en {:?}", j.cargar_rapida(1), t.elapsed()) }
    // PPSSPP abre el juego en otro hilo: sin esta espera los cuadros se gastan antes de que arranque.
    for _ in 0..1500 { if j.arranco() { break } j.cuadro(0, [0; 4], 50); std::thread::sleep(std::time::Duration::from_millis(10)); }
    // MEDIAS=120: con «ventana» e imágenes intermedias para una pantalla de esos Hz.
    let medias = std::env::var("MEDIAS").ok().and_then(|x| x.parse::<u32>().ok());
    if let Some(hz) = medias { rex_ps1::grafica::poner_hz(hz); rex_ps1::grafica::poner_ventana(1) }
    // VENTANA=1: como en el celular, llevando cada imagen a una ventana (que aquí no se ve).
    if std::env::var("VENTANA").is_ok() { rex_ps1::grafica::poner_ventana(1) }
    let mut peor = std::time::Duration::ZERO;
    let (t, mut s, n) = (std::time::Instant::now(), 0, a[3].parse::<u32>().unwrap());
    for i in 0..n { if medias.is_some() { rex_ps1::nucleo::poner_hora(1_000_000_000 + i as i64 * 16_683_333); } let c = std::time::Instant::now(); s += j.cuadro(0, [0; 4], if i % 2 == 0 { 10 } else { 90 }).len() / 2; peor = peor.max(c.elapsed()) }
    println!("{n} cuadros en {:?}, {s} muestras de sonido, dibujados {}, el cuadro más largo {peor:?}", t.elapsed(), ultimo.lock().unwrap().3);
    if medias.is_some() { println!("imágenes intermedias: {} de {}", rex_ps1::grafica::INVENTADAS.load(std::sync::atomic::Ordering::SeqCst), j.pintados()) }
    // MEDIO=archivo: la última imagen intermedia, para mirarla (Vulkan; la de OpenGL se prueba con medias.rs).
    if let (Ok(f), Some((w, h, _)), Some(b)) = (std::env::var("MEDIO"), j.foto(), j.foto_del_medio()) { std::fs::write(f, [format!("P6 {w} {h} 255\n").as_bytes(), &b].concat()).unwrap() }
    if let Some(x) = j.aviso() { println!("aviso: {x}") }
    // CUENTA=dirección: vueltas que da un programa de prueba, para medir cuánto procesador rinde el emulador.
    if let Some(d) = std::env::var("CUENTA").ok().and_then(|x| u32::from_str_radix(&x, 16).ok()) {
        let v = |j: &Partida| u32::from_le_bytes(j.ram().unwrap().leer(d, 4).unwrap().try_into().unwrap());
        let (a, t, mut m) = (v(&j), std::time::Instant::now(), 0);
        while t.elapsed().as_secs() < 5 { j.rapido(true); m += j.cuadro(0, [0; 4], 50).len() / 2 }
        println!("procesador: {:.2} M vueltas/s, velocidad {:.0} %", v(&j).wrapping_sub(a) as f64 / 1e6 / t.elapsed().as_secs_f64(), m as f64 / 441.0 / t.elapsed().as_secs_f64());
    }
    // MARCA=dirección: lo que cuenta el juego libre de prueba de PS2 (android/ps2/banco/juego.c).
    let marca = std::env::var("MARCA").ok().and_then(|x| u32::from_str_radix(&x, 16).ok());
    let banco = |j: &Partida| if let Some(d) = marca { let b = j.ram().unwrap().leer(d, 28).unwrap(); println!("juego {:?} [cuadros, sectores leídos, vueltas libres, fallos, sonido] {:?}", String::from_utf8_lossy(&b[..7]), b[8..].chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect::<Vec<_>>()) };
    banco(&j);
    println!("con la gráfica {} · se cerró {}", j.pintados(), j.se_cerro());
    use rex_ps1::vivo::Puerta;
    let z = j.ram().unwrap().zonas().unwrap()[0];
    let d = z.0 + z.1 / 2;
    let antes = j.ram().unwrap().leer(d, 1).unwrap()[0];
    if std::env::var("ENTRAR").is_ok() { println!("lo de antes {}", if j.ram().unwrap().leer(d + 8, 1).unwrap()[0] == 0x5A { "sigue ahí" } else { "SE PERDIÓ" }) }
    j.ram().unwrap().escribir(&[(d + 8, vec![0x5A])]).unwrap();
    // RETRO=1: dos momentos de «Retroceder», y volver al primero.
    if std::env::var("RETRO").is_ok() {
        for s in [15, 30] { let t = std::time::Instant::now(); j.retro_tomar(s, 64).unwrap(); println!("retro {s} en {:?}", t.elapsed()); for _ in 0..60 { j.cuadro(0, [0; 4], 50); } }
        println!("retro {:?}, volver {:?}, queda {:?}, vulkan {}", j.retro_lista(), j.retro_volver(15), j.retro_lista().0, j.con_vulkan());
        for _ in 0..60 { j.cuadro(0, [0; 4], 50); }
    }
    if let Err(e) = j.guardar_rapida(1) { println!("rápida: {e}") }
    j.ram().unwrap().escribir(&[(d, vec![antes.wrapping_add(1)])]).unwrap();
    let _ = j.cargar_rapida(1);
    println!("memoria {:x}+{:x} · rápida {}", z.0, z.1, if j.ram().unwrap().leer(d, 1).unwrap()[0] == antes { "bien" } else { "MAL" });
    // TRUCO=código: se enciende con el juego andando y se mira si quedó escrito en ESPERA=dirección:valor (hexadecimal).
    if let (Ok(c), Ok(e)) = (std::env::var("TRUCO"), std::env::var("ESPERA")) {
        let (d, v) = e.split_once(':').map(|(d, v)| (u32::from_str_radix(d, 16).unwrap(), u32::from_str_radix(v, 16).unwrap())).unwrap();
        j.poner_trucos(vec![serde_json::from_value(serde_json::json!({ "nombre": "prueba", "codigo": c.replace("\\n", "\n"), "activo": true })).unwrap()]).unwrap();
        for _ in 0..60 { j.cuadro(0, [0; 4], 50); }
        let h = u32::from_le_bytes(j.ram().unwrap().leer(d, 4).unwrap().try_into().unwrap());
        println!("truco {h:x} · {}", if h == v { "bien" } else { "MAL" });
    }
    // MARCHA=100: como en el celular, al paso del reloj (99 = un reloj 1 % más lento). Dice cuántas imágenes se ven.
    // SALTAR=1: como cuando REX le pide a PPSSPP que salte cuadros (con auto_frameskip encendido en AJUSTES).
    if std::env::var("SALTAR").is_ok() { j.saltar(true) }
    if let Some(m) = std::env::var("MARCHA").ok().and_then(|x| x.parse::<f64>().ok()) {
        for _ in 0..3 {
            let (t, mut s, p) = (std::time::Instant::now(), 0, j.pintados());
            while t.elapsed().as_secs() < 6 {
                s += j.cuadro(0, [0; 4], 50).len() / 2;
                std::thread::sleep(std::time::Duration::from_secs_f64(s as f64 / 441.0 / m).saturating_sub(t.elapsed()));
            }
            println!("marcha: velocidad {:.0} %, {:.1} FPS", s as f64 / 441.0 / t.elapsed().as_secs_f64(), (j.pintados() - p) as f64 / t.elapsed().as_secs_f64());
        }
    }
    // RAPIDO=1: el mismo rato con y sin cámara rápida, y otra vez al soltarla.
    if std::env::var("RAPIDO").is_ok() {
        for si in [false, true, false] {
            let t = std::time::Instant::now();
            let (mut m, p) = (0, j.pintados());
            for _ in 0..200 { j.rapido(si); m += j.cuadro(0, [0; 4], 50).len() / 2 }
            println!("rápida {si}: velocidad {:.0} %, {} pintados en {:?}", m as f64 / 441.0 / t.elapsed().as_secs_f64(), j.pintados() - p, t.elapsed());
        }
    }
    // VUELTAS=20: guardar y volver muchas veces, con el juego andando en medio.
    for v in 0..std::env::var("VUELTAS").ok().and_then(|x| x.parse().ok()).unwrap_or(0u32) {
        let t = std::time::Instant::now();
        j.guardar_rapida(2).unwrap();
        let g = t.elapsed();
        for _ in 0..7 + v % 5 { j.cuadro(0, [0; 4], 50); }
        j.cargar_rapida(2).unwrap();
        for _ in 0..30 { j.cuadro(0, [0; 4], 50); }
        println!("vuelta {v}: guardar {g:?}, volver {:?}", t.elapsed() - g);
    }
    if std::env::var("VUELTAS").is_ok() { banco(&j) }
    // PANTALLA=1920x1080: la imagen como sale en una pantalla de ese tamaño.
    if let Some((x, y)) = std::env::var("PANTALLA").ok().and_then(|x| { let (a, b) = x.split_once('x')?; Some((a.parse().ok()?, b.parse().ok()?)) }) {
        std::fs::write(&a[4], [format!("P6 {x} {y} 255\n").as_bytes(), &j.foto_a(x, y).unwrap()].concat()).unwrap(); return
    }
    if let Some((w, h, b)) = j.foto() { std::fs::write(&a[4], [format!("P6 {w} {h} 255\n").as_bytes(), &b].concat()).unwrap(); return }
    let u = ultimo.lock().unwrap();
    std::fs::write(&a[4], [format!("P6 {} {} 255\n", u.1, u.2).as_bytes(), &u.0].concat()).unwrap();
}
