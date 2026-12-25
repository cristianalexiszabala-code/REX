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
    let error = |e: std::io::Error| if e.raw_os_error() == Some(28) { "No hay espacio en el teléfono para guardar. Libera un poco y guarda otra vez.".to_string() } else { format!("No pude guardar: {e}") };
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(error)? }
    let mut n = p.as_os_str().to_owned();
    n.push(".tmp");
    let tmp = PathBuf::from(n);
    let mut f = std::fs::File::create(&tmp).map_err(error)?;
    // Sin sync_all, si se apaga el celular puede quedar vacía.
    f.write_all(datos).and_then(|_| f.sync_all()).and_then(|_| std::fs::rename(&tmp, p)).map_err(|e| { let _ = std::fs::remove_file(&tmp); error(e) })
}

/// Como `escribir`, y lo que había queda en .bak. Si no se puede escribir, lo de antes sigue en su sitio.
pub fn escribir_con_copia(p: &Path, datos: &[u8]) -> Result<(), String> {
    let nuevo = p.with_extension("nuevo");
    if let Err(e) = escribir(&nuevo, datos) {
        // Sin espacio: la copia más vieja deja su lugar, siempre que haya otra.
        if !p.exists() || std::fs::remove_file(copia_de(p)).is_err() { return Err(e) }
        escribir(&nuevo, datos)?;
    }
    if p.exists() { let _ = std::fs::rename(p, copia_de(p)); }
    std::fs::rename(&nuevo, p).map_err(|e| format!("No pude guardar: {e}"))
}
pub fn copia_de(p: &Path) -> PathBuf { p.with_extension("estado.bak") }

