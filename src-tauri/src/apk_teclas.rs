//! Teclas y ratón en los juegos de Android (v0.40) — CAZU — GPL-3.0-or-later
//! Mientras la ventana del emulador (o de scrcpy) está delante, las teclas del juego se vuelven
//! dedos en la pantalla. REX busca solo los controles dibujados; el jugador puede cambiarlos.
//! Tab = apuntar con el ratón, F8 = buscar los controles otra vez, F9 = pausar las teclas.
//! No lee ni cambia nada del juego: solo mira la pantalla y toca, como una mano.
use crate::teclas_nucleo::*;
use serde::Serialize;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

type Envio = (Vec<Toque>, u16, u16);

struct Sesion {
    id: u64,
    app: AppHandle,
    dir: PathBuf,
    adb: PathBuf,
    serie: String,
    /// Juego que abrió REX; None = por cable (vale el que esté delante).
    solo: Option<String>,
    foco: String,
    w: u16,
    h: u16,
    /// El teclado de Android está abierto: las letras son para escribir.
    escribiendo: bool,
    pausado: bool,
    apuntar: bool,
    buscar: bool,
    dedos: Dedos,
    tx: mpsc::Sender<Envio>,
    /// Movimiento del ratón sin mandar, y cuándo fue lo último.
    raton: (f32, f32),
    movido: Instant,
}

static SESION: Mutex<Option<Sesion>> = Mutex::new(None);
static ID: AtomicU64 = AtomicU64::new(0);

/// Hace algo con la sesión `id` si sigue siendo la actual.
fn con<T>(id: u64, f: impl FnOnce(&mut Sesion) -> T) -> Option<T> {
    SESION.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|s| s.id == id).map(f)
}

fn archivo(dir: &Path, paquete: &str) -> PathBuf { dir.join(format!("{paquete}.teclas")) }
fn leer(dir: &Path, paquete: &str) -> Perfil {
    std::fs::read(archivo(dir, paquete)).ok().and_then(|b| serde_json::from_slice::<Perfil>(&b).ok()).unwrap_or_default().limpiar()
}
fn guardar(dir: &Path, paquete: &str, p: &Perfil) -> Result<(), String> {
    std::fs::write(archivo(dir, paquete), serde_json::to_vec(p).unwrap_or_default()).map_err(|e| e.to_string())
}

impl Sesion {
    fn mandar(&self, v: Vec<Toque>) { if !v.is_empty() && self.w > 0 { let _ = self.tx.send((v, self.w, self.h)); } }
    fn soltar(&mut self) { let v = self.dedos.soltar(); self.mandar(v); self.raton = (0.0, 0.0); }
    fn poner(&mut self, p: Perfil) {
        self.soltar();
        if p.mirar.is_none() { self.apuntar = false; }
        self.dedos = Dedos::nuevo(p, self.w.max(1) as f32 / self.h.max(1) as f32);
    }
    /// ¿El juego está delante dentro del Android?
    fn en_juego(&self) -> bool { self.w > 0 && !self.foco.is_empty() && self.solo.as_ref().is_none_or(|s| *s == self.foco) }
    fn avisar(&self, que: &str) { let _ = self.app.emit("apk-teclas", serde_json::json!({ "que": que, "paquete": self.foco, "perfil": self.dedos.perfil() })); }

    /// Lo que dice el Android cada 2 segundos: «REX|cur=1600x720|mCurrentFocus=Window{… u0 com.x/com.x.Y}|0».
    fn mirar_android(&mut self, l: &str) {
        let p: Vec<&str> = l.trim().split('|').collect();
        if p.len() != 4 || p[0] != "REX" { return; }
        let medida = p[1].strip_prefix("cur=").and_then(|m| m.split_once('x')).and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)));
        let foco = foco_de(p[2]);
        let cambia = medida.is_some_and(|m| m != (self.w, self.h)) || foco.as_ref().is_some_and(|f| *f != self.foco);
        if cambia {
            self.soltar();
            if let Some(m) = medida { (self.w, self.h) = m; }
            if let Some(f) = foco { self.foco = f; }
            self.apuntar = false;
            let perfil = if self.en_juego() { leer(&self.dir, &self.foco) } else { Perfil::default() };
            self.poner(perfil);
        }
        let e = p[3].trim() != "0";
        if e && !self.escribiendo { self.soltar(); self.apuntar = false; }
        self.escribiendo = e;
    }
}

fn foco_de(t: &str) -> Option<String> {
    let v = t.split('/').next()?.rsplit(' ').next()?;
    (t.contains('/') && v.contains('.')).then(|| v.to_string())
}

