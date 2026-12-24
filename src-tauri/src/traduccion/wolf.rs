//! Wolf RPG Editor (ウディタ): mensajes (código 101) y opciones (código 102) de los mapas
//! (Data/MapData/*.mps) y de los eventos comunes (Data/BasicData/CommonEvent.dat); textos
//! puestos en variables (122) y textos en pantalla (150 tipo texto); y la base de datos
//! (DataBase/CDataBase .project + .dat: nombres y descripciones de objetos, menús…).
//! Los textos que los eventos comparan o usan como nombre (condiciones, DB por nombre…)
//! no se tocan, para no romper la lógica del juego.
//! Los archivos comprimidos de Wolf 3.5 (LZ4) se abren y se vuelven a comprimir igual.
//! Si el juego solo trae Data.wolf, REX lo desempaca con UberWolfCli (MIT) si el usuario acepta.
//! Formato tomado de wolftrans (Elizagamedev) y wolfrpg-map-parser 0.6 (MIT, solo lectura);
//! aquí se escribe a mano: solo se cambian las cadenas de esos dos comandos y el resto del
//! archivo se copia tal cual, byte a byte. Si un archivo no se entiende entero, no se toca.
//! Respaldo: <juego>/REX_original/wolf/ (siempre se traduce desde ahí).
//! CAZU

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use encoding_rs::SHIFT_JIS;

pub const CARPETA_RESPALDO: &str = "REX_original";
pub(super) const SUB: &str = "wolf";
/// Los .wolf apartados tras desempacar (y la lista de carpetas que creó UberWolf).
pub(super) const EMPACADO: &str = "wolf_empacado";
/// UberWolfCli 0.6.4 (Sinflower, MIT): huella fija, la misma que publica GitHub.
const UBERWOLF: (&str, &str) = (
    "https://github.com/Sinflower/UberWolf/releases/download/v0.6.4/UberWolfCli.exe",
    "0c9645733ae9544df11ee0c859a7f2cb51aa547d5d13f7935cb480bdab96fb3a",
);

/// Baja UberWolfCli y comprueba su huella (también va dentro de los parches de juegos empacados).
pub(super) fn bajar_uberwolf() -> R<Vec<u8>> {
    use sha2::{Digest, Sha256};
    let datos = tauri::async_runtime::block_on(crate::descargas::a_memoria("wolf-uberwolf", "UberWolfCli", UBERWOLF.0))?;
    let huella: String = Sha256::digest(&datos).iter().map(|x| format!("{x:02x}")).collect();
    if huella != UBERWOLF.1 {
        return Err("La descarga de UberWolfCli no coincide con la huella conocida (dañada o cambiada). No la usé.".into());
    }
    Ok(datos)
}

pub struct Juego {
    /// Carpeta del juego (la que tiene Data/).
    pub raiz: PathBuf,
}

/// Juego de Wolf: Data/BasicData o Data/MapData, o solo Data.wolf (empacado).
pub fn detectar(carpeta: &Path) -> Option<Juego> {
    let raiz = if carpeta.file_name().is_some_and(|n| n.eq_ignore_ascii_case("data")) {
        carpeta.parent()?.to_path_buf()
    } else {
        carpeta.to_path_buf()
    };
    let d = raiz.join("Data");
    let suelto = d.join("BasicData").is_dir() || d.join("MapData").is_dir();
    let empacado = raiz.join("Data.wolf").is_file() || d.join("BasicData.wolf").is_file();
    (suelto || empacado).then_some(Juego { raiz })
}

/// Un texto dentro del archivo: posición del entero de largo y fin (tras el 0 final).
#[derive(Debug, Clone, Copy)]
struct Hueco {
    ini: usize,
    fin: usize,
    /// Diálogo (101/102): siempre se traduce. Si no, solo si ningún evento usa ese texto.
    dialogo: bool,
    /// Texto de un mensaje (101): se reparte al ancho del cuadro.
    mensaje: bool,
}

struct Lector<'a> {
    b: &'a [u8],
    p: usize,
    /// Wolf 3.5: cada comando lleva detrás unos bytes más (primero, cuántos).
    v35: bool,
}

type R<T> = Result<T, String>;

