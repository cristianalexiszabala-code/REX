//! Encuentra y lee el texto de una imagen con PP-OCRv6: una red marca dónde hay letras y otra las lee.
use crate::{bloques, Bloque, Caja};
use image::{imageops, GrayImage, Luma, RgbImage, RgbaImage};
use rten::Model;
use rten_tensor::prelude::*;
use rten_tensor::{NdTensor, Tensor};
use std::path::Path;

/// Lado largo al que se busca el texto: más no encuentra más y tarda el doble.
const LADO: u32 = 1280;
const UMBRAL: f32 = 0.3;
const SEGURA: f32 = 0.5;
/// Alto con el que lee la segunda red.
const ALTO: u32 = 48;

pub struct Lector { det: Model, rec: Model, letras: Vec<String> }

/// Un renglón leído. `vertical` = japonés de arriba abajo.
#[derive(Clone, Debug)]
pub(crate) struct Renglon { pub texto: String, pub seguro: f32, pub caja: Caja, pub vertical: bool }

/// La lista de letras viene dentro del propio modelo («character», una por renglón).
fn letras(modelo: &[u8]) -> Option<Vec<String>> {
    let sena = b"\x0a\x09character\x12";
    let i = modelo.windows(sena.len()).rposition(|w| w == sena)? + sena.len();
    let (mut largo, mut paso, mut j) = (0usize, 0, i);
    loop {
        let b = *modelo.get(j)?;
        largo |= ((b & 127) as usize) << paso;
        (paso, j) = (paso + 7, j + 1);
        if b < 128 { break; }
        if paso > 28 { return None; }
    }
    let t = std::str::from_utf8(modelo.get(j..j.checked_add(largo)?)?).ok()?;
    Some(t.split('\n').map(String::from).collect())
}

/// Lo transparente no tiene color: se pone un fondo que haga contraste con las letras.
fn sobre(im: &RgbaImage, fondo: u8) -> RgbImage {
    RgbImage::from_fn(im.width(), im.height(), |x, y| {
        let p = im.get_pixel(x, y);
        let a = p[3] as u32;
        image::Rgb([0, 1, 2].map(|c| ((p[c] as u32 * a + fondo as u32 * (255 - a)) / 255) as u8))
    })
}

fn fondos(im: &RgbaImage) -> Vec<u8> {
    let (mut luz, mut n, mut claros) = (0u64, 0u64, 0u64);
    for p in im.pixels() {
        if p[3] < 250 { claros += 1; }
        if p[3] > 127 { luz += (p[0] as u64 * 3 + p[1] as u64 * 6 + p[2] as u64) / 10; n += 1; }
    }
    if n == 0 { return vec![]; }
    if claros * 50 < im.width() as u64 * im.height() as u64 { return vec![0]; }
    if luz / n > 110 { vec![40, 225] } else { vec![225, 40] }
}

/// BGR de -1 a 1, como se entrenaron las dos redes.
fn entrada(im: &RgbImage, w: u32, h: u32) -> NdTensor<f32, 4> {
    let mut t = NdTensor::<f32, 4>::zeros([1, 3, h as usize, w as usize]);
    for (x, y, p) in im.enumerate_pixels() {
        for c in 0..3 { t[[0, c, y as usize, x as usize]] = p[2 - c] as f32 / 127.5 - 1.0; }
    }
    t
}

impl Lector {
    pub fn abrir(modelos: &Path) -> Result<Lector, String> {
        let lee = |n: &str| std::fs::read(modelos.join(n)).map_err(|e| format!("Falta el lector de imágenes ({n}): {e}"));
        let carga = |b: Vec<u8>| Model::load(b).map_err(|e| format!("El lector de imágenes está dañado: {e}"));
        let rec = lee("rec.onnx")?;
        let letras = letras(&rec).ok_or("El lector de imágenes está dañado: no trae sus letras")?;
        Ok(Lector { det: carga(lee("det.onnx")?)?, rec: carga(rec)?, letras })
    }

    /// Los textos de la imagen que vale la pena traducir, ya juntados por párrafos.
    pub fn leer(&self, im: &RgbaImage, origen: &str) -> Result<Vec<Bloque>, String> {
        for f in fondos(im) {
            let b = bloques::juntar(self.renglones(&sobre(im, f))?, origen);
            if !b.is_empty() { return Ok(b); }
        }
        Ok(vec![])
    }

    pub(crate) fn renglones(&self, im: &RgbImage) -> Result<Vec<Renglon>, String> {
        let mut v = vec![];
        for caja in self.cajas(im)? {
            let vertical = caja.h * 2 > caja.w * 3;
            let trozo = imageops::crop_imm(im, caja.x as u32, caja.y as u32, caja.w as u32, caja.h as u32).to_image();
            let (texto, seguro) = self.leer_renglon(&if vertical { imageops::rotate270(&trozo) } else { trozo })?;
            v.push(Renglon { texto, seguro, caja, vertical });
        }
        Ok(v)
    }

