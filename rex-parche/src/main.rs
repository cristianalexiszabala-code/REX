//! Parche de traducción de REX — CAZU — GPL-3.0-or-later
//!
//! Programa genérico: lleva pegada al final cualquier traducción (ver nucleo/). Quien lo recibe ve la
//! ficha, elige la carpeta del juego y pulsa «Aplicar». Sin nada pegado, abre un .rexparche.
//! No necesita tener REX, no se conecta a internet y se puede quitar desde el mismo programa.
//!
//! Sin ventana: `--silencioso --carpeta <juego> [--parcial | --quitar] [--parche <archivo>] [--resultado <txt>]`
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use rex_parche_nucleo::{contenedor::{self, Parche}, instalar, Fallo};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager, State, WebviewWindow};

#[derive(Default)]
struct Args { carpeta: Option<PathBuf>, parche: Option<PathBuf>, resultado: Option<PathBuf>, silencioso: bool, parcial: bool, quitar: bool }

fn args() -> Args {
    let mut a = Args::default();
    let mut it = std::env::args_os().skip(1);
    while let Some(x) = it.next() {
        match x.to_string_lossy().as_ref() {
            "--carpeta" => a.carpeta = it.next().map(Into::into),
            "--parche" => a.parche = it.next().map(Into::into),
            "--resultado" => a.resultado = it.next().map(Into::into),
            "--silencioso" => a.silencioso = true,
            "--parcial" => a.parcial = true,
            "--quitar" => a.quitar = true,
            // «Abrir con» o soltar un .rexparche encima del programa.
            _ if Path::new(&x).is_file() => a.parche = Some(x.into()),
            _ => {}
        }
    }
    a
}

struct Estado { parche: Mutex<Option<Arc<Parche>>>, args: Args, error: Mutex<Option<Fallo>> }
type R<T> = Result<T, Value>;

/// La interfaz recibe la clave (para saber qué ofrecer) y el texto en los dos idiomas.
fn err(f: Fallo) -> Value { json!({ "clave": f.clave, "es": f.texto(false), "en": f.texto(true) }) }

fn cargar(a: &Args) -> Result<Parche, Fallo> {
    let p = match &a.parche {
        Some(p) => p.clone(),
        None => std::env::current_exe().map_err(|e| Fallo { clave: "otro", dato: e.to_string() })?,
    };
    contenedor::abrir(&p)
}

fn ficha(p: &Parche) -> Value {
    let mut v = serde_json::to_value(&p.ficha.datos).unwrap();
    v["archivos"] = p.ficha.archivos.len().into();
    v["programas"] = p.ficha.trae_programas().into();
    v
}

#[tauri::command]
fn estado(e: State<Estado>) -> Value {
    let p = e.parche.lock().unwrap();
    // Si el parche está dentro de la carpeta del juego, ya viene elegida.
    let carpeta = e.args.carpeta.clone().or_else(|| {
        let f = &p.as_ref()?.ficha;
        let aqui = std::env::current_exe().ok()?.parent()?.to_path_buf();
        let hay = f.anclas.iter().any(|a| aqui.join(&a.0).is_file()) || f.archivos.iter().filter_map(|a| a.fuente()).take(20).any(|(r, _)| aqui.join(r).is_file());
        hay.then_some(aqui)
    });
    json!({ "ficha": p.as_ref().map(|p| ficha(p)), "carpeta": carpeta, "error": e.error.lock().unwrap().clone().map(err), "windows": cfg!(windows) })
}

#[tauri::command]
async fn elegir_parche(e: State<'_, Estado>, w: WebviewWindow) -> R<Option<Value>> {
    let Some(f) = rfd::AsyncFileDialog::new().set_parent(&w).add_filter("REX", &["rexparche", "exe"]).pick_file().await else { return Ok(None) };
    let p = contenedor::abrir(f.path()).map_err(err)?;
    let v = ficha(&p);
    *e.parche.lock().unwrap() = Some(Arc::new(p));
    *e.error.lock().unwrap() = None;
    Ok(Some(v))
}

