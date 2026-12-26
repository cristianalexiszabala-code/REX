//! Lo que el código de la app del celular le pide a su lado Android, hecho para el PC con archivos normales: las carpetas
//! de partidas de PPSSPP y PCSX2. Así las partidas guardadas usan el mismo código en los dos. Firmado: CAZU
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use tauri::AppHandle;

#[path = "../../android/rex-movil/src-tauri/src/play_ajustes.rs"]
mod ajustes;
pub(crate) use ajustes::*;

type R<T> = Result<T, String>;
static APP: OnceLock<AppHandle> = OnceLock::new();
pub(crate) fn iniciar(app: &AppHandle) { let _ = APP.set(app.clone()); }

pub(crate) async fn aparte<T: Send + 'static>(f: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())?
}

/// Con el emulador abierto, él pisaría el cambio al guardar.
pub(crate) fn puede_cambiar(consola: &str) -> R<()> {
    if crate::emu_juego::jugando(consola) { return Err("Cierra el juego primero: si no, al guardar borraría el cambio.".into()) }
    let quien = match consola { "ps2" => "pcsx2", "psp" => "ppsspp", _ => return Ok(()) };
    let Ok(mut s) = sysinfo::System::new() else { return Ok(()) };
    s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    if s.processes().values().any(|p| p.name().to_string_lossy().to_ascii_lowercase().starts_with(quien)) {
        return Err(format!("{} está abierto. Ciérralo primero: si no, al guardar borraría el cambio.", if quien == "pcsx2" { "PCSX2" } else { "PPSSPP" }));
    }
    Ok(())
}

/// La carpeta de datos de ese emulador, si ya existe.
fn raiz(para: &str) -> Option<PathBuf> {
    let app = APP.get()?;
    match para {
        "psp" => crate::psp_partidas::aparte(app).into_iter().find(|d| d.join("SAVEDATA").is_dir())?.parent().map(Path::to_path_buf),
        "ps2" => crate::emu_juego::carpeta_pcsx2(&crate::emuladores::ruta_programa(app, "pcsx2")?).filter(|d| d.is_dir()),
        _ => None,
    }
}
/// `ruta` dentro de `raiz`, sin salirse. Las tarjetas de PCSX2 pueden estar en otra carpeta: la dice su .ini.
fn dentro(raiz: &Path, para: &str, ruta: &str) -> R<PathBuf> {
    if !crate::intercambio::ruta_ok(ruta) { return Err("Ruta no válida".into()) }
    if let (true, Some(r)) = (para == "ps2", ruta.strip_prefix("memcards")) {
        let ini = std::fs::read_to_string(raiz.join("inis/PCSX2.ini")).unwrap_or_default();
        let otra = crate::juegos_consola::del_ini(&ini, "Folders", |k| k == "MemoryCards").pop().unwrap_or_else(|| "memcards".into());
        let base = raiz.join(otra);
        return Ok(r.strip_prefix('/').map_or(base.clone(), |r| base.join(r)));
    }
    Ok(raiz.join(ruta))
}

fn listar(d: &Path) -> Option<Value> {
    Some(json!(std::fs::read_dir(d).ok()?.flatten().filter_map(|f| {
        let m = f.metadata().ok()?;
        let fecha = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
        Some(json!({ "nombre": f.file_name().to_string_lossy(), "carpeta": m.is_dir(), "bytes": m.len(), "fecha": fecha }))
    }).collect::<Vec<_>>()))
}

/// La carpeta de tarjetas de PCSX2 y el nombre de la que tiene puesta en la ranura 1.
pub(crate) fn tarjetas_ps2() -> Option<(PathBuf, String)> {
    let r = raiz("ps2")?;
    let ini = std::fs::read_to_string(r.join("inis/PCSX2.ini")).unwrap_or_default();
    let uno = crate::juegos_consola::del_ini(&ini, "MemoryCards", |k| k == "Slot1_Filename").pop().filter(|n| crate::intercambio::ruta_ok(n)).unwrap_or_else(|| "Mcd001.ps2".into());
    Some((dentro(&r, "ps2", "memcards").ok()?, uno))
}

/// Las órdenes de RexPlay.kt que usan las partidas: «estado» y «listar».
pub(crate) fn orden(o: Value) -> R<Value> {
    let t = |k: &str| o[k].as_str().unwrap_or("");
    match t("que") {
        "estado" => Ok(json!(["psp", "ps2"].map(|c| (c, raiz(c).map(|d| d.to_string_lossy().into_owned()).unwrap_or_default())).into_iter().collect::<std::collections::BTreeMap<_, _>>())),
        "listar" => {
            let Some(r) = raiz(t("para")) else { return Ok(Value::Null) };
            Ok(listar(&dentro(&r, t("para"), t("ruta"))?).unwrap_or(Value::Null))
        }
        _ => Err("Solo en el celular".into()),
    }
}
/// «fd_en»: un archivo de esas carpetas. Al escribir, solo uno que ya existe.
pub(crate) fn fd(o: Value) -> R<std::fs::File> {
    let t = |k: &str| o[k].as_str().unwrap_or("");
    let p = dentro(&raiz(t("para")).ok_or("No encuentro la carpeta de ese emulador")?, t("para"), t("ruta"))?;
    let mut f = std::fs::OpenOptions::new();
    if t("modo").contains('w') { f.write(true).truncate(true) } else { f.read(true) }.open(p).map_err(|e| format!("No pude abrir la partida: {e}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn tarjetas_donde_diga_pcsx2() {
        let d = std::env::temp_dir().join(format!("rex_tarj_{}", std::process::id()));
        std::fs::create_dir_all(d.join("inis")).unwrap();
        assert_eq!(dentro(&d, "ps2", "memcards/Mcd001.ps2").unwrap(), d.join("memcards/Mcd001.ps2"));
        std::fs::write(d.join("inis/PCSX2.ini"), "[Folders]\nMemoryCards = mis tarjetas\n").unwrap();
        assert_eq!(dentro(&d, "ps2", "memcards/Mcd001.ps2").unwrap(), d.join("mis tarjetas/Mcd001.ps2"));
        assert_eq!(dentro(&d, "ps2", "memcards").unwrap(), d.join("mis tarjetas"));
        assert!(dentro(&d, "psp", "PSP/../../x").is_err() && dentro(&d, "psp", "/etc/passwd").is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
