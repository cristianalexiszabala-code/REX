//! Antes y después de la red: la red solo entiende color, sin transparencia, y mezcla lo que
//! está al lado. Aquí se prepara cada imagen para que no salgan bordes negros en los personajes
//! ni rayas entre las casillas de un mapa, y se le devuelve lo que la red se come (el grano).
use image::{Rgb, RgbImage, RgbaImage};

/// Cómo está hecha la imagen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Modo {
    /// Un solo dibujo, o una hoja con los dibujos separados por transparencia.
    Entera,
    /// Casillas que se dibujan juntas formando algo mayor (casas, árboles): solo el borde
    /// transparente se corta por casilla.
    Casillas(u32),
    /// Trozos que el juego combina de mil maneras (agua, suelos y paredes automáticas): cada uno
    /// se redibuja aislado, con un margen que repite su orilla.
    Sueltas(u32),
    /// Sacada de la memoria de la gráfica: no se sabe qué es, se mira cada una (¿se repite como
    /// un piso?, ¿la transparencia es brillo u otro dato?).
    Grafica,
}

/// Margen de cada trozo suelto: lo que alcanza a mirar la red y múltiplo de 2.
const MARGEN: u32 = 8;
/// Por debajo de esto un punto cuenta como vacío: su color suele ser basura.
const VACIO: u8 = 16;
/// Cuánto de la diferencia con la original se devuelve (1 = todo, también el ruido del JPG).
const DEVOLVER: f32 = 0.6;
/// En las fotos el grano es parte de la imagen.
const DEVOLVER_FOTO: f32 = 0.8;
/// Diferencia media a partir de la cual el resultado no es de fiar (cuadros negros o basura
/// que dan algunos controladores de video).
const TOPE_ERROR: f32 = 28.0;

/// Rellena lo transparente con el color de alrededor (bajando y subiendo de tamaño).
fn rellenar(im: &RgbaImage) -> RgbImage {
    let (w, h) = im.dimensions();
    let mut nivel: Vec<[f32; 4]> = im
        .pixels()
        .map(|p| if p[3] < VACIO { [0.0; 4] } else { let a = p[3] as f32 / 255.0; [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, a] })
        .collect();
    let (mut lw, mut lh) = (w as usize, h as usize);
    let mut niveles = vec![];
    while lw > 1 || lh > 1 {
        let (nw, nh) = (lw.div_ceil(2), lh.div_ceil(2));
        let mut n = vec![[0f32; 4]; nw * nh];
        for y in 0..lh {
            for x in 0..lw {
                let (d, o) = (&mut n[y / 2 * nw + x / 2], nivel[y * lw + x]);
                for c in 0..4 { d[c] += o[c]; }
            }
        }
        niveles.push((lw, lh, std::mem::replace(&mut nivel, n)));
        (lw, lh) = (nw, nh);
    }
    let color = |p: [f32; 4], si_no: [f32; 3]| if p[3] > 0.0 { [p[0] / p[3], p[1] / p[3], p[2] / p[3]] } else { si_no };
    let mut col: Vec<[f32; 3]> = nivel.iter().map(|&p| color(p, [0.0; 3])).collect();
    let mut aw = lw;
    while let Some((lw, lh, n)) = niveles.pop() {
        let mut c = Vec::with_capacity(lw * lh);
        for y in 0..lh {
            for x in 0..lw { c.push(color(n[y * lw + x], col[y / 2 * aw + x / 2])); }
        }
        (col, aw) = (c, lw);
    }
    RgbImage::from_fn(w, h, |x, y| {
        let (p, c) = (im.get_pixel(x, y), col[(y * w + x) as usize]);
        // Lo que se ve conserva su color exacto.
        if p[3] >= VACIO { Rgb([p[0], p[1], p[2]]) } else { Rgb(c.map(|v| v.round().clamp(0.0, 255.0) as u8)) }
    })
}

