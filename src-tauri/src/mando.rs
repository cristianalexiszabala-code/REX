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
//! Las dos cruces del celular: la de movimiento llega en lx/ly (joystick, WASD o flechas según el
//! modo) y la normal en los bits 0x1-0x8 (cruceta o flechas). El modo se recuerda por juego
//! (mando_juegos.json) y cambia sin cortar la sesión (mando_modo).
//!
//! Firmado: CAZU

// Las teclas solo se mandan en Windows; las pruebas sí las usan en Linux.
#![cfg_attr(not(windows), allow(dead_code))]

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeSet, HashMap};
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

static PERMITIDO: AtomicBool = AtomicBool::new(false);
static SESION: Mutex<Option<Arc<Sesion>>> = Mutex::new(None);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modo {
    Xbox,
    Teclado,
    Wasd,
}

impl Modo {
    pub fn de(s: &str) -> Option<Modo> {
        match s {
            "xbox" => Some(Modo::Xbox),
            "teclado" => Some(Modo::Teclado),
            "wasd" => Some(Modo::Wasd),
            _ => None,
        }
    }
    pub fn nombre(self) -> &'static str {
        match self {
            Modo::Xbox => "xbox",
            Modo::Teclado => "teclado",
            Modo::Wasd => "wasd",
        }
    }
    /// «¿No camina?»: xbox → wasd → teclado → xbox (sin ViGEm se salta xbox).
    pub fn siguiente(self, vigem: bool) -> Modo {
        match self {
            Modo::Xbox => Modo::Wasd,
            Modo::Wasd => Modo::Teclado,
            Modo::Teclado if vigem => Modo::Xbox,
            Modo::Teclado => Modo::Wasd,
        }
    }
    /// Sin ViGEm no hay mando Xbox: queda el teclado.
    fn posible(self, vigem: bool) -> Modo {
        if self == Modo::Xbox && !vigem { Modo::Teclado } else { self }
    }
}

/// Qué modo toca para el juego de delante: lo guardado, si es un RPG de teclado, o lo pedido al abrir.
pub fn escoger(guardado: Option<Modo>, motor: Option<&str>, pedido: Option<Modo>, vigem: bool) -> Modo {
    let rpg = motor.is_some_and(|m| m.starts_with("rpgmaker") || m.starts_with("wolf"));
    guardado.or(rpg.then_some(Modo::Teclado)).or(pedido).unwrap_or(Modo::Xbox).posible(vigem)
}

/// El programa que está delante en el PC.
#[derive(Clone)]
struct Juego {
    /// Ruta del .exe en minúsculas: la clave en mando_juegos.json.
    clave: String,
    nombre: String,
}

/// Lo que comparten la sesión, el que mira la ventana de delante y `mando_modo`.
struct Sesion {
    parar: AtomicBool,
    ahora: Mutex<(Modo, Option<Juego>)>,
    archivo: Option<PathBuf>,
}

