//! Borra el texto de una imagen y escribe la traducción encima. Tres pasos por bloque:
//! 1. separar las letras del fondo y rehacer ese fondo;
//! 2. copiar el estilo (color, degradado, borde, grosor, tamaño);
//! 3. escribir donde estaba, usando el sitio libre de los lados.
use crate::{Bloque, Caja};
use ab_glyph::{point, Font, FontRef, GlyphId, PxScale, ScaleFont};
use image::{imageops, RgbaImage};

const GRUESA: &[u8] = include_bytes!("../letras/FiraSansCondensed-Bold.ttf");
const MEDIA: &[u8] = include_bytes!("../letras/FiraSansCondensed-Medium.ttf");
/// Alto de las mayúsculas y de las minúsculas, en partes del tamaño de la letra.
const MAYUS: f32 = 0.69;
const MINUS: f32 = 0.53;

type Color = [f32; 3];

struct Estilo {
    /// Arriba, en medio y abajo: muchos títulos van en degradado.
    relleno: [Color; 3],
    borde: Option<(Color, f32)>,
    /// Grosor del trazo, en partes del alto.
    grosor: f32,
    opaco: f32,
}

/// Un renglón ya borrado: por dónde iban sus letras.
struct Hueco { arriba: i32, abajo: i32, izq: i32, der: i32 }

/// `im` mide `escala` veces lo que medía la imagen que se leyó. Solo cambian los bloques con traducción.
pub fn pintar(im: &RgbaImage, bloques: &[Bloque], escala: u32) -> RgbaImage {
    let e = escala.max(1) as i32;
    let por = |c: Caja| Caja { x: c.x * e, y: c.y * e, w: c.w * e, h: c.h * e };
    let (parados, acostados): (Vec<_>, Vec<_>) = bloques.iter().map(|b| Bloque { caja: por(b.caja), renglones: b.renglones.iter().map(|&c| por(c)).collect(), ..b.clone() }).partition(|b| b.vertical);
    let mut r = derechos(im.clone(), &acostados);
    if parados.iter().any(cambia) {
        // De arriba abajo: se acuesta la imagen, se trabaja igual y se vuelve a parar.
        let ancho = im.width() as i32;
        let gira = |c: Caja| Caja { x: c.y, y: ancho - c.x - c.w, w: c.h, h: c.w };
        let b: Vec<_> = parados.iter().map(|b| Bloque { caja: gira(b.caja), renglones: b.renglones.iter().map(|&c| gira(c)).collect(), ..b.clone() }).collect();
        r = imageops::rotate90(&derechos(imageops::rotate270(&r), &b));
    }
    r
}

fn es_oriental(t: &str) -> bool { t.chars().any(|c| c as u32 > 0x3000) }

fn cambia(b: &Bloque) -> bool {
    let t = b.traduccion.trim();
    !t.is_empty() && t != b.texto.trim()
}

fn derechos(mut im: RgbaImage, bloques: &[Bloque]) -> RgbaImage {
    // Primero se borra todo: el sitio libre de un texto depende de sus vecinos.
    let listos: Vec<_> = bloques.iter().filter(|b| cambia(b)).filter_map(|b| {
        let (mut huecos, mut estilo) = (vec![], None);
        for &c in &b.renglones {
            if let Some((h, s)) = borrar(&mut im, c, es_oriental(&b.texto)) { huecos.push(h); estilo.get_or_insert(s); }
        }
        Some((b, huecos, estilo?))
    }).collect();
    for (b, huecos, estilo) in &listos {
        // Los textos del mismo alto (un menú) van todos con la misma letra.
        let parejos: Vec<f32> = listos.iter().filter(|(o, ..)| (o.renglones[0].h - b.renglones[0].h).abs() * 4 <= b.renglones[0].h).map(|(.., e)| e.grosor).collect();
        let gruesa = parejos.iter().sum::<f32>() / parejos.len() as f32 > 0.175;
        escribir(&mut im, b, huecos, estilo, gruesa, bloques);
    }
    im
}

fn lejos(a: Color, b: Color) -> f32 { (0..3).map(|i| (a[i] - b[i]).abs()).fold(0.0, f32::max) }

fn mediana(mut v: Vec<Color>) -> Option<Color> {
    if v.is_empty() { return None; }
    let m = v.len() / 2;
    Some([0, 1, 2].map(|c| { v.sort_unstable_by(|a, b| a[c].total_cmp(&b[c])); v[m][c] }))
}

/// El trozo de imagen alrededor de un renglón, en colores ya mezclados con su transparencia.
struct Trozo { x: i32, y: i32, w: usize, h: usize, px: Vec<[f32; 4]> }