/// ¿Foto o textura realista? Un dibujo tiene trozos de color liso; una foto cambia en cada punto.
pub fn es_foto(im: &RgbaImage, modo: Modo) -> bool {
    if matches!(modo, Modo::Casillas(_) | Modo::Sueltas(_)) { return false; }
    let (mut lisos, mut n) = (0u64, 0u64);
    for f in im.as_raw().chunks_exact(im.width() as usize * 4) {
        for (a, b) in f.chunks_exact(4).zip(f.chunks_exact(4).skip(1)) {
            if a[3] < 200 || b[3] < 200 { continue; }
            n += 1;
            lisos += (0..3).all(|c| a[c].abs_diff(b[c]) <= 1) as u64;
        }
    }
    if n > 0 && lisos * 3 < n { return true; }
    // Casi todas las de juegos 3D vienen comprimidas, y eso deja vecinos iguales hasta en el pasto.
    modo == Modo::Grafica && comprimida(im) && cuadros_lisos(im) < 0.28
}

/// Los cuadros de 4×4 que no tienen nada transparente.
fn cuadros(im: &RgbaImage) -> impl Iterator<Item = [[u8; 4]; 16]> + '_ {
    let (w, h) = (im.width() / 4, im.height() / 4);
    (0..w * h).filter_map(move |i| {
        let c: [[u8; 4]; 16] = std::array::from_fn(|k| im.get_pixel(i % w * 4 + k as u32 % 4, i / w * 4 + k as u32 / 4).0);
        c.iter().all(|p| p[3] >= 200).then_some(c)
    })
}

/// ¿Pasó por DXT? Cada cuadro tiene dos colores y, si acaso, los dos que hay justo entre ellos.
fn comprimida(im: &RgbaImage) -> bool {
    let (mut de_cuatro, mut no, mut n) = (0u64, 0u64, 0u64);
    for c in cuadros(im) {
        n += 1;
        let mut u: Vec<[i32; 3]> = vec![];
        for p in c {
            let p = [p[0] as i32, p[1] as i32, p[2] as i32];
            if !u.contains(&p) { u.push(p); }
        }
        if u.len() > 4 { no += 1; continue; }
        if u.len() < 4 { continue; }
        de_cuatro += 1;
        // El canal que más cambia los pone en orden.
        let largo = |k: usize| u.iter().map(|p| p[k]).max().unwrap() - u.iter().map(|p| p[k]).min().unwrap();
        let k = (0..3).max_by_key(|&k| largo(k)).unwrap();
        u.sort_by_key(|p| p[k]);
        no += (0..3).any(|k| ((2 * u[0][k] + u[3][k]) - 3 * u[1][k]).abs() > 9 || ((u[0][k] + 2 * u[3][k]) - 3 * u[2][k]).abs() > 9) as u64;
    }
    de_cuatro * 10 > n && no * 50 < n
}

/// Qué parte de la imagen es de color liso.
fn cuadros_lisos(im: &RgbaImage) -> f32 {
    let (mut lisos, mut n) = (0u64, 0u64);
    for c in cuadros(im) {
        n += 1;
        lisos += (0..3).all(|k| c.iter().map(|p| p[k]).max().unwrap() - c.iter().map(|p| p[k]).min().unwrap() <= 8) as u64;
    }
    lisos as f32 / n.max(1) as f32
}

/// Color ya multiplicado por su transparencia (GameMaker, Spine y otros): ningún canal la pasa.
fn multiplicada(im: &RgbaImage) -> bool {
    im.pixels().any(|p| (VACIO..250).contains(&p[3])) && im.pixels().all(|p| p[0].max(p[1]).max(p[2]) <= p[3].saturating_add(3))
}
fn dividir(im: &RgbaImage) -> RgbaImage {
    let mut r = im.clone();
    r.pixels_mut().filter(|p| p[3] > 0).for_each(|p| for c in 0..3 { p[c] = (p[c] as u32 * 255 / p[3] as u32).min(255) as u8; });
    r
}

