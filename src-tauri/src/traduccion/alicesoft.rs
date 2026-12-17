//! Juegos de AliceSoft (motor System 4: Evenicle, Evenicle 2, Rance…).
//! Autor: CAZU. Versión Rust del traductor AliceSoft del REX viejo, sin programas externos
//! (antes se usaba alice.exe; ahora REX lee y escribe el .ain por su cuenta).
//!
//! Cómo funciona:
//! 1) El texto que se ve en pantalla está en la sección de mensajes del .ain (MSG0 o MSG1).
//!    REX solo cambia esa sección; el código del juego (las cadenas s[n]) no se toca.
//! 2) El .ain guarda el texto en CP932 (japonés), que no tiene á é í ó ú ñ ¿ ¡. Por eso, como
//!    hacía el parche de CAZU, esas letras van en casillas libres (0xA1–0xB0) y REX dibuja
//!    sus letras en la fuente del juego (.fnl). Ver `alicesoft_fuente.rs`.
//! 3) Siempre se traduce desde el original guardado en «REX_original»; «Deshacer» lo devuelve.

use encoding_rs::SHIFT_JIS;
use flate2::{read::ZlibDecoder, write::ZlibEncoder, Compression};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use super::alicesoft_fuente as fuente;

/// Letras españolas → casilla de la fuente (igual que el parche de Evenicle de CAZU,
/// así un juego parcheado antes sigue viéndose bien).
pub const MAPA: &[(char, u8)] = &[
    ('á', 0xA1),
    ('é', 0xA2),
    ('í', 0xA3),
    ('ó', 0xA4),
    ('ú', 0xA5),
    ('ü', 0xA6),
    ('ñ', 0xA7),
    ('Ñ', 0xA8),
    ('¿', 0xA9),
    ('¡', 0xAA),
    ('Á', 0xAB),
    ('É', 0xAC),
    ('Í', 0xAD),
    ('Ó', 0xAE),
    ('Ú', 0xAF),
    ('Ü', 0xB0),
];

/// Carpeta (dentro del juego) con los archivos originales.
pub const CARPETA_RESPALDO: &str = "REX_original";
const LISTA: &str = "rex_respaldo.json";
/// Copias que dejó el parche viejo de CAZU (el .ain actual puede estar ya traducido).
const RESPALDOS_VIEJOS: &[&str] = &[".casu-backup", ".cazu-original-before-v1.3"];

// ───────────────────────────── archivo .ain ─────────────────────────────

