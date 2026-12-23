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
    /// Tope de gráfica en %, como lo cuenta el Administrador de tareas. Si se pasa, baja solo cuadros y nitidez.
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

/// Ajusta para no pasar del tope de gráfica: primero menos cuadros (hasta el 60 % de lo pedido, nunca menos de 15), luego menos nitidez
/// y al final aún menos cuadros. `uso` = % de gráfica de ahora. Devuelve (escala, fps) nuevos.
pub fn ajustar(uso: f32, escala: f32, fps: f32, c: &Config) -> (f32, f32) {
    let (piso, fluido) = (c.escala.min(0.5), (c.fps * 0.6).max(c.fps.min(15.0)));
    if uso > c.tope_gpu * 1.05 {
        let mut falta = c.tope_gpu * 0.95 / uso;
        let f = (fps * falta).max(fluido.min(fps));
        falta /= f / fps;
        let e = (escala * falta.min(1.0).sqrt()).max(piso);
        falta /= (e / escala).powi(2);
        (e, if falta < 0.99 { (f * falta).max(5.0) } else { f })
    } else if uso < c.tope_gpu * 0.75 {
        if fps < fluido {
            (escala, (fps * 1.1).min(fluido))
        } else if escala < c.escala {
            ((escala * 1.05).min(c.escala), fps)
        } else {
            (escala, (fps * 1.1).min(c.fps))
        }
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

    /// Gasto simulado: `ms` del dibujo a tamaño completo más `fijo` ms por mostrar cada cuadro.
    fn asentar(ms: f32, fijo: f32, c: &Config) -> (f32, f32, f32) {
        let uso = |e: f32, f: f32| (ms * e * e + fijo) * f / 10.0;
        let (mut e, mut f) = (c.escala, c.fps);
        for _ in 0..80 {
            (e, f) = ajustar(uso(e, f), e, f, c);
        }
        (e, f, uso(e, f))
    }

    #[test]
    fn el_tope_se_respeta() {
        let c = Config { escala: 1.0, fps: 24.0, tope_gpu: 15.0, ..Default::default() };
        // Gráfica floja: baja todo, pero no se pasa.
        let (e, f, uso) = asentar(40.0, 3.0, &c);
        assert!(uso <= c.tope_gpu * 1.05 && e >= 0.5 && f >= 5.0, "{e} {f} {uso}");
        // Un poco justo: se queda nítido y pierde cuadros.
        let (e, f, uso) = asentar(5.0, 3.0, &c);
        assert!(uso <= c.tope_gpu * 1.05 && e == 1.0 && f >= 15.0, "{e} {f} {uso}");
        // «Más fluido» sigue siendo fluido: antes baja la nitidez que los 36 cuadros.
        let (e, f, uso) = asentar(16.0, 3.0, &Config { fps: 60.0, tope_gpu: 30.0, ..c.clone() });
        assert!(uso <= 31.5 && f >= 36.0 && e >= 0.5, "{e} {f} {uso}");
        // Gráfica buena: se queda en lo pedido.
        assert_eq!(asentar(1.0, 1.0, &c).0, 1.0);
        assert_eq!(asentar(1.0, 1.0, &c).1, 24.0);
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
