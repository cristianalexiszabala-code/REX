// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Ventiladores del portátil al máximo, con el control que ya trae cada marca.
//!
//! Solo se usa lo que el fabricante dejó en Windows (WMI o su propio controlador): REX no
//! instala controladores ni escribe en el chip del equipo. Lo que hace es lo mismo que la
//! tecla o el programa de la marca, y nunca pide MENOS ventilador que el automático.
//! - Acer (Nitro, Predator): `AcerGamingFunction`, ventiladores en «máximo» y vuelta a «automático».
//! - Lenovo (Legion, LOQ): `LENOVO_GAMEZONE_DATA`, modo Rendimiento (lo mismo que Fn+Q).
//! - ASUS (ROG, TUF, Vivobook): controlador ATKACPI, el modo más fuerte que tenga (lo mismo que MyASUS).
//!
//! HP queda fuera a propósito: el controlador de Linux avisa que en algunos Victus quitar el
//! máximo deja los ventiladores PARADOS con el equipo cargado (hp-wmi.c, placa 8A3D).
//!
//! Valores tomados de la documentación y los controladores de Linux (acer-wmi, lenovo-wmi-gamezone,
//! asus-wmi). `poner` y `volver` necesitan administrador.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Via {
    Acer,
    Lenovo,
    Asus,
}

/// Cómo estaban los ventiladores antes de tocarlos.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Antes {
    pub via: Via,
    /// Acer: modo de cada ventilador (procesador, gráfica; 0 = no tiene). Lenovo: modo. ASUS: (dispositivo, modo).
    pub a: u32,
    pub b: u32,
}

#[derive(Debug, Clone, Default)]
pub struct Portatil {
    pub modelo: String,
    pub via: Option<Via>,
    /// Qué hará REX, o por qué no puede y qué hacer a mano.
    pub detalle: String,
}

const ACER_AUTO: u32 = 1;
const ACER_MAXIMO: u32 = 2;
const LENOVO_RENDIMIENTO: u32 = 3;
const ASUS_MODO: u32 = 0x0012_0075;
const ASUS_MODO_VIVO: u32 = 0x0011_0019;

/// Orden de Acer: qué ventiladores (bit 0 procesador, bit 3 gráfica) y el modo de cada uno.
fn acer_orden(cpu: u32, gpu: u32) -> u64 {
    let mut o = 0u64;
    if cpu != 0 {
        o |= 1 | u64::from(cpu & 3) << 16;
    }
    if gpu != 0 {
        o |= 1 << 3 | u64::from(gpu & 3) << 22;
    }
    o
}

/// Modo que contestó Acer (None si dice que hubo error o no es un modo conocido).
fn acer_modo(salida: u64, gpu: bool) -> Option<u32> {
    let modo = (salida >> if gpu { 14 } else { 8 } & 3) as u32;
    (salida & 0xff == 0 && modo != 0).then_some(modo)
}

/// Modos de ASUS que se prueban, del más fuerte al menos. Vivobook y Zenbook: 3 = ventiladores a
/// toda velocidad (no todos lo traen) y 2 = Rendimiento. El resto: 1 = Turbo.
fn asus_fuertes(dispositivo: u32) -> &'static [u32] {
    if dispositivo == ASUS_MODO_VIVO { &[3, 2] } else { &[1] }
}

/// Modo que contestó ASUS. Los 8 bits de abajo son el modo; los de arriba dicen que existe y
/// cambian con el modelo (ROG 0x0001, Vivobook 0x0007, 0x0013, 0x0A07…). Negativo = no lo tiene.
fn asus_modo(r: u32) -> Option<u32> {
    (r as i32 >= 0x1_0000 && r & 0xff <= 3).then_some(r & 0xff)
}

/// Qué decir según la marca cuando REX no puede.
fn a_mano(marca: &str) -> &'static str {
    let m = marca.to_lowercase();
    if m.contains("hp") || m.contains("hewlett") {
        "En HP REX no lo toca: en algunos modelos, al quitar el máximo los ventiladores se quedan parados. Hazlo en OMEN Gaming Hub › Rendimiento › Ventiladores › Máximo."
    } else if m.contains("micro-star") || m.contains("msi") {
        "En MSI ponlos al máximo con Fn + flecha arriba (Cooler Boost) o en MSI Center."
    } else if m.contains("dell") || m.contains("alienware") {
        "En Dell y Alienware se cambia en Alienware Command Center o MyDell, o con Fn + F1 si tu modelo trae la tecla G."
    } else if m.contains("gigabyte") || m.contains("aorus") {
        "En Gigabyte se cambia en Gigabyte Control Center."
    } else {
        "Tu equipo no deja que otros programas manejen los ventiladores. Mira si trae su propia aplicación o una tecla con un ventilador."
    }
}