    fn leer_renglon(&self, im: &RgbImage) -> Result<(String, f32), String> {
        let w = (im.width() * ALTO).div_ceil(im.height()).clamp(16, 2400);
        let chica = imageops::resize(im, w, ALTO, imageops::FilterType::Triangle);
        let t = entrada(&chica, w.max(64), ALTO);
        let s: Tensor<f32> = self.rec.run_one(t.view().into(), None).map_err(|e| e.to_string())?.try_into().map_err(|_| "salida rara del lector")?;
        let [_, pasos, clases] = s.shape()[..] else { return Err("salida rara del lector".into()) };
        let datos = s.to_vec();
        let (mut texto, mut suma, mut n, mut antes) = (String::new(), 0.0, 0, 0);
        for p in 0..pasos {
            let fila = &datos[p * clases..][..clases];
            let (i, v) = fila.iter().enumerate().fold((0, f32::MIN), |m, (i, &v)| if v > m.1 { (i, v) } else { m });
            if i != 0 && i != antes {
                texto.push_str(self.letras.get(i - 1).map_or(" ", |s| s));
                suma += v;
                n += 1;
            }
            antes = i;
        }
        Ok((texto.trim().to_string(), if n == 0 { 0.0 } else { suma / n as f32 }))
    }

    /// Dónde hay renglones de texto, en medidas de la imagen original.
    fn cajas(&self, im: &RgbImage) -> Result<Vec<Caja>, String> {
        let (w, h) = im.dimensions();
        // Las chicas se agrandan: la letra de 10 puntos se lee mucho mejor.
        let f = (LADO as f32 / w.max(h) as f32).min(if w.max(h) < 640 { 2.0 } else { 1.0 });
        let (nw, nh) = (((w as f32 * f) as u32).max(16), ((h as f32 * f) as u32).max(16));
        let chica = imageops::resize(im, nw, nh, imageops::FilterType::Triangle);
        let (tw, th) = (nw.next_multiple_of(32), nh.next_multiple_of(32));
        let t = entrada(&chica, tw, th);
        let s: Tensor<f32> = self.det.run_one(t.view().into(), None).map_err(|e| e.to_string())?.try_into().map_err(|_| "salida rara del lector")?;
        let m = s.to_vec();
        if m.len() != (tw * th) as usize { return Err("salida rara del lector".into()); }
        let (tw, nw, nh) = (tw as usize, nw as usize, nh as usize);
        let mut visto = GrayImage::new(nw as u32, nh as u32);
        let mut v = vec![];
        for y0 in 0..nh {
            for x0 in 0..nw {
                if m[y0 * tw + x0] < UMBRAL || visto.get_pixel(x0 as u32, y0 as u32)[0] != 0 { continue; }
                let (mut pila, mut n, mut suma, mut x1, mut y1, mut x2, mut y2) = (vec![(x0, y0)], 0, 0.0, x0, y0, x0, y0);
                let (mut sx, mut sy, mut sxx, mut syy, mut sxy) = (0f64, 0f64, 0f64, 0f64, 0f64);
                visto.put_pixel(x0 as u32, y0 as u32, Luma([1]));
                while let Some((x, y)) = pila.pop() {
                    (n, suma) = (n + 1, suma + m[y * tw + x]);
                    (x1, y1, x2, y2) = (x1.min(x), y1.min(y), x2.max(x), y2.max(y));
                    let (fx, fy) = (x as f64, y as f64);
                    (sx, sy, sxx, syy, sxy) = (sx + fx, sy + fy, sxx + fx * fx, syy + fy * fy, sxy + fx * fy);
                    for (a, b) in [(x.wrapping_sub(1), y), (x + 1, y), (x, y.wrapping_sub(1)), (x, y + 1)] {
                        if a < nw && b < nh && m[b * tw + a] >= UMBRAL && visto.get_pixel(a as u32, b as u32)[0] == 0 {
                            visto.put_pixel(a as u32, b as u32, Luma([1]));
                            pila.push((a, b));
                        }
                    }
                }
                let (bw, bh) = ((x2 - x1 + 1) as f32, (y2 - y1 + 1) as f32);
                if n < 24 || suma / (n as f32) < SEGURA || bw.min(bh) < 4.0 { continue; }
                // Inclinado más de unos 4 grados: escribir encima derecho se vería mal, se deja.
                let (k, cx, cy) = (n as f64, sx / n as f64, sy / n as f64);
                let giro = (0.5 * (2.0 * (sxy / k - cx * cy)).atan2((sxx / k - cx * cx) - (syy / k - cy * cy))).to_degrees().abs();
                if bw.max(bh) > bw.min(bh) * 2.5 && giro > 4.5 && giro < 85.5 { continue; }
                // La red marca solo el centro de las letras: se abre lo que ella encogió.
                let abre = bw * bh * 1.6 / (2.0 * (bw + bh));
                let a = |v: f32, tope: u32| (v / f).clamp(0.0, tope as f32).round() as i32;
                let (x, y) = (a(x1 as f32 - abre, w), a(y1 as f32 - abre, h));
                let (fx, fy) = (a(x2 as f32 + 1.0 + abre, w), a(y2 as f32 + 1.0 + abre, h));
                if fx - x >= 4 && fy - y >= 4 { v.push(Caja { x, y, w: fx - x, h: fy - y }); }
            }
        }
        Ok(v)
    }
}
