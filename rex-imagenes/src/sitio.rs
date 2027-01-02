// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! El juego y sus imágenes traducidas: cuáles hay, ponerlas y quitarlas sin dañar nada.
//!
//! En Ren'Py, TyranoScript y RPG Maker MV/MZ se cambia el archivo de la imagen, con una copia antes.
//! En Godot y DirectX se escribe en rex_hd, como las texturas mejoradas. Lo de REX vive en rex_img:
//! las copias (rex_img/originales/) y los textos leídos (rex_img/textos.json).
//! Siempre se lee y se pinta desde el original, nunca desde una imagen ya traducida.

use crate::Bloque;
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::PngEncoder;
use image::codecs::webp::WebPEncoder;
use image::imageops::{self, FilterType};
use image::{ImageEncoder, ImageFormat, RgbaImage};
use rex_texturas::directx;
use rex_texturas::juego::{self, Juego, Motor, Textura};
use serde::{Deserialize, Serialize};
use std::cell::OnceCell;
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::Cursor;
use std::path::{Component, Path, PathBuf};
use xxhash_rust::xxh3::xxh3_64;

/// (imagen, textos, escala) → imagen con la traducción escrita.
pub type Pintor = fn(&RgbaImage, &[Bloque], u32) -> RgbaImage;

const CARPETA: &str = "rex_img";
/// Marca de que la carpeta rex_img es de REX.
const MARCA: &str = "rex.json";
/// Marca para que el guion de Godot cargue las imágenes con cualquier pantalla.
const GODOT_MARCA: &str = "rex_img.txt";
const LADO_MIN: u32 = 24;
const LADO_MAX: u32 = 4096;

fn si() -> bool { true }

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Entrada {
    pub bloques: Vec<Bloque>,
    /// Texto sobre un dibujo con mucho detalle: entra apagada para que el jugador la mire antes.
    #[serde(default)]
    pub dudosa: bool,
    /// El jugador puede dejar una imagen como estaba.
    #[serde(default = "si")]
    pub usar: bool,
    /// ¿Existía el archivo antes de que REX escribiera? (si no, al quitar se borra)
    #[serde(default)]
    pub habia: bool,
    /// Huella de lo que escribió REX. None = no está puesta.
    #[serde(default)]
    pub huella: Option<String>,
    /// Huella del original del que se leyeron los textos.
    #[serde(default)]
    pub leida: String,
    /// Dónde se escribió, desde la carpeta del juego.
    #[serde(default)]
    pub archivo: Option<String>,
}

impl Entrada {
    /// ¿Hay algo que pintar?
    pub fn traducible(&self) -> bool {
        self.bloques.iter().any(|b| !b.traduccion.trim().is_empty() && b.traduccion.trim() != b.texto.trim())
    }
}

#[derive(Serialize, Deserialize, Default)]
pub struct Textos {
    #[serde(default)]
    pub origen: String,
    #[serde(default)]
    pub destino: String,
    /// REX encendió el cargador de rex_hd (Godot, DirectX) solo para esto.
    #[serde(default)]
    pub cargador: bool,
    #[serde(default)]
    pub imagenes: BTreeMap<String, Entrada>,
}

pub struct Sitio {
    pub juego: Juego,
    pub textos: Textos,
    indice: HashMap<String, usize>,
    rpa: OnceCell<BTreeMap<String, Textura>>,
    pintor: Pintor,
    /// Se borró alguna mejorada: hay que volver a poner las listas de las texturas.
    hd_cambio: bool,
}

fn huella(b: &[u8]) -> String { format!("{:016x}", xxh3_64(b)) }

/// La clave viene de archivos de la carpeta del juego: nada que se salga de ella.
fn segura(c: &str) -> bool {
    !c.is_empty() && !c.contains('\\') && Path::new(c).components().all(|p| matches!(p, Component::Normal(_)))
}