impl<'a> Lector<'a> {
    fn byte(&mut self) -> R<u8> {
        let v = *self.b.get(self.p).ok_or("archivo cortado")?;
        self.p += 1;
        Ok(v)
    }
    fn int(&mut self) -> R<u32> {
        let s = self.b.get(self.p..self.p + 4).ok_or("archivo cortado")?;
        self.p += 4;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn saltar(&mut self, n: usize) -> R<()> {
        if self.p + n > self.b.len() {
            return Err("archivo cortado".into());
        }
        self.p += n;
        Ok(())
    }
    fn esperar(&mut self, x: &[u8]) -> R<()> {
        if self.b.get(self.p..self.p + x.len()) != Some(x) {
            return Err(format!("formato inesperado en el byte {}", self.p));
        }
        self.p += x.len();
        Ok(())
    }
    fn cadena(&mut self) -> R<Hueco> {
        let ini = self.p;
        let n = self.int()? as usize;
        if n == 0 || self.p + n > self.b.len() || self.b[self.p + n - 1] != 0 {
            return Err(format!("texto roto en el byte {ini}"));
        }
        self.p += n;
        Ok(Hueco { ini, fin: self.p, dialogo: false, mensaje: false })
    }
    /// Lista de comandos de evento. En `huecos` van los textos que se ven (101, 102, 122 y
    /// 150 de tipo texto); en `otros`, los que el juego usa como dato (para protegerlos).
    fn comandos(&mut self, huecos: &mut Vec<Hueco>, otros: &mut Vec<Hueco>) -> R<()> {
        let n = self.int()?;
        if n > 1_000_000 {
            return Err("demasiados comandos".into());
        }
        for _ in 0..n {
            let argc = self.byte()?;
            if argc == 0 {
                return Err(format!("comando sin código en el byte {}", self.p));
            }
            let cid = self.int()?;
            let a0 = if argc > 1 { self.int()? } else { 0 };
            self.saltar((argc as usize).saturating_sub(2) * 4)?;
            let _sangria = self.byte()?;
            let nc = self.byte()?;
            for i in 0..nc {
                let h = self.cadena()?;
                match cid {
                    101 | 102 if cid == 102 || i == 0 => huecos.push(Hueco { dialogo: true, mensaje: cid == 101, ..h }),
                    // 122 = poner texto en variable; 150 = imagen, tipo 2 = texto en pantalla.
                    122 if i == 0 => huecos.push(h),
                    150 if i == 0 && argc > 1 && (a0 >> 4) & 7 == 2 => huecos.push(h),
                    103 | 106 => {} // comentarios y mensajes de depuración
                    _ => otros.push(h),
                }
            }
            match self.byte()? {
                0 => {}
                1 => {
                    // Mover un evento: 5 bytes, banderas y su ruta.
                    self.saltar(6)?;
                    self.ruta()?;
                }
                x => return Err(format!("fin de comando raro ({x:#x}) en el byte {}", self.p)),
            }
            if self.v35 {
                let n = self.byte()? as usize;
                self.saltar(n)?;
            }
        }
        Ok(())
    }
    fn ruta(&mut self) -> R<()> {
        let n = self.int()?;
        for _ in 0..n {
            let _id = self.byte()?;
            let ac = self.byte()? as usize;
            self.saltar(ac * 4)?;
            self.esperar(&[1, 0])?;
        }
        Ok(())
    }
}

const FIRMA_MAPA: &[u8] = b"\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00WOLFM\x00\x00\x00\x00\x00";
const FIRMA_COMUNES: &[u8] = b"\x00W\x00\x00OL\x00FC\x00";
const FIRMA_BASE: &[u8] = b"\x00W\x00\x00OL\x00FM\x00";
/// Bases de datos que se traducen (SysDatabase no: guarda fuentes y rutas del sistema).
const BASES: [&str; 2] = ["DataBase", "CDataBase"];

/// Huecos que se ven y huecos que el juego usa como dato.
type Huecos = (Vec<Hueco>, Vec<Hueco>);

/// Firma al inicio; en Wolf 3 con UTF-8 el byte `utf8` vale 0x55 en vez de 0.
fn firma(l: &mut Lector, f: &[u8], utf8: usize) -> bool {
    let ok = l.b.get(..f.len()).is_some_and(|x| x.iter().zip(f).enumerate().all(|(i, (a, b))| a == b || (i == utf8 && *a == 0x55)));
    if ok {
        l.p = f.len();
    }
    ok
}

/// Versiones de CommonEvent.dat y de las bases de datos que Wolf 3.5 guarda comprimidas.
const COMUNES_35: [u8; 2] = [0x93, 0xCC];
const BASE_35: u8 = 0xC4;

/// Wolf 3.5 guarda todo menos la cabecera comprimido con LZ4: aquí, cuánto mide esa cabecera.
fn cabecera_35(rel: &Path, b: &[u8]) -> Option<usize> {
    let ext = rel.extension()?.to_string_lossy().to_lowercase();
    let mut l = Lector { b, p: 0, v35: false };
    match ext.as_str() {
        "mps" => (firma(&mut l, FIRMA_MAPA, 16) && l.int().ok()? >= 0x65).then_some(25),
        "dat" if es_base(rel) => (firma(&mut l, FIRMA_BASE, 6) && l.byte().ok()? == BASE_35).then_some(11),
        "dat" => (firma(&mut l, FIRMA_COMUNES, 6) && COMUNES_35.contains(&l.byte().ok()?)).then_some(11),
        _ => None,
    }
}

/// El archivo sin comprimir (los de Wolf 3.5) y si lo estaba.
fn soltar(rel: &Path, b: Vec<u8>) -> R<(Vec<u8>, bool)> {
    let Some(c) = cabecera_35(rel, &b) else { return Ok((b, false)) };
    let mut l = Lector { b: &b, p: c, v35: false };
    let (tam, guardado) = (l.int()? as usize, l.int()? as usize);
    if tam > 1 << 30 || l.p + guardado != b.len() {
        return Err("archivo comprimido de Wolf 3.5 que no cuadra".into());
    }
    let datos = lz4_flex::block::decompress(&b[l.p..], tam).ok().filter(|d| d.len() == tam).ok_or("no pude descomprimir el archivo de Wolf 3.5")?;
    Ok(([&b[..c], &datos].concat(), true))
}

/// Lo contrario de `soltar`.
fn apretar(rel: &Path, b: Vec<u8>) -> R<Vec<u8>> {
    let c = cabecera_35(rel, &b).ok_or("no es un archivo de Wolf 3.5")?;
    let datos = lz4_flex::block::compress(&b[c..]);
    Ok([&b[..c], &((b.len() - c) as u32).to_le_bytes(), &(datos.len() as u32).to_le_bytes(), &datos].concat())
}

/// Textos de un .mps.
fn huecos_mapa(b: &[u8]) -> R<Huecos> {
    let mut l = Lector { b, p: 0, v35: false };
    if !firma(&mut l, FIRMA_MAPA, 16) {
        return Err("no es un mapa de Wolf (o está cifrado)".into());
    }
    let version = l.int()?;
    l.saltar(1)?;
    l.cadena()?;
    let _tileset = l.int()?;
    let (an, al) = (l.int()? as usize, l.int()? as usize);
    let _eventos = l.int()?;
    // Desde la 3.5 cada mapa dice cuántas capas tiene; antes siempre eran 3.
    let mut capas = 3;
    if version >= 0x67 {
        l.v35 = true;
        l.saltar(4)?;
        capas = l.int()? as usize;
    }
    if version >= 0x65 && b.get(l.p..l.p + 4) == Some(&[0xFF; 4]) {
        l.saltar(4)?; // mapa sin casillas propias
    } else {
        l.saltar(an.checked_mul(al).and_then(|x| x.checked_mul(capas)?.checked_mul(4)).ok_or("mapa enorme")?)?;
    }
    let (mut v, mut o) = (Vec::new(), Vec::new());
    loop {
        match l.byte()? {
            0x6F => {
                l.esperar(&[0x39, 0x30, 0, 0])?;
                let _id = l.int()?;
                l.cadena()?;
                l.saltar(8)?; // x, y
                let _paginas = l.int()?;
                l.esperar(&[0, 0, 0, 0])?;
                loop {
                    match l.byte()? {
                        0x79 => {
                            l.saltar(4)?;
                            l.cadena()?; // gráfico
                            l.saltar(4 + 37 + 4 + 1 + 1)?;
                            l.ruta()?;
                            l.comandos(&mut v, &mut o)?;
                            let extras = l.int()?;
                            if !(3..=4).contains(&extras) {
                                return Err(format!("página de otra versión en el byte {}", l.p));
                            }
                            l.saltar(extras as usize)?;
                            l.esperar(&[0x7A])?;
                        }
                        0x70 => break,
                        x => return Err(format!("página rara ({x:#x}) en el byte {}", l.p)),
                    }
                }
            }
            0x66 => return Ok((v, o)),
            x => return Err(format!("evento raro ({x:#x}) en el byte {}", l.p)),
        }
    }
}

/// Cabecera + nombre + comandos de un evento común que empieza en `p`.
fn evento_comun(b: &[u8], p: usize, v35: bool, v: &mut Vec<Hueco>, o: &mut Vec<Hueco>) -> R<usize> {
    let mut l = Lector { b, p, v35 };
    l.esperar(&[0x8E])?;
    l.saltar(4 + 1 + 4 + 4 + 1 + 1)?;
    l.cadena()?;
    l.comandos(v, o)?;
    Ok(l.p)
}

/// Textos de CommonEvent.dat. Solo se leen las listas de comandos: cada evento se busca por
/// su marca 0x8E + número, y vale solo si sus comandos se leen enteros.
fn huecos_comunes(b: &[u8]) -> R<Huecos> {
    if b.first() != Some(&0) {
        return Err("CommonEvent.dat está cifrado".into());
    }
    let mut l = Lector { b, p: 0, v35: false };
    if !firma(&mut l, FIRMA_COMUNES, 6) {
        return Err("no es un CommonEvent.dat de Wolf".into());
    }
    let v35 = COMUNES_35.contains(&l.byte()?);
    let n = l.int()?;
    let (mut v, mut o) = (Vec::new(), Vec::new());
    let mut p = l.p;
    for id in 0..n {
        let marca = [&[0x8E][..], &id.to_le_bytes()].concat();
        let mut hallado = None;
        let mut q = p;
        while let Some(i) = b[q..].windows(5).position(|w| w == marca.as_slice()) {
            let (mut tmp, mut tmo) = (Vec::new(), Vec::new());
            if let Ok(fin) = evento_comun(b, q + i, v35, &mut tmp, &mut tmo) {
                v.extend(tmp);
                o.extend(tmo);
                hallado = Some(fin);
                break;
            }
            q += i + 1;
        }
        p = hallado.ok_or(format!("no encontré el evento común {id}"))?;
    }
    Ok((v, o))
}

/// Todos los archivos con textos (rutas relativas a la raíz del juego).
fn archivos(raiz: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    let ce = Path::new("Data/BasicData/CommonEvent.dat");
    if raiz.join(ce).is_file() {
        v.push(ce.to_path_buf());
    }
    for base in BASES {
        let (p, d) = (Path::new("Data/BasicData").join(format!("{base}.project")), Path::new("Data/BasicData").join(format!("{base}.dat")));
        if raiz.join(&p).is_file() && raiz.join(&d).is_file() {
            v.push(p);
            v.push(d);
        }
    }
    if let Ok(d) = fs::read_dir(raiz.join("Data/MapData")) {
        let mut m: Vec<PathBuf> = d
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().to_lowercase().ends_with(".mps"))
            .map(|e| Path::new("Data/MapData").join(e.file_name()))
            .collect();
        m.sort();
        v.extend(m);
    }
    v
}