impl Trozo {
    fn sacar(im: &RgbaImage, c: Caja, mas: i32) -> Trozo {
        let (x, y) = ((c.x - mas).max(0), (c.y - mas).max(0));
        let (x2, y2) = ((c.x + c.w + mas).min(im.width() as i32), (c.y + c.h + mas).min(im.height() as i32));
        let (w, h) = ((x2 - x).max(0) as usize, (y2 - y).max(0) as usize);
        let px = (0..w * h).map(|i| {
            let p = im.get_pixel(x as u32 + (i % w) as u32, y as u32 + (i / w) as u32);
            let a = p[3] as f32 / 255.0;
            [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, p[3] as f32]
        }).collect();
        Trozo { x, y, w, h, px }
    }

    /// Rellena lo marcado con lo que hay alrededor: cada punto mira al conocido más cercano de cada lado.
    fn rellenar(&self, tapar: &[bool]) -> Vec<[f32; 4]> {
        let (w, h) = (self.w, self.h);
        let mut suma = vec![([0f32; 4], 0f32); w * h];
        let mut pasar = |linea: &mut dyn Iterator<Item = usize>| {
            let (mut ult, mut d): (Option<[f32; 4]>, f32) = (None, 0.0);
            for i in linea {
                if !tapar[i] {
                    // Promedio suave: un solo punto raro del borde no deja una raya.
                    ult = Some(match ult { Some(u) if d == 0.0 => [0, 1, 2, 3].map(|c| u[c] * 0.5 + self.px[i][c] * 0.5), _ => self.px[i] });
                    d = 0.0;
                } else if let Some(u) = ult {
                    d += 1.0;
                    let p = 1.0 / (d * d);
                    for c in 0..4 { suma[i].0[c] += u[c] * p; }
                    suma[i].1 += p;
                }
            }
        };
        for y in 0..h { pasar(&mut (y * w..(y + 1) * w)); pasar(&mut (y * w..(y + 1) * w).rev()); }
        for x in 0..w { pasar(&mut (0..h).map(|y| y * w + x)); pasar(&mut (0..h).rev().map(|y| y * w + x)); }
        let mut r: Vec<_> = (0..w * h).map(|i| if tapar[i] && suma[i].1 > 0.0 { suma[i].0.map(|v| v / suma[i].1) } else { self.px[i] }).collect();
        for vuelta in 0..40 {
            // Una pasada de ida y otra de vuelta, para que no se cargue hacia un lado.
            for k in 0..w * h {
                let i = if vuelta % 2 == 0 { k } else { w * h - 1 - k };
                if !tapar[i] { continue; }
                let (x, y) = (i % w, i / w);
                let (mut s, mut n) = ([0f32; 4], 0.0);
                for (si, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (y > 0, i.wrapping_sub(w)), (y + 1 < h, i + w)] {
                    if si { for c in 0..4 { s[c] += r[j][c]; } n += 1.0; }
                }
                if n > 0.0 { r[i] = s.map(|v| v / n); }
            }
        }
        r
    }
}

/// Crece (o mide) una máscara: distancia de cada punto marcado al primero sin marcar.
fn hondura(m: &[bool], w: usize, h: usize) -> Vec<f32> {
    let mut d: Vec<f32> = m.iter().map(|&v| if v { 1e6 } else { 0.0 }).collect();
    let en = |d: &[f32], x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { 0.0 } else { d[y as usize * w + x as usize] };
    for ida in [true, false] {
        for k in 0..w * h {
            let i = if ida { k } else { w * h - 1 - k };
            if d[i] == 0.0 { continue; }
            let (x, y, s) = ((i % w) as i32, (i / w) as i32, if ida { -1 } else { 1 });
            d[i] = d[i].min(en(&d, x + s, y) + 1.0).min(en(&d, x, y + s) + 1.0).min(en(&d, x + s, y + s) + 1.414).min(en(&d, x - s, y + s) + 1.414);
        }
    }
    d
}

/// Deja solo las manchas que están sobre el renglón: el marco de un botón o el dibujo de al lado no son letras.
fn solo_letras(m: &mut [bool], w: usize, h: usize, dentro: &dyn Fn(usize, usize) -> bool) {
    let mut visto = vec![false; w * h];
    for i0 in 0..w * h {
        if !m[i0] || visto[i0] { continue; }
        let (mut pila, mut todos, mut n) = (vec![i0], vec![], 0);
        visto[i0] = true;
        while let Some(i) = pila.pop() {
            let (x, y) = (i % w, i / w);
            todos.push(i);
            if dentro(x, y) { n += 1; }
            for b in y.saturating_sub(1)..(y + 2).min(h) {
                for a in x.saturating_sub(1)..(x + 2).min(w) {
                    let j = b * w + a;
                    if m[j] && !visto[j] { visto[j] = true; pila.push(j); }
                }
            }
        }
        if n * 2 < todos.len() { for i in todos { m[i] = false; } }
    }
}

