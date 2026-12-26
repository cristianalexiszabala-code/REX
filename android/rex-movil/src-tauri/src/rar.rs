//! Leer .rar (4 y 5) con `rar-reader`: Rust puro, BSD, portado de libarchive; nada del código de UnRAR.
//! Es una copia (../rar-reader) que además abre los que tienen clave. No abre los RAR 4 «sólidos» a partir de su segundo archivo. Firmado: CAZU
use rar_reader::{Archive, Error, LimitKind, Limits, Unsupported};
use std::io::{Read, Seek, Write};

type R<T> = Result<T, String>;
/// Así pide la página la clave; `CLAVE_MALA` = la que escribió no abre.
pub const PIDE_CLAVE: &str = "clave:pide";
pub const CLAVE_MALA: &str = "clave:mala";
pub const FALTAN: &str = if cfg!(target_os = "android") { "Faltan partes de este .rar. Ponlas todas en tu carpeta de juegos, toca «Buscar juegos» y ábrelo desde ahí." } else { "Faltan partes de este .rar. Ponlas todas en la misma carpeta y prueba otra vez." };

pub trait Fuente: Read + Seek {}
impl<T: Read + Seek> Fuente for T {}
pub struct Rar<'a>(Archive<Box<dyn Fuente + 'a>>);

/// «FIFA.part2.rar» → ("fifa.part", 1); «FIFA.rar» → ("fifa", 0); «FIFA.r00» → ("fifa", 1).
pub fn parte(nombre: &str) -> Option<(String, u32)> {
    let n = nombre.to_ascii_lowercase();
    let (antes, ext) = n.rsplit_once('.')?;
    let num = |x: &str| x.bytes().all(|b| b.is_ascii_digit()).then(|| x.parse::<u32>().ok()).flatten();
    if ext == "rar" {
        return Some(match antes.rsplit_once(".part").and_then(|(b, x)| Some((b, num(x)?.checked_sub(1)?))) {
            Some((b, k)) => (format!("{b}.part"), k),
            None => (antes.to_string(), 0),
        });
    }
    let serie = match ext.as_bytes() { [b'r', _, _] => 1, [b's', _, _] => 101, _ => return None };
    Some((antes.to_string(), serie + num(&ext[1..])?))
}

/// El nombre del juego sin «.part1».
pub fn sin_parte(nombre: &str) -> String {
    match parte(nombre) {
        Some((b, _)) if b.ends_with(".part") => format!("{}.rar", nombre.get(..b.len() - 5).unwrap_or(nombre)),
        _ => nombre.to_string(),
    }
}

pub fn mal(e: Error) -> String {
    const APARTE: &str = if cfg!(target_os = "android") { "Descomprímelo con la app ZArchiver (gratis) y abre el juego aquí." } else { "Descomprímelo con 7-Zip (gratis) y abre el juego aquí." };
    match e {
        Error::Io(e) | Error::Output(e) => crate::play_comprimido::mal(e),
        Error::Unsupported(Unsupported::EncryptedData | Unsupported::EncryptedHeaders) => PIDE_CLAVE.into(),
        Error::WrongPassword => CLAVE_MALA.into(),
        Error::MissingVolume(_) | Error::NotFirstVolume | Error::WrongVolume { .. } => FALTAN.into(),
        Error::Corrupt(_) | Error::Truncated | Error::ChecksumMismatch | Error::NotRar => "El .rar está dañado o incompleto. Bájalo otra vez.".into(),
        Error::Limit(LimitKind::Memory) => format!("Este .rar pide más memoria de la que tienes libre. {APARTE}"),
        _ => format!("Este .rar está hecho de una forma que REX todavía no abre. {APARTE}"),
    }
}