/// ¿Hay dibujo debajo de lo transparente? Entonces ahí no va transparencia sino otro dato (brillo,
/// relieve), y el color se ve siempre.
fn alfa_es_dato(im: &RgbaImage) -> bool {
    if im.pixels().all(|p| p[3] < VACIO) { return true; }
    let (mut salto, mut n) = (0u64, 0u64);
    for y in 0..im.height() {
        for x in 1..im.width() {
            let (a, b) = (im.get_pixel(x - 1, y), im.get_pixel(x, y));
            if a[3] >= VACIO || b[3] >= VACIO { continue; }
            salto += (0..3).map(|c| a[c].abs_diff(b[c]) as u64).sum::<u64>();
            n += 1;
        }
    }
    n * 50 > im.width() as u64 * im.height() as u64 && salto > n * 6
}

fn opaco(im: &RgbaImage) -> RgbaImage {
    let mut r = im.clone();
    r.pixels_mut().for_each(|p| p[3] = 255);
    r
}

/// ¿Sigue por el otro lado, como un piso? La orilla se parece a la de enfrente tanto como a su vecina.
fn se_repite(im: &RgbaImage) -> (bool, bool) {
    let (w, h) = im.dimensions();
    let dif = |a: (u32, u32), b: (u32, u32)| { let (a, b) = (im.get_pixel(a.0, a.1), im.get_pixel(b.0, b.1)); (0..4).map(|c| a[c].abs_diff(b[c]) as u64).sum::<u64>() };
    let (mut ex, mut vx, mut ey, mut vy) = (0, 0, 0, 0);
    for y in 0..h { ex += dif((0, y), (w - 1, y)); vx += dif((0, y), (1, y)) + dif((w - 2, y), (w - 1, y)); }
    for x in 0..w { ey += dif((x, 0), (x, h - 1)); vy += dif((x, 0), (x, 1)) + dif((x, h - 2), (x, h - 1)); }
    (ex <= vx + h as u64 * 4, ey <= vy + w as u64 * 4)
}

/// La imagen que se le da a la red.
pub fn preparar(im: &RgbaImage, modo: Modo) -> RgbImage {
    if modo == Modo::Grafica {
        let sin = if alfa_es_dato(im) { Some(opaco(im)) } else { multiplicada(im).then(|| dividir(im)) };
        let im = sin.as_ref().unwrap_or(im);
        let c = preparar(im, Modo::Entera);
        let ((w, h), (rx, ry), m) = (im.dimensions(), se_repite(im), MARGEN);
        let sitio = |v: u32, n: u32, vuelta: bool| if vuelta { (v + n * m - m) % n } else { v.saturating_sub(m).min(n - 1) };
        return RgbImage::from_fn(w + 2 * m, h + 2 * m, |x, y| *c.get_pixel(sitio(x, w, rx), sitio(y, h, ry)));
    }
    let opaca = im.pixels().all(|p| p[3] == 255);
    let Modo::Sueltas(t) = modo else {
        return if opaca { RgbImage::from_fn(im.width(), im.height(), |x, y| { let p = im.get_pixel(x, y); Rgb([p[0], p[1], p[2]]) }) } else { rellenar(im) };
    };
    let (cx, cy, l) = (im.width().div_ceil(t), im.height().div_ceil(t), t + 2 * MARGEN);
    let mut r = RgbImage::new(cx * l, cy * l);
    for j in 0..cy {
        for i in 0..cx {
            let (tw, th) = (t.min(im.width() - i * t), t.min(im.height() - j * t));
            let c = rellenar(&image::imageops::crop_imm(im, i * t, j * t, tw, th).to_image());
            for y in 0..l {
                for x in 0..l {
                    let (ox, oy) = (x.saturating_sub(MARGEN).min(tw - 1), y.saturating_sub(MARGEN).min(th - 1));
                    r.put_pixel(i * l + x, j * l + y, *c.get_pixel(ox, oy));
                }
            }
        }
    }
    r
}

