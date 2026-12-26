// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! «Potencia y refrigeración»: ventiladores, procesador y gráfica al máximo con un botón, sin
//! abrir un juego. Dura hasta «Volver a lo normal», hasta cerrar REX o hasta desenchufar el cargador.
//!
//! Límites: nada de voltajes ni BIOS. La gráfica sube lo mismo que en «Potencia máxima» (+5 %).
//! El procesador se mantiene en su turbo de fábrica: Windows no deja subirlo más sin la BIOS.
//! Con gráfica integrada no se fuerza el procesador, porque le quitaría energía a la gráfica.

use super::{equipo, Equipo};
use serde::Serialize;
use std::sync::Mutex;
use tauri::AppHandle;

#[derive(Serialize, Default, Clone)]
pub struct Fila {
    id: &'static str,
    nombre: &'static str,
    detalle: String,
    disponible: bool,
}

#[derive(Serialize, Default)]
pub struct Panel {
    activo: bool,
    torre: bool,
    enchufado: bool,
    aviso: Option<String>,
    filas: Vec<Fila>,
    lineas: Vec<String>,
}

#[derive(Default)]
struct Estado {
    /// Desde que se pide hasta que todo volvió.
    ocupado: bool,
    activo: bool,
    lineas: Vec<String>,
    /// Lo que se podía al encender: ya encendido, los ventiladores no parecen libres.
    filas: Vec<Fila>,
    amd: bool,
    energia: bool,
    #[cfg(windows)]
    ayudante: Option<std::sync::Arc<crate::admin::Mantenido>>,
}
static ESTADO: std::sync::LazyLock<Mutex<Estado>> = std::sync::LazyLock::new(Default::default);
fn estado() -> std::sync::MutexGuard<'static, Estado> {
    ESTADO.lock().unwrap_or_else(|e| e.into_inner())
}

const INTEGRADA: &str = "Tu gráfica es integrada: comparte la energía y el calor con el procesador. Forzar los dos a la vez puede bajar los FPS, así que REX no lo hace. Lo que más te ayuda es que esté fresco.";

fn nvidia_ventiladores() -> usize {
    #[cfg(windows)]
    return super::nvidia::ventiladores_libres().len();
    #[cfg(not(windows))]
    0
}

/// (REX puede subir algún ventilador, qué hará o por qué no).
pub fn ventiladores(e: &Equipo) -> (bool, String) {
    let p = if e.torre { Default::default() } else { rex_monitor::ventilador::revisar() };
    let amd = e.amd.gpus.iter().any(|g| g.ventiladores && g.de_fabrica);
    let grafica = amd || nvidia_ventiladores() > 0;
    let detalle = match (p.via.is_some(), grafica) {
        (true, _) => format!("{}: {}", p.modelo, p.detalle),
        (false, true) if e.torre => "Los de tu gráfica, al 100 %. Los de la caja y el procesador los maneja la placa: para esos está Fan Control.".into(),
        (false, true) => "Los de tu gráfica, al 100 %.".into(),
        (false, false) if e.torre => "En un PC de torre los maneja la placa. Se cambian en la BIOS o con Fan Control, que es gratis.".into(),
        _ => format!("{}: {}", p.modelo, p.detalle),
    };
    (p.via.is_some() || grafica, detalle)
}

fn amd_sube(e: &Equipo) -> bool {
    e.amd.gpus.iter().any(|g| g.dedicada && g.de_fabrica && (g.oc_manual || g.oc_auto))
}

fn filas(e: &Equipo, integrada: bool, vent: (bool, String)) -> Vec<Fila> {
    let corriente = e.torre || e.enchufado == Some(true);
    let enchufa = "Tu portátil está con batería: enchúfalo para usar esto.";
    let grafica = if integrada {
        (false, "Es integrada y ya sube sola hasta su máximo. Subirla más le quitaría energía al procesador y solo calentaría.".into())
    } else if !corriente {
        (false, enchufa.into())
    } else if e.oc_permitido().is_ok() {
        (true, format!("{}: +5 % de reloj (como mucho +120 MHz) y de energía, sin tocar el voltaje. Se quita sola a 85 °C.", e.nvidia.as_deref().unwrap_or("NVIDIA")))
    } else if amd_sube(e) {
        (true, "Radeon: +5 % de reloj y de energía, sin salir de lo que permite AMD. Si se calienta, el controlador la baja solo.".into())
    } else if e.amd.gpus.iter().any(|g| g.dedicada && !g.de_fabrica) {
        (false, "Ya tienes tu propio ajuste en AMD Adrenalin: REX no lo pisa.".into())
    } else {
        (false, "No encontré una gráfica que se pueda subir con seguridad.".into())
    };
    let cpu = if !corriente {
        (false, enchufa.into())
    } else if integrada {
        (true, "Modo de energía al máximo, sin forzarlo para no quitarle energía a la gráfica.".into())
    } else {
        (true, "Sin ahorro de energía y con el turbo siempre listo. Es lo máximo desde Windows: subirlo más solo se puede en la BIOS.".into())
    };
    vec![
        Fila { id: "vent", nombre: "Ventiladores", disponible: vent.0 && corriente, detalle: if corriente || !vent.0 { vent.1 } else { enchufa.into() } },
        Fila { id: "cpu", nombre: "Procesador", disponible: cpu.0, detalle: cpu.1 },
        Fila { id: "gpu", nombre: "Gráfica", disponible: grafica.0, detalle: grafica.1 },
    ]
}

