// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Piezas de Windows para traducir lo que sale en pantalla, sin tocar el juego:
//! - captura: foto de la ventana del juego (GDI; si sale negra, se le pide a la propia ventana).
//! - lector: lee el texto con el lector que ya trae Windows (Windows.Media.Ocr): sin modelos en RAM.
//! - capa: carteles encima del juego. Deja pasar el ratón, nunca toma el foco y no sale en las capturas.
//! - zona: elegir con el ratón el trozo de pantalla que se lee.
//! - sonido: oír solo el juego, para poner subtítulos a las voces.
//! - doblaje: hablar por el altavoz con el juego más bajito. tono: lo agudo de una voz.
//! - teclas: atajos que funcionan con el juego delante.
//!
//! Todas las coordenadas son píxeles reales de la pantalla. Fuera de Windows todo devuelve error o vacío.

#[cfg(windows)]
mod capa;
#[cfg(windows)]
mod captura;
#[cfg(windows)]
mod doblaje;
#[cfg(windows)]
mod lector;
#[cfg_attr(not(windows), allow(dead_code))]
mod libro;
#[cfg(windows)]
mod sonido;
#[cfg(windows)]
mod teclas;
mod tono;
#[cfg(windows)]
mod zona;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Ventana {
    pub id: isize,
    pub pid: u32,
    pub titulo: String,
    /// Solo lo de dentro (sin barra de título ni bordes).
    pub rect: Rect,
}

/// Foto en BGRA, de arriba a abajo.
#[derive(Clone)]
pub struct Imagen {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Fallo {
    /// El juego está en pantalla completa exclusiva o protege su imagen: la foto sale negra.
    Negra,
    /// La ventana se cerró o está minimizada.
    SinVentana,
    /// Falta el lector de ese idioma en Windows (ver `instalar_idioma`).
    SinIdioma,
    Otro(String),
}

/// Un renglón leído. El sitio es relativo a la imagen, no a la pantalla.
#[derive(Debug, Clone, PartialEq)]
pub struct Linea {
    pub texto: String,
    pub rect: Rect,
}

/// Un cartel con la traducción, en el sitio de la pantalla donde estaba el original.
#[derive(Debug, Clone, PartialEq)]
pub struct Cartel {
    pub rect: Rect,
    pub texto: String,
    /// Alto de la letra original, en píxeles. Se achica sola si la traducción no cabe.
    pub letra: i32,
}

/// Idiomas que se pueden instalar en el lector de Windows: (código de REX, nombre en Windows).
pub const IDIOMAS: &[(&str, &str)] = &[
    ("ja", "ja-JP"), ("en", "en-US"), ("zh", "zh-CN"), ("ko", "ko-KR"), ("ru", "ru-RU"), ("es", "es-ES"),
    ("fr", "fr-FR"), ("de", "de-DE"), ("it", "it-IT"), ("pt", "pt-BR"),
];

/// El japonés y el chino se escriben sin espacios; el lector de Windows los mete entre letras.
pub fn sin_espacios(idioma: &str) -> bool {
    idioma.starts_with("ja") || idioma.starts_with("zh")
}

/// De los lectores instalados, el que sirve para un idioma. Los de letra latina se leen entre sí:
/// con un Windows en español se lee bien el inglés sin instalar nada.
pub fn elegir_lector(instalados: &[String], idioma: &str) -> Option<String> {
    let base = |t: &str| t.split('-').next().unwrap_or("").to_lowercase();
    let quiero = base(idioma);
    const LATINOS: &[&str] = &["en", "es", "pt", "fr", "it", "de", "ca", "nl", "pl", "sv", "da", "nb", "fi", "ro", "cs", "hu", "tr"];
    instalados.iter().find(|t| base(t) == quiero).cloned().or_else(|| {
        if !LATINOS.contains(&quiero.as_str()) {
            return None;
        }
        LATINOS.iter().find_map(|l| instalados.iter().find(|t| base(t) == *l)).cloned()
    })
}

/// Muestras por segundo que entrega `Oido`.
pub const HZ: u32 = 16_000;

const CELDA: i32 = 16;

/// Resumen de la imagen (brillo medio y contraste de cada cuadrito de 16 px) para saber si cambió algo sin leerla.
pub fn huella(i: &Imagen) -> Vec<u8> {
    let (cw, ch) = ((i.w + CELDA - 1) / CELDA, (i.h + CELDA - 1) / CELDA);
    let mut v = Vec::with_capacity((cw * ch * 2).max(0) as usize);
    for cy in 0..ch {
        for cx in 0..cw {
            let (mut suma, mut borde, mut n, mut antes) = (0u32, 0u32, 0u32, None::<u32>);
            for y in (cy * CELDA..((cy + 1) * CELDA).min(i.h)).step_by(2) {
                for x in (cx * CELDA..((cx + 1) * CELDA).min(i.w)).step_by(2) {
                    let g = i.px[((y * i.w + x) * 4 + 1) as usize] as u32;
                    suma += g;
                    borde += antes.map_or(0, |a| a.abs_diff(g));
                    antes = Some(g);
                    n += 1;
                }
            }
            v.push((suma / n.max(1)) as u8);
            v.push((borde / n.max(1)) as u8);
        }
    }
    v
}

/// Parte de la imagen que cambió, de 0 a 1. Otro tamaño = cambió todo.
pub fn cambio(a: &[u8], b: &[u8]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 1.0;
    }
    let n = a.chunks(2).zip(b.chunks(2)).filter(|(x, y)| x.iter().zip(*y).any(|(p, q)| p.abs_diff(*q) > 6)).count();
    n as f32 / (a.len() / 2) as f32
}