#[derive(Clone, Copy, PartialEq, Debug)]
enum Envoltura {
    /// "AI2\0" + zlib (juegos nuevos, como Evenicle).
    Comprimido,
    /// Cifrado con MT19937 (juegos viejos de System 4).
    Cifrado,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum TipoMsg {
    Msg0,
    Msg1 { desconocido: i32 },
}

pub struct Ain {
    plano: Vec<u8>,
    envoltura: Envoltura,
    tipo: TipoMsg,
    /// Dónde empieza la etiqueta MSG0/MSG1 y dónde termina la sección.
    inicio: usize,
    fin: usize,
    /// Bytes CP932 de cada mensaje (ya sin la mezcla de MSG1).
    pub mensajes: Vec<Vec<u8>>,
}

fn i32_en(b: &[u8], i: usize) -> Option<i32> {
    Some(i32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
}

/// XOR con MT19937 (semilla 0x5D3E3), el "cifrado" de los .ain viejos. Es su propia inversa.
fn mt_xor(buf: &mut [u8]) {
    const N: usize = 624;
    let mut st = [0u32; N];
    st[0] = 0x5D3E3;
    for i in 1..N {
        st[i] = st[i - 1].wrapping_mul(69069);
    }
    let mut idx = N;
    for b in buf.iter_mut() {
        if idx >= N {
            for k in 0..N {
                let y = (st[k] & 0x8000_0000) | (st[(k + 1) % N] & 0x7fff_ffff);
                st[k] = st[(k + 397) % N] ^ (y >> 1) ^ if y & 1 != 0 { 0x9908_b0df } else { 0 };
            }
            idx = 0;
        }
        let mut y = st[idx];
        idx += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^= y >> 18;
        *b ^= y as u8;
    }
}

fn es_etiqueta(b: &[u8]) -> bool {
    b.len() == 4 && b.iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
}

/// Intenta leer una sección de mensajes en `i`. Devuelve (tipo, mensajes, fin) si encaja
/// exactamente y detrás viene otra etiqueta (o el final del archivo).
fn leer_mensajes(b: &[u8], i: usize) -> Option<(TipoMsg, Vec<Vec<u8>>, usize)> {
    let tag = b.get(i..i + 4)?;
    let n = i32_en(b, i + 4)?;
    if n < 0 || n as usize > b.len() / 2 {
        return None;
    }
    let mut v = Vec::with_capacity(n as usize);
    let (tipo, mut p) = match tag {
        b"MSG0" => (TipoMsg::Msg0, i + 8),
        b"MSG1" => (TipoMsg::Msg1 { desconocido: i32_en(b, i + 8)? }, i + 12),
        _ => return None,
    };
    for _ in 0..n {
        match tipo {
            TipoMsg::Msg0 => {
                let fin = p + b.get(p..)?.iter().position(|&c| c == 0)?;
                v.push(b[p..fin].to_vec());
                p = fin + 1;
            }
            TipoMsg::Msg1 { .. } => {
                let largo = i32_en(b, p)?;
                if largo < 0 {
                    return None;
                }
                let datos = b.get(p + 4..p + 4 + largo as usize)?;
                v.push(
                    datos
                        .iter()
                        .enumerate()
                        .map(|(k, &c)| c.wrapping_sub(k as u8).wrapping_sub(0x60))
                        .collect(),
                );
                p += 4 + largo as usize;
            }
        }
    }
    (p == b.len() || es_etiqueta(b.get(p..p + 4)?)).then_some((tipo, v, p))
}

impl Ain {
    pub fn leer(ruta: &Path) -> Result<Ain, String> {
        let bruto = fs::read(ruta).map_err(|e| format!("No pude leer {}: {e}", ruta.display()))?;
        Self::desde_bytes(&bruto)
    }

    pub fn desde_bytes(bruto: &[u8]) -> Result<Ain, String> {
        let (plano, envoltura) = if bruto.starts_with(b"AI2\0\0\0\0\0") {
            // El largo viene del archivo: un .ain dañado podría pedir 2 GB de golpe.
            let largo = (i32_en(bruto, 8).ok_or("Archivo .ain cortado")?.max(0) as usize).min(256 << 20);
            let mut plano = Vec::with_capacity(largo);
            ZlibDecoder::new(bruto.get(16..).ok_or("Archivo .ain cortado")?)
                .take(512 << 20) // ningún .ain real pasa de unos 100 MB
                .read_to_end(&mut plano)
                .map_err(|_| "El .ain está dañado (no se pudo descomprimir)")?;
            (plano, Envoltura::Comprimido)
        } else {
            let mut plano = bruto.to_vec();
            mt_xor(&mut plano);
            if !plano.starts_with(b"VERS") {
                return Err("Este archivo no parece un .ain de AliceSoft".into());
            }
            (plano, Envoltura::Cifrado)
        };
        // La sección de mensajes se busca por su etiqueta y se valida leyéndola entera.
        let mut desde = 0;
        while let Some(k) = buscar(&plano[desde..], b"MSG") {
            let i = desde + k;
            if let Some((tipo, mensajes, fin)) = leer_mensajes(&plano, i) {
                return Ok(Ain { plano, envoltura, tipo, inicio: i, fin, mensajes });
            }
            desde = i + 1;
        }
        Err("No encontré los mensajes del juego dentro del .ain".into())
    }

    /// Mensajes como texto (para traducir).
    pub fn textos(&self) -> Vec<String> {
        self.mensajes.iter().map(|m| decodificar(m)).collect()
    }

    /// Arma el .ain con otros mensajes (misma cantidad y mismo orden).
    pub fn con_mensajes(&self, nuevos: &[Vec<u8>]) -> Result<Vec<u8>, String> {
        if nuevos.len() != self.mensajes.len() {
            return Err("La cantidad de mensajes no coincide".into());
        }
        let mut sec = Vec::new();
        match self.tipo {
            TipoMsg::Msg0 => {
                sec.extend_from_slice(b"MSG0");
                sec.extend_from_slice(&(nuevos.len() as i32).to_le_bytes());
                for m in nuevos {
                    if m.contains(&0) {
                        return Err("Un mensaje trae un carácter nulo".into());
                    }
                    sec.extend_from_slice(m);
                    sec.push(0);
                }
            }
            TipoMsg::Msg1 { desconocido } => {
                sec.extend_from_slice(b"MSG1");
                sec.extend_from_slice(&(nuevos.len() as i32).to_le_bytes());
                sec.extend_from_slice(&desconocido.to_le_bytes());
                for m in nuevos {
                    sec.extend_from_slice(&(m.len() as i32).to_le_bytes());
                    sec.extend(
                        m.iter()
                            .enumerate()
                            .map(|(k, &c)| c.wrapping_add(0x60).wrapping_add(k as u8)),
                    );
                }
            }
        }
        let mut plano = Vec::with_capacity(self.plano.len() + sec.len());
        plano.extend_from_slice(&self.plano[..self.inicio]);
        plano.extend_from_slice(&sec);
        plano.extend_from_slice(&self.plano[self.fin..]);
        Ok(match self.envoltura {
            Envoltura::Comprimido => {
                let mut z = ZlibEncoder::new(Vec::new(), Compression::best());
                z.write_all(&plano).map_err(|e| e.to_string())?;
                let comp = z.finish().map_err(|e| e.to_string())?;
                let mut out = b"AI2\0\0\0\0\0".to_vec();
                out.extend_from_slice(&(plano.len() as u32).to_le_bytes());
                out.extend_from_slice(&(comp.len() as u32).to_le_bytes());
                out.extend_from_slice(&comp);
                out
            }
            Envoltura::Cifrado => {
                mt_xor(&mut plano);
                plano
            }
        })
    }
}

fn buscar(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

// ─────────────────────────── texto ↔ CP932 ───────────────────────────

pub fn decodificar(b: &[u8]) -> String {
    SHIFT_JIS.decode_without_bom_handling(b).0.into_owned()
}

/// Letras sin casilla propia: se cambian por la más parecida que sí existe.
fn parecida(c: char) -> Option<&'static str> {
    Some(match c {
        'à' | 'â' | 'ä' | 'ã' | 'å' => "a",
        'è' | 'ê' | 'ë' => "e",
        'ì' | 'î' | 'ï' => "i",
        'ò' | 'ô' | 'ö' | 'õ' => "o",
        'ù' | 'û' => "u",
        'À' | 'Â' | 'Ä' | 'Ã' | 'Å' => "A",
        'È' | 'Ê' | 'Ë' => "E",
        'Ì' | 'Î' | 'Ï' => "I",
        'Ò' | 'Ô' | 'Ö' | 'Õ' => "O",
        'Ù' | 'Û' => "U",
        'ç' => "c",
        'Ç' => "C",
        'ß' => "ss",
        'œ' => "oe",
        'æ' => "ae",
        '«' | '»' | '„' => "\"",
        '‹' | '›' | '‚' => "'",
        '—' => "―",
        '–' => "-",
        '\u{a0}' => " ",
        '\u{200b}' | '\u{200c}' | '\u{200d}' | '\u{2060}' | '\u{feff}' => "",
        '…' => "...",
        '‐' | '‑' | '−' => "-",
        'º' => "o",
        'ª' => "a",
        _ => return None,
    })
}

/// Texto → bytes del juego. `acentos`: si la fuente tiene las letras españolas dibujadas.
/// Devuelve Err con el carácter que no cabe.
pub fn codificar(s: &str, acentos: bool) -> Result<Vec<u8>, char> {
    let mut out = Vec::with_capacity(s.len());
    let mut buf = [0u8; 4];
    for c in s.chars() {
        if acentos {
            if let Some(&(_, b)) = MAPA.iter().find(|(l, _)| *l == c) {
                out.push(b);
                continue;
            }
        } else if let Some(sin) = sin_acento(c) {
            out.extend_from_slice(sin.as_bytes());
            continue;
        }
        let un = c.encode_utf8(&mut buf);
        let (b, _, malo) = SHIFT_JIS.encode(un);
        if !malo {
            out.extend_from_slice(&b);
            continue;
        }
        match parecida(c) {
            Some(p) => {
                let (b, _, malo) = SHIFT_JIS.encode(p);
                if malo {
                    return Err(c);
                }
                out.extend_from_slice(&b);
            }
            None => return Err(c),
        }
    }
    Ok(out)
}

fn sin_acento(c: char) -> Option<&'static str> {
    Some(match c {
        'á' => "a",
        'é' => "e",
        'í' => "i",
        'ó' => "o",
        'ú' | 'ü' => "u",
        'ñ' => "n",
        'Ñ' => "N",
        'Á' => "A",
        'É' => "E",
        'Í' => "I",
        'Ó' => "O",
        'Ú' | 'Ü' => "U",
        '¿' | '¡' => "",
        _ => return None,
    })
}

/// Lo que la IA suele perder: los espacios del principio (en Evenicle marcan que la línea
/// sigue la frase anterior) y los del final.
pub fn conservar_bordes(original: &str, traducido: &str) -> String {
    let t = traducido.trim();
    let ini = &original[..original.len() - original.trim_start().len()];
    let fin = &original[original.trim_end().len()..];
    format!("{ini}{t}{fin}")
}

/// ¿Vale la pena traducir este mensaje?
pub fn traducible(s: &str) -> bool {
    s.chars().any(|c| c.is_alphabetic()) && !super::filtro::parece_codigo(s.trim())
}

// ─────────────────────────── el juego en disco ───────────────────────────

pub struct Juego {
    pub raiz: PathBuf,
    /// Nombre del .ain del juego (ej. "Evenicle.ain").
    pub ain: String,
    /// Fuentes .fnl del juego (para dibujar las letras con acento).
    pub fuentes: Vec<String>,
}

impl Juego {
    pub fn respaldo(&self) -> PathBuf {
        self.raiz.join(CARPETA_RESPALDO)
    }
    fn copia_de(&self, nombre: &str) -> PathBuf {
        self.respaldo().join(format!("{nombre}.original"))
    }
    pub fn tiene_respaldo(&self) -> bool {
        self.respaldo().join(LISTA).is_file()
    }

