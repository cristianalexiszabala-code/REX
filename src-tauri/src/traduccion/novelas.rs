//! Novelas visuales con guiones KAG: TyranoScript/TyranoBuilder y Kirikiri (KAG3).
//! Lo que se traduce y cómo se reescribe está en kag.rs; aquí, dónde vive cada juego:
//! - Tyrano en carpeta (data/scenario): se guarda el original en REX_original/scenario.
//! - Tyrano NW.js (package.nw): el original pasa a REX_original/package.nw y se arma uno nuevo.
//! - Tyrano Electron (resources/app.asar): se saca a resources/app, que Electron usa antes
//!   que app.asar. El app.asar no se toca; «Deshacer» borra resources/app.
//! - Kirikiri (.xp3): se crea un patchN.xp3 con los .ks traducidos; los .xp3 del juego no se tocan.
//! Firmado: CAZU
use super::{kag, xp3};
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

pub(super) const MARCA: &str = "rex_traduccion.txt";
pub(super) const RESPALDO: &str = "REX_original";
type Buscar<'a> = &'a dyn Fn(&str) -> Option<String>;

pub enum Juego {
    Tyrano(Tyrano),
    Kirikiri(Kirikiri),
}

pub enum Tyrano {
    /// La carpeta data/scenario y la carpeta del juego.
    Carpeta { scenario: PathBuf, juego: PathBuf },
    /// El package.nw (zip) de NW.js.
    Nw(PathBuf),
    /// resources/app.asar de Electron.
    Asar(PathBuf),
}

pub struct Kirikiri {
    pub juego: PathBuf,
}

fn es_ks(n: &str) -> bool {
    n.to_lowercase().ends_with(".ks")
}

/// Busca un juego Tyrano o Kirikiri en la carpeta (o en su carpeta padre si eligieron data/).
pub fn detectar(carpeta: &Path) -> Option<Juego> {
    let asar = carpeta.join("resources").join("app.asar");
    if asar.is_file() && asar_lista(&asar).ok()?.keys().any(|k| k.contains("data/scenario/") && es_ks(k)) {
        return Some(Juego::Tyrano(Tyrano::Asar(asar)));
    }
    let nw = carpeta.join("package.nw");
    if nw.is_file() && zip_ks(&nw).is_ok_and(|v| !v.is_empty()) {
        return Some(Juego::Tyrano(Tyrano::Nw(nw)));
    }
    if let Some(scenario) = carpeta_scenario(carpeta) {
        return Some(Juego::Tyrano(Tyrano::Carpeta { scenario, juego: carpeta.to_path_buf() }));
    }
    let hay_xp3 = fs::read_dir(carpeta).ok()?.flatten().any(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(".xp3"));
    hay_xp3.then(|| Juego::Kirikiri(Kirikiri { juego: carpeta.to_path_buf() }))
}

/// data/scenario con .ks (también si el juego está en una subcarpeta).
fn carpeta_scenario(juego: &Path) -> Option<PathBuf> {
    let mut bases = vec![juego.to_path_buf()];
    if let Ok(rd) = fs::read_dir(juego) {
        bases.extend(rd.flatten().map(|e| e.path()).filter(|p| p.is_dir() && !p.ends_with(RESPALDO)));
    }
    bases.into_iter().map(|b| b.join("data").join("scenario")).find(|p| !ks_de(p).is_empty())
}

/// Los .ks de una carpeta y sus subcarpetas (ruta relativa con /).
fn ks_de(dir: &Path) -> Vec<String> {
    fn ir(base: &Path, d: &Path, v: &mut Vec<String>) {
        for e in fs::read_dir(d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                ir(base, &p, v);
            } else if es_ks(&e.file_name().to_string_lossy()) {
                v.push(p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\', "/"));
            }
        }
    }
    let mut v = Vec::new();
    ir(dir, dir, &mut v);
    v.sort();
    v
}

