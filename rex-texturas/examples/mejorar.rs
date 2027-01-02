//! Juegos de DirectX 11: variable DLL = rex_gancho.dll de sus bits.
//! cargo run --example mejorar -- <carpeta del juego> <carpeta de realesrgan> [quitar]
use rex_texturas::{juego, motor::Calidad, tanda};
use std::{path::Path, sync::atomic::AtomicBool, time::Instant};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let j = juego::abrir(Path::new(&a[1])).unwrap_or_else(|| {
        let s = rex_texturas::directx::buscar(Path::new(&a[1])).expect("no es un juego compatible");
        juego::abrir_directx(s, std::env::var_os("DLL").map(Into::into))
    });
    if a.get(3).is_some() { return j.borrar().unwrap(); }
    println!("{:?} {:?}", j.motor, tanda::contar(&j));
    let t = Instant::now();
    let tmp = std::env::temp_dir().join(format!("rex_tex_{}", std::process::id()));
    let r = tanda::mejorar(&j, Path::new(&a[2]), &tmp, Calidad::Normal, &AtomicBool::new(false), &|_| {}).unwrap();
    j.poner().unwrap();
    println!("{r:?} {:?} {:?}", t.elapsed(), tanda::contar(&j));
}
