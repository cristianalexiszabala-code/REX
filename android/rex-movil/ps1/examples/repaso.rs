//! repaso <a.ppm> <sale.ppm> <ancho>x<alto> <serrucho 0-2> <escalado 0|1> <nitidez 0-100>: una imagen con los filtros de REX.
use rex_ps1::grafica::{poner_limpieza, poner_repaso, Grafica, Pedido};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let b = std::fs::read(&a[1]).unwrap();
    let mut c = b.splitn(4, |x| x.is_ascii_whitespace()).skip(1).map(|x| std::str::from_utf8(x).unwrap_or("").parse::<u32>().unwrap_or(0));
    let (w, h) = (c.next().unwrap(), c.next().unwrap());
    let (x, y) = a[3].split_once('x').map(|(x, y)| (x.parse().unwrap(), y.parse().unwrap())).unwrap();
    let n = |i: usize| a[i].parse::<u32>().unwrap();
    poner_limpieza(n(4), n(5) == 1);
    poner_repaso(n(6), false);
    let mut g = Grafica::nueva(&unsafe { std::mem::zeroed::<Pedido>() }, w, h).unwrap();
    let r = g.probar_repaso(w, h, &b[b.len() - (w * h * 3) as usize..], x, y).unwrap();
    println!("error de la gráfica {}", g.error());
    std::fs::write(&a[2], [format!("P6 {x} {y} 255\n").as_bytes(), &r].concat()).unwrap();
}
