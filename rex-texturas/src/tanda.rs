//! El trabajo completo por tandas: mientras la gráfica redibuja una, el procesador prepara la
//! siguiente y termina la anterior. Se puede parar y seguir otro día: lo hecho no se repite.
use crate::imagen::{es_foto, preparar, terminar, Modo};
use crate::juego::{Juego, Motor, Textura};
use crate::motor::{redibujar, Calidad, Red};
use image::{ImageReader, RgbaImage};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::sync_channel;
use std::sync::Mutex;

/// Puntos por tanda: unas 12 imágenes de 1280×720. Poca memoria y avance seguido.
const PUNTOS: u64 = 11_000_000;
/// Más grande que esto ya es HD (y al doble no cabría bien en una gráfica integrada).
const LADO_MAX: u32 = 2600;
const LADO_MIN: u32 = 24;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Avance {
    pub hechas: usize,
    /// No se pudieron o no hacía falta: el juego usa la original.
    pub saltadas: usize,
    pub total: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cuenta {
    pub total: usize,
    pub hechas: usize,
    /// Puntos que faltan por redibujar, para calcular el tiempo.
    pub puntos: u64,
    /// Alto de las imágenes grandes más repetidas (fondos): si ya es el de la pantalla, no se gana nada.
    pub alto_tipico: u32,
}

fn medidas(t: &Textura) -> Option<(u32, u32)> {
    if t.modo == Modo::Grafica { return t.medidas_rxt(); }
    let mide = |b: Vec<u8>| ImageReader::new(Cursor::new(b)).with_guessed_format().ok()?.into_dimensions().ok();
    // Casi siempre basta el principio; algunos JPG traen una miniatura enorme delante.
    mide(t.primeros(32 << 10).ok()?).or_else(|| mide(t.bytes().ok()?))
}

fn cabe((w, h): (u32, u32)) -> bool {
    w.max(h) <= LADO_MAX && w.min(h) >= LADO_MIN
}

/// Mira el juego sin cambiar nada.
pub fn contar(j: &Juego) -> Cuenta {
    let mut c = Cuenta::default();
    let mut altos = std::collections::HashMap::<u32, u32>::new();
    for t in &j.texturas {
        let Some((w, h)) = medidas(t) else { continue };
        if w > h && h >= 360 { *altos.entry(h).or_default() += 1; }
        if !cabe((w, h)) { continue; }
        c.total += 1;
        if j.destino(&t.clave).is_file() { c.hechas += 1 } else { c.puntos += w as u64 * h as u64 }
    }
    c.alto_tipico = altos.into_iter().max_by_key(|&(h, n)| (n, h)).map_or(0, |(h, _)| h);
    c
}

struct Pieza<'a> { t: &'a Textura, im: RgbaImage, archivo: String }
/// Cada tanda va en dos carpetas: una por red.
const REDES: [(Red, &str); 2] = [(Red::Dibujo, "d"), (Red::Foto, "f")];
struct Tanda<'a> { piezas: Vec<Pieza<'a>>, entra: PathBuf, sale: PathBuf }

fn guardar(im: &RgbaImage, p: &Path) -> Result<(), String> {
    let datos = webp::Encoder::from_rgba(im, im.width(), im.height()).encode(92.0);
    if datos.is_empty() { return Err("webp".into()); }
    fs::create_dir_all(p.parent().ok_or("ruta")?).map_err(|e| e.to_string())?;
    let tmp = p.with_extension("rextmp");
    fs::write(&tmp, &*datos).and_then(|_| fs::rename(&tmp, p)).map_err(|e| format!("No pude guardar (¿disco lleno?): {e}"))
}

