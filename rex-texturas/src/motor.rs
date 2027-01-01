//! El programa que redibuja: realesrgan-ncnn-vulkan (BSD-3, usa cualquier gráfica con Vulkan).
//! REX lo baja una vez y comprueba su huella; aquí solo se maneja.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

#[cfg(windows)]
pub const DESCARGA: (&str, &str) = ("https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-windows.zip", "abc02804e17982a3be33675e4d471e91ea374e65b70167abc09e31acb412802d");
#[cfg(not(windows))]
pub const DESCARGA: (&str, &str) = ("https://github.com/xinntao/Real-ESRGAN/releases/download/v0.2.5.0/realesrgan-ncnn-vulkan-20220424-ubuntu.zip", "e5aa6eb131234b87c0c51f82b89390f5e3e642b7b70f2b9bbe95b6a285a40c96");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Calidad {
    /// Red pequeña: la que aguanta una gráfica integrada.
    Normal,
    /// Red grande para dibujos: más limpia y unas 10 veces más lenta.
    Maxima,
}

pub fn programa(carpeta: &Path) -> PathBuf {
    carpeta.join(if cfg!(windows) { "realesrgan-ncnn-vulkan.exe" } else { "realesrgan-ncnn-vulkan" })
}

/// Redibuja todo lo que hay en `entra` (PNG) y lo deja en `sale` con el mismo nombre.
/// Err("parado") si `parar` se enciende: el programa se cierra enseguida.
pub fn redibujar(carpeta: &Path, entra: &Path, sale: &Path, cal: Calidad, parar: &AtomicBool) -> Result<(), String> {
    let mut c = Command::new(programa(carpeta));
    let (modelo, escala) = match cal { Calidad::Normal => ("realesr-animevideov3", "2"), Calidad::Maxima => ("realesrgan-x4plus-anime", "4") };
    c.current_dir(carpeta).arg("-i").arg(entra).arg("-o").arg(sale).args(["-m", "models", "-n", modelo, "-s", escala, "-f", "png"]);
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        // Sin ventana y con prioridad baja: el PC se puede seguir usando.
        c.creation_flags(0x0800_0000 | 0x0000_4000);
    }
    let mut h = c.spawn().map_err(|e| format!("No pude abrir el programa de texturas: {e}"))?;
    loop {
        if let Some(s) = h.try_wait().map_err(|e| e.to_string())? {
            return if s.success() { Ok(()) } else { Err("El programa de texturas se cerró con un error. Tu gráfica necesita Vulkan: actualiza su controlador.".into()) };
        }
        if parar.load(Ordering::Relaxed) {
            let _ = h.kill();
            let _ = h.wait();
            return Err("parado".into());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}