fn decodificar(b: &[u8]) -> Option<RgbaImage> {
    let r = image::ImageReader::new(Cursor::new(b)).with_guessed_format().ok()?;
    let (w, h) = r.into_dimensions().ok()?;
    if w.max(h) > LADO_MAX * 2 { return None; }
    Some(image::load_from_memory(b).ok()?.into_rgba8())
}

/// RPG Maker solo tapa los 16 primeros bytes, que en todo PNG son los mismos.
fn destapar(mut b: Vec<u8>) -> Vec<u8> {
    if b.len() > 32 {
        b.drain(..16);
        b[..16].copy_from_slice(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR");
    }
    b
}

/// En el mismo formato que el original.
fn codificar(im: &RgbaImage, original: &[u8]) -> Result<Vec<u8>, String> {
    let formato = image::guess_format(original).map_err(|e| e.to_string())?;
    let (w, h) = im.dimensions();
    let mut v = vec![];
    let opaca = || im.pixels().all(|p| p[3] == 255);
    let rgb = || image::DynamicImage::ImageRgba8(im.clone()).into_rgb8();
    let r = match formato {
        ImageFormat::Jpeg => JpegEncoder::new_with_quality(&mut v, 95).write_image(&rgb(), w, h, image::ExtendedColorType::Rgb8),
        ImageFormat::Png if opaca() && !image::load_from_memory(original).is_ok_and(|o| o.color().has_alpha()) => {
            PngEncoder::new(&mut v).write_image(&rgb(), w, h, image::ExtendedColorType::Rgb8)
        }
        ImageFormat::Png => PngEncoder::new(&mut v).write_image(im, w, h, image::ExtendedColorType::Rgba8),
        ImageFormat::WebP => WebPEncoder::new_lossless(&mut v).write_image(im, w, h, image::ExtendedColorType::Rgba8),
        _ => return Err("Formato de imagen que no sé escribir".into()),
    };
    r.map_err(|e| e.to_string())?;
    Ok(v)
}

fn escribir(p: &Path, b: &[u8]) -> Result<(), String> {
    let tmp = con_cola(p, ".rextmp");
    fs::create_dir_all(p.parent().ok_or("ruta")?)
        .and_then(|_| fs::write(&tmp, b))
        .and_then(|_| fs::rename(&tmp, p))
        .map_err(|e| {
            let _ = fs::remove_file(&tmp);
            format!("No pude escribir en la carpeta del juego: {e}. Ciérralo e inténtalo de nuevo.")
        })
}

fn con_cola(p: &Path, cola: &str) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(cola);
    s.into()
}

impl Sitio {
    pub fn abrir(juego: Juego) -> Result<Sitio, String> { Sitio::con_pintor(juego, crate::pintar) }

    pub fn con_pintor(juego: Juego, pintor: Pintor) -> Result<Sitio, String> {
        let dir = juego.raiz.join(CARPETA);
        if dir.exists() && !dir.join(MARCA).is_file() {
            return Err("El juego ya tiene una carpeta «rex_img» que no es de REX".into());
        }
        let mut textos: Textos = match fs::read(dir.join("textos.json")) {
            Ok(b) => serde_json::from_slice(&b).map_err(|_| "El archivo de textos de REX de este juego está dañado (rex_img/textos.json)".to_string())?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Textos::default(),
            Err(e) => return Err(format!("No pude leer los textos guardados: {e}")),
        };
        textos.imagenes.retain(|c, e| segura(c) && e.archivo.as_deref().is_none_or(segura));
        let indice = juego.texturas.iter().enumerate().map(|(i, t)| (t.clave.clone(), i)).collect();
        let mut s = Sitio { juego, textos, indice, rpa: OnceCell::new(), pintor, hd_cambio: false };
        s.revisar()?;
        Ok(s)
    }