impl Juego {
    pub fn motor(&self) -> &'static str {
        match self {
            Juego::Tyrano(_) => "TyranoScript",
            Juego::Kirikiri(_) => "Kirikiri",
        }
    }

    /// Guiones originales: (nombre, texto).
    fn guiones(&self) -> Result<Vec<(String, String)>, String> {
        match self {
            Juego::Tyrano(t) => t.guiones(),
            Juego::Kirikiri(k) => k.guiones(),
        }
    }

    /// Todos los textos que se ven (en orden, con repetidos).
    pub fn textos(&self) -> Result<Vec<String>, String> {
        Ok(self.guiones()?.iter().flat_map(|(_, g)| kag::textos(g)).collect())
    }

    pub fn traducido(&self) -> bool {
        match self {
            Juego::Tyrano(Tyrano::Carpeta { juego, .. }) => juego.join(RESPALDO).join("scenario").is_dir(),
            Juego::Tyrano(Tyrano::Nw(nw)) => nw.with_file_name(RESPALDO).join("package.nw").is_file(),
            Juego::Tyrano(Tyrano::Asar(a)) => a.with_file_name("app").join(MARCA).is_file(),
            Juego::Kirikiri(k) => k.juego.join(MARCA).is_file() || k.juego.join(RESPALDO).join(KRKR).join(PUESTO).is_file(),
        }
    }

    /// Pone lo que haya traducido en la memoria. Devuelve cuántos textos cambió.
    pub fn aplicar(&self, buscar: Buscar) -> Result<usize, String> {
        let mut nuevos = Vec::new();
        let mut total = 0;
        for (nombre, g) in self.guiones()? {
            let (s, n) = kag::reescribir(&g, buscar);
            if n > 0 {
                total += n;
                nuevos.push((nombre, s));
            }
        }
        if total == 0 {
            return Err("No hay textos traducidos en la memoria para este juego: primero pulsa Traducir.".into());
        }
        match self {
            Juego::Tyrano(t) => t.poner(nuevos)?,
            Juego::Kirikiri(k) => k.poner(nuevos)?,
        }
        Ok(total)
    }

    pub fn deshacer(&self) -> Result<(), String> {
        if !self.traducido() {
            return Err("Este juego no tiene la traducción de REX puesta.".into());
        }
        match self {
            Juego::Tyrano(Tyrano::Carpeta { scenario, juego }) => {
                let r = juego.join(RESPALDO).join("scenario");
                for n in ks_de(&r) {
                    fs::copy(r.join(&n), scenario.join(&n)).map_err(|e| format!("No pude devolver {n}: {e}"))?;
                }
                fs::remove_dir_all(&r).map_err(|e| e.to_string())?;
            }
            Juego::Tyrano(Tyrano::Nw(nw)) => {
                fs::rename(nw.with_file_name(RESPALDO).join("package.nw"), nw).map_err(|e| format!("No pude devolver package.nw: {e} (¿el juego está abierto?)"))?;
            }
            Juego::Tyrano(Tyrano::Asar(a)) => {
                fs::remove_dir_all(a.with_file_name("app")).map_err(|e| format!("No pude borrar resources/app: {e} (¿el juego está abierto?)"))?;
            }
            Juego::Kirikiri(k) => k.deshacer()?,
        }
        Ok(())
    }
}

// ---------- Tyrano ----------

impl Tyrano {
    fn guiones(&self) -> Result<Vec<(String, String)>, String> {
        let mut v = Vec::new();
        match self {
            Tyrano::Carpeta { scenario, juego } => {
                let r = juego.join(RESPALDO).join("scenario");
                let dir = if r.is_dir() { r } else { scenario.clone() };
                for n in ks_de(&dir) {
                    if let Some(t) = fs::read(dir.join(&n)).ok().and_then(|b| kag::decodificar(&b)) {
                        v.push((n, t));
                    }
                }
            }
            Tyrano::Nw(nw) => {
                let r = nw.with_file_name(RESPALDO).join("package.nw");
                v = zip_ks(if r.is_file() { &r } else { nw })?;
            }
            Tyrano::Asar(a) => {
                let (inicio, lista) = asar_indice(a)?;
                let mut f = fs::File::open(a).map_err(|e| e.to_string())?;
                for (n, e) in lista.iter().filter(|(n, _)| n.contains("data/scenario/") && es_ks(n)) {
                    if let Some(t) = asar_leer(&mut f, a, inicio, n, e).ok().and_then(|b| kag::decodificar(&b)) {
                        v.push((n.clone(), t));
                    }
                }
            }
        }
        Ok(v)
    }

