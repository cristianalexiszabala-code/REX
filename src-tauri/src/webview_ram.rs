//! Mientras juegas, la ventana de REX (WebView2, un Edge por dentro) le pide a Windows
//! usar poca RAM: manda al disco la memoria que no está usando. Al cerrar el juego vuelve
//! a lo normal. No cierra nada ni pierde lo que tenías abierto en REX.
//! Necesita WebView2 1.0.1823 o más nuevo (Windows 10/11 al día); si no, no hace nada.

use tauri::AppHandle;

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