    /// Anti-sorpresas: el juego se actualizó o alguien devolvió los archivos. No toca el juego.
    fn revisar(&mut self) -> Result<(), String> {
        let (mut cambio, propio) = (false, self.en_hd());
        for clave in self.textos.imagenes.keys().cloned().collect::<Vec<_>>() {
            let e = &self.textos.imagenes[&clave];
            let (Some(dest), copia) = (self.destino(&clave), self.copia(&clave)) else { continue };
            let Ok(ahora) = fs::read(&dest) else {
                if e.huella.is_some() && !dest.exists() {
                    self.textos.imagenes.get_mut(&clave).unwrap().huella = None;
                    cambio = true;
                }
                continue;
            };
            if e.huella.as_deref() == Some(&huella(&ahora)) { continue; }
            let es_la_copia = fs::read(&copia).ok().map(|c| c == ahora);
            if e.huella.is_none() && es_la_copia != Some(false) { continue; }
            cambio = true;
            if es_la_copia == Some(true) || propio {
                // Ya está como antes (o es de rex_hd, que no es el original de nada).
                let _ = fs::remove_file(&copia);
                self.textos.imagenes.get_mut(&clave).unwrap().huella = None;
            } else {
                // Versión nueva del juego: la copia vieja se aparta y la imagen se lee otra vez.
                if es_la_copia.is_some() { let _ = fs::rename(&copia, con_cola(&copia, ".antes")); }
                self.textos.imagenes.remove(&clave);
            }
        }
        if cambio { self.guardar()?; }
        Ok(())
    }

    /// Godot y DirectX: se escribe en rex_hd, no encima de la imagen del juego.
    fn en_hd(&self) -> bool { matches!(self.juego.motor, Motor::Godot | Motor::Directx) }

    fn textura(&self, clave: &str) -> Option<&Textura> { self.indice.get(clave).map(|&i| &self.juego.texturas[i]) }

    fn en_rpa(&self, clave: &str) -> Option<&Textura> {
        self.rpa.get_or_init(|| juego::en_los_rpa(&self.juego.raiz)).get(clave)
    }

    fn copia(&self, clave: &str) -> PathBuf { self.juego.raiz.join(CARPETA).join("originales").join(clave) }

    fn destino(&self, clave: &str) -> Option<PathBuf> {
        if !segura(clave) { return None; }
        if self.en_hd() { return Some(self.juego.destino(clave)); }
        if let Some(a) = self.textos.imagenes.get(clave).and_then(|e| e.archivo.as_ref()) {
            return Some(self.juego.raiz.join(a));
        }
        if self.juego.motor == Motor::Renpy { return Some(self.juego.raiz.join(clave)); }
        self.textura(clave).map(|t| t.archivo().to_path_buf())
    }

    /// ¿Lo que hay en el destino lo escribió REX?
    fn es_nuestra(&self, clave: &str) -> bool {
        let Some(h) = self.textos.imagenes.get(clave).and_then(|e| e.huella.as_ref()) else { return false };
        self.destino(clave).and_then(|d| fs::read(d).ok()).is_some_and(|b| huella(&b) == *h)
    }

    /// El original (como un archivo de imagen normal), nunca uno traducido.
    fn original(&self, clave: &str) -> Option<Vec<u8>> {
        let tapada = self.textura(clave).is_some_and(|t| t.tapada());
        if !self.en_hd() {
            if let Ok(b) = fs::read(self.copia(clave)) {
                return Some(if tapada { destapar(b) } else { b });
            }
            // Puesta sobre un .rpa: el suelto es el de REX, el original sigue dentro.
            if self.textos.imagenes.get(clave).is_some_and(|e| !e.habia) && self.es_nuestra(clave) {
                return self.en_rpa(clave)?.bytes().ok();
            }
        }
        self.textura(clave)?.bytes().ok()
    }

