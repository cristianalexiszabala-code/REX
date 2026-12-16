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
    let j = JuegoLocal { id: "prueba".into(), nombre: "Prueba".into(), motor, carpeta: carpeta.clone(), web: carpeta, bytes: 0, agregado: 0, ultima_vez: None };
    // Tercer argumento opcional: carpeta del reproductor EasyRPG (juegos 2000/2003).
    let estado = match a.next() {
        Some(m) => Abierto::con_modulo(&j, m.into()),
        None => Abierto::con(&j),
    };
    let l = std::net::TcpListener::bind("127.0.0.1:47900").unwrap();
    println!("http://127.0.0.1:47900/prueba/index.html");
    for c in l.incoming().flatten() {
        let mut r = BufReader::new(c.try_clone().unwrap());
        let mut linea = String::new();
        if r.read_line(&mut linea).is_err() { continue; }
        let ruta = linea.split_whitespace().nth(1).unwrap_or("/").to_string();
        let mut largo = 0;
        loop {
            let mut h = String::new();
            if r.read_line(&mut h).is_err() || h.trim().is_empty() { break; }
            if let Some(v) = h.to_lowercase().strip_prefix("content-length:") { largo = v.trim().parse().unwrap_or(0); }
        }
        let mut cuerpo = vec![0; largo];
        let _ = r.read_exact(&mut cuerpo);
        let req = tauri::http::Request::builder().uri(format!("http://x{ruta}")).body(Vec::new()).unwrap();
        let resp = atender(&estado, &req);
        let mut c = c;
        let tipo = resp.headers().get("content-type").map(|v| v.to_str().unwrap().to_string()).unwrap_or_default();
        let _ = write!(c, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", resp.status(), tipo, resp.body().len());
        let _ = c.write_all(resp.body());
    }
}
