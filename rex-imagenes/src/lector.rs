//! Lector de texto (en camino: lo termina el hilo director).
use crate::Bloque;
use image::RgbaImage;
use std::path::Path;
pub struct Lector;
impl Lector {
    pub fn abrir(_modelos: &Path) -> Result<Lector, String> { Ok(Lector) }
    /// Los textos de la imagen que vale la pena traducir, ya juntados por párrafos.
    pub fn leer(&self, _im: &RgbaImage, _origen: &str) -> Result<Vec<Bloque>, String> { Ok(vec![]) }
}
