//! Lo que REX le deja escrito al programa del fondo (config.json).
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(default)]
pub struct Config {
    pub fondo: String,
    /// Fragment shader completo (#version 300 es), sacado de rex-fondos.js.
    pub glsl: String,
    /// Foto que usa el fondo, en la misma carpeta (vacío = ninguna).
    pub foto: String,
    pub tinte: [f32; 3],
    pub suavizado: f32,
    pub brillo: f32,
    pub contraste: f32,
    pub saturacion: f32,
    /// En grados.
    pub tono: f32,
    pub vineta: f32,
    pub grano: f32,
    pub luz_cursor: f32,
    /// Imagen quieta: dibuja un cuadro y suelta la gráfica.
    pub quieto: bool,
    pub raton: bool,
    /// Parte de la resolución a la que se dibuja (1 = toda).
    pub escala: f32,
    pub fps: f32,
    /// Tope de gráfica en %. Si se pasa, baja solo la nitidez y luego los cuadros.
    pub tope_gpu: f32,
    /// Con batería se queda quieto.
    pub pausa_bateria: bool,
    /// Segundos Unix en que se quita solo (0 = sin límite).
    pub hasta: u64,
    /// Vuelve a ponerse al encender el PC.
    pub siempre: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            fondo: String::new(), glsl: String::new(), foto: String::new(), tinte: [1.0; 3], suavizado: 2.0,
            brillo: 1.0, contraste: 1.0, saturacion: 1.0, tono: 0.0, vineta: 0.12, grano: 1.0, luz_cursor: 0.4,
            quieto: false, raton: true, escala: 0.8, fps: 24.0, tope_gpu: 20.0, pausa_bateria: true,
            hasta: 0, siempre: false,
        }
    }
}

pub fn ahora() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

impl Config {
    pub fn leer(carpeta: &Path) -> Option<Self> {
        let mut c: Self = serde_json::from_slice(&std::fs::read(carpeta.join("config.json")).ok()?).ok()?;
        c.escala = c.escala.clamp(0.4, 1.0);
        c.fps = c.fps.clamp(5.0, 60.0);
        c.tope_gpu = c.tope_gpu.clamp(3.0, 100.0);
        Some(c)
    }
    pub fn vencido(&self) -> bool {
        self.hasta > 0 && ahora() >= self.hasta
    }
    /// Solo se acepta un nombre de archivo suelto dentro de la carpeta.
    pub fn ruta_foto(&self, carpeta: &Path) -> Option<PathBuf> {
        let n = Path::new(&self.foto);
        (!self.foto.is_empty() && n.file_name() == Some(n.as_os_str())).then(|| carpeta.join(n))
    }
}

/// Baja la nitidez y, si no alcanza, los cuadros por segundo para no pasar del tope de gráfica.
/// `ms` = lo que tarda la gráfica en un cuadro. Devuelve (escala, fps) nuevos.
pub fn ajustar(ms: f32, escala: f32, fps: f32, c: &Config) -> (f32, f32) {
    let uso = ms * fps / 10.0; // % del tiempo que la gráfica trabaja para el fondo
    let piso = c.escala.min(0.5);
    if uso > c.tope_gpu * 1.1 {
        let k = (c.tope_gpu / uso).max(0.3);
        let nueva = (escala * k.sqrt()).max(piso);
        // Lo que no se pudo ganar bajando la nitidez se gana con menos cuadros.
        let resto = k / (nueva / escala).powi(2);
        (nueva, if resto < 0.97 { (fps * resto).max(8.0) } else { fps })
    } else if uso < c.tope_gpu * 0.6 {
        if fps < c.fps { (escala, (fps * 1.15).min(c.fps)) } else { ((escala * 1.06).min(c.escala), fps) }
    } else {
        (escala, fps)
    }
}

/// Trozo del cuadro (x0, y0, x1, y1) que llena una pantalla de otra forma sin deformarlo.
pub fn recorte(w: i32, h: i32, aw: i32, ah: i32) -> (i32, i32, i32, i32) {
    let (w64, h64, aw, ah) = (w as i64, h as i64, aw.max(1) as i64, ah.max(1) as i64);
    if w64 * ah > aw * h64 {
        let n = (h64 * aw / ah) as i32;
        ((w - n) / 2, 0, (w - n) / 2 + n, h)
    } else {
        let n = (w64 * ah / aw) as i32;
        (0, (h - n) / 2, w, (h - n) / 2 + n)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn el_tope_se_respeta() {
        let c = Config::default(); // 24 fps, escala .8, tope 20 %
        let (mut e, mut f) = (c.escala, c.fps);
        // Gráfica floja: 40 ms por cuadro a escala 1.
        for _ in 0..40 {
            (e, f) = ajustar(40.0 * e * e, e, f, &c);
        }
        assert!(40.0 * e * e * f / 10.0 <= c.tope_gpu * 1.11, "escala {e} fps {f}");
        assert!(e >= 0.5 && f >= 8.0);
        // Gráfica buena: se queda en lo pedido.
        let (mut e, mut f) = (0.5, 8.0);
        for _ in 0..60 {
            (e, f) = ajustar(2.0 * e * e, e, f, &c);
        }
        assert_eq!((e, f), (c.escala, c.fps));
    }

    #[test]
    fn recorte_sin_deformar() {
        assert_eq!(recorte(1920, 1080, 1280, 720), (0, 0, 1920, 1080));
        assert_eq!(recorte(1920, 1080, 1080, 1920), (656, 0, 1263, 1080));
        assert_eq!(recorte(1000, 1000, 2000, 1000), (0, 250, 1000, 750));
    }

    #[test]
    fn la_foto_no_sale_de_la_carpeta() {
        let mut c = Config { foto: "../otra.jpg".into(), ..Default::default() };
        assert!(c.ruta_foto(Path::new("x")).is_none());
        c.foto = "foto.bin".into();
        assert!(c.ruta_foto(Path::new("x")).is_some());
    }
}