/// Mejora lo que falte. `programa` = carpeta de realesrgan-ncnn-vulkan; `trabajo` = carpeta temporal propia.
/// Termina en Ok también si se para a la mitad: lo hecho queda.
pub fn mejorar<'j>(j: &'j Juego, programa: &Path, trabajo: &Path, cal: Calidad, parar: &AtomicBool, avisar: &(dyn Fn(Avance) + Sync)) -> Result<Avance, String> {
    j.preparar()?;
    let (hechas, saltadas, malas) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
    // Las que no salen bien se anotan para no repetirlas en cada vuelta.
    let descartadas: Mutex<Vec<&Textura>> = Mutex::new(vec![]);
    let descartar = |t: &'j Textura| descartadas.lock().unwrap_or_else(|p| p.into_inner()).push(t);
    let total = j.texturas.len();
    let ahora = || Avance { hechas: hechas.load(Ordering::Relaxed), saltadas: saltadas.load(Ordering::Relaxed), total };
    let parado = || parar.load(Ordering::Relaxed);
    if j.motor == Motor::Directx { de_la_grande(j, &parado)?; }
    let (a_red, de_prep) = sync_channel::<Tanda>(1);
    let (a_fin, de_red) = sync_channel::<Tanda>(1);
    let r = std::thread::scope(|s| {
        let prep = s.spawn(|| -> Result<(), String> {
            let a_red = a_red;
            let (mut n, mut lote, mut puntos) = (0, vec![], 0);
            let mut soltar = |lote: &mut Vec<Pieza<'j>>| -> Result<Option<Tanda<'j>>, String> {
                if lote.is_empty() { return Ok(None); }
                n += 1;
                let (entra, sale) = (trabajo.join(format!("{n}a")), trabajo.join(format!("{n}b")));
                for (_, d) in REDES { fs::create_dir_all(entra.join(d)).and_then(|_| fs::create_dir_all(sale.join(d))).map_err(|e| e.to_string())?; }
                let piezas = std::mem::take(lote);
                en_paralelo(&piezas, |p| preparar(&p.im, p.t.modo).save(entra.join(&p.archivo)).map_err(|e| e.to_string()))?;
                Ok(Some(Tanda { piezas, entra, sale }))
            };
            for (i, t) in j.texturas.iter().enumerate() {
                if parado() { return Ok(()); }
                if j.destino(&t.clave).is_file() { hechas.fetch_add(1, Ordering::Relaxed); continue; }
                let medida = medidas(t).filter(|&m| cabe(m));
                let Some(im) = medida.and_then(|_| t.imagen()) else {
                    if medida.is_some() { descartar(t); }
                    j.soltar(t, false);
                    saltadas.fetch_add(1, Ordering::Relaxed);
                    continue;
                };
                // Las piezas sueltas llevan margen: pesan casi el triple.
                puntos += im.width() as u64 * im.height() as u64 * if matches!(t.modo, Modo::Sueltas(_)) { 3 } else { 1 };
                let red = if es_foto(&im, t.modo) { "f" } else { "d" };
                lote.push(Pieza { t, im, archivo: format!("{red}/{i:06}.png") });
                if puntos >= PUNTOS {
                    puntos = 0;
                    if let Some(x) = soltar(&mut lote)? { if a_red.send(x).is_err() { return Ok(()); } }
                }
            }
            if let Some(x) = soltar(&mut lote)? { let _ = a_red.send(x); }
            Ok(())
        });
        let red = s.spawn(|| -> Result<(), String> {
            let (de_prep, a_fin) = (de_prep, a_fin);
            for t in de_prep {
                for (red, d) in REDES {
                    if !t.piezas.iter().any(|p| p.archivo.starts_with(d)) { continue; }
                    match redibujar(programa, &t.entra.join(d), &t.sale.join(d), cal, red, parar) {
                        Err(e) if e == "parado" => return Ok(()),
                        r => r?,
                    }
                }
                if a_fin.send(t).is_err() { return Ok(()); }
            }
            Ok(())
        });
        let fin = s.spawn(|| -> Result<(), String> {
            for t in de_red {
                en_paralelo(&t.piezas, |p| {
                    let sale = t.sale.join(&p.archivo);
                    let hd = image::open(&sale).ok().map(|i| i.into_rgb8());
                    match hd.and_then(|i| terminar(&p.im, &i, p.t.modo)) {
                        Some(r) => {
                            let d = j.destino(&p.t.clave);
                            if j.motor == Motor::Directx { crate::directx::guardar(&r, &d)? } else { guardar(&r, &d)? }
                            j.soltar(p.t, true); hechas.fetch_add(1, Ordering::Relaxed); }
                        None => { descartar(p.t); malas.fetch_add(1, Ordering::Relaxed); saltadas.fetch_add(1, Ordering::Relaxed); }
                    }
                    avisar(ahora());
                    Ok(())
                })?;
                let (_, _) = (fs::remove_dir_all(&t.entra), fs::remove_dir_all(&t.sale));
                // Todo sale mal desde el principio: es la gráfica, no las imágenes.
                if malas.load(Ordering::Relaxed) >= 8 && malas.load(Ordering::Relaxed) > hechas.load(Ordering::Relaxed) {
                    return Err("Tu gráfica devolvió imágenes dañadas, así que no usé ninguna de esas. Actualiza su controlador e inténtalo de nuevo.".into());
                }
            }
            Ok(())
        });
        let r = [fin.join(), red.join(), prep.join()].into_iter().map(|r| r.unwrap_or_else(|_| Err("Fallo inesperado al mejorar las texturas".into()))).collect::<Vec<_>>();
        r.into_iter().collect::<Result<Vec<_>, _>>()
    });
    let _ = fs::remove_dir_all(trabajo);
    r?;
    if malas.load(Ordering::Relaxed) <= hechas.load(Ordering::Relaxed) { j.descartar(&descartadas.into_inner().unwrap_or_else(|p| p.into_inner())); }
    avisar(ahora());
    Ok(ahora())
}

