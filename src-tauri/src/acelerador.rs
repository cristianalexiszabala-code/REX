//! Lanzador de juegos con modo acelerador.
//! Cada cambio se apunta en un "diario" y se deshace al cerrar el juego.
//!
//! Perfiles:
//! - normal:      solo abre el juego y cuenta el tiempo.
//! - equilibrado: + modo foco (programas de fondo en modo eficiencia, ver foco.rs)
//!                + saca el modelo de Ollama de la memoria (libera GPU y RAM compartida)
//!                + prioridad por encima de lo normal para el juego
//!                + pausa la traducción en marcha (si la hay) mientras juegas.
//! - maximo:      + plan de energía "Alto rendimiento" mientras juegas.
//!
//! No toca servicios de Windows ni "limpia RAM": eso no acelera y puede romper cosas.

use crate::biblioteca::{self, ahora, Estado};
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};

#[cfg(windows)]
use std::os::windows::process::CommandExt;
#[cfg(windows)]
const SIN_VENTANA: u32 = 0x0800_0000; // CREATE_NO_WINDOW para powercfg

#[derive(Serialize, Clone)]
pub struct FinDeJuego {
    id: String,
    minutos: u64,
    diario: Vec<String>,
}

/// Juegos abiertos ahora mismo (para no abrir dos veces el mismo).
static ABIERTOS: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);
/// Juegos en "máximo" y el plan de energía de antes. Solo el primero cambia el plan
/// y solo el último lo devuelve.
static MAXIMO: LazyLock<Mutex<(usize, Option<String>)>> = LazyLock::new(Default::default);

/// Archivo con el plan de energía a devolver: si REX se cierra a mitad de partida,
/// al volver a abrirlo se restaura.
fn pendiente(app: &AppHandle) -> Option<PathBuf> {
    app.path()
        .app_data_dir()
        .ok()
        .map(|d| d.join("acelerador_pendiente.json"))
}

/// Al abrir REX: si quedó un plan de energía cambiado de una sesión anterior, devolverlo.
pub fn recuperar(app: &AppHandle) {
    let Some(ruta) = pendiente(app) else { return };
    let Ok(t) = std::fs::read_to_string(&ruta) else {
        return;
    };
    if let Some(plan) = serde_json::from_str::<Value>(&t)
        .ok()
        .and_then(|v| v["plan_anterior"].as_str().map(String::from))
    {
        if powercfg(&["/setactive", &plan]).is_some() {
            let _ = std::fs::remove_file(&ruta);
        }
    } else {
        let _ = std::fs::remove_file(&ruta);
    }
}

fn subir_a_maximo(app: &AppHandle) -> Option<bool> {
    let mut m = MAXIMO.lock().ok()?;
    if m.0 == 0 {
        let anterior = plan_activo()?;
        if let Some(r) = pendiente(app) {
            std::fs::write(r, json!({ "plan_anterior": anterior }).to_string()).ok()?;
        }
        // SCHEME_MIN = alias de Windows para "Alto rendimiento"
        powercfg(&["/setactive", "SCHEME_MIN"])?;
        m.1 = Some(anterior);
    }
    m.0 += 1;
    Some(true)
}

/// Devuelve true si este era el último juego en máximo y el plan volvió a la normalidad.
fn bajar_de_maximo(app: &AppHandle) -> Option<bool> {
    let mut m = MAXIMO.lock().ok()?;
    m.0 = m.0.saturating_sub(1);
    if m.0 > 0 {
        return Some(false);
    }
    let plan = m.1.take()?;
    powercfg(&["/setactive", &plan])?;
    if let Some(r) = pendiente(app) {
        let _ = std::fs::remove_file(r);
    }
    Some(true)
}

/// Descarga los modelos cargados en Ollama (keep_alive = 0). Devuelve sus nombres.
async fn descargar_ollama() -> Vec<String> {
    let Ok(cliente) = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .build()
    else {
        return vec![];
    };
    let Ok(r) = cliente.get("http://127.0.0.1:11434/api/ps").send().await else {
        return vec![];
    };
    let Ok(v) = r.json::<Value>().await else {
        return vec![];
    };
    let mut hechos = Vec::new();
    for m in v["models"].as_array().into_iter().flatten() {
        if let Some(nombre) = m["name"].as_str() {
            let cuerpo = json!({ "model": nombre, "keep_alive": 0 });
            if cliente
                .post("http://127.0.0.1:11434/api/generate")
                .json(&cuerpo)
                .send()
                .await
                .is_ok()
            {
                hechos.push(nombre.to_string());
            }
        }
    }
    hechos
}

