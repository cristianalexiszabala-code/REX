// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! CAZU v0.39: perfil «Potencia máxima» del acelerador (encima de «Extremo»).
//!
//! Regla de Qol: REX avisa, el usuario decide. `potencia_revisar` dice qué extras sirven en
//! este equipo y por qué no los demás; solo se aplica lo que el usuario marca, y todo se
//! deshace al cerrar el juego.
//! - nucleos: el juego va primero a los núcleos rápidos (núcleos P de Intel o el CCD con
//!   3D V-Cache de los Ryzen X3D) con CPU sets, como Process Lasso. Sin administrador.
//! - oc: gráfica NVIDIA dedicada +5 % de reloj (tope +120 MHz) y +5 % de límite de potencia,
//!   sin tocar el voltaje. Solo en torre, o portátil enchufado. Lo pone el ayudante de
//!   administrador (admin.rs → nvidia.rs) y lo quita al cerrar el juego, si la gráfica pasa
//!   de 85 °C o si el controlador se reinicia.
//!
//! Gancho para AMD (hilo aparte, ADLX): añadir `amd.rs` con las mismas funciones que
//! `nvidia.rs` (`nombre`, `subir`, `volver`, `temperatura`, `perdida`) y sumarlo en
//! `revisar` y en admin.rs donde dice «AMD».

#[cfg(windows)]
pub mod nvidia;
pub mod amd;
pub mod mantener;

use serde::Serialize;

/// Un extra de «Potencia máxima» y si este equipo lo puede usar.
#[derive(Serialize)]
pub struct Extra {
    id: &'static str,
    nombre: &'static str,
    que_hace: &'static str,
    disponible: bool,
    /// Por qué está apagado o qué hará exactamente en este equipo.
    detalle: String,
}

#[derive(Serialize, Default, Clone)]
pub struct Equipo {
    /// PC de escritorio (sin batería).
    pub torre: bool,
    /// None = no se sabe (sin batería o Windows no lo dice).
    pub enchufado: Option<bool>,
    /// Gráfica NVIDIA dedicada que se puede subir (nombre).
    pub nvidia: Option<String>,
    pub nucleos_rapidos: usize,
    pub nucleos_total: usize,
    /// "hibrido" (Intel P+E), "x3d" (Ryzen con 3D V-Cache en un CCD) o "".
    pub cpu: &'static str,
    /// Radeon vistas por ADLX (amd.rs).
    pub amd: amd::EstadoAmd,
}

impl Equipo {
    /// Overclock solo en torre, o en portátil enchufado (con gráfica dedicada, que ya es NVIDIA).
    pub fn oc_permitido(&self) -> Result<(), String> {
        if self.nvidia.is_none() {
            return Err("Necesita una gráfica NVIDIA dedicada con su controlador al día. En gráficas integradas (como la Radeon 780M) no sirve: comparte la potencia con el procesador y solo calienta.".into());
        }
        if !self.torre && self.enchufado != Some(true) {
            return Err("Tu portátil está con batería: enchúfalo para que REX pueda subir la gráfica.".into());
        }
        Ok(())
    }
}

/// Lo que REX sabe del equipo para decidir los extras.
pub fn equipo() -> Equipo {
    #[cfg(windows)]
    {
        let (torre, enchufado) = energia_equipo();
        let (rapidos, total, cpu) = nucleos::rapidos().map(|r| (r.ids.len(), r.total, r.tipo)).unwrap_or((0, 0, ""));
        Equipo { torre, enchufado, nvidia: nvidia::nombre(), nucleos_rapidos: rapidos, nucleos_total: total, cpu, amd: amd::estado(std::path::Path::new("")) }
    }
    #[cfg(not(windows))]
    Equipo::default()
}

/// (es torre, enchufado). Torre = Windows dice que no hay batería del sistema.
#[cfg(windows)]
pub(crate) fn energia_equipo() -> (bool, Option<bool>) {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut s: SYSTEM_POWER_STATUS = unsafe { std::mem::zeroed() };
    if unsafe { GetSystemPowerStatus(&mut s) } == 0 {
        return (false, None);
    }
    // BatteryFlag 128 = sin batería; 255 = desconocido (se toma como portátil, lo prudente).
    let torre = s.BatteryFlag == 128;
    let enchufado = match s.ACLineStatus {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    };
    (torre, if torre { Some(true) } else { enchufado })
}

