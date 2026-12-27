// REX Consola — CAZU — GPL-3.0-or-later
// PlayStation 1 y PSP con el mismo motor de la app del celular (crate rex-ps1): momentos guardados, trucos en
// vivo, nitidez e imágenes intermedias. Uso: rex-consola --pedido ARCHIVO.json
// REX le habla por la entrada estándar y oye por la salida, un renglón JSON cada vez:
//   entra  {"n":1,"que":"guardar","v":{"n":1}}     sale  {"n":1,"ok":{}} o {"n":1,"error":"…"}
//   sale   {"evento":"listo"|"marcha"|"menu"|"aviso"|"fin", …}
use crate::sonido::Sonido;
use minifb::{Key, KeyRepeat, Scale, ScaleMode, Window, WindowOptions};
use rex_ps1::nucleo::{self, Partida, Pedido};
use rex_ps1::{grafica, ordenes, sistema::ns};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

/// Los mismos lugares que en el celular (RexPs1.kt): 0 = se guarda solo al salir, 5 = el de antes de empezar de cero.
const AUTO: u32 = 0;
const APARTE: u32 = 5;

fn decir(v: Value) {
    let mut s = std::io::stdout().lock();
    let _ = writeln!(s, "{v}").and_then(|_| s.flush()); // REX pudo cerrarse: el juego sigue
}

fn escuchar() -> Receiver<Value> {
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        for l in std::io::stdin().lock().lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str(&l) && tx.send(v).is_err() { break }
        }
    });
    rx
}

/// Bits = ids libretro. Palancas: izquierda x, y; derecha x, y.
#[derive(Default, Clone, Copy)]
struct Control { botones: u16, palancas: [i16; 4] }

fn del_teclado(v: &Window) -> Control {
    let mut b = crate::teclado(v);
    for (k, i) in [(Key::Key1, 12), (Key::Key2, 13)] { if v.is_key_down(k) { b |= 1 << i } }
    let eje = |menos: Key, mas: Key| (v.is_key_down(mas) as i16 - v.is_key_down(menos) as i16) * 32767;
    // I J K L = palanca izquierda; el teclado numérico, la derecha.
    Control { botones: b, palancas: [eje(Key::J, Key::L), eje(Key::I, Key::K), eje(Key::NumPad4, Key::NumPad6), eje(Key::NumPad8, Key::NumPad2)] }
}
fn del_mando(m: &gilrs::Gamepad) -> Control {
    use gilrs::Axis::*;
    let e = |a, s: f32| { let x = m.value(a) * s; if x.abs() < 0.12 { 0 } else { (x * 32767.0) as i16 } };
    Control { botones: crate::botones(m), palancas: [e(LeftStickX, 1.0), e(LeftStickY, -1.0), e(RightStickX, 1.0), e(RightStickY, -1.0)] }
}
fn juntar(a: Control, b: Control) -> Control {
    let mut p = a.palancas;
    for (x, y) in p.iter_mut().zip(b.palancas) { if *x == 0 { *x = y } }
    Control { botones: a.botones | b.botones, palancas: p }
}

/// La imagen, lo más grande que quepa sin deformarse: (x, y, ancho, alto).
fn encajar(v: (usize, usize), aspecto: f32) -> (i32, i32, i32, i32) {
    let (a, b) = (v.0 as f32, v.1 as f32);
    let (w, h) = if a / b > aspecto { (b * aspecto, b) } else { (a, a / aspecto) };
    (((a - w) / 2.0) as i32, ((b - h) / 2.0) as i32, w.round() as i32, h.round() as i32)
}