/// Borra un renglón de la imagen y cuenta cómo era. None = no se distinguen letras.
fn borrar(im: &mut RgbaImage, c: Caja, oriental: bool) -> Option<(Hueco, Estilo)> {
    let mas = (c.h / 4).max(4);
    let t = Trozo::sacar(im, c, mas);
    let (w, h) = (t.w, t.h);
    if w < 4 || h < 4 { return None; }
    // El borde del trozo es fondo seguro; lo de adentro se sospecha entero.
    let (cx, cy) = (c.x - t.x, c.y - t.y);
    let en_caja = |x: usize, y: usize| (x as i32) >= cx && (y as i32) >= cy && (x as i32) < cx + c.w && (y as i32) < cy + c.h;
    let orilla: Vec<usize> = (0..w * h).filter(|&i| !en_caja(i % w, i / w)).collect();
    let claras = orilla.iter().filter(|&&i| t.px[i][3] < 32.0).count();
    let hueca = orilla.len() < 8 || claras * 10 > orilla.len() * 8;
    let (mut letras, ruido, fondo): (Vec<bool>, f32, Vec<[f32; 4]>);
    if hueca {
        letras = (0..w * h).map(|i| t.px[i][3] > 24.0).collect();
        ruido = 0.0;
        fondo = vec![[0.0; 4]; w * h];
    } else {
        // El fondo se calcula desde afuera de la caja y desde su propia orilla (afuera puede haber un
        // marco); vale el que deje menos puntos raros, que es el que de verdad se parece al fondo.
        let b = (c.h / 14).max(1);
        let prueba = |b: i32| {
            let sospecha: Vec<bool> = (0..w * h).map(|i| { let (x, y) = ((i % w) as i32 - cx, (i / w) as i32 - cy); x >= b && y >= b && x < c.w - b && y < c.h - b }).collect();
            let fondo = t.rellenar(&sospecha);
            // Cuánto cambia el fondo de un punto al de al lado: en madera o piedra hay que ser menos sensible.
            let mut s: Vec<f32> = (1..w * h).filter(|&i| i % w > 0 && !sospecha[i] && !sospecha[i - 1]).map(|i| lejos3(t.px[i], t.px[i - 1])).collect();
            s.sort_unstable_by(f32::total_cmp);
            let ruido = s.get(s.len() * 3 / 4).copied().unwrap_or(0.0).min(40.0);
            let letras: Vec<bool> = (0..w * h).map(|i| lejos3(t.px[i], fondo[i]).max((t.px[i][3] - fondo[i][3]).abs()) > 22.0 + ruido * 2.0).collect();
            (letras.iter().filter(|v| **v).count(), letras, ruido, fondo)
        };
        let (fuera, dentro) = (prueba(0), prueba(b));
        (_, letras, ruido, fondo) = if dentro.0 * 10 < fuera.0 * 9 { dentro } else { fuera };
    }
    solo_letras(&mut letras, w, h, &|x, y| en_caja(x, y) && (y as i32 - cy) * 10 >= c.h && (cy + c.h - y as i32) * 10 >= c.h);
    let (hueco, estilo) = estilo(&t, c, &letras, &fondo, hueca, oriental)?;
    // Un poco más que las letras: se lleva el suavizado y la sombra.
    let afuera: Vec<bool> = letras.iter().map(|v| !v).collect();
    let crece = 1.5 + c.h as f32 / if hueca { 12.0 } else { 20.0 };
    let d = hondura(&afuera, w, h);
    // hondura() toma el límite del trozo como borde; aquí solo cuenta la distancia a las letras.
    let tapar: Vec<bool> = (0..w * h).map(|i| letras[i] || (d[i] <= crece && cerca(&letras, w, h, i, crece))).collect();
    let mut nuevo = if hueca { (0..w * h).map(|i| if tapar[i] { [0.0; 4] } else { t.px[i] }).collect() } else { t.rellenar(&tapar) };
    if !hueca && ruido > 3.0 { veta(&t, &tapar, &mut nuevo); }
    for i in (0..w * h).filter(|&i| tapar[i]) {
        let p = nuevo[i];
        let a = p[3].clamp(0.0, 255.0);
        let q = if a < 0.5 { [0; 4] } else { [p[0] * 255.0 / a, p[1] * 255.0 / a, p[2] * 255.0 / a, a].map(|v| v.round().clamp(0.0, 255.0) as u8) };
        im.put_pixel(t.x as u32 + (i % w) as u32, t.y as u32 + (i / w) as u32, image::Rgba(q));
    }
    Some((Hueco { arriba: hueco.arriba + t.y, abajo: hueco.abajo + t.y, izq: hueco.izq + t.x, der: hueco.der + t.x }, estilo))
}

fn lejos3(a: [f32; 4], b: [f32; 4]) -> f32 { lejos([a[0], a[1], a[2]], [b[0], b[1], b[2]]) }

fn cerca(m: &[bool], w: usize, h: usize, i: usize, r: f32) -> bool {
    let (x, y, k) = ((i % w) as i32, (i / w) as i32, r as i32);
    (-k..=k).any(|b| (-k..=k).any(|a| {
        let (p, q) = (x + a, y + b);
        p >= 0 && q >= 0 && p < w as i32 && q < h as i32 && (a * a + b * b) as f32 <= r * r && m[q as usize * w + p as usize]
    }))
}

