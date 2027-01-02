//! Texturas mejoradas para juegos de PC (Ren'Py, RPG Maker MV/MZ, TyranoScript y Godot).
//! Cada imagen se redibuja al doble con una red (Real-ESRGAN) y se corrige con la original para
//! que no pierda su grano ni sus colores. El juego la recibe con su tamaño de siempre, por un
//! guion aparte: los archivos del juego no se tocan. Firmado: CAZU
pub mod directx;
pub mod godot;
pub mod imagen;
pub mod juego;
pub mod motor;
pub mod tanda;
mod tyrano;

#[path = "../../rex-gancho/src/formato.rs"]
pub mod formato;
#[path = "../../src-tauri/src/plugins_js.rs"]
mod plugins_js;
#[path = "../../android/rex-movil/src-tauri/src/rpa.rs"]
#[allow(dead_code)]
mod rpa;

pub const ESCALA: u32 = 2;
