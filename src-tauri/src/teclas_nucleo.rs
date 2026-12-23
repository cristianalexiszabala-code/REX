//! Teclas y ratón para juegos de Android (v0.40), parte sin ventanas ni Tauri — CAZU — GPL-3.0-or-later
//! - Busca en la pantalla del juego la palanca y los botones redondos dibujados.
//! - Convierte teclas y ratón en dedos (varios a la vez).
//! - Los manda al Android por el control de scrcpy (Apache-2.0), igual en un emulador que en el celular.
use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

pub fn oculto(c: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    c
}

/* ---------- perfil de un juego ---------- */

/// Posiciones de 0 a 1 en la pantalla (en la orientación del juego). `r` es parte del alto.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Palanca { pub x: f32, pub y: f32, pub r: f32 }
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Boton { pub tecla: u32, pub x: f32, pub y: f32 }
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Mirar { pub x: f32, pub y: f32 }

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Perfil {
    pub palanca: Option<Palanca>,
    pub botones: Vec<Boton>,
    /// Punto libre donde arrastra el dedo que mueve la cámara (modo apuntar).
    pub mirar: Option<Mirar>,
    /// true = lo cambió el jugador: REX ya no lo toca.
    #[serde(default)]
    pub mio: bool,
}

impl Perfil {
    pub fn vacio(&self) -> bool { self.palanca.is_none() && self.botones.is_empty() }
    /// Deja solo posiciones dentro de la pantalla y teclas con sentido.
    pub fn limpiar(mut self) -> Self {
        let ok = |x: f32, y: f32| (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y);
        self.palanca = self.palanca.filter(|p| ok(p.x, p.y) && (0.02..=0.5).contains(&p.r));
        self.mirar = self.mirar.filter(|p| ok(p.x, p.y));
        self.botones.retain(|b| ok(b.x, b.y) && (1..=254).contains(&b.tecla) && !RESERVADAS.contains(&b.tecla));
        self.botones.truncate(30);
        self
    }
}

pub const TAB: u32 = 0x09;
pub const F8: u32 = 0x77;
pub const F9: u32 = 0x78;
/// Las usa REX: Tab apuntar, F8 buscar controles, F9 pausar.
pub const RESERVADAS: [u32; 3] = [TAB, F8, F9];
/// Espacio, E, Q, R, F, C, X, V, 1, 2 (cerca de WASD, del botón más grande al más chico).
const TECLAS: [u32; 10] = [0x20, 0x45, 0x51, 0x52, 0x46, 0x43, 0x58, 0x56, 0x31, 0x32];

/* ---------- foto de la pantalla ---------- */

pub struct Foto { pub w: usize, pub h: usize, gris: Vec<f32>, pw: usize, ph: usize }

impl Foto {
    /// Salida cruda de `screencap`: ancho, alto, formato (y color en Android 9+) y RGBA.
    pub fn leer(b: &[u8]) -> Option<Foto> {
        let n = |i: usize| Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize);
        let (w, h) = (n(0)?, n(4)?);
        if !(100..=8000).contains(&w) || !(100..=8000).contains(&h) || n(8)? > 2 { return None; }
        let cab = b.len().checked_sub(w * h * 4).filter(|c| [12, 16].contains(c))?;
        let px = &b[cab..];
        let pw = 480.min(w);
        let ph = (h * pw / w).max(1);
        // Promedio de cada cuadro: quita ruido y deja la foto chica.
        let (mut s, mut c) = (vec![0f32; pw * ph], vec![0f32; pw * ph]);
        for y in 0..h {
            let fy = (y * ph / h) * pw;
            for x in 0..w {
                let (i, p) = (fy + x * pw / w, (y * w + x) * 4);
                s[i] += px[p] as f32 * 0.3 + px[p + 1] as f32 * 0.59 + px[p + 2] as f32 * 0.11;
                c[i] += 1.0;
            }
        }
        s.iter_mut().zip(&c).for_each(|(a, n)| *a /= n.max(1.0));
        Some(Foto { w, h, gris: s, pw, ph })
    }

    pub fn tomar(adb: &Path, serie: &str) -> Result<Foto, String> {
        let o = oculto(Command::new(adb).args(["-s", serie, "exec-out", "screencap"])).output().map_err(|e| e.to_string())?;
        Foto::leer(&o.stdout).ok_or_else(|| "No pude ver la pantalla del juego".into())
    }

    /// Dirección del borde en cada punto (0,0 = no hay borde).
    fn bordes(&self) -> Vec<(f32, f32)> {
        let (w, h, g) = (self.pw, self.ph, &self.gris);
        let mut v = vec![(0.0, 0.0); w * h];
        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let p = |dx: i32, dy: i32| g[(y as i32 + dy) as usize * w + (x as i32 + dx) as usize];
                let gx = p(1, -1) + 2.0 * p(1, 0) + p(1, 1) - p(-1, -1) - 2.0 * p(-1, 0) - p(-1, 1);
                let gy = p(-1, 1) + 2.0 * p(0, 1) + p(1, 1) - p(-1, -1) - 2.0 * p(0, -1) - p(1, -1);
                let m = (gx * gx + gy * gy).sqrt();
                if m > 30.0 { v[y * w + x] = (gx / m, gy / m); }
            }
        }
        v
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circulo { x: f32, y: f32, r: f32 }

