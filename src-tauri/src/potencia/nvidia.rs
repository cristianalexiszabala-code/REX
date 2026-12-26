// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! CAZU v0.39: overclock suave de NVIDIA con NVML (nvml.dll, viene con el controlador).
//! Se carga en tiempo de ejecución: si no hay NVIDIA, no pasa nada. Leer no pide admin;
//! cambiar relojes y potencia sí (lo hace el ayudante, admin.rs). Nunca toca el voltaje.

use std::ffi::c_void;
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE};
use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};

type Dev = *mut c_void;
const OK: i32 = 0;
const GPU_PERDIDA: i32 = 15; // NVML_ERROR_GPU_IS_LOST: el controlador se reinició
/// Tope fijo además del 5 %: en tarjetas grandes el 5 % pasaría de lo prudente.
const TOPE_MHZ: i32 = 120;

/// Lo que había antes en cada gráfica, para devolverlo.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub struct Antes {
    pub indice: u32,
    pub reloj: i32,
    /// Límite de potencia en mW (si se cambió).
    pub potencia: Option<u32>,
}

struct Nvml {
    lib: HMODULE,
}

impl Nvml {
    fn abrir() -> Option<Nvml> {
        let w: Vec<u16> = "nvml.dll\0".encode_utf16().collect();
        // Solo desde System32 (donde lo pone el controlador), nunca de la carpeta actual.
        let lib = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
        if lib.is_null() {
            return None;
        }
        let n = Nvml { lib };
        let init: Option<unsafe extern "C" fn() -> i32> = n.f(b"nvmlInit_v2\0");
        (init.map(|f| unsafe { f() }) == Some(OK)).then_some(n)
    }
    fn f<T>(&self, nombre: &[u8]) -> Option<T> {
        let p = unsafe { GetProcAddress(self.lib, nombre.as_ptr()) }?;
        // Todas las funciones de NVML son punteros de función del mismo tamaño.
        Some(unsafe { std::mem::transmute_copy(&p) })
    }
    fn dispositivos(&self) -> Vec<(u32, Dev)> {
        let cuenta: Option<unsafe extern "C" fn(*mut u32) -> i32> = self.f(b"nvmlDeviceGetCount_v2\0");
        let por_indice: Option<unsafe extern "C" fn(u32, *mut Dev) -> i32> = self.f(b"nvmlDeviceGetHandleByIndex_v2\0");
        let (Some(cuenta), Some(por_indice)) = (cuenta, por_indice) else { return vec![] };
        let mut n = 0u32;
        if unsafe { cuenta(&mut n) } != OK {
            return vec![];
        }
        (0..n.min(8))
            .filter_map(|i| {
                let mut d: Dev = std::ptr::null_mut();
                (unsafe { por_indice(i, &mut d) } == OK).then_some((i, d))
            })
            .collect()
    }
    fn u32_de(&self, nombre: &[u8], d: Dev, extra: Option<u32>) -> Option<u32> {
        let mut v = 0u32;
        let r = match extra {
            Some(x) => self.f::<unsafe extern "C" fn(Dev, u32, *mut u32) -> i32>(nombre).map(|f| unsafe { f(d, x, &mut v) }),
            None => self.f::<unsafe extern "C" fn(Dev, *mut u32) -> i32>(nombre).map(|f| unsafe { f(d, &mut v) }),
        }?;
        (r == OK).then_some(v)
    }
    fn reloj(&self, d: Dev) -> Result<i32, i32> {
        let f: unsafe extern "C" fn(Dev, *mut i32) -> i32 = self.f(b"nvmlDeviceGetGpcClkVfOffset\0").ok_or(-1)?;
        let mut v = 0i32;
        match unsafe { f(d, &mut v) } {
            OK => Ok(v),
            e => Err(e),
        }
    }
    fn poner_reloj(&self, d: Dev, mhz: i32) -> bool {
        let f: Option<unsafe extern "C" fn(Dev, i32) -> i32> = self.f(b"nvmlDeviceSetGpcClkVfOffset\0");
        f.is_some_and(|f| unsafe { f(d, mhz) } == OK)
    }
    fn poner_potencia(&self, d: Dev, mw: u32) -> bool {
        let f: Option<unsafe extern "C" fn(Dev, u32) -> i32> = self.f(b"nvmlDeviceSetPowerManagementLimit\0");
        f.is_some_and(|f| unsafe { f(d, mw) } == OK)
    }
}