/// Agranda un canal al doble (Catmull-Rom), sin mirar más allá de su casilla.
fn doble(v: &[f32], w: usize, h: usize, casilla: usize) -> Vec<f32> {
    // Pesos para un punto a 1/4 de distancia del centro del original.
    const P: [f32; 4] = [-0.0703125, 0.8671875, 0.2265625, -0.0234375];
    let toma = |i: usize, n: usize, k: isize| -> usize {
        let (o, par) = ((i / 2) as isize, i % 2 == 0);
        let q = if par { o - k } else { o + k };
        let ini = o as usize / casilla * casilla;
        q.clamp(ini as isize, (ini + casilla).min(n) as isize - 1) as usize
    };
    let mut ancho = vec![0f32; w * 2 * h];
    for x in 0..w * 2 {
        let k: [usize; 4] = std::array::from_fn(|i| toma(x, w, i as isize - 1));
        for y in 0..h {
            ancho[y * w * 2 + x] = (0..4).map(|i| P[i] * v[y * w + k[i]]).sum();
        }
    }
    let mut r = vec![0f32; w * 2 * h * 2];
    for y in 0..h * 2 {
        let k: [usize; 4] = std::array::from_fn(|i| toma(y, h, i as isize - 1));
        for x in 0..w * 2 {
            r[y * w * 2 + x] = (0..4).map(|i| P[i] * ancho[k[i] * w * 2 + x]).sum();
        }
    }
    r
}

/// La transparencia al doble. Donde el original pasa de lleno a vacío, el borde se afina.
fn transparencia(im: &RgbaImage, casilla: usize) -> Vec<f32> {
    let (w, h) = (im.width() as usize, im.height() as usize);
    let a: Vec<f32> = im.pixels().map(|p| p[3] as f32).collect();
    let mut r = doble(&a, w, h, casilla);
    for y in 0..h {
        for x in 0..w {
            let (mut mi, mut ma) = (255f32, 0f32);
            for j in y.saturating_sub(1)..(y + 2).min(h) {
                for i in x.saturating_sub(1)..(x + 2).min(w) {
                    mi = mi.min(a[j * w + i]);
                    ma = ma.max(a[j * w + i]);
                }
            }
            if mi < 10.0 && ma > 245.0 {
                for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let p = &mut r[(y * 2 + j) * w * 2 + x * 2 + i];
                    *p = (*p - 127.5) * 1.5 + 127.5;
                }
            }
        }
    }
    r
}