fn guardados(f: &Option<PathBuf>) -> HashMap<String, String> {
    f.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn recordar(f: &Option<PathBuf>, clave: &str, m: Modo) {
    let Some(ruta) = f else { return };
    let mut todo = guardados(f);
    todo.insert(clave.to_string(), m.nombre().to_string());
    if let Some(d) = ruta.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(ruta, serde_json::to_string_pretty(&todo).unwrap_or_default());
}

/// Mira qué hay delante y pone su modo. Solo actúa cuando cambia, para no pisar lo elegido a mano.
#[derive(Default)]
struct Vigia {
    pid: u32,
    clave: Option<String>,
    motores: HashMap<String, Option<&'static str>>,
}

impl Vigia {
    fn mirar(&mut self, s: &Sesion, pedido: Option<Modo>) {
        let pid = delante::pid();
        if pid == self.pid {
            return;
        }
        self.pid = pid;
        // REX, el escritorio, Sunshine o lo que no se puede leer: se queda el modo que estaba.
        let Some(exe) = delante::exe(pid).filter(|e| !ignorado(pid, e)) else {
            self.clave = None;
            s.ahora.lock().unwrap().1 = None;
            return;
        };
        let clave = exe.to_string_lossy().to_lowercase();
        if self.clave.as_ref() == Some(&clave) {
            return;
        }
        let motor = *self
            .motores
            .entry(clave.clone())
            .or_insert_with(|| {
                let d = exe.parent()?;
                // Wolf no está en intercambio (no se pasa al celular), pero también se juega con flechas.
                crate::intercambio::motor(d).map(|m| m.0).or_else(|| crate::traduccion::wolf::detectar(d).map(|_| "wolf"))
            });
        let guardado = guardados(&s.archivo).get(&clave).and_then(|m| Modo::de(m));
        let modo = escoger(guardado, motor, pedido, crate::streaming::hay_vigem());
        let nombre = exe.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.clave = Some(clave.clone());
        *s.ahora.lock().unwrap() = (modo, Some(Juego { clave, nombre }));
    }
}

fn ignorado(pid: u32, exe: &Path) -> bool {
    let n = exe.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    pid == std::process::id() || n == "explorer.exe" || n == "rex-fondo.exe" || n.starts_with("sunshine")
}

#[cfg(windows)]
pub(crate) mod delante {
    use std::path::PathBuf;
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    pub fn pid() -> u32 {
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
        pid
    }

    pub fn exe(pid: u32) -> Option<PathBuf> {
        unsafe {
            let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return None;
            }
            let mut b = [0u16; 1024];
            let mut n = b.len() as u32;
            let ok = QueryFullProcessImageNameW(h, 0, b.as_mut_ptr(), &mut n);
            CloseHandle(h);
            (ok != 0).then(|| PathBuf::from(String::from_utf16_lossy(&b[..n as usize])))
        }
    }
}

#[cfg(not(windows))]
pub(crate) mod delante {
    pub fn pid() -> u32 {
        0
    }
    pub fn exe(_pid: u32) -> Option<std::path::PathBuf> {
        None
    }
}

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
            h.parar.store(true, Ordering::SeqCst);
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
pub fn abrir(ip: IpAddr, v: &Value, datos: Option<PathBuf>) -> Result<Value, String> {
    use base64::Engine;
    if !PERMITIDO.load(Ordering::SeqCst) {
        return Err("En REX del PC, panel Teléfono, enciende «Dejar que el celular mande botones».".into());
    }
    if let Some(vieja) = SESION.lock().unwrap().take() {
        vieja.parar.store(true, Ordering::SeqCst);
    }
    let mut clave = [0u8; 32];
    getrandom::getrandom(&mut clave).map_err(|e| e.to_string())?;
    let pedida = v["salida"].as_str().unwrap_or("").to_string();
    let sock = std::net::UdpSocket::bind(("0.0.0.0", 0)).map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(SOLTAR_TRAS)).map_err(|e| e.to_string())?;
    let puerto = sock.local_addr().map_err(|e| e.to_string())?.port();
    let pedido = Modo::de(&pedida);
    let sesion = Arc::new(Sesion {
        parar: AtomicBool::new(false),
        ahora: Mutex::new((pedido.unwrap_or(Modo::Xbox), None)),
        archivo: datos.map(|d| d.join("mando_juegos.json")),
    });
    let s2 = sesion.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    // Hilo propio: el mando virtual se crea y se usa siempre en el mismo hilo.
    std::thread::spawn(move || {
        let mut vigia = Vigia::default();
        vigia.mirar(&s2, pedido);
        let inicial = s2.ahora.lock().unwrap().0;
        let mut salida = match salida::Salida::nueva(inicial) {
            Ok(s) => {
                s2.ahora.lock().unwrap().0 = s.modo();
                let _ = tx.send(Ok(s.modo().nombre()));
                s
            }
            Err(e) => {
                let _ = tx.send(Err(e));
                return;
            }
        };
        // La ventana de delante se mira en otro hilo: nunca frena el envío del mando.
        let s3 = s2.clone();
        std::thread::spawn(move || {
            while !s3.parar.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(500));
                vigia.mirar(&s3, pedido);
            }
        });
        let mut buf = [0u8; 64];
        let mut ultima = 0u32;
        let mut actual = Estado::default();
        let mut sin_senal = Duration::ZERO;
        while !s2.parar.load(Ordering::SeqCst) {
            let quiere = s2.ahora.lock().unwrap().0;
            if quiere != salida.modo() {
                // Suelta todo lo del modo anterior y sigue con lo que el dedo tenga puesto.
                let quedo = salida.cambiar(quiere);
                if quedo != quiere {
                    s2.ahora.lock().unwrap().0 = quedo;
                }
                salida.poner(&actual);
            }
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
        s2.parar.store(true, Ordering::SeqCst);
    });
    let nombre = rx.recv_timeout(Duration::from_secs(5)).map_err(|_| "El mando virtual no respondió".to_string())??;
    *SESION.lock().unwrap() = Some(sesion);
    Ok(json!({ "puerto": puerto, "clave": base64::engine::general_purpose::STANDARD.encode(clave), "salida": nombre }))
}