#[tauri::command]
pub async fn potencia_panel() -> Panel {
    tauri::async_runtime::spawn_blocking(|| {
        if !cfg!(windows) {
            let no = |id, nombre| Fila { id, nombre, detalle: "Solo en Windows.".into(), disponible: false };
            return Panel { enchufado: true, filas: vec![no("vent", "Ventiladores"), no("cpu", "Procesador"), no("gpu", "Gráfica")], ..Default::default() };
        }
        let e = equipo();
        let integrada = rex_monitor::reparto::solo_integrada();
        let nuevas = filas(&e, integrada, ventiladores(&e));
        let s = estado();
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut lineas = s.lineas.clone();
        #[cfg(windows)]
        if s.ayudante.is_some() {
            lineas.extend(crate::admin::aviso(std::process::id()));
        }
        Panel {
            activo: s.activo,
            torre: e.torre,
            enchufado: e.torre || e.enchufado == Some(true),
            aviso: integrada.then(|| INTEGRADA.into()),
            filas: if s.activo { s.filas.clone() } else { nuevas },
            lineas,
        }
    })
    .await
    .unwrap_or_default()
}

#[tauri::command]
pub async fn potencia_mantener(app: AppHandle, cosas: Vec<String>) -> Result<String, String> {
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(move || win::encender(app, &cosas)).await.map_err(|e| e.to_string())?;
    #[cfg(not(windows))]
    {
        let _ = (app, cosas);
        Err("Esto solo existe en Windows".into())
    }
}

#[tauri::command]
pub async fn potencia_soltar() -> Result<String, String> {
    if soltar_para_jugar().await {
        Ok("Listo: todo volvió a lo normal.".into())
    } else {
        Err("No había nada encendido".into())
    }
}

/// Apaga lo que esté puesto y espera a que vuelva. Falso = no había nada.
pub async fn soltar_para_jugar() -> bool {
    #[cfg(windows)]
    return tauri::async_runtime::spawn_blocking(win::soltar).await.unwrap_or(false);
    #[cfg(not(windows))]
    false
}

/// Al cerrar REX: la energía y la Radeon se devuelven aquí; lo demás, el ayudante.
pub fn al_salir(app: &AppHandle) {
    #[cfg(windows)]
    {
        if let Some(a) = &estado().ayudante {
            a.soltar();
        }
        win::devolver(app);
    }
    #[cfg(not(windows))]
    let _ = app;
}

#[cfg(windows)]
mod win {
    use super::*;
    use crate::potencia::amd;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    use tauri::{Emitter, Manager};

    fn respaldo(app: &AppHandle) -> Option<PathBuf> {
        app.path().app_data_dir().ok().map(|d| d.join("amd_respaldo.json"))
    }

    pub fn encender(app: AppHandle, cosas: &[String]) -> Result<String, String> {
        if crate::acelerador::hay_juego_abierto() {
            return Err("Hay un juego abierto. Ciérralo, o ponle el perfil «Potencia máxima» para que se encienda al jugar".into());
        }
        let e = equipo();
        let integrada = rex_monitor::reparto::solo_integrada();
        let posibles = filas(&e, integrada, ventiladores(&e));
        let quiere = |id: &str| cosas.iter().any(|c| c == id) && posibles.iter().any(|f| f.id == id && f.disponible);
        let (vent, cpu, gpu) = (quiere("vent"), quiere("cpu"), quiere("gpu"));
        if !(vent || cpu || gpu) {
            return Err("Elige al menos una cosa que tu equipo permita".into());
        }
        {
            let mut s = estado();
            if s.ocupado {
                return Err("Ya está encendido".into());
            }
            *s = Estado { ocupado: true, ..Default::default() };
        }
        let r = poner(&app, &e, integrada, vent, cpu, gpu);
        if let Err(e) = r {
            devolver(&app);
            *estado() = Estado::default();
            return Err(e);
        }
        {
            let mut s = estado();
            s.filas = posibles;
            s.activo = true;
        }
        // Si el ayudante termina (lo pediste, desenchufaste o falló), se devuelve el resto.
        let ayudante = estado().ayudante.clone();
        if let Some(a) = ayudante {
            std::thread::spawn(move || {
                a.esperar();
                let mut lineas = crate::admin::aviso(std::process::id());
                devolver(&app);
                lineas.retain(|l| l.starts_with("Desenchufaste") || l.starts_with("Overclock quitado"));
                *estado() = Estado { lineas, ..Default::default() };
                let _ = app.emit("potencia-panel", ());
            });
        } else {
            *SIN_AYUDANTE.lock().unwrap_or_else(|e| e.into_inner()) = Some(app);
        }
        Ok("Tu equipo está al máximo. Se apaga al cerrar REX o con «Volver a lo normal».".into())
    }

