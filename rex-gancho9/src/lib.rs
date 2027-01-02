// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! d3d9.dll que REX pone junto al .exe de un juego. Como la de rex-gancho (DirectX 11): le pasa
//! todo a la de Windows y, cuando el juego usa una imagen, pone la mejorada de rex_hd/ o anota la
//! que no conoce. No cambia nada del juego en el disco.
#![cfg(windows)]
#![allow(clippy::missing_safety_doc)]
#[path = "../../rex-gancho/src/formato.rs"]
#[allow(dead_code)]
mod formato;
mod gancho;
mod luz;
#[path = "../../rex-gancho/src/piso.rs"]
mod piso;
mod puente;
mod taller;
