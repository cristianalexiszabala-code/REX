//! Límite de tiempo y descansos: avisa encima del juego. Nunca cierra nada.
//! La interfaz manda la hora de parar (en ms) al abrir un juego; aquí solo se mira el reloj,
//! porque con REX minimizado los temporizadores de la ventana van a trompicones.

use serde::Deserialize;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};

const MIN: u64 = 60_000;

#[derive(Deserialize, Default, Clone, Debug)]
pub struct Limite {
    /// Cuándo parar (ms desde 1970). None = sin límite.
    pub hasta: Option<u64>,
    /// Cada cuántos minutos proponer un descanso. 0 = no.
    pub descanso: u64,
    /// Qué decir al llegar la hora (el turno de un maratón). None = lo de siempre.
    #[serde(default)]
    pub texto: Option<String>,
}

#[derive(Default)]
struct Estado {
    cfg: Limite,
    desde: u64,
    descansos: u64,
    aviso10: bool,
    /// Última vez que dijo «ya es hora».
    ultimo: u64,
}

static LIMITE: Mutex<Option<Estado>> = Mutex::new(None);

#[tauri::command]
pub fn limite_poner(cfg: Option<Limite>) {
    if let Ok(mut l) = LIMITE.lock() {
        *l = cfg.filter(|c| c.hasta.is_some() || c.descanso > 0).map(|cfg| Estado { cfg, desde: super::ahora_ms(), ..Default::default() });
    }
}

impl Estado {
    /// Qué decir en este momento: (tipo, texto).
    fn toca(&mut self, ahora: u64) -> Option<(&'static str, String)> {
        if let Some(h) = self.cfg.hasta {
            if ahora >= h {
                if ahora - self.ultimo >= 10 * MIN {
                    self.ultimo = ahora;
                    return Some(("hora", self.cfg.texto.clone().unwrap_or_else(|| "Ya es hora de parar. Guarda tu partida.".into())));
                }
                return None;
            }
            if h - ahora <= 10 * MIN && !self.aviso10 {
                self.aviso10 = true;
                let m = (h - ahora).div_ceil(MIN);
                return Some(("pronto", if m == 1 { "Te queda 1 minuto.".into() } else { format!("Te quedan {m} minutos.") }));
            }
        }
        let d = self.cfg.descanso * MIN;
        if d > 0 && ahora.saturating_sub(self.desde) / d > self.descansos {
            self.descansos = ahora.saturating_sub(self.desde) / d;
            return Some(("descanso", "Descansa cinco minutos: levántate y mira lejos.".into()));
        }
        None
    }
}

/// Lo llama el monitor en cada vuelta mientras hay un juego abierto.
pub fn tic(app: &AppHandle) {
    let Some((tipo, texto)) = LIMITE.lock().ok().and_then(|mut l| l.as_mut().and_then(|e| e.toca(super::ahora_ms()))) else { return };
    crate::monitor::encima("limite", "REX", &texto, tipo == "hora", Some(20));
    crate::webview_ram::despertar(app); // la notificación de Windows la saca la página
    let _ = app.emit("limite-aviso", serde_json::json!({ "tipo": tipo, "texto": texto }));
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn avisa_una_vez_cada_cosa() {
        let t0 = 1_000_000_000;
        let mut e = Estado { cfg: Limite { hasta: Some(t0 + 90 * MIN), descanso: 45, texto: None }, desde: t0, ..Default::default() };
        let mut dichos = Vec::new();
        for m in 0..=105 {
            if let Some((t, _)) = e.toca(t0 + m * MIN) {
                dichos.push((m, t));
            }
        }
        // El descanso de los 90 min no sale: a esa hora ya toca parar.
        assert_eq!(dichos, [(45, "descanso"), (80, "pronto"), (90, "hora"), (100, "hora")]);
    }
}