/// .project de una base de datos: (campos, datos) de cada tipo y los nombres de los datos.
/// Formato según UberWolf (Database.hpp, MIT). Debe leerse entero o no se toca.
fn proyecto(b: &[u8]) -> R<(Vec<(usize, usize)>, Vec<Hueco>)> {
    let mut l = Lector { b, p: 0, v35: false };
    let tope = |n: u32| if n > 100_000 { Err("cantidad absurda (¿cifrado?)".to_string()) } else { Ok(n as usize) };
    let n = tope(l.int()?)?;
    let (mut tipos, mut v) = (Vec::new(), Vec::new());
    for _ in 0..n {
        l.cadena()?; // nombre del tipo
        let nf = tope(l.int()?)?;
        for _ in 0..nf {
            l.cadena()?;
        }
        let nd = tope(l.int()?)?;
        for _ in 0..nd {
            v.push(l.cadena()?);
        }
        l.cadena()?; // descripción
        let lista = tope(l.int()?)?;
        l.saltar(lista.max(nf))?;
        for _ in 0..tope(l.int()?)? {
            l.cadena()?;
        }
        for _ in 0..tope(l.int()?)? {
            for _ in 0..tope(l.int()?)? {
                l.cadena()?;
            }
        }
        for _ in 0..tope(l.int()?)? {
            let m = tope(l.int()?)?;
            l.saltar(m * 4)?;
        }
        let m = tope(l.int()?)?;
        l.saltar(m * 4)?;
        tipos.push((nf, nd));
    }
    if l.p != b.len() {
        return Err("el .project tiene datos de más".into());
    }
    Ok((tipos, v))
}