/// Corta la sesión del mando (el celular cerró los controles).
pub fn cerrar() -> Value {
    if let Some(h) = SESION.lock().unwrap().take() {
        h.parar.store(true, Ordering::SeqCst);
    }
    json!(true)
}

/// `mando_modo`: `{}` consulta; `{"modo": "xbox" | "teclado" | "wasd" | "siguiente"}` lo cambia
/// y lo recuerda para el juego de delante. Respuesta: { modo, juego }.
pub fn modo(v: &Value) -> Result<Value, String> {
    if !PERMITIDO.load(Ordering::SeqCst) {
        return Err("En REX del PC, panel Teléfono, enciende «Dejar que el celular mande botones».".into());
    }
    let s = SESION.lock().unwrap().clone().filter(|s| !s.parar.load(Ordering::SeqCst)).ok_or("El mando no está conectado al PC. Toca «Reconectar».")?;
    cambiar_modo(&s, v, crate::streaming::hay_vigem())
}

fn cambiar_modo(s: &Sesion, v: &Value, vigem: bool) -> Result<Value, String> {
    let mut ahora = s.ahora.lock().unwrap();
    if let Some(pedido) = v.get("modo") {
        let m = match pedido.as_str() {
            Some("siguiente") => ahora.0.siguiente(vigem),
            otro => otro.and_then(Modo::de).ok_or("Modo de mando desconocido")?.posible(vigem),
        };
        ahora.0 = m;
        if let Some(j) = &ahora.1 {
            recordar(&s.archivo, &j.clave, m);
        }
    }
    Ok(json!({ "modo": ahora.0.nombre(), "juego": ahora.1.as_ref().map(|j| j.nombre.as_str()) }))
}

type Tecla = (u16, bool); // (código de tecla, extendida)

/// Arriba, abajo, izquierda, derecha.
const CURSOR: [Tecla; 4] = [(0x48, true), (0x50, true), (0x4B, true), (0x4D, true)];
const LETRAS: [Tecla; 4] = [(0x11, false), (0x1F, false), (0x1E, false), (0x20, false)];

/// El joystick como cruz: 8 sectores de 45°, con zona muerta. Devuelve los bits 0x1-0x8.
pub fn direccion(x: i16, y: i16) -> u16 {
    let (x, y) = (x as f64, y as f64);
    if x.hypot(y) < 9000.0 {
        return 0;
    }
    let s = (y.atan2(x) / std::f64::consts::FRAC_PI_4).round() as i32;
    // 0 = derecha, 2 = arriba (ly positivo = arriba), ±4 = izquierda, -2 = abajo.
    match s.rem_euclid(8) {
        0 => 0x8,
        1 => 0x9,
        2 => 0x1,
        3 => 0x5,
        4 => 0x4,
        5 => 0x6,
        6 => 0x2,
        _ => 0xA,
    }
}

/// Teclas que deben estar abajo. La cruz de movimiento (lx/ly) va en flechas o WASD; la normal
/// (bits) siempre en flechas. Si las dos piden la misma, es una sola pulsación.
pub fn teclas(modo: Modo, e: &Estado) -> BTreeSet<Tecla> {
    let (botones, mueve) = match modo {
        Modo::Xbox => return BTreeSet::new(),
        Modo::Teclado => (FLECHAS, CURSOR),
        Modo::Wasd => (WASD, LETRAS),
    };
    let camina = direccion(e.lx, e.ly);
    let cursor = (0..4).filter(|i| e.botones & (1 << i) != 0).map(|i| CURSOR[i]);
    let paso = (0..4).filter(|i| camina & (1 << i) != 0).map(|i| mueve[i]);
    let resto = botones.iter().filter(|b| e.botones & b.0 != 0).map(|b| (b.1, b.2));
    cursor.chain(paso).chain(resto).collect()
}