#[cfg(not(windows))]
pub fn revisar() -> Portatil {
    Portatil { detalle: "Solo en Windows.".into(), ..Default::default() }
}

#[cfg(windows)]
pub use win::{leer, poner, revisar, volver};

#[cfg(windows)]
mod win {
    use super::*;
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Storage::FileSystem::{CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoSetProxyBlanket, EOAC_NONE,
        RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
    };
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};
    use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
    use windows::Win32::System::Variant::{VARIANT, VT_BSTR};
    use windows::Win32::System::Wmi::*;
    use windows::core::{BSTR, PCWSTR, w};

    fn bios(valor: PCWSTR) -> String {
        let mut b = [0u16; 128];
        let mut n = size_of_val(&b) as u32;
        let r = unsafe {
            RegGetValueW(HKEY_LOCAL_MACHINE, w!(r"HARDWARE\DESCRIPTION\System\BIOS"), valor, RRF_RT_REG_SZ, None, Some(b.as_mut_ptr().cast()), Some(&mut n))
        };
        if r.is_err() {
            return String::new();
        }
        String::from_utf16_lossy(&b[..(n as usize / 2).saturating_sub(1)]).trim().to_string()
    }

    /// Mira qué control trae el portátil. No cambia nada y no pide administrador.
    pub fn revisar() -> Portatil {
        let marca = bios(w!("SystemManufacturer"));
        let producto = bios(w!("SystemProductName"));
        // En Lenovo el nombre que la gente conoce («Legion 5…») va en SystemVersion.
        let nombre = if marca.eq_ignore_ascii_case("lenovo") { bios(w!("SystemVersion")) } else { producto };
        let m = marca.to_lowercase();
        let via = if m.contains("acer") {
            Wmi::abrir().filter(|x| x.hay("AcerGamingFunction")).map(|_| Via::Acer)
        } else if m.contains("lenovo") {
            Wmi::abrir().filter(|x| x.hay("LENOVO_GAMEZONE_DATA")).map(|_| Via::Lenovo)
        } else if m.contains("asus") {
            Atk::abrir().and_then(|a| a.modo()).map(|_| Via::Asus)
        } else {
            None
        };
        let detalle = match via {
            Some(Via::Acer) => "Ventiladores al máximo con el control de Acer, y de vuelta a automático al terminar.".into(),
            Some(Via::Lenovo) => "Modo Rendimiento de Lenovo (como Fn+Q): ventiladores y potencia al máximo que permite tu portátil.".into(),
            Some(Via::Asus) => "El modo más fuerte de ASUS, el mismo de MyASUS: ventiladores y potencia al máximo que permite tu portátil.".into(),
            None if m.contains("asus") => match Atk::abrir() {
                None => "No encontré el controlador de ASUS. Instala MyASUS (trae «ASUS System Control Interface»), reinicia y vuelve a mirar.".into(),
                Some(k) => format!(
                    "Tu ASUS no deja cambiar el modo desde aquí (contestó {:X?} y {:X?}). Cámbialo con Fn + F o en MyASUS.",
                    k.pedir(b"DSTS", ASUS_MODO, 0),
                    k.pedir(b"DSTS", ASUS_MODO_VIVO, 0)
                ),
            },
            None => a_mano(&marca).into(),
        };
        Portatil { modelo: format!("{marca} {nombre}").trim().to_string(), via, detalle }
    }

    /// Lee cómo están (para guardarlo ANTES de cambiar nada). `Err` = frase para el usuario.
    pub fn leer(via: Via) -> Result<Antes, String> {
        let no = |q: &str| format!("Ventiladores: {q} no contestó; se quedan como estaban");
        match via {
            Via::Acer => {
                let w = Wmi::abrir().ok_or_else(|| no("Acer"))?;
                let modo = |i: u32, gpu| w.llamar("AcerGamingFunction", "GetGamingFanBehavior", Some(("gmInput", Dato::U32(i))), "gmOutput").and_then(|s| acer_modo(s, gpu));
                let (a, b) = (modo(1, false).unwrap_or(0), modo(1 << 3, true).unwrap_or(0));
                if a == 0 && b == 0 { Err(no("Acer")) } else { Ok(Antes { via, a, b }) }
            }
            Via::Lenovo => {
                let w = Wmi::abrir().ok_or_else(|| no("Lenovo"))?;
                if w.llamar("LENOVO_GAMEZONE_DATA", "IsSupportSmartFan", None, "Data").unwrap_or(0) == 0 {
                    return Err("Ventiladores: tu Lenovo no trae el modo Rendimiento; se quedan como estaban".into());
                }
                let a = w.llamar("LENOVO_GAMEZONE_DATA", "GetSmartFanMode", None, "Data").ok_or_else(|| no("Lenovo"))? as u32;
                match a {
                    1..=3 => Ok(Antes { via, a, b: 0 }),
                    // 254 (Extremo) y 255 (Personalizado): el usuario ya eligió algo suyo.
                    _ => Err("Ventiladores: ya tienes un modo propio en tu Lenovo y no lo toqué".into()),
                }
            }
            Via::Asus => {
                let (a, b) = Atk::abrir().and_then(|a| a.modo()).ok_or_else(|| no("ASUS"))?;
                Ok(Antes { via, a, b })
            }
        }
    }

    /// Al máximo. Con administrador, y con `antes` ya guardado en sitio seguro.
    pub fn poner(antes: &Antes) -> Result<String, String> {
        let no = || "Ventiladores: tu equipo no aceptó el cambio; se quedan como estaban".to_string();
        match antes.via {
            Via::Acer => {
                let max = |x| if x == 0 { 0 } else { ACER_MAXIMO };
                acer(max(antes.a), max(antes.b)).ok_or_else(no)?;
                if leer(Via::Acer).is_ok_and(|d| d.a == ACER_MAXIMO || d.b == ACER_MAXIMO) {
                    Ok("Ventiladores: al máximo (Acer)".into())
                } else {
                    let _ = acer(antes.a, antes.b);
                    Err(no())
                }
            }
            Via::Lenovo => {
                if antes.a != LENOVO_RENDIMIENTO && !lenovo(LENOVO_RENDIMIENTO) {
                    let _ = lenovo(antes.a);
                    return Err(no());
                }
                Ok("Ventiladores: modo Rendimiento de Lenovo".into())
            }
            Via::Asus => {
                if antes.b == asus_fuertes(antes.a)[0] {
                    return Ok("Ventiladores: ya los tenías en el modo más fuerte de ASUS y así se quedan al terminar".into());
                }
                let k = Atk::abrir().ok_or_else(no)?;
                for &m in asus_fuertes(antes.a) {
                    // El 3 solo cuenta si al leerlo sigue ahí: hay modelos que lo aceptan y no lo ponen.
                    if k.poner(antes.a, m) && (m != 3 || k.leer(antes.a) == Some(3)) {
                        return Ok(match m {
                            3 => "Ventiladores: a toda velocidad (ASUS)",
                            2 => "Ventiladores: modo Rendimiento de ASUS",
                            _ => "Ventiladores: modo Turbo de ASUS",
                        }
                        .into());
                    }
                }
                k.poner(antes.a, antes.b);
                Err(no())
            }
        }
    }

    /// Devuelve el control. Si el usuario cambió el modo mientras tanto, se respeta lo suyo.
    pub fn volver(antes: &Antes) -> bool {
        match antes.via {
            Via::Acer => match leer(Via::Acer) {
                Ok(d) if d.a != ACER_MAXIMO && d.b != ACER_MAXIMO => true,
                // Si no aceptan el modo de antes, automático: nunca se dejan a medias.
                _ => acer(antes.a, antes.b).or_else(|| acer(antes.a.min(ACER_AUTO), antes.b.min(ACER_AUTO))).is_some(),
            },
            Via::Lenovo => match leer(Via::Lenovo) {
                Ok(d) if d.a != LENOVO_RENDIMIENTO => true,
                Ok(_) => antes.a == LENOVO_RENDIMIENTO || lenovo(antes.a),
                Err(_) => false,
            },
            // El modo leído no es de fiar en todos los ASUS: se devuelve siempre el de antes.
            Via::Asus => Atk::abrir().is_some_and(|k| k.poner(antes.a, antes.b)),
        }
    }

    /// Some solo si Acer dice que lo hizo.
    fn acer(cpu: u32, gpu: u32) -> Option<()> {
        let r = Wmi::abrir()?.llamar("AcerGamingFunction", "SetGamingFanBehavior", Some(("gmInput", Dato::U64(acer_orden(cpu, gpu)))), "gmOutput")?;
        (r & 0xff == 0).then_some(())
    }

    fn lenovo(modo: u32) -> bool {
        let Some(w) = Wmi::abrir() else { return false };
        // Este método no devuelve nada: se comprueba leyendo.
        w.llamar("LENOVO_GAMEZONE_DATA", "SetSmartFanMode", Some(("Data", Dato::U32(modo))), "");
        w.llamar("LENOVO_GAMEZONE_DATA", "GetSmartFanMode", None, "Data") == Some(modo.into())
    }

    enum Dato {
        U32(u32),
        /// WMI pasa los enteros de 64 bits como texto.
        U64(u64),
    }

    /// El texto de un VARIANT (None si es un número u otra cosa).
    fn texto(v: &VARIANT) -> Option<String> {
        (v.vt() == VT_BSTR).then(|| unsafe { String::from_utf16_lossy(&v.Anonymous.Anonymous.Anonymous.bstrVal) })
    }

    struct Wmi(IWbemServices);

    impl Wmi {
        fn abrir() -> Option<Wmi> {
            Wmi::en(r"ROOT\WMI")
        }
        fn en(espacio: &str) -> Option<Wmi> {
            unsafe {
                // Si el hilo ya tenía COM de otra forma, sirve igual.
                let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
                let l: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
                let vacio = BSTR::new();
                let s = l.ConnectServer(&BSTR::from(espacio), &vacio, &vacio, &vacio, WBEM_FLAG_CONNECT_USE_MAX_WAIT.0, &vacio, None).ok()?;
                CoSetProxyBlanket(&s, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, None, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE).ok()?;
                Some(Wmi(s))
            }
        }
        fn clase(&self, clase: &str) -> Option<IWbemClassObject> {
            let mut c = None;
            unsafe { self.0.GetObject(&BSTR::from(clase), WBEM_GENERIC_FLAG_TYPE(0), None, Some(&mut c), None).ok()? };
            c
        }
        fn hay(&self, clase: &str) -> bool {
            self.clase(clase).is_some()
        }
        /// Llama a un método del primer equipo de esa clase. `None` = no se pudo.
        fn llamar(&self, clase: &str, metodo: &str, entra: Option<(&str, Dato)>, sale: &str) -> Option<u64> {
            let (nombre, a16) = (BSTR::from(metodo), |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>());
            unsafe {
                let lista = self.0.CreateInstanceEnum(&BSTR::from(clase), WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY, None).ok()?;
                CoSetProxyBlanket(&lista, RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE, None, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE, None, EOAC_NONE).ok()?;
                let mut uno = [None];
                let mut n = 0;
                lista.Next(5_000, &mut uno, &mut n).ok().ok()?;
                let equipo = uno[0].take()?;
                let mut ruta = VARIANT::default();
                equipo.Get(w!("__PATH"), 0, &mut ruta, None, None).ok()?;
                let ruta = BSTR::from(texto(&ruta)?);

                let params = match entra {
                    None => None,
                    Some((campo, dato)) => {
                        let mut firma = None;
                        self.clase(clase)?.GetMethod(PCWSTR(a16(metodo).as_ptr()), 0, &mut firma, std::ptr::null_mut()).ok()?;
                        let p = firma?.SpawnInstance(0).ok()?;
                        let v = match dato {
                            Dato::U32(x) => VARIANT::from(x as i32),
                            Dato::U64(x) => VARIANT::from(BSTR::from(x.to_string())),
                        };
                        p.Put(PCWSTR(a16(campo).as_ptr()), 0, &v, 0).ok()?;
                        Some(p)
                    }
                };
                let mut salida = None;
                self.0.ExecMethod(&ruta, &nombre, WBEM_GENERIC_FLAG_TYPE(0), None, params.as_ref(), Some(&mut salida), None).ok()?;
                if sale.is_empty() {
                    return Some(0);
                }
                let mut v = VARIANT::default();
                salida?.Get(PCWSTR(a16(sale).as_ptr()), 0, &mut v, None, None).ok()?;
                // 32 bits llega como número con signo; 64 bits, como texto.
                match texto(&v) {
                    Some(t) => t.parse().ok(),
                    None => i32::try_from(&v).ok().map(|x| u64::from(x as u32)),
                }
            }
        }
    }

    /// El equipo de GitHub no trae Acer ni Lenovo: se prueba el mismo camino con una clase de Windows.
    #[test]
    fn wmi_llama_un_metodo() {
        let w = Wmi::en(r"ROOT\CIMV2").expect("WMI no abrió");
        assert!(w.hay("Win32_Process") && !w.hay("REX_NoExiste"));
        assert!(w.llamar("Win32_Process", "GetOwner", None, "ReturnValue").is_some());
        assert_eq!(w.llamar("Win32_Process", "NoExiste", None, "ReturnValue"), None);
        println!("{:?}", revisar());
    }

    /// Controlador ATKACPI de ASUS (viene con «ASUS System Control Interface»).
    struct Atk(HANDLE);
    impl Drop for Atk {
        fn drop(&mut self) {
            let _ = unsafe { CloseHandle(self.0) };
        }
    }
    impl Atk {
        fn abrir() -> Option<Atk> {
            const LEER_Y_ESCRIBIR: u32 = 0xC000_0000;
            unsafe { CreateFileW(w!(r"\\.\ATKACPI"), LEER_Y_ESCRIBIR, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, None) }.ok().map(Atk)
        }
        fn pedir(&self, metodo: &[u8; 4], dispositivo: u32, valor: u32) -> Option<u32> {
            let mut e = Vec::with_capacity(16);
            e.extend_from_slice(metodo);
            for x in [8, dispositivo, valor] {
                e.extend_from_slice(&x.to_le_bytes());
            }
            let mut s = [0u32; 4];
            let mut n = 0;
            unsafe { DeviceIoControl(self.0, 0x0022_240C, Some(e.as_ptr().cast()), e.len() as u32, Some(s.as_mut_ptr().cast()), 16, Some(&mut n), None) }.ok()?;
            Some(s[0])
        }
        /// (dispositivo, modo) del que tenga este portátil.
        fn modo(&self) -> Option<(u32, u32)> {
            [ASUS_MODO, ASUS_MODO_VIVO].into_iter().find_map(|d| Some((d, self.leer(d)?)))
        }
        fn leer(&self, dispositivo: u32) -> Option<u32> {
            asus_modo(self.pedir(b"DSTS", dispositivo, 0)?)
        }
        fn poner(&self, dispositivo: u32, modo: u32) -> bool {
            self.pedir(b"DEVS", dispositivo, modo) == Some(1)
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn ordenes_de_acer() {
        // Las mismas que usan los programas para Predator y Nitro.
        assert_eq!(acer_orden(ACER_AUTO, ACER_AUTO), 0x41_0009);
        assert_eq!(acer_orden(ACER_MAXIMO, ACER_MAXIMO), 0x82_0009);
        assert_eq!(acer_orden(ACER_MAXIMO, 0), 0x2_0001);
        assert_eq!(acer_modo(0x200, false), Some(ACER_MAXIMO));
        assert_eq!(acer_modo(0x4000, true), Some(ACER_AUTO));
        assert_eq!(acer_modo(0x201, false), None); // error
        assert_eq!(acer_modo(0, false), None);
    }

    #[test]
    fn asus_y_marcas_a_mano() {
        // Respuestas reales de varios Vivobook (lista de correo de Linux, asus-wmi, octubre de 2024).
        assert_eq!([0x13_0000, 0x07_0001, 0x02_0002, 0x0A07_0000, 0x01_0002].map(asus_modo), [Some(0), Some(1), Some(2), Some(0), Some(2)]);
        assert_eq!(asus_modo(0x2A07_0003), Some(3)); // Vivobook S 16 M3607HA con los ventiladores a toda velocidad
        assert_eq!([0, 0xFFFF_FFFE, 0x07_0009].map(asus_modo), [None; 3]);
        assert_eq!((asus_fuertes(ASUS_MODO), asus_fuertes(ASUS_MODO_VIVO)), (&[1][..], &[3, 2][..]));
        assert!(a_mano("HP").contains("OMEN"));
        assert!(a_mano("Micro-Star International Co., Ltd.").contains("Cooler Boost"));
        assert!(a_mano("Beelink").contains("aplicación"));
    }
}
