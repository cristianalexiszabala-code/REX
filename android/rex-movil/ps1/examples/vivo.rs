//! Prueba los trucos en vivo contra un emulador de verdad que esté corriendo android/pruebas/psp.
//! Uso: cargo run --example vivo -- psp [puerto]. Firmado: CAZU
use rex_ps1::{puertas, vivo::{Consola, Juego}};
use serde_json::{json, Value};
use std::time::{Duration, Instant};

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    let c = Consola::de(&a[1])?;
    let t = Instant::now();
    let puerto = match a.get(2) { Some(p) => p.parse().map_err(|_| "puerto")?, None => puertas::buscar_psp(0).ok_or("no encontré el emulador")? };
    println!("puerto {puerto} en {:?}", t.elapsed());
    let e = puertas::entrar(c, puerto)?;
    println!("juego «{}» ({})", e.titulo, e.id);
    let mut j = Juego::nuevo(e.puerta, c, e.id, e.titulo, std::env::temp_dir().join("rex-vivo-prueba"));
    let mut pedir = |que: &str, v: Value| { let t = Instant::now(); let r = j.orden(que, &v); println!("{que} {v} -> {} ({:?})", r.as_ref().map_or_else(|e| e.clone(), |x| x.to_string().chars().take(200).collect()), t.elapsed()); r };
    let f = pedir("ficha", json!({ "valores": [78, 82, 65, 90] }))?;
    if f.as_array().is_none_or(|x| x.is_empty()) { return Err("no salió la ficha del jugador".into()) }
    let mut n = pedir("buscar", json!({ "pide": "cambio" }))?["cuantos"].as_u64().unwrap_or(0);
    for _ in 0..8 {
        std::thread::sleep(Duration::from_millis(1500));
        n = pedir("buscar", json!({ "pide": "bajo" }))?["cuantos"].as_u64().unwrap_or(0);
        if n < 3 { break }
    }
    let r = pedir("resultados", Value::Null)?;
    let s = r["lista"].as_array().and_then(|l| l.iter().find(|x| (1.0..500.0).contains(&x[1].as_f64().unwrap_or(0.0)))).ok_or(format!("no salió la vida entre {n}"))?.clone();
    let codigo = pedir("codigo", json!({ "d": s[0], "ancho": 4, "valor": 9999 }))?["codigo"].clone();
    pedir("poner", json!({ "d": s[0], "ancho": 4, "valor": 9999 }))?;
    pedir("trucos_poner", json!([{ "nombre": "Vida infinita", "codigo": codigo, "activo": true }]))?;
    for _ in 0..30 { j.repetir()?; std::thread::sleep(Duration::from_millis(100)); }
    let v = j.orden("resultados", &Value::Null)?["lista"].as_array().and_then(|l| l.iter().find(|x| x[0] == s[0]).map(|x| x[1].as_f64().unwrap_or(0.0)));
    println!("la vida quedó en {v:?}");
    if v.is_some_and(|v| v >= 9998.0) { println!("BIEN"); Ok(()) } else { Err("la vida no quedó fija".into()) }
}