/// Qué extras sirven en este equipo (para el diálogo antes de jugar en «Potencia máxima»).
#[tauri::command]
pub async fn potencia_revisar() -> Vec<Extra> {
    let e = tauri::async_runtime::spawn_blocking(equipo).await.unwrap_or_default();
    let mut v = revisar(&e);
    let (disponible, detalle) = tauri::async_runtime::spawn_blocking(move || mantener::ventiladores(&e)).await.unwrap_or_default();
    v.insert(0, Extra {
        id: "vent",
        nombre: "Ventiladores al máximo",
        que_hace: "Enfría más desde el principio para que el equipo no se frene por calor. Hace más ruido. Pide permiso de administrador y vuelve a automático al cerrar el juego.",
        disponible,
        detalle,
    });
    v
}

fn revisar(e: &Equipo) -> Vec<Extra> {
    let nucleos = if e.nucleos_rapidos > 0 {
        Extra {
            id: "nucleos",
            nombre: "Núcleos rápidos primero",
            que_hace: "El juego usa primero los núcleos más rápidos del procesador. Es lo mismo que hace Process Lasso. No toca nada del equipo y termina al cerrar el juego.",
            disponible: true,
            detalle: match e.cpu {
                "x3d" => format!("Tu Ryzen tiene 3D V-Cache en una parte: el juego irá a esos {} de {} hilos.", e.nucleos_rapidos, e.nucleos_total),
                _ => format!("Tu procesador tiene núcleos de rendimiento y de eficiencia: el juego irá a los {} hilos rápidos de {}.", e.nucleos_rapidos, e.nucleos_total),
            },
        }
    } else {
        Extra {
            id: "nucleos",
            nombre: "Núcleos rápidos primero",
            que_hace: "El juego usa primero los núcleos más rápidos del procesador.",
            disponible: false,
            detalle: "Todos los núcleos de tu procesador son iguales: no hace falta, Windows ya reparte bien.".into(),
        }
    };
    let oc = match e.oc_permitido() {
        Ok(()) => Extra {
            id: "oc",
            nombre: "Overclock suave de la gráfica (+5 %)",
            que_hace: "Sube un 5 % el reloj de la gráfica (como mucho +120 MHz) y un 5 % su límite de potencia, sin tocar el voltaje. Pide permiso de administrador. Se quita al cerrar el juego, si pasa de 85 °C o si el controlador se reinicia.",
            disponible: true,
            detalle: format!(
                "{}{}. Si ya usas MSI Afterburner u otro programa para subirla, REX no la toca.",
                e.nvidia.as_deref().unwrap_or_default(),
                if e.torre { " en PC de escritorio" } else { " en portátil enchufado" }
            ),
        },
        Err(por_que) => Extra {
            id: "oc",
            nombre: "Overclock suave de la gráfica (+5 %)",
            que_hace: "Sube un 5 % el reloj y la potencia de la gráfica mientras juegas.",
            disponible: false,
            detalle: por_que,
        },
    };
    let mut v = vec![nucleos, oc];
    v.extend(revisar_amd(e));
    v
}

