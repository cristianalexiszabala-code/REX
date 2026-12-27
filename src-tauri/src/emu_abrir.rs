//! Juegos de consola que vienen en .zip, .7z o .rar (con clave o en partes): REX los saca a una carpeta al lado y nunca
//! toca el original. Qué traen y cómo salen está en play_comprimido.rs, el mismo de la app del celular. Firmado: CAZU
use crate::play::aparte;
use crate::play_comprimido::*;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, Emitter, Manager};

/// Todas las partes de un .rar partido, en orden. Otro archivo: él solo.
fn partes(ruta: &Path) -> Vec<PathBuf> {
    let nombre = |p: &Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let Some((base, _)) = crate::rar::parte(&nombre(ruta)) else { return vec![ruta.into()] };
    let mut r: Vec<(u32, PathBuf)> = std::fs::read_dir(ruta.parent().unwrap_or(Path::new("."))).into_iter().flatten().flatten().map(|e| e.path())
        .filter_map(|p| crate::rar::parte(&nombre(&p)).filter(|x| x.0 == base).map(|x| (x.1, p))).collect();
    r.sort();
    r.into_iter().map(|x| x.1).collect()
}
pub(crate) fn libre(d: &Path) -> u64 {
    let d = d.canonicalize().unwrap_or(d.into()).to_string_lossy().trim_start_matches(r"\\?\").to_lowercase();
    let Ok(l) = sysinfo::Disks::new_with_refreshed_list() else { return u64::MAX };
    l.iter().filter(|x| d.starts_with(&x.mount_point().to_string_lossy().to_lowercase())).max_by_key(|x| x.mount_point().as_os_str().len()).map_or(u64::MAX, |x| x.available_space())
}
/// Un cartucho de consola clásica dentro del comprimido (el más grande).
fn cartucho(n: &[(String, u64)]) -> Option<Plan> {
    let (i, (r, t)) = n.iter().enumerate().filter(|(_, x)| {
        let ext = x.0.rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
        ext != "md" && crate::juegos_consola::por_extension(&ext).is_some()
    }).max_by_key(|x| x.1 .1)?;
    let r = r.replace('\\', "/");
    let solo = r.rsplit('/').next().filter(|x| crate::intercambio::ruta_ok(x))?;
    Some(Plan { archivos: vec![(i, solo.into(), *t)], ps3: false })
}

fn sacar_en(ruta: &Path, clave: Option<String>, temporal: &Path, avance: &mut dyn FnMut(u64, u64)) -> R<PathBuf> {
    let nombre = ruta.file_name().ok_or("No encontré ese archivo")?.to_string_lossy().into_owned();
    let mut fs = partes(ruta).iter().map(std::fs::File::open).collect::<Result<Vec<_>, _>>().map_err(|_| "No pude abrir ese archivo")?;
    if fs.is_empty() { return Err("No encontré ese archivo".into()) }
    let mut f = fs.remove(0);
    let es = mirar(&mut f, &nombre);
    if !matches!(es, Es::Zip | Es::SieteZ | Es::Rar) {
        return Err(if es_parte(&nombre) { "Es una parte de un comprimido partido. Júntalas con 7-Zip (gratis) y abre el juego aquí." } else { "Ese archivo no es un .zip, .7z o .rar" }.into());
    }
    let mut a = Abierto { f, partes: fs, clave: None }.con_clave(clave);
    let suelto = cartucho(&indice(&mut a, es)?);
    let (mut a, es, p) = match preparar(a, es, temporal)? {
        Some(x) => x,
        None => {
            let mut fs = partes(ruta).iter().map(std::fs::File::open).collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())?;
            (Abierto { f: fs.remove(0), partes: fs, clave: None }, es, suelto.ok_or("Ahí dentro no encontré un juego de consola")?)
        }
    };
    let base = ruta.parent().ok_or("No encontré ese archivo")?;
    let dir = en_propia(base, libre(base), &crate::rar::sin_parte(&nombre), &p, |d| sacar(&mut a, es, &p, d, avance))?;
    if p.ps3 { return Ok(dir) }
    Ok(dir.join(principal(&p).map(String::from).or_else(|| p.archivos.first().map(|x| x.1.clone())).ok_or("Ahí dentro no encontré un juego de consola")?))
}