/// Valores de texto de un DataBase.dat / CDataBase.dat (necesita su .project).
fn huecos_base(b: &[u8], tipos: &[(usize, usize)]) -> R<Huecos> {
    if b.first() != Some(&0) {
        return Err("base de datos cifrada".into());
    }
    let mut l = Lector { b, p: 0, v35: false };
    if !firma(&mut l, FIRMA_BASE, 6) {
        return Err("no es una base de datos de Wolf".into());
    }
    let ver = l.byte()?;
    if l.int()? as usize != tipos.len() {
        return Err("no coincide con su .project".into());
    }
    let (mut v, mut o) = (Vec::new(), Vec::new());
    for &(nf, nd) in tipos {
        l.esperar(&[0xFE, 0xFF, 0xFF, 0xFF])?;
        let extra = l.int()?;
        let campos = l.int()? as usize;
        if campos > nf {
            return Err("más campos que en el .project".into());
        }
        if extra == 0x1D4C0 {
            o.push(l.cadena()?);
        }
        let mut textos = 0;
        for _ in 0..campos {
            if l.int()? >= 0x7D0 {
                textos += 1;
            }
        }
        let datos = (l.int()? as usize).min(nd);
        for _ in 0..datos {
            l.saltar((campos - textos) * 4)?;
            for _ in 0..textos {
                v.push(l.cadena()?);
            }
        }
    }
    if l.byte()? != ver || l.p != b.len() {
        return Err("final de la base de datos inesperado".into());
    }
    Ok((v, o))
}

fn es_base(rel: &Path) -> bool {
    rel.extension().is_some_and(|e| e.eq_ignore_ascii_case("dat"))
        && rel.file_stem().is_some_and(|n| BASES.iter().any(|b| n.eq_ignore_ascii_case(b)))
}

fn huecos(rel: &Path, b: &[u8], proy: Option<&[u8]>) -> R<Huecos> {
    let ext = rel.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "project" => proyecto(b).map(|(_, v)| (v, Vec::new())),
        "dat" if es_base(rel) => huecos_base(b, &proyecto(proy.ok_or("falta su .project")?)?.0),
        "dat" => huecos_comunes(b),
        _ => huecos_mapa(b),
    }
}

/// UTF-8 (Wolf 3 con esa opción) si hay letras fuera de ASCII y todas son UTF-8 válido;
/// si no, Shift-JIS (lo seguro: en un juego todo en inglés las tildes se quitan).
fn es_utf8(b: &[u8], hs: &[Hueco]) -> bool {
    let s = |h: &Hueco| &b[h.ini + 4..h.fin - 1];
    hs.iter().any(|h| !s(h).is_ascii()) && hs.iter().all(|h| std::str::from_utf8(s(h)).is_ok())
}

fn leer(b: &[u8], h: Hueco, utf8: bool) -> String {
    let s = &b[h.ini + 4..h.fin - 1];
    let t = if utf8 { String::from_utf8_lossy(s).into_owned() } else { SHIFT_JIS.decode(s).0.into_owned() };
    t.replace("\r\n", "\n")
}

fn escribir(t: &str, crlf: bool, utf8: bool) -> Option<Vec<u8>> {
    let t = if crlf { t.replace("\r\n", "\n").replace('\n', "\r\n") } else { t.to_string() };
    let mut s = if utf8 { t.into_bytes() } else { super::alicesoft::codificar(&t, false).ok()? };
    s.push(0);
    let mut out = (s.len() as u32).to_le_bytes().to_vec();
    out.extend(s);
    Some(out)
}

fn traducible(t: &str) -> bool {
    t.chars().any(char::is_alphabetic) && !super::filtro::parece_codigo(t.trim())
}

/// Ruta o nombre de archivo («Picture/a.png», «se_01.ogg»): nunca se traduce.
fn parece_archivo(t: &str) -> bool {
    let t = t.trim();
    let ext = t.rsplit_once('.').is_some_and(|(a, e)| !a.is_empty() && (2..=4).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphanumeric()));
    !t.contains(' ') && (ext || t.contains('/') || t.contains('\\'))
}

/// ¿Se traduce este texto? Los diálogos siempre; lo demás, si no es archivo ni lo usa un evento.
fn vale(h: &Hueco, t: &str, prot: &HashSet<String>) -> bool {
    traducible(t) && (h.dialogo || (!parece_archivo(t) && !prot.contains(t)))
}

/// Un archivo leído: (huecos con su texto, textos que el juego usa como dato, ¿UTF-8?).
type Leido = (Vec<(Hueco, String)>, Vec<String>, bool);

/// Un archivo del juego ya leído (`b` va sin comprimir).
struct Cargado {
    rel: PathBuf,
    b: Vec<u8>,
    leido: Leido,
    /// Venía comprimido (Wolf 3.5): al escribirlo se comprime igual.
    comprimido: bool,
}

/// Resultado de leer un archivo: textos y huecos (o por qué no se pudo).
fn textos_de(b: &[u8], rel: &Path, proy: Option<&[u8]>) -> R<Leido> {
    let (hs, os) = huecos(rel, b, proy)?;
    let todos: Vec<Hueco> = hs.iter().chain(&os).copied().collect();
    // Marca de UTF-8 de Wolf 3 en la firma (0x55); si no hay firma, se adivina.
    let ext = rel.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    let marca = match ext.as_str() {
        "dat" => b.get(6) == Some(&0x55),
        "mps" => b.get(16) == Some(&0x55),
        _ => false,
    };
    let utf8 = marca || es_utf8(b, &todos);
    Ok((hs.into_iter().map(|h| (h, leer(b, h, utf8))).collect(), os.into_iter().map(|h| leer(b, h, utf8)).collect(), utf8))
}

impl Juego {
    fn data_suelta(&self) -> R<()> {
        if archivos(&self.raiz).is_empty() {
            return Err("Este juego de Wolf RPG trae sus datos empacados (Data.wolf). Pulsa Analizar y acepta «Desempacar» para que REX lo haga con UberWolf.".into());
        }
        Ok(())
    }

    /// Solo trae archivos .wolf, sin la carpeta Data/ suelta.
    pub fn empacado(&self) -> bool {
        archivos(&self.raiz).is_empty() && !self.paquetes().is_empty()
    }

    /// Los .wolf del juego (relativos a la raíz): Data.wolf o Data/*.wolf.
    fn paquetes(&self) -> Vec<PathBuf> {
        let mut v = Vec::new();
        for dir in [PathBuf::new(), PathBuf::from("Data")] {
            for e in fs::read_dir(self.raiz.join(&dir)).into_iter().flatten().flatten() {
                if e.file_name().to_string_lossy().to_lowercase().ends_with(".wolf") && e.path().is_file() {
                    v.push(dir.join(e.file_name()));
                }
            }
        }
        v.sort();
        v
    }