pub fn terminar() {
    ID.fetch_add(1, Ordering::SeqCst);
    let s = SESION.lock().unwrap_or_else(|e| e.into_inner()).take();
    if let Some(mut s) = s { s.soltar(); let _ = s.app.emit("apk-teclas", serde_json::json!({ "que": "fin" })); }
}

/// Empieza a traducir teclas para el Android `serie`. `scrcpy` = programa de scrcpy instalado por REX.
pub fn iniciar(app: &AppHandle, dir: &Path, adb: &Path, serie: &str, solo: Option<String>, scrcpy: &Path) -> Result<(), String> {
    if !cfg!(windows) { return Err("Las teclas solo funcionan en Windows por ahora".into()); }
    terminar();
    let servidor = scrcpy.parent().map(|p| p.join("scrcpy-server")).filter(|p| p.is_file()).ok_or("A scrcpy le falta un archivo: instálalo otra vez")?;
    let o = oculto(Command::new(scrcpy).arg("--version")).output().map_err(|e| e.to_string())?;
    let version = String::from_utf8_lossy(&o.stdout).split_whitespace().nth(1).map(String::from).ok_or("No pude leer la versión de scrcpy")?;
    let mut control = Control::abrir(adb, serie, &servidor, &version)?;
    let id = ID.fetch_add(1, Ordering::SeqCst) + 1;
    let (tx, rx) = mpsc::channel::<Envio>();
    *SESION.lock().unwrap_or_else(|e| e.into_inner()) = Some(Sesion {
        id, app: app.clone(), dir: dir.into(), adb: adb.into(), serie: serie.into(), solo, foco: String::new(), w: 0, h: 0,
        escribiendo: false, pausado: false, apuntar: false, buscar: false, dedos: Dedos::default(), tx, raton: (0.0, 0.0), movido: Instant::now(),
    });
    // Manda los dedos; si el Android se cierra, termina la sesión.
    std::thread::spawn(move || {
        while let Ok((v, w, h)) = rx.recv() {
            if control.mandar(&v, w, h).is_err() { if con(id, |_| ()).is_some() { terminar(); } break; }
        }
    });
    let (a, s) = (adb.to_path_buf(), serie.to_string());
    std::thread::spawn(move || {
        const ORDEN: &str = "while true; do echo \"REX|$(dumpsys window displays | grep -m1 -o 'cur=[0-9]*x[0-9]*')|$(dumpsys window | grep -m1 mCurrentFocus)|$(dumpsys input_method | grep -c mInputShown=true)\"; sleep 2; done";
        let hijo = oculto(Command::new(a).args(["-s", &s, "shell", ORDEN])).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn();
        if let Ok(mut h) = hijo {
            if let Some(o) = h.stdout.take() {
                for l in BufReader::new(o).lines().map_while(Result::ok) { if con(id, |s| s.mirar_android(&l)).is_none() { break; } }
            }
            let _ = h.kill();
            let _ = h.wait();
        }
        if con(id, |_| ()).is_some() { terminar(); }
    });
    std::thread::spawn(move || buscador(id));
    #[cfg(windows)]
    std::thread::spawn(move || ganchos::vivir(id));
    Ok(())
}

/// Busca los controles solo, cada 12 s, hasta encontrarlos (la palanca no sale en los menús).
fn buscador(id: u64) {
    let (mut intentos, mut ultimo, mut juego) = (0, Instant::now(), String::new());
    loop {
        std::thread::sleep(Duration::from_millis(500));
        let Some(x) = con(id, |s| {
            if juego != s.foco { juego = s.foco.clone(); intentos = 0; }
            let pedido = std::mem::take(&mut s.buscar);
            let p = s.dedos.perfil();
            let toca = s.en_juego() && s.w > s.h && (pedido || (!p.mio && p.vacio() && !s.pausado && intentos < 60 && ultimo.elapsed() > Duration::from_secs(12)));
            toca.then(|| (pedido, s.adb.clone(), s.serie.clone(), s.foco.clone(), s.dir.clone()))
        }) else { return };
        let Some((pedido, adb, serie, paquete, dir)) = x else { continue };
        intentos += 1;
        let p = mirar_controles(&adb, &serie).unwrap_or_default();
        ultimo = Instant::now();
        if p.palanca.is_some() && !p.botones.is_empty() {
            con(id, |s| if s.foco == paquete && (pedido || !s.dedos.perfil().mio) {
                let _ = guardar(&dir, &paquete, &p);
                s.poner(p);
                s.avisar("listas");
            });
        } else if pedido { con(id, |s| s.avisar("no")); }
    }
}