    /// El .ain ORIGINAL: el de REX_original, la copia del parche viejo de CAZU o el del juego.
    pub fn ain_original(&self) -> PathBuf {
        let rex = self.copia_de(&self.ain);
        if rex.is_file() {
            return rex;
        }
        for ext in RESPALDOS_VIEJOS {
            let p = self.raiz.join(format!("{}{ext}", self.ain));
            if p.is_file() && Ain::leer(&p).is_ok() {
                return p;
            }
        }
        self.raiz.join(&self.ain)
    }

    fn fuente_original(&self, nombre: &str) -> PathBuf {
        let rex = self.copia_de(nombre);
        if rex.is_file() {
            return rex;
        }
        for ext in RESPALDOS_VIEJOS {
            let p = self.raiz.join(format!("{nombre}{ext}"));
            if p.is_file() {
                return p;
            }
        }
        self.raiz.join(nombre)
    }

    /// Todos los mensajes del juego original, en orden.
    pub fn textos(&self) -> Result<Vec<String>, String> {
        Ok(Ain::leer(&self.ain_original())?.textos())
    }
}

fn leer_ini(p: &Path) -> Option<String> {
    let b = fs::read(p).ok()?;
    Some(SHIFT_JIS.decode_without_bom_handling(&b).0.into_owned())
}

/// ¿Es un juego de AliceSoft? Busca el .ain que dice AliceStart.ini/System40.ini (CodeName),
/// o el .ain más grande de la carpeta (o de una subcarpeta).
pub fn detectar(carpeta: &Path) -> Option<Juego> {
    let mut bases = vec![carpeta.to_path_buf()];
    if let Ok(rd) = fs::read_dir(carpeta) {
        bases.extend(
            rd.flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir() && !p.ends_with(CARPETA_RESPALDO)),
        );
    }
    for raiz in bases {
        let mut ain = None;
        for ini in ["AliceStart.ini", "System40.ini"] {
            if let Some(t) = leer_ini(&raiz.join(ini)) {
                for l in t.lines() {
                    let l = l.split(';').next().unwrap_or("").trim();
                    if let Some(v) = l.strip_prefix("CodeName") {
                        let v = v.trim_start_matches([' ', '\t', '=']).trim().trim_matches('"');
                        if !v.is_empty() && raiz.join(v).is_file() {
                            ain = Some(v.to_string());
                        }
                    }
                }
            }
        }
        let archivos: Vec<(String, u64)> = fs::read_dir(&raiz)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_file())
            .map(|e| {
                (
                    e.file_name().to_string_lossy().into_owned(),
                    e.metadata().map(|m| m.len()).unwrap_or(0),
                )
            })
            .collect();
        if ain.is_none() {
            ain = archivos
                .iter()
                .filter(|(n, _)| n.to_lowercase().ends_with(".ain"))
                .max_by_key(|(_, t)| *t)
                .map(|(n, _)| n.clone());
        }
        if let Some(ain) = ain {
            let mut fuentes: Vec<String> = archivos
                .iter()
                .filter(|(n, _)| n.to_lowercase().ends_with(".fnl"))
                .map(|(n, _)| n.clone())
                .collect();
            fuentes.sort();
            return Some(Juego { raiz, ain, fuentes });
        }
    }
    None
}