/// `partes` = de la segunda en adelante, en orden. `libre` = RAM libre, para no pasarse con el diccionario.
pub fn abrir<'a>(f: Box<dyn Fuente + 'a>, partes: Vec<std::fs::File>, libre: u64, clave: Option<&str>) -> R<Rar<'a>> {
    let mut l = Limits::default();
    l.max_memory = (libre / 2).clamp(192 << 20, if cfg!(target_pointer_width = "32") { 512 << 20 } else { 2 << 30 });
    // Un disco de PS3 pesa hasta 50 GB, y uno con mucho relleno se comprime muchísimo. El espacio se mira aparte.
    (l.max_entry_size, l.max_total_size, l.max_ratio) = (64 << 30, u64::MAX, u64::MAX);
    let mut partes = partes.into_iter();
    let otra = |_| Ok(partes.next().map(|f| Box::new(std::io::BufReader::with_capacity(1 << 20, f)) as Box<dyn Fuente>));
    Archive::with_password(f, otra, l, clave).map(Rar).map_err(mal)
}

impl Rar<'_> {
    /// (nombre, tamaño); lo que no es un archivo (carpetas, enlaces) sale con «/» al final.
    pub fn indice(&self) -> Vec<(String, u64)> {
        self.0.entries().iter().map(|e| (if e.is_file() { e.name.clone() } else { format!("{}/", e.name.trim_end_matches('/')) }, e.size)).collect()
    }

    /// Saca el archivo `i` y comprueba su huella. Se escribe en otro hilo, como en los .zip y .7z.
    pub fn sacar(&mut self, i: usize, a: &mut (dyn Write + Send), seguir: &mut dyn FnMut(u64) -> std::io::Result<()>) -> R<()> {
        std::thread::scope(|hilos| {
            let (tx, rx) = std::sync::mpsc::sync_channel::<Vec<u8>>(3);
            let escritor = hilos.spawn(move || {
                for b in rx { a.write_all(&b)? }
                a.flush()
            });
            let mut w = Canal { tx, junto: Vec::with_capacity(BLOQUE), seguir };
            let r = self.0.extract(i, &mut w).map_err(mal).and_then(|_| w.flush().map_err(crate::play_comprimido::mal));
            drop(w);
            // Si falló la escritura (sin espacio), ese es el error que vale.
            escritor.join().unwrap_or_else(|_| Err(std::io::Error::other("fallo al escribir"))).map_err(crate::play_comprimido::mal).and(r)
        })
    }
}