/// Extras de Radeon (ADLX). Solo aparecen si hay gráfica AMD con ADLX.
fn revisar_amd(e: &Equipo) -> Vec<Extra> {
    let g = &e.amd.gpus;
    if !e.amd.disponible || g.is_empty() {
        return vec![];
    }
    let nombres = g.iter().map(|x| x.nombre.as_str()).collect::<Vec<_>>().join(", ");
    let ext = |id, nombre, que_hace, disponible: bool, si: String, no: &str| Extra {
        id, nombre, que_hace, disponible, detalle: if disponible { si } else { no.into() },
    };
    let propio = !g.iter().any(|x| x.de_fabrica);
    let oc = g.iter().find(|x| x.dedicada && (x.oc_manual || x.oc_auto));
    let oc_motivo = if oc.is_none() {
        Err("Necesita una Radeon dedicada. En gráficas integradas (como la Radeon 780M) no sirve: comparte la potencia con el procesador y solo calienta.")
    } else if !e.torre && e.enchufado != Some(true) {
        Err("Tu portátil está con batería: enchúfalo para que REX pueda subir la gráfica.")
    } else if propio {
        Err("Ya tienes tu propio ajuste de gráfica en AMD Adrenalin: REX no lo pisa.")
    } else {
        Ok(())
    };
    let integrada = g.iter().any(|x| !x.dedicada);
    let mut v = vec![
        ext("amd_boost", "Radeon Boost",
            "Mientras mueves la cámara rápido, el controlador baja un poco la resolución y la sube al quedarte quieto. Gana de 10 a 30 % de FPS en movimiento, pero solo en los juegos que AMD tiene en su lista (unos 70, como Cyberpunk, Fortnite o Call of Duty); en los demás no hace nada. Se quita al cerrar el juego.",
            g.iter().any(|x| x.boost),
            format!("{nombres}."), "Tu gráfica AMD no tiene Radeon Boost."),
        ext("amd_afmf", "AMD Fluid Motion Frames (cuadros extra)",
            "El controlador inventa un cuadro entre cada dos: el juego se ve casi el doble de fluido. No hace que el juego responda más rápido (añade un poco de retraso) y funciona mejor si el juego ya pasa de 50 FPS; con menos de 30 se notan fallos en la imagen. Si marcas también el límite de FPS, el juego se topa a la mitad de tu pantalla. Se quita al cerrar el juego.",
            g.iter().any(|x| x.afmf),
            "Tu controlador lo tiene. Es lo que más se nota en una gráfica integrada.".into(),
            "Tu gráfica o tu controlador no tienen Fluid Motion Frames (pide Radeon RX 6000 o 700M en adelante y el controlador al día)."),
        ext("amd_rsr", "Radeon Super Resolution",
            "Reescalado del controlador: si pones el juego en pantalla completa con una resolución más baja (por ejemplo 1600×900 en una pantalla de 1080p), el controlador lo agranda con nitidez. Gana de 30 a 70 % de FPS a cambio de una imagen un poco más suave. No sirve en ventana: para eso está Magpie. Se quita al cerrar el juego.",
            g.iter().any(|x| x.rsr),
            "Tu controlador lo tiene. Baja la resolución dentro del juego para que actúe.".into(),
            "Tu gráfica o tu controlador no tienen Radeon Super Resolution."),
        ext("amd_fps", "Límite de FPS de AMD",
            "Topa los FPS justo debajo de la tasa de tu pantalla (ej. 141 en 144 Hz). Menos calor y menos tirones. Se quita al cerrar el juego.",
            g.iter().any(|x| x.limitador_fps || x.chill),
            format!("{nombres}: con el limitador del controlador de AMD."), "Tu controlador de AMD no tiene limitador de FPS."),
        ext("amd_antilag", "AMD Anti-Lag",
            "Baja el retraso entre lo que haces y lo que ves. Se quita al cerrar el juego.",
            g.iter().any(|x| x.anti_lag),
            format!("{nombres}."), "Tu gráfica AMD no tiene Anti-Lag."),
        ext("amd_uv", "Undervolt automático de AMD",
            "AMD baja un poco el voltaje: menos calor y el reloj se mantiene alto más tiempo. En portátiles rinde más que el overclock. Si marcas también el overclock, se usa el overclock.",
            g.iter().any(|x| x.undervolt_auto && x.de_fabrica),
            format!("{nombres}: lo hace AMD con sus propios valores y vuelve a fábrica al cerrar el juego."),
            if propio { "Ya tienes tu propio ajuste de gráfica en AMD Adrenalin: REX no lo pisa." } else { "Tu gráfica AMD no tiene undervolt automático." }),
        match (oc_motivo, oc) {
            (Ok(()), Some(x)) => ext("amd_oc", "Overclock suave de la Radeon (+5 %)",
                "Sube un 5 % el reloj máximo de la gráfica y un 5 % su límite de potencia, sin salir de lo que permite AMD. Pide tu permiso y vuelve a fábrica al cerrar el juego.",
                true, format!("{}{}.", x.nombre, if e.torre { " en PC de escritorio" } else { " en portátil enchufado" }), ""),
            (Err(m), _) => ext("amd_oc", "Overclock suave de la Radeon (+5 %)",
                "Sube un 5 % el reloj y la potencia de la gráfica mientras juegas.", false, String::new(), m),
            (Ok(()), None) => unreachable!("oc_motivo es Err si no hay Radeon dedicada"),
        },
    ];
    if integrada {
        // Solo consejo: cambiar la memoria de la integrada pide reiniciar, y la regla es
        // que todo vuelva a como estaba al cerrar el juego.
        v.push(ext("amd_vgm", "Más memoria para la gráfica integrada",
            "Darle más RAM a la gráfica integrada ayuda en juegos que piden mucha memoria de video.",
            false, String::new(),
            "REX no lo cambia solo porque pide reiniciar el PC. Si quieres, hazlo tú: AMD Software › Rendimiento › Ajuste › Memoria gráfica variable (si aparece), o en la BIOS (UMA Frame Buffer). Con 16 GB de RAM, 4 GB para la gráfica es un buen punto."));
    }
    v
}