fn mirar_controles(adb: &Path, serie: &str) -> Result<Perfil, String> {
    let a = Foto::tomar(adb, serie)?;
    std::thread::sleep(Duration::from_millis(900));
    Ok(detectar(&a, &Foto::tomar(adb, serie)?))
}

/* ---------- teclado y ratón de Windows ---------- */

#[cfg(windows)]
mod ganchos {
    use super::*;
    use std::cell::Cell;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;

    /// Ventanas donde valen las teclas: emuladores y scrcpy.
    const VENTANAS: [&str; 7] = ["dnplayer.exe", "ld9boxheadless.exe", "mumunxdevice.exe", "mumuplayer.exe", "mumunxmain.exe", "hd-player.exe", "scrcpy.exe"];
    thread_local! {
        static YO: Cell<u64> = const { Cell::new(0) };
        static VISTA: Cell<(usize, bool)> = const { Cell::new((0, false)) };
    }

    fn delante() -> bool {
        let h: HWND = unsafe { GetForegroundWindow() };
        let (antes, era) = VISTA.get();
        if h as usize == antes { return era; }
        let mut pid = 0u32;
        unsafe { GetWindowThreadProcessId(h, &mut pid) };
        let p = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
        let mut si = false;
        if !p.is_null() {
            let (mut b, mut n) = ([0u16; 1024], 1024u32);
            if unsafe { QueryFullProcessImageNameW(p, 0, b.as_mut_ptr(), &mut n) } != 0 {
                let r = String::from_utf16_lossy(&b[..n as usize]).to_lowercase();
                si = VENTANAS.contains(&r.rsplit('\\').next().unwrap_or(""));
            }
            unsafe { CloseHandle(p) };
        }
        VISTA.set((h as usize, si));
        si
    }

    /// true = la tecla fue para el juego y no sigue.
    fn tecla(vk: u32, baja: bool, alt: bool) -> bool {
        if !delante() { return false; }
        con(YO.get(), |s| {
            if !s.en_juego() || s.escribiendo || (alt && baja) { return false; }
            match vk {
                F9 => { if baja { s.soltar(); s.apuntar = false; s.pausado = !s.pausado; s.avisar(if s.pausado { "pausa" } else { "sigue" }); } return true; }
                F8 => { if baja { s.buscar = true; } return true; }
                _ if s.pausado => return false,
                TAB => {
                    if s.dedos.perfil().mirar.is_none() { return false; }
                    if baja { s.apuntar = !s.apuntar; let v = s.dedos.soltar(); s.mandar(v); }
                    return true;
                }
                _ => {}
            }
            match s.dedos.tecla(vk, baja) { Some(v) => { s.mandar(v); true } None => false }
        }).unwrap_or(false)
    }

    unsafe extern "system" fn del_teclado(c: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if c == HC_ACTION as i32 {
            let k = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
            let baja = matches!(w as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
            if k.flags & LLKHF_INJECTED == 0 && tecla(k.vkCode, baja, k.flags & LLKHF_ALTDOWN != 0) { return 1; }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), c, w, l) }
    }

    unsafe extern "system" fn del_raton(c: i32, w: WPARAM, l: LPARAM) -> LRESULT {
        if c == HC_ACTION as i32 {
            let m = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
            let comer = con(YO.get(), |s| {
                if !s.apuntar || m.flags & LLMHF_INJECTED != 0 { return false; }
                match w as u32 {
                    WM_MOUSEMOVE => {
                        // El cursor se queda quieto: la diferencia es lo que se movió la mano.
                        let mut p = POINT { x: 0, y: 0 };
                        unsafe { GetCursorPos(&mut p) };
                        s.raton.0 += (m.pt.x - p.x) as f32 / 900.0;
                        s.raton.1 += (m.pt.y - p.y) as f32 / 900.0;
                        if s.movido.elapsed() > Duration::from_millis(8) { empujar(s); }
                        true
                    }
                    WM_LBUTTONDOWN | WM_LBUTTONUP => { let v = s.dedos.clic(0, w as u32 == WM_LBUTTONDOWN); s.mandar(v); true }
                    WM_RBUTTONDOWN | WM_RBUTTONUP => { let v = s.dedos.clic(1, w as u32 == WM_RBUTTONDOWN); s.mandar(v); true }
                    _ => false,
                }
            }).unwrap_or(false);
            if comer { return 1; }
        }
        unsafe { CallNextHookEx(std::ptr::null_mut(), c, w, l) }
    }

    fn empujar(s: &mut Sesion) {
        let (x, y) = std::mem::take(&mut s.raton);
        if x != 0.0 || y != 0.0 { let v = s.dedos.mirar(x, y); s.mandar(v); s.movido = Instant::now(); }
    }

    /// Vive mientras dure la sesión: los ganchos solo existen con un juego de Android abierto.
    pub fn vivir(id: u64) {
        YO.set(id);
        unsafe {
            let yo = GetModuleHandleW(std::ptr::null());
            let t = SetWindowsHookExW(WH_KEYBOARD_LL, Some(del_teclado), yo, 0);
            let r = SetWindowsHookExW(WH_MOUSE_LL, Some(del_raton), yo, 0);
            let reloj = SetTimer(std::ptr::null_mut(), 0, 30, None);
            let mut m: MSG = std::mem::zeroed();
            while GetMessageW(&mut m, std::ptr::null_mut(), 0, 0) > 0 {
                if m.message != WM_TIMER { continue; }
                let aqui = delante();
                let sigue = con(id, |s| {
                    if !aqui { if s.apuntar { s.apuntar = false; } s.soltar(); return; }
                    empujar(s);
                    if s.movido.elapsed() > Duration::from_millis(250) { let v = s.dedos.dejar_de_mirar(); s.mandar(v); }
                });
                if sigue.is_none() { break; }
            }
            KillTimer(std::ptr::null_mut(), reloj);
            if !t.is_null() { UnhookWindowsHookEx(t); }
            if !r.is_null() { UnhookWindowsHookEx(r); }
        }
    }
}

