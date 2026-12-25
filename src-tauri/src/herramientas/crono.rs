//! Cronómetro por tramos encima del juego. Una tecla global empieza y marca cada tramo; con
//! Mayús deshace el último y con Ctrl vuelve a cero. No le manda nada al juego: solo mira si
//! la tecla está pisada.

use serde::Serialize;
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

#[derive(Default)]
struct Crono {
    tramos: Vec<String>,
    /// Tiempo acumulado (ms) al terminar cada tramo de la mejor carrera guardada.
    mejor: Vec<u64>,
    tiempos: Vec<u64>,
    inicio: Option<Instant>,
}

#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Vista {
    corre: bool,
    listo: bool,
    ms: u64,
    tiempos: Vec<u64>,
}

static CRONO: Mutex<Option<Crono>> = Mutex::new(None);
/// Cambia con cada «abrir» o «cerrar»: el hilo de la vez anterior ve que ya no es el suyo y acaba.
static TURNO: AtomicU64 = AtomicU64::new(0);

#[cfg_attr(not(windows), allow(dead_code))]
pub fn abierto() -> bool {
    CRONO.try_lock().map_or(true, |c| c.is_some())
}

impl Crono {
    fn listo(&self) -> bool {
        !self.tramos.is_empty() && self.tiempos.len() >= self.tramos.len()
    }
    fn ms(&self) -> u64 {
        if self.listo() { self.tiempos.last().copied().unwrap_or(0) } else { self.inicio.map_or(0, |i| i.elapsed().as_millis() as u64) }
    }
    fn vista(&self) -> Vista {
        Vista { corre: self.inicio.is_some() && !self.listo(), listo: self.listo(), ms: self.ms(), tiempos: self.tiempos.clone() }
    }
    fn hacer(&mut self, que: &str) {
        match que {
            "siguiente" if self.inicio.is_none() => self.inicio = Some(Instant::now()),
            "siguiente" if !self.listo() => self.tiempos.push(self.ms()),
            // Tras el último tramo el reloj sigue por dentro: deshacer lo retoma sin perder tiempo.
            "deshacer" => {
                self.tiempos.pop();
            }
            "reiniciar" => {
                self.inicio = None;
                self.tiempos.clear();
            }
            _ => {}
        }
    }
    /// Lo que se lee encima del juego: etiqueta, valor y si va perdiendo contra la mejor carrera.
    fn texto(&self) -> (String, String, bool) {
        let n = self.tiempos.len();
        let i = n.min(self.tramos.len().saturating_sub(1));
        let etiqueta = if self.listo() { "FIN".into() } else { format!("{}/{} {}", i + 1, self.tramos.len(), self.tramos.get(i).cloned().unwrap_or_default()) };
        // La diferencia es la del último tramo cerrado: la del tramo en curso todavía no se sabe.
        let dif = n.checked_sub(1).and_then(|k| Some(self.tiempos[k] as i64 - *self.mejor.get(k)? as i64));
        let valor = match dif {
            Some(d) => format!("{} ({}{})", reloj(self.ms()), if d <= 0 { "-" } else { "+" }, reloj(d.unsigned_abs())),
            None => reloj(self.ms()),
        };
        (etiqueta, valor, dif.is_some_and(|d| d > 0))
    }
}

fn reloj(ms: u64) -> String {
    let s = ms / 1000;
    if s >= 3600 { format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) } else { format!("{}:{:02}", s / 60, s % 60) }
}

fn pintar(app: &AppHandle) {
    let Some((v, t)) = CRONO.lock().ok().and_then(|c| c.as_ref().map(|c| (c.vista(), c.texto()))) else { return };
    crate::monitor::encima("crono", &t.0, &t.1, t.2, None);
    let _ = app.emit("crono", v);
}

/// Prepara el cronómetro. `tecla` es F1–F12 (1–12); 0 = solo con los botones de REX.
#[tauri::command]
pub fn crono_abrir(app: AppHandle, tramos: Vec<String>, mejor: Vec<u64>, tecla: u8) -> Result<(), String> {
    if tramos.is_empty() || tramos.len() > 50 || tecla > 12 {
        return Err("El cronómetro necesita entre 1 y 50 tramos".into());
    }
    *CRONO.lock().map_err(|e| e.to_string())? = Some(Crono { tramos, mejor, ..Default::default() });
    crate::monitor::arrancar(&app);
    let turno = TURNO.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        let (mut antes, mut pintado) = (true, Instant::now() - Duration::from_secs(1));
        while TURNO.load(Ordering::SeqCst) == turno {
            let (pisada, mayus, ctrl) = teclas(tecla);
            if pisada && !antes {
                if let Ok(mut c) = CRONO.lock() {
                    if let Some(c) = c.as_mut() {
                        c.hacer(if ctrl { "reiniciar" } else if mayus { "deshacer" } else { "siguiente" });
                    }
                }
                pintar(&app);
            } else if pintado.elapsed() >= Duration::from_millis(250) {
                pintado = Instant::now();
                pintar(&app);
            }
            antes = pisada;
            std::thread::sleep(Duration::from_millis(15));
        }
    });
    Ok(())
}

#[tauri::command]
pub fn crono_accion(app: AppHandle, accion: String) {
    if let Ok(mut c) = CRONO.lock() {
        if let Some(c) = c.as_mut() {
            c.hacer(&accion);
        }
    }
    pintar(&app);
}

#[tauri::command]
pub fn crono_cerrar() {
    TURNO.fetch_add(1, Ordering::SeqCst);
    if let Ok(mut c) = CRONO.lock() {
        *c = None;
    }
    crate::monitor::sin_encima("crono");
}

#[cfg(windows)]
fn teclas(f: u8) -> (bool, bool, bool) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_CONTROL, VK_F1, VK_SHIFT};
    let p = |k: u16| unsafe { GetAsyncKeyState(k as i32) } < 0;
    if f == 0 { (false, false, false) } else { (p(VK_F1 + f as u16 - 1), p(VK_SHIFT), p(VK_CONTROL)) }
}

#[cfg(not(windows))]
fn teclas(_: u8) -> (bool, bool, bool) {
    (false, false, false)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn tramos_deshacer_y_diferencia() {
        let mut c = Crono { tramos: vec!["Bosque".into(), "Jefe".into()], mejor: vec![0, 0], ..Default::default() };
        assert_eq!(c.texto(), ("1/2 Bosque".into(), "0:00".into(), false));
        c.hacer("siguiente");
        c.inicio = Some(Instant::now() - Duration::from_secs(65));
        c.hacer("siguiente");
        assert_eq!(c.texto(), ("2/2 Jefe".into(), "1:05 (+1:05)".into(), true));
        c.hacer("deshacer");
        assert!(c.vista().corre && c.tiempos.is_empty());
        c.hacer("siguiente");
        c.hacer("siguiente");
        assert!(c.listo() && !c.vista().corre);
        c.hacer("siguiente"); // ya terminó: no agrega más
        assert_eq!(c.tiempos.len(), 2);
        c.hacer("reiniciar");
        assert_eq!(c.vista(), Vista { corre: false, listo: false, ms: 0, tiempos: vec![] });
        assert_eq!(reloj(3_725_000), "1:02:05");
    }
}
