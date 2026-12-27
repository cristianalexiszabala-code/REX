//! Los .rpa de Ren'Py: su índice y sus archivos, sin sacarlos. Lo usan el celular y el PC.
//! Firmado: CAZU
use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// (nombre, inicio, largo, prefijo) de cada archivo dentro de un .rpa (RPA-2.0, 3.0 y 3.2).
pub fn indice_rpa(f: &mut fs::File) -> Result<Vec<(String, u64, u64, Vec<u8>)>, String> {
    let mut cab = vec![0u8; 128];
    let n = f.read(&mut cab).map_err(|e| e.to_string())?;
    cab.truncate(n);
    let linea = cab.split(|&b| b == b'\n').next().unwrap_or(&[]);
    let linea = String::from_utf8_lossy(linea).to_string();
    let partes: Vec<&str> = linea.split_whitespace().collect();
    let hex = |s: &str| u64::from_str_radix(s, 16).ok();
    // Dónde está el índice y con qué llave, según la versión.
    let candidatos: Vec<(u64, u64)> = match partes.first().copied() {
        Some("RPA-2.0") => partes.get(1).and_then(|s| hex(s)).map(|o| vec![(o, 0)]).unwrap_or_default(),
        Some("RPA-3.0") | Some("RPA-3.2") => {
            // 3.0: «desplazamiento llave»; 3.2 trae un dato más antes o después: se prueban las dos.
            let mut v = vec![];
            for i in 1..partes.len() {
                if let Some(o) = hex(partes[i]) {
                    let llave = partes[i + 1..].iter().filter_map(|s| hex(s)).fold(0, |a, b| a ^ b);
                    v.push((o, llave));
                }
            }
            v
        }
        _ => return Err(format!("Formato de archivo .rpa no conocido ({})", partes.first().unwrap_or(&"?"))),
    };
    let largo = f.metadata().map(|m| m.len()).unwrap_or(0);
    for (desde, llave) in candidatos {
        if desde == 0 || desde >= largo {
            continue;
        }
        let mut comp = vec![];
        // Con tope: un candidato equivocado (3.2) o un .rpa dañado no llena la memoria del teléfono.
        if f.seek(SeekFrom::Start(desde)).and_then(|_| (&mut *f).take(256 << 20).read_to_end(&mut comp)).is_err() {
            continue;
        }
        let mut crudo = vec![];
        if flate2::read::ZlibDecoder::new(&comp[..]).take(512 << 20).read_to_end(&mut crudo).is_err() {
            continue;
        }
        let Ok(v) = serde_pickle::value_from_slice(&crudo, serde_pickle::DeOptions::new().replace_unresolved_globals()) else { continue };
        let serde_pickle::Value::Dict(d) = v else { continue };
        let mut r = vec![];
        for (k, val) in d {
            let nombre = match k {
                serde_pickle::HashableValue::String(s) => s,
                serde_pickle::HashableValue::Bytes(b) => String::from_utf8_lossy(&b).into_owned(),
                _ => continue,
            };
            let lista = match val {
                serde_pickle::Value::List(l) | serde_pickle::Value::Tuple(l) => l,
                _ => continue,
            };
            // Normalmente una sola parte; si hay varias, se usa la primera (como Ren'Py).
            let Some(serde_pickle::Value::List(t) | serde_pickle::Value::Tuple(t)) = lista.into_iter().next() else { continue };
            let num = |v: Option<&serde_pickle::Value>| match v {
                Some(serde_pickle::Value::I64(n)) => Some(*n as u64),
                Some(serde_pickle::Value::Int(n)) => n.to_string().parse::<u64>().ok(),
                _ => None,
            };
            let (Some(o), Some(l)) = (num(t.first()), num(t.get(1))) else { continue };
            let prefijo = match t.get(2) {
                Some(serde_pickle::Value::Bytes(b)) => b.clone(),
                // Python 2 guardaba el prefijo como texto latin-1.
                Some(serde_pickle::Value::String(s)) => s.chars().map(|c| c as u32 as u8).collect(),
                _ => vec![],
            };
            r.push((nombre.replace('\\', "/"), o ^ llave, l ^ llave, prefijo));
        }
        return Ok(r);
    }
    Err("No pude leer el índice del archivo .rpa".into())
}

/// De dónde sale un archivo del juego: suelto o dentro de un .rpa (con su trozo inicial, que va en el índice).
#[derive(Clone, Debug)]
pub struct Fuente {
    pub archivo: PathBuf,
    pub desde: u64,
    pub largo: u64,
    pub prefijo: Vec<u8>,
}

impl Fuente {
    pub fn tam(&self) -> u64 {
        self.largo + self.prefijo.len() as u64
    }

    /// `n` bytes desde `ini` (contando el prefijo).
    pub fn leer(&self, ini: u64, n: u64) -> std::io::Result<Vec<u8>> {
        let pre = self.prefijo.len() as u64;
        let n = n.min(self.tam().saturating_sub(ini));
        let mut v = Vec::with_capacity(n as usize);
        if ini < pre {
            v.extend_from_slice(&self.prefijo[ini as usize..(ini + n).min(pre) as usize]);
        }
        let falta = n - v.len() as u64;
        if falta > 0 {
            let mut f = fs::File::open(&self.archivo)?;
            f.seek(SeekFrom::Start(self.desde + ini.max(pre) - pre))?;
            f.take(falta).read_to_end(&mut v)?;
        }
        if v.len() as u64 != n {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        Ok(v)
    }

    pub fn todo(&self) -> std::io::Result<Vec<u8>> {
        self.leer(0, self.tam())
    }
}

/// Lo que hay dentro de los .rpa del juego y los .rpa que no se pudieron leer.
/// Igual que Ren'Py: si un archivo está en dos, gana el .rpa de nombre mayor (así funcionan los parches).
pub fn en_rpa(web: &Path) -> (BTreeMap<String, Fuente>, Vec<PathBuf>) {
    let game = web.join("game");
    let (mut rpas, mut m, mut raros) = (vec![], BTreeMap::new(), vec![]);
    recorrer(&game, &game, &mut |rel, p| {
        if rel.to_lowercase().ends_with(".rpa") {
            rpas.push((rel[..rel.len() - 4].to_string(), p.to_path_buf()));
        }
    });
    rpas.sort();
    for (_, rpa) in rpas.into_iter().rev() {
        let Ok((indice, total)) = fs::File::open(&rpa).map_err(|e| e.to_string()).and_then(|mut f| Ok((indice_rpa(&mut f)?, f.metadata().map(|m| m.len()).unwrap_or(0)))) else {
            raros.push(rpa);
            continue;
        };
        for (nombre, desde, largo, prefijo) in indice {
            let largo = largo.saturating_sub(prefijo.len() as u64);
            let normal = Path::new(&nombre).components().all(|c| matches!(c, std::path::Component::Normal(_)));
            if normal && desde.checked_add(largo).is_some_and(|fin| fin <= total) {
                m.entry(nombre).or_insert(Fuente { archivo: rpa.clone(), desde, largo, prefijo });
            }
        }
    }
    (m, raros)
}

pub fn recorrer(base: &Path, d: &Path, f: &mut dyn FnMut(&str, &Path)) {
    let Ok(rd) = fs::read_dir(d) else { return };
    let mut v: Vec<_> = rd.flatten().map(|e| e.path()).collect();
    v.sort();
    for p in v {
        if p.is_dir() {
            recorrer(base, &p, f);
        } else if let Ok(r) = p.strip_prefix(base) {
            f(&r.to_string_lossy().replace('\\', "/"), &p);
        }
    }
}
