//! Hace de realesrgan-ncnn-vulkan donde no hay gráfica: agranda al doble y le pone un tramado que
//! solo cabe en la imagen grande (en promedio no cambia el color). Si se ve, la mejorada llegó.
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let de = |k: &str| std::path::PathBuf::from(&a[a.iter().position(|x| x == k).unwrap() + 1]);
    for e in std::fs::read_dir(de("-i")).unwrap().flatten() {
        let im = image::open(e.path()).unwrap().into_rgb8();
        image::RgbImage::from_fn(im.width() * 2, im.height() * 2, |x, y| {
            let p = im.get_pixel(x / 2, y / 2);
            image::Rgb(p.0.map(|v| { let d = 50.min(v).min(255 - v); if (x + y) % 2 == 0 { v + d } else { v - d } }))
        }).save(de("-o").join(e.file_name())).unwrap();
    }
}