/// Devuelve al fondo rehecho su grano (madera, papel, piedra), copiado del trozo vecino en espejo.
fn veta(t: &Trozo, tapar: &[bool], nuevo: &mut [[f32; 4]]) {
    let (w, h) = (t.w as i32, t.h as i32);
    let liso = |x: i32, y: i32| -> Option<[f32; 3]> {
        let (mut s, mut n) = ([0f32; 3], 0.0);
        for b in -2..=2 { for a in -2..=2 {
            let (p, q) = (x + a, y + b);
            if p < 0 || q < 0 || p >= w || q >= h { continue; }
            let j = (q * w + p) as usize;
            if !tapar[j] { for c in 0..3 { s[c] += t.px[j][c]; } n += 1.0; }
        } }
        (n >= 12.0).then(|| s.map(|v| v / n))
    };
    for i in (0..tapar.len()).filter(|&i| tapar[i]) {
        let (x, y) = (i as i32 % w, i as i32 / w);
        // El punto libre más cercano en línea recta, y otro tanto más allá (espejo).
        let dado = (1..w.max(h)).find_map(|d| [(0, -d), (0, d), (-d, 0), (d, 0)].into_iter().find(|&(a, b)| {
            let (p, q) = (x + a * 2, y + b * 2);
            let libre = |p: i32, q: i32| p >= 0 && q >= 0 && p < w && q < h && !tapar[(q * w + p) as usize];
            libre(x + a, y + b) && libre(p, q)
        }).map(|(a, b)| (x + a * 2, y + b * 2)));
        let Some((p, q)) = dado else { continue };
        let (Some(l), o) = (liso(p, q), t.px[(q * w + p) as usize]) else { continue };
        for c in 0..3 { nuevo[i][c] = (nuevo[i][c] + (o[c] - l[c]).clamp(-40.0, 40.0)).clamp(0.0, nuevo[i][3]); }
    }
}

fn resalta(v: &[usize], puro: &dyn Fn(usize) -> Color, orilla: Color) -> Vec<usize> {
    let (Some(&a), Some(&b)) = (v.iter().min_by(|&&a, &&b| lejos(puro(a), orilla).total_cmp(&lejos(puro(b), orilla))), v.iter().max_by(|&&a, &&b| lejos(puro(a), orilla).total_cmp(&lejos(puro(b), orilla)))) else { return vec![] };
    let (mut ca, mut cb) = (puro(a), puro(b));
    let mut g: (Vec<usize>, Vec<usize>) = (vec![], vec![]);
    for _ in 0..4 {
        g = v.iter().partition(|&&i| lejos(puro(i), ca) < lejos(puro(i), cb));
        let media = |g: &[usize], c: Color| if g.is_empty() { c } else { [0, 1, 2].map(|k| g.iter().map(|&i| puro(i)[k]).sum::<f32>() / g.len() as f32) };
        (ca, cb) = (media(&g.0, ca), media(&g.1, cb));
    }
    if lejos(ca, cb) > 90.0 && g.0.len().min(g.1.len()) * 6 > v.len() { g.1 } else { v.to_vec() }
}