    /// Carpetas en la raíz y en Data/ (para saber cuáles creó UberWolf).
    fn carpetas(&self) -> HashSet<PathBuf> {
        let mut v = HashSet::new();
        for dir in [PathBuf::new(), PathBuf::from("Data")] {
            for e in fs::read_dir(self.raiz.join(&dir)).into_iter().flatten().flatten() {
                if e.path().is_dir() {
                    v.insert(dir.join(e.file_name()));
                }
            }
        }
        v
    }

    /// Desempaca los .wolf con UberWolfCli (solo con permiso del usuario) y los aparta en
    /// REX_original/wolf_empacado para que el juego use la carpeta Data/ suelta.
    pub fn desempacar(&self) -> R<()> {
        if !cfg!(windows) {
            return Err("Desempacar Data.wolf solo funciona en Windows (UberWolf es un programa de Windows).".into());
        }
        let datos = bajar_uberwolf()?;
        let dir = std::env::temp_dir().join("rex_uberwolf");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let exe = dir.join("UberWolfCli.exe");
        fs::write(&exe, &datos).map_err(|e| format!("No pude guardar UberWolfCli: {e}"))?;
        let antes = self.carpetas();
        let objetivo = ["Game.exe", "GamePro.exe"].iter().map(|n| self.raiz.join(n)).find(|p| p.is_file()).unwrap_or_else(|| {
            let d = self.raiz.join("Data");
            if d.is_dir() { d } else { self.raiz.join("Data.wolf") }
        });
        super::consola("Wolf RPG: desempacando con UberWolf (puede tardar un poco)…");
        let mut c = std::process::Command::new(&exe);
        // -u: quita la protección de Wolf Pro; -x: descifra WolfX si lo hay.
        c.arg("-u").arg("-x").arg(&objetivo).current_dir(&self.raiz);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            c.creation_flags(0x0800_0000);
        }
        let salida = c.output().map_err(|e| format!("No pude abrir UberWolfCli: {e}"))?;
        let _ = fs::remove_file(&exe);
        if archivos(&self.raiz).is_empty() {
            let err = String::from_utf8_lossy(&salida.stderr);
            return Err(format!("UberWolf no pudo desempacar este juego. {}", err.lines().last().unwrap_or("")));
        }
        let res = self.raiz.join(CARPETA_RESPALDO).join(EMPACADO);
        for p in self.paquetes() {
            let d = res.join(&p);
            fs::create_dir_all(d.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::rename(self.raiz.join(&p), &d).map_err(|e| format!("No pude apartar {}: {e} (¿el juego está abierto?)", p.display()))?;
        }
        let nuevas: Vec<String> = self.carpetas().difference(&antes).map(|p| p.to_string_lossy().into_owned()).collect();
        fs::write(res.join("creadas.txt"), nuevas.join("\n")).map_err(|e| e.to_string())?;
        super::consola("Wolf RPG: listo, Data.wolf desempacado. El original quedó en «REX_original/wolf_empacado».");
        Ok(())
    }

    fn respaldo(&self) -> PathBuf {
        self.raiz.join(CARPETA_RESPALDO).join(SUB)
    }

    pub fn tiene_respaldo(&self) -> bool {
        self.respaldo().is_dir() || self.raiz.join(CARPETA_RESPALDO).join(EMPACADO).is_dir()
    }

    /// Lee el original (del respaldo si existe).
    fn original(&self, rel: &Path) -> R<Vec<u8>> {
        let r = self.respaldo().join(rel);
        let p = if r.is_file() { r } else { self.raiz.join(rel) };
        fs::read(&p).map_err(|e| format!("No pude leer {}: {e}", p.display()))
    }

    /// Lee todos los archivos (del original). Devuelve los que se entienden y los textos
    /// que los eventos usan como dato (esos no se traducen fuera de los diálogos).
    fn cargar(&self) -> R<(Vec<Cargado>, HashSet<String>)> {
        self.data_suelta()?;
        let (mut v, mut prot, mut malos) = (Vec::new(), HashSet::new(), Vec::new());
        for rel in archivos(&self.raiz) {
            let (b, comprimido) = match soltar(&rel, self.original(&rel)?) {
                Ok(x) => x,
                Err(e) => {
                    malos.push(format!("{}: {e}", rel.display()));
                    continue;
                }
            };
            let proy = if es_base(&rel) { Some(self.original(&rel.with_extension("project"))?) } else { None };
            match textos_de(&b, &rel, proy.as_deref()) {
                Ok(l) => {
                    prot.extend(l.1.iter().cloned());
                    v.push(Cargado { rel, b, leido: l, comprimido });
                }
                Err(e) => malos.push(format!("{}: {e}", rel.display())),
            }
        }
        if !malos.is_empty() {
            super::consola(format!("Wolf RPG: no pude leer {} archivo(s), se dejan igual. {}", malos.len(), malos.join(" · ")));
        }
        Ok((v, prot))
    }

    /// Textos del juego en orden (con repetidos). Los archivos que no se entienden se saltan.
    pub fn textos(&self) -> R<Vec<String>> {
        let (v, prot) = self.cargar()?;
        Ok(v.into_iter().flat_map(|c| c.leido.0).filter(|(h, s)| vale(h, s, &prot)).map(|(_, s)| s).collect())
    }

    /// Nombres de la base de datos (objetos, personajes…): se traducen primero y siempre igual.
    pub fn nombres(&self) -> Vec<String> {
        let Ok((v, prot)) = self.cargar() else { return Vec::new() };
        let mut vistos = HashSet::new();
        v.into_iter().filter(|c| c.rel.extension().is_some_and(|e| e.eq_ignore_ascii_case("project")))
            .flat_map(|c| c.leido.0)
            .filter(|(h, s)| vale(h, s, &prot) && super::pistas::nombre_corto(s))
            .map(|(_, s)| s.trim().to_string())
            .filter(|s| vistos.insert(s.clone()))
            .collect()
    }

