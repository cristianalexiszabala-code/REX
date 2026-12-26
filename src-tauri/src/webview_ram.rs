//! Mientras juegas, la ventana de REX (WebView2, un Edge por dentro) le pide a Windows
//! usar poca RAM: manda al disco la memoria que no está usando. Al cerrar el juego vuelve
//! a lo normal. No cierra nada ni pierde lo que tenías abierto en REX.
//! Necesita WebView2 1.0.1823 o más nuevo (Windows 10/11 al día); si no, no hace nada.

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use tauri::AppHandle;

/// REX no se está dibujando porque un programa a pantalla completa lo tapa.
static TAPADA: AtomicBool = AtomicBool::new(false);
/// La página de REX está suspendida (o a punto): no hay que mandarle avisos sin despertarla.
static DORMIDA: AtomicBool = AtomicBool::new(false);
/// Se despertó desde la última vuelta del monitor: hay que repetirle el estado.
static DESPERTO: AtomicBool = AtomicBool::new(false);
/// Cambia al despertar: un intento de suspender que venía en camino ya no vale.
static TURNO: AtomicU64 = AtomicU64::new(0);
/// Juego para el que ya se vació la RAM (una vez por partida). SIN_VACIAR = todavía no.
static VACIADA: AtomicU32 = AtomicU32::new(SIN_VACIAR);
static ESPERA: AtomicU32 = AtomicU32::new(0);
const SIN_VACIAR: u32 = u32::MAX;

/// Lo que puede necesitar que la página siga viva.
#[derive(Default, Clone, Copy, Debug)]
struct Marcha {
    traduccion: bool,
    descargas: bool,
    celular: bool,
    trucos: bool,
    pantalla: bool,
    medidor: bool,
    reloj: bool,
    mudanza: bool,
    actualizando: bool,
}

/// Solo se suspende si REX no se ve (tapado, o escondido con un juego abierto) y no hay nada en marcha.
fn puede_suspender(tapada: bool, quieta: bool, juego: bool, m: Marcha) -> bool {
    let sin_ver = tapada || (quieta && juego);
    sin_ver
        && !(m.traduccion || m.descargas || m.celular || m.trucos || m.pantalla || m.medidor || m.reloj || m.mudanza || m.actualizando)
}

#[cfg(windows)]
fn en_marcha(app: &AppHandle) -> Marcha {
    use tauri::Manager;
    Marcha {
        traduccion: app.state::<crate::traduccion::Control>().corriendo.load(Ordering::SeqCst),
        descargas: !crate::descargas::descargas_en_curso().is_empty(),
        // Con el puente encendido el celular puede pedir algo que contesta la página.
        celular: app.state::<crate::puente_rex::EstadoPuente>().0.try_lock().map_or(true, |g| g.is_some()),
        // Menú de trucos o buscador de memoria: mandan avisos a la ventana.
        trucos: app.get_webview_window("trucos").is_some() || crate::memoria::en_uso(app),
        pantalla: crate::pantalla::en_uso(),
        medidor: crate::monitor::midiendo(),
        reloj: crate::herramientas::crono::abierto(),
        mudanza: crate::herramientas::mudanza::ocupada(),
        actualizando: crate::actualizador::bajando(),
    }
}

pub fn dormida() -> bool {
    DORMIDA.load(Ordering::SeqCst)
}

/// true una sola vez después de despertar la página.
pub fn recien_despierta() -> bool {
    DESPERTO.swap(false, Ordering::SeqCst)
}

/// Por qué REX no descansa, en el registro. Solo cuando cambia el motivo.
#[cfg(windows)]
fn sin_reposo(motivo: &str) {
    static ULTIMO: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    let Ok(mut u) = ULTIMO.lock() else { return };
    if *u != motivo {
        *u = motivo.into();
        crate::registro::anotar("INFO", &format!("REX no entra en reposo: {motivo}"));
    }
}

