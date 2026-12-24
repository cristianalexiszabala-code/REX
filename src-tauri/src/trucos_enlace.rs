//! Une los dos menús de trucos: el de dentro del juego (modmenu.rs) y la ventana de REX (memoria).
//! Al pulsar la tecla, los dos preguntan primero con cuál trabajar: «En vivo» o «Partida guardada».
//! - «Partida guardada» en el menú de dentro abre la ventana en las partidas de ese juego. Lo pide
//!   dejando un archivo en la carpeta temporal: dentro del juego no hay otra forma de hablar con REX.
//! - Si el juego en pantalla no tiene menú, o lo tiene pero no cargó, la misma tecla abre la ventana.
//!   REX solo se queda con la tecla mientras ese juego está delante (en Windows).
//! Autor: CAZU.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Lo escribe el menú de dentro al pulsar «Partida guardada». REX lo borra: así el menú sabe que lo atendió.
const ABRIR: &str = "rex_menu_abrir.json";
/// Lo escribe el menú al cargar: «estoy funcionando».
const VIVO: &str = "rex_menu_vivo.json";

/// `dir`: carpeta del archivo del menú. `t`: segundos desde 1970.
#[derive(Deserialize, PartialEq, Debug)]
struct Aviso {
    dir: String,
    t: f64,
}

/// Con qué juego debe abrirse la ventana de trucos.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Pedido {
    carpeta: String,
    nombre: String,
    /// Del proceso, si se sabe: la ventana lo deja elegido para «En vivo».
    pid: Option<u32>,
    /// Preguntar con cuál menú trabajar (si no, va directo a las partidas: ya se eligió dentro del juego).
    elegir: bool,
}
static PEDIDO: Mutex<Option<Pedido>> = Mutex::new(None);
/// El juego que está delante y no tiene menú propio funcionando.
static DELANTE: Mutex<Option<Pedido>> = Mutex::new(None);

fn leer(nombre: &str) -> Option<Aviso> {
    let f = std::env::temp_dir().join(nombre);
    // Cualquier programa puede escribir ahí: solo se lee si es pequeño, y la carpeta se comprueba después.
    if std::fs::metadata(&f).ok()?.len() > 4096 {
        return None;
    }
    serde_json::from_str(&std::fs::read_to_string(f).ok()?).ok()
}

fn ahora() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

fn real(p: &Path) -> PathBuf {
    p.canonicalize().unwrap_or_else(|_| p.to_path_buf())
}

/// Juegos de la biblioteca: (nombre, carpeta).
fn juegos(app: &AppHandle) -> Vec<(String, PathBuf)> {
    crate::biblioteca::leer(app).unwrap_or_default().into_iter().filter(|j| !j.carpeta.is_empty()).map(|j| (j.nombre, PathBuf::from(j.carpeta))).collect()
}

/// El juego cuyo menú instalado está en `dir`. Si no es de la biblioteca o no tiene menú, no se atiende.
fn del_menu(juegos: &[(String, PathBuf)], dir: &str) -> Option<Pedido> {
    let dir = real(Path::new(dir));
    juegos
        .iter()
        .find(|(_, c)| crate::modmenu::instalado_en(c).and_then(|f| f.parent().map(real)).is_some_and(|d| d == dir))
        .map(|(n, c)| Pedido { carpeta: c.display().to_string(), nombre: n.clone(), pid: None, elegir: false })
}

/// ¿El menú de dentro atiende la tecla? `aviso`: cuándo dijo «funciono»; `inicio`: cuándo arrancó el juego.
/// Se le da un minuto para cargar (Ren'Py tarda la primera vez).
fn atiende(aviso: Option<f64>, inicio: f64, ahora: f64) -> bool {
    aviso.is_some_and(|t| t >= inicio - 2.0) || ahora - inicio < 60.0
}

pub fn iniciar(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        let mut vivos: HashMap<PathBuf, f64> = HashMap::new();
        #[cfg(windows)]
        let mut mirador = windows::Mirador::default();
        loop {
            std::thread::sleep(Duration::from_millis(400));
            if let Some(a) = leer(VIVO) {
                vivos.insert(real(Path::new(&a.dir)), a.t);
            }
            if let Some(a) = leer(ABRIR) {
                // Uno viejo (REX estaba cerrado) solo se borra.
                let p = if (ahora() - a.t).abs() < 15.0 { del_menu(&juegos(&app), &a.dir) } else { None };
                let _ = std::fs::remove_file(std::env::temp_dir().join(ABRIR));
                if let Some(p) = p {
                    abrir(&app, p);
                }
            }
            #[cfg(windows)]
            mirador.mirar(&app, &vivos);
        }
    });
}

fn abrir(app: &AppHandle, p: Pedido) {
    *PEDIDO.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
    let a = app.clone();
    let _ = app.run_on_main_thread(move || {
        let _ = crate::memoria::alternar(&a, Some(true));
        let _ = a.emit_to("trucos", "trucos-pedido", false);
    });
}

/// Se pulsó la tecla global: muestra u oculta la ventana, ya con el juego que está delante.
pub fn tecla(app: &AppHandle) {
    if let Some(p) = DELANTE.lock().unwrap_or_else(|e| e.into_inner()).clone() {
        *PEDIDO.lock().unwrap_or_else(|e| e.into_inner()) = Some(p);
    }
    let _ = crate::memoria::alternar(app, None);
    // Al mostrarla (no al ocultarla) la ventana vuelve a preguntar con cuál menú trabajar.
    if app.get_webview_window("trucos").is_some_and(|w| w.is_visible().unwrap_or(false)) {
        let _ = app.emit_to("trucos", "trucos-pedido", true);
    }
}