/// Agranda al doble (suavizado): el lector de Windows falla con letra de menos de ~20 px.
#[cfg_attr(not(windows), allow(dead_code))]
fn al_doble(i: &Imagen) -> Imagen {
    let (w, h) = (i.w * 2, i.h * 2);
    let mut px = vec![255u8; (w * h * 4) as usize];
    for y in 0..h {
        let (y0, y1) = (y / 2, ((y + 1) / 2).min(i.h - 1));
        for x in 0..w {
            let (x0, x1) = (x / 2, ((x + 1) / 2).min(i.w - 1));
            for c in 0..3 {
                let p = |x: i32, y: i32| i.px[((y * i.w + x) * 4 + c) as usize] as u32;
                px[((y * w + x) * 4 + c) as usize] = ((p(x0, y0) + p(x1, y0) + p(x0, y1) + p(x1, y1)) / 4) as u8;
            }
        }
    }
    Imagen { w, h, px }
}

/// Casi todo negro puro: la captura no funcionó (o el juego está en un fundido).
#[cfg_attr(not(windows), allow(dead_code))]
fn negra(i: &Imagen) -> bool {
    i.px.chunks(4 * 7).all(|p| p[0] < 4 && p[1] < 4 && p[2] < 4)
}

// ─────────────── lo que usa REX ───────────────

pub use tono::tono_de_voz;

#[cfg(windows)]
pub use capa::{mostrar, ocultar, quitar_subtitulo, se_esconde_de_capturas, subtitular, viendo};
#[cfg(windows)]
pub use captura::{capturar, ventana, ventana_delante};
#[cfg(windows)]
pub use doblaje::{Bajito, devolver_volumen, sonar};
#[cfg(windows)]
pub use lector::{instalar_idioma, instalados, leer};
#[cfg(windows)]
pub use sonido::Oido;
#[cfg(windows)]
pub use teclas::Teclas;
#[cfg(windows)]
pub use zona::elegir as elegir_zona;

/// Fuera de Windows no hay nada de esto todavía.
#[cfg(not(windows))]
mod vacio {
    use super::*;

    const SOLO: &str = "Esto solo funciona en Windows.";