    /// La imagen original como la ve el juego, y su huella. None si no es de las que se traducen.
    pub fn leer(&self, clave: &str) -> Option<(RgbaImage, String)> {
        let (im, h) = if self.juego.motor == Motor::Directx {
            let reducida = |p: &Path| directx::abrir(p).map(|im| imageops::resize(&im, (im.width() / 2).max(1), (im.height() / 2).max(1), FilterType::Triangle));
            let vista = self.juego.carpeta_hd().join("vistas").join(clave);
            let im = reducida(&self.copia(clave))
                .or_else(|| directx::abrir(&vista))
                .or_else(|| (!self.es_nuestra(clave)).then(|| reducida(&self.juego.destino(clave))).flatten())?;
            (im, String::new())
        } else {
            let b = self.original(clave)?;
            (decodificar(&b)?, huella(&b))
        };
        let (w, a) = im.dimensions();
        (w.min(a) >= LADO_MIN && w.max(a) <= LADO_MAX).then_some((im, h))
    }

    /// Guarda lo leído de una imagen (aunque no tenga texto, para no leerla otra vez).
    pub fn anotar(&mut self, clave: &str, bloques: Vec<Bloque>, leida: String, dudosa: bool) {
        let e = self.textos.imagenes.entry(clave.to_string()).or_insert_with(|| Entrada { usar: !dudosa, ..Default::default() });
        (e.bloques, e.dudosa) = (bloques, dudosa);
        e.leida = leida;
    }

    /// La imagen traducida, pintada al momento (para verla antes de ponerla).
    pub fn pintada(&self, clave: &str) -> Option<RgbaImage> {
        let e = self.textos.imagenes.get(clave)?;
        let (im, _) = self.leer(clave)?;
        Some((self.pintor)(&im, &e.bloques, 1))
    }

    pub fn puestas(&self) -> usize { self.textos.imagenes.values().filter(|e| e.huella.is_some()).count() }

    pub fn por_poner(&self) -> usize { self.textos.imagenes.values().filter(|e| e.usar && e.traducible()).count() }

    /// Crea rex_img con su marca. Va antes de guardar nada dentro.
    fn carpeta_propia(&self) -> Result<PathBuf, String> {
        let dir = self.juego.raiz.join(CARPETA);
        if !dir.join(MARCA).is_file() {
            if dir.exists() { return Err("El juego ya tiene una carpeta «rex_img» que no es de REX".into()); }
            escribir(&dir.join(MARCA), b"{}")?;
        }
        Ok(dir)
    }

    pub fn guardar(&self) -> Result<(), String> {
        let dir = self.carpeta_propia()?;
        escribir(&dir.join("textos.json"), &serde_json::to_vec(&self.textos).map_err(|e| e.to_string())?)
    }

    /// Lo que hay que escribir para esta imagen. None = queda como el original.
    fn preparar_una(&self, clave: &str, e: &Entrada, tmp: &Path) -> Result<Option<()>, String> {
        let Some((im, h)) = self.leer(clave) else { return Ok(None) };
        if self.en_hd() {
            // Al doble: la mejorada si la hay, o la original agrandada.
            let (w, a) = (im.width() * 2, im.height() * 2);
            let abrir = |p: &Path| if self.juego.motor == Motor::Directx { directx::abrir(p) } else { fs::read(p).ok().and_then(|b| decodificar(&b)) };
            let mejorada = abrir(&self.copia(clave))
                .or_else(|| (!self.es_nuestra(clave)).then(|| abrir(&self.juego.destino(clave))).flatten())
                .filter(|m| m.dimensions() == (w, a));
            let base = mejorada.unwrap_or_else(|| imageops::resize(&im, w, a, FilterType::Lanczos3));
            let nueva = (self.pintor)(&base, &e.bloques, 2);
            if nueva == base { return Ok(None); }
            if self.juego.motor == Motor::Directx {
                directx::guardar_para(&nueva, tmp, self.juego.sitio.as_ref().is_some_and(|s| s.version == 9))?;
            } else {
                let mut v = vec![];
                WebPEncoder::new_lossless(&mut v).write_image(&nueva, w, a, image::ExtendedColorType::Rgba8).map_err(|e| e.to_string())?;
                escribir(tmp, &v)?;
            }
            return Ok(Some(()));
        }
        let nueva = (self.pintor)(&im, &e.bloques, 1);
        if nueva == im { return Ok(None); }
        let original = self.original(clave).ok_or("No pude leer la imagen original")?;
        debug_assert_eq!(huella(&original), h);
        let mut b = codificar(&nueva, &original)?;
        if self.textura(clave).is_some_and(|t| t.tapada()) {
            // Los 32 primeros bytes del original (cabecera y parte tapada) y el resto del PNG nuevo.
            let crudo = fs::read(self.copia(clave)).or_else(|_| fs::read(self.destino(clave).ok_or(std::io::ErrorKind::NotFound)?)).map_err(|e| e.to_string())?;
            let mut t = crudo.get(..32).ok_or("Imagen tapada dañada")?.to_vec();
            t.extend_from_slice(b.get(16..).ok_or("png")?);
            b = t;
        }
        escribir(tmp, &b)?;
        Ok(Some(()))
    }