impl Drop for Nvml {
    fn drop(&mut self) {
        if let Some(f) = self.f::<unsafe extern "C" fn() -> i32>(b"nvmlShutdown\0") {
            unsafe { f() };
        }
        unsafe { FreeLibrary(self.lib) };
    }
}

/// Nombre de la primera NVIDIA (None = no hay o el controlador no trae NVML).
pub fn nombre() -> Option<String> {
    let n = Nvml::abrir()?;
    let (_, d) = *n.dispositivos().first()?;
    let f: unsafe extern "C" fn(Dev, *mut u8, u32) -> i32 = n.f(b"nvmlDeviceGetName\0")?;
    let mut b = [0u8; 96];
    if unsafe { f(d, b.as_mut_ptr(), b.len() as u32) } != OK {
        return None;
    }
    let fin = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    Some(String::from_utf8_lossy(&b[..fin]).trim().to_string()).filter(|s| !s.is_empty())
}

/// Cuánto subir: 5 % del reloj máximo, como mucho 120 MHz y dentro de lo que el driver deja.
fn subida(max_mhz: u32, tope_driver: Option<i32>) -> i32 {
    let cinco = (max_mhz as i32) * 5 / 100;
    cinco.min(TOPE_MHZ).min(tope_driver.unwrap_or(TOPE_MHZ)).max(0)
}

/// Con administrador. Sube cada NVIDIA y devuelve lo de antes y una frase para el diario.
/// Si alguna ya tenía un ajuste propio (Afterburner…), esa no se toca.
pub fn subir() -> (Vec<Antes>, String) {
    let Some(n) = Nvml::abrir() else {
        return (vec![], "Overclock: no encontré el controlador de NVIDIA".into());
    };
    let mut antes = Vec::new();
    let mut frases = Vec::new();
    for (i, d) in n.dispositivos() {
        let reloj = match n.reloj(d) {
            Ok(r) => r,
            Err(_) => {
                frases.push("tu controlador no deja cambiar el reloj (actualízalo)".to_string());
                continue;
            }
        };
        if reloj != 0 {
            frases.push(format!("ya tenías un ajuste propio de {reloj:+} MHz y no lo toqué"));
            continue;
        }
        let Some(max) = n.u32_de(b"nvmlDeviceGetMaxClockInfo\0", d, Some(0)) else { continue }; // NVML_CLOCK_GRAPHICS
        let tope = n.f::<unsafe extern "C" fn(Dev, *mut i32, *mut i32) -> i32>(b"nvmlDeviceGetGpcClkMinMaxVfOffset\0").and_then(|f| {
            let (mut a, mut b) = (0, 0);
            (unsafe { f(d, &mut a, &mut b) } == OK).then_some(b)
        });
        let mhz = subida(max, tope);
        if mhz == 0 {
            continue;
        }
        let mut a = Antes { indice: i, reloj: 0, potencia: None };
        if !n.poner_reloj(d, mhz) || n.reloj(d) != Ok(mhz) {
            n.poner_reloj(d, 0);
            frases.push("el controlador no aceptó el cambio; se queda de fábrica".into());
            continue;
        }
        // Límite de potencia +5 % (si la tarjeta deja subirlo).
        let actual = n.u32_de(b"nvmlDeviceGetPowerManagementLimit\0", d, None);
        let maximo = n.f::<unsafe extern "C" fn(Dev, *mut u32, *mut u32) -> i32>(b"nvmlDeviceGetPowerManagementLimitConstraints\0").and_then(|f| {
            let (mut a, mut b) = (0, 0);
            (unsafe { f(d, &mut a, &mut b) } == OK).then_some(b)
        });
        let mut pot = String::new();
        if let (Some(act), Some(max)) = (actual, maximo) {
            let nuevo = (act / 100 * 105).min(max);
            if nuevo > act && n.poner_potencia(d, nuevo) {
                a.potencia = Some(act);
                pot = format!(" y potencia {} → {} W", act / 1000, nuevo / 1000);
            }
        }
        frases.push(format!("reloj +{mhz} MHz{pot}"));
        antes.push(a);
    }
    let texto = if frases.is_empty() { "no encontré una gráfica NVIDIA que se pueda subir".into() } else { frases.join("; ") };
    (antes, format!("Overclock NVIDIA: {texto}"))
}

