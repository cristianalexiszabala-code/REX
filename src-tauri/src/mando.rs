// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Mando del celular encima de Moonlight (v0.38.3).
//!
//! El celular pide `mando_abrir` por el puente (con su llave) y recibe un puerto UDP y una
//! clave de sesión. Luego manda el ESTADO COMPLETO del mando ~120 veces por segundo:
//! si se pierde un paquete no pasa nada (llega el siguiente) y si deja de llegar señal
//! 250 ms el PC suelta todos los botones: así nada se queda pegado.
//!
//! Paquete (28 bytes, little endian):
//!   0..4  "RXM1"
//!   4..8  secuencia u32 (siempre sube; los viejos se ignoran)
//!   8..10 botones u16 (bits de XInput: arriba 0x1, abajo 0x2, izq 0x4, der 0x8, start 0x10,
//!         back 0x20, L3 0x40, R3 0x80, LB 0x100, RB 0x200, guía 0x400, A 0x1000, B 0x2000,
//!         X 0x4000, Y 0x8000)
//!   10..18 lx, ly, rx, ry i16 (ly positivo = arriba, como XInput)
//!   18..20 lt, rt u8
//!   20..28 sello = primeros 8 bytes de SHA-256(clave ‖ bytes 0..20)
//!
//! Salida: mando de Xbox virtual (ViGEmBus, si está), teclado con flechas (Z, X, Shift, Re/Av Pág;
//! lo que entienden RPG Maker, Ren'Py, Wolf, Tyrano) o teclado WASD (juegos de PC que caminan
//! con WASD). Solo si en el PC está encendido «Dejar que el celular mande botones» (apagado por defecto).
//!
//! Firmado: CAZU

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::net::IpAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

static PERMITIDO: AtomicBool = AtomicBool::new(false);
static SESION: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

const SOLTAR_TRAS: Duration = Duration::from_millis(250);
const CERRAR_TRAS: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Default, PartialEq)]
pub struct Estado {
    pub botones: u16,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
    pub lt: u8,
    pub rt: u8,
}

/// Archivo que recuerda la casilla (v0.41: antes solo la recordaba la página y a veces
/// el PC decía que estaba apagada aunque se viera marcada).
fn archivo(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    use tauri::Manager;
    app.path().app_data_dir().ok().map(|d| d.join("mando_celular.txt"))
}

/// Al abrir REX: vuelve a poner la casilla como estaba.
pub fn cargar(app: &tauri::AppHandle) {
    let si = archivo(app).and_then(|f| std::fs::read_to_string(f).ok()).is_some_and(|t| t.trim() == "1");
    PERMITIDO.store(si, Ordering::SeqCst);
}

/// Lo enciende o apaga el PC (panel Teléfono). Al apagar se corta la sesión abierta.
#[tauri::command]
pub fn mando_permitir(app: tauri::AppHandle, si: bool) {
    PERMITIDO.store(si, Ordering::SeqCst);
    if let Some(f) = archivo(&app) {
        let _ = std::fs::create_dir_all(f.parent().unwrap_or(&f));
        let _ = std::fs::write(f, if si { "1" } else { "0" });
    }
    if !si {
        if let Some(h) = SESION.lock().unwrap().take() {
            h.store(true, Ordering::SeqCst);
        }
    }
}

#[tauri::command]
pub fn mando_permitido() -> bool {
    PERMITIDO.load(Ordering::SeqCst)
}

/// Sello del paquete.
pub fn sello(clave: &[u8], datos: &[u8]) -> [u8; 8] {
    let mut h = Sha256::new();
    h.update(clave);
    h.update(datos);
    let d = h.finalize();
    let mut s = [0u8; 8];
    s.copy_from_slice(&d[..8]);
    s
}

/// Lee un paquete. None si es de otro, está mal sellado o es viejo.
pub fn leer(p: &[u8], clave: &[u8], ultima: u32) -> Option<(u32, Estado)> {
    if p.len() != 28 || &p[..4] != b"RXM1" || sello(clave, &p[..20]) != p[20..28] {
        return None;
    }
    let u16_ = |i: usize| u16::from_le_bytes([p[i], p[i + 1]]);
    let i16_ = |i: usize| i16::from_le_bytes([p[i], p[i + 1]]);
    let seq = u32::from_le_bytes([p[4], p[5], p[6], p[7]]);
    if seq <= ultima {
        return None;
    }
    Some((seq, Estado { botones: u16_(8), lx: i16_(10), ly: i16_(12), rx: i16_(14), ry: i16_(16), lt: p[18], rt: p[19] }))
}