/// Qué parte del contorno (0 a 1) de un círculo tiene un borde que apunta al centro.
fn contorno(b: &[(f32, f32)], w: usize, h: usize, c: Circulo) -> f32 {
    const N: usize = 48;
    let bien = (0..N).filter(|i| {
        let (s, o) = (*i as f32 * std::f32::consts::TAU / N as f32).sin_cos();
        (-1..=1).any(|d| {
            let r = c.r + d as f32;
            let (x, y) = ((c.x + o * r).round(), (c.y + s * r).round());
            x >= 0.0 && y >= 0.0 && (x as usize) < w && (y as usize) < h && {
                let g = b[y as usize * w + x as usize];
                (g.0 * o + g.1 * s).abs() > 0.88
            }
        })
    }).count();
    bien as f32 / N as f32
}

fn circulos(b: &[(f32, f32)], w: usize, h: usize) -> Vec<Circulo> {
    let (min, max) = ((h as f32 * 0.035).max(6.0) as usize, (h as f32 * 0.24) as usize);
    let mut v: Vec<(f32, Circulo)> = vec![];
    let mut votos = vec![0u16; w * h];
    for r in min..=max {
        votos.fill(0);
        for y in 0..h {
            for x in 0..w {
                let (gx, gy) = b[y * w + x];
                if gx == 0.0 && gy == 0.0 { continue; }
                for s in [r as f32, -(r as f32)] {
                    let (cx, cy) = ((x as f32 + gx * s).round(), (y as f32 + gy * s).round());
                    if cx >= 1.0 && cy >= 1.0 && cx < w as f32 - 1.0 && cy < h as f32 - 1.0 { votos[cy as usize * w + cx as usize] += 1; }
                }
            }
        }
        let minimo = (r as f32 * 6.28 * 0.45) as u32;
        for y in 2..h - 2 {
            for x in 2..w - 2 {
                if votos[y * w + x] == 0 { continue; }
                let s: u32 = (y - 1..=y + 1).flat_map(|j| (x - 1..=x + 1).map(move |i| (i, j))).map(|(i, j)| votos[j * w + i] as u32).sum();
                if s < minimo { continue; }
                let c = Circulo { x: x as f32, y: y as f32, r: r as f32 };
                let k = contorno(b, w, h, c);
                if k >= 0.72 { v.push((k, c)); }
            }
        }
    }
    // Del mejor al peor contorno; uno por sitio y tamaño parecido.
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut q: Vec<Circulo> = vec![];
    for (_, c) in v {
        if !q.iter().any(|o| (o.x - c.x).hypot(o.y - c.y) < 0.5 * o.r.min(c.r) && (o.r / c.r).max(c.r / o.r) < 1.35) { q.push(c); }
    }
    // La palanca tiene un círculo dentro de otro: queda el de afuera.
    q.sort_by(|a, b| b.r.total_cmp(&a.r));
    let mut f: Vec<Circulo> = vec![];
    for c in q { if !f.iter().any(|o| (o.x - c.x).hypot(o.y - c.y) < o.r) { f.push(c); } }
    f
}

