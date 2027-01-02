//! cargo run --release --example leer -- <modelos> <origen> <imagen>…   (TRAD="texto=traducción|…" la pinta en <salida>)
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let l = rex_imagenes::Lector::abrir(a[0].as_ref()).unwrap();
    let trad: Vec<(String, String)> = std::env::var("TRAD").unwrap_or_default().split('|').filter_map(|p| p.split_once('=')).map(|(a, b)| (a.into(), b.into())).collect();
    for p in &a[2..] {
        let im = image::open(p).unwrap().into_rgba8();
        let t = std::time::Instant::now();
        let mut b = l.leer(&im, &a[1]).unwrap();
        println!("{p} {:?} {:?}", im.dimensions(), t.elapsed());
        for b in &mut b {
            println!("  {:?} {:?} {}r{}", b.texto, b.caja, b.renglones.len(), if b.vertical { " vertical" } else { "" });
            if rex_imagenes::dudosa(&im, b) { println!("    dudosa"); }
            b.traduccion = trad.iter().find(|(o, _)| *o == b.texto).map(|(_, t)| t.clone()).unwrap_or_default();
        }
        if let Ok(d) = std::env::var("SALIDA") {
            let t = std::time::Instant::now();
            let r = rex_imagenes::pintar(&im, &b, 1);
            println!("  pintar {:?}", t.elapsed());
            r.save(std::path::Path::new(&d).join(std::path::Path::new(p).file_name().unwrap()).with_extension("png")).unwrap();
        }
    }
}