#[tauri::command]
async fn elegir_carpeta(w: WebviewWindow) -> Option<String> {
    rfd::AsyncFileDialog::new().set_parent(&w).pick_folder().await.map(|f| f.path().to_string_lossy().into_owned())
}

/// Trabajo de disco fuera del hilo de la ventana, con avance.
async fn trabajar<T: Send + 'static>(e: &State<'_, Estado>, w: WebviewWindow, f: impl FnOnce(&Parche, &dyn Fn(usize, usize)) -> Result<T, Fallo> + Send + 'static) -> R<T> {
    let p = e.parche.lock().unwrap().clone().ok_or_else(|| err(Fallo { clave: "no_parche", dato: String::new() }))?;
    tauri::async_runtime::spawn_blocking(move || {
        let ultimo = std::cell::Cell::new(usize::MAX);
        f(&p, &|n, t| {
            let pct = if t == 0 { 100 } else { n * 100 / t };
            if ultimo.replace(pct) != pct { let _ = w.emit("avance", pct); }
        })
    }).await.map_err(|x| err(Fallo { clave: "otro", dato: x.to_string() }))?.map_err(err)
}

#[tauri::command]
async fn comprobar(e: State<'_, Estado>, w: WebviewWindow, carpeta: String) -> R<Value> {
    trabajar(&e, w, move |p, av| {
        let c = PathBuf::from(carpeta);
        // Soltaron el .exe del juego en vez de la carpeta.
        let c = if c.is_file() { c.parent().map(Path::to_path_buf).unwrap_or(c) } else { c };
        let c = instalar::buscar(&p.ficha, &c);
        instalar::recuperar(&c)?;
        instalar::comprobar(&p.ficha, &c, av).map(|r| serde_json::to_value(r).unwrap())
    }).await
}

#[tauri::command]
async fn aplicar(e: State<'_, Estado>, w: WebviewWindow, carpeta: String, parcial: bool) -> R<usize> {
    trabajar(&e, w, move |p, av| instalar::aplicar(p, Path::new(&carpeta), parcial, av)).await
}

#[tauri::command]
async fn quitar(e: State<'_, Estado>, w: WebviewWindow, carpeta: String) -> R<usize> {
    trabajar(&e, w, move |_, _| instalar::quitar(Path::new(&carpeta)).map(|v| v.len())).await
}

/// Vuelve a abrir este programa como administrador (juegos en «Archivos de programa»).
#[tauri::command]
fn como_admin(app: tauri::AppHandle, e: State<Estado>, carpeta: String) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let w = |s: &std::ffi::OsStr| s.encode_wide().chain([0]).collect::<Vec<u16>>();
        let Ok(yo) = std::env::current_exe() else { return false };
        // Una «\» justo antes de la comilla la anularía.
        let mut a = format!("--carpeta \"{}\"", carpeta.trim_end_matches('\\'));
        if let Some(p) = e.args.parche.as_ref() { a.push_str(&format!(" --parche \"{}\"", p.display())); }
        let (verbo, yo, a) = (w("runas".as_ref()), w(yo.as_os_str()), w(a.as_ref()));
        // SAFETY: cadenas UTF-16 terminadas en 0 que viven durante la llamada.
        let r = unsafe { windows_sys::Win32::UI::Shell::ShellExecuteW(std::ptr::null_mut(), verbo.as_ptr(), yo.as_ptr(), a.as_ptr(), std::ptr::null(), 1) };
        if r as usize > 32 { app.exit(0); return true; }
    }
    let _ = (app, e, carpeta);
    false
}