fn sha256(p: &Path) -> Result<String, String> {
    let b = fs::read(p).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(Sha256::digest(&b).iter().map(|x| format!("{x:02x}")).collect())
}

/// Guarda los originales (.ain y .fnl) en REX_original, comprobando que la copia es idéntica.
fn crear_respaldo(j: &Juego) -> Result<(), String> {
    let dir = j.respaldo();
    if j.tiene_respaldo() {
        return revisar_respaldo(j);
    }
    // Si el .ain actual no se puede leer o ya es una traducción vieja, el original es la copia vieja.
    let mut nombres = vec![(j.ain.clone(), j.ain_original())];
    for f in &j.fuentes {
        nombres.push((f.clone(), j.fuente_original(f)));
    }
    fs::create_dir_all(&dir).map_err(|e| format!("No pude crear «{CARPETA_RESPALDO}»: {e}"))?;
    let mut lista = serde_json::Map::new();
    for (nombre, de) in nombres {
        let a = j.copia_de(&nombre);
        fs::copy(&de, &a).map_err(|e| format!("No pude copiar {nombre}: {e}"))?;
        let h = sha256(&de)?;
        if sha256(&a)? != h {
            let _ = fs::remove_file(&a);
            return Err(format!("La copia de «{nombre}» salió distinta. ¿Disco lleno? No se cambió nada."));
        }
        lista.insert(nombre, h.into());
    }
    fs::write(dir.join(LISTA), serde_json::Value::Object(lista).to_string()).map_err(|e| e.to_string())
}

