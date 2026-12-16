//! Prueba rápida en Windows: `cargo run --example monitor -- [PID_del_juego]`
//! Imprime una línea JSON por segundo. Ctrl+C para salir.
fn main() {
    let pid = std::env::args().nth(1).and_then(|s| s.parse().ok());
    let mut m = rex_monitor::Monitor::new().expect("no se pudo abrir el monitor");
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let s = m.sample(pid);
        println!("{}", serde_json::to_string(&s).unwrap());
    }
}
