//! Tarjetas de memoria de PS2 (.ps2): sacar una partida entera (su carpeta) y meterla en otra tarjeta.
//! Nunca se escribe a medias: se devuelve la tarjeta nueva entera, ya comprobada. Firmado: CAZU
use crate::guardadas::R;

pub type Archivos = Vec<(String, Vec<u8>)>;

/// Las carpetas de partida de la tarjeta: (nombre, segundos desde 1970; 0 = no se sabe).
pub fn carpetas(_tarjeta: &[u8]) -> R<Vec<(String, u64)>> { Err("Falta".into()) }

/// Todos los archivos de una carpeta, con sus dibujos.
pub fn sacar(_tarjeta: &[u8], _carpeta: &str) -> R<Archivos> { Err("Falta".into()) }

/// La tarjeta con esa carpeta puesta (reemplaza la que hubiera). Error si no cabe o la tarjeta no se entiende.
pub fn meter(_tarjeta: &[u8], _carpeta: &str, _archivos: &Archivos, _segundos: u64) -> R<Vec<u8>> { Err("Falta".into()) }