fn revisar_respaldo(j: &Juego) -> Result<(), String> {
    let t = fs::read_to_string(j.respaldo().join(LISTA)).map_err(|e| e.to_string())?;
    let lista: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&t).map_err(|e| e.to_string())?;
    for (n, h) in lista {
        if sha256(&j.copia_de(&n)).ok().as_deref() != h.as_str() {
            return Err(format!("La copia original de «{n}» está dañada. No la uso para no estropear el juego."));
        }
    }
    Ok(())
}

/// Escribe un archivo de forma segura: primero «.rex-tmp», luego reemplaza.
fn escribir_seguro(destino: &Path, datos: &[u8]) -> Result<(), String> {
    let tmp = destino.with_extension("rex-tmp");
    fs::write(&tmp, datos).map_err(|e| format!("No pude escribir {}: {e}", tmp.display()))?;
    fs::rename(&tmp, destino).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        format!("No pude reemplazar {} ({e}). ¿El juego está abierto? Ciérralo y prueba otra vez.", destino.display())
    })
}

pub struct Resultado {
    pub escritos: usize,
    /// Líneas que se dejaron en el idioma original porque traían un carácter imposible.
    pub no_caben: usize,
    pub sin_cambio: Vec<String>,
    pub fuentes: usize,
}

/// Aplica las traducciones (la función `buscar` da la traducción de un texto, si la hay).
/// `acentos`: dibujar las letras españolas en la fuente (si no, se escriben sin tilde).
pub fn aplicar(
    j: &Juego,
    buscar: &dyn Fn(&str) -> Option<String>,
    acentos: bool,
) -> Result<Resultado, String> {
    crear_respaldo(j)?;
    let ain = Ain::leer(&j.copia_de(&j.ain))?;
    let acentos = acentos && !j.fuentes.is_empty();
    let mut nuevos = Vec::with_capacity(ain.mensajes.len());
    let mut escritos = 0;
    let mut sin_cambio = Vec::new();
    let mut no_caben = 0;
    let mut esperados = Vec::new();
    for (i, (bytes, texto)) in ain.mensajes.iter().zip(ain.textos()).enumerate() {
        let t = if traducible(&texto) { buscar(&texto) } else { None };
        match t.map(|t| conservar_bordes(&texto, &t)) {
            Some(t) => match codificar(&t, acentos) {
                Ok(b) => {
                    escritos += 1;
                    esperados.push((i, b.clone()));
                    nuevos.push(b);
                }
                Err(c) => {
                    no_caben += 1;
                    if sin_cambio.len() < 20 {
                        sin_cambio.push(format!("m[{i}] «{c}»"));
                    }
                    nuevos.push(bytes.clone());
                }
            },
            None => nuevos.push(bytes.clone()),
        }
    }
    let salida = ain.con_mensajes(&nuevos)?;
    // Comprobación: se vuelve a leer y cada traducción debe estar en su sitio.
    let prueba = Ain::desde_bytes(&salida)?;
    if prueba.mensajes.len() != ain.mensajes.len()
        || esperados.iter().any(|(i, b)| &prueba.mensajes[*i] != b)
    {
        return Err("La comprobación del .ain traducido falló; no se cambió el juego.".into());
    }
    // Las fuentes se preparan antes y el .ain se escribe primero: si el juego está
    // abierto, falla el .ain y no queda nada a medias.
    let mut nuevas = Vec::new();
    if acentos {
        for f in &j.fuentes {
            let original = fs::read(j.copia_de(f)).map_err(|e| e.to_string())?;
            nuevas.push((f, fuente::agregar_letras(&original)?));
        }
    }
    escribir_seguro(&j.raiz.join(&j.ain), &salida)?;
    let mut fuentes = 0;
    for (f, nueva) in &nuevas {
        escribir_seguro(&j.raiz.join(f), nueva)?;
        fuentes += 1;
    }
    Ok(Resultado { escritos, no_caben, sin_cambio, fuentes })
}