/// Controles dibujados en la pantalla. Se miran dos fotos: el fondo del juego se mueve, los
/// controles no. Sin palanca o sin botones devuelve lo que haya (el que llama decide).
pub fn detectar(a: &Foto, b: &Foto) -> Perfil {
    if a.w <= a.h || (a.pw, a.ph) != (b.pw, b.ph) { return Perfil::default(); }
    let (w, h) = (a.pw, a.ph);
    let (ba, bb) = (a.bordes(), b.bordes());
    let quietos: Vec<Circulo> = circulos(&ba, w, h).into_iter().filter(|c| contorno(&bb, w, h, *c) >= 0.65).collect();
    let en = |c: &Circulo| (c.x / w as f32, c.y / h as f32, c.r / h as f32);
    let palanca = quietos.iter().map(en).filter(|(x, y, r)| *x < 0.42 && *y > 0.42 && *r >= 0.07)
        .max_by(|a, b| a.2.total_cmp(&b.2)).map(|(x, y, r)| Palanca { x, y, r });
    let botones: Vec<Boton> = quietos.iter().map(en).filter(|(x, y, _)| *x > 0.5 && *y > 0.25)
        .zip(TECLAS).map(|((x, y, _), tecla)| Boton { tecla, x, y }).collect();
    let mirar = palanca.as_ref().map(|_| punto_libre(&botones));
    Perfil { palanca, botones, mirar, mio: false }
}

/// El punto de la mitad derecha más lejos de los botones.
fn punto_libre(b: &[Boton]) -> Mirar {
    let lejos = |m: &Mirar| b.iter().map(|b| (b.x - m.x).hypot((b.y - m.y) * 0.56)).fold(0.25f32, f32::min);
    [(0.65, 0.4), (0.6, 0.3), (0.75, 0.35), (0.6, 0.5), (0.7, 0.22), (0.55, 0.6)].map(|(x, y)| Mirar { x, y })
        .into_iter().reduce(|a, b| if lejos(&b) > lejos(&a) + 0.01 { b } else { a }).unwrap_or(Mirar { x: 0.65, y: 0.4 })
}

/// Plantilla para juegos que no dibujan sus controles.
pub fn plantilla() -> Perfil {
    let botones = [(0.88, 0.8), (0.78, 0.87), (0.79, 0.68), (0.9, 0.58)].into_iter().zip(TECLAS).map(|((x, y), tecla)| Boton { tecla, x, y }).collect::<Vec<_>>();
    Perfil { palanca: Some(Palanca { x: 0.16, y: 0.74, r: 0.12 }), mirar: Some(punto_libre(&botones)), botones, mio: true }
}

/* ---------- de teclas a dedos ---------- */

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Paso { Baja, Sube, Mueve }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Toque { pub dedo: u64, pub paso: Paso, pub x: f32, pub y: f32 }

const DEDO_PALANCA: u64 = 1;
const DEDO_MIRAR: u64 = 2;
const DEDO_BOTON: u64 = 10;

#[derive(Default)]
pub struct Dedos {
    perfil: Perfil,
    /// ancho / alto de la pantalla.
    forma: f32,
    /// arriba, izquierda, abajo, derecha
    dir: [bool; 4],
    palanca: Option<(f32, f32)>,
    abajo: Vec<(u32, usize)>,
    mira: Option<(f32, f32)>,
}

fn direccion(vk: u32) -> Option<usize> {
    match vk { 0x57 | 0x26 => Some(0), 0x41 | 0x25 => Some(1), 0x53 | 0x28 => Some(2), 0x44 | 0x27 => Some(3), _ => None }
}

impl Dedos {
    pub fn nuevo(perfil: Perfil, forma: f32) -> Self { Dedos { perfil, forma: forma.max(0.2), ..Default::default() } }
    pub fn perfil(&self) -> &Perfil { &self.perfil }

