//! Imagen limpia para las consolas de píxeles (NES, SNES, Game Boy…): redondea las escaleras de los dibujos y
//! agranda parejo hasta el tamaño de la ventana. Firmado: CAZU

/// Escalera fuera: donde dos vecinos que se tocan son del mismo color, la esquina de ese punto se corta en diagonal.
/// `n` = en cuántos se parte cada punto (2 o 4). Lo liso y las tramas de puntos quedan como los hizo el juego.
fn alisar(o: &[u32], w: usize, h: usize, n: usize) -> Vec<u32> {
    let mut s = vec![0; w * h * n * n];
    let sw = w * n;
    for y in 0..h {
        let (arriba, abajo) = (y.saturating_sub(1) * w, (y + 1).min(h - 1) * w);
        for x in 0..w {
            let c = o[y * w + x];
            let k = y * n * sw + x * n;
            for f in 0..n { s[k + f * sw..][..n].fill(c); }
            let (a, d) = (o[arriba + x], o[abajo + x]);
            let (i, r) = (o[y * w + x.saturating_sub(1)], o[y * w + (x + 1).min(w - 1)]);
            if a == d || i == r { continue }
            for (col, dx, dy) in [(a, 0, 0), (a, n - 1, 0), (d, 0, n - 1), (d, n - 1, n - 1)] {
                if col == c || col != if dx == 0 { i } else { r } { continue }
                let esquina = k + dy * sw + dx;
                if n == 2 { s[esquina] = mezcla(c, col, 128); continue }
                s[esquina] = col;
                s[if dx == 0 { esquina + 1 } else { esquina - 1 }] = mezcla(c, col, 128);
                s[if dy == 0 { esquina + sw } else { esquina - sw }] = mezcla(c, col, 128);
            }
        }
    }
    s
}

/// Mezcla dos colores 0RGB; `t` va de 0 (todo `a`) a 256 (todo `b`).
fn mezcla(a: u32, b: u32, t: u32) -> u32 {
    if t == 0 || a == b { return a }
    let f = |m: u32, k: u32| ((((a >> k) & m) * (256 - t) + ((b >> k) & m) * t) >> 8) & m;
    f(0xff00ff, 0) | f(0xff, 8) << 8
}

/// Para cada punto de la salida: de qué dos puntos sale y cuánto del segundo. Solo mezcla en la frontera entre dos.
fn tabla(de: usize, a: usize) -> Vec<(usize, usize, u32)> {
    let k = a as f64 / de as f64;
    (0..a).map(|i| {
        let p = (i as f64 + 0.5) / k - 0.5;
        let (b, f) = (p.floor(), p - p.floor());
        let t = ((f - 0.5) * k.max(1.0) + 0.5).clamp(0.0, 1.0);
        let en = |v: f64| v.clamp(0.0, de as f64 - 1.0) as usize;
        (en(b), en(b + 1.0), (t * 256.0) as u32)
    }).collect()
}

/// La imagen del juego lista para una ventana de ese tamaño. `None` = va mejor tal cual (ya es grande o no se agranda).
pub fn limpiar(o: &[u32], w: usize, h: usize, ventana: (usize, usize)) -> Option<(Vec<u32>, usize, usize)> {
    if w == 0 || h == 0 || h > 400 || w > 640 || o.len() < w * h { return None }
    let k = (ventana.0 as f64 / w as f64).min(ventana.1 as f64 / h as f64);
    if k <= 1.0 { return None }
    let n = if k > 2.5 { 4 } else { 2 };
    let (im, iw, ih) = (alisar(o, w, h, n), w * n, h * n);
    // Más de 1440 de alto no se nota y sí gasta procesador.
    let k = k.min(1440.0 / h as f64).max(1.0);
    let (sw, sh) = ((w as f64 * k).round() as usize, (h as f64 * k).round() as usize);
    let (tx, ty) = (tabla(iw, sw), tabla(ih, sh));
    let mut s = Vec::with_capacity(sw * sh);
    let mut antes = None;
    for (a, b, t) in ty {
        // Muchos renglones seguidos son iguales: se copian.
        if t % 256 == 0 && antes == Some((a, b, t)) { s.extend_from_within(s.len() - sw..); continue }
        antes = Some((a, b, t));
        let (ra, rb) = (&im[a * iw..][..iw], &im[b * iw..][..iw]);
        s.extend(tx.iter().map(|&(i, j, u)| mezcla(mezcla(ra[i], ra[j], u), mezcla(rb[i], rb[j], u), t)));
    }
    Some((s, sw, sh))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn alisa_la_diagonal_y_no_cambia_lo_liso() {
        // Media imagen blanca en diagonal.
        let o: Vec<u32> = (0..64).map(|i| if i % 8 > i / 8 { 0xffffff } else { 0 }).collect();
        // El escalón de un punto se vuelve una recta: la frontera avanza parejo, de a un cuarto.
        let d = alisar(&o, 8, 8, 4);
        let borde: Vec<u32> = (8..24).map(|y| d[y * 32..][..32].iter().map(|&c| 255 - (c & 255)).sum::<u32>()).collect();
        assert!(borde.windows(2).all(|b| (250..=260).contains(&(b[1] - b[0]))), "{borde:?}");
        let (s, w, h) = limpiar(&[0x123456; 64], 8, 8, (50, 37)).unwrap();
        assert_eq!((w, h, s.len()), (37, 37, 37 * 37));
        assert!(s.iter().all(|&c| c == 0x123456));
    }

    #[test]
    fn respeta_tamanos_raros() {
        assert!(limpiar(&[0; 4], 2, 2, (2, 2)).is_none());
        assert!(limpiar(&[0; 4], 0, 2, (20, 20)).is_none());
        assert!(limpiar(&vec![0; 640 * 480], 640, 480, (1920, 1080)).is_none());
        for v in [(300, 260), (1280, 720), (3840, 2160), (257, 900)] {
            let (s, w, h) = limpiar(&vec![7; 256 * 224], 256, 224, v).unwrap();
            assert!(s.len() == w * h && w <= v.0 + 1 && h <= v.1 + 1, "{v:?} {w}x{h}");
        }
        assert_eq!(mezcla(0xff8000, 0x0080ff, 128), 0x7f807f);
    }
}
