//! Prueba del visor sin teléfono: sirve un juego con el mismo código que usa la app
//! (inyección del shim, mayúsculas, partidas) en http://127.0.0.1:47900/<id>/index.html
//!   cargo run --example visor -- <carpeta-del-juego> <motor> [carpeta-de-easyrpg]
//! Firmado: CAZU
use rex_movil_lib::juegos::{atender, Abierto, JuegoLocal};
use std::io::{BufRead, BufReader, Read, Write};

fn main() {
    let mut a = std::env::args().skip(1);
    let carpeta = a.next().expect("falta la carpeta");
    let motor = a.next().unwrap_or_else(|| "rpgmaker-mv".into());
    let j = JuegoLocal { id: "prueba".into(), nombre: "Prueba".into(), motor, carpeta: carpeta.clone(), web: carpeta, bytes: 0, agregado: 0, ..Default::default() };
    if j.motor == "html" {
        rex_movil_lib::unity::abrir_web(std::path::Path::new(&j.web)).unwrap();
    }
    // Tercer argumento opcional: carpeta del reproductor EasyRPG (juegos 2000/2003).
    // XP/VX/VX Ace: tercer argumento = carpeta de mkxp-z; cuarto (opcional) = RTP .mkxpz.
    let estado = match a.next() {
        Some(m) if rex_movil_lib::rgss::es_rgss(&j.motor) => {
            let paquete = std::env::temp_dir().join("visor_juego.mkxpz");
            let _ = std::fs::remove_file(&paquete);
            rex_movil_lib::rgss::empaquetar(std::path::Path::new(&j.web), &paquete, |_, _, _| {}).unwrap();
            let rtp = rex_movil_lib::rgss::rtp_del_juego(std::path::Path::new(&j.web));
            let archivo_rtp = a.next().map(std::path::PathBuf::from);
            Abierto::con_xp(&j, m.into(), rex_movil_lib::juegos::Xp { paquete, rtp, archivo_rtp })
        }
        Some(m) if j.motor == "renpy" => {
            let web = std::path::Path::new(&j.web);
            let motor = std::path::Path::new(&m).join("motor");
            // Igual que juego_abrir: se prepara si cambió algo y se suma lo que compiló la vez anterior.
            if !rex_movil_lib::renpy::listo(web, &motor) || rex_movil_lib::renpy::juntar_cache(web).is_err() {
                let r = rex_movil_lib::renpy::preparar(web, &motor, |_, _, _| {}).unwrap();
                println!("preparado: {r:?}");
            }
            Abierto::con_modulo(&j, m.into())
        }
        Some(m) => Abierto::con_modulo(&j, m.into()),
        None => Abierto::con(&j),
    };
    // PUERTO=… para probar varios juegos a la vez.
    let puerto = std::env::var("PUERTO").unwrap_or_else(|_| "47900".into());
    let l = std::net::TcpListener::bind(format!("127.0.0.1:{puerto}")).unwrap();
    println!("http://127.0.0.1:{puerto}/prueba/index.html");
    for c in l.incoming().flatten() {
        let mut r = BufReader::new(c.try_clone().unwrap());
        let mut linea = String::new();
        if r.read_line(&mut linea).is_err() { continue; }
        let ruta = linea.split_whitespace().nth(1).unwrap_or("/").to_string();
        let mut largo = 0;
        let mut rango: Option<String> = None;
        loop {
            let mut h = String::new();
            if r.read_line(&mut h).is_err() || h.trim().is_empty() { break; }
            if let Some(v) = h.to_lowercase().strip_prefix("content-length:") { largo = v.trim().parse().unwrap_or(0); }
            if let Some(v) = h.to_lowercase().strip_prefix("range:") { rango = Some(v.trim().to_string()); }
        }
        let mut cuerpo = vec![0; largo];
        let _ = r.read_exact(&mut cuerpo);
        let mut req = tauri::http::Request::builder().uri(format!("http://x{ruta}"));
        if let Some(r) = &rango { req = req.header("range", r); }
        let req = req.body(Vec::new()).unwrap();
        let resp = atender(&estado, &req);
        let mut c = c;
        let cab: String = resp.headers().iter().map(|(k, v)| format!("{}: {}\r\n", k, v.to_str().unwrap_or(""))).collect();
        let _ = write!(c, "HTTP/1.1 {}\r\n{}Content-Length: {}\r\nConnection: close\r\n\r\n", resp.status(), cab, resp.body().len());
        let _ = c.write_all(resp.body());
    }
}