    /// La ventana que está delante. None si es de REX o no hay ninguna.
    pub fn ventana_delante() -> Option<Ventana> {
        None
    }
    /// Datos al día de una ventana. None si se cerró o está minimizada.
    pub fn ventana(_id: isize) -> Option<Ventana> {
        None
    }
    /// Foto de un trozo de pantalla donde está esa ventana.
    pub fn capturar(_id: isize, _zona: Rect) -> Result<Imagen, Fallo> {
        Err(Fallo::Otro(SOLO.into()))
    }
    /// Idiomas que ya tiene el lector de Windows («es-ES», «ja»…).
    pub fn instalados() -> Vec<String> {
        vec![]
    }
    /// Lee el texto. `idioma` es el código de REX («ja», «en»…). Tarda 30–300 ms: no llamar desde el hilo de la ventana.
    pub fn leer(_i: &Imagen, _idioma: &str) -> Result<Vec<Linea>, Fallo> {
        Err(Fallo::Otro(SOLO.into()))
    }
    /// Pide permiso de administrador y le agrega el idioma al lector de Windows (baja unos MB de Microsoft). Espera a que acabe.
    pub fn instalar_idioma(_idioma: &str) -> Result<(), String> {
        Err(SOLO.into())
    }
    /// Pone estos carteles encima del juego (quita los de antes). `dentro` = ventana del juego: no se salen de ahí.
    pub fn mostrar(_dentro: Rect, _carteles: Vec<Cartel>) {}
    pub fn ocultar() {}
    /// Pone un subtítulo centrado en el juego (quita el de antes). Va aparte de los carteles: pueden verse los dos.
    pub fn subtitular(_dentro: Rect, _texto: &str, _arriba: bool) {}
    pub fn quitar_subtitulo() {}
    /// Oye solo el juego `pid`. Ver `HZ`.
    pub struct Oido;
    impl Oido {
        pub fn abrir(_pid: u32, _al_oir: impl FnMut(&[f32]) + Send + 'static) -> Result<Self, String> {
            Err(SOLO.into())
        }
    }
    /// Dice esto (un canal, de -1 a 1) por el altavoz y vuelve cuando acaba o cuando `seguir` dé false.
    pub fn sonar(_muestras: &[f32], _hz: u32, _seguir: impl Fn() -> bool) -> Result<(), String> {
        Err(SOLO.into())
    }
    /// El volumen del juego y los programas que abrió, bajado a esa parte (0.05 a 1). Al soltarlo vuelve a como estaba.
    /// `libro`: archivo donde se apunta por si REX muere. Crear y soltar en el mismo hilo.
    pub struct Bajito;
    impl Bajito {
        pub fn poner(_pid: u32, _a: f32, _libro: &std::path::Path) -> Result<Self, String> {
            Err(SOLO.into())
        }
    }
    /// Arregla lo que dejó bajito un cierre a la fuerza, si ese juego está abierto. true = no queda ninguno por arreglar.
    pub fn devolver_volumen(_libro: &std::path::Path) -> bool {
        true
    }
    /// ¿Hay carteles a la vista?
    pub fn viendo() -> bool {
        false
    }
    /// true = las capturas no ven los carteles (Windows 10 2004 o más nuevo). Si es false hay que ocultarlos antes de capturar.
    pub fn se_esconde_de_capturas() -> bool {
        false
    }
    /// Oscurece la ventana y deja marcar un rectángulo con el ratón. None = se canceló (Esc o clic derecho). Espera a que acabe.
    pub fn elegir_zona(_dentro: Rect, _letrero: &str) -> Option<Rect> {
        None
    }
    /// Atajos globales. Al soltarlo (drop) se quitan.
    pub struct Teclas;
    impl Teclas {
        /// `atajos`: (ctrl, alt, shift, tecla virtual). `al_pulsar` recibe el número del atajo. Err = los que ya usa otro programa.
        pub fn escuchar(atajos: Vec<(bool, bool, bool, u32)>, _al_pulsar: impl Fn(usize) + Send + 'static) -> Result<Self, Vec<usize>> {
            Err((0..atajos.len()).collect())
        }
    }
}
#[cfg(not(windows))]
pub use vacio::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn lisa(w: i32, h: i32, g: u8) -> Imagen {
        Imagen { w, h, px: [g, g, g, 255].repeat((w * h) as usize) }
    }

    #[test]
    fn el_ingles_se_lee_con_windows_en_espanol_y_el_japones_no() {
        let v = vec!["es-MX".to_string()];
        assert_eq!(elegir_lector(&v, "en").as_deref(), Some("es-MX"));
        assert_eq!(elegir_lector(&v, "ja"), None);
        let v = vec!["es-MX".to_string(), "ja".into(), "en-US".into()];
        assert_eq!(elegir_lector(&v, "en").as_deref(), Some("en-US"));
        assert_eq!(elegir_lector(&v, "ja").as_deref(), Some("ja"));
    }

    #[test]
    fn la_huella_nota_un_texto_nuevo() {
        let a = lisa(320, 64, 20);
        let mut b = a.clone();
        assert_eq!(cambio(&huella(&a), &huella(&b)), 0.0);
        for x in (0..40).step_by(3) {
            for y in 20..36 {
                let k = ((y * 320 + x) * 4) as usize;
                b.px[k..k + 3].fill(255);
            }
        }
        let c = cambio(&huella(&a), &huella(&b));
        assert!(c > 0.0 && c < 0.2, "{c}");
        assert_eq!(cambio(&huella(&a), &huella(&lisa(64, 64, 20))), 1.0);
    }

    #[test]
    fn doble_y_negra() {
        let d = al_doble(&lisa(10, 6, 90));
        assert_eq!((d.w, d.h, d.px.len(), d.px[0]), (20, 12, 960, 90));
        assert!(negra(&lisa(20, 20, 0)) && !negra(&lisa(20, 20, 60)));
    }
}