    /// Pone (o vuelve a poner) una imagen. Ok(true) = el juego la tiene traducida.
    fn poner_sola(&mut self, clave: &str) -> Result<bool, String> {
        let Some(e) = self.textos.imagenes.get(clave).cloned() else { return Ok(false) };
        if !e.usar || !e.traducible() {
            self.quitar_sola(clave)?;
            return Ok(false);
        }
        // Otra versión del juego: los textos leídos ya no valen.
        if !self.en_hd() && self.original(clave).is_none_or(|o| huella(&o) != e.leida) {
            self.quitar_sola(clave)?;
            self.textos.imagenes.remove(clave);
            return Ok(false);
        }
        let Some(dest) = self.destino(clave) else { return Ok(false) };
        let tmp = con_cola(&dest, ".reximg");
        fs::create_dir_all(dest.parent().ok_or("ruta")?).map_err(|e| format!("No pude escribir en la carpeta del juego: {e}"))?;
        if self.preparar_una(clave, &e, &tmp)?.is_none() {
            self.quitar_sola(clave)?;
            return Ok(false);
        }
        let r = (|| -> Result<(), String> {
            let nueva = huella(&fs::read(&tmp).map_err(|e| e.to_string())?);
            let habia = if self.es_nuestra(clave) { e.habia } else { dest.is_file() };
            let copia = self.copia(clave);
            // La copia se hace una sola vez y antes de escribir: nunca se pisa.
            if habia && !copia.exists() {
                if self.es_nuestra(clave) { return Err(format!("Falta la copia original de {clave}")); }
                self.carpeta_propia()?;
                escribir(&copia, &fs::read(&dest).map_err(|e| e.to_string())?)?;
            }
            let archivo = dest.strip_prefix(&self.juego.raiz).ok().map(|p| p.to_string_lossy().replace('\\', "/"));
            let x = self.textos.imagenes.get_mut(clave).ok_or("sin entrada")?;
            (x.habia, x.huella, x.archivo) = (habia, Some(nueva), archivo);
            // Anotado antes de escribir: si se corta aquí, se sabe qué pasó.
            self.guardar()?;
            fs::rename(&tmp, &dest).map_err(|e| format!("No pude escribir en la carpeta del juego: {e}. Ciérralo e inténtalo de nuevo."))
        })();
        if r.is_err() { let _ = fs::remove_file(&tmp); }
        r?;
        self.soltar_hd(clave);
        Ok(true)
    }

