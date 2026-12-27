//! Paquetes de texturas HD de PSP: REX saca el que elija la persona a `PSP/TEXTURES/<ID del juego>` de su memoria, donde
//! PPSSPP y PSREX lo buscan. No baja ni recomienda ninguno. Lo comparten el celular y el PC (con #[path]). Firmado: CAZU
use crate::intercambio::ruta_ok;
use crate::play_comprimido::{falta_espacio, indice, mal, mirar, sacar, Abierto, Es, Plan, Propia, CANCELAR, R};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::SeqCst;

const TOPE_BYTES: u64 = 4 << 30;
const TOPE_ARCHIVOS: usize = 60_000;
const DE_TEXTURAS: [&str; 6] = ["ini", "png", "dds", "ktx2", "basis", "zim"];
/// La página lo reconoce y pregunta si se reemplaza.
pub const YA_HAY: &str = "YA_HAY";

/// «ULUS-10041» o «ulus10041» → «ULUS10041».
fn id_de(serie: &str) -> Option<String> {
    let s: String = serie.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_uppercase();
    let b = s.as_bytes();
    (b.len() == 9 && b[..4].iter().all(u8::is_ascii_uppercase) && b[4..].iter().all(u8::is_ascii_digit)).then_some(s)
}

/// `datos`: la carpeta del motor de PSP (la que tiene `nucleo/` dentro).
fn carpeta(datos: &Path, serie: &str) -> R<(PathBuf, String)> {
    let id = id_de(serie).ok_or("No sé el ID de este juego, así que no sé dónde poner sus texturas")?;
    Ok((datos.join("nucleo/PSP/TEXTURES").join(&id), id))
}

pub fn hay(datos: &Path, serie: &str) -> bool { carpeta(datos, serie).is_ok_and(|x| x.0.is_dir()) }

pub fn quitar(datos: &Path, serie: &str) -> R<()> {
    let d = carpeta(datos, serie)?.0;
    if !d.is_dir() { return Ok(()) }
    std::fs::remove_dir_all(d).map_err(|e| format!("No pude quitar las texturas. Cierra el juego y prueba otra vez ({e})"))
}

/// Qué se saca: lo que está junto al textures.ini. El segundo dato es el ID de la carpeta del paquete, si es de otro juego.
fn plan(n: &[(String, u64)], id: &str) -> R<(Plan, usize, Option<String>)> {
    let rutas: Vec<String> = n.iter().map(|x| x.0.replace('\\', "/")).collect();
    let archivo = |i: usize| !rutas[i].ends_with('/');
    if (0..n.len()).any(|i| archivo(i) && !ruta_ok(&rutas[i])) { return Err("Ese paquete trae rutas raras. Por seguridad no lo abro".into()) }
    // La carpeta de cada textures.ini («» = la raíz).
    let inis: Vec<(usize, &str)> = (0..n.len()).filter(|&i| archivo(i)).filter_map(|i| {
        let (base, nombre) = rutas[i].rfind('/').map_or(("", rutas[i].as_str()), |k| rutas[i].split_at(k + 1));
        nombre.eq_ignore_ascii_case("textures.ini").then_some((i, base))
    }).collect();
    let dueño = |base: &str| base.trim_end_matches('/').rsplit('/').next().and_then(id_de);
    let &(ini, base) = inis.iter().find(|x| dueño(x.1).as_deref() == Some(id))
        .or_else(|| inis.iter().min_by_key(|x| x.1.matches('/').count()))
        .ok_or("Ahí no hay un paquete de texturas de PSP (falta el archivo textures.ini)")?;
    let mut p = Plan::default();
    let mut del_ini = 0;
    for i in (0..n.len()).filter(|&i| archivo(i) && rutas[i].starts_with(base)) {
        let ext = rutas[i].rsplit_once('.').map(|x| x.1.to_ascii_lowercase()).unwrap_or_default();
        if !DE_TEXTURAS.contains(&ext.as_str()) { continue }
        // PPSSPP busca ese nombre en minúsculas.
        let ruta = if i == ini { del_ini = p.archivos.len(); "textures.ini" } else { &rutas[i][base.len()..] };
        p.archivos.push((i, ruta.to_string(), n[i].1));
    }
    if p.archivos.len() > TOPE_ARCHIVOS || p.total() > TOPE_BYTES { return Err("Ese paquete es demasiado grande (el tope es 4 GB y 60.000 archivos)".into()) }
    Ok((p, del_ini, dueño(base).filter(|d| d != id)))
}

/// ¿El textures.ini dice en [games] que también sirve para este juego?
fn sirve_para(ini: &str, id: &str) -> bool {
    let mut en_juegos = false;
    ini.lines().map(str::trim).any(|l| {
        if l.starts_with('[') { en_juegos = l.eq_ignore_ascii_case("[games]"); return false }
        en_juegos && l.split_once('=').is_some_and(|x| x.0.trim().eq_ignore_ascii_case(id))
    })
}

fn claves(e: String) -> String {
    if e == crate::rar::PIDE_CLAVE || e == crate::rar::CLAVE_MALA { "Ese comprimido tiene clave. Descomprímelo y vuelve a comprimirlo sin ella".into() } else { e }
}

