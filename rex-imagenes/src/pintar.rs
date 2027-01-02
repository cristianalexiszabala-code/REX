//! Borra el texto y escribe la traducción (en camino: lo termina el hilo director).
use crate::Bloque;
use image::RgbaImage;
/// `im` mide `escala` veces lo que medía la imagen que se leyó. Solo cambian los bloques con traducción.
pub fn pintar(im: &RgbaImage, _bloques: &[Bloque], _escala: u32) -> RgbaImage { im.clone() }
