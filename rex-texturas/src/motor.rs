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

/// Para qué dibujos es cada red.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Red { Dibujo, Foto }

/// realesr-general-x4v3 (BSD-3, Xintao Wang): pequeña y pensada para fotos, que la de dibujos aplana.
/// Va mezclada a medias con su hermana «wdn», que quita menos ruido (lo mismo que `-dn 0.5` en el
/// programa original): mucho más grano fino al mismo costo. Al cambiar el .bin, cambiar el nombre
/// de la última capa del .param: así REX sabe que la que ya está puesta es vieja.
const FOTO: (&str, &[u8]) = (include_str!("../modelos/rex-foto.param"), include_bytes!("../modelos/rex-foto.bin"));

/// Las redes grandes sacan la imagen al cuádruple. Con esta última capa la gráfica la entrega ya
/// al doble: escribir y leer esos PNG tardaba más que redibujar.
fn a_la_mitad(param: &str) -> Option<String> {
    let mut l: Vec<String> = param.lines().map(Into::into).collect();
    let n: Vec<u32> = l.get(1)?.split_whitespace().filter_map(|v| v.parse().ok()).collect();
    *l.get_mut(1)? = format!("{} {}", n.first()? + 1, n.get(1)? + 1);
    let fin = l.iter().rposition(|t| t.split_whitespace().any(|v| v == "output"))?;
    l[fin] = l[fin].split_whitespace().map(|v| if v == "output" { "rexgrande" } else { v }).collect::<Vec<_>>().join(" ");
    l.push("Interp rexmitad 1 1 rexgrande output 0=2 1=5.000000e-01 2=5.000000e-01".into());
    Some(l.join("\n") + "\n")
}

/// Deja lista la red y dice su nombre. Si no se puede, sirve la de siempre.
fn modelo(carpeta: &Path, cal: Calidad, red: Red) -> &'static str {
    const SIEMPRE: &str = "realesr-animevideov3";
    let m = carpeta.join("models");
    let pon = |nombre: &'static str, param: &str, bin: &dyn Fn(&Path) -> std::io::Result<()>| -> Option<&'static str> {
        let (p, b) = (m.join(format!("{nombre}.param")), m.join(format!("{nombre}.bin")));
        // El .param va al final: si está, el .bin quedó entero.
        if std::fs::read_to_string(&p).is_ok_and(|t| t == param) && b.is_file() { return Some(nombre); }
        std::fs::create_dir_all(&m).ok()?;
        let _ = std::fs::remove_file(&b);
        bin(&b).ok()?;
        std::fs::write(&p, param).ok()?;
        Some(nombre)
    };
    let grande = |nombre: &'static str, de: &str| {
        let param = a_la_mitad(&std::fs::read_to_string(m.join(format!("{de}.param"))).ok()?)?;
        pon(nombre, &param, &|b| std::fs::copy(m.join(format!("{de}.bin")), b).map(|_| ()))
    };
    match (cal, red) {
        (Calidad::Normal, Red::Dibujo) => None,
        (Calidad::Normal, Red::Foto) => pon("rex-foto", FOTO.0, &|b| std::fs::write(b, FOTO.1)),
        (Calidad::Maxima, Red::Dibujo) => grande("rex-dibujo-max", "realesrgan-x4plus-anime"),
        (Calidad::Maxima, Red::Foto) => grande("rex-foto-max", "realesrgan-x4plus"),
    }.unwrap_or(SIEMPRE)
}

pub fn programa(carpeta: &Path) -> PathBuf {
    carpeta.join(if cfg!(windows) { "realesrgan-ncnn-vulkan.exe" } else { "realesrgan-ncnn-vulkan" })
}

/// Redibuja todo lo que hay en `entra` (PNG) y lo deja en `sale` con el mismo nombre.
/// Err("parado") si `parar` se enciende: el programa se cierra enseguida.
pub fn redibujar(carpeta: &Path, entra: &Path, sale: &Path, cal: Calidad, red: Red, parar: &AtomicBool) -> Result<(), String> {
    let mut c = Command::new(programa(carpeta));
    c.current_dir(carpeta).arg("-i").arg(entra).arg("-o").arg(sale).args(["-m", "models", "-n", modelo(carpeta, cal, red), "-s", "2", "-f", "png"]);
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

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn prepara_cada_red_una_sola_vez_y_si_falta_usa_la_de_siempre() {
        let d = std::env::temp_dir().join(format!("rex_redes_{}", std::process::id()));
        let m = d.join("models");
        std::fs::create_dir_all(&m).unwrap();
        assert_eq!(modelo(&d, Calidad::Maxima, Red::Foto), "realesr-animevideov3");
        assert_eq!(modelo(&d, Calidad::Normal, Red::Foto), "rex-foto");
        assert_eq!(std::fs::read(m.join("rex-foto.bin")).unwrap(), FOTO.1);
        std::fs::write(m.join("realesrgan-x4plus.param"), "7767517\n2 2\nInput a 0 1 data\nConvolution b 1 1 data output 0=3\n").unwrap();
        std::fs::write(m.join("realesrgan-x4plus.bin"), b"pesos").unwrap();
        for _ in 0..2 { assert_eq!(modelo(&d, Calidad::Maxima, Red::Foto), "rex-foto-max"); }
        let t = std::fs::read_to_string(m.join("rex-foto-max.param")).unwrap();
        assert!(t.starts_with("7767517\n3 3\n") && t.contains("data rexgrande 0=3\nInterp rexmitad 1 1 rexgrande output"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