/// Con administrador. Devuelve cada gráfica a como estaba.
pub fn volver(antes: &[Antes]) {
    if antes.is_empty() {
        return;
    }
    let Some(n) = Nvml::abrir() else { return };
    let devs = n.dispositivos();
    for a in antes {
        if let Some((_, d)) = devs.iter().find(|(i, _)| *i == a.indice) {
            n.poner_reloj(*d, a.reloj);
            if let Some(p) = a.potencia {
                n.poner_potencia(*d, p);
            }
        }
    }
}

const MANUAL: u32 = 1; // NVML_FAN_POLICY_MANUAL (0 = lo lleva el controlador según la temperatura)

impl Nvml {
    fn politica(&self, d: Dev, fan: u32) -> Option<u32> {
        self.u32_de(b"nvmlDeviceGetFanControlPolicy_v2\0", d, Some(fan))
    }
    /// Vuelve a automático. Dos llamadas: en algunos controladores la primera deja la política en manual.
    fn fan_auto(&self, d: Dev, fan: u32) {
        if let Some(f) = self.f::<unsafe extern "C" fn(Dev, u32) -> i32>(b"nvmlDeviceSetDefaultFanSpeed_v2\0") {
            unsafe { f(d, fan) };
        }
        if let Some(f) = self.f::<unsafe extern "C" fn(Dev, u32, u32) -> i32>(b"nvmlDeviceSetFanControlPolicy\0") {
            unsafe { f(d, fan, 0) };
        }
    }
}

/// Ventiladores que REX puede subir y sabe devolver: (gráfica, ventilador). Deja fuera los que
/// ya llevas tú a mano (Afterburner…). En portátiles suele estar vacío: los lleva el equipo.
pub fn ventiladores_libres() -> Vec<(u32, u32)> {
    let Some(n) = Nvml::abrir() else { return vec![] };
    n.dispositivos()
        .into_iter()
        .flat_map(|(i, d)| {
            let cuantos = n.u32_de(b"nvmlDeviceGetNumFans\0", d, None).unwrap_or(0).min(8);
            (0..cuantos).filter(|&f| n.politica(d, f).is_some_and(|p| p != MANUAL)).map(|f| (i, f)).collect::<Vec<_>>()
        })
        .collect()
}

/// Con administrador. Pone esos ventiladores al 100 % y devuelve los que sí quedaron.
pub fn ventiladores_maximo(lista: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let Some(n) = Nvml::abrir() else { return vec![] };
    let devs = n.dispositivos();
    let Some(poner) = n.f::<unsafe extern "C" fn(Dev, u32, u32) -> i32>(b"nvmlDeviceSetFanSpeed_v2\0") else { return vec![] };
    lista
        .iter()
        .copied()
        .filter(|(i, fan)| {
            let Some((_, d)) = devs.iter().find(|(x, _)| x == i) else { return false };
            let ok = unsafe { poner(*d, *fan, 100) } == OK;
            if !ok {
                n.fan_auto(*d, *fan);
            }
            ok
        })
        .collect()
}

/// Con administrador. Devuelve los ventiladores al controlador.
pub fn ventiladores_auto(lista: &[(u32, u32)]) {
    if lista.is_empty() {
        return;
    }
    let Some(n) = Nvml::abrir() else { return };
    let devs = n.dispositivos();
    for (i, fan) in lista {
        if let Some((_, d)) = devs.iter().find(|(x, _)| x == i) {
            n.fan_auto(*d, *fan);
        }
    }
}

/// Temperatura más alta de las NVIDIA, o Err si el controlador se reinició (pantallazo).
pub fn vigilar() -> Result<Option<u32>, ()> {
    let Some(n) = Nvml::abrir() else { return Ok(None) };
    let f: Option<unsafe extern "C" fn(Dev, u32, *mut u32) -> i32> = n.f(b"nvmlDeviceGetTemperature\0");
    let Some(f) = f else { return Ok(None) };
    let mut max = None;
    for (_, d) in n.dispositivos() {
        let mut t = 0u32;
        match unsafe { f(d, 0, &mut t) } {
            OK => max = max.max(Some(t)),
            GPU_PERDIDA => return Err(()),
            _ => {}
        }
    }
    Ok(max)
}

#[cfg(test)]
mod pruebas {
    use super::subida;

    #[test]
    fn subida_prudente() {
        assert_eq!(subida(2000, None), 100); // 5 %
        assert_eq!(subida(3105, None), 120); // tope fijo
        assert_eq!(subida(3105, Some(90)), 90); // tope del driver
        assert_eq!(subida(3105, Some(-5)), 0);
    }
}
