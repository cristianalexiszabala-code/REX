//! Atajos globales (RegisterHotKey): funcionan con el juego delante y no miran las demás teclas.

use std::sync::mpsc::channel;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;

pub struct Teclas {
    hilo: u32,
    fin: Option<std::thread::JoinHandle<()>>,
}

impl Teclas {
    pub fn escuchar(atajos: Vec<(bool, bool, bool, u32)>, al_pulsar: impl Fn(usize) + Send + 'static) -> Result<Self, Vec<usize>> {
        let (tx, rx) = channel();
        let fin = std::thread::spawn(move || unsafe {
            // Crea la cola de mensajes antes de avisar: así el WM_QUIT de «drop» nunca se pierde.
            let mut m = MSG::default();
            let _ = PeekMessageW(&mut m, None, WM_USER, WM_USER, PM_NOREMOVE);
            let mut malos = vec![];
            for (n, (ctrl, alt, shift, vk)) in atajos.iter().enumerate() {
                let mut mods = MOD_NOREPEAT;
                for (si, x) in [(ctrl, MOD_CONTROL), (alt, MOD_ALT), (shift, MOD_SHIFT)] {
                    if *si {
                        mods |= x;
                    }
                }
                if RegisterHotKey(None, n as i32 + 1, mods, *vk).is_err() {
                    malos.push(n);
                }
            }
            let seguir = malos.is_empty();
            let _ = tx.send((GetCurrentThreadId(), malos));
            while seguir && GetMessageW(&mut m, None, 0, 0).0 > 0 {
                if m.message == WM_HOTKEY && m.wParam.0 >= 1 {
                    al_pulsar(m.wParam.0 - 1);
                }
            }
            for n in 0..atajos.len() {
                let _ = UnregisterHotKey(None, n as i32 + 1);
            }
        });
        match rx.recv() {
            Ok((hilo, malos)) if malos.is_empty() => Ok(Teclas { hilo, fin: Some(fin) }),
            Ok((_, malos)) => {
                let _ = fin.join();
                Err(malos)
            }
            Err(_) => Err(vec![]),
        }
    }
}

impl Drop for Teclas {
    fn drop(&mut self) {
        let _ = unsafe { PostThreadMessageW(self.hilo, WM_QUIT, WPARAM(0), LPARAM(0)) };
        // Se espera para poder registrar los mismos atajos justo después. Si se suelta desde su propio hilo, no.
        if let Some(f) = self.fin.take().filter(|f| f.thread().id() != std::thread::current().id()) {
            let _ = f.join();
        }
    }
}
