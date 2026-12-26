//! FPS reales con PresentMon (Intel, MIT): lee su CSV por la salida estándar.
//! - FPS = cuadros que llegaron a la pantalla por segundo (como el contador de Steam).
//! - Generados = cuadros marcados por el driver/SDK como no del juego (AMD AFMF, Intel XeSS-FG).
//!   DLSS-FG y Lossless Scaling no se marcan: ahí los FPS ya incluyen los generados.
//! - PresentMon necesita administrador o estar en el grupo «Usuarios del registro de
//!   rendimiento» (SID S-1-5-32-559). Si no, `estado()` da `SinPermiso`.
//!
//! Coste: un proceso aparte (~10 MB), solo mientras el juego y el mini panel con FPS están abiertos.

use serde::Serialize;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

#[derive(Debug, Clone, Copy, Default, Serialize, PartialEq)]
pub struct Fps {
    /// Cuadros mostrados por segundo.
    pub fps: f32,
    /// De esos, cuántos por segundo fueron generados (frame generation). 0 = ninguno o no se sabe.
    pub generados: f32,
    /// Tiempo medio entre cuadros, en ms.
    pub ms: f32,
    /// «1 % bajo»: FPS del 1 % de cuadros más lentos de los últimos ~10 s.
    pub bajo1: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Estado {
    Apagado = 0,
    Midiendo = 1,
    SinPermiso = 2,
    Fallo = 3,
}

/// Cuenta cuadros a partir de las líneas del CSV. Separado del proceso para poder probarlo.
#[derive(Default)]
pub struct Contador {
    col_ms: Option<usize>,
    col_tipo: Option<usize>,
    cuadros: u32,
    n_gen: u32,
    suma_ms: f64,
    ultimos: Vec<f32>, // anillo de tiempos entre cuadros
    pos: usize,
}

const ANILLO: usize = 1200;

impl Contador {
    pub fn linea(&mut self, l: &str) {
        let campos: Vec<&str> = l.trim_end().split(',').collect();
        if self.col_ms.is_none() {
            // Cabecera: según la versión y opciones, la columna útil cambia de nombre.
            let busca = |n: &str| campos.iter().position(|c| *c == n);
            self.col_ms = busca("MsBetweenDisplayChange")
                .or_else(|| busca("DisplayedTime"))
                .or_else(|| busca("MsBetweenPresents"));
            self.col_tipo = busca("FrameType");
            return;
        }
        let Some(ms) = self
            .col_ms
            .and_then(|i| campos.get(i))
            .and_then(|v| v.parse::<f32>().ok())
        else {
            return;
        };
        if !(ms > 0.0 && ms < 5000.0) {
            return; // NA = no se mostró
        }
        self.cuadros += 1;
        self.suma_ms += ms as f64;
        if let Some(t) = self.col_tipo.and_then(|i| campos.get(i)) {
            let t = t.trim();
            if !t.is_empty() && t != "Application" && t != "NA" && t != "Unknown" {
                self.n_gen += 1;
            }
        }
        if self.ultimos.len() < ANILLO {
            self.ultimos.push(ms);
        } else {
            self.ultimos[self.pos] = ms;
            self.pos = (self.pos + 1) % ANILLO;
        }
    }

    /// Lo contado desde la última llamada, repartido en `seg` segundos.
    pub fn tomar(&mut self, seg: f32) -> Fps {
        let seg = seg.max(0.1);
        let mut r = Fps {
            fps: self.cuadros as f32 / seg,
            generados: self.n_gen as f32 / seg,
            ms: if self.cuadros > 0 {
                (self.suma_ms / self.cuadros as f64) as f32
            } else {
                0.0
            },
            bajo1: 0.0,
        };
        if self.ultimos.len() >= 50 {
            let mut v = self.ultimos.clone();
            let k = v.len() - 1 - v.len() / 100;
            let (_, p99, _) = v.select_nth_unstable_by(k, |a, b| a.total_cmp(b));
            r.bajo1 = 1000.0 / *p99;
        }
        self.cuadros = 0;
        self.n_gen = 0;
        self.suma_ms = 0.0;
        r
    }
}

/// Un PresentMon midiendo un proceso. Al soltarlo, se cierra.
pub struct Medidor {
    hijo: Child,
    pub pid: u32,
    contador: Arc<Mutex<Contador>>,
    estado: Arc<AtomicU8>,
    desde: Instant,
}

impl Medidor {
    pub fn arrancar(exe: &Path, pid: u32) -> Result<Self, String> {
        Self::arrancar_en(exe, pid, "REX_FPS")
    }