pub fn correr(pedido: &Path) -> Result<(), String> {
    let crudo: Value = std::fs::read(pedido).map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))?;
    let _ = std::fs::remove_file(pedido);
    let p: Pedido = serde_json::from_value(crudo.clone()).map_err(|e| e.to_string())?;
    let titulo = if p.titulo.is_empty() { p.principal.clone() } else { p.titulo.clone() };
    let recuerda = p.datos.join("ajustes").join(format!("{}.json", rex_ps1::partidas::limpio(&p.id)));

    let mut ventana = Window::new(&format!("{titulo} · abriendo…"), 1280, 720,
        WindowOptions { resize: true, scale: Scale::X1, scale_mode: ScaleMode::AspectRatioStretch, ..Default::default() }).map_err(|e| e.to_string())?;
    ventana.set_background_color(0, 0, 0);
    ventana.update();
    let asa = ventana.get_window_handle() as usize;
    let mut pantalla = crate::pantalla::Pantalla::nueva(asa);
    if crudo["llena"] == true { pantalla.cambiar(&mut ventana); }
    grafica::poner_ventana(asa);
    grafica::poner_hz(pantalla.hz());

    let mut j = Partida::abrir(p, vec![])?;
    j.con_grafica_propia()?;
    let ordenes_de_rex = escuchar();
    let (mut fps, hz, mut aspecto) = j.av();
    let sonido = Sonido::abrir(hz);
    let mut mandos = gilrs::Gilrs::new().ok();
    // PPSSPP abre el juego poco a poco; mientras tanto la ventana responde.
    let espera = Instant::now();
    while !j.arranco() && !j.se_cerro() && espera.elapsed() < Duration::from_secs(40) {
        j.cuadro(0, [0; 4], 50);
        ventana.update();
        if !ventana.is_open() { return Ok(()) }
        std::thread::sleep(Duration::from_millis(5));
    }
    if j.se_cerro() { return Err(j.aviso().unwrap_or_else(|| "El juego no abrió: puede estar incompleto o dañado.".into())) }
    let seguia = crudo["seguir"] == true && j.hay_rapida(AUTO);
    let mut mal = String::new();
    if seguia { if let Err(e) = j.cargar_rapida(AUTO) { mal = e } } else if j.hay_rapida(AUTO) { j.apartar_rapida(AUTO, APARTE); }
    decir(json!({ "evento": "listo", "consola": j.consola.id(), "seguia": seguia && mal.is_empty(), "aviso": mal }));

    let (mut medida, mut pausa, mut rapido, mut saltando) = ((0, 0), false, false, false);
    let (mut proximo, mut guardado) = (ns(), Instant::now());
    let mut marcha = (Instant::now(), 0u32, j.pintados(), 0u32); // desde cuándo, vueltas, imágenes, segundos lentos seguidos
    let (mut antes_menu, mut solo) = (false, false);
    loop {
        if !ventana.is_open() { break }
        // 1. Lo que pide REX.
        loop {
            let o = match ordenes_de_rex.try_recv() { Ok(o) => o, Err(TryRecvError::Empty) => break, Err(TryRecvError::Disconnected) => { solo = true; break } };
            let que = o["que"].as_str().unwrap_or("");
            let r = match que {
                "pausa" => { pausa = o["v"]["si"] == true; if !pausa { pantalla.al_frente() } Ok(json!({})) }
                "rapido" => { rapido = o["v"]["si"] == true; Ok(json!({})) }
                "llena" => { pantalla.cambiar(&mut ventana); Ok(json!({})) }
                "salir" => { ventana.set_title("Guardando…"); decir(json!({ "n": o["n"], "ok": {} })); return salir(j, false) }
                "foto" => j.foto().ok_or_else(|| "Todavía no hay imagen".into()).and_then(|f| foto(f, o["v"]["ruta"].as_str().unwrap_or(""))),
                _ => {
                    let r = ordenes::orden(&mut j, que, &o["v"]);
                    if que == "ajustes" && r.is_ok() {
                        if let Some(d) = recuerda.parent() { let _ = std::fs::create_dir_all(d); }
                        let _ = rex_ps1::partidas::escribir(&recuerda, json!({ "calidad": o["v"]["calidad"], "ajustes": o["v"]["ajustes"] }).to_string().as_bytes());
                    }
                    r
                }
            };
            decir(match r { Ok(v) => json!({ "n": o["n"], "ok": v }), Err(e) => json!({ "n": o["n"], "error": e }) });
            proximo = ns();
        }
        // 2. La ventana: su tamaño, pantalla llena y los atajos.
        let v = ventana.get_size();
        let a = j.av();
        if medida != v || (a.2 - aspecto).abs() > 0.001 {
            (medida, aspecto) = (v, a.2);
            let (x, y, w, h) = encajar(v, aspecto);
            grafica::acomodar(x, y, w, h);
        }
        fps = if a.0 > 1.0 { a.0 } else { fps };
        let toca = |k| ventana.is_key_pressed(k, KeyRepeat::No);
        let (llena, guarda, carga, mut menu) = (toca(Key::F11), toca(Key::F5), toca(Key::F9), toca(Key::Escape) || toca(Key::Insert) || toca(Key::F1));
        if llena { pantalla.cambiar(&mut ventana); medida = (0, 0); }
        if guarda { avisar(j.guardar_rapida(1), "Guardado en el lugar 1"); proximo = ns(); }
        if carga { avisar(j.cargar_rapida(1), "Volviste al lugar 1"); proximo = ns(); }
        // 3. Los controles: el teclado y el primer mando son el jugador 1; el segundo mando, el 2.
        let (mut uno, mut dos) = (del_teclado(&ventana), Control::default());
        if let Some(g) = mandos.as_mut() {
            while g.next_event().is_some() {}
            let mut l = g.gamepads();
            if let Some((_, m)) = l.next() {
                uno = juntar(uno, del_mando(&m));
                // El botón del medio, o Select y Start a la vez, abre el menú.
                let ya = m.is_pressed(gilrs::Button::Mode) || uno.botones & 0b1100 == 0b1100;
                menu |= ya && !antes_menu;
                antes_menu = ya;
                if ya { uno.botones &= !0b1100 }
            }
            if let Some((_, m)) = l.next() { dos = del_mando(&m) }
        }
        // Si REX se cerró no hay panel que lo despause: el juego sigue solo, con sus atajos.
        if solo { (pausa, menu) = (false, false) }
        if menu { pausa = true; let (x, y, w, h) = pantalla.donde(&ventana); decir(json!({ "evento": "menu", "x": x, "y": y, "w": w, "h": h })); }
        if pausa {
            if let Some(s) = &sonido { s.callar() }
            ventana.update();
            std::thread::sleep(Duration::from_millis(12));
            (proximo, marcha.0, marcha.1, marcha.2) = (ns(), Instant::now(), 0, j.pintados());
            continue;
        }
        // 4. Un cuadro. La hora de mostrarlo la pone el reloj, y el sonido la corrige poco a poco.
        let corre = rapido || ventana.is_key_down(Key::Space);
        let lleno = sonido.as_ref().map_or(50, |s| s.nivel());
        let cuadro = 1e9 / fps;
        let ahora = ns();
        if corre || ahora - proximo > (cuadro * 4.0) as i64 { proximo = ahora }
        nucleo::poner_hora(if corre { 0 } else { proximo });
        Partida::segundo(dos.botones, dos.palancas);
        j.rapido(corre);
        let s = j.cuadro(uno.botones, uno.palancas, lleno);
        if let Some(x) = &sonido { x.empujar(&s, corre) }
        if !corre {
            // Se avanza lo que duró el sonido que dio: hay núcleos que hacen dos cuadros de una vez.
            let dio = if s.is_empty() { cuadro } else { (s.len() / 2) as f64 / hz * 1e9 };
            proximo += (dio.clamp(cuadro * 0.5, cuadro * 2.5) * (1.0 + (lleno as f64 - 50.0) * 0.0002)) as i64;
            let falta = proximo - ns() - 2_000_000;
            if falta > 0 { std::thread::sleep(Duration::from_nanos(falta as u64)) }
        }
        ventana.update();
        if let Some(a) = (!j.se_cerro()).then(|| j.aviso()).flatten() { decir(json!({ "evento": "aviso", "texto": a })) }
        if j.se_cerro() { break }
        // 5. Cada segundo: cómo va, y la partida al disco si el juego guardó.
        marcha.1 += 1;
        let t = marcha.0.elapsed().as_secs_f64();
        if t >= 1.0 {
            let (velocidad, vistos) = ((marcha.1 as f64 / t / fps * 100.0).round(), ((j.pintados() - marcha.2) as f64 / t).round());
            marcha = (Instant::now(), 0, j.pintados(), if velocidad < 93.0 && !corre { marcha.3 + 1 } else { 0 });
            // Solo si el PC de verdad no alcanza, y no por un tirón suelto.
            if marcha.3 == 4 && !saltando { saltando = true; j.saltar(true); }
            ventana.set_title(&format!("{titulo} · {vistos} FPS · {velocidad} %{}", if corre { " · rápido" } else { "" }));
            decir(json!({ "evento": "marcha", "fps": vistos, "velocidad": velocidad, "saltando": saltando }));
            if guardado.elapsed().as_secs() >= 5 {
                guardado = Instant::now();
                if let Err(e) = j.guardar_tarjeta() { decir(json!({ "evento": "aviso", "texto": e })) }
            }
        }
    }
    salir(j, true)
}