/// Saca el juego y devuelve su ruta, lista para `emu_agregar`. Errores con nombre: «clave:pide» y «clave:mala».
/// Avisa con el evento «emu-sacar» {hechos, total, nombre}. La clave no se guarda ni se anota.
#[tauri::command]
pub async fn emu_sacar(app: AppHandle, ruta: String, clave: Option<String>) -> R<String> {
    aparte(move || {
        CANCELAR.store(false, SeqCst);
        let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        let ruta = PathBuf::from(ruta);
        let nombre = nombre_limpio(&ruta.file_name().unwrap_or_default().to_string_lossy());
        let mut ultimo = std::time::Instant::now();
        let r = sacar_en(&ruta, clave, &cache.join("emu_dentro"), &mut |hechos, total| {
            if ultimo.elapsed().as_millis() > 200 { ultimo = std::time::Instant::now(); let _ = app.emit("emu-sacar", json!({ "hechos": hechos, "total": total.max(1), "nombre": nombre })); }
        });
        let _ = app.emit("emu-sacar", json!({ "hechos": 1, "total": 1, "nombre": nombre, "fin": true }));
        r.map(|p| p.to_string_lossy().into_owned())
    }).await
}
#[tauri::command]
pub fn emu_sacar_cancelar() { CANCELAR.store(true, SeqCst) }

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Write;
    fn zip(f: &Path, clave: Option<&str>, n: &[(&str, &[u8])]) {
        let mut w = zip::ZipWriter::new(std::fs::File::create(f).unwrap());
        for (n, b) in n {
            let o = zip::write::SimpleFileOptions::default();
            match clave { Some(c) => w.start_file(*n, o.with_aes_encryption(zip::AesMode::Aes256, c)), None => w.start_file(*n, o) }.unwrap();
            w.write_all(b).unwrap();
        }
        w.finish().unwrap();
    }
    #[test]
    fn saca_al_lado_con_clave_y_cartuchos() {
        let d = std::env::temp_dir().join(format!("rex_sacar_{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let t = d.join("tmp");
        let disco = vec![7u8; 11 << 20];
        zip(&d.join("Mi juego.zip"), Some("abc"), &[("leeme.txt", b"x"), ("carpeta/juego.iso", &disco)]);
        let probar = |c: Option<&str>| sacar_en(&d.join("Mi juego.zip"), c.map(String::from), &t, &mut |_, _| {});
        assert_eq!(probar(None).unwrap_err(), crate::rar::PIDE_CLAVE);
        assert_eq!(probar(Some("no")).unwrap_err(), crate::rar::CLAVE_MALA);
        assert!(!d.join("Mi juego").exists() && !d.join("Mi juego.parcial").exists());
        let r = probar(Some("abc")).unwrap();
        assert_eq!(r, d.join("Mi juego/juego.iso"));
        assert_eq!(std::fs::read(&r).unwrap(), disco);
        assert_eq!(probar(Some("abc")).unwrap(), r, "la segunda vez usa la que ya está");
        zip(&d.join("rom.zip"), None, &[("readme.md", b"hola"), ("Zelda (E).gba", b"rom")]);
        assert_eq!(sacar_en(&d.join("rom.zip"), None, &t, &mut |_, _| {}).unwrap(), d.join("rom/Zelda (E).gba"));
        zip(&d.join("nada.zip"), None, &[("foto.png", b"x")]);
        assert!(sacar_en(&d.join("nada.zip"), None, &t, &mut |_, _| {}).is_err() && d.join("Mi juego.zip").exists());
        let _ = std::fs::remove_dir_all(&d);
    }
}
