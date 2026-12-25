//! Partidas de PSP entre el celular y el PC: una carpeta de SAVEDATA viaja entera, como un paquete zip.
//! Este archivo es el mismo en los dos lados. Lo que llega por la red se revisa aquí antes de tocar el
//! disco (nombres, topes) y la carpeta que había siempre queda copiada. Firmado: CAZU
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub const TOPE: u64 = 32 << 20;
pub const ARCHIVOS: usize = 64;
pub type Archivos = Vec<(String, Vec<u8>)>;

/// Windows trata estos nombres como aparatos, no como archivos.
fn reservado(n: &str) -> bool {
    let b = n.split('.').next().unwrap_or("").to_ascii_uppercase();
    matches!(b.as_str(), "CON" | "PRN" | "AUX" | "NUL") || (b.len() == 4 && (b.starts_with("COM") || b.starts_with("LPT")) && b.as_bytes()[3].is_ascii_digit())
}
pub fn carpeta_ok(n: &str) -> bool {
    !n.is_empty() && n.len() <= 64 && n.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-') && !reservado(n)
}
pub fn archivo_ok(n: &str) -> bool {
    !n.is_empty() && n.len() <= 64 && !n.starts_with('.') && !n.ends_with(['.', ' ']) && !n.contains("..")
        && n.bytes().all(|c| c.is_ascii_alphanumeric() || b"_-. ()".contains(&c)) && !reservado(n)
}
/// Las carpetas de un juego empiezan por su serie («ULUS10000DATA00»).
pub fn de_la_serie(carpeta: &str, serie: &str) -> bool {
    let s: String = serie.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_uppercase();
    s.len() >= 8 && carpeta_ok(carpeta) && carpeta.to_ascii_uppercase().starts_with(&s)
}

fn revisar(a: &Archivos) -> Result<(), String> {
    if a.is_empty() { return Err("La partida vino vacía".into()) }
    if a.len() > ARCHIVOS { return Err("Esa partida trae demasiados archivos".into()) }
    if a.iter().map(|x| x.1.len() as u64).sum::<u64>() > TOPE { return Err("Esa partida pesa demasiado".into()) }
    let mut vistos = std::collections::HashSet::new();
    if a.iter().any(|(n, _)| !archivo_ok(n) || !vistos.insert(n.to_ascii_uppercase())) { return Err("La partida trae un nombre de archivo que no acepto".into()) }
    Ok(())
}

/// Los archivos sueltos de una carpeta de partida (sin subcarpetas ni enlaces) y la fecha del más nuevo, en segundos.
pub fn leer(dir: &Path) -> Result<(Archivos, u64), String> {
    let mal = |e: std::io::Error| format!("No pude leer la partida: {e}");
    let (mut a, mut fecha, mut pesa) = (Vec::new(), 0, 0u64);
    for f in std::fs::read_dir(dir).map_err(mal)? {
        let f = f.map_err(mal)?;
        if !f.file_type().map_err(mal)?.is_file() { continue }
        let m = f.metadata().map_err(mal)?;
        pesa += m.len();
        if pesa > TOPE || a.len() >= ARCHIVOS { return Err("Esa partida pesa demasiado".into()) }
        fecha = fecha.max(m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs()));
        a.push((f.file_name().to_string_lossy().into_owned(), std::fs::read(f.path()).map_err(mal)?));
    }
    a.sort();
    Ok((a, fecha))
}

pub fn huella(a: &Archivos) -> String {
    let mut h = Sha256::new();
    let mut orden: Vec<_> = a.iter().collect();
    orden.sort();
    for (n, d) in orden { h.update((n.len() as u64).to_le_bytes()); h.update(n.as_bytes()); h.update((d.len() as u64).to_le_bytes()); h.update(d); }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

pub fn empacar(a: &Archivos) -> Result<Vec<u8>, String> {
    revisar(a)?;
    let mal = |e: String| format!("No pude armar el paquete: {e}");
    let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (n, d) in a {
        z.start_file(n.as_str(), zip::write::SimpleFileOptions::default()).map_err(|e| mal(e.to_string()))?;
        z.write_all(d).map_err(|e| mal(e.to_string()))?;
    }
    Ok(z.finish().map_err(|e| mal(e.to_string()))?.into_inner())
}

pub fn desempacar(paquete: &[u8]) -> Result<Archivos, String> {
    let mal = "La partida llegó dañada. Pásala otra vez.";
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(paquete)).map_err(|_| mal)?;
    if z.len() > ARCHIVOS { return Err("Esa partida trae demasiados archivos".into()) }
    let (mut a, mut queda) = (Vec::new(), TOPE);
    for i in 0..z.len() {
        let f = z.by_index(i).map_err(|_| mal)?;
        let n = f.name().to_string();
        if !archivo_ok(&n) { return Err("La partida trae un nombre de archivo que no acepto".into()) }
        // Se lee un byte de más: el tamaño que dice el zip no se cree.
        let mut d = Vec::new();
        f.take(queda + 1).read_to_end(&mut d).map_err(|_| mal)?;
        queda = queda.checked_sub(d.len() as u64).ok_or("Esa partida pesa demasiado")?;
        a.push((n, d));
    }
    revisar(&a)?;
    a.sort();
    Ok(a)
}

