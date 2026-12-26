//! PlayStation 1 en el celular, dentro de REX. El núcleo (PCSX-ReARMed, GPL-2.0 o posterior) se baja
//! aparte de buildbot.libretro.com; trae su propia BIOS libre, así que no hace falta la de Sony.
//! Este crate no depende de Tauri ni de Android: se prueba en cualquier Linux (examples/correr.rs).
//! Firmado: CAZU
pub mod archivos;
pub mod dentro;
#[cfg(any(target_os = "android", target_os = "linux"))]
pub mod enganche;
pub mod grafica;
pub mod guardadas;
pub mod listas;
pub mod memoria;
pub mod programa;
pub mod nucleo;
pub mod nucleos;
pub mod opciones;
pub mod partidas;
pub mod pes;
pub mod puertas;
pub mod vivo;
pub mod vulkan;
pub mod atras;
pub mod amigos;