/// «Volver a fábrica ahora»: abre el ayudante de administrador solo para deshacer lo que
/// quedó puesto (overclock, servicios, energía) si REX o el PC se cerraron a mitad de partida.
#[tauri::command]
pub async fn potencia_volver_fabrica(app: tauri::AppHandle) -> Result<String, String> {
    #[cfg(windows)]
    {
        if crate::acelerador::hay_juego_abierto() {
            return Err("Hay un juego abierto: al cerrarlo, todo vuelve solo".into());
        }
        tauri::async_runtime::spawn_blocking(move || {
            crate::acelerador::recuperar(&app); // Radeon y plan de energía (sin administrador)
            crate::admin::volver_fabrica()
        })
        .await
        .map_err(|e| e.to_string())??;
        Ok("Listo: la gráfica, la energía y los servicios quedaron como estaban antes de jugar.".into())
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        Err("Esto solo existe en Windows".into())
    }
}

/// Quedaron ajustes de administrador de una partida que no terminó bien (apagón).
#[tauri::command]
pub async fn potencia_pendiente() -> bool {
    #[cfg(windows)]
    return !crate::acelerador::hay_juego_abierto() && crate::admin::pendiente();
    #[cfg(not(windows))]
    false
}

/// Núcleos rápidos con CPU sets (Windows 10+). Solo para el proceso del juego, sin admin.
#[cfg(windows)]
pub mod nucleos {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::SystemInformation::{
        GetLogicalProcessorInformationEx, GetSystemCpuSetInformation, RelationCache, SYSTEM_CPU_SET_INFORMATION,
    };
    use windows_sys::Win32::System::Threading::{OpenProcess, SetProcessDefaultCpuSets, PROCESS_SET_LIMITED_INFORMATION};

    pub struct Rapidos {
        pub ids: Vec<u32>,
        pub total: usize,
        pub tipo: &'static str,
    }

    /// (id, grupo, procesador lógico, caché L3, clase de eficiencia) de cada hilo.
    fn conjuntos() -> Vec<(u32, u16, u8, u8, u8)> {
        let mut n: u32 = 0;
        unsafe { GetSystemCpuSetInformation(std::ptr::null_mut(), 0, &mut n, std::ptr::null_mut(), 0) };
        if n == 0 {
            return vec![];
        }
        // u64 para que el búfer quede alineado a 8 como la estructura.
        let mut b = vec![0u64; (n as usize).div_ceil(8)];
        if unsafe { GetSystemCpuSetInformation(b.as_mut_ptr().cast(), n, &mut n, std::ptr::null_mut(), 0) } == 0 {
            return vec![];
        }
        let base = b.as_ptr() as *const u8;
        let mut v = Vec::new();
        let mut o = 0usize;
        while o + 8 <= n as usize {
            let e = unsafe { &*(base.add(o) as *const SYSTEM_CPU_SET_INFORMATION) };
            if e.Size == 0 {
                break;
            }
            if e.Type == 0 {
                // CpuSetInformation
                let c = unsafe { &e.Anonymous.CpuSet };
                v.push((c.Id, c.Group, c.LogicalProcessorIndex, c.LastLevelCacheIndex, c.EfficiencyClass));
            }
            o += e.Size as usize;
        }
        v
    }