/// `mando_abrir` (desde puente_rex). `ip` la pone el puente, no el celular.
/// Respuesta: { puerto, clave (base64), salida: "xbox" | "teclado" | "wasd" }.
pub fn abrir(ip: IpAddr, v: &Value) -> Result<Value, String> {
    use base64::Engine;
    if !PERMITIDO.load(Ordering::SeqCst) {
        return Err("En REX del PC, panel Teléfono, enciende «Dejar que el celular mande botones».".into());
    }
    if let Some(vieja) = SESION.lock().unwrap().take() {
        vieja.store(true, Ordering::SeqCst);
    }
    let mut clave = [0u8; 32];
    getrandom::getrandom(&mut clave).map_err(|e| e.to_string())?;
    let pedida = v["salida"].as_str().unwrap_or("").to_string();
    let sock = std::net::UdpSocket::bind(("0.0.0.0", 0)).map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(SOLTAR_TRAS)).map_err(|e| e.to_string())?;
    let puerto = sock.local_addr().map_err(|e| e.to_string())?.port();
    let parar = Arc::new(AtomicBool::new(false));
    let p2 = parar.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    // Hilo propio: el mando virtual se crea y se usa siempre en el mismo hilo.
    std::thread::spawn(move || {
        let mut salida = match salida::Salida::nueva(&pedida) {
            Ok(s) => {
                let _ = tx.send(Ok(s.nombre()));
                s
            }
            Err(e) => {
                let _ = tx.send(Err(e));
                return;
            }
        };
        let mut buf = [0u8; 64];
        let mut ultima = 0u32;
        let mut actual = Estado::default();
        let mut sin_senal = Duration::ZERO;
        while !p2.load(Ordering::SeqCst) {
            match sock.recv_from(&mut buf) {
                Ok((n, de)) if de.ip() == ip => {
                    if let Some((seq, e)) = leer(&buf[..n], &clave, ultima) {
                        ultima = seq;
                        sin_senal = Duration::ZERO;
                        if e != actual {
                            actual = e;
                            salida.poner(&actual);
                        }
                    }
                }
                Ok(_) => {}
                Err(_) => {
                    // Sin señal: soltar todo (una vez) y cerrar si sigue así mucho rato.
                    if actual != Estado::default() {
                        actual = Estado::default();
                        salida.poner(&actual);
                    }
                    sin_senal += SOLTAR_TRAS;
                    if sin_senal >= CERRAR_TRAS {
                        break;
                    }
                }
            }
        }
        salida.poner(&Estado::default());
    });
    let nombre = rx.recv_timeout(Duration::from_secs(5)).map_err(|_| "El mando virtual no respondió".to_string())??;
    *SESION.lock().unwrap() = Some(parar);
    Ok(json!({ "puerto": puerto, "clave": base64::engine::general_purpose::STANDARD.encode(clave), "salida": nombre }))
}

/// Corta la sesión del mando (el celular cerró los controles).
pub fn cerrar() -> Value {
    if let Some(h) = SESION.lock().unwrap().take() {
        h.store(true, Ordering::SeqCst);
    }
    json!(true)
}

/// (bit de XInput, código de tecla, extendida). Para RPG Maker: Z aceptar, X cancelar/menú,
/// Shift correr, Re/Av Pág cambiar de página (no hacen caminar, como sí haría W), Esc, Enter.
#[cfg_attr(not(windows), allow(dead_code))]
const FLECHAS: &[(u16, u16, bool)] = &[
    (0x0001, 0x48, true),  // ↑
    (0x0002, 0x50, true),  // ↓
    (0x0004, 0x4B, true),  // ←
    (0x0008, 0x4D, true),  // →
    (0x1000, 0x2C, false), // A → Z
    (0x2000, 0x2D, false), // B → X
    (0x4000, 0x2A, false), // X → Shift
    (0x8000, 0x1C, false), // Y → Enter
    (0x0100, 0x49, true),  // LB → Re Pág
    (0x0200, 0x51, true),  // RB → Av Pág
    (0x0010, 0x01, false), // Start → Esc
    (0x0020, 0x0F, false), // Back → Tab
    (0x0040, 0x2F, false), // L3 → V
    (0x0080, 0x39, false), // R3 → Espacio
];

#[cfg_attr(not(windows), allow(dead_code))]
const WASD: &[(u16, u16, bool)] = &[
    (0x0001, 0x11, false), // ↑ → W
    (0x0002, 0x1F, false), // ↓ → S
    (0x0004, 0x1E, false), // ← → A
    (0x0008, 0x20, false), // → → D
    (0x1000, 0x39, false), // A → Espacio
    (0x2000, 0x1D, false), // B → Ctrl
    (0x4000, 0x12, false), // X → E
    (0x8000, 0x1C, false), // Y → Enter
    (0x0100, 0x10, false), // LB → Q
    (0x0200, 0x13, false), // RB → R
    (0x0010, 0x01, false), // Start → Esc
    (0x0020, 0x0F, false), // Back → Tab
    (0x0040, 0x2A, false), // L3 → Shift
    (0x0080, 0x21, false), // R3 → F
];