fn estilo(t: &Trozo, c: Caja, letras: &[bool], fondo: &[[f32; 4]], hueca: bool, oriental: bool) -> Option<(Hueco, Estilo)> {
    let (w, h) = (t.w, t.h);
    let hay: Vec<usize> = (0..w * h).filter(|&i| letras[i]).collect();
    if hay.len() < 12 { return None; }
    // Alto real de las letras: se descartan los renglones de puntos casi vacíos (motas).
    // Una raya larga (una tabla, un subrayado) tampoco cuenta.
    let filas: Vec<usize> = (0..h).map(|y| letras[y * w..(y + 1) * w].split(|v| !v).map(|r| if r.len() > h * 5 / 4 { 0 } else { r.len() }).sum()).collect();
    let tope = filas.iter().max()? / 12;
    // Abajo cuenta la línea donde se apoyan: el rabo de la «p» tiene muchos menos puntos.
    let apoyo = if oriental { tope } else { filas.iter().max()? * 3 / 10 };
    let (arriba, abajo) = (filas.iter().position(|&n| n > tope)? as i32, filas.iter().rposition(|&n| n > apoyo)? as i32 + 1);
    let (izq, der) = hay.iter().fold((w, 0), |(a, b), i| (a.min(i % w), b.max(i % w)));
    let alto = (abajo - arriba).max(1) as f32;

    let d = hondura(letras, w, h);
    let mut hondos: Vec<f32> = hay.iter().map(|&i| d[i]).collect();
    hondos.sort_unstable_by(f32::total_cmp);
    let trazo = hondos[hondos.len() * 19 / 20];
    let puro = |i: usize| { let p = t.px[i]; let a = p[3].max(1.0) / 255.0; [p[0] / a, p[1] / a, p[2] / a] };
    let tercio = |i: usize| (((i / w) as f32 - arriba as f32) / alto * 3.0).clamp(0.0, 2.9) as usize;
    // El centro del trazo es el relleno, haya borde o no.
    let centro: Vec<usize> = hay.iter().copied().filter(|&i| d[i] >= trazo * 0.7).collect();
    // La orilla de la caja, no la del trozo: un botón claro puede estar sobre un fondo oscuro.
    let orilla = mediana((0..w * h).filter(|&i| {
        let (x, y) = ((i % w) as i32 + t.x - c.x, (i / w) as i32 + t.y - c.y);
        x >= 0 && y >= 0 && x < c.w && y < c.h && x.min(y).min(c.w - 1 - x).min(c.h - 1 - y) == 0
    }).map(|i| [t.px[i][0], t.px[i][1], t.px[i][2]]).collect())?;
    // Entre letra y letra puede quedar fondo o resplandor: si hay dos colores, la letra es el que más resalta.
    let centro = if hueca { centro } else { resalta(&centro, &puro, orilla) };
    let todo = mediana(centro.iter().map(|&i| puro(i)).collect())?;
    let relleno = [0, 1, 2].map(|k| {
        let v: Vec<Color> = centro.iter().filter(|&&i| tercio(i) == k).map(|&i| puro(i)).collect();
        let n = v.len();
        mediana(v).filter(|&c| n >= 6 && lejos(c, todo) < 110.0).unwrap_or(todo)
    });
    let opaco = { let mut a: Vec<f32> = centro.iter().map(|&i| t.px[i][3]).collect(); a.sort_unstable_by(f32::total_cmp); a[a.len() / 2] / 255.0 };

    // Borde: puntos que no son ni el relleno, ni el fondo, ni una mezcla de los dos.
    let es_borde = |i: usize| {
        let (c, r) = (puro(i), relleno[tercio(i)]);
        if lejos(c, r) < 60.0 || t.px[i][3] < 200.0 { return false; }
        if hueca { return true; }
        let f = [fondo[i][0], fondo[i][1], fondo[i][2]];
        let (v, u) = ([0, 1, 2].map(|k| r[k] - f[k]), [0, 1, 2].map(|k| c[k] - f[k]));
        let s = ((0..3).map(|k| v[k] * u[k]).sum::<f32>() / (0..3).map(|k| v[k] * v[k]).sum::<f32>().max(1.0)).clamp(0.0, 1.0);
        (0..3).map(|k| (u[k] - v[k] * s).powi(2)).sum::<f32>().sqrt() > 38.0
    };
    let orla: Vec<usize> = hay.iter().copied().filter(|&i| es_borde(i)).collect();
    let borde = (orla.len() * 100 > hay.len() * 18).then(|| {
        let de_borde: Vec<bool> = { let mut m = vec![false; w * h]; orla.iter().for_each(|&i| m[i] = true); m };
        let contorno = hay.iter().filter(|&&i| !de_borde[i] && [i.wrapping_sub(1), i + 1, i.wrapping_sub(w), i + w].iter().any(|&j| j < w * h && (de_borde[j] || !letras[j]))).count();
        let ancho = (orla.len() as f32 / contorno.max(1) as f32).clamp(1.0, alto / 7.0);
        mediana(orla.iter().map(|&i| puro(i)).collect()).map(|c| (c, ancho.max(1.0)))
    }).flatten();
    // Si el «relleno» es el propio fondo, se tomó lo de dentro por lo de fuera.
    let (relleno, borde) = if hueca { (relleno, borde) } else {
        let f = mediana(centro.iter().map(|&i| [fondo[i][0], fondo[i][1], fondo[i][2]]).collect())?;
        match borde {
            Some((c, _)) if lejos(todo, f).min(lejos(todo, orilla)) < 45.0 => ([c; 3], None),
            None if lejos(todo, f) < 45.0 => return None,
            _ => (relleno, borde),
        }
    };
    let solo = trazo - borde.map_or(0.0, |b| b.1);
    Some((Hueco { arriba, abajo, izq: izq as i32, der: der as i32 + 1 }, Estilo { relleno, borde, grosor: (solo * 2.0 - 1.0) / alto, opaco }))
}

fn letra(gruesa: bool) -> FontRef<'static> {
    FontRef::try_from_slice(if gruesa { GRUESA } else { MEDIA }).expect("letra de REX")
}

fn ancho(f: &FontRef, t: &str, em: f32, estira: f32) -> f32 {
    let s = f.as_scaled(escala(f, em, estira));
    let mut antes: Option<GlyphId> = None;
    t.chars().map(|c| { let g = s.glyph_id(c); let k = antes.map_or(0.0, |a| s.kern(a, g)); antes = Some(g); k + s.h_advance(g) }).sum()
}

/// ab_glyph mide por el alto total de la letra, no por su tamaño.
fn escala(f: &FontRef, em: f32, estira: f32) -> PxScale {
    let y = em * f.height_unscaled() / f.units_per_em().unwrap_or(1000.0);
    PxScale { x: y * estira, y }
}

fn partir(f: &FontRef, t: &str, em: f32, estira: f32, tope: f32) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for p in t.split_whitespace() {
        match v.last_mut() {
            Some(u) if ancho(f, &format!("{u} {p}"), em, estira) <= tope => { u.push(' '); u.push_str(p); }
            _ => v.push(p.into()),
        }
    }
    v
}

