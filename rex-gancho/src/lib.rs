// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! d3d11.dll que REX pone junto al .exe de un juego. Le pasa todo a la de Windows y, cuando el
//! juego usa una imagen, mira si hay una mejorada en rex_hd/ y se la pone en su lugar. Las que no
//! conoce las anota en rex_hd/vistas/ para que REX las redibuje después. No cambia nada del juego
//! en el disco ni su memoria: solo qué imagen mira la gráfica al dibujar.
#![cfg(windows)]
#![allow(clippy::missing_safety_doc)]
pub mod formato;
mod gancho;
mod luz;
mod piso;
mod puente;
mod taller;