    /// None = esa tecla no es del juego (sigue su camino normal).
    pub fn tecla(&mut self, vk: u32, baja: bool) -> Option<Vec<Toque>> {
        if let Some(i) = self.perfil.botones.iter().position(|b| b.tecla == vk) {
            return Some(self.boton(vk, i, baja));
        }
        let (d, p) = (direccion(vk)?, self.perfil.palanca.clone()?);
        if self.dir[d] == baja { return Some(vec![]); }
        self.dir[d] = baja;
        let n = |i: usize| self.dir[i] as i32 as f32;
        let (dx, dy) = (n(3) - n(1), n(2) - n(0));
        let l = dx.hypot(dy);
        let mut v = vec![];
        let t = |paso, x: f32, y: f32| Toque { dedo: DEDO_PALANCA, paso, x: x.clamp(0.0, 1.0), y: y.clamp(0.0, 1.0) };
        if l == 0.0 {
            if let Some((x, y)) = self.palanca.take() { v.push(t(Paso::Sube, x, y)); }
            return Some(v);
        }
        let (ox, oy) = (dx / l * p.r / self.forma, dy / l * p.r);
        if self.palanca.is_none() {
            // Primero el centro: muchas palancas aparecen donde se pone el dedo.
            v.push(t(Paso::Baja, p.x, p.y));
            v.push(t(Paso::Mueve, p.x + ox * 0.5, p.y + oy * 0.5));
        }
        let q = t(Paso::Mueve, p.x + ox, p.y + oy);
        self.palanca = Some((q.x, q.y));
        v.push(q);
        Some(v)
    }

    fn boton(&mut self, vk: u32, i: usize, baja: bool) -> Vec<Toque> {
        let puesto = self.abajo.iter().position(|a| a.0 == vk);
        let t = |b: &Boton, i: usize, paso| Toque { dedo: DEDO_BOTON + i as u64, paso, x: b.x, y: b.y };
        match (baja, puesto) {
            (true, None) => { self.abajo.push((vk, i)); vec![t(&self.perfil.botones[i], i, Paso::Baja)] }
            (false, Some(k)) => { let (_, i) = self.abajo.remove(k); vec![t(&self.perfil.botones[i], i, Paso::Sube)] }
            _ => vec![],
        }
    }

    /// Clic en modo apuntar: izquierdo = primer botón, derecho = segundo.
    pub fn clic(&mut self, cual: usize, baja: bool) -> Vec<Toque> {
        // Se guarda como una «tecla» aparte para no chocar con la del teclado.
        if self.abajo.iter().any(|a| a.1 == cual && a.0 != 0x1000 + cual as u32) || cual >= self.perfil.botones.len() { return vec![]; }
        self.boton(0x1000 + cual as u32, cual, baja)
    }

    /// Movimiento del ratón en modo apuntar (en partes del alto de la pantalla).
    pub fn mirar(&mut self, dx: f32, dy: f32) -> Vec<Toque> {
        let Some(m) = self.perfil.mirar.clone() else { return vec![] };
        let t = |paso, x, y| Toque { dedo: DEDO_MIRAR, paso, x, y };
        let mut v = vec![];
        let (x, y) = self.mira.unwrap_or_else(|| { v.push(t(Paso::Baja, m.x, m.y)); (m.x, m.y) });
        let (nx, ny) = (x + dx / self.forma, y + dy);
        // Al llegar al borde de su zona levanta el dedo y vuelve al centro, como una mano.
        if (nx - m.x).abs() > 0.2 || (ny - m.y).abs() > 0.3 || !(0.02..=0.98).contains(&nx) || !(0.02..=0.98).contains(&ny) {
            v.push(t(Paso::Sube, x, y));
            v.push(t(Paso::Baja, m.x, m.y));
            self.mira = Some((m.x, m.y));
            return v;
        }
        v.push(t(Paso::Mueve, nx, ny));
        self.mira = Some((nx, ny));
        v
    }
    pub fn dejar_de_mirar(&mut self) -> Vec<Toque> {
        self.mira.take().map(|(x, y)| Toque { dedo: DEDO_MIRAR, paso: Paso::Sube, x, y }).into_iter().collect()
    }

    /// Levanta todos los dedos (al cambiar de ventana, pausar o cerrar).
    pub fn soltar(&mut self) -> Vec<Toque> {
        let mut v = self.dejar_de_mirar();
        self.dir = [false; 4];
        if let Some((x, y)) = self.palanca.take() { v.push(Toque { dedo: DEDO_PALANCA, paso: Paso::Sube, x, y }); }
        for (_, i) in std::mem::take(&mut self.abajo) {
            if let Some(b) = self.perfil.botones.get(i) { v.push(Toque { dedo: DEDO_BOTON + i as u64, paso: Paso::Sube, x: b.x, y: b.y }); }
        }
        v
    }
}

/* ---------- control de scrcpy ---------- */

