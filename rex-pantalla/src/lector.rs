//! Lector de texto de Windows (Windows.Media.Ocr). Viene con Windows 10 y 11, un paquete por idioma.

use crate::{Fallo, IDIOMAS, Imagen, Linea, Rect, al_doble, elegir_lector, sin_espacios};
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Security::Cryptography::CryptographicBuffer;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
use windows::core::{HSTRING, PCWSTR, w};

/// Cada hilo que usa el lector lo pide una vez. Si ya estaba iniciado de otra forma, también sirve.
fn preparar() {
    thread_local!(static YA: () = unsafe { let _ = RoInitialize(RO_INIT_MULTITHREADED); });
    YA.with(|_| ());
}

pub fn instalados() -> Vec<String> {
    preparar();
    let Ok(v) = OcrEngine::AvailableRecognizerLanguages() else { return vec![] };
    v.into_iter().filter_map(|l| l.LanguageTag().ok()).map(|t| t.to_string_lossy()).collect()
}

pub fn leer(i: &Imagen, idioma: &str) -> Result<Vec<Linea>, Fallo> {
    let lector = elegir_lector(&instalados(), idioma).ok_or(Fallo::SinIdioma)?;
    leer_con(i, &lector, sin_espacios(idioma)).map_err(|e| Fallo::Otro(format!("El lector de Windows falló: {}", e.message())))
}

fn leer_con(i: &Imagen, lector: &str, pegado: bool) -> windows::core::Result<Vec<Linea>> {
    let tope = OcrEngine::MaxImageDimension()? as i32;
    // La letra pequeña se lee mucho mejor al doble; en fotos grandes no hace falta y tardaría.
    let doble = (i.w * i.h <= 1_500_000 && i.w.max(i.h) * 2 <= tope).then(|| al_doble(i));
    let (img, f) = doble.as_ref().map_or((i, 1.0), |d| (d, 2.0));
    if img.w.max(img.h) > tope {
        return Ok(vec![]);
    }
    let datos = CryptographicBuffer::CreateFromByteArray(&img.px)?;
    let mapa = SoftwareBitmap::CreateCopyFromBuffer(&datos, BitmapPixelFormat::Bgra8, img.w, img.h)?;
    let motor = OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&HSTRING::from(lector))?)?;
    let leido = motor.RecognizeAsync(&mapa)?.join()?;
    let _ = mapa.Close();
    let mut v = Vec::new();
    for l in leido.Lines()? {
        let (mut texto, mut a) = (String::new(), None::<(f32, f32, f32, f32)>);
        for p in l.Words()? {
            let (t, r) = (p.Text()?.to_string_lossy(), p.BoundingRect()?);
            // En japonés cada letra llega como una «palabra»; entre palabras latinas sí va espacio.
            let latinas = texto.ends_with(|c: char| c.is_ascii_alphanumeric()) && t.starts_with(|c: char| c.is_ascii_alphanumeric());
            if !texto.is_empty() && (!pegado || latinas) {
                texto.push(' ');
            }
            texto.push_str(&t);
            let b = (r.X, r.Y, r.X + r.Width, r.Y + r.Height);
            a = Some(a.map_or(b, |a| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))));
        }
        if let Some((x, y, x2, y2)) = a {
            let n = |v: f32| (v / f).round() as i32;
            v.push(Linea { texto, rect: Rect { x: n(x), y: n(y), w: n(x2 - x), h: n(y2 - y) } });
        }
    }
    Ok(v)
}

pub fn instalar_idioma(idioma: &str) -> Result<(), String> {
    // Solo sale de esta lista fija: a la orden con permiso de administrador no llega texto de fuera.
    let (_, tag) = IDIOMAS.iter().find(|(c, _)| *c == idioma).ok_or("Ese idioma no está en la lista.")?;
    let orden = format!(
        "-NoProfile -NonInteractive -WindowStyle Hidden -Command \"try {{ Add-WindowsCapability -Online -Name 'Language.OCR~~~{tag}~0.0.1.0' -ErrorAction Stop | Out-Null; exit 0 }} catch {{ exit 1 }}\""
    );
    // Ruta completa: con permiso de administrador no se busca «powershell» en otras carpetas.
    let raiz = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let exe = HSTRING::from(format!(r"{raiz}\System32\WindowsPowerShell\v1.0\powershell.exe"));
    let orden = HSTRING::from(orden);
    let mut s = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS,
        lpVerb: w!("runas"),
        lpFile: PCWSTR(exe.as_ptr()),
        lpParameters: PCWSTR(orden.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    let mut codigo = 1u32;
    unsafe {
        ShellExecuteExW(&mut s).map_err(|_| "No se dio el permiso de administrador.".to_string())?;
        if !s.hProcess.is_invalid() {
            WaitForSingleObject(s.hProcess, INFINITE);
            let _ = GetExitCodeProcess(s.hProcess, &mut codigo);
            let _ = CloseHandle(s.hProcess);
        }
    }
    if codigo == 0 && elegir_lector(&instalados(), idioma).is_some() {
        Ok(())
    } else if codigo == 0 {
        Err("Windows lo instaló, pero hay que reiniciar el PC para que se vea.".into())
    } else {
        Err("Windows no pudo bajarlo. Revisa el internet y que Windows Update esté activo.".into())
    }
}