/// La llama el monitor cada 2 s: suspende la página mientras juegas y la despierta al terminar.
pub fn vigilar(app: &AppHandle, delante_tapa: bool) {
    tapada(app, delante_tapa);
    #[cfg(windows)]
    {
        use tauri::Manager;
        let Some(w) = app.get_webview_window("main") else { return };
        let quieta = w.is_minimized().unwrap_or(false) || !w.is_visible().unwrap_or(true);
        let juego = crate::monitor::pid_juego();
        if juego == 0 && !delante_tapa {
            VACIADA.store(SIN_VACIAR, Ordering::SeqCst);
        }
        let marcha = en_marcha(app);
        let si = puede_suspender(delante_tapa, quieta, juego != 0, marcha);
        if !si {
            if puede_suspender(delante_tapa, quieta, juego != 0, Marcha::default()) {
                sin_reposo(&format!("{marcha:?}"));
            }
            ESPERA.store(0, Ordering::SeqCst);
            if dormida() {
                despertar(app);
            }
        } else if !dormida() {
            // Si la página dice que está ocupada, se vuelve a preguntar a los 10 s.
            if ESPERA.fetch_add(1, Ordering::SeqCst) % 5 == 0 {
                suspender(app, juego);
            }
        }
    }
}

/// Pregunta a la página si tiene algo a medias y, si no, la suspende (WebView2 TrySuspend).
#[cfg(windows)]
fn suspender(app: &AppHandle, juego: u32) {
    use tauri::Manager;
    let Some(w) = app.get_webview_window("main") else { return };
    let turno = TURNO.load(Ordering::SeqCst);
    let _ = w.with_webview(move |pw| unsafe {
        use webview2_com::ExecuteScriptCompletedHandler;
        let control = pw.controller();
        let Ok(core) = control.CoreWebView2() else { return };
        let (control, core2) = (control.clone(), core.clone());
        let pregunta = windows_core::HSTRING::from("window.__rexOcupada ? window.__rexOcupada() : true");
        let listo = ExecuteScriptCompletedHandler::create(Box::new(move |_, respuesta: String| {
            if respuesta == "false" && TURNO.load(Ordering::SeqCst) == turno {
                dormir(&control, &core2, turno, juego);
            } else {
                sin_reposo(&format!("la página está ocupada ({respuesta})"));
            }
            Ok(())
        }));
        let _ = core.ExecuteScript(&pregunta, &listo);
    });
}

#[cfg(windows)]
unsafe fn dormir(
    control: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller,
    core: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2,
    turno: u64,
    juego: u32,
) {
    use webview2_com::{Microsoft::Web::WebView2::Win32::ICoreWebView2_3, TrySuspendCompletedHandler};
    use windows_core::Interface;
    let Ok(c3) = core.cast::<ICoreWebView2_3>() else { return };
    // TrySuspend exige que la ventana no se esté dibujando.
    if control.SetIsVisible(false.into()).is_err() {
        return;
    }
    DORMIDA.store(true, Ordering::SeqCst);
    let listo = TrySuspendCompletedHandler::create(Box::new(move |_, bien| {
        // Una línea por partida: también la lee pruebas/ram/medir.js.
        if bien && VACIADA.load(Ordering::SeqCst) != juego {
            crate::registro::anotar("INFO", "REX en reposo mientras juegas");
        }
        if !bien {
            sin_reposo("WebView2 no quiso");
            DORMIDA.store(false, Ordering::SeqCst);
        } else if TURNO.load(Ordering::SeqCst) == turno && VACIADA.swap(juego, Ordering::SeqCst) != juego {
            std::thread::spawn(crate::modo_juego::vaciar_rex);
        }
        Ok(())
    }));
    if c3.TrySuspend(&listo).is_err() {
        DORMIDA.store(false, Ordering::SeqCst);
    }
}