    /// Con otro nombre de sesión, dos medidores (el mini panel y el ayudante) no se cierran entre sí.
    pub fn arrancar_en(exe: &Path, pid: u32, sesion: &str) -> Result<Self, String> {
        let mut c = Command::new(exe);
        c.args(["--process_id", &pid.to_string()])
            .args([
                "--output_stdout",
                "--no_console_stats",
                "--stop_existing_session",
                "--terminate_on_proc_exit",
            ])
            .args([
                "--session_name",
                sesion,
                "--track_frame_type",
                "--no_track_input",
                "--no_track_gpu",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let mut hijo = c
            .spawn()
            .map_err(|e| format!("No pude abrir PresentMon: {e}"))?;
        let contador = Arc::new(Mutex::new(Contador::default()));
        let estado = Arc::new(AtomicU8::new(Estado::Midiendo as u8));
        if let Some(out) = hijo.stdout.take() {
            let c = contador.clone();
            std::thread::spawn(move || {
                for l in BufReader::new(out).lines().map_while(Result::ok) {
                    if let Ok(mut g) = c.lock() {
                        g.linea(&l);
                    }
                }
            });
        }
        if let Some(err) = hijo.stderr.take() {
            let e = estado.clone();
            std::thread::spawn(move || {
                for l in BufReader::new(err).lines().map_while(Result::ok) {
                    let l = l.to_lowercase();
                    if l.contains("performance log users")
                        || l.contains("elevated privilege")
                        || l.contains("access is denied")
                    {
                        e.store(Estado::SinPermiso as u8, Ordering::Relaxed);
                    } else if l.starts_with("error")
                        && e.load(Ordering::Relaxed) == Estado::Midiendo as u8
                    {
                        e.store(Estado::Fallo as u8, Ordering::Relaxed);
                    }
                }
            });
        }
        Ok(Self {
            hijo,
            pid,
            contador,
            estado,
            desde: Instant::now(),
        })
    }

    pub fn estado(&mut self) -> Estado {
        let e = self.estado.load(Ordering::Relaxed);
        if e == Estado::Midiendo as u8 && matches!(self.hijo.try_wait(), Ok(Some(_))) {
            return Estado::Apagado;
        }
        match e {
            2 => Estado::SinPermiso,
            3 => Estado::Fallo,
            _ => Estado::Midiendo,
        }
    }

    /// Olvida los cuadros de antes: lo siguiente se mide limpio (también el 1 % bajo).
    pub fn vaciar(&mut self) {
        self.desde = Instant::now();
        if let Ok(mut c) = self.contador.lock() {
            c.ultimos.clear();
            c.pos = 0;
            c.tomar(1.0);
        }
    }

    /// Pid del propio PresentMon (para medir lo que gasta).
    pub fn pid_hijo(&self) -> u32 {
        self.hijo.id()
    }

    pub fn tomar(&mut self) -> Fps {
        let seg = self.desde.elapsed().as_secs_f32();
        self.desde = Instant::now();
        self.contador
            .lock()
            .map(|mut c| c.tomar(seg))
            .unwrap_or_default()
    }
}

impl Drop for Medidor {
    fn drop(&mut self) {
        let _ = self.hijo.kill();
        let _ = self.hijo.wait();
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cuenta_mostrados_y_generados() {
        let mut c = Contador::default();
        c.linea("Application,ProcessID,FrameType,MsBetweenPresents,MsBetweenDisplayChange");
        for i in 0..120 {
            let tipo = if i % 2 == 0 {
                "Application"
            } else {
                "AMD AFMF"
            };
            c.linea(&format!("juego.exe,1,{tipo},8.3,8.33"));
        }
        c.linea("juego.exe,1,Application,8.3,NA"); // no se mostró
        let f = c.tomar(1.0);
        assert_eq!(f.fps, 120.0);
        assert_eq!(f.generados, 60.0);
        assert!((f.ms - 8.33).abs() < 0.01);
        assert!((f.bajo1 - 120.0).abs() < 1.0);
        assert_eq!(c.tomar(1.0).fps, 0.0);
    }

    #[test]
    fn sin_columna_de_tipo_no_inventa_generados() {
        let mut c = Contador::default();
        c.linea("Application,ProcessID,MsBetweenPresents");
        c.linea("juego.exe,1,16.6");
        let f = c.tomar(1.0);
        assert_eq!((f.fps, f.generados), (1.0, 0.0));
    }
}