/// Junta lo que dio la red con la original. None = el resultado no es de fiar.
pub fn terminar(im: &RgbaImage, red: &RgbImage, modo: Modo) -> Option<RgbaImage> {
    if modo == Modo::Grafica {
        let (w, h, m) = (im.width(), im.height(), MARGEN * 2);
        if red.dimensions() != (w * 2 + 2 * m, h * 2 + 2 * m) { return None; }
        let red = image::imageops::crop_imm(red, m, m, w * 2, h * 2).to_image();
        if !alfa_es_dato(im) {
            if multiplicada(im) {
                let mut r = terminar(&dividir(im), &red, Modo::Entera)?;
                r.pixels_mut().for_each(|p| for c in 0..3 { p[c] = ((p[c] as u32 * p[3] as u32 + 127) / 255) as u8; });
                return Some(r);
            }
            let mut r = terminar(im, &red, Modo::Entera)?;
            // Lo invisible conserva su color: si el juego suma la imagen como luz, ese color se ve.
            for (x, y, p) in r.enumerate_pixels_mut() {
                let o = im.get_pixel(x / 2, y / 2);
                if o[3] < VACIO { p.0[..3].copy_from_slice(&o.0[..3]); }
            }
            return Some(r);
        }
        let mut r = terminar(&opaco(im), &red, Modo::Entera)?;
        let a = doble(&im.pixels().map(|p| p[3] as f32).collect::<Vec<_>>(), w as usize, h as usize, w.max(h) as usize);
        r.pixels_mut().zip(a).for_each(|(p, a)| p[3] = a.round().clamp(0.0, 255.0) as u8);
        return Some(r);
    }
    let (w, h) = (im.width() as usize, im.height() as usize);
    let (casilla, l) = match modo {
        Modo::Entera | Modo::Grafica => (w.max(h), 0),
        Modo::Casillas(t) => (t as usize, 0),
        Modo::Sueltas(t) => (t as usize, (t + 2 * MARGEN) as usize),
    };
    let quiero = match modo {
        Modo::Sueltas(_) => (w.div_ceil(casilla) * l * 2, h.div_ceil(casilla) * l * 2),
        _ => (w * 2, h * 2),
    };
    if (red.width() as usize, red.height() as usize) != quiero {
        return None;
    }
    // Dónde quedó cada punto dentro de lo que devolvió la red.
    let sitio = |v: usize| if l == 0 { v } else { let c = casilla * 2; v / c * l * 2 + MARGEN as usize * 2 + v % c };
    let crudo = red.as_raw();
    let rw = red.width() as usize;
    let punto = |x: usize, y: usize, c: usize| crudo[(sitio(y) * rw + sitio(x)) * 3 + c] as f32;
    let opaca = im.pixels().all(|p| p[3] == 255);
    let alfa = (!opaca).then(|| transparencia(im, casilla));
    let devolver = if es_foto(im, modo) { DEVOLVER_FOTO } else { DEVOLVER };
    let mut r = RgbaImage::new(w as u32 * 2, h as u32 * 2);
    let (mut error, mut cuantos) = (0f64, 0u64);
    for c in 0..3 {
        // Cuánto se alejó la red de la original, punto a punto; se devuelve una parte.
        let mut e = vec![0f32; w * h];
        for y in 0..h {
            for x in 0..w {
                let o = im.get_pixel(x as u32, y as u32);
                if o[3] < VACIO { continue; }
                let m = (punto(x * 2, y * 2, c) + punto(x * 2 + 1, y * 2, c) + punto(x * 2, y * 2 + 1, c) + punto(x * 2 + 1, y * 2 + 1, c)) / 4.0;
                let d = o[c] as f32 - m;
                e[y * w + x] = d;
                error += d.abs() as f64;
                cuantos += 1;
            }
        }
        let e = doble(&e, w, h, casilla);
        for (i, p) in r.as_mut().chunks_exact_mut(4).enumerate() {
            p[c] = (punto(i % (w * 2), i / (w * 2), c) + devolver * e[i]).round().clamp(0.0, 255.0) as u8;
        }
    }
    if cuantos > 0 && error / cuantos as f64 > TOPE_ERROR as f64 {
        return None;
    }
    for (i, p) in r.as_mut().chunks_exact_mut(4).enumerate() {
        p[3] = alfa.as_ref().map_or(255, |a| a[i].round().clamp(0.0, 255.0) as u8);
    }
    Some(r)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use image::Rgba;

    /// Una «red» de mentira: repite cada punto cuatro veces.
    fn red(im: &RgbImage) -> RgbImage {
        RgbImage::from_fn(im.width() * 2, im.height() * 2, |x, y| *im.get_pixel(x / 2, y / 2))
    }

    #[test]
    fn el_borde_de_un_personaje_no_se_oscurece() {
        // Círculo rojo; lo transparente trae negro, como en casi todos los juegos.
        let im = RgbaImage::from_fn(64, 64, |x, y| if (x as i32 - 32).pow(2) + (y as i32 - 32).pow(2) < 400 { Rgba([220, 40, 40, 255]) } else { Rgba([0, 0, 0, 0]) });
        let p = preparar(&im, Modo::Entera);
        assert!(p.pixels().all(|q| q[0] > 200), "lo vacío toma el color de al lado");
        let r = terminar(&im, &red(&p), Modo::Entera).unwrap();
        assert_eq!(r.dimensions(), (128, 128));
        assert!(r.pixels().filter(|q| q[3] > 0).all(|q| q[0] > 200));
        assert_eq!((r.get_pixel(64, 64)[3], r.get_pixel(0, 0)[3]), (255, 0));
    }

    #[test]
    fn las_casillas_sueltas_no_se_mezclan() {
        // Tablero de casillas opacas de 24 y vacías: ninguna recibe color ni hueco de la vecina.
        let im = RgbaImage::from_fn(96, 72, |x, y| if (x / 24 + y / 24) % 2 == 0 { Rgba([30, 90, 200, 255]) } else { Rgba([0, 0, 0, 0]) });
        for modo in [Modo::Sueltas(24), Modo::Casillas(24)] {
            let r = terminar(&im, &red(&preparar(&im, modo)), modo).unwrap();
            for (x, y, q) in r.enumerate_pixels() {
                let llena = (x / 48 + y / 48) % 2 == 0;
                assert_eq!(q[3], if llena { 255 } else { 0 }, "{modo:?} {x},{y}");
                if llena { assert_eq!((q[0], q[1], q[2]), (30, 90, 200)); }
            }
        }
    }

    #[test]
    fn devuelve_el_grano_y_rechaza_cuadros_negros() {
        let im = RgbaImage::from_fn(40, 30, |x, y| { let v = 120 + ((x * 7 + y * 13) % 11) as u8 * 4; Rgba([v, v, v, 255]) });
        let lisa = RgbImage::from_pixel(80, 60, Rgb([140, 140, 140]));
        let r = terminar(&im, &lisa, Modo::Entera).unwrap();
        let (mut mi, mut ma) = (255, 0);
        for p in r.pixels() { mi = mi.min(p[0]); ma = ma.max(p[0]); }
        assert!(ma - mi > 15, "la red lo dejó liso y vuelve el grano: {mi}-{ma}");
        assert!(terminar(&im, &RgbImage::new(80, 60), Modo::Entera).is_none());
        assert!(terminar(&im, &RgbImage::new(40, 30), Modo::Entera).is_none());
    }

    #[test]
    fn las_de_la_grafica_se_miran_una_por_una() {
        // Un piso que se repite, con el brillo guardado en la transparencia.
        let im = RgbaImage::from_fn(64, 64, |x, y| { let v = ((x as f32 * 0.19634954).sin() * 60.0 + (y as f32 * 0.39269908).sin() * 40.0 + 120.0) as u8; Rgba([v, v / 2, 200 - v / 2, if x < 32 { 0 } else { 90 }]) });
        let p = preparar(&im, Modo::Grafica);
        assert_eq!(p.dimensions(), (80, 80));
        let q = im.get_pixel(56, 20);
        assert_eq!(p.get_pixel(0, 28).0, [q[0], q[1], q[2]], "el margen sigue por el otro lado");
        let r = terminar(&im, &red(&p), Modo::Grafica).unwrap();
        assert_eq!((r.get_pixel(10, 10)[3], r.get_pixel(100, 10)[3]), (0, 90));
        let (a, b) = (r.get_pixel(21, 40), im.get_pixel(10, 20));
        assert!(a[0].abs_diff(b[0]) < 12 && a[2].abs_diff(b[2]) < 12, "el color bajo el brillo se conserva");
        // Un icono: lo transparente no tiene dibujo y se rellena como siempre.
        let im = RgbaImage::from_fn(48, 48, |x, _| if x > 20 { Rgba([250, 250, 250, 255]) } else { Rgba([0, 0, 0, 0]) });
        assert!(preparar(&im, Modo::Grafica).pixels().all(|p| p[0] > 240));
    }

    #[test]
    fn las_luces_no_dejan_un_cuadro_alrededor() {
        // Color multiplicado por la transparencia, y una luz con fondo negro: lo vacío sigue negro.
        let brillo = |x: u32, y: u32| (255.0 - ((x as f32 - 32.0).powi(2) + (y as f32 - 32.0).powi(2)).sqrt() * 10.0).clamp(0.0, 255.0) as u8;
        let por = RgbaImage::from_fn(64, 64, |x, y| { let a = brillo(x, y); Rgba([a, a / 2, 0, a]) });
        let luz = RgbaImage::from_fn(64, 64, |x, y| { let a = brillo(x, y); if a < 20 { Rgba([0, 0, 0, 0]) } else { Rgba([255, 200, 80, a]) } });
        assert!(multiplicada(&por) && !multiplicada(&luz));
        for im in [&por, &luz] {
            let p = preparar(im, Modo::Grafica);
            assert!(p.get_pixel(20, 40)[0] > 200, "la red no ve el negro");
            let r = terminar(im, &red(&p), Modo::Grafica).unwrap();
            assert!(r.get_pixel(2, 2).0[..3].iter().all(|c| *c < 3) && r.get_pixel(64, 64)[0] > 240);
        }
        let r = terminar(&por, &red(&preparar(&por, Modo::Grafica)), Modo::Grafica).unwrap();
        assert!(r.pixels().all(|p| p[0] <= p[3].saturating_add(1)), "sigue multiplicada");
    }

    #[test]
    fn distingue_fotos_de_dibujos() {
        let dibujo = RgbaImage::from_fn(64, 64, |x, _| if x < 30 { Rgba([250, 200, 180, 255]) } else { Rgba([40, 60, 200, 255]) });
        let foto = RgbaImage::from_fn(64, 64, |x, y| { let v = 100 + ((x * 7 + y * 13) % 31) as u8; Rgba([v, v, v, 255]) });
        assert!(es_foto(&foto, Modo::Entera) && !es_foto(&dibujo, Modo::Entera) && !es_foto(&foto, Modo::Casillas(48)));
        // Lo mismo comprimido, como viene en los juegos 3D: cada cuadro queda con cuatro colores.
        let dxt = |im: &RgbaImage| {
            let (w, h) = im.dimensions();
            let (mut b, mut o) = (vec![0u8; (w * h / 2) as usize], vec![0u32; (w * h) as usize]);
            block_compression::encode::compress_rgba8(block_compression::CompressionVariant::BC1, im.as_raw(), &mut b, w, h, w * 4);
            texture2ddecoder::decode_bc1(&b, w as usize, h as usize, &mut o).unwrap();
            RgbaImage::from_fn(w, h, |x, y| { let p = o[(y * w + x) as usize].to_le_bytes(); Rgba([p[2], p[1], p[0], 255]) })
        };
        let suave = RgbaImage::from_fn(64, 64, |x, y| { let v = (120.0 + 50.0 * ((x as f32 * 0.5).sin() * (y as f32 * 0.35).cos())) as u8; Rgba([v, v / 2, 40, 255]) });
        assert!(comprimida(&dxt(&suave)) && es_foto(&dxt(&suave), Modo::Grafica) && !es_foto(&dxt(&dibujo), Modo::Grafica));
        // Dibujo de puntos grandes: pocos colores por cuadro, pero no es DXT.
        let puntos = RgbaImage::from_fn(64, 64, |x, y| Rgba([[250, 20, 20, 255], [20, 250, 20, 255], [20, 20, 250, 255], [240, 240, 20, 255]][((x / 2 + y / 2 * 3) % 4) as usize]));
        assert!(!es_foto(&puntos, Modo::Grafica));
    }

    #[test]
    fn medidas_que_no_son_multiplo_de_la_casilla() {
        let im = RgbaImage::from_pixel(50, 31, Rgba([9, 200, 60, 255]));
        let m = Modo::Sueltas(24);
        let r = terminar(&im, &red(&preparar(&im, m)), m).unwrap();
        assert!(r.dimensions() == (100, 62) && r.pixels().all(|p| p.0 == [9, 200, 60, 255]));
    }
}