/// Cuánto sitio libre hay a cada lado del renglón: fondo igual, sin dibujos ni otros textos.
fn sitio(im: &RgbaImage, c: Caja, otros: &[Bloque], propio: &Bloque) -> (i32, i32) {
    let tope = (c.w * 3 / 5 + c.h * 2).max(1);
    let (y1, y2) = (c.y.max(0), (c.y + c.h).min(im.height() as i32));
    let px = |x: i32, y: i32| { let p = im.get_pixel(x as u32, y as u32); let a = p[3] as f32 / 255.0; [p[0] as f32 * a, p[1] as f32 * a, p[2] as f32 * a, p[3] as f32] };
    let libre = |desde: i32, paso: i32| {
        let mut n = 0;
        while n < tope {
            let x = desde + paso * (n + 1);
            if x < 1 || x >= im.width() as i32 - 1 { break; }
            if otros.iter().any(|o| o != propio && x >= o.caja.x - c.h / 3 && x < o.caja.x + o.caja.w + c.h / 3 && o.caja.y < y2 && o.caja.y + o.caja.h > y1) { break; }
            let lejano = (y1..y2).filter(|&y| { let (a, b) = (px(x, y), px(desde, y)); lejos3(a, b).max((a[3] - b[3]).abs()) > 34.0 }).count() as i32;
            if lejano * 12 > y2 - y1 { return (n - c.h / 4).max(0); }
            n += 1;
        }
        n
    };
    let (w, izq, der) = (im.width() as i32, c.x.clamp(0, im.width() as i32 - 1), (c.x + c.w - 1).clamp(0, im.width() as i32 - 1));
    if w < 3 { return (0, 0); }
    (libre(izq, -1), libre(der, 1))
}

fn escribir(im: &mut RgbaImage, b: &Bloque, huecos: &[Hueco], s: &Estilo, gruesa: bool, todos: &[Bloque]) {
    let (Some(h0), Some(hn)) = (huecos.first(), huecos.last()) else { return };
    let f = letra(gruesa);
    let oriental = es_oriental(&b.texto);
    let orla = s.borde.map_or(0.0, |b| b.1);
    let mut texto: String = b.traduccion.split_whitespace().collect::<Vec<_>>().join(" ");
    if !oriental && !b.texto.chars().any(char::is_lowercase) { texto = texto.to_uppercase(); }

    // Tamaño: que las mayúsculas midan lo mismo que antes.
    let mut altos: Vec<f32> = huecos.iter().map(|h| (h.abajo - h.arriba) as f32 - orla * 2.0).collect();
    altos.sort_unstable_by(f32::total_cmp);
    let alto = altos[altos.len() / 2].max(4.0);
    let sube = if oriental || b.texto.chars().any(|c| c.is_uppercase() || c.is_numeric() || "bdfhklt".contains(c)) { MAYUS } else { MINUS };
    let em0 = if oriental { alto * 1.08 } else { alto / sube };
    // Mitad de las mayúsculas del primer y del último renglón: ahí se centra lo nuevo.
    let mitad = |h: &Hueco| h.arriba as f32 + orla + if oriental { alto / 2.0 } else { (sube - MAYUS / 2.0) * em0 };
    let (m0, mn) = (mitad(h0), mitad(hn));
    let paso0 = if huecos.len() > 1 { (mn - m0) / (huecos.len() - 1) as f32 } else { em0 * 1.15 };

    let (izq, der) = huecos.iter().fold((i32::MAX, 0), |(a, c), h| (a.min(h.izq), c.max(h.der)));
    let caja = Caja { x: izq, y: h0.arriba, w: der - izq, h: hn.abajo - h0.arriba };
    let (li, ld) = sitio(im, Caja { h: caja.h.max(1), ..caja }, todos, b);
    // ¿Alineado a la izquierda? Si otro texto empieza en el mismo sitio y acaba en otro, o es un párrafo así.
    let t = b.caja.h / b.renglones.len().max(1) as i32;
    let vecino = |o: &Caja| (o.x - b.caja.x).abs() * 4 <= t && (o.x + o.w - b.caja.x - b.caja.w).abs() * 2 > t;
    let a_la_izq = if huecos.len() > 1 { b.renglones.iter().any(|r| (r.x - b.caja.x).abs() * 4 <= t && (r.x * 2 + r.w - b.caja.x * 2 - b.caja.w).abs() > t) && b.renglones.iter().all(|r| (r.x - b.caja.x).abs() * 2 <= t) }
        else { todos.iter().any(|o| o != b && vecino(&o.caja)) };
    let centro = (izq + der) as f32 / 2.0;
    let parejo = li.min(ld) as f32 * 2.0 + caja.w as f32;
    let cabe = (if a_la_izq { (caja.w + ld) as f32 } else { parejo }).max(caja.w as f32) - orla * 2.0;
    // Un párrafo no se estira de lado a lado: queda parecido al de antes.
    let cabe = if huecos.len() > 1 { cabe.min(caja.w as f32 * 1.12) } else { cabe };

    let alto_total = (mn - m0) + em0 * MAYUS;
    let (mut em, mut estira) = (em0, 1.0);
    let lineas = loop {
        let l = if huecos.len() > 1 { partir(&f, &texto, em, estira, cabe) } else { vec![texto.clone()] };
        let paso = paso0 * em / em0;
        let bien = l.iter().all(|r| ancho(&f, r, em, estira) <= cabe) && (l.len() <= huecos.len() || paso * (l.len() - 1) as f32 + em * MAYUS <= alto_total * 1.08);
        if bien || em < em0 * 0.3 { break l; }
        // Primero un poco más estrecha; si no alcanza, más chica.
        if estira > 0.88 { estira -= 0.04 } else { em *= 0.95 }
    };
    let paso = paso0 * em / em0;
    let tilde = if lineas[0].chars().any(|c| "ÁÉÍÓÚÑÜÄÖÀÈÌÒÙÂÊÔÃÕÇÅ".contains(c)) { 0.98 } else { 0.76 };
    // Con menos renglones que antes, un párrafo sigue empezando arriba; un cartel se centra.
    let primera = if a_la_izq && lineas.len() < huecos.len() { m0 } else { (m0 + mn) / 2.0 - paso * (lineas.len() - 1) as f32 / 2.0 }
        .max(em * (tilde - MAYUS / 2.0) + orla);
    for (i, l) in lineas.iter().enumerate() {
        let an = ancho(&f, l, em, estira);
        let x = if a_la_izq { izq as f32 + orla } else { (centro - an / 2.0).clamp(1.0, (im.width() as f32 - an - 1.0).max(1.0)) };
        renglon(im, &f, l, x, primera + paso * i as f32 + em * MAYUS / 2.0, em, estira, s);
    }
}