fn avisar(r: Result<(), String>, bien: &str) { decir(json!({ "evento": "aviso", "texto": r.err().unwrap_or_else(|| bien.into()) })) }

/// Al salir se guarda el momento: «Seguir donde quedé».
fn salir(j: Partida, sola: bool) -> Result<(), String> {
    let r = if j.se_cerro() { Err(j.aviso().unwrap_or_else(|| "El juego se cerró solo".into())) } else { j.guardar_rapida(AUTO) };
    drop(j); // aquí se guarda la tarjeta de memoria
    decir(json!({ "evento": "fin", "solo": sola, "error": r.err() }));
    Ok(())
}

/// La miniatura de un momento guardado (.bmp de 24 bits, sin librerías).
fn foto((w, h, d): (u32, u32, Vec<u8>), ruta: &str) -> Result<Value, String> {
    let paso = (w / 480).max(1);
    let (a, b) = (w / paso, h / paso);
    let fila = (a * 3).div_ceil(4) * 4;
    let mut o = b"BM".to_vec();
    for x in [54 + fila * b, 0, 54, 40, a, b, 1 | 24 << 16, 0, fila * b, 0, 0, 0, 0] { o.extend(x.to_le_bytes()) }
    for y in (0..b).rev() {
        for x in 0..a { let i = ((y * paso * w + x * paso) * 3) as usize; o.extend([d[i + 2], d[i + 1], d[i]]) }
        o.resize(o.len() + (fila - a * 3) as usize, 0);
    }
    rex_ps1::partidas::escribir(Path::new(ruta), &o).map(|_| json!({}))
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn la_imagen_cabe_sin_deformarse() {
        assert_eq!(super::encajar((1920, 1080), 4.0 / 3.0), (240, 0, 1440, 1080));
        assert_eq!(super::encajar((1000, 1000), 480.0 / 272.0), (0, 216, 1000, 567));
    }
}