/// (bit de XInput, código de tecla, extendida). Para RPG Maker: Z aceptar, X cancelar/menú,
/// Shift correr, Re/Av Pág cambiar de página (no hacen caminar, como sí haría W), Esc, Enter.
const FLECHAS: &[(u16, u16, bool)] = &[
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

const WASD: &[(u16, u16, bool)] = &[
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
    use super::{teclas, Estado, Modo, Tecla};
    use std::collections::BTreeSet;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
    };

    type Mando = vigem_client::Xbox360Wired<vigem_client::Client>;

    fn enchufar() -> Option<Mando> {
        let c = vigem_client::Client::connect().ok()?;
        let mut x = vigem_client::Xbox360Wired::new(c, vigem_client::TargetId::XBOX360_WIRED);
        (x.plugin().is_ok() && x.wait_ready().is_ok()).then_some(x)
    }

    fn pulsar(t: Tecla, abajo: bool) -> INPUT {
        let mut f = KEYEVENTF_SCANCODE;
        if t.1 { f |= KEYEVENTF_EXTENDEDKEY }
        if !abajo { f |= KEYEVENTF_KEYUP }
        INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: 0, wScan: t.0, dwFlags: f, time: 0, dwExtraInfo: 0 } } }
    }

    pub struct Salida {
        modo: Modo,
        /// Se enchufa la primera vez que hace falta y se queda (en cero) al pasar a teclado.
        xbox: Option<Mando>,
        pulsadas: BTreeSet<Tecla>,
    }

    impl Salida {
        pub fn nueva(modo: Modo) -> Result<Self, String> {
            let mut s = Salida { modo: Modo::Teclado, xbox: None, pulsadas: BTreeSet::new() };
            s.cambiar(modo);
            Ok(s)
        }

        pub fn modo(&self) -> Modo {
            self.modo
        }

        /// Suelta todo lo del modo anterior. Devuelve el que quedó (teclado si no hay mando virtual).
        pub fn cambiar(&mut self, modo: Modo) -> Modo {
            self.poner(&Estado::default());
            if modo == Modo::Xbox && self.xbox.is_none() {
                self.xbox = enchufar();
            }
            self.modo = if modo == Modo::Xbox && self.xbox.is_none() { Modo::Teclado } else { modo };
            self.modo
        }

        pub fn poner(&mut self, e: &Estado) {
            if self.modo == Modo::Xbox {
                if let Some(x) = &mut self.xbox {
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
                return;
            }
            let ahora = teclas(self.modo, e);
            let ev: Vec<INPUT> = self.pulsadas.difference(&ahora).map(|&t| pulsar(t, false))
                .chain(ahora.difference(&self.pulsadas).map(|&t| pulsar(t, true)))
                .collect();
            if !ev.is_empty() {
                unsafe { SendInput(ev.len() as u32, ev.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
            }
            self.pulsadas = ahora;
        }
    }
}

#[cfg(not(windows))]
mod salida {
    use super::{Estado, Modo};
    pub struct Salida;
    impl Salida {
        pub fn nueva(_modo: Modo) -> Result<Self, String> {
            Err("El mando del celular por ahora solo funciona con REX en Windows.".into())
        }
        pub fn modo(&self) -> Modo {
            Modo::Teclado
        }
        pub fn cambiar(&mut self, modo: Modo) -> Modo {
            modo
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
        assert!(FLECHAS.iter().chain(WASD).all(|b| b.0 > 0xF), "las cruces no van en la tabla de botones");
        for t in [FLECHAS, WASD] {
            for (i, x) in t.iter().enumerate() {
                assert!(t[i + 1..].iter().all(|y| (y.1, y.2) != (x.1, x.2) && y.0 != x.0), "repetida {:#x}", x.1);
            }
            assert_eq!(t.len(), 10);
        }
    }

    fn estado(botones: u16, lx: i16, ly: i16) -> Estado {
        Estado { botones, lx, ly, ..Default::default() }
    }
    fn son(m: Modo, e: Estado, t: &[Tecla]) -> bool {
        teclas(m, &e) == t.iter().copied().collect()
    }

    #[test]
    fn las_dos_cruces_por_modo() {
        let [arr, aba, izq, der] = CURSOR;
        let [w, _s, _a, d] = LETRAS;
        // Movimiento a la derecha y cruz normal arriba, a la vez.
        let e = estado(0x0001, 32767, 0);
        assert!(son(Modo::Teclado, e, &[arr, der]));
        assert!(son(Modo::Wasd, e, &[d, arr]));
        assert!(son(Modo::Xbox, e, &[]));
        // Las dos piden lo mismo: una sola; sigue abajo mientras la pida una.
        assert!(son(Modo::Teclado, estado(0x0008, 32767, 0), &[der]));
        assert!(son(Modo::Teclado, estado(0x0008, 0, 0), &[der]));
        assert!(son(Modo::Teclado, estado(0, 32767, 0), &[der]));
        assert!(son(Modo::Teclado, estado(0, 0, 0), &[]));
        assert!(son(Modo::Wasd, estado(0x0006, 0, 32767), &[w, aba, izq]));
        assert!(son(Modo::Wasd, estado(0x1000, 0, 0), &[(0x39, false)]));
    }

    #[test]
    fn joystick_por_angulo() {
        for (x, y, b) in [(8999, 0, 0), (9000, 0, 0x8), (0, 9000, 0x1), (0, -20000, 0x2), (-20000, 0, 0x4), (23170, 23170, 0x9),
            (-23170, 23170, 0x5), (-23170, -23170, 0x6), (23170, -23170, 0xA), (-32768, -1, 0x4), (30000, 10000, 0x8), (30000, 14000, 0x9)] {
            assert_eq!(direccion(x, y), b, "{x},{y}");
        }
    }

    #[test]
    fn modo_del_juego_y_siguiente() {
        use Modo::*;
        assert_eq!(escoger(Some(Wasd), Some("rpgmaker-mv"), Some(Xbox), true), Wasd);
        assert_eq!(escoger(None, Some("rpgmaker-vxace"), None, true), Teclado);
        assert_eq!(escoger(None, Some("renpy"), Some(Wasd), true), Wasd);
        assert_eq!(escoger(None, None, None, true), Xbox);
        assert_eq!(escoger(None, None, None, false), Teclado);
        assert_eq!(escoger(Some(Xbox), None, None, false), Teclado);
        assert_eq!([Xbox.siguiente(true), Wasd.siguiente(true), Teclado.siguiente(true)], [Wasd, Teclado, Xbox]);
        assert_eq!([Wasd.siguiente(false), Teclado.siguiente(false)], [Teclado, Wasd]);
    }

    #[test]
    fn mando_modo_cambia_y_recuerda_por_juego() {
        let f = std::env::temp_dir().join(format!("rex_mando_{}.json", std::process::id()));
        let _ = std::fs::remove_file(&f);
        let juego = Juego { clave: "c:\\j\\game.exe".into(), nombre: "Game.exe".into() };
        let s = Sesion { parar: AtomicBool::new(false), ahora: Mutex::new((Modo::Xbox, Some(juego))), archivo: Some(f.clone()) };
        assert_eq!(cambiar_modo(&s, &json!({}), true).unwrap(), json!({ "modo": "xbox", "juego": "Game.exe" }));
        assert!(guardados(&s.archivo).is_empty(), "consultar no guarda");
        assert_eq!(cambiar_modo(&s, &json!({ "modo": "siguiente" }), true).unwrap()["modo"], "wasd");
        assert_eq!(guardados(&s.archivo)["c:\\j\\game.exe"], "wasd");
        assert_eq!(cambiar_modo(&s, &json!({ "modo": "xbox" }), false).unwrap()["modo"], "teclado");
        assert!(cambiar_modo(&s, &json!({ "modo": "raton" }), true).is_err());
        assert!(cambiar_modo(&s, &json!({ "modo": 3 }), true).is_err());
        s.ahora.lock().unwrap().1 = None;
        assert_eq!(cambiar_modo(&s, &json!({ "modo": "wasd" }), true).unwrap(), json!({ "modo": "wasd", "juego": null }));
        let _ = std::fs::remove_file(&f);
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