/// CAZU (Linux): el «plan de energía» es el perfil de power-profiles-daemon
/// (powerprofilesctl: power-saver / balanced / performance). Si no está instalado,
/// el modo máximo avisa y deja todo como estaba.
#[cfg(target_os = "linux")]
fn powercfg(args: &[&str]) -> Option<String> {
    let mut c = Command::new("powerprofilesctl");
    match args {
        ["/getactivescheme"] => c.arg("get"),
        ["/setactive", "SCHEME_MIN"] => c.args(["set", "performance"]),
        ["/setactive", plan] => c.args(["set", plan]),
        _ => return None,
    };
    let out = c.output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[cfg(target_os = "linux")]
fn plan_activo() -> Option<String> {
    powercfg(&["/getactivescheme"]).filter(|p| !p.is_empty())
}

/// CAZU (Linux): cómo abrir el juego. Los nativos se abren tal cual; los .exe de
/// Windows con Wine (o umu-run de Proton si está instalado).
#[cfg(target_os = "linux")]
fn comando_juego(exe: &str) -> Result<Command, String> {
    let bajo = exe.to_lowercase();
    if bajo.ends_with(".exe") {
        let hay = |p: &str| std::env::var_os("PATH").is_some_and(|ps| std::env::split_paths(&ps).any(|d| d.join(p).is_file()));
        for lanzador in ["umu-run", "wine"] {
            if hay(lanzador) {
                let mut c = Command::new(lanzador);
                c.arg(exe);
                return Ok(c);
            }
        }
        return Err("Este juego es de Windows. Para abrirlo en Linux instala Wine \
            (sudo apt install wine) o agrégalo a Steam como «juego ajeno» con Proton.".into());
    }
    if bajo.ends_with(".sh") {
        let mut c = Command::new("sh");
        c.arg(exe);
        return Ok(c);
    }
    // Asegura el permiso de ejecución (al descomprimir a veces se pierde).
    use std::os::unix::fs::PermissionsExt;
    if let Ok(m) = std::fs::metadata(exe) {
        let mut p = m.permissions();
        if p.mode() & 0o100 == 0 {
            p.set_mode(p.mode() | 0o755);
            let _ = std::fs::set_permissions(exe, p);
        }
    }
    Ok(Command::new(exe))
}
#[cfg(not(target_os = "linux"))]
fn comando_juego(exe: &str) -> Result<Command, String> {
    Ok(Command::new(exe))
}

#[cfg(not(target_os = "linux"))]
fn powercfg(args: &[&str]) -> Option<String> {
    let mut c = Command::new("powercfg");
    c.args(args);
    #[cfg(windows)]
    c.creation_flags(SIN_VENTANA);
    let out = c.output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// GUID del plan de energía activo (para poder volver a él).
#[cfg(not(target_os = "linux"))]
fn plan_activo() -> Option<String> {
    let texto = powercfg(&["/getactivescheme"])?;
    texto
        .split_whitespace()
        .find(|p| p.len() == 36 && p.matches('-').count() == 4)
        .map(String::from)
}

#[cfg(windows)]
fn prioridad_alta(hijo: &std::process::Child) -> bool {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::Threading::{SetPriorityClass, ABOVE_NORMAL_PRIORITY_CLASS};
    // "Por encima de lo normal" y no "alta": así no le quita CPU al audio ni a Windows.
    unsafe { SetPriorityClass(hijo.as_raw_handle() as _, ABOVE_NORMAL_PRIORITY_CLASS) != 0 }
}
#[cfg(not(windows))]
fn prioridad_alta(_: &std::process::Child) -> bool {
    false
}

/// Abre el juego con el perfil elegido. Avisa con el evento "juego-cerrado" al terminar.
#[tauri::command]
pub async fn juego_lanzar(app: AppHandle, id: String) -> Result<Vec<String>, String> {
    let juego = biblioteca::leer(&app)?
        .into_iter()
        .find(|j| j.id == id)
        .ok_or("Ese juego ya no está en la biblioteca")?;
    let exe = juego.exe.clone().ok_or("No encontré el .exe de este juego. Quítalo y agrégalo de nuevo eligiendo la carpeta del .exe")?;
    if !Path::new(&exe).is_file() {
        return Err(format!(
            "El juego ya no está en {exe}. ¿Lo moviste o borraste?"
        ));
    }
    if !ABIERTOS
        .lock()
        .map_err(|e| e.to_string())?
        .insert(id.clone())
    {
        return Err("Ese juego ya está abierto".into());
    }
    let r = lanzar(app, id.clone(), juego, exe).await;
    if r.is_err() {
        if let Ok(mut a) = ABIERTOS.lock() {
            a.remove(&id);
        }
    }
    r
}

async fn lanzar(
    app: AppHandle,
    id: String,
    juego: biblioteca::Juego,
    exe: String,
) -> Result<Vec<String>, String> {
    let perfil = juego.acelerador.as_str();
    let mut diario = vec![format!("Perfil del acelerador: {perfil}")];
    let control = app.state::<crate::traduccion::Control>();
    let pause_traduccion = perfil != "normal"
        && control.corriendo.load(std::sync::atomic::Ordering::SeqCst)
        && !control
            .pausa
            .swap(true, std::sync::atomic::Ordering::SeqCst);
    if pause_traduccion {
        diario.push("Traducción: en pausa mientras juegas".into());
    }

    if perfil != "normal" {
        let modelos = descargar_ollama().await;
        if modelos.is_empty() {
            diario.push("Ollama: no había ningún modelo ocupando la GPU".into());
        } else {
            diario.push(format!(
                "Ollama: saqué {} de la GPU (se vuelve a cargar solo al traducir)",
                modelos.join(", ")
            ));
        }
    }
    let en_maximo = perfil == "maximo" && subir_a_maximo(&app).is_some();
    if perfil == "maximo" {
        diario.push(if en_maximo {
            "Energía: plan «Alto rendimiento» activado".into()
        } else {
            if cfg!(target_os = "linux") {
                "Energía: no pude poner el perfil «performance» (instala power-profiles-daemon); se deja como estaba".into()
            } else {
                "Energía: Windows no dejó cambiar el plan (se deja como estaba)".into()
            }
        });
    }
    let deshacer_tr = move |app: &AppHandle| {
        if pause_traduccion {
            app.state::<crate::traduccion::Control>()
                .pausa
                .store(false, std::sync::atomic::Ordering::SeqCst);
        }
    };

    let carpeta = Path::new(&exe)
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let mut cmd = match comando_juego(&exe) {
        Ok(c) => c,
        Err(e) => {
            if en_maximo {
                bajar_de_maximo(&app);
            }
            deshacer_tr(&app);
            return Err(e);
        }
    };
    let mut hijo = match cmd.current_dir(&carpeta).spawn() {
        Ok(h) => h,
        Err(e) => {
            if en_maximo {
                bajar_de_maximo(&app);
            }
            deshacer_tr(&app);
            return Err(format!("No se pudo abrir el juego: {e}"));
        }
    };
    if perfil != "normal" {
        diario.push(if prioridad_alta(&hijo) {
            "Prioridad del juego: por encima de lo normal".into()
        } else {
            if cfg!(target_os = "linux") {
                "Prioridad: en Linux no se cambia sin permisos de administrador (se deja normal)".into()
            } else {
                "Prioridad: Windows no la dejó cambiar".into()
            }
        });
    }
    let foco = perfil != "normal";
    if foco {
        let n = crate::foco::activar(hijo.id());
        diario.push(if n.is_empty() {
            "Modo foco: no había programas pesados de fondo".into()
        } else {
            format!("Modo foco: {} en modo eficiencia mientras juegas", n.join(", "))
        });
    }
    diario.extend(crate::optimizar::tecnologias_al_jugar(&juego.tecnologias, &carpeta));
    let diario_inicio = diario.clone();
    crate::monitor::juego_abierto(&app, hijo.id());

    // Esperar a que el juego se cierre en otro hilo, y deshacer los cambios.
    std::thread::spawn(move || {
        let inicio = Instant::now();
        let _ = hijo.wait();
        let minutos = (inicio.elapsed().as_secs() + 30) / 60;
        let mut diario = diario;
        if let Some(r) = crate::monitor::juego_cerrado() {
            let temp = r.temp_max.map(|t| format!(", temperatura máx. {t:.0} °C")).unwrap_or_default();
            diario.push(format!(
                "Rendimiento: CPU media {:.0} % (máx. {:.0} %), GPU media {:.0} % (máx. {:.0} %), RAM máx. {:.1} GB{temp}",
                r.cpu_media, r.cpu_max, r.gpu_media, r.gpu_max, r.ram_max_gb
            ));
        }
        if en_maximo {
            diario.push(match bajar_de_maximo(&app) {
                Some(true) => "Energía: volví a tu plan de siempre".into(),
                Some(false) => {
                    "Energía: sigue en «Alto rendimiento» porque hay otro juego en máximo".into()
                }
                None => {
                    "Energía: no pude volver al plan anterior; revísalo en Configuración > Energía"
                        .into()
                }
            });
        }
        if foco {
            let n = crate::foco::desactivar();
            if n > 0 {
                diario.push(format!("Modo foco: {n} programa(s) de fondo volvieron a la normalidad"));
            }
        }
        if pause_traduccion {
            deshacer_tr(&app);
            diario.push("Traducción: sigue donde iba".into());
        }
        if let Ok(mut a) = ABIERTOS.lock() {
            a.remove(&id);
        }
        let estado = app.state::<Estado>();
        if let Ok(_g) = estado.0.lock() {
            if let Ok(mut juegos) = biblioteca::leer(&app) {
                if let Some(j) = juegos.iter_mut().find(|j| j.id == id) {
                    j.minutos_jugados += minutos;
                    j.ultima_vez = Some(ahora());
                }
                let _ = biblioteca::escribir(&app, &juegos);
            }
        }
        let _ = app.emit(
            "juego-cerrado",
            FinDeJuego {
                id,
                minutos,
                diario,
            },
        );
    });
    Ok(diario_inicio)
}