    /// Escribe las traducciones. Devuelve (textos escritos, textos que no cupieron).
    pub fn aplicar(&self, buscar: &dyn Fn(&str) -> Option<String>) -> R<(usize, usize)> {
        let (v, prot) = self.cargar()?;
        let (mut hechos, mut no_caben) = (0, 0);
        for Cargado { rel, b, leido: (ts, _, utf8), comprimido } in v {
            let mut out = Vec::with_capacity(b.len() + b.len() / 4);
            let mut p = 0;
            let mut cambio = false;
            for (h, t) in ts {
                if !vale(&h, &t, &prot) {
                    continue;
                }
                let Some(tr) = buscar(&t).filter(|tr| tr != &t) else { continue };
                // Wolf no parte los renglones solo: se reparten al ancho de los originales.
                let tr = if h.mensaje {
                    let ancho = t.lines().map(super::rpgmaker::ancho_visible).max().unwrap_or(0).clamp(36, 54);
                    super::rpgmaker::reajustar(&tr, ancho).join("\n")
                } else {
                    tr
                };
                let crlf = b[h.ini + 4..h.fin - 1].windows(2).any(|w| w == b"\r\n");
                let Some(nuevo) = escribir(&tr, crlf, utf8) else {
                    no_caben += 1;
                    continue;
                };
                out.extend_from_slice(&b[p..h.ini]);
                out.extend(nuevo);
                p = h.fin;
                hechos += 1;
                cambio = true;
            }
            if !cambio {
                continue;
            }
            out.extend_from_slice(&b[p..]);
            if comprimido {
                out = apretar(&rel, out)?;
            }
            let res = self.respaldo().join(&rel);
            if !res.is_file() {
                fs::create_dir_all(res.parent().unwrap()).map_err(|e| e.to_string())?;
                fs::copy(self.raiz.join(&rel), &res).map_err(|e| format!("No pude guardar el original de {}: {e}", rel.display()))?;
            }
            super::escribir_juego(&self.raiz.join(&rel), out)?;
        }
        if hechos == 0 {
            return Err("No hay textos traducidos en la memoria para este juego: primero pulsa Traducir.".into());
        }
        Ok((hechos, no_caben))
    }