    fn poner(&self, nuevos: Vec<(String, String)>) -> Result<(), String> {
        let sin_permiso = |e: std::io::Error| format!("No pude escribir en la carpeta del juego: {e} (¿el juego está abierto?)");
        match self {
            Tyrano::Carpeta { scenario, juego } => {
                let r = juego.join(RESPALDO).join("scenario");
                if !r.is_dir() {
                    for n in ks_de(scenario) {
                        let d = r.join(&n);
                        fs::create_dir_all(d.parent().unwrap()).map_err(sin_permiso)?;
                        fs::copy(scenario.join(&n), d).map_err(sin_permiso)?;
                    }
                }
                for (n, s) in nuevos {
                    escribir(&scenario.join(n), s.as_bytes())?;
                }
            }
            Tyrano::Nw(nw) => {
                let r = nw.with_file_name(RESPALDO).join("package.nw");
                if !r.is_file() {
                    fs::create_dir_all(r.parent().unwrap()).map_err(sin_permiso)?;
                    fs::rename(nw, &r).map_err(sin_permiso)?;
                }
                let mapa: BTreeMap<String, String> = nuevos.into_iter().collect();
                zip_rehacer(&r, nw, &mapa)?;
            }
            Tyrano::Asar(a) => {
                let app = a.with_file_name("app");
                if !app.join(MARCA).is_file() {
                    if app.exists() {
                        return Err("Ya hay una carpeta resources/app que no es de REX: no la toco.".into());
                    }
                    asar_sacar(a, &app)?;
                    fs::write(app.join(MARCA), "Carpeta creada por REX desde app.asar. Deshacer la borra.\n").map_err(sin_permiso)?;
                }
                for (n, s) in nuevos {
                    escribir(&app.join(n), s.as_bytes())?;
                }
            }
        }
        Ok(())
    }
}

fn escribir(ruta: &Path, b: &[u8]) -> Result<(), String> {
    let tmp = ruta.with_extension("rextmp");
    fs::write(&tmp, b).and_then(|_| fs::rename(&tmp, ruta)).map_err(|e| format!("No pude escribir {}: {e}", ruta.display()))
}

fn zip_ks(ruta: &Path) -> Result<Vec<(String, String)>, String> {
    let f = fs::File::open(ruta).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| format!("package.nw dañado: {e}"))?;
    let mut v = Vec::new();
    for i in 0..z.len() {
        let mut e = z.by_index(i).map_err(|e| e.to_string())?;
        let n = e.name().to_string();
        if n.contains("data/scenario/") && es_ks(&n) {
            let mut b = Vec::new();
            if e.read_to_end(&mut b).is_ok() {
                if let Some(t) = kag::decodificar(&b) {
                    v.push((n, t));
                }
            }
        }
    }
    Ok(v)
}