/// Antes de mandarle algo importante a la página (o al volver a ella). No hace nada si no dormía.
pub fn despertar(app: &AppHandle) {
    TURNO.fetch_add(1, Ordering::SeqCst);
    if !DORMIDA.swap(false, Ordering::SeqCst) {
        return;
    }
    DESPERTO.store(true, Ordering::SeqCst);
    #[cfg(windows)]
    {
        use tauri::Manager;
        let Some(w) = app.get_webview_window("main") else { return };
        let quieta = w.is_minimized().unwrap_or(false) || !w.is_visible().unwrap_or(true);
        let ver = !quieta && !TAPADA.load(Ordering::SeqCst);
        let _ = w.with_webview(move |pw| unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_3;
            use windows_core::Interface;
            if let Ok(c3) = pw.controller().CoreWebView2().and_then(|c| c.cast::<ICoreWebView2_3>()) {
                let _ = c3.Resume();
            }
            if ver {
                let _ = pw.controller().SetIsVisible(true.into());
            }
        });
    }
    #[cfg(not(windows))]
    let _ = app;
}

/// Con un juego a pantalla completa encima, la ventana de REX deja de dibujarse (0 % de gráfica).
/// Sigue funcionando por dentro: recibe avisos y termina lo que estaba haciendo.
pub fn tapada(app: &AppHandle, si: bool) {
    #[cfg(windows)]
    {
        use tauri::Manager;
        let Some(w) = app.get_webview_window("main") else { return };
        // Minimizada u oculta ya no se dibuja, y al volver lo arregla la propia ventana.
        let quieta = w.is_minimized().unwrap_or(false) || !w.is_visible().unwrap_or(true);
        if (si && quieta) || TAPADA.swap(si, Ordering::SeqCst) == si {
            // Suspendida o escondida mientras estaba minimizada: al volver a la pantalla, se dibuja.
            if !si && !quieta && !dormida() {
                dibujar(&w, true);
            }
            return;
        }
        if !si {
            despertar(app);
        }
        if si || !quieta {
            dibujar(&w, !si);
        }
    }
    #[cfg(not(windows))]
    let _ = (app, si, &TAPADA, Ordering::SeqCst);
}

/// Volviste a REX: que se vea ya, sin esperar a la próxima revisión.
pub fn al_frente(app: &AppHandle) {
    #[cfg(windows)]
    {
        use tauri::Manager;
        TAPADA.store(false, Ordering::SeqCst);
        despertar(app);
        if let Some(w) = app.get_webview_window("main") {
            dibujar(&w, true);
        }
    }
    #[cfg(not(windows))]
    let _ = app;
}

#[cfg(windows)]
fn dibujar(w: &tauri::WebviewWindow, si: bool) {
    let _ = w.with_webview(move |pw| unsafe {
        let _ = pw.controller().SetIsVisible(si.into());
    });
}

pub fn poca_ram(app: &AppHandle, poca: bool) {
    #[cfg(windows)]
    {
        use tauri::Manager;
        // Solo la ventana principal: el menú de trucos se usa durante el juego.
        let Some(w) = app.get_webview_window("main") else { return };
        let _ = w.with_webview(move |pw| unsafe {
            use webview2_com::Microsoft::Web::WebView2::Win32::{
                ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
            };
            use windows_core::Interface;
            let Ok(core) = pw.controller().CoreWebView2() else { return };
            let Ok(c19) = core.cast::<ICoreWebView2_19>() else { return };
            let _ = c19.SetMemoryUsageTargetLevel(if poca {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
            } else {
                COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
            });
        });
    }
    #[cfg(not(windows))]
    let _ = (app, poca);
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_suspende_sin_verse_y_sin_nada_en_marcha() {
        let nada = Marcha::default();
        assert!(puede_suspender(true, false, false, nada));
        assert!(puede_suspender(false, true, true, nada));
        assert!(!puede_suspender(false, true, false, nada)); // minimizado sin juego
        assert!(!puede_suspender(false, false, true, nada)); // juego en ventana: REX se ve
        for m in [
            Marcha { traduccion: true, ..nada },
            Marcha { descargas: true, ..nada },
            Marcha { celular: true, ..nada },
            Marcha { trucos: true, ..nada },
            Marcha { pantalla: true, ..nada },
            Marcha { medidor: true, ..nada },
            Marcha { reloj: true, ..nada },
            Marcha { mudanza: true, ..nada },
            Marcha { actualizando: true, ..nada },
        ] {
            assert!(!puede_suspender(true, false, true, m));
        }
    }
}
