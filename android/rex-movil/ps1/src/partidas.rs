//! Partidas de PS1: la tarjeta de memoria (.mcr, 128 KB, el formato de siempre) y las partidas rápidas.
//! Regla: primero se escribe al lado y luego se cambia el nombre, y siempre quedan copias anteriores.
//! Firmado: CAZU
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const COPIAS: usize = 8;

/// `id` va en nombres de archivo.
pub fn limpio(id: &str) -> String {
    let s: String = id.chars().map(|c| if c.is_control() || r#"\/:*?"<>|"#.contains(c) { '_' } else { c }).take(80).collect();
    let s = s.trim_matches(|c: char| c == '.' || c.is_whitespace());
    if s.is_empty() { "juego".into() } else { s.into() }
}

pub fn escribir(p: &Path, datos: &[u8]) -> Result<(), String> {
    let error = |e: std::io::Error| format!("No pude guardar: {e}");
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(error)? }
    let mut n = p.as_os_str().to_owned();
    n.push(".tmp");
    let tmp = PathBuf::from(n);
    let mut f = std::fs::File::create(&tmp).map_err(error)?;
    // Sin sync_all, si se apaga el celular puede quedar vacía.
    f.write_all(datos).and_then(|_| f.sync_all()).and_then(|_| std::fs::rename(&tmp, p)).map_err(error)
}

/// ¿Es una tarjeta con formato? (empieza por «MC»)
pub fn tarjeta_buena(d: &[u8]) -> bool { d.len() == 0x20000 && d.starts_with(b"MC") }

pub struct Tarjeta { ruta: PathBuf, copias: PathBuf, ultima: Vec<u8>, copiada: bool }

impl Tarjeta {
    pub fn nueva(dir: &Path, id: &str) -> Self {
        let id = limpio(id);
        Tarjeta { ruta: dir.join(format!("{id}.mcr")), copias: dir.join("copias").join(id), ultima: vec![], copiada: false }
    }
    /// Pone la tarjeta guardada en la consola antes del primer cuadro. Si la del disco está dañada, usa la copia más nueva.
    pub fn cargar(&mut self, en: &mut [u8]) {
        let buena = |p: &Path| std::fs::read(p).ok().filter(|d| tarjeta_buena(d) && d.len() == en.len());
        let d = buena(&self.ruta).or_else(|| self.lista().iter().find_map(|p| buena(p)));
        if let Some(d) = d { en.copy_from_slice(&d) }
        self.ultima = en.to_vec();
    }
    /// Copias, de la más nueva a la más vieja.
    fn lista(&self) -> Vec<PathBuf> {
        let mut v: Vec<_> = std::fs::read_dir(&self.copias).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "mcr")).collect();
        v.sort();
        v.reverse();
        v
    }
    /// Guarda si el juego cambió la tarjeta. Una copia de la anterior por sesión. true = guardó.
    pub fn guardar(&mut self, de: &[u8]) -> Result<bool, String> {
        if de == self.ultima { return Ok(false) }
        if !tarjeta_buena(de) { return Ok(false) } // a medio formatear
        if !self.copiada && self.ruta.exists() {
            let _ = std::fs::create_dir_all(&self.copias);
            let ahora = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos());
            std::fs::copy(&self.ruta, self.copias.join(format!("{ahora:020}.mcr"))).map_err(|e| format!("No pude hacer la copia: {e}"))?;
            for viejo in self.lista().into_iter().skip(COPIAS) { let _ = std::fs::remove_file(viejo); }
        }
        escribir(&self.ruta, de)?;
        self.copiada = true;
        self.ultima = de.to_vec();
        Ok(true)
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn nunca_se_pierde() {
        let d = std::env::temp_dir().join(format!("rex_mcr_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let hacer = |n: u8| { let mut t = vec![0u8; 0x20000]; t[..2].copy_from_slice(b"MC"); t[9000] = n; t };
        for n in 1..=12u8 {
            let mut t = Tarjeta::nueva(&d, "FIFA: 99");
            let mut mem = vec![0u8; 0x20000];
            t.cargar(&mut mem);
            assert_eq!(mem[9000], n - 1);
            assert!(!t.guardar(&vec![0u8; 0x20000]).unwrap(), "una tarjeta vacía no pisa la buena");
            assert!(t.guardar(&hacer(n)).unwrap());
            assert!(!t.guardar(&hacer(n)).unwrap());
        }
        assert_eq!(std::fs::read_dir(d.join("copias/FIFA_ 99")).unwrap().count(), COPIAS);
        // La principal se daña: entra la copia más nueva.
        std::fs::write(d.join("FIFA_ 99.mcr"), b"rota").unwrap();
        let mut mem = vec![0u8; 0x20000];
        Tarjeta::nueva(&d, "FIFA: 99").cargar(&mut mem);
        assert_eq!(mem[9000], 11);
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(limpio("../.."), "_");
    }
}
