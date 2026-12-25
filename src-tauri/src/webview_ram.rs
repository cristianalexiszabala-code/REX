//! Mientras juegas, la ventana de REX (WebView2, un Edge por dentro) le pide a Windows
//! usar poca RAM: manda al disco la memoria que no está usando. Al cerrar el juego vuelve
//! a lo normal. No cierra nada ni pierde lo que tenías abierto en REX.
//! Necesita WebView2 1.0.1823 o más nuevo (Windows 10/11 al día); si no, no hace nada.

use std::sync::atomic::{AtomicBool, Ordering};
use tauri::AppHandle;

/// REX no se está dibujando porque un programa a pantalla completa lo tapa.
static TAPADA: AtomicBool = AtomicBool::new(false);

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
            return;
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