/// Devuelve el juego a sus archivos originales.
pub fn deshacer(j: &Juego) -> Result<(), String> {
    if !j.tiene_respaldo() {
        return Err("No hay copia original: este juego nunca se tradujo con REX.".into());
    }
    revisar_respaldo(j)?;
    let t = fs::read_to_string(j.respaldo().join(LISTA)).map_err(|e| e.to_string())?;
    let lista: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&t).map_err(|e| e.to_string())?;
    for n in lista.keys() {
        let datos = fs::read(j.copia_de(n)).map_err(|e| e.to_string())?;
        escribir_seguro(&j.raiz.join(n), &datos)?;
    }
    Ok(())
}

// ──────────────── catálogo viejo (CAZU AliceSoft Translator / RuneTranslate) ────────────────

/// Lee un catálogo «rt-units» y devuelve (origen, destino, pares texto→traducción) de los mensajes.
pub fn leer_catalogo(ruta: &Path) -> Result<(String, String, Vec<(String, String)>), String> {
    let t = fs::read_to_string(ruta).map_err(|e| e.to_string())?;
    let v: serde_json::Value =
        serde_json::from_str(t.trim_start_matches('\u{feff}')).map_err(|_| "Ese archivo no es un catálogo JSON válido")?;
    if v["format"] != "rt-units" {
        return Err("Ese JSON no es un catálogo de traducción (rt-units)".into());
    }
    let o = v["sourceLang"].as_str().unwrap_or("en").to_string();
    let d = v["targetLang"].as_str().unwrap_or("es").to_string();
    let mut pares = Vec::new();
    for u in v["units"].as_array().into_iter().flatten() {
        let id = u["id"].as_str().unwrap_or("");
        let (Some(s), Some(t)) = (u["source"].as_str(), u["target"].as_str()) else { continue };
        let ok = matches!(u["status"].as_str(), Some("translated") | Some("reviewed") | Some("edited") | None);
        // Solo mensajes (m:N): las cadenas s:N son código del juego.
        if id.contains(":m:") && ok && !t.trim().is_empty() && t != s {
            pares.push((s.to_string(), t.to_string()));
        }
    }
    Ok((o, d, pares))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn ain_falso(tipo: &str, mensajes: &[&str], comprimido: bool) -> Vec<u8> {
        let mut p = b"VERS".to_vec();
        p.extend_from_slice(&6i32.to_le_bytes());
        p.extend_from_slice(b"CODE");
        p.extend_from_slice(&4i32.to_le_bytes());
        p.extend_from_slice(b"MSG1MSG0"); // basura que parece etiqueta: no debe confundir
        p.extend_from_slice(tipo.as_bytes());
        p.extend_from_slice(&(mensajes.len() as i32).to_le_bytes());
        if tipo == "MSG1" {
            p.extend_from_slice(&0i32.to_le_bytes());
        }
        for m in mensajes {
            let b = codificar(m, true).unwrap();
            if tipo == "MSG1" {
                p.extend_from_slice(&(b.len() as i32).to_le_bytes());
                p.extend(b.iter().enumerate().map(|(k, &c)| c.wrapping_add(0x60).wrapping_add(k as u8)));
            } else {
                p.extend_from_slice(&b);
                p.push(0);
            }
        }
        p.extend_from_slice(b"MAIN");
        p.extend_from_slice(&7i32.to_le_bytes());
        if comprimido {
            let mut z = ZlibEncoder::new(Vec::new(), Compression::default());
            z.write_all(&p).unwrap();
            let c = z.finish().unwrap();
            let mut out = b"AI2\0\0\0\0\0".to_vec();
            out.extend_from_slice(&(p.len() as u32).to_le_bytes());
            out.extend_from_slice(&(c.len() as u32).to_le_bytes());
            out.extend_from_slice(&c);
            out
        } else {
            mt_xor(&mut p);
            p
        }
    }

    #[test]
    fn lee_y_escribe_msg1_y_msg0() {
        for (tipo, comp) in [("MSG1", true), ("MSG0", false), ("MSG1", false), ("MSG0", true)] {
            let b = ain_falso(tipo, &["\"Hello!", " How are you?\"", "勇者"], comp);
            let a = Ain::desde_bytes(&b).unwrap();
            assert_eq!(a.textos(), ["\"Hello!", " How are you?\"", "勇者"]);
            let nuevos: Vec<Vec<u8>> = ["\"¡Hola!", " ¿Cómo estás, niño?\"", "Héroe"]
                .iter()
                .map(|t| codificar(t, true).unwrap())
                .collect();
            let out = a.con_mensajes(&nuevos).unwrap();
            let b2 = Ain::desde_bytes(&out).unwrap();
            assert_eq!(b2.mensajes, nuevos);
            // El resto del archivo queda igual.
            assert!(b2.plano.ends_with(b"MAIN\x07\0\0\0"));
            assert!(b2.plano.starts_with(b"VERS\x06\0\0\0CODE"));
        }
    }

    #[test]
    fn letras_espanolas_en_sus_casillas() {
        assert_eq!(codificar("¿Qué?", true).unwrap(), [0xA9, b'Q', b'u', 0xA2, b'?']);
        assert_eq!(codificar("¿Qué? ñ", false).unwrap(), b"Que? n");
        assert_eq!(codificar("«Hola»", true).unwrap(), b"\"Hola\"");
        assert!(codificar("😀", true).is_err());
        // Lo japonés sigue en CP932.
        assert_eq!(decodificar(&codificar("勇者…", true).unwrap()), "勇者…");
    }

    #[test]
    fn conserva_espacios() {
        assert_eq!(conservar_bordes(" I can't.\"", "No puedo.\""), " No puedo.\"");
        assert_eq!(conservar_bordes("Hi ", " Hola"), "Hola ");
    }

    #[test]
    fn juego_completo() {
        let raiz = std::env::temp_dir().join("rex_alicesoft_prueba");
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(&raiz).unwrap();
        fs::write(raiz.join("Juego.ain"), ain_falso("MSG1", &["\"Hello!", " Yes.\"", "data.png"], true)).unwrap();
        fs::write(raiz.join("AliceStart.ini"), "; x\nCodeName\t= \"Juego.ain\"\n").unwrap();
        let j = detectar(&raiz).unwrap();
        assert_eq!(j.ain, "Juego.ain");
        let r = aplicar(
            &j,
            &|t| match t {
                "\"Hello!" => Some("\"¡Hola!".into()),
                " Yes.\"" => Some("Sí.\"".into()),
                _ => Some("NO".into()),
            },
            true,
        )
        .unwrap();
        assert_eq!(r.escritos, 2); // data.png no se traduce
        let a = Ain::leer(&raiz.join("Juego.ain")).unwrap();
        // Sin fuente .fnl no hay letras con tilde: se escribe sin acento.
        assert_eq!(a.mensajes[1], codificar(" Sí.\"", false).unwrap());
        // Aplicar otra vez parte del original, no del ya traducido.
        aplicar(&j, &|_| None, true).unwrap();
        assert_eq!(Ain::leer(&raiz.join("Juego.ain")).unwrap().textos()[0], "\"Hello!");
        deshacer(&j).unwrap();
        assert_eq!(Ain::leer(&raiz.join("Juego.ain")).unwrap().textos()[1], " Yes.\"");
    }

    /// Prueba con el Evenicle real si está en la máquina (REX_EVENICLE=carpeta con Evenicle.ain).
    #[test]
    fn evenicle_real() {
        let Ok(dir) = std::env::var("REX_EVENICLE") else { return };
        let a = Ain::leer(&Path::new(&dir).join("Evenicle.ain")).unwrap();
        let t = a.textos();
        assert!(t.len() > 60_000, "{}", t.len());
        assert_eq!(t[1003], "\"You aren't even a Soldier yet.");
        let out = a.con_mensajes(&a.mensajes).unwrap();
        let b = Ain::desde_bytes(&out).unwrap();
        assert_eq!(b.plano, a.plano);
    }

    /// Evenicle real + catálogo viejo de CAZU (REX_EVENICLE y REX_CATALOGO): arma el juego en
    /// español en una copia y cuenta cuántas líneas quedaron traducidas.
    #[test]
    fn evenicle_con_catalogo() {
        let (Ok(dir), Ok(cat)) = (std::env::var("REX_EVENICLE"), std::env::var("REX_CATALOGO")) else { return };
        let copia = std::env::temp_dir().join("rex_evenicle_copia");
        let _ = fs::remove_dir_all(&copia);
        fs::create_dir_all(&copia).unwrap();
        for f in ["Evenicle.ain", "EvenicleFont.fnl"] {
            fs::copy(Path::new(&dir).join(f), copia.join(f)).unwrap();
        }
        let (o, d, pares) = leer_catalogo(Path::new(&cat)).unwrap();
        assert_eq!((o.as_str(), d.as_str()), ("en", "es"));
        let mapa: std::collections::HashMap<String, String> = pares.into_iter().collect();
        let j = detectar(&copia).unwrap();
        let r = aplicar(&j, &|t| mapa.get(t).cloned(), true).unwrap();
        println!("escritos {} fuentes {} no caben {} {:?}", r.escritos, r.fuentes, r.no_caben, r.sin_cambio);
        assert!(r.escritos > 50_000);
        assert_eq!(r.fuentes, 1);
        let t = Ain::leer(&copia.join("Evenicle.ain")).unwrap().mensajes;
        println!("m[1006] = {:?}", t[1006]);
    }
}