/* ---------- comandos ---------- */

#[derive(Serialize)]
pub struct FotoJuego { paquete: String, imagen: String, detectado: Perfil }

fn valido(app: &AppHandle, paquete: &str) -> Result<PathBuf, String> {
    if !crate::apk_pc::paquete_valido(paquete) { return Err("Juego no válido".into()); }
    crate::apk_pc::carpeta(app)
}

/// Juego de Android que está delante ahora ("" = ninguno con teclas).
#[tauri::command]
pub fn apk_teclas_ahora() -> String {
    SESION.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|s| s.en_juego()).map(|s| s.foco.clone()).unwrap_or_default()
}

#[tauri::command]
pub fn apk_teclas_leer(app: AppHandle, paquete: String) -> Result<Perfil, String> { Ok(leer(&valido(&app, &paquete)?, &paquete)) }

#[tauri::command]
pub fn apk_teclas_plantilla() -> Perfil { plantilla() }

/// Foto del juego abierto y los controles que REX ve en ella.
#[tauri::command]
pub async fn apk_teclas_foto() -> Result<FotoJuego, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let (adb, serie, paquete) = SESION.lock().unwrap_or_else(|e| e.into_inner()).as_ref().filter(|s| s.en_juego())
            .map(|s| (s.adb.clone(), s.serie.clone(), s.foco.clone())).ok_or("Abre primero el juego desde REX y déjalo en una parte donde se vean los controles.")?;
        let o = oculto(Command::new(&adb).args(["-s", &serie, "exec-out", "screencap", "-p"])).output().map_err(|e| e.to_string())?;
        if !o.stdout.starts_with(b"\x89PNG") { return Err("No pude ver la pantalla del juego".into()); }
        use base64::Engine;
        let imagen = format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(&o.stdout));
        Ok(FotoJuego { paquete, imagen, detectado: mirar_controles(&adb, &serie).unwrap_or_default() })
    }).await.map_err(|e| e.to_string())?
}

/// Guarda las teclas del jugador; None = volver a lo automático.
#[tauri::command]
pub fn apk_teclas_guardar(app: AppHandle, paquete: String, perfil: Option<Perfil>) -> Result<(), String> {
    let dir = valido(&app, &paquete)?;
    let p = perfil.map(|p| Perfil { mio: true, ..p.limpiar() });
    match &p { Some(p) => guardar(&dir, &paquete, p)?, None => { let _ = std::fs::remove_file(archivo(&dir, &paquete)); } }
    if let Some(s) = SESION.lock().unwrap_or_else(|e| e.into_inner()).as_mut().filter(|s| s.foco == paquete) { s.poner(p.unwrap_or_default()); }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn foco() {
        assert_eq!(foco_de("  mCurrentFocus=Window{a1b2 u0 com.x.y/com.x.y.Juego}").as_deref(), Some("com.x.y"));
        assert_eq!(foco_de("mCurrentFocus=null"), None);
        assert_eq!(foco_de("mCurrentFocus=Window{1 u0 NotificationShade}"), None);
    }
    #[test]
    fn perfil_en_disco() {
        let d = std::env::temp_dir().join(format!("rex_teclas_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        assert!(leer(&d, "a.b").vacio());
        guardar(&d, "a.b", &plantilla()).unwrap();
        assert_eq!(leer(&d, "a.b"), plantilla());
        let _ = std::fs::remove_dir_all(&d);
    }
}
