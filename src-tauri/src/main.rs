// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Sin consola negra detrás de la ventana en la versión final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // CAZU (Linux): con NVIDIA el visor web (WebKitGTK) puede quedar en blanco con el
    // renderizado DMA-BUF. Solo entonces se apaga; con AMD e Intel se deja el rápido.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none()
        && std::path::Path::new("/proc/driver/nvidia").exists()
    {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    // CAZU v0.35: ayudante de administrador del perfil «Extremo» (ver admin.rs). Sin ventana.
    #[cfg(windows)]
    if let Some(c) = rex_lib::ayudante_admin() {
        std::process::exit(c);
    }
    rex_lib::run()
}