    /// Cachés L3: (tamaño, grupo, máscara de procesadores).
    fn caches_l3() -> Vec<(u32, u16, usize)> {
        let mut n: u32 = 0;
        unsafe { GetLogicalProcessorInformationEx(RelationCache, std::ptr::null_mut(), &mut n) };
        if n == 0 {
            return vec![];
        }
        let mut b = vec![0u64; (n as usize).div_ceil(8)];
        if unsafe { GetLogicalProcessorInformationEx(RelationCache, b.as_mut_ptr().cast(), &mut n) } == 0 {
            return vec![];
        }
        let d = unsafe { std::slice::from_raw_parts(b.as_ptr() as *const u8, n as usize) };
        let (mut v, mut o) = (Vec::new(), 0usize);
        // SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX: Relationship u32, Size u32, CACHE_RELATIONSHIP:
        // Level u8 @8, CacheSize u32 @12, GroupCount u16 @38, GroupMask { Mask usize @40, Group u16 @48 }.
        while o + 50 <= d.len() {
            let tam = u32::from_le_bytes(d[o + 4..o + 8].try_into().unwrap_or_default()) as usize;
            if tam == 0 {
                break;
            }
            if d[o + 8] == 3 {
                let cache = u32::from_le_bytes(d[o + 12..o + 16].try_into().unwrap_or_default());
                let mascara = usize::from_le_bytes(d[o + 40..o + 48].try_into().unwrap_or_default());
                let grupo = u16::from_le_bytes(d[o + 48..o + 50].try_into().unwrap_or_default());
                v.push((cache, grupo, mascara));
            }
            o += tam;
        }
        v
    }

    /// Los hilos rápidos, o None si todos son iguales (entonces no se toca nada).
    pub fn rapidos() -> Option<Rapidos> {
        let c = conjuntos();
        let total = c.len();
        let clase_max = c.iter().map(|x| x.4).max()?;
        let (ids, tipo): (Vec<u32>, &str) = if c.iter().any(|x| x.4 != clase_max) {
            // Intel con núcleos P y E: la clase de eficiencia más alta = núcleos P.
            (c.iter().filter(|x| x.4 == clase_max).map(|x| x.0).collect(), "hibrido")
        } else {
            // Ryzen X3D de dos CCD: la L3 más grande es la del 3D V-Cache.
            let l3 = caches_l3();
            let mayor = l3.iter().map(|x| x.0).max()?;
            if l3.len() < 2 || l3.iter().all(|x| x.0 == mayor) {
                return None;
            }
            let (_, grupo, mascara) = *l3.iter().find(|x| x.0 == mayor)?;
            (
                c.iter()
                    .filter(|x| x.1 == grupo && x.2 < usize::BITS as u8 && mascara & (1usize << x.2) != 0)
                    .map(|x| x.0)
                    .collect(),
                "x3d",
            )
        };
        // Con menos de 6 hilos rápidos, el juego se ahogaría: mejor no tocar.
        (ids.len() >= 6 && ids.len() < total).then_some(Rapidos { ids, total, tipo })
    }

    /// Pone los núcleos rápidos como los de siempre del juego. Se va con el proceso.
    pub fn aplicar(pid: u32) -> Option<usize> {
        let r = rapidos()?;
        unsafe {
            let h = OpenProcess(PROCESS_SET_LIMITED_INFORMATION, 0, pid);
            if h.is_null() {
                return None;
            }
            let ok = SetProcessDefaultCpuSets(h, r.ids.as_ptr(), r.ids.len() as u32) != 0;
            CloseHandle(h);
            ok.then_some(r.ids.len())
        }
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn oc_solo_con_nvidia_y_corriente() {
        let mut e = Equipo::default();
        assert!(e.oc_permitido().is_err());
        e.nvidia = Some("NVIDIA GeForce RTX 4060".into());
        assert!(e.oc_permitido().is_err()); // portátil sin saber si está enchufado
        e.enchufado = Some(true);
        assert!(e.oc_permitido().is_ok());
        e.enchufado = Some(false);
        e.torre = true;
        assert!(e.oc_permitido().is_ok());
    }

    #[test]
    fn revisar_explica_lo_apagado() {
        let v = revisar(&Equipo::default());
        assert_eq!(v.len(), 2);
        assert!(v.iter().all(|x| !x.disponible && !x.detalle.is_empty()));
    }
}