/// ¿El texto va sobre un dibujo con mucho detalle? Ahí el fondo rehecho se puede notar.
pub fn dudosa(im: &RgbaImage, b: &Bloque) -> bool {
    b.renglones.iter().any(|&c| {
        let t = Trozo::sacar(im, c, (c.h / 4).max(4));
        let fuera = |i: usize| { let (x, y) = ((i % t.w) as i32 + t.x, (i / t.w) as i32 + t.y); x < c.x || y < c.y || x >= c.x + c.w || y >= c.y + c.h };
        let v: Vec<f32> = (1..t.px.len()).filter(|&i| i % t.w > 0 && fuera(i) && fuera(i - 1)).map(|i| lejos3(t.px[i], t.px[i - 1]).max((t.px[i][3] - t.px[i - 1][3]).abs())).collect();
        !v.is_empty() && v.iter().filter(|&&d| d > 24.0).count() * 10 > v.len()
    })
}

#[allow(clippy::too_many_arguments)]
fn renglon(im: &mut RgbaImage, f: &FontRef, t: &str, x: f32, base: f32, em: f32, estira: f32, s: &Estilo) {
    let esc = escala(f, em, estira);
    let sf = f.as_scaled(esc);
    let r = s.borde.map_or(0.0, |b| b.1);
    let m = r.ceil() as i32 + 2;
    let (x0, y0) = (x.floor() as i32 - m - (em * 0.1) as i32, (base - em).floor() as i32 - m);
    let (w, h) = ((ancho(f, t, em, estira) + em * 0.3) as i32 + m * 2 + 2, (em * 1.4) as i32 + m * 2 + 2);
    let mut tinta = vec![0f32; (w * h) as usize];
    let (mut px, mut antes) = (x, None);
    for c in t.chars() {
        let g = sf.glyph_id(c);
        if let Some(a) = antes { px += sf.kern(a, g); }
        if let Some(o) = f.outline_glyph(g.with_scale_and_position(esc, point(px, base))) {
            let b = o.px_bounds();
            o.draw(|a, c, v| {
                let (p, q) = (b.min.x as i32 + a as i32 - x0, b.min.y as i32 + c as i32 - y0);
                if p >= 0 && q >= 0 && p < w && q < h { let t = &mut tinta[(q * w + p) as usize]; *t = (*t + v).min(1.0); }
            });
        }
        px += sf.h_advance(g);
        antes = Some(g);
    }
    let orla = |p: i32, q: i32| -> f32 {
        let k = r.ceil() as i32;
        let mut v = 0f32;
        for b in -k..=k { for a in -k..=k {
            let (i, j) = (p + a, q + b);
            if i < 0 || j < 0 || i >= w || j >= h { continue; }
            // El borde del círculo también va suavizado.
            v = v.max(tinta[(j * w + i) as usize] * (r + 0.5 - ((a * a + b * b) as f32).sqrt()).clamp(0.0, 1.0));
        } }
        v
    };
    let arriba = base - em * MAYUS;
    for q in 0..h { for p in 0..w {
        let (ix, iy) = (x0 + p, y0 + q);
        if ix < 0 || iy < 0 || ix >= im.width() as i32 || iy >= im.height() as i32 { continue; }
        let punto = im.get_pixel_mut(ix as u32, iy as u32);
        if let Some((c, _)) = s.borde { poner(punto, c, orla(p, q) * s.opaco); }
        let k = (((iy as f32 + 0.5 - arriba) / (em * MAYUS) * 3.0 - 0.5) / 1.0).clamp(0.0, 2.0);
        let (i, fr) = ((k as usize).min(1), k - (k as usize).min(1) as f32);
        let c = [0, 1, 2].map(|n| s.relleno[i][n] * (1.0 - fr) + s.relleno[i + 1][n] * fr);
        poner(punto, c, tinta[(q * w + p) as usize] * s.opaco);
    } }
}