    /// Para apagar cuando no hizo falta el ayudante.
    static SIN_AYUDANTE: Mutex<Option<AppHandle>> = Mutex::new(None);

    fn poner(app: &AppHandle, e: &Equipo, integrada: bool, vent: bool, cpu: bool, gpu: bool) -> Result<(), String> {
        let nvidia = gpu && e.oc_permitido().is_ok();
        let vent_ayudante = vent && (nvidia_ventiladores() > 0 || (!e.torre && rex_monitor::ventilador::revisar().via.is_some()));
        if cpu {
            let puesto = crate::acelerador::subir_a_maximo(app).is_some();
            let mut s = estado();
            s.energia = puesto;
            s.lineas.push(if puesto { "Procesador: energía al máximo" } else { "Procesador: Windows no dejó cambiar la energía" }.into());
        }
        let mut acciones = vec![];
        if cpu && !integrada {
            acciones.push("cpu");
        }
        if nvidia {
            acciones.push("oc");
        }
        if vent_ayudante {
            acciones.push("vent");
        }
        // Primero el permiso: si dices que no, la gráfica AMD ni se toca.
        if !acciones.is_empty() {
            let a = crate::admin::Mantenido::nuevo(&acciones)?;
            estado().ayudante = Some(Arc::new(a));
        }
        let op = amd::OpcionesAmd {
            overclock: gpu && amd_sube(e),
            ventiladores: vent && e.amd.gpus.iter().any(|g| g.ventiladores && g.de_fabrica),
            ..Default::default()
        };
        if op.overclock || op.ventiladores {
            if let Some(r) = respaldo(app) {
                estado().amd = true;
                let i = amd::aplicar(&op, &r);
                estado().lineas.extend(i.hecho.into_iter().chain(i.omitido));
            }
        }
        Ok(())
    }

    /// Devuelve lo que puso REX sin el ayudante. Se puede llamar dos veces.
    pub fn devolver(app: &AppHandle) {
        let (amd_puesto, energia) = {
            let mut s = estado();
            (std::mem::take(&mut s.amd), std::mem::take(&mut s.energia))
        };
        if amd_puesto {
            if let Some(r) = respaldo(app) {
                amd::restaurar(&r);
            }
        }
        if energia {
            crate::acelerador::bajar_de_maximo(app);
        }
    }

    pub fn soltar() -> bool {
        let ayudante = {
            let s = estado();
            if !s.activo {
                return false;
            }
            s.ayudante.clone()
        };
        match ayudante {
            Some(a) => {
                a.soltar();
                // El hilo de `encender` devuelve el resto y limpia el estado.
                let fin = Instant::now() + Duration::from_secs(20);
                while estado().ocupado && Instant::now() < fin {
                    std::thread::sleep(Duration::from_millis(100));
                }
            }
            None => {
                let app = SIN_AYUDANTE.lock().unwrap_or_else(|e| e.into_inner()).take();
                if let Some(app) = app {
                    devolver(&app);
                    *estado() = Estado::default();
                    let _ = app.emit("potencia-panel", ());
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn fila<'a>(v: &'a [Fila], id: &str) -> &'a Fila {
        v.iter().find(|f| f.id == id).unwrap()
    }

    #[test]
    fn integrada_no_se_fuerza() {
        let e = Equipo { enchufado: Some(true), ..Default::default() };
        let v = filas(&e, true, (true, "Acer".into()));
        assert!(fila(&v, "vent").disponible && fila(&v, "cpu").disponible && !fila(&v, "gpu").disponible);
        assert!(fila(&v, "cpu").detalle.contains("sin forzarlo"));
    }

    #[test]
    fn con_bateria_nada() {
        let e = Equipo { enchufado: Some(false), nvidia: Some("RTX".into()), ..Default::default() };
        let v = filas(&e, false, (true, String::new()));
        assert!(v.iter().all(|f| !f.disponible && f.detalle.contains("batería")));
    }

    #[test]
    fn torre_nvidia() {
        let e = Equipo { torre: true, nvidia: Some("RTX 4060".into()), ..Default::default() };
        let v = filas(&e, false, (false, "BIOS".into()));
        assert!(!fila(&v, "vent").disponible && fila(&v, "gpu").disponible);
        assert!(fila(&v, "gpu").detalle.starts_with("RTX 4060"));
    }
}
