//! Hace un parche comparando dos carpetas (para las pruebas):
//! cargo run --example empaquetar -- <original> <traducido> <salida> [genérico.exe]
use rex_parche_nucleo::{crear, Datos};
use std::path::{Path, PathBuf};

fn main() {
    let a: Vec<PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    let datos = Datos {
        juego: "El bosque perdido".into(), version_juego: "1.2".into(), motor: "RPG Maker MV".into(), origen: "en".into(), destino: "es".into(),
        herramienta: "Gemini (gemini-3.5-flash-lite)".into(), autor: "Qol".into(), version_parche: "1.0".into(), textos: 4210, fecha: 1_798_000_000, rex: "0.41.0".into(),
        notas: "Menús, objetos y diálogos completos. Las imágenes siguen en inglés.".into(), ..Default::default()
    };
    let r = crear::Receta { datos, cambios: crear::entre_carpetas(&a[0], &a[1]).unwrap(), anclas: crear::anclas(&a[0], &Default::default()), parcial: true, ..Default::default() };
    let (f, n) = crear::crear(r, a.get(3).map(|p| p.as_path() as &Path), &a[2], &|_, _| {}).unwrap();
    println!("{} archivos, {n} bytes", f.archivos.len());
}