    /// Vuelve a poner los archivos originales y borra el respaldo.
    pub fn deshacer(&self) -> R<()> {
        let r = self.respaldo();
        let emp = self.raiz.join(CARPETA_RESPALDO).join(EMPACADO);
        if !r.is_dir() && !emp.is_dir() {
            return Err("No hay copia original: este juego nunca se tradujo con REX.".into());
        }
        fn copiar(de: &Path, a: &Path) -> R<()> {
            for e in fs::read_dir(de).map_err(|e| e.to_string())?.flatten() {
                let (o, d) = (e.path(), a.join(e.file_name()));
                if o.is_dir() {
                    copiar(&o, &d)?;
                } else {
                    fs::copy(&o, &d).map_err(|e| format!("No pude restaurar {}: {e} (¿el juego está abierto?)", d.display()))?;
                }
            }
            Ok(())
        }
        if r.is_dir() {
            copiar(&r, &self.raiz)?;
            let _ = fs::remove_dir_all(&r);
        }
        if emp.is_dir() {
            // Vuelven los .wolf y se borran solo las carpetas que creó UberWolf.
            let creadas = fs::read_to_string(emp.join("creadas.txt")).unwrap_or_default();
            for c in creadas.lines().map(str::trim).filter(|c| !c.is_empty() && !c.contains("..")) {
                let _ = fs::remove_dir_all(self.raiz.join(c));
            }
            let _ = fs::remove_file(emp.join("creadas.txt"));
            copiar(&emp, &self.raiz)?;
            let _ = fs::remove_dir_all(&emp);
        }
        let _ = fs::remove_dir(self.raiz.join(CARPETA_RESPALDO));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cad(v: &mut Vec<u8>, s: &[u8]) {
        v.extend(((s.len() + 1) as u32).to_le_bytes());
        v.extend(s);
        v.push(0);
    }
    fn cmd(v: &mut Vec<u8>, cid: u32, args: &[u32], textos: &[&[u8]]) {
        v.push(args.len() as u8 + 1);
        v.extend(cid.to_le_bytes());
        for a in args {
            v.extend(a.to_le_bytes());
        }
        v.push(0);
        v.push(textos.len() as u8);
        for t in textos {
            cad(v, t);
        }
        v.push(0);
    }
    fn comandos(v: &mut Vec<u8>, msj: &[u8]) {
        v.extend(7u32.to_le_bytes());
        cmd(v, 101, &[], &[msj]);
        cmd(v, 102, &[2], &[b"Yes", b"No"]);
        cmd(v, 122, &[1, 2], &[b"save01.dat"]);
        cmd(v, 112, &[0], &[b"Espada"]); // condición: «Espada» es dato
        cmd(v, 122, &[1, 0], &[b"Sword of light"]);
        cmd(v, 150, &[0x20, 1], &[b"Start game"]);
        // Mover evento (terminador 1 + ruta de un paso).
        v.push(2);
        v.extend(201u32.to_le_bytes());
        v.extend(0u32.to_le_bytes());
        v.extend([0, 0, 1, 0, 0, 0, 0, 0, 0]);
        v.extend(1u32.to_le_bytes());
        v.extend([3, 1]);
        v.extend(5u32.to_le_bytes());
        v.extend([1, 0]);
    }

    fn mapa() -> Vec<u8> {
        let mut v = FIRMA_MAPA.to_vec();
        v.extend([0x64, 0, 0, 0, 0x65]);
        cad(&mut v, &SHIFT_JIS.encode("なし").0);
        v.extend([1u32, 2, 1, 1].iter().flat_map(|x| x.to_le_bytes()));
        v.extend([0u8; 2 * 12]);
        v.push(0x6F);
        v.extend([0x39, 0x30, 0, 0]);
        v.extend(0u32.to_le_bytes());
        cad(&mut v, b"EV0");
        v.extend([0u8; 8]);
        v.extend(1u32.to_le_bytes());
        v.extend([0, 0, 0, 0]);
        v.push(0x79);
        v.extend([0u8; 4]);
        cad(&mut v, b"");
        v.extend([0u8; 4 + 37 + 4 + 1 + 1]);
        v.extend(0u32.to_le_bytes());
        comandos(&mut v, &SHIFT_JIS.encode("こんにちは\r\n元気？").0);
        v.extend([3, 0, 0, 0, 0, 1, 1, 0x7A, 0x70, 0x66]);
        v
    }

    fn comunes() -> Vec<u8> {
        let mut v = FIRMA_COMUNES.to_vec();
        v.push(0x8F);
        v.extend(1u32.to_le_bytes());
        v.push(0x8E);
        v.extend(0u32.to_le_bytes());
        v.extend([0u8; 1 + 4 + 4 + 1 + 1]);
        cad(&mut v, b"menu");
        comandos(&mut v, "Hola, ¿qué tal?".as_bytes());
        v.extend([0x8F, 0xAA, 0xBB, 0x91]); // cola que REX no necesita entender
        v
    }

    fn proyecto_bd() -> Vec<u8> {
        let mut v = 1u32.to_le_bytes().to_vec();
        cad(&mut v, b"Items");
        v.extend(3u32.to_le_bytes());
        for n in [&b"Name"[..], b"Price", b"Desc"] {
            cad(&mut v, n);
        }
        v.extend(2u32.to_le_bytes());
        cad(&mut v, b"Potion");
        cad(&mut v, b"Espada");
        cad(&mut v, b"");
        v.extend(4u32.to_le_bytes());
        v.extend([0, 1, 0, 0]);
        v.extend(3u32.to_le_bytes());
        for _ in 0..3 {
            cad(&mut v, b"");
        }
        v.extend(3u32.to_le_bytes());
        for _ in 0..3 {
            v.extend(0u32.to_le_bytes());
        }
        v.extend(3u32.to_le_bytes());
        for _ in 0..3 {
            v.extend(1u32.to_le_bytes());
            v.extend(7u32.to_le_bytes());
        }
        v.extend(3u32.to_le_bytes());
        v.extend([0u8; 12]);
        v
    }

    fn datos_bd() -> Vec<u8> {
        let mut v = FIRMA_BASE.to_vec();
        v.push(0xC1);
        v.extend(1u32.to_le_bytes());
        v.extend([0xFE, 0xFF, 0xFF, 0xFF]);
        v.extend(0u32.to_le_bytes());
        v.extend(3u32.to_le_bytes());
        for x in [0x7D0u32, 0x3E8, 0x7D1] {
            v.extend(x.to_le_bytes());
        }
        v.extend(2u32.to_le_bytes());
        v.extend(50u32.to_le_bytes());
        cad(&mut v, b"Potion");
        cad(&mut v, b"Heals 50 HP");
        v.extend(100u32.to_le_bytes());
        cad(&mut v, b"Espada");
        cad(&mut v, b"icon/sw.png");
        v.push(0xC1);
        v
    }

    #[test]
    fn lee_base_de_datos() {
        let p = proyecto_bd();
        let (t, _, _) = textos_de(&p, Path::new("Data/BasicData/DataBase.project"), None).unwrap();
        assert_eq!(t.iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["Potion", "Espada"]);
        let d = datos_bd();
        let (t, _, _) = textos_de(&d, Path::new("Data/BasicData/DataBase.dat"), Some(&p)).unwrap();
        assert_eq!(t.iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["Potion", "Heals 50 HP", "Espada", "icon/sw.png"]);
        // Sin su .project, o con basura al final, no se toca.
        assert!(textos_de(&d, Path::new("DataBase.dat"), None).is_err());
        let mut mal = d.clone();
        mal.push(0);
        assert!(textos_de(&mal, Path::new("DataBase.dat"), Some(&p)).is_err());
        assert!(parece_archivo("Picture/a.png") && parece_archivo("se_01.ogg") && !parece_archivo("Heals 50 HP") && !parece_archivo("Wait..."));
    }

    #[test]
    fn lee_mapa_y_comunes() {
        let m = mapa();
        let (t, _, utf8) = textos_de(&m, Path::new("Data/MapData/a.mps"), None).unwrap();
        assert!(!utf8);
        let s: Vec<_> = t.into_iter().map(|x| x.1).collect();
        assert_eq!(s, ["こんにちは\n元気？", "Yes", "No", "save01.dat", "Sword of light", "Start game"]);
        let c = comunes();
        let (t, otros, utf8) = textos_de(&c, Path::new("Data/BasicData/CommonEvent.dat"), None).unwrap();
        assert_eq!(otros, ["Espada"]);
        assert!(utf8);
        assert_eq!(t[0].1, "Hola, ¿qué tal?");
    }

    #[test]
    fn aplicar_y_deshacer() {
        let raiz = std::env::temp_dir().join(format!("rex_wolf_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        fs::create_dir_all(raiz.join("Data/MapData")).unwrap();
        fs::create_dir_all(raiz.join("Data/BasicData")).unwrap();
        fs::write(raiz.join("Data/MapData/a.mps"), mapa()).unwrap();
        fs::write(raiz.join("Data/BasicData/CommonEvent.dat"), comunes()).unwrap();
        fs::write(raiz.join("Data/BasicData/DataBase.project"), proyecto_bd()).unwrap();
        fs::write(raiz.join("Data/BasicData/DataBase.dat"), datos_bd()).unwrap();
        let j = detectar(&raiz).unwrap();
        let ts = j.textos().unwrap();
        // 5 del mapa + 5 de comunes (save01.dat y Espada son datos) + Potion ×2 y Heals de la BD.
        assert_eq!(ts.len(), 13, "{ts:?}");
        assert!(!ts.iter().any(|t| t == "Espada" || t == "icon/sw.png" || t == "save01.dat"));
        let tr = |t: &str| match t {
            "こんにちは\n元気？" => Some("Hola\n¿Qué tal estás?".to_string()),
            "Yes" => Some("Sí".to_string()),
            "Hola, ¿qué tal?" => Some("Hello, how are you?".to_string()),
            "Potion" => Some("Poción".to_string()),
            "Heals 50 HP" => Some("Cura 50 PV".to_string()),
            "Espada" => Some("Sword".to_string()),
            _ => None,
        };
        let (n, malos) = j.aplicar(&tr).unwrap();
        assert_eq!((n, malos), (7, 0));
        let p = fs::read(raiz.join("Data/BasicData/DataBase.project")).unwrap();
        let d = fs::read(raiz.join("Data/BasicData/DataBase.dat")).unwrap();
        let (t, _, _) = textos_de(&d, Path::new("DataBase.dat"), Some(&p)).unwrap();
        assert_eq!(t.iter().map(|x| x.1.as_str()).collect::<Vec<_>>(), ["Pocion", "Cura 50 PV", "Espada", "icon/sw.png"]);
        let b = fs::read(raiz.join("Data/MapData/a.mps")).unwrap();
        let (t, _, _) = textos_de(&b, Path::new("a.mps"), None).unwrap();
        assert_eq!(t[0].1, "Hola\nQue tal estas?"); // Shift-JIS: sin tildes ni ¿
        assert!(b.windows(4).any(|w| w == b"\r\nQu"));
        let b = fs::read(raiz.join("Data/BasicData/CommonEvent.dat")).unwrap();
        assert!(b.ends_with(&[0x8F, 0xAA, 0xBB, 0x91]));
        // Aplicar otra vez parte del original (no traduce lo ya traducido).
        j.aplicar(&tr).unwrap();
        j.deshacer().unwrap();
        assert_eq!(fs::read(raiz.join("Data/MapData/a.mps")).unwrap(), mapa());
        assert_eq!(fs::read(raiz.join("Data/BasicData/CommonEvent.dat")).unwrap(), comunes());
        assert_eq!(fs::read(raiz.join("Data/BasicData/DataBase.dat")).unwrap(), datos_bd());
        let _ = fs::remove_dir_all(&raiz);
    }

    /// Los mismos datos como los guarda Wolf 3.5: con bytes de más por comando y comprimidos.
    #[test]
    fn wolf_35_comprimido() {
        fn comando35(v: &mut Vec<u8>, cid: u32, t: &[&[u8]], cola: &[u8]) {
            cmd(v, cid, &[], t);
            v.push(cola.len() as u8);
            v.extend(cola);
        }
        let mut m = FIRMA_MAPA.to_vec();
        m[16] = 0x55;
        m.extend([0x67, 0, 0, 0, 0x65]);
        cad(&mut m, b"");
        m.extend([1u32, 2, 1, 1, 0, 5].iter().flat_map(|x| x.to_le_bytes()));
        m.extend([9u8; 2 * 5 * 4]);
        m.extend([0x6F, 0x39, 0x30, 0, 0, 0, 0, 0, 0]);
        cad(&mut m, b"EV0");
        m.extend([0u8; 8]);
        m.extend([1, 0, 0, 0, 0, 0, 0, 0, 0x79, 0, 0, 0, 0]);
        cad(&mut m, b"");
        m.extend([0u8; 4 + 37 + 4 + 1 + 1 + 4]);
        m.extend(2u32.to_le_bytes());
        comando35(&mut m, 101, &["Una puerta cerrada, señor.".as_bytes()], &[7, 8, 9]);
        comando35(&mut m, 102, &[b"Open it"], &[]);
        m.extend([4, 0, 0, 0, 0, 1, 1, 0, 0x7A, 0x70, 0x66]);
        let mapa = apretar(Path::new("a.mps"), m.clone()).unwrap();
        let mut bd = datos_bd();
        let fin = bd.len() - 1;
        (bd[10], bd[fin]) = (BASE_35, BASE_35);
        let bd = apretar(Path::new("DataBase.dat"), bd).unwrap();

        let raiz = std::env::temp_dir().join(format!("rex_wolf35_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        for d in ["Data/MapData", "Data/BasicData"] {
            fs::create_dir_all(raiz.join(d)).unwrap();
        }
        fs::write(raiz.join("Data/MapData/a.mps"), &mapa).unwrap();
        fs::write(raiz.join("Data/MapData/roto.mps"), &mapa[..mapa.len() - 3]).unwrap();
        fs::write(raiz.join("Data/BasicData/DataBase.project"), proyecto_bd()).unwrap();
        fs::write(raiz.join("Data/BasicData/DataBase.dat"), &bd).unwrap();
        let j = detectar(&raiz).unwrap();
        assert_eq!(j.textos().unwrap(), ["Potion", "Espada", "Potion", "Heals 50 HP", "Espada", "Una puerta cerrada, señor.", "Open it"]);
        assert_eq!(j.nombres(), ["Potion", "Espada"]);
        let (n, _) = j.aplicar(&|t| match t {
            "Una puerta cerrada, señor." => Some("¡Está cerrada!".into()),
            "Heals 50 HP" => Some("Cura 50".into()),
            _ => None,
        }).unwrap();
        assert_eq!(n, 2);
        let (b, comprimido) = soltar(Path::new("a.mps"), fs::read(raiz.join("Data/MapData/a.mps")).unwrap()).unwrap();
        assert!(comprimido && b[..60] == m[..60] && b.ends_with(&m[m.len() - 20..]));
        assert_eq!(textos_de(&b, Path::new("a.mps"), None).unwrap().0[0].1, "¡Está cerrada!");
        j.deshacer().unwrap();
        assert_eq!(fs::read(raiz.join("Data/MapData/a.mps")).unwrap(), mapa);
        assert_eq!(fs::read(raiz.join("Data/BasicData/DataBase.dat")).unwrap(), bd);
        let _ = fs::remove_dir_all(&raiz);
    }

    #[test]
    fn avisa_si_esta_empacado() {
        let raiz = std::env::temp_dir().join(format!("rex_wolf_emp_{}", std::process::id()));
        fs::create_dir_all(&raiz).unwrap();
        fs::write(raiz.join("Data.wolf"), b"x").unwrap();
        let j = detectar(&raiz).unwrap();
        assert!(j.textos().unwrap_err().contains("UberWolf"));
        let _ = fs::remove_dir_all(&raiz);
    }
}