const BLOQUE: usize = 1 << 20;
struct Canal<'a> { tx: std::sync::mpsc::SyncSender<Vec<u8>>, junto: Vec<u8>, seguir: &'a mut dyn FnMut(u64) -> std::io::Result<()> }
impl Write for Canal<'_> {
    fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
        self.junto.extend_from_slice(b);
        if self.junto.len() >= BLOQUE { self.flush()? }
        Ok(b.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        if self.junto.is_empty() { return Ok(()) }
        (self.seguir)(self.junto.len() as u64)?;
        let b = std::mem::replace(&mut self.junto, Vec::with_capacity(BLOQUE));
        self.tx.send(b).map_err(|_| std::io::Error::other("fallo al escribir"))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    /// Este archivo también lo prueba el PC: las muestras están en la app del celular.
    fn muestras() -> std::path::PathBuf {
        let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        [d.join("pruebas/rar"), d.join("../android/rex-movil/src-tauri/pruebas/rar")].into_iter().find(|p| p.is_dir()).unwrap()
    }

    fn muestra(n: &str) -> std::fs::File {
        std::fs::File::open(muestras().join(format!("test_{n}.rar"))).unwrap()
    }
    fn todo(n: &str, partes: &[&str]) -> R<Vec<u64>> {
        let mut a = abrir(Box::new(muestra(n)), partes.iter().map(|p| muestra(p)).collect(), 0, None)?;
        a.indice().iter().enumerate().filter(|(_, x)| !x.0.ends_with('/')).map(|(i, x)| {
            let mut v = Vec::new();
            a.sacar(i, &mut v, &mut |_| Ok(()))?;
            assert_eq!(v.len() as u64, x.1);
            Ok(x.1)
        }).collect()
    }

    /// La biblioteca comprueba la huella de cada archivo: si sale, salió bien.
    #[test]
    fn viejos_nuevos_solidos_y_partidos() {
        assert_eq!(todo("read_format_rar_compress_normal", &[]).unwrap()[0], 20111);
        assert_eq!(todo("read_format_rar5_multiple_files_solid", &[]).unwrap().len(), 4);
        let p = ["rar_multivolume_single_file.part1", "rar_multivolume_single_file.part2", "rar_multivolume_single_file.part3"];
        assert_eq!(todo(p[0], &p[1..]).unwrap().len(), 1);
        for (a, b) in [(p[0], &p[1..2]), (p[0], &[]), (p[1], &p[2..])] { assert_eq!(todo(a, b).unwrap_err(), FALTAN) }
        for c in ["read_format_rar5_encrypted", "read_format_rar4_encrypted_filenames"] { assert_eq!(todo(c, &[]).unwrap_err(), PIDE_CLAVE) }
    }

    /// Hechos con RAR 6.23 (`-ma4`/`-ma5`). «partidos» también esconden los nombres.
    #[test]
    fn con_clave() {
        let d = std::env::var("REX_RAR").map_or_else(|_| muestras().join("clave"), Into::into);
        let probar = |n: &str, clave: Option<&str>| -> R<usize> {
            let mut l: Vec<_> = std::fs::read_dir(&d).unwrap().flatten().map(|e| e.path()).filter(|p| { let x = p.file_name().unwrap().to_str().unwrap(); x == format!("{n}.rar") || x.starts_with(&format!("{n}.part")) }).collect();
            l.sort();
            let mut l = l.iter().map(|p| std::fs::File::open(p).unwrap());
            let mut a = abrir(Box::new(l.next().unwrap()), l.collect(), 0, clave)?;
            let n = a.indice();
            // Del último al primero: en los sólidos obliga a volver a empezar.
            for i in (0..n.len()).rev() { let mut v = vec![]; a.sacar(i, &mut v, &mut |_| Ok(()))?; assert_eq!(v.len() as u64, n[i].1); }
            Ok(n.len())
        };
        for v in [4, 5] {
            for (n, clave, cuantos) in [("clave", "clave1", 3), ("nombres", "claveñ", 3), ("partido", "clave1", 2), ("partidon", "clave1", 2), ("crudo", "clave1", 1), ("solido", "clave1", 3), ("larga", "www.unapaginamuylargadejuegos.example.org", 1)] {
                if v == 4 && n == "solido" { continue }
                let n = format!("{n}_{v}");
                assert_eq!(probar(&n, Some(clave)).as_ref(), Ok(&cuantos), "{n}");
                assert_eq!(probar(&n, Some("otra")).unwrap_err(), CLAVE_MALA, "{n}");
                assert_eq!(probar(&n, None).unwrap_err(), PIDE_CLAVE, "{n}");
            }
        }
    }

    #[test]
    fn cancelar_a_mitad() {
        let mut a = abrir(Box::new(muestra("read_format_rar_compress_normal")), vec![], 0, None).unwrap();
        assert_eq!(a.sacar(0, &mut Vec::new(), &mut |_| Err(std::io::Error::other("Cancelado"))).unwrap_err(), "Cancelado");
    }

    #[test]
    fn nombres_de_las_partes() {
        for (n, e) in [("FIFA.part2.rar", ("fifa.part", 1)), ("FIFA.part01.RAR", ("fifa.part", 0)), ("FIFA.rar", ("fifa", 0)), ("FIFA.r00", ("fifa", 1)), ("FIFA.s00", ("fifa", 101))] {
            assert_eq!(parte(n), Some((e.0.to_string(), e.1)), "{n}");
        }
        for n in ["a.zip", "a.z01", "a.001", "a.rex", "sin"] { assert_eq!(parte(n), None, "{n}") }
        assert_eq!((sin_parte("FIFA 12.part1.rar").as_str(), sin_parte("FIFA.rar").as_str()), ("FIFA 12.rar", "FIFA.rar"));
    }
}
