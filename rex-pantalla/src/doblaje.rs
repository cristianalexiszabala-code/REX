//! Para doblar las voces: hablar por el altavoz y bajar mientras tanto el volumen SOLO del juego,
//! el mismo que se ve en el mezclador de Windows. Ni toca el juego ni su sonido.

use crate::sonido::QUEDA;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;
use windows::Win32::Foundation::CloseHandle;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree};
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::core::{Interface, Result};

fn aparatos() -> Result<IMMDeviceEnumerator> {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)
    }
}

/// Dice esto (un canal, de -1 a 1) por el altavoz de siempre y vuelve cuando acaba o cuando `seguir` dé false.
pub fn sonar(muestras: &[f32], hz: u32, seguir: impl Fn() -> bool) -> std::result::Result<(), String> {
    unsafe { tocar(muestras, hz, seguir) }.map_err(|e| format!("No pude usar el altavoz ({e})."))
}

unsafe fn tocar(muestras: &[f32], hz: u32, seguir: impl Fn() -> bool) -> Result<()> {
    unsafe {
        let c: IAudioClient = aparatos()?.GetDefaultAudioEndpoint(eRender, eConsole)?.Activate(CLSCTX_ALL, None)?;
        let f = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_PCM as u16, nChannels: 1, nSamplesPerSec: hz, nAvgBytesPerSec: hz * 2, nBlockAlign: 2, wBitsPerSample: 16, cbSize: 0 };
        c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, 2_000_000, 0, &f, None)?;
        let (cabe, r): (u32, IAudioRenderClient) = (c.GetBufferSize()?, c.GetService()?);
        let (mut resto, mut arranco) = (muestras, false);
        while seguir() {
            let lleno = c.GetCurrentPadding()?;
            let n = (cabe - lleno).min(resto.len() as u32);
            if n > 0 {
                let d = r.GetBuffer(n)? as *mut i16;
                for (i, s) in resto[..n as usize].iter().enumerate() {
                    d.add(i).write_unaligned((s.clamp(-1.0, 1.0) * 32767.0) as i16);
                }
                r.ReleaseBuffer(n, 0)?;
                resto = &resto[n as usize..];
            } else if resto.is_empty() && lleno == 0 {
                break;
            }
            if !arranco {
                c.Start()?;
                arranco = true;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        c.Stop()
    }
}

/// El juego y todos los programas que salieron de él.
unsafe fn familia(pid: u32) -> HashSet<u32> {
    let mut f = HashSet::from([pid]);
    unsafe {
        let Ok(h) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return f };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let (mut todos, mut hay) = (Vec::new(), Process32FirstW(h, &mut e).is_ok());
        while hay {
            todos.push((e.th32ParentProcessID, e.th32ProcessID));
            hay = Process32NextW(h, &mut e).is_ok();
        }
        let _ = CloseHandle(h);
        let mut antes = 0;
        while antes != f.len() {
            antes = f.len();
            for (padre, hijo) in &todos {
                if f.contains(padre) {
                    f.insert(*hijo);
                }
            }
        }
    }
    f
}

/// Un renglón del mezclador de Windows: programa, nombre fijo y su volumen.
type Renglon = (u32, String, ISimpleAudioVolume);

unsafe fn mezclador() -> Result<Vec<Renglon>> {
    unsafe {
        let mut v = Vec::new();
        let salidas = aparatos()?.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        for i in 0..salidas.GetCount()? {
            // Un aparato que falla no impide mirar los otros.
            let Ok(todas) = salidas.Item(i).and_then(|d| d.Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)).and_then(|m| m.GetSessionEnumerator()) else { continue };
            for j in 0..todas.GetCount()? {
                let Ok(s) = todas.GetSession(j).and_then(|s| s.cast::<IAudioSessionControl2>()) else { continue };
                let (Ok(pid), Ok(id), Ok(vol)) = (s.GetProcessId(), s.GetSessionIdentifier(), s.cast::<ISimpleAudioVolume>()) else { continue };
                let nombre = id.to_string().unwrap_or_default();
                CoTaskMemFree(Some(id.0 as *const _));
                v.push((pid, nombre, vol));
            }
        }
        Ok(v)
    }
}

