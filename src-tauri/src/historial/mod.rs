//! REX · Historial de cambios con «Deshacer» · comandos para la interfaz · Firmado: CAZU
//!
//! Desde otras partes de REX se anota así (nunca falla la acción principal):
//!     crate::historial::anotar(&app, historial::Nueva { tipo: "cheat", carpeta, resumen, detalles, reversa });

pub mod nucleo;

pub use nucleo::{Copia, Nueva, Reversa};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager};

/// Mientras se deshace algo, las otras partes de REX no anotan (así no sale dos veces).
static SILENCIO: AtomicBool = AtomicBool::new(false);

fn ruta(app: &AppHandle) -> Option<PathBuf> {
    Some(app.path().app_data_dir().ok()?.join("historial.jsonl"))
}

/// Anota un cambio. Devuelve el id de la línea (o None si no se pudo).
pub fn anotar(app: &AppHandle, n: Nueva) -> Option<String> {
    if SILENCIO.load(Ordering::SeqCst) {
        return None;
    }
    let e = nucleo::anotar_en(&ruta(app)?, n, None)?;
    let _ = tauri::Emitter::emit(app, "historial-nuevo", &e);
    Some(e.id)
}

/// Lista del historial, la más nueva primero. `carpeta`: solo de ese juego.
#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn historial_listar(app: AppHandle, limite: Option<usize>, carpeta: Option<String>) -> Result<Vec<nucleo::Linea>, String> {
    let r = ruta(&app).ok_or("Sin carpeta de datos")?;
    Ok(nucleo::listar(&r, limite.unwrap_or(300), carpeta.as_deref()))
}

/// Deshace una línea del historial. Siempre guarda antes cómo está ahora,
/// y anota el «Deshacer» como una línea nueva (que también se puede deshacer).
#[tauri::command]
pub async fn historial_deshacer(app: AppHandle, id: String) -> Result<String, String> {
    let r = ruta(&app).ok_or("Sin carpeta de datos")?;
    let linea = nucleo::buscar(&r, &id).ok_or("No encontré ese cambio en el historial")?;
    if !linea.puede {
        return Err(linea.motivo.unwrap_or_else(|| "Este cambio no se puede deshacer".into()));
    }
    if SILENCIO.swap(true, Ordering::SeqCst) {
        return Err("Ya se está deshaciendo otro cambio; espera un momento".into());
    }
    // Pase lo que pase (incluso un fallo inesperado), el candado se suelta.
    struct Suelta;
    impl Drop for Suelta {
        fn drop(&mut self) {
            SILENCIO.store(false, Ordering::SeqCst);
        }
    }
    let suelta = Suelta;
    let resultado = ejecutar(&app, &r, &linea.e).await;
    drop(suelta);
    let (mensaje, reversa) = resultado?;
    let e = &linea.e;
    let resumen = match e.deshace {
        Some(_) => format!("Rehecho: {}", e.resumen.trim_start_matches("Deshecho: ")),
        None => format!("Deshecho: {}", e.resumen),
    };
    if let Some(n) = nucleo::anotar_en(
        &r,
        Nueva { tipo: tipo_static(&e.tipo), carpeta: e.carpeta.clone(), resumen, detalles: vec![mensaje.clone()], reversa },
        Some(e.id.clone()),
    ) {
        let _ = tauri::Emitter::emit(&app, "historial-nuevo", &n);
    }
    Ok(mensaje)
}

fn tipo_static(t: &str) -> &'static str {
    match t {
        "cheat" => "cheat",
        "traduccion" => "traduccion",
        "pc" => "pc",
        "modmenu" => "modmenu",
        "optiscaler" => "optiscaler",
        "mods" => "mods",
        _ => "otro",
    }
}

/// Hace la vuelta atrás y devuelve (mensaje, cómo volver a hacerlo).
async fn ejecutar(app: &AppHandle, r: &std::path::Path, e: &nucleo::Entrada) -> Result<(String, Reversa), String> {
    Ok(match e.reversa.clone() {
        Reversa::Archivos { copias } => {
            let n = copias.len();
            let nuevas = tauri::async_runtime::spawn_blocking(move || nucleo::restaurar(&copias))
                .await
                .map_err(|e| format!("Fallo interno: {e}"))??;
            (
                format!("Listo: {n} {} como estaba{}. Lo de antes quedó guardado.", if n == 1 { "archivo volvió" } else { "archivos volvieron" }, if n == 1 { "" } else { "n" }),
                Reversa::Archivos { copias: nuevas },
            )
        }
        Reversa::TraduccionQuitar { carpeta } => {
            let (o, d) = nucleo::ultima_traduccion(r, &carpeta).unzip();
            let m = crate::traduccion::traduccion_deshacer(app.clone(), carpeta.clone()).await?;
            (m, Reversa::TraduccionPoner { carpeta, origen: o, destino: d })
        }
        Reversa::TraduccionPoner { carpeta, origen, destino } => {
            let (o, d) = match (origen, destino) {
                (Some(o), Some(d)) => (o, d),
                _ => nucleo::ultima_traduccion(r, &carpeta).ok_or("No sé de qué idioma era la traducción; aplícala desde Traducciones")?,
            };
            let m = crate::traduccion::traduccion_aplicar(app.clone(), carpeta.clone(), o, d).await?;
            (m, Reversa::TraduccionQuitar { carpeta })
        }
        Reversa::PcVolver => {
            let acciones: Vec<String> = e
                .detalles
                .iter()
                .find_map(|d| d.strip_prefix("acciones:"))
                .map(|a| a.split(',').map(str::to_string).collect())
                .unwrap_or_default();
            let hecho = crate::optimizar::pc_deshacer(app.clone())?;
            (hecho.join(" · "), Reversa::PcPoner { acciones })
        }
        Reversa::PcPoner { acciones } => {
            if acciones.is_empty() {
                return Err("No sé qué ajustes volver a poner; usa «Optimizar para mi PC» en Ajustes".into());
            }
            let hecho = crate::optimizar::pc_optimizar(app.clone(), acciones).await?;
            (hecho.join(" · "), Reversa::PcVolver)
        }
        Reversa::Mods { carpeta, antes } => {
            let (m, ahora) = crate::mods::volver(app, carpeta.clone(), antes).await?;
            (m, Reversa::Mods { carpeta, antes: ahora })
        }
        Reversa::MenuQuitar { carpeta } => {
            let c = carpeta.clone();
            let m = tauri::async_runtime::spawn_blocking(move || crate::modmenu::modmenu_quitar_sync(c))
                .await
                .map_err(|e| format!("Fallo interno: {e}"))??;
            (m, Reversa::MenuPoner { carpeta })
        }
        Reversa::MenuPoner { carpeta } => {
            let c = carpeta.clone();
            let m = tauri::async_runtime::spawn_blocking(move || crate::modmenu::modmenu_instalar_sync(c))
                .await
                .map_err(|e| format!("Fallo interno: {e}"))??;
            (m, Reversa::MenuQuitar { carpeta })
        }
        Reversa::OptiQuitar { exe } => {
            let x = exe.clone();
            let m = tauri::async_runtime::spawn_blocking(move || crate::optimizar::optiscaler_quitar_sync(x))
                .await
                .map_err(|e| format!("Fallo interno: {e}"))??;
            (m, Reversa::OptiPoner { exe })
        }
        Reversa::OptiPoner { exe } => {
            let m = crate::optimizar::optiscaler_instalar(app.clone(), exe.clone()).await?;
            (m, Reversa::OptiQuitar { exe })
        }
        Reversa::Ninguna => return Err("Este cambio no se puede deshacer".into()),
    })
}
