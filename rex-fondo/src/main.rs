// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! rex-fondo: pone un fondo de REX detrás de los iconos del escritorio de Windows, sin abrir REX.
//! No cambia el fondo de Windows: dibuja encima, y al cerrarse se vuelve a ver el que había.
//!
//! Uso: rex-fondo             pone el fondo de %APPDATA%\com.cazu.rex\fondo-escritorio\config.json
//!      rex-fondo --quitar    lo quita y ya no arranca con Windows
//!      rex-fondo --parar     lo cierra sin olvidarlo (lo usa el instalador al actualizar)
//!      rex-fondo --estado    escribe estado.json (RAM, gráfica, cuadros)
//!      --carpeta DIR         usa otra carpeta (pruebas)
#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod config;
#[cfg(windows)]
mod dibujo;
#[cfg(windows)]
mod escritorio;
#[cfg(windows)]
mod gasto;
#[cfg(windows)]
mod programa;

#[cfg(windows)]
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let carpeta = args.iter().position(|a| a == "--carpeta").and_then(|i| args.get(i + 1)).map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("APPDATA").map(|d| std::path::Path::new(&d).join("com.cazu.rex").join("fondo-escritorio")));
    let Some(carpeta) = carpeta else { std::process::exit(1) };
    let tiene = |x: &str| args.iter().any(|a| a == x);
    let r = if tiene("--quitar") {
        programa::quitar(&carpeta);
        Ok(())
    } else if tiene("--parar") {
        programa::parar();
        Ok(())
    } else if tiene("--estado") {
        programa::pedir_estado()
    } else {
        programa::poner(&carpeta)
    };
    if let Err(e) = r {
        let _ = std::fs::write(carpeta.join("error.txt"), &e);
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("rex-fondo solo funciona en Windows");
    std::process::exit(1);
}