/// Los juegos 3D cargan primero una copia chica de cada textura y luego la grande. Si la grande
/// también está, la chica al doble sale de ella: con detalle de verdad, al instante y sin la red.
fn de_la_grande(j: &Juego, parado: &(dyn Fn() -> bool + Sync)) -> Result<(), String> {
    struct Una<'a> { t: &'a Textura, m: (u32, u32), firma: Vec<u8> }
    const LADO: u32 = 8;
    let firma = |im: &RgbaImage| image::imageops::resize(im, LADO, LADO, image::imageops::Triangle).into_raw();
    let todas: Vec<_> = j.texturas.iter().filter(|t| !j.destino(&t.clave).is_file()).filter_map(|t| Some((t, medidas(t).filter(|&m| m.0.min(m.1) >= LADO_MIN)?))).collect();
    let formas = todas.iter().fold(std::collections::HashMap::<u32, std::collections::BTreeSet<u32>>::new(), |mut f, (_, (w, h))| { f.entry(w * 64 / h).or_default().insert(*w); f });
    let vistas = Mutex::new(vec![]);
    // Sin otra de la misma forma y distinto tamaño no hay con quién comparar: ni se abre.
    en_paralelo(&todas, |&(t, m)| {
        if parado() || formas[&(m.0 * 64 / m.1)].len() < 2 { return Ok(()); }
        if let Some(im) = t.imagen() { vistas.lock().unwrap_or_else(|p| p.into_inner()).push(Una { t, m, firma: firma(&im) }); }
        Ok(())
    })?;
    let vistas = vistas.into_inner().unwrap_or_else(|p| p.into_inner());
    let listas = Mutex::new(vec![]);
    en_paralelo(&vistas, |a| {
        if parado() || !cabe(a.m) { return Ok(()); }
        let cerca = |b: &Una| a.firma.iter().zip(&b.firma).map(|(x, y)| x.abs_diff(*y) as u32).sum::<u32>() <= 12 * a.firma.len() as u32;
        let mut de: Vec<&Una> = vistas.iter().filter(|b| b.m.0 >= a.m.0 * 2 && b.m.0 * a.m.1 == b.m.1 * a.m.0 && cerca(b)).collect();
        de.sort_by_key(|b| b.m.0);
        let Some(im) = (!de.is_empty()).then(|| a.t.imagen()).flatten() else { return Ok(()) };
        for b in de {
            let Some(g) = b.t.imagen() else { continue };
            if !es_copia(&im, &g) { continue; }
            crate::directx::guardar(&image::imageops::resize(&g, a.m.0 * 2, a.m.1 * 2, image::imageops::Triangle), &j.destino(&a.t.clave))?;
            listas.lock().unwrap_or_else(|p| p.into_inner()).push(a.t);
            return Ok(());
        }
        Ok(())
    })?;
    // Al final: una chica puede ser la grande de otra.
    for t in listas.into_inner().unwrap_or_else(|p| p.into_inner()) { j.soltar(t, true); }
    Ok(())
}