/// Mensaje INJECT_TOUCH_EVENT de scrcpy (32 bytes).
pub fn mensaje(t: &Toque, w: u16, h: u16) -> [u8; 32] {
    let mut m = [0u8; 32];
    m[0] = 2;
    m[1] = match t.paso { Paso::Baja => 0, Paso::Sube => 1, Paso::Mueve => 2 };
    m[2..10].copy_from_slice(&t.dedo.to_be_bytes());
    m[10..14].copy_from_slice(&((t.x * w as f32) as i32).min(w as i32 - 1).to_be_bytes());
    m[14..18].copy_from_slice(&((t.y * h as f32) as i32).min(h as i32 - 1).to_be_bytes());
    m[18..20].copy_from_slice(&w.to_be_bytes());
    m[20..22].copy_from_slice(&h.to_be_bytes());
    m[22..24].copy_from_slice(&(if t.paso == Paso::Sube { 0u16 } else { 0xffff }).to_be_bytes());
    m
}

pub struct Control { s: TcpStream, servidor: Child, adb: PathBuf, serie: String, puerto: String }

impl Control {
    /// `servidor` = archivo scrcpy-server de la carpeta de scrcpy; `version` = la misma de ese scrcpy.
    pub fn abrir(adb: &Path, serie: &str, servidor: &Path, version: &str) -> Result<Control, String> {
        const ALLA: &str = "/data/local/tmp/rex-teclas.jar";
        let correr = |a: &[&std::ffi::OsStr]| -> Result<String, String> {
            let o = oculto(Command::new(adb).arg("-s").arg(serie).args(a)).output().map_err(|e| e.to_string())?;
            if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).trim().to_string()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().to_string()) }
        };
        correr(&["push".as_ref(), servidor.as_os_str(), ALLA.as_ref()])?;
        let id = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos() ^ d.as_secs() as u32).unwrap_or(7) & 0x7fff_ffff;
        let nombre = format!("localabstract:scrcpy_{id:08x}");
        let puerto = correr(&["forward".as_ref(), "tcp:0".as_ref(), nombre.as_ref()])?;
        let n: u16 = puerto.parse().map_err(|_| "adb no abrió el puerto")?;
        let orden = format!("CLASSPATH={ALLA} app_process / com.genymobile.scrcpy.Server {version} scid={id:08x} log_level=warn video=false audio=false control=true tunnel_forward=true send_device_meta=false clipboard_autosync=false cleanup=false power_on=false");
        let mut servidor = oculto(Command::new(adb).args(["-s", serie, "shell", &orden])).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(|e| e.to_string())?;
        for _ in 0..80 {
            std::thread::sleep(Duration::from_millis(100));
            if servidor.try_wait().ok().flatten().is_some() { break; }
            let Ok(mut s) = TcpStream::connect(("127.0.0.1", n)) else { continue };
            let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
            // adb acepta aunque el Android no esté listo: el primer byte dice que sí.
            if s.read_exact(&mut [0u8; 1]).is_ok() {
                let _ = s.set_nodelay(true);
                let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
                return Ok(Control { s, servidor, adb: adb.into(), serie: serie.into(), puerto });
            }
        }
        let _ = servidor.kill();
        let _ = servidor.wait();
        let _ = correr(&["forward".as_ref(), "--remove".as_ref(), format!("tcp:{puerto}").as_ref()]);
        Err("No pude conectar las teclas con el Android".into())
    }

    pub fn mandar(&mut self, v: &[Toque], w: u16, h: u16) -> std::io::Result<()> {
        let b: Vec<u8> = v.iter().flat_map(|t| mensaje(t, w, h)).collect();
        self.s.write_all(&b)
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        let _ = self.s.shutdown(std::net::Shutdown::Both);
        let _ = self.servidor.kill();
        let _ = self.servidor.wait();
        let _ = oculto(Command::new(&self.adb).args(["-s", &self.serie, "forward", "--remove", &format!("tcp:{}", self.puerto)])).status();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Pantalla 1600x720 con fondo de juego (cuadros y ruido que cambian con `n`) y controles medio transparentes.
    fn pantalla(n: u32, controles: &[(f32, f32, f32)]) -> Foto {
        let (w, h) = (1600usize, 720usize);
        let mut b: Vec<u8> = [w as u32, h as u32, 1, 0].iter().flat_map(|x| x.to_le_bytes()).collect();
        for y in 0..h {
            for x in 0..w {
                let q = ((x as u32 + n * 37) / 90 * 7 + (y as u32 + n * 13) / 70 * 13) % 9;
                let mut g = 50.0 + q as f32 * 14.0 + ((x * 31 + y * 17 + n as usize * 7) % 11) as f32;
                for (cx, cy, r) in controles {
                    let d = (x as f32 - cx * w as f32).hypot(y as f32 - cy * h as f32);
                    let r = r * h as f32;
                    if d < r { g = g * 0.65 + 255.0 * 0.35; }
                    if (d - r).abs() < 4.0 { g = g * 0.3 + 255.0 * 0.7; }
                }
                let g = g.min(255.0) as u8;
                b.extend([g, g, g, 255]);
            }
        }
        Foto::leer(&b).unwrap()
    }

    #[test]
    fn encuentra_palanca_y_botones() {
        let c = [(0.15, 0.75, 0.15), (0.15, 0.75, 0.06), (0.88, 0.8, 0.1), (0.78, 0.88, 0.06), (0.9, 0.55, 0.06)];
        let p = detectar(&pantalla(1, &c), &pantalla(5, &c));
        let j = p.palanca.clone().expect("palanca");
        assert!((j.x - 0.15).abs() < 0.01 && (j.y - 0.75).abs() < 0.02 && (j.r - 0.15).abs() < 0.02, "{j:?}");
        assert_eq!(p.botones.len(), 3, "{p:?}");
        assert_eq!(p.botones[0].tecla, 0x20);
        assert!((p.botones[0].x - 0.88).abs() < 0.01);
        assert!(p.mirar.is_some());
    }

    #[test]
    fn no_inventa_controles() {
        assert!(detectar(&pantalla(1, &[]), &pantalla(5, &[])).vacio());
        // Un círculo del fondo que se movió no es un control.
        assert!(detectar(&pantalla(1, &[(0.8, 0.7, 0.1)]), &pantalla(5, &[(0.7, 0.6, 0.1)])).vacio());
        assert!(Foto::leer(&[1, 2, 3]).is_none());
    }

    #[test]
    fn teclas_a_dedos() {
        let mut d = Dedos::nuevo(plantilla(), 2.0);
        let v = d.tecla(0x57, true).unwrap();
        assert_eq!((v[0].paso, v.len()), (Paso::Baja, 3));
        assert!(v[2].y < v[0].y && v[2].x == v[0].x);
        assert!(d.tecla(0x57, true).unwrap().is_empty(), "la repetición no cuenta");
        let v = d.tecla(0x44, true).unwrap();
        assert!(v.len() == 1 && v[0].x > 0.16);
        // Saltar mientras se mueve: otro dedo.
        let v = d.tecla(0x20, true).unwrap();
        assert_ne!(v[0].dedo, DEDO_PALANCA);
        assert!(d.clic(0, true).is_empty(), "ese botón ya está apretado");
        assert!(d.tecla(0x1b, true).is_none());
        assert_eq!(d.soltar().len(), 2);
        assert!(d.soltar().is_empty());
        assert!(d.tecla(0x20, false).unwrap().is_empty());
    }

    #[test]
    fn mirar_vuelve_al_centro() {
        let mut d = Dedos::nuevo(plantilla(), 2.0);
        let mut suben = 0;
        for _ in 0..100 { suben += d.mirar(0.05, 0.0).iter().filter(|t| t.paso == Paso::Sube).count(); }
        assert!(suben > 5);
        assert_eq!(d.dejar_de_mirar().len(), 1);
    }

    #[test]
    fn mensaje_de_scrcpy() {
        let m = mensaje(&Toque { dedo: 10, paso: Paso::Baja, x: 0.5, y: 1.0 }, 1600, 720);
        assert_eq!((m[0], m[1], m[9]), (2, 0, 10));
        assert_eq!((&m[10..14], &m[14..18]), (&800i32.to_be_bytes()[..], &719i32.to_be_bytes()[..]));
        assert_eq!((&m[18..20], &m[22..24]), (&1600u16.to_be_bytes()[..], &[0xff, 0xff][..]));
    }

    #[test]
    fn perfil_limpio() {
        let p = Perfil { botones: vec![Boton { tecla: TAB, x: 0.5, y: 0.5 }, Boton { tecla: 0x45, x: 2.0, y: 0.5 }, Boton { tecla: 0x45, x: 0.5, y: 0.5 }], ..Default::default() }.limpiar();
        assert_eq!(p.botones.len(), 1);
    }
}