const LZ4: &[u8; 8] = b"REX-LZ4\0";
pub fn apretar(b: &[u8]) -> Vec<u8> { [&LZ4[..], &(b.len() as u64).to_le_bytes(), &lz4_flex::block::compress(b)].concat() }
/// None = no viene apretada (las de antes). Error = dañada.
pub fn soltar(b: &[u8]) -> Option<Result<Vec<u8>, String>> {
    let r = b.strip_prefix(LZ4)?;
    let tam = r.get(..8).map_or(u64::MAX, |x| u64::from_le_bytes(x.try_into().unwrap()));
    Some(if tam > 256 << 20 { None } else { lz4_flex::block::decompress(&r[8..], tam as usize).ok().filter(|d| d.len() as u64 == tam) }.ok_or_else(|| "Esa partida rápida está dañada".into()))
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
    /// Lo siguiente que se guarde deja copia aunque en esta sesión ya haya una.
    pub fn copiar_otra(&mut self) { self.copiada = false }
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

/// Las partidas de PSP son carpetas (PSP/SAVEDATA/<juego>). Cuando el juego guarda, queda una copia de esa carpeta.
pub struct Carpetas { de: PathBuf, copias: PathBuf, hasta: SystemTime, sesion: std::collections::HashMap<PathBuf, (u32, PathBuf, SystemTime)> }
impl Carpetas {
    pub fn nueva(de: PathBuf, copias: PathBuf) -> Self { let mut c = Carpetas { de, copias, hasta: UNIX_EPOCH, sesion: Default::default() }; c.hasta = c.cambiadas().0; c }
    /// Lo último que se escribió y las carpetas que cambiaron desde la vez pasada.
    fn cambiadas(&self) -> (SystemTime, Vec<PathBuf>) {
        let (mut fin, mut v) = (self.hasta, vec![]);
        for d in std::fs::read_dir(&self.de).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
            let m = std::fs::read_dir(&d).into_iter().flatten().flatten().filter_map(|e| e.metadata().ok()?.modified().ok()).max();
            if let Some(m) = m.filter(|m| *m > self.hasta) { fin = fin.max(m); v.push(d) }
        }
        (fin, v)
    }
    pub fn revisar(&mut self) -> Result<bool, String> {
        let (fin, v) = self.cambiadas();
        // A medio escribir se espera a la vuelta siguiente.
        if v.is_empty() || fin.elapsed().is_ok_and(|e| e.as_millis() < 1500) { return Ok(false) }
        for d in v {
            let dir = self.copias.join(d.file_name().unwrap_or_default());
            let a = dir.join(format!("{:020}", fin.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_nanos())));
            std::fs::create_dir_all(&a).map_err(|e| format!("No pude hacer la copia: {e}"))?;
            for f in std::fs::read_dir(&d).into_iter().flatten().flatten().filter(|f| f.path().is_file()) {
                std::fs::copy(f.path(), a.join(f.file_name())).map_err(|e| format!("No pude hacer la copia: {e}"))?;
            }
            // Un juego que guarda solo gastaría todas las copias: queda siempre la primera de la sesión y, después, una cada 10 minutos.
            let (n, antes, cuando) = self.sesion.remove(&dir).unwrap_or((0, a.clone(), fin));
            let pronto = n > 1 && fin.duration_since(cuando).is_ok_and(|t| t.as_secs() < 600);
            if pronto && antes != a { let _ = std::fs::remove_dir_all(&antes); }
            self.sesion.insert(dir.clone(), (n + 1, a, if pronto { cuando } else { fin }));
            let mut l: Vec<_> = std::fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).collect();
            l.sort();
            for viejo in l.iter().rev().skip(COPIAS) { let _ = std::fs::remove_dir_all(viejo); }
        }
        self.hasta = fin;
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
    #[test]
    fn copia_las_carpetas_de_psp() {
        let d = std::env::temp_dir().join(format!("rex_psp_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (de, co) = (d.join("SAVEDATA"), d.join("copias"));
        let mut c = Carpetas::nueva(de.clone(), co.clone());
        assert!(!c.revisar().unwrap());
        std::fs::create_dir_all(de.join("ULUS1")).unwrap();
        std::fs::write(de.join("ULUS1/DATA.BIN"), b"uno").unwrap();
        assert!(!c.revisar().unwrap(), "recién escrito: espera");
        std::thread::sleep(std::time::Duration::from_millis(1600));
        assert!(c.revisar().unwrap());
        assert!(!c.revisar().unwrap());
        let v = std::fs::read_dir(co.join("ULUS1")).unwrap().next().unwrap().unwrap().path();
        assert_eq!(std::fs::read(v.join("DATA.BIN")).unwrap(), b"uno");
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn sin_poder_escribir_queda_lo_de_antes() {
        let d = std::env::temp_dir().join(format!("rex_copia_{}", std::process::id()));
        let f = d.join("0.estado");
        escribir_con_copia(&f, b"uno").unwrap();
        escribir_con_copia(&f, b"dos").unwrap();
        assert_eq!((std::fs::read(&f).unwrap(), std::fs::read(copia_de(&f)).unwrap()), (b"dos".to_vec(), b"uno".to_vec()));
        // Una carpeta donde va el archivo de paso: no se puede escribir.
        std::fs::create_dir_all(d.join("0.nuevo.tmp")).unwrap();
        assert!(escribir_con_copia(&f, b"tres").is_err());
        assert_eq!(std::fs::read(&f).unwrap(), b"dos");
        let _ = std::fs::remove_dir_all(d);
    }
    #[test]
    fn apretada_vuelve_igual() {
        let b: Vec<u8> = (0..300_000u32).map(|i| if i % 1000 < 900 { 0 } else { (i * 7) as u8 }).collect();
        let a = apretar(&b);
        assert!(a.len() < b.len() / 4);
        assert_eq!(soltar(&a).unwrap().unwrap(), b);
        assert!(soltar(&a[..a.len() / 2]).unwrap().is_err() && soltar(&a[..10]).unwrap().is_err() && soltar(&b).is_none());
    }

    #[test]
    fn traer_una_deja_copia_de_hoy() {
        let d = std::env::temp_dir().join(format!("rex_traer_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let hacer = |n: u8| { let mut t = vec![0u8; 0x20000]; t[..2].copy_from_slice(b"MC"); t[9000] = n; t };
        let mut t = Tarjeta::nueva(&d, "a");
        for n in 1..=3 { t.guardar(&hacer(n)).unwrap(); }
        t.copiar_otra();
        t.guardar(&hacer(9)).unwrap();
        assert_eq!(std::fs::read(&t.lista()[0]).unwrap()[9000], 3);
        let _ = std::fs::remove_dir_all(&d);
    }
}
