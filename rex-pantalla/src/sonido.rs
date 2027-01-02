//! Oír solo lo que suena en el juego (WASAPI «process loopback»), sin tocarlo y sin micrófono.
//! Incluye los programas que abra el juego; lo demás (música del PC, Discord, la voz de REX) no entra.

use std::mem::ManuallyDrop;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{Sender, channel};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0};
use windows::Win32::System::Com::{BLOB, COINIT_MULTITHREADED, CoInitializeEx};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{Interface, Ref, Result, implement};

const HZ: usize = crate::HZ as usize;

/// Parte del volumen que `Bajito` le dejó al juego (bits de un f32). Windows nos da el sonido ya bajado: aquí se vuelve a subir,
/// o no se entendería lo que digan mientras REX habla.
pub(crate) static QUEDA: AtomicU32 = AtomicU32::new(1f32.to_bits());

/// Mientras exista, oye. Al soltarlo (drop) para y espera a que acabe.
pub struct Oido {
    parar: Arc<AtomicBool>,
    hilo: Option<std::thread::JoinHandle<()>>,
}

impl Oido {
    /// Oye el programa `pid` y los que haya abierto. `al_oir` recibe trozos de 16 kHz, un canal, de -1 a 1,
    /// en un hilo propio: que solo copie y vuelva. Si el juego calla, llegan ceros al mismo ritmo.
    pub fn abrir(pid: u32, al_oir: impl FnMut(&[f32]) + Send + 'static) -> std::result::Result<Self, String> {
        let parar = Arc::new(AtomicBool::new(false));
        let (tx, rx) = channel();
        let p = parar.clone();
        let hilo = std::thread::Builder::new()
            .name("rex-oido".into())
            .spawn(move || {
                if let Err(e) = unsafe { oir(pid, al_oir, &p, &tx) } {
                    let _ = tx.send(Err(e));
                }
            })
            .map_err(|e| e.to_string())?;
        match rx.recv_timeout(Duration::from_secs(6)) {
            Ok(Ok(())) => Ok(Oido { parar, hilo: Some(hilo) }),
            Ok(Err(e)) => Err(format!("No pude oír el juego ({e}). Hace falta Windows 10 (2004) o más nuevo.")),
            Err(_) => {
                parar.store(true, Ordering::Release);
                Err("Windows no respondió al pedirle el sonido del juego.".into())
            }
        }
    }
}

impl Drop for Oido {
    fn drop(&mut self) {
        self.parar.store(true, Ordering::Release);
        if let Some(h) = self.hilo.take() {
            let _ = h.join();
        }
    }
}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct Aviso(Sender<()>);

impl IActivateAudioInterfaceCompletionHandler_Impl for Aviso_Impl {
    fn ActivateCompleted(&self, _: Ref<IActivateAudioInterfaceAsyncOperation>) -> Result<()> {
        let _ = self.0.send(());
        Ok(())
    }
}

unsafe fn cliente(pid: u32) -> Result<IAudioClient> {
    unsafe {
        let mut p = AUDIOCLIENT_ACTIVATION_PARAMS {
            ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
                ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                    TargetProcessId: pid,
                    ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
                },
            },
        };
        // Sin soltar: el PROPVARIANT liberaría con CoTaskMemFree algo que está en la pila.
        let v = ManuallyDrop::new(PROPVARIANT {
            Anonymous: PROPVARIANT_0 {
                Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 {
                    vt: VT_BLOB,
                    Anonymous: PROPVARIANT_0_0_0 { blob: BLOB { cbSize: size_of_val(&p) as u32, pBlobData: (&raw mut p).cast() } },
                    ..Default::default()
                }),
            },
        });
        let (tx, rx) = channel();
        let aviso: IActivateAudioInterfaceCompletionHandler = Aviso(tx).into();
        let op = ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, &IAudioClient::IID, Some(&*v), &aviso)?;
        // Hay que esperar siempre: Windows lee `p` hasta que avisa.
        let _ = rx.recv();
        let (mut hr, mut que) = (Default::default(), None);
        op.GetActivateResult(&mut hr, &mut que)?;
        hr.ok()?;
        que.ok_or_else(windows::core::Error::empty)?.cast()
    }
}

struct Evento(HANDLE);
impl Drop for Evento {
    fn drop(&mut self) {
        let _ = unsafe { CloseHandle(self.0) };
    }
}

unsafe fn oir(pid: u32, mut al_oir: impl FnMut(&[f32]), parar: &AtomicBool, listo: &Sender<Result<()>>) -> Result<()> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let c = cliente(pid)?;
        // Este aparato no dice su formato: se pide el que se quiere y Windows convierte.
        let f = WAVEFORMATEX {
            wFormatTag: WAVE_FORMAT_PCM as u16,
            nChannels: 1,
            nSamplesPerSec: HZ as u32,
            nAvgBytesPerSec: HZ as u32 * 2,
            nBlockAlign: 2,
            wBitsPerSample: 16,
            cbSize: 0,
        };
        let modo = AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY;
        c.Initialize(AUDCLNT_SHAREMODE_SHARED, modo, 2_000_000, 0, &f, None)?;
        let ev = Evento(CreateEventW(None, false, false, None)?);
        c.SetEventHandle(ev.0)?;
        let cap: IAudioCaptureClient = c.GetService()?;
        c.Start()?;
        let _ = listo.send(Ok(()));
        let (mut trozo, mut ultimo) = (Vec::<f32>::new(), Instant::now());
        while !parar.load(Ordering::Acquire) {
            let _ = WaitForSingleObject(ev.0, 100);
            trozo.clear();
            while cap.GetNextPacketSize()? > 0 {
                let (mut d, mut n, mut marcas) = (std::ptr::null_mut(), 0, 0);
                cap.GetBuffer(&mut d, &mut n, &mut marcas, None, None)?;
                if marcas & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || d.is_null() {
                    trozo.resize(trozo.len() + n as usize, 0.0);
                } else {
                    trozo.extend(std::slice::from_raw_parts(d as *const i16, n as usize).iter().map(|s| *s as f32 / 32768.0));
                }
                cap.ReleaseBuffer(n)?;
            }
            // Si el juego no tiene nada abierto no llega nada: sin estos ceros, la última frase no acabaría nunca.
            if trozo.is_empty() {
                if ultimo.elapsed() < Duration::from_millis(200) {
                    continue;
                }
                trozo.resize((ultimo.elapsed().as_millis() as usize * HZ / 1000).min(HZ), 0.0);
            }
            let queda = f32::from_bits(QUEDA.load(Ordering::Relaxed));
            if queda < 1.0 {
                trozo.iter_mut().for_each(|s| *s = (*s / queda).clamp(-1.0, 1.0));
            }
            ultimo = Instant::now();
            al_oir(&trozo);
        }
        let _ = c.Stop();
        Ok(())
    }
}
