// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Traduce el texto dibujado en las imágenes de un juego: lo lee (PP-OCRv6), lo borra
//! rehaciendo el fondo y escribe la traducción con el color, el borde y el tamaño de antes.
mod bloques;
mod lector;
mod pintar;
pub mod sitio;

/// La app usa la misma versión para las vistas previas.
pub use image;
pub use lector::Lector;
pub use pintar::{dudosa, pintar};
pub use rex_texturas;
use serde::{Deserialize, Serialize};

/// Los modelos vienen dentro del paquete oficial de RapidOCR (Apache-2.0): es un .zip.
pub const DESCARGA: (&str, &str) = (
    "https://files.pythonhosted.org/packages/95/6b/9867b4316ef83931a631470c9a79145a4f1206866085363b012b7bf58c75/rapidocr-3.10.1-py3-none-any.whl",
    "2ee479ab844a802aaffb22b8dd3ae05b5a5f73094578cfdd533c16bf8431a31d",
);
/// (ruta dentro del .zip, nombre con el que `Lector::abrir` lo busca en su carpeta)
pub const MODELOS: [(&str, &str); 2] = [
    ("rapidocr/models/PP-OCRv6_det_small.onnx", "det.onnx"),
    ("rapidocr/models/PP-OCRv6_rec_small.onnx", "rec.onnx"),
];
/// Lo que el lector sabe leer, y los idiomas que se pueden escribir con las letras que trae REX.
pub const ORIGENES: &[&str] = &["en", "ja", "zh", "fr", "de", "pt", "it", "es"];
pub const DESTINOS: &[&str] = &["es", "en", "pt", "fr", "de", "it", "ru", "uk", "pl", "nl", "tr", "id"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caja { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }

/// Un texto de la imagen: un botón, un cartel o un párrafo de varios renglones.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Bloque {
    pub texto: String,
    /// Vacía o igual al texto = no se toca.
    #[serde(default)]
    pub traduccion: String,
    pub caja: Caja,
    pub renglones: Vec<Caja>,
    /// Japonés de arriba abajo.
    #[serde(default)]
    pub vertical: bool,
}