/// Pinta un color sobre un punto que puede ser transparente.
fn poner(p: &mut image::Rgba<u8>, c: Color, a: f32) {
    if a <= 0.002 { return; }
    let de = p[3] as f32 / 255.0;
    let sale = a + de * (1.0 - a);
    for n in 0..3 { p[n] = ((c[n] * a + p[n] as f32 * de * (1.0 - a)) / sale).round().clamp(0.0, 255.0) as u8; }
    p[3] = (sale * 255.0).round().clamp(0.0, 255.0) as u8;
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use image::Rgba;

    /// Un botón azul en degradado (o nada de fondo) con «letras» blancas de borde negro.
    fn boton(hueco: bool) -> (RgbaImage, RgbaImage, Bloque) {
        let limpio = RgbaImage::from_fn(200, 60, |_, y| if hueco { Rgba([0; 4]) } else { Rgba([30, 60 + y as u8, 160, 255]) });
        let mut im = limpio.clone();
        for l in 0..5u32 {
            for (m, c) in [(0u32, 0u8), (2, 255)] {
                for y in 18 + m..42 - m { for x in 60 + l * 16 + m..60 + l * 16 + 10 - m { im.put_pixel(x, y, Rgba([c, c, c, 255])); } }
            }
        }
        let caja = Caja { x: 54, y: 12, w: 88, h: 36 };
        (im, limpio, Bloque { texto: "HHHHH".into(), traduccion: "Hola".into(), caja, renglones: vec![caja], vertical: false })
    }

    #[test]
    fn sin_traduccion_no_cambia_ni_un_punto() {
        let (im, _, mut b) = boton(false);
        for t in ["", "HHHHH", " HHHHH "] {
            b.traduccion = t.into();
            assert!(pintar(&im, &[b.clone()], 1) == im);
        }
    }

    #[test]
    fn rehace_el_fondo_y_copia_los_colores() {
        for hueco in [false, true] {
            let (im, limpio, b) = boton(hueco);
            let r = pintar(&im, &[b], 1);
            // Lejos del texto no se toca nada; los puntos vuelven a ser fondo o letra nueva.
            for (x, y, p) in r.enumerate_pixels() { if !(30..170).contains(&x) || !(8..52).contains(&y) { assert_eq!(p, limpio.get_pixel(x, y)); } }
            let d = |p: &Rgba<u8>, q: &Rgba<u8>| (0..4).map(|c| p[c].abs_diff(q[c])).max().unwrap();
            let fondo = r.enumerate_pixels().filter(|(x, y, p)| d(p, limpio.get_pixel(*x, *y)) < 12).count();
            let blancos = r.pixels().filter(|p| d(p, &Rgba([255; 4])) < 20).count();
            let negros = r.pixels().filter(|p| d(p, &Rgba([0, 0, 0, 255])) < 40).count();
            assert!(fondo > 200 * 60 - 1700 && blancos > 80 && negros > 40, "{hueco}: {fondo} {blancos} {negros}");
        }
    }

    #[test]
    fn al_doble_y_acostado_sale_del_mismo_tamano() {
        let (im, _, mut b) = boton(false);
        let doble = imageops::resize(&im, 400, 120, imageops::FilterType::Nearest);
        assert!(pintar(&doble, &[b.clone()], 2) != doble);
        let parada = imageops::rotate90(&im);
        b.caja = Caja { x: 60 - 48, y: 54, w: 36, h: 88 };
        (b.renglones, b.vertical) = (vec![b.caja], true);
        let r = pintar(&parada, &[b], 1);
        assert!(r.dimensions() == parada.dimensions() && r != parada);
    }

    #[test]
    fn un_texto_larguisimo_o_pegado_al_borde_no_se_cae() {
        let (im, _, mut b) = boton(false);
        b.traduccion = "Una traducción larguísima que no cabe de ninguna manera en un botón".into();
        pintar(&im, &[b.clone()], 1);
        b.caja = Caja { x: -5, y: -5, w: 400, h: 200 };
        b.renglones = vec![b.caja, Caja { x: 190, y: 50, w: 50, h: 50 }, Caja { x: 500, y: 500, w: 9, h: 9 }];
        pintar(&im, &[b], 1);
    }
}