/// El volumen del juego, bajado. Al soltarlo (drop) vuelve a como estaba, salvo que la persona lo haya movido.
///
/// Windows recuerda el volumen de cada programa aunque se cierre: si REX muriera aquí, el juego quedaría bajito.
/// Por eso se apunta en `libro` antes de bajarlo, y `devolver_volumen` arregla lo que haya quedado.
pub struct Bajito {
    libro: PathBuf,
    tocados: Vec<(String, f32, f32, ISimpleAudioVolume)>,
}

const IGUAL: f32 = 0.02;

impl Bajito {
    /// `a` = parte del volumen que queda, de 0.05 a 1: en silencio total REX tampoco oiría la frase siguiente.
    pub fn poner(pid: u32, a: f32, libro: &Path) -> std::result::Result<Self, String> {
        unsafe {
            let a = a.clamp(0.05, 1.0);
            let f = familia(pid);
            let mut b = Bajito { libro: libro.into(), tocados: vec![] };
            for (p, id, vol) in mezclador().map_err(|e| e.to_string())? {
                let Ok(antes) = vol.GetMasterVolume() else { continue };
                if f.contains(&p) && antes > IGUAL {
                    b.tocados.push((id, antes, antes * a, vol));
                }
            }
            let mut l = crate::libro::leer(libro);
            for (id, antes, puesto, _) in &b.tocados {
                // Si ya estaba apuntado, lo de entonces es lo bueno.
                if !l.iter().any(|x| x.0 == *id) {
                    l.push((id.clone(), *antes, *puesto));
                }
            }
            crate::libro::guardar(libro, &l).map_err(|e| e.to_string())?;
            b.mover(|antes, puesto, paso| antes + (puesto - antes) * paso);
            if !b.tocados.is_empty() {
                QUEDA.store(a.to_bits(), Ordering::Relaxed);
            }
            Ok(b)
        }
    }

    /// En 80 ms y no de golpe, que se nota.
    fn mover(&self, cuanto: impl Fn(f32, f32, f32) -> f32) {
        for paso in 1..=4 {
            for (_, antes, puesto, vol) in &self.tocados {
                let _ = unsafe { vol.SetMasterVolume(cuanto(*antes, *puesto, paso as f32 / 4.0), std::ptr::null()) };
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

impl Drop for Bajito {
    fn drop(&mut self) {
        QUEDA.store(1f32.to_bits(), Ordering::Relaxed);
        let mut hechos = Vec::new();
        self.tocados.retain(|(id, _, puesto, vol)| match unsafe { vol.GetMasterVolume() } {
            Ok(v) if (v - puesto).abs() < IGUAL => true,
            // Lo movió la persona: se respeta. Si no contesta, queda apuntado para después.
            Ok(_) => {
                hechos.push(id.clone());
                false
            }
            Err(_) => false,
        });
        self.mover(|antes, puesto, paso| puesto + (antes - puesto) * paso);
        for (id, antes, _, vol) in &self.tocados {
            if unsafe { vol.GetMasterVolume() }.is_ok_and(|v| (v - antes).abs() < IGUAL) {
                hechos.push(id.clone());
            }
        }
        let mut l = crate::libro::leer(&self.libro);
        l.retain(|x| !hechos.contains(&x.0));
        let _ = crate::libro::guardar(&self.libro, &l);
    }
}

/// Devuelve el volumen de los juegos que quedaron bajitos por un cierre a la fuerza. Solo alcanza a los que estén abiertos;
/// los demás siguen apuntados. true = ya no queda ninguno. No llamarlo mientras haya un `Bajito`.
pub fn devolver_volumen(libro: &Path) -> bool {
    QUEDA.store(1f32.to_bits(), Ordering::Relaxed);
    let mut l = crate::libro::leer(libro);
    if l.is_empty() {
        return true;
    }
    let Ok(hay) = (unsafe { mezclador() }) else { return false };
    l.retain(|(id, antes, puesto)| {
        let mut falta = true;
        for (_, _, vol) in hay.iter().filter(|h| h.1 == *id) {
            unsafe {
                let Ok(v) = vol.GetMasterVolume() else { continue };
                falta = (v - puesto).abs() < IGUAL && vol.SetMasterVolume(*antes, std::ptr::null()).is_err();
            }
        }
        falta
    });
    let _ = crate::libro::guardar(libro, &l);
    l.is_empty()
}