/// Deja en `destino` la partida `a`. Se arma en `temporal` (al lado, mismo disco) y se cambia de nombre al final;
/// la que había queda entera dentro de `copias`.
pub fn reemplazar(destino: &Path, temporal: &Path, copias: &Path, a: &Archivos) -> Result<(), String> {
    revisar(a)?;
    let mal = |e: std::io::Error| format!("No pude guardar la partida: {e}");
    let _ = std::fs::remove_dir_all(temporal);
    let hecho = (|| -> Result<(), String> {
        std::fs::create_dir_all(temporal).map_err(mal)?;
        for (n, d) in a { std::fs::write(temporal.join(n), d).map_err(mal)?; }
        let n = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let copia: PathBuf = copias.join(format!("{n:020}"));
        let habia = destino.exists();
        if habia {
            std::fs::create_dir_all(copias).map_err(mal)?;
            std::fs::rename(destino, &copia).map_err(mal)?;
        } else if let Some(p) = destino.parent() { std::fs::create_dir_all(p).map_err(mal)?; }
        std::fs::rename(temporal, destino).map_err(|e| { if habia { let _ = std::fs::rename(&copia, destino); } mal(e) })
    })();
    if hecho.is_err() { let _ = std::fs::remove_dir_all(temporal); }
    hecho
}

#[allow(dead_code)] // solo lo usa el celular
/// Qué hacer con una partida: huella en cada lado (None = no está) y la de la última vez que quedaron iguales.
pub fn que_hacer(cel: Option<&str>, pc: Option<&str>, base: Option<&str>) -> &'static str {
    match (cel, pc) {
        (Some(c), Some(p)) if c == p => "igual",
        (Some(c), Some(_)) if base == Some(c) => "traer",
        (Some(_), Some(p)) if base == Some(p) => "llevar",
        (Some(_), Some(_)) => "choque",
        (Some(_), None) => "llevar",
        (None, Some(_)) => "traer",
        (None, None) => "igual",
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn a(n: &str) -> Archivos { vec![(n.into(), b"hola".to_vec())] }

    #[test]
    fn nombres() {
        for n in ["ULUS10000DATA00", "NPJH-50_1"] { assert!(carpeta_ok(n), "{n}"); }
        for n in ["", "..", "a/b", "a\\b", "a.b", "CON", "com1", "ñ", &"a".repeat(65)] { assert!(!carpeta_ok(n), "{n}"); }
        for n in ["PARAM.SFO", "DATA.BIN", "ICON0.PNG", "save (1).dat"] { assert!(archivo_ok(n), "{n}"); }
        for n in ["..", ".x", "a..b", "a/b", "a\\b", "c:x", "x.", "x ", "NUL", "aux.txt", "a\0"] { assert!(!archivo_ok(n), "{n}"); }
        assert!(de_la_serie("ULUS10000DATA00", "ULUS-10000") && de_la_serie("ulus10000x", "ULUS10000"));
        assert!(!de_la_serie("ULES00001", "ULUS-10000") && !de_la_serie("ULUS10000", "") && !de_la_serie("ULUS10000", "ULUS"));
    }

    #[test]
    fn topes_y_paquetes_danados() {
        let mut uno = a("a");
        uno.push(("b".into(), vec![7; 100]));
        let z = empacar(&uno).unwrap();
        assert_eq!(desempacar(&z).unwrap(), uno);
        assert!(desempacar(b"nada").is_err());
        assert!(desempacar(&z[..z.len() - 30]).is_err());
        assert!(empacar(&vec![]).is_err());
        assert!(empacar(&vec![("g".into(), vec![0; TOPE as usize + 1])]).is_err());
        assert!(empacar(&(0..=ARCHIVOS).map(|i| (format!("f{i}"), vec![])).collect()).is_err());
        assert!(empacar(&vec![("A".into(), vec![]), ("a".into(), vec![])]).is_err());
        // Un zip armado a mano con rutas, subcarpetas o que se infla de más.
        let zip = |n: &str, d: &[u8]| {
            let mut w = zip::ZipWriter::new(std::io::Cursor::new(vec![]));
            w.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            w.write_all(d).unwrap();
            w.finish().unwrap().into_inner()
        };
        assert!(desempacar(&zip("../fuera", b"x")).is_err());
        assert!(desempacar(&zip("sub/x", b"x")).is_err());
        assert!(desempacar(&zip("bomba", &vec![0; TOPE as usize + 1])).is_err());
    }

    #[test]
    fn copia_antes_de_pisar() {
        let d = std::env::temp_dir().join(format!("rex_psp_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (dest, tmp, copias) = (d.join("SAVEDATA/X"), d.join("tmp"), d.join("copias"));
        reemplazar(&dest, &tmp, &copias, &a("uno")).unwrap();
        assert!(!copias.exists() && !tmp.exists());
        reemplazar(&dest, &tmp, &copias, &a("dos")).unwrap();
        assert_eq!(leer(&dest).unwrap().0, a("dos"));
        let vieja = std::fs::read_dir(&copias).unwrap().next().unwrap().unwrap().path();
        assert_eq!(leer(&vieja).unwrap().0, a("uno"));
        // Un nombre malo no toca nada.
        assert!(reemplazar(&dest, &tmp, &copias, &a("../x")).is_err());
        assert_eq!(leer(&dest).unwrap().0, a("dos"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn sentidos() {
        assert_eq!(que_hacer(Some("a"), Some("a"), None), "igual");
        assert_eq!(que_hacer(Some("a"), Some("b"), Some("a")), "traer");
        assert_eq!(que_hacer(Some("a"), Some("b"), Some("b")), "llevar");
        assert_eq!(que_hacer(Some("a"), Some("b"), Some("c")), "choque");
        assert_eq!(que_hacer(Some("a"), Some("b"), None), "choque");
        assert_eq!(que_hacer(Some("a"), None, Some("a")), "llevar");
        assert_eq!(que_hacer(None, Some("b"), None), "traer");
    }
}