/// Saca el paquete a una carpeta aparte y solo al final la pone en su sitio. Devuelve cuántos archivos quedaron.
pub fn poner(mut a: Abierto, datos: &Path, serie: &str, reemplazar: bool, libre: u64, avance: &mut dyn FnMut(u64, u64)) -> R<usize> {
    static UNO: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _uno = UNO.try_lock().map_err(|_| "Ya estoy poniendo un paquete")?;
    let (dir, id) = carpeta(datos, serie)?;
    if dir.is_dir() && !reemplazar { return Err(YA_HAY.into()) }
    let es = mirar(&mut a.f, "");
    if !matches!(es, Es::Zip | Es::SieteZ | Es::Rar) { return Err("Elige el .zip del paquete de texturas (también sirve .7z o .rar)".into()) }
    let (p, ini, de_otro) = plan(&indice(&mut a, es).map_err(claves)?, &id)?;
    if let Some(e) = falta_espacio(libre, p.total()) { return Err(e.replace("este juego", "estas texturas")) }
    let parcial = dir.with_extension("parcial");
    let viejo = dir.with_extension("viejo");
    let _ = std::fs::remove_dir_all(&parcial);
    let _ = std::fs::remove_dir_all(&viejo);
    CANCELAR.store(false, SeqCst);
    let r = (|| {
        std::fs::create_dir_all(&parcial).map_err(mal)?;
        let mut destino = Propia { dir: parcial.clone() };
        if let Some(otro) = de_otro {
            // Primero solo el .ini: así no se descomprimen gigas para rechazarlos después.
            sacar(&mut a, es, &Plan { archivos: vec![p.archivos[ini].clone()], ps3: false }, &mut destino, &mut |_, _| {}).map_err(claves)?;
            let t = std::fs::read(parcial.join("textures.ini")).map_err(mal)?;
            if !sirve_para(&String::from_utf8_lossy(&t), &id) { return Err(format!("Ese paquete es para otro juego ({otro}); este es {id}")) }
        }
        sacar(&mut a, es, &p, &mut destino, avance).map_err(claves)?;
        if dir.is_dir() { std::fs::rename(&dir, &viejo).map_err(|e| format!("No pude cambiar el paquete. Cierra el juego y prueba otra vez ({e})"))?; }
        std::fs::rename(&parcial, &dir).map_err(|e| { let _ = std::fs::rename(&viejo, &dir); mal(e) })
    })();
    let _ = std::fs::remove_dir_all(&parcial);
    let _ = std::fs::remove_dir_all(&viejo);
    r.map(|_| p.archivos.len())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Write;

    fn paquete(nombre: &str, dentro: &[(&str, &str)]) -> (PathBuf, Abierto) {
        let d = std::env::temp_dir().join(format!("rex_texturas_{}_{nombre}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let mut z = zip::ZipWriter::new(std::fs::File::create(d.join("p.zip")).unwrap());
        for (n, t) in dentro {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(t.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let a = Abierto::from(std::fs::File::open(d.join("p.zip")).unwrap());
        (d, a)
    }
    fn probar(nombre: &str, dentro: &[(&str, &str)], reemplazar: bool) -> (PathBuf, R<usize>) {
        let (d, a) = paquete(nombre, dentro);
        let r = poner(a, &d, "ULUS-10041", reemplazar, u64::MAX, &mut |_, _| {});
        (d, r)
    }

    // En una sola prueba: `poner` no deja dos a la vez.
    #[test]
    fn extrae_solo_lo_bueno() {
        let t = "nucleo/PSP/TEXTURES/ULUS10041";
        let (d, r) = probar("bueno", &[("HD/ULUS10041/Textures.ini", "[options]"), ("HD/ULUS10041/a/1.png", "x"), ("HD/ULUS10041/virus.exe", "x"), ("HD/leeme.txt", "x")], false);
        assert_eq!(r, Ok(2));
        assert!(d.join(t).join("textures.ini").is_file() && d.join(t).join("a/1.png").is_file() && !d.join(t).join("virus.exe").exists());
        assert!(hay(&d, "ULUS10041"));
        // Ya había otro: pregunta y, si se acepta, no quedan restos del viejo.
        let (_, a) = paquete("nuevo", &[("textures.ini", ""), ("2.png", "x")]);
        assert_eq!(poner(a, &d, "ULUS10041", false, u64::MAX, &mut |_, _| {}), Err(YA_HAY.into()));
        let (_, a) = paquete("nuevo", &[("textures.ini", ""), ("2.png", "x")]);
        assert_eq!(poner(a, &d, "ULUS10041", true, u64::MAX, &mut |_, _| {}), Ok(2));
        assert!(d.join(t).join("2.png").is_file() && !d.join(t).join("a").exists());
        quitar(&d, "ULUS10041").unwrap();
        assert!(!hay(&d, "ULUS10041") && d.join("nucleo/PSP/TEXTURES").is_dir());

        for (n, mal) in [("fuera", vec![("textures.ini", ""), ("../x.png", "x")]), ("absoluta", vec![("textures.ini", ""), ("/x.png", "x")]),
            ("sin_ini", vec![("ULUS10041/1.png", "x")]), ("otro", vec![("ULES00151/textures.ini", "[options]")])] {
            let (d, r) = probar(n, &mal, false);
            assert!(r.is_err(), "{n}");
            assert!(!hay(&d, "ULUS10041") && !d.join(t).with_extension("parcial").exists(), "{n}");
        }
        // De otra región, pero su .ini dice que también sirve.
        assert_eq!(probar("varios", &[("ULES00151/textures.ini", "[games]\nULUS10041 = textures.ini")], false).1, Ok(1));
        assert_eq!(id_de("../../etc"), None);
    }
}