/// La ventana de trucos pregunta con qué juego debe abrirse (una sola vez por pedido).
#[tauri::command]
pub fn trucos_pedido() -> Option<Pedido> {
    PEDIDO.lock().unwrap_or_else(|e| e.into_inner()).take()
}

#[cfg(windows)]
mod windows {
    use super::*;
    use sysinfo::{Pid, ProcessesToUpdate, System};

    /// Lo que se sabe del programa que está delante (se mira una vez por proceso).
    struct Juego {
        pedido: Pedido,
        menu: Option<PathBuf>,
        siempre: bool,
        inicio: f64,
    }
    #[derive(Default)]
    pub struct Mirador {
        pid: u32,
        juego: Option<Juego>,
        /// La tecla la puso este vigilante (no la conexión por memoria).
        puesta: bool,
        /// Ya se intentó con este proceso: si otro programa usa la tecla, no se insiste.
        intentado: u32,
    }

    fn delante() -> u32 {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
        let mut pid = 0;
        unsafe { GetWindowThreadProcessId(GetForegroundWindow(), &mut pid) };
        pid
    }

    fn reconocer(app: &AppHandle, pid: u32) -> Option<Juego> {
        let mut s = System::new().ok()?;
        let id = Pid::from_u32(pid);
        s.refresh_processes(ProcessesToUpdate::Some(&[id]), true);
        let p = s.process(id)?;
        let exe = real(p.exe()?);
        // La carpeta más larga: un juego puede estar dentro de la carpeta de otro.
        let (nombre, carpeta) = juegos(app).into_iter().filter(|(_, c)| exe.starts_with(real(c))).max_by_key(|(_, c)| c.as_os_str().len())?;
        // Con antitrampas REX no se mete: ni tecla ni ventana encima.
        if !crate::memoria::motor_de_exe(&exe).3.is_empty() {
            return None;
        }
        let menu = crate::modmenu::instalado_en(&carpeta);
        Some(Juego {
            siempre: menu.is_some() && crate::modmenu::sin_aviso(&carpeta),
            menu: menu.and_then(|f| f.parent().map(real)),
            pedido: Pedido { carpeta: carpeta.display().to_string(), nombre, pid: Some(pid), elegir: true },
            inicio: p.start_time() as f64,
        })
    }

    impl Mirador {
        pub fn mirar(&mut self, app: &AppHandle, vivos: &HashMap<PathBuf, f64>) {
            let pid = delante();
            // Con la ventana de trucos delante todo sigue igual: la tecla tiene que poder ocultarla.
            if pid == std::process::id() && app.get_webview_window("trucos").is_some_and(|w| w.is_focused().unwrap_or(false)) {
                return;
            }
            if pid != self.pid {
                self.pid = pid;
                self.juego = if pid == 0 || pid == std::process::id() { None } else { reconocer(app, pid) };
            }
            let quiero = self.juego.as_ref().filter(|j| match &j.menu {
                None => true,
                Some(m) => !j.siempre && !atiende(vivos.get(m).copied(), j.inicio, ahora()),
            });
            *DELANTE.lock().unwrap_or_else(|e| e.into_inner()) = quiero.map(|j| j.pedido.clone());
            // Conectado por memoria, la tecla ya la lleva esa conexión.
            if crate::memoria::conectado(app) {
                self.puesta = false;
                self.intentado = 0;
                return;
            }
            match quiero.is_some() {
                true if !self.puesta && self.intentado != pid => {
                    self.intentado = pid;
                    self.puesta = true;
                    crate::memoria::iniciar_tecla(app);
                }
                false if self.puesta => {
                    self.puesta = false;
                    self.intentado = 0;
                    crate::memoria::detener_tecla();
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_atiende_a_juegos_con_menu() {
        let d = std::env::temp_dir().join("rex_prueba_enlace");
        let _ = std::fs::remove_dir_all(&d);
        let (con, sin) = (d.join("con"), d.join("sin"));
        for j in [&con, &sin] {
            std::fs::create_dir_all(j.join("renpy")).unwrap();
            std::fs::create_dir_all(j.join("game")).unwrap();
        }
        std::fs::write(con.join("game/zzz_rex_menu.rpy"), "menú").unwrap();
        let l = vec![("Sin".to_string(), sin.clone()), ("Con".to_string(), con.clone())];
        assert_eq!(del_menu(&l, con.join("game").to_str().unwrap()).map(|p| p.nombre), Some("Con".into()));
        assert_eq!(del_menu(&l, sin.join("game").to_str().unwrap()), None);
        assert_eq!(del_menu(&l, d.to_str().unwrap()), None);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn la_tecla_pasa_a_rex_solo_si_el_menu_no_cargo() {
        assert!(atiende(None, 1000.0, 1030.0), "aún está cargando");
        assert!(!atiende(None, 1000.0, 1061.0), "no salió");
        assert!(atiende(Some(1005.0), 1000.0, 9000.0));
        assert!(!atiende(Some(500.0), 1000.0, 1061.0), "ese aviso es de otra vez");
    }

    /// Lo que escriben los menús (JS y Python) se entiende igual.
    #[test]
    fn avisos_de_los_menus() {
        for t in [r#"{"dir":"C:\\Juegos\\Él\\www\\js\\plugins","t":1766580000.123}"#, r#"{"t": 1766580000, "dir": "/j/\u00c9l/game"}"#] {
            assert!(serde_json::from_str::<Aviso>(t).is_ok(), "{t}");
        }
    }
}