/// Copia el zip original tal cual y cambia solo los .ks traducidos.
fn zip_rehacer(original: &Path, destino: &Path, nuevos: &BTreeMap<String, String>) -> Result<(), String> {
    let mut z = zip::ZipArchive::new(fs::File::open(original).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let tmp = destino.with_extension("nw.rextmp");
    let mut w = zip::ZipWriter::new(fs::File::create(&tmp).map_err(|e| e.to_string())?);
    let opc = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for i in 0..z.len() {
        let e = z.by_index_raw(i).map_err(|e| e.to_string())?;
        if let Some(s) = nuevos.get(e.name()) {
            let n = e.name().to_string();
            drop(e);
            w.start_file(n, opc).map_err(|e| e.to_string())?;
            w.write_all(s.as_bytes()).map_err(|e| e.to_string())?;
        } else {
            w.raw_copy_file(e).map_err(|e| e.to_string())?;
        }
    }
    w.finish().map_err(|e| e.to_string())?;
    fs::rename(&tmp, destino).map_err(|e| e.to_string())
}

// ---------- app.asar (Electron) ----------

pub struct EntradaAsar {
    offset: u64,
    size: u64,
    unpacked: bool,
}

/// Lista de archivos del app.asar: ruta → dónde está.
fn asar_lista(ruta: &Path) -> Result<BTreeMap<String, EntradaAsar>, String> {
    Ok(asar_indice(ruta)?.1)
}

/// Inicio de los datos y lista de archivos del app.asar.
fn asar_indice(ruta: &Path) -> Result<(u64, BTreeMap<String, EntradaAsar>), String> {
    let mut f = fs::File::open(ruta).map_err(|e| e.to_string())?;
    let mut c = [0u8; 16];
    f.read_exact(&mut c).map_err(|e| e.to_string())?;
    let num = |i: usize| u32::from_le_bytes(c[i..i + 4].try_into().unwrap()) as u64;
    let (tam_cab, largo) = (num(4), num(12));
    if num(0) != 4 || largo > tam_cab || largo > 64 << 20 {
        return Err("app.asar con formato desconocido".into());
    }
    let mut j = vec![0u8; largo as usize];
    f.read_exact(&mut j).map_err(|e| e.to_string())?;
    let v: serde_json::Value = serde_json::from_slice(&j).map_err(|e| format!("app.asar: {e}"))?;
    let mut mapa = BTreeMap::new();
    fn ir(v: &serde_json::Value, pre: &str, m: &mut BTreeMap<String, EntradaAsar>) {
        let Some(files) = v.get("files").and_then(|f| f.as_object()) else { return };
        for (n, e) in files {
            let ruta = if pre.is_empty() { n.clone() } else { format!("{pre}/{n}") };
            if e.get("files").is_some() {
                ir(e, &ruta, m);
            } else if e.get("link").is_none() {
                let offset = e.get("offset").and_then(|o| o.as_str().and_then(|s| s.parse().ok()).or(o.as_u64())).unwrap_or(0);
                let size = e.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
                let unpacked = e.get("unpacked").and_then(|u| u.as_bool()).unwrap_or(false);
                m.insert(ruta, EntradaAsar { offset, size, unpacked });
            }
        }
    }
    ir(&v, "", &mut mapa);
    Ok((8 + tam_cab, mapa))
}

fn asar_leer(f: &mut fs::File, ruta: &Path, inicio: u64, nombre: &str, e: &EntradaAsar) -> Result<Vec<u8>, String> {
    use std::io::{Seek, SeekFrom};
    if e.unpacked {
        let mut u = ruta.as_os_str().to_owned();
        u.push(".unpacked");
        return fs::read(PathBuf::from(u).join(nombre)).map_err(|e| e.to_string());
    }
    f.seek(SeekFrom::Start(inicio + e.offset)).map_err(|e| e.to_string())?;
    let mut b = vec![0u8; e.size as usize];
    f.read_exact(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}

/// Saca todo el app.asar (y app.asar.unpacked) a la carpeta indicada.
fn asar_sacar(ruta: &Path, destino: &Path) -> Result<(), String> {
    use std::io::{Seek, SeekFrom};
    let (inicio, lista) = asar_indice(ruta)?;
    let mut f = fs::File::open(ruta).map_err(|e| e.to_string())?;
    let mut u = ruta.as_os_str().to_owned();
    u.push(".unpacked");
    let unpacked = PathBuf::from(u);
    for (n, e) in &lista {
        if n.split('/').any(|p| p == ".." || p.is_empty()) {
            continue;
        }
        let d = destino.join(n);
        fs::create_dir_all(d.parent().unwrap()).map_err(|e| e.to_string())?;
        if e.unpacked {
            fs::copy(unpacked.join(n), &d).map_err(|er| format!("{n}: {er}"))?;
        } else {
            f.seek(SeekFrom::Start(inicio + e.offset)).map_err(|e| e.to_string())?;
            let mut o = fs::File::create(&d).map_err(|e| e.to_string())?;
            std::io::copy(&mut (&mut f).take(e.size), &mut o).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

// ---------- Kirikiri ----------

impl Kirikiri {
    /// Los .xp3 en el orden en que Kirikiri los carga (el último manda), sin el parche de REX.
    fn archivos(&self) -> Vec<PathBuf> {
        let nuestro = fs::read_to_string(self.juego.join(MARCA)).unwrap_or_default().lines().next().unwrap_or("").trim().to_lowercase();
        let mut v: Vec<(u32, PathBuf)> = fs::read_dir(&self.juego)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| {
                let n = e.file_name().to_string_lossy().to_lowercase();
                if !n.ends_with(".xp3") || n == nuestro {
                    return None;
                }
                let orden = match n.as_str() {
                    "data.xp3" => 0,
                    "patch.xp3" => 1000,
                    _ => n.strip_prefix("patch").and_then(|r| r.strip_suffix(".xp3")).and_then(|d| d.parse::<u32>().ok()).map_or(1, |d| 1000 + d),
                };
                Some((orden, e.path()))
            })
            .collect();
        v.sort();
        v.into_iter().map(|x| x.1).collect()
    }

    /// Lee todos los guiones: de los .xp3 (en claro, «revueltos» FE FE o con XOR de un byte)
    /// y de la carpeta «unencrypted» que llena la version.dll de KirikiriTools.
    fn leer(&self) -> Lectura {
        let mut l = Lectura::default();
        for a in self.archivos() {
            let Ok(mut x) = xp3::Xp3::abrir(&a) else { continue };
            for i in 0..x.entradas.len() {
                let nombre = x.entradas[i].nombre.replace('\\', "/");
                if !es_ks(&nombre) {
                    continue;
                }
                l.vistos += 1;
                let base = nombre.rsplit('/').next().unwrap_or(&nombre).to_string();
                let crudo = x.leer(i).unwrap_or_default();
                // La marca «protegido» del .xp3 no dice si está cifrado: manda si se puede leer.
                match kag::decodificar(&crudo).filter(|t| kag::parece_guion(t)) {
                    Some(t) => {
                        l.mapa.insert(base, t);
                    }
                    None => match probar_xor(&crudo) {
                        Some(t) => {
                            l.xor += 1;
                            l.mapa.insert(base, t);
                        }
                        None => l.cifrados += 1,
                    },
                }
            }
        }
        let suelta = self.juego.join(SUELTA);
        for rel in ks_de(&suelta) {
            let res = self.juego.join(RESPALDO).join(KRKR).join(SUELTA).join(&rel);
            let ruta = if res.is_file() { res } else { suelta.join(&rel) };
            if let Some(t) = fs::read(&ruta).ok().and_then(|b| kag::decodificar(&b)).filter(|t| kag::parece_guion(t)) {
                l.mapa.insert(format!("{SUELTA}/{rel}"), t);
            }
        }
        l
    }

    fn guiones(&self) -> Result<Vec<(String, String)>, String> {
        let l = self.leer();
        if l.mapa.is_empty() {
            return Err(if self.juego.join(EXTRAER).is_file() {
                "Aún no hay guiones extraídos. Abre el juego y avanza un rato (cada escena que veas se guarda en la carpeta «unencrypted»), ciérralo y vuelve a Analizar.".into()
            } else if l.cifrados > 0 {
                format!("Este Kirikiri tiene {} de sus {} guiones cifrados con la llave del juego. Pulsa Analizar y acepta poner la herramienta de KirikiriTools.", l.cifrados, l.vistos)
            } else {
                "No encontré guiones .ks dentro de los .xp3 de este juego (puede ser Kirikiri Z con guiones .scn, que REX aún no lee).".into()
            });
        }
        Ok(l.mapa.into_iter().collect())
    }

    /// ¿Hace falta la version.dll de KirikiriTools? Some(true) = además hay que extraer los
    /// guiones jugando (cifrado que REX no sabe quitar). None = no hace falta o ya está.
    pub fn necesita_ayuda(&self) -> Option<bool> {
        let l = self.leer();
        let sin_leer = l.mapa.is_empty() && l.cifrados > 0;
        if l.xor == 0 && !sin_leer {
            return None;
        }
        let dll = self.juego.join("version.dll").is_file();
        let extraer = sin_leer && !self.juego.join(EXTRAER).is_file();
        (!dll || extraer).then_some(sin_leer)
    }

    /// Solo en el PC (en el teléfono no hay .dll que valga).
    /// Pone la version.dll de KirikiriTools 1.7 (MIT, huella fija) y, si hace falta, el aviso
    /// para extraer los guiones mientras se juega. Lo anota para que «Deshacer» lo quite.
    #[cfg(not(feature = "movil"))]
    pub fn poner_ayuda(&self, extraer: bool) -> Result<(), String> {
        let dir = self.juego.join(RESPALDO).join(KRKR);
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let mut puesto = fs::read_to_string(dir.join(PUESTO)).unwrap_or_default();
        let dll = self.juego.join("version.dll");
        if !dll.is_file() {
            use sha2::{Digest, Sha256};
            let datos = tauri::async_runtime::block_on(crate::descargas::a_memoria("krkr-version-dll", "KirikiriTools", KIRIKIRI_DLL.0))?;
            let huella: String = Sha256::digest(&datos).iter().map(|x| format!("{x:02x}")).collect();
            if huella != KIRIKIRI_DLL.1 {
                return Err("La descarga de KirikiriTools no coincide con la huella conocida (dañada o cambiada). No la usé.".into());
            }
            escribir(&dll, &datos)?;
            puesto.push_str("version.dll\n");
        }
        if extraer && !self.juego.join(EXTRAER).is_file() {
            escribir(&self.juego.join(EXTRAER), b"REX: extraer guiones mientras juegas\n")?;
            puesto.push_str(EXTRAER);
            puesto.push('\n');
        }
        escribir(&dir.join(PUESTO), puesto.as_bytes())
    }

    fn poner(&self, nuevos: Vec<(String, String)>) -> Result<(), String> {
        // Los guiones de «unencrypted» se cambian ahí mismo (con copia del extraído).
        let (sueltos, nuevos): (Vec<_>, Vec<_>) = nuevos.into_iter().partition(|(n, _)| n.starts_with(&format!("{SUELTA}/")));
        for (n, t) in sueltos {
            let rel = &n[SUELTA.len() + 1..];
            let (o, res) = (self.juego.join(SUELTA).join(rel), self.juego.join(RESPALDO).join(KRKR).join(SUELTA).join(rel));
            if !res.is_file() {
                fs::create_dir_all(res.parent().unwrap()).map_err(|e| e.to_string())?;
                fs::copy(&o, &res).map_err(|e| format!("No pude guardar el original de {rel}: {e}"))?;
            }
            escribir(&o, &kag::utf16_bom(&t))?;
        }
        let actual = fs::read_to_string(self.juego.join(MARCA)).unwrap_or_default().lines().next().unwrap_or("").trim().to_string();
        let nombre = if nuevos.is_empty() || actual.to_lowercase().starts_with("patch") {
            actual
        } else if !self.juego.join("patch.xp3").exists() {
            // Kirikiri carga patch.xp3, patch2.xp3, patch3.xp3… seguidos: el siguiente libre.
            "patch.xp3".to_string()
        } else {
            (2..100).map(|i| format!("patch{i}.xp3")).find(|n| !self.juego.join(n).exists()).ok_or("Hay demasiados patchN.xp3")?
        };
        if !nuevos.is_empty() {
            let archivos: Vec<(String, Vec<u8>)> = nuevos.into_iter().map(|(n, s)| (n, kag::utf16_bom(&s))).collect();
            // Con la version.dll puesta, huellas en 0 para que el juego no intente descifrarlos.
            let huella = !self.juego.join("version.dll").is_file();
            xp3::escribir_con(&self.juego.join(&nombre), &archivos, huella)?;
        }
        let nombre = if nombre.is_empty() { "-".to_string() } else { nombre };
        fs::write(self.juego.join(MARCA), format!("{nombre}\nParche de traducción creado por REX. Deshacer lo borra.\n"))
            .map_err(|e| format!("No pude escribir en la carpeta del juego: {e}"))
    }

    fn deshacer(&self) -> Result<(), String> {
        let nombre = fs::read_to_string(self.juego.join(MARCA)).unwrap_or_default();
        let nombre = nombre.lines().next().unwrap_or("").trim();
        if nombre.to_lowercase().starts_with("patch") && nombre.to_lowercase().ends_with(".xp3") {
            let _ = fs::remove_file(self.juego.join(nombre));
        }
        let _ = fs::remove_file(self.juego.join(MARCA));
        let dir = self.juego.join(RESPALDO).join(KRKR);
        let res = dir.join(SUELTA);
        for rel in ks_de(&res) {
            fs::copy(res.join(&rel), self.juego.join(SUELTA).join(&rel)).map_err(|e| format!("No pude devolver {rel}: {e} (¿el juego está abierto?)"))?;
        }
        // Solo se quita lo que puso REX (la carpeta «unencrypted» extraída se deja).
        for n in fs::read_to_string(dir.join(PUESTO)).unwrap_or_default().lines() {
            if n == "version.dll" || n == EXTRAER {
                fs::remove_file(self.juego.join(n)).map_err(|e| format!("No pude quitar {n}: {e} (¿el juego está abierto?)"))?;
            }
        }
        let _ = fs::remove_dir_all(&dir);
        let _ = fs::remove_dir(self.juego.join(RESPALDO));
        Ok(())
    }
}

#[derive(Default)]
struct Lectura {
    mapa: BTreeMap<String, String>,
    vistos: usize,
    /// Guiones que no se pudieron leer.
    cifrados: usize,
    /// Guiones leídos quitando un XOR de un byte (el juego necesita la version.dll).
    xor: usize,
}

pub(super) const KRKR: &str = "kirikiri";
pub(super) const PUESTO: &str = "puesto_por_rex.txt";
pub(super) const SUELTA: &str = "unencrypted";
const EXTRAER: &str = "extract-unencrypted.txt";
/// version.dll de KirikiriTools 1.7 (arcusmaximus, MIT). GitHub no publica su huella:
/// esta es la del archivo bajado el 2026-12-19.
pub(crate) const KIRIKIRI_DLL: (&str, &str) = (
    "https://github.com/arcusmaximus/KirikiriTools/releases/download/1.7/version.dll",
    "52745037818beb55ef3c3006342658080b652f81fc652020780904ed2cf358d2",
);

/// Muchos Kirikiri cifran cada archivo con un XOR de un byte (cambia según el archivo).
/// Se prueban los 255 y vale solo si sale un guion con etiquetas.
fn probar_xor(crudo: &[u8]) -> Option<String> {
    if crudo.len() < 16 {
        return None;
    }
    let muestra = &crudo[..crudo.len().min(512)];
    for k in 1..=255u8 {
        let m: Vec<u8> = muestra.iter().map(|b| b ^ k).collect();
        let bom = m.starts_with(&[0xFF, 0xFE]) || m.starts_with(&[0xFE, 0xFE]) || m.starts_with(&[0xEF, 0xBB, 0xBF]);
        let raros = m.iter().filter(|&&c| c < 0x20 && !matches!(c, b'\n' | b'\r' | b'\t')).count();
        if !bom && (raros * 20 > m.len() || !m.iter().any(|&c| matches!(c, b'[' | b'@' | b'*'))) {
            continue;
        }
        let todo: Vec<u8> = crudo.iter().map(|b| b ^ k).collect();
        if let Some(t) = kag::decodificar(&todo).filter(|t| kag::parece_guion(t) && t.contains('[') && t.contains(']')) {
            return Some(t);
        }
    }
    None
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_nov_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }
    fn tr(t: &str) -> Option<String> {
        (t == "Hello there![l][r]").then(|| "¡Hola![l][r]".to_string())
    }
    const KS: &str = "*start\n#akane\nHello there![l][r]\n";

    #[test]
    fn tyrano_carpeta_aplica_y_deshace() {
        let d = tmp("carpeta");
        let sc = d.join("data/scenario");
        fs::create_dir_all(sc.join("sub")).unwrap();
        fs::write(sc.join("first.ks"), KS).unwrap();
        fs::write(sc.join("sub/b.ks"), "Otra cosa[p]\n").unwrap();
        let j = detectar(&d).unwrap();
        assert_eq!(j.motor(), "TyranoScript");
        assert_eq!(j.textos().unwrap(), ["Hello there![l][r]", "Otra cosa[p]"]);
        assert_eq!(j.aplicar(&tr).unwrap(), 1);
        assert!(fs::read_to_string(sc.join("first.ks")).unwrap().contains("¡Hola!"));
        // Se sigue traduciendo desde el original.
        assert_eq!(j.textos().unwrap()[0], "Hello there![l][r]");
        j.deshacer().unwrap();
        assert_eq!(fs::read_to_string(sc.join("first.ks")).unwrap(), KS);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn tyrano_package_nw() {
        let d = tmp("nw");
        let mut w = zip::ZipWriter::new(fs::File::create(d.join("package.nw")).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        w.start_file("index.html", o).unwrap();
        w.write_all(b"<html>").unwrap();
        w.start_file("data/scenario/first.ks", o).unwrap();
        w.write_all(KS.as_bytes()).unwrap();
        w.finish().unwrap();
        let j = detectar(&d).unwrap();
        assert_eq!(j.aplicar(&tr).unwrap(), 1);
        let nuevo = zip_ks(&d.join("package.nw")).unwrap();
        assert!(nuevo[0].1.contains("¡Hola!"));
        let mut z = zip::ZipArchive::new(fs::File::open(d.join("package.nw")).unwrap()).unwrap();
        assert!(z.by_name("index.html").is_ok());
        j.deshacer().unwrap();
        assert_eq!(zip_ks(&d.join("package.nw")).unwrap()[0].1, KS);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn tyrano_app_asar() {
        let d = tmp("asar");
        let res = d.join("resources");
        fs::create_dir_all(&res).unwrap();
        let datos = [b"<html>".to_vec(), KS.as_bytes().to_vec()].concat();
        let json = format!(
            r#"{{"files":{{"index.html":{{"size":6,"offset":"0"}},"data":{{"files":{{"scenario":{{"files":{{"first.ks":{{"size":{},"offset":"6"}}}}}}}}}}}}}}"#,
            KS.len()
        );
        let mut j = json.into_bytes();
        let largo = j.len() as u32;
        while j.len() % 4 != 0 {
            j.push(0);
        }
        let mut a = Vec::new();
        a.extend_from_slice(&4u32.to_le_bytes());
        a.extend_from_slice(&(j.len() as u32 + 8).to_le_bytes());
        a.extend_from_slice(&(j.len() as u32 + 4).to_le_bytes());
        a.extend_from_slice(&largo.to_le_bytes());
        a.extend_from_slice(&j);
        a.extend_from_slice(&datos);
        fs::write(res.join("app.asar"), &a).unwrap();
        let jg = detectar(&d).unwrap();
        assert_eq!(jg.textos().unwrap(), ["Hello there![l][r]"]);
        assert_eq!(jg.aplicar(&tr).unwrap(), 1);
        assert_eq!(fs::read_to_string(res.join("app/index.html")).unwrap(), "<html>");
        assert!(fs::read_to_string(res.join("app/data/scenario/first.ks")).unwrap().contains("¡Hola!"));
        assert!(jg.traducido());
        jg.deshacer().unwrap();
        assert!(!res.join("app").exists() && res.join("app.asar").is_file());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn kirikiri_crea_patch_siguiente() {
        let d = tmp("krkr");
        let sjis = encoding_rs::SHIFT_JIS.encode("*start\n「こんにちは」[p]\n@jump storage=b.ks\n").0.into_owned();
        xp3::escribir(&d.join("data.xp3"), &[("scenario/first.ks".into(), sjis), ("image/a.png".into(), vec![0; 4])]).unwrap();
        xp3::escribir(&d.join("patch.xp3"), &[("x.tjs".into(), b"1".to_vec())]).unwrap();
        let j = detectar(&d).unwrap();
        assert_eq!(j.motor(), "Kirikiri");
        assert_eq!(j.textos().unwrap(), ["「こんにちは」[p]"]);
        let n = j.aplicar(&|t| (t == "「こんにちは」[p]").then(|| "«Hola, ñandú»[p]".to_string())).unwrap();
        assert_eq!(n, 1);
        let mut p = xp3::Xp3::abrir(&d.join("patch2.xp3")).unwrap();
        assert_eq!(p.entradas[0].nombre, "first.ks");
        assert!(kag::decodificar(&p.leer(0).unwrap()).unwrap().contains("«Hola, ñandú»[p]"));
        // Volver a aplicar usa el mismo parche y lee el original, no el traducido.
        assert_eq!(j.textos().unwrap(), ["「こんにちは」[p]"]);
        j.aplicar(&|_| Some("x".into())).unwrap();
        assert!(!d.join("patch3.xp3").exists());
        j.deshacer().unwrap();
        assert!(!d.join("patch2.xp3").exists() && d.join("patch.xp3").exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn kirikiri_cifrado_con_xor() {
        let d = tmp("krkr_xor");
        let guion = kag::utf16_bom("*start\n「こんにちは」[p]\n");
        let cifrado: Vec<u8> = guion.iter().map(|b| b ^ 0x5A).collect();
        xp3::escribir(&d.join("data.xp3"), &[("scenario/first.ks".into(), cifrado)]).unwrap();
        let Juego::Kirikiri(k) = detectar(&d).unwrap() else { panic!() };
        assert_eq!(k.necesita_ayuda(), Some(false));
        fs::write(d.join("version.dll"), b"MZ").unwrap(); // como si ya estuviera puesta
        assert_eq!(k.necesita_ayuda(), None);
        let j = detectar(&d).unwrap();
        assert_eq!(j.textos().unwrap(), ["「こんにちは」[p]"]);
        j.aplicar(&|_| Some("«Hola»[p]".into())).unwrap();
        // Con version.dll el parche va con huellas en 0 (marca de Xp3Pack).
        let b = fs::read(d.join("patch.xp3")).unwrap();
        let i = b.windows(4).rposition(|w| w == b"adlr").unwrap();
        assert_eq!(&b[i + 12..i + 16], &[0, 0, 0, 0]);
        j.deshacer().unwrap();
        assert!(!d.join("patch.xp3").exists() && d.join("version.dll").exists()); // no la puso REX
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn kirikiri_guiones_extraidos() {
        let d = tmp("krkr_ext");
        let basura: Vec<u8> = (0..400u32).map(|i| (i * 7919 % 251) as u8).collect();
        xp3::escribir(&d.join("data.xp3"), &[("scenario/first.ks".into(), basura)]).unwrap();
        let Juego::Kirikiri(k) = detectar(&d).unwrap() else { panic!() };
        assert_eq!(k.necesita_ayuda(), Some(true));
        fs::write(d.join("version.dll"), b"MZ").unwrap();
        fs::write(d.join(EXTRAER), b"").unwrap();
        fs::create_dir_all(d.join(RESPALDO).join(KRKR)).unwrap();
        fs::write(d.join(RESPALDO).join(KRKR).join(PUESTO), format!("version.dll\n{EXTRAER}\n")).unwrap();
        assert_eq!(k.necesita_ayuda(), None);
        let j = detectar(&d).unwrap();
        assert!(j.textos().unwrap_err().contains("avanza"));
        fs::create_dir_all(d.join(SUELTA).join("scenario")).unwrap();
        fs::write(d.join(SUELTA).join("scenario/first.ks"), kag::utf16_bom("*a\nGood morning[p]\n")).unwrap();
        assert_eq!(j.textos().unwrap(), ["Good morning[p]"]);
        j.aplicar(&|_| Some("Buenos días[p]".into())).unwrap();
        assert!(kag::decodificar(&fs::read(d.join(SUELTA).join("scenario/first.ks")).unwrap()).unwrap().contains("Buenos días"));
        assert_eq!(j.textos().unwrap(), ["Good morning[p]"]); // lee el original guardado
        j.deshacer().unwrap();
        assert!(kag::decodificar(&fs::read(d.join(SUELTA).join("scenario/first.ks")).unwrap()).unwrap().contains("Good morning"));
        assert!(!d.join("version.dll").exists() && !d.join(EXTRAER).exists() && !d.join(RESPALDO).exists());
        let _ = fs::remove_dir_all(&d);
    }
}