/// Sin ventana: para probarlo y para instalarlo desde otros programas.
fn silencioso(a: &Args) -> i32 {
    let r = (|| {
        let c = a.carpeta.clone().ok_or(Fallo { clave: "carpeta", dato: String::new() })?;
        if a.quitar { return instalar::quitar(&c).map(|v| format!("quitado, {} sin tocar", v.len())); }
        let p = cargar(a)?;
        let c = instalar::buscar(&p.ficha, &c);
        instalar::aplicar(&p, &c, a.parcial, &|_, _| {}).map(|n| format!("aplicado, {n} archivos"))
    })();
    if let Some(s) = &a.resultado { let _ = std::fs::write(s, match &r { Ok(t) => t.clone(), Err(f) => format!("{}: {f}", f.clave) }); }
    if r.is_ok() { 0 } else { 1 }
}

/// PC sin WebView2 (Windows viejos, Wine): lo mismo con las ventanas del sistema.
fn sin_webview(a: &Args) {
    use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
    let decir = |n, t: String| { MessageDialog::new().set_title("REX · Parche de traducción").set_level(n).set_description(t).show(); };
    let r = (|| -> Result<Option<String>, Fallo> {
        let p = match cargar(a) {
            Err(f) if f.clave == "no_parche" && a.parche.is_none() => match rfd::FileDialog::new().add_filter("REX", &["rexparche"]).pick_file() { Some(f) => contenedor::abrir(&f)?, None => return Ok(None) },
            r => r?,
        };
        let d = &p.ficha.datos;
        let t = format!("{} {}\n{} → {}\nMotor: {}\nTraducido con: {}\nHecho por: {}\n\nElige la carpeta del juego / Choose the game folder", d.juego, d.version_juego, d.origen, d.destino, d.motor, d.herramienta, d.autor);
        if MessageDialog::new().set_title("REX · Parche de traducción").set_description(t).set_buttons(MessageButtons::OkCancel).show() != MessageDialogResult::Ok { return Ok(None); }
        let Some(c) = a.carpeta.clone().or_else(|| rfd::FileDialog::new().pick_folder()) else { return Ok(None) };
        let c = instalar::buscar(&p.ficha, &c);
        if instalar::instalado(&c).is_some_and(|i| i.completo) {
            let q = MessageDialog::new().set_title("REX").set_description("Este juego ya tiene un parche. ¿Quitarlo?\nThis game already has a patch. Remove it?").set_buttons(MessageButtons::YesNo).show();
            if q == MessageDialogResult::Yes { instalar::quitar(&c)?; return Ok(Some("Listo: el juego volvió a su idioma original. / Removed.".into())); }
        }
        instalar::aplicar(&p, &c, false, &|_, _| {}).map(|_| Some("Listo: la traducción está puesta. Abre el juego. / Done, open the game.".into()))
    })();
    match r {
        Ok(Some(t)) => decir(MessageLevel::Info, t),
        Ok(None) => {}
        Err(f) => decir(MessageLevel::Error, format!("{}\n\n{}", f.texto(false), f.texto(true))),
    }
}

fn main() {
    let a = args();
    if a.silencioso { std::process::exit(silencioso(&a)); }
    if tauri::webview_version().is_err() { return sin_webview(&a); }
    let (parche, error) = match cargar(&a) {
        Ok(p) => (Some(Arc::new(p)), None),
        // El programa genérico sin nada pegado: pide el archivo.
        Err(f) if f.clave == "no_parche" && a.parche.is_none() => (None, None),
        Err(f) => (None, Some(f)),
    };
    tauri::Builder::default()
        .manage(Estado { parche: Mutex::new(parche), args: a, error: Mutex::new(error) })
        .invoke_handler(tauri::generate_handler![estado, elegir_parche, elegir_carpeta, comprobar, aplicar, quitar, como_admin])
        .setup(|app| {
            if let (Some(w), Some(p)) = (app.get_webview_window("main"), app.state::<Estado>().parche.lock().unwrap().as_ref()) {
                let _ = w.set_title(&format!("{} · Parche de traducción REX", p.ficha.datos.juego));
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("no pude abrir la ventana");
}