/// ¿`chica` es `grande` reducida? El mismo tono no basta: su dibujo fino tiene que subir y bajar
/// en los mismos sitios (la compresión de cada una le mete un ruido distinto).
fn es_copia(chica: &RgbaImage, grande: &RgbaImage) -> bool {
    let (w, h) = chica.dimensions();
    let g = image::imageops::resize(grande, w, h, image::imageops::Triangle);
    let (mut lejos, mut n) = (0u64, 0u64);
    let (mut ab, mut aa, mut bb) = (0f64, 0f64, 0f64);
    for y in 0..h {
        for x in 0..w {
            let (a, b) = (chica.get_pixel(x, y), g.get_pixel(x, y));
            let (av, bv) = (chica.get_pixel((x + 1) % w, y), g.get_pixel((x + 1) % w, y));
            for c in 0..4 {
                lejos += a[c].abs_diff(b[c]) as u64;
                let (p, q) = (a[c] as f64 - av[c] as f64, b[c] as f64 - bv[c] as f64);
                (ab, aa, bb) = (ab + p * q, aa + p * p, bb + q * q);
                n += 1;
            }
        }
    }
    lejos <= n || (lejos <= n * 16 && ab > 0.45 * (aa * bb).sqrt())
}

/// Reparte las piezas entre la mitad de los núcleos: el PC sigue respondiendo.
fn en_paralelo<T: Sync>(v: &[T], f: impl Fn(&T) -> Result<(), String> + Sync) -> Result<(), String> {
    let (sig, n) = (AtomicUsize::new(0), std::thread::available_parallelism().map_or(2, |n| n.get()).div_ceil(2).min(8));
    std::thread::scope(|s| {
        let h: Vec<_> = (0..n).map(|_| s.spawn(|| {
            while let Some(x) = v.get(sig.fetch_add(1, Ordering::Relaxed)) { f(x)?; }
            Ok(())
        })).collect();
        h.into_iter().map(|h| h.join().unwrap_or_else(|_| Err("Fallo inesperado".into()))).collect::<Result<Vec<()>, String>>().map(|_| ())
    })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn la_copia_chica_se_reconoce_y_la_parecida_no() {
        let azar = |x: u32, y: u32, s: u32| { let mut v = x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263) ^ s.wrapping_mul(2246822519); v = (v ^ (v >> 13)).wrapping_mul(1274126177); v ^= v >> 16; (v % 90) as u8 };
        let pasto = |s: u32| RgbaImage::from_fn(256, 256, move |x, y| { let v = azar(x / 6, y / 6, s); image::Rgba([40 + v / 2, 90 + v, 30 + azar(x, y, s) / 3, 255]) });
        let chica = |im: &RgbaImage| image::imageops::resize(im, 64, 64, image::imageops::CatmullRom);
        assert!(es_copia(&chica(&pasto(0)), &pasto(0)));
        assert!(!es_copia(&chica(&pasto(0)), &pasto(5)), "el mismo tono no basta");
    }

    #[test]
    fn mide_sin_leer_la_imagen_entera() {
        let d = std::env::temp_dir().join(format!("rex_medidas_{}", std::process::id()));
        fs::create_dir_all(d.join("renpy")).unwrap();
        fs::create_dir_all(d.join("game/images")).unwrap();
        // Ruido: pesa mucho más que el trozo que se lee.
        let mut v = 7u32;
        let im = RgbaImage::from_fn(640, 480, |_, _| { v = v.wrapping_mul(1664525).wrapping_add(1013904223); image::Rgba([(v >> 24) as u8, (v >> 16) as u8, (v >> 8) as u8, 255]) });
        im.save(d.join("game/images/a.png")).unwrap();
        image::DynamicImage::ImageRgba8(im.clone()).into_rgb8().save(d.join("game/images/b.jpg")).unwrap();
        fs::write(d.join("game/images/c.webp"), &*webp::Encoder::from_rgba(&im, 640, 480).encode(90.0)).unwrap();
        let j = crate::juego::abrir(&d).unwrap();
        for t in &j.texturas {
            assert!(t.bytes().unwrap().len() > 32 << 10, "{}", t.clave);
            let corto = ImageReader::new(Cursor::new(t.primeros(32 << 10).unwrap())).with_guessed_format().unwrap().into_dimensions();
            assert_eq!(corto.ok(), Some((640, 480)), "{}", t.clave);
        }
        let c = contar(&j);
        assert_eq!((c.total, c.hechas, c.puntos, c.alto_tipico), (3, 0, 3 * 640 * 480, 480));
        fs::remove_dir_all(&d).unwrap();
    }
}