#[cfg(windows)]
mod salida {
    use super::{Estado, FLECHAS, WASD};
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    };

    pub enum Salida {
        Xbox(vigem_client::Xbox360Wired<vigem_client::Client>),
        /// (tabla de teclas, lo que está pulsado)
        Teclado(&'static [(u16, u16, bool)], u16),
    }

    impl Salida {
        pub fn nueva(pedida: &str) -> Result<Self, String> {
            if pedida != "teclado" && pedida != "wasd" {
                if let Ok(c) = vigem_client::Client::connect() {
                    let mut x = vigem_client::Xbox360Wired::new(c, vigem_client::TargetId::XBOX360_WIRED);
                    if x.plugin().is_ok() && x.wait_ready().is_ok() {
                        return Ok(Salida::Xbox(x));
                    }
                }
            }
            Ok(Salida::Teclado(if pedida == "wasd" { WASD } else { FLECHAS }, 0))
        }

        pub fn nombre(&self) -> &'static str {
            match self {
                Salida::Xbox(_) => "xbox",
                Salida::Teclado(t, _) if *t == WASD => "wasd",
                Salida::Teclado(..) => "teclado",
            }
        }

        pub fn poner(&mut self, e: &Estado) {
            match self {
                Salida::Xbox(x) => {
                    let _ = x.update(&vigem_client::XGamepad {
                        buttons: vigem_client::XButtons { raw: e.botones },
                        left_trigger: e.lt,
                        right_trigger: e.rt,
                        thumb_lx: e.lx,
                        thumb_ly: e.ly,
                        thumb_rx: e.rx,
                        thumb_ry: e.ry,
                    });
                }
                Salida::Teclado(tabla, antes) => {
                    // El joystick izquierdo también mueve (pasado la mitad).
                    let mut b = e.botones;
                    const M: i16 = 16_000;
                    if e.ly > M { b |= 0x0001 }
                    if e.ly < -M { b |= 0x0002 }
                    if e.lx < -M { b |= 0x0004 }
                    if e.lx > M { b |= 0x0008 }
                    let cambios = b ^ *antes;
                    let mut ev: Vec<INPUT> = vec![];
                    for &(bit, sc, ext) in tabla.iter() {
                        if cambios & bit != 0 {
                            let mut f = KEYEVENTF_SCANCODE;
                            if ext { f |= KEYEVENTF_EXTENDEDKEY }
                            if b & bit == 0 { f |= KEYEVENTF_KEYUP }
                            ev.push(INPUT {
                                r#type: INPUT_KEYBOARD,
                                Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: 0, wScan: sc, dwFlags: f, time: 0, dwExtraInfo: 0 } },
                            });
                        }
                    }
                    if !ev.is_empty() {
                        unsafe { SendInput(ev.len() as u32, ev.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
                    }
                    *antes = b;
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod salida {
    use super::Estado;
    pub struct Salida;
    impl Salida {
        pub fn nueva(_pedida: &str) -> Result<Self, String> {
            Err("El mando del celular por ahora solo funciona con REX en Windows.".into())
        }
        pub fn nombre(&self) -> &'static str {
            "ninguna"
        }
        pub fn poner(&mut self, _e: &Estado) {}
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn paquete(clave: &[u8], seq: u32, botones: u16, lx: i16) -> Vec<u8> {
        let mut p = b"RXM1".to_vec();
        p.extend(seq.to_le_bytes());
        p.extend(botones.to_le_bytes());
        p.extend(lx.to_le_bytes());
        p.extend([0u8; 8]);
        p.extend(sello(clave, &p));
        p
    }

    #[test]
    fn tablas_de_teclas() {
        let (w, a, s, d) = (0x11, 0x1E, 0x1F, 0x20);
        assert!(FLECHAS.iter().all(|&(_, sc, _)| ![w, a, s, d].contains(&sc)), "flechas no usa WASD");
        for t in [FLECHAS, WASD] {
            for (i, x) in t.iter().enumerate() {
                assert!(t[i + 1..].iter().all(|y| (y.1, y.2) != (x.1, x.2) && y.0 != x.0), "repetida {:#x}", x.1);
            }
            assert_eq!(t.len(), 14);
        }
    }

    #[test]
    fn lee_bien_y_rechaza_viejos_y_falsos() {
        let c = [7u8; 32];
        let p = paquete(&c, 5, 0x1000, -300);
        let (seq, e) = leer(&p, &c, 0).unwrap();
        assert_eq!((seq, e.botones, e.lx), (5, 0x1000, -300));
        assert!(leer(&p, &c, 5).is_none(), "repetido");
        assert!(leer(&p, &[8u8; 32], 0).is_none(), "otra clave");
        let mut malo = p.clone();
        malo[8] ^= 1;
        assert!(leer(&malo, &c, 0).is_none(), "cambiado");
    }
}