    fn quitar_sola(&mut self, clave: &str) -> Result<(), String> {
        let Some(e) = self.textos.imagenes.get(clave).cloned() else { return Ok(()) };
        if e.huella.is_none() { return Ok(()); }
        // Si cambió (el juego se actualizó), no se toca.
        if self.es_nuestra(clave) {
            let dest = self.destino(clave).ok_or("ruta")?;
            if e.habia {
                let copia = self.copia(clave);
                if !copia.is_file() { return Err(format!("Falta la copia original de {clave}")); }
                fs::rename(&copia, &dest).map_err(|e| format!("No pude devolver {clave}: {e}. Cierra el juego e inténtalo de nuevo."))?;
            } else {
                fs::remove_file(&dest).map_err(|e| format!("No pude quitar {clave}: {e}. Cierra el juego e inténtalo de nuevo."))?;
                // Las carpetas que se crearon solo para este archivo.
                let mut d = dest.parent();
                while let Some(p) = d.filter(|p| *p != self.juego.raiz && p.starts_with(&self.juego.raiz)) {
                    if fs::remove_dir(p).is_err() { break; }
                    d = p.parent();
                }
            }
            self.soltar_hd(clave);
        }
        let x = self.textos.imagenes.get_mut(clave).ok_or("sin entrada")?;
        x.huella = None;
        self.guardar()
    }

    /// La mejorada de una imagen que cambió tendría el texto de antes.
    fn soltar_hd(&mut self, clave: &str) {
        if self.en_hd() { return; }
        let p = self.juego.destino(clave);
        if self.juego.carpeta_hd().join("rex.json").is_file() && fs::remove_file(p).is_ok() { self.hd_cambio = true; }
    }

    fn rehacer_listas(&mut self) -> Result<(), String> {
        if std::mem::take(&mut self.hd_cambio) && self.juego.puesto() { self.juego.poner()?; }
        Ok(())
    }

    /// Godot y DirectX: rex_hd tiene que estar cargándose.
    fn encender(&mut self) -> Result<(), String> {
        if !self.en_hd() { return Ok(()); }
        self.juego.preparar()?;
        let puesto = self.juego.puesto();
        if self.juego.motor == Motor::Godot {
            escribir(&self.juego.carpeta_hd().join(GODOT_MARCA), b"")?;
        }
        // También si ya estaba: así el guion queda al día.
        if !puesto || self.juego.motor == Motor::Godot { self.juego.poner()?; }
        if !puesto {
            self.textos.cargador = true;
            self.guardar()?;
        }
        Ok(())
    }

    fn apagar(&mut self) -> Result<(), String> {
        if !self.en_hd() || self.puestas() > 0 { return Ok(()); }
        let _ = fs::remove_file(self.juego.carpeta_hd().join(GODOT_MARCA));
        // Si entre tanto hay texturas mejoradas, el cargador se queda.
        if self.textos.cargador && self.juego.hechas().is_empty() {
            self.juego.quitar()?;
        }
        self.textos.cargador = false;
        self.guardar()
    }

    /// Pone todas las traducidas. Devuelve cuántas tiene el juego.
    pub fn poner(&mut self) -> Result<usize, String> {
        if self.por_poner() > 0 { self.encender()?; }
        let r = self.textos.imagenes.keys().cloned().collect::<Vec<_>>().iter().try_for_each(|c| self.poner_sola(c).map(|_| ()));
        self.rehacer_listas()?;
        self.guardar()?;
        r?;
        self.apagar()?;
        Ok(self.puestas())
    }

    /// Vuelve a poner una sola (después de corregirla).
    pub fn poner_una(&mut self, clave: &str) -> Result<bool, String> {
        if self.textos.imagenes.get(clave).is_some_and(|e| e.usar && e.traducible()) { self.encender()?; }
        let r = self.poner_sola(clave);
        self.rehacer_listas()?;
        self.guardar()?;
        self.apagar()?;
        r
    }

    /// El juego vuelve a verse como siempre. Los textos se conservan.
    pub fn quitar(&mut self) -> Result<(), String> {
        let mut error = None;
        for c in self.textos.imagenes.keys().cloned().collect::<Vec<_>>() {
            if let Err(e) = self.quitar_sola(&c) { error.get_or_insert(e); }
        }
        self.rehacer_listas()?;
        if let Some(e) = error { return Err(e); }
        self.apagar()
    }
}

#[cfg(test)]
mod pruebas;
