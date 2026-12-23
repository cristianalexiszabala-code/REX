//! prueba-android <adb> <serie> <scrcpy-server> <versión>: busca los controles del juego abierto y los usa.
//! Firmado: CAZU
#[path = "../../../src/teclas_nucleo.rs"]
#[allow(dead_code)]
mod teclas_nucleo;
use std::{path::Path, thread::sleep, time::Duration};
use teclas_nucleo::*;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let (adb, serie) = (Path::new(&a[0]), a[1].as_str());
    let ms = |n| sleep(Duration::from_millis(n));
    let f1 = Foto::tomar(adb, serie).unwrap();
    ms(1200);
    let f2 = Foto::tomar(adb, serie).unwrap();
    let t = std::time::Instant::now();
    let p = detectar(&f1, &f2);
    println!("{}x{} en {:?}: {p:?}", f1.w, f1.h, t.elapsed());
    assert!(p.palanca.is_some() && !p.botones.is_empty(), "no encontré los controles");
    let (w, h) = (f1.w as u16, f1.h as u16);
    let mut c = Control::abrir(adb, serie, Path::new(&a[2]), &a[3]).unwrap();
    let mut d = Dedos::nuevo(p, w as f32 / h as f32);
    // Caminar arriba-derecha, saltar sin soltar, mirar y soltar todo.
    let mut va = |v: Vec<Toque>| { c.mandar(&v, w, h).unwrap(); ms(150); };
    va(d.tecla(0x57, true).unwrap());
    va(d.tecla(0x44, true).unwrap());
    va(d.tecla(0x20, true).unwrap());
    va(d.tecla(0x20, false).unwrap());
    for _ in 0..10 { va(d.mirar(0.03, 0.0)); }
    va(d.soltar());
    ms(500);
}
