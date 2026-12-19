//! Wolf RPG Editor (ウディタ): mensajes (código 101) y opciones (código 102) de los mapas
//! (Data/MapData/*.mps) y de los eventos comunes (Data/BasicData/CommonEvent.dat).
//! Necesita la carpeta Data/ desempacada: si el juego solo trae Data.wolf, se avisa.
//! Formato tomado de wolftrans (Elizagamedev) y wolfrpg-map-parser 0.6 (MIT, solo lectura);
//! aquí se escribe a mano: solo se cambian las cadenas de esos dos comandos y el resto del
//! archivo se copia tal cual, byte a byte. Si un archivo no se entiende entero, no se toca.
//! Respaldo: <juego>/REX_original/wolf/ (siempre se traduce desde ahí).
//! CAZU

use std::fs;
use std::path::{Path, PathBuf};

use encoding_rs::SHIFT_JIS;

pub const CARPETA_RESPALDO: &str = "REX_original";
const SUB: &str = "wolf";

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
    /// Texto de un mensaje (101): se reparte al ancho del cuadro.
    mensaje: bool,
}

struct Lector<'a> {
    b: &'a [u8],
    p: usize,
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
        Ok(Hueco { ini, fin: self.p, mensaje: false })
    }
    /// Lista de comandos de evento; guarda los textos de 101 y 102.
    fn comandos(&mut self, huecos: &mut Vec<Hueco>) -> R<()> {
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
            self.saltar((argc as usize - 1) * 4)?;
            let _sangria = self.byte()?;
            let nc = self.byte()?;
            for i in 0..nc {
                let h = self.cadena()?;
                if (cid == 101 && i == 0) || cid == 102 {
                    huecos.push(Hueco { mensaje: cid == 101, ..h });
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

/// Textos de un .mps.
fn huecos_mapa(b: &[u8]) -> R<Vec<Hueco>> {
    let mut l = Lector { b, p: 0 };
    l.esperar(FIRMA_MAPA).map_err(|_| "no es un mapa de Wolf (o está cifrado)".to_string())?;
    l.saltar(5)?;
    l.cadena()?;
    let _tileset = l.int()?;
    let (an, al) = (l.int()? as usize, l.int()? as usize);
    let _eventos = l.int()?;
    l.saltar(an.checked_mul(al).and_then(|x| x.checked_mul(12)).ok_or("mapa enorme")?)?;
    let mut v = Vec::new();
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
                            l.comandos(&mut v)?;
                            l.esperar(&[3, 0, 0, 0])?;
                            l.saltar(3)?;
                            l.esperar(&[0x7A])?;
                        }
                        0x70 => break,
                        x => return Err(format!("página rara ({x:#x}) en el byte {}", l.p)),
                    }
                }
            }
            0x66 => return Ok(v),
            x => return Err(format!("evento raro ({x:#x}) en el byte {}", l.p)),
        }
    }
}

/// Cabecera + nombre + comandos de un evento común que empieza en `p`.
fn evento_comun(b: &[u8], p: usize, v: &mut Vec<Hueco>) -> R<usize> {
    let mut l = Lector { b, p };
    l.esperar(&[0x8E])?;
    l.saltar(4 + 1 + 4 + 4 + 1 + 1)?;
    l.cadena()?;
    l.comandos(v)?;
    Ok(l.p)
}

/// Textos de CommonEvent.dat. Solo se leen las listas de comandos: cada evento se busca por
/// su marca 0x8E + número, y vale solo si sus comandos se leen enteros.
fn huecos_comunes(b: &[u8]) -> R<Vec<Hueco>> {
    if b.first() != Some(&0) {
        return Err("CommonEvent.dat está cifrado".into());
    }
    let mut l = Lector { b, p: 0 };
    l.esperar(FIRMA_COMUNES).map_err(|_| "no es un CommonEvent.dat de Wolf".to_string())?;
    l.saltar(1)?;
    let n = l.int()?;
    let mut v = Vec::new();
    let mut p = l.p;
    for id in 0..n {
        let marca = [&[0x8E][..], &id.to_le_bytes()].concat();
        let mut hallado = None;
        let mut q = p;
        while let Some(i) = b[q..].windows(5).position(|w| w == marca.as_slice()) {
            let mut tmp = Vec::new();
            if let Ok(fin) = evento_comun(b, q + i, &mut tmp) {
                v.extend(tmp);
                hallado = Some(fin);
                break;
            }
            q += i + 1;
        }
        p = hallado.ok_or(format!("no encontré el evento común {id}"))?;
    }
    Ok(v)
}

/// Todos los archivos con textos (rutas relativas a la raíz del juego).
fn archivos(raiz: &Path) -> Vec<PathBuf> {
    let mut v = Vec::new();
    let ce = Path::new("Data/BasicData/CommonEvent.dat");
    if raiz.join(ce).is_file() {
        v.push(ce.to_path_buf());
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

fn huecos(rel: &Path, b: &[u8]) -> R<Vec<Hueco>> {
    if rel.extension().is_some_and(|e| e.eq_ignore_ascii_case("dat")) {
        huecos_comunes(b)
    } else {
        huecos_mapa(b)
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

/// Resultado de leer un archivo: textos y huecos (o por qué no se pudo).
fn textos_de(b: &[u8], rel: &Path) -> R<(Vec<(Hueco, String)>, bool)> {
    let hs = huecos(rel, b)?;
    let utf8 = es_utf8(b, &hs);
    Ok((hs.into_iter().map(|h| (h, leer(b, h, utf8))).collect(), utf8))
}

impl Juego {
    fn data_suelta(&self) -> R<()> {
        if archivos(&self.raiz).is_empty() {
            return Err("Este juego de Wolf RPG trae sus datos empacados (Data.wolf). REX necesita la carpeta Data/ suelta: desempácala con una herramienta como UberWolf o WolfDec, deja la carpeta Data/ junto al .exe, aparta Data.wolf y vuelve a elegir el juego.".into());
        }
        Ok(())
    }

    fn respaldo(&self) -> PathBuf {
        self.raiz.join(CARPETA_RESPALDO).join(SUB)
    }

    pub fn tiene_respaldo(&self) -> bool {
        self.respaldo().is_dir()
    }

    /// Lee el original (del respaldo si existe).
    fn original(&self, rel: &Path) -> R<Vec<u8>> {
        let r = self.respaldo().join(rel);
        let p = if r.is_file() { r } else { self.raiz.join(rel) };
        fs::read(&p).map_err(|e| format!("No pude leer {}: {e}", p.display()))
    }

    /// Textos del juego en orden (con repetidos). Los archivos que no se entienden se saltan.
    pub fn textos(&self) -> R<Vec<String>> {
        self.data_suelta()?;
        let mut v = Vec::new();
        let mut malos = Vec::new();
        for rel in archivos(&self.raiz) {
            let b = self.original(&rel)?;
            match textos_de(&b, &rel) {
                Ok((t, _)) => v.extend(t.into_iter().map(|(_, s)| s).filter(|s| traducible(s))),
                Err(e) => malos.push(format!("{}: {e}", rel.display())),
            }
        }
        if !malos.is_empty() {
            super::consola(format!("Wolf RPG: no pude leer {} archivo(s), se dejan igual. {}", malos.len(), malos.join(" · ")));
        }
        Ok(v)
    }

    /// Escribe las traducciones. Devuelve (textos escritos, textos que no cupieron).
    pub fn aplicar(&self, buscar: &dyn Fn(&str) -> Option<String>) -> R<(usize, usize)> {
        self.data_suelta()?;
        let (mut hechos, mut no_caben) = (0, 0);
        for rel in archivos(&self.raiz) {
            let b = self.original(&rel)?;
            let Ok((ts, utf8)) = textos_de(&b, &rel) else { continue };
            let mut out = Vec::with_capacity(b.len() + b.len() / 4);
            let mut p = 0;
            let mut cambio = false;
            for (h, t) in ts {
                if !traducible(&t) {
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
        if !r.is_dir() {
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
        copiar(&r, &self.raiz)?;
        let _ = fs::remove_dir_all(&r);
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
        v.extend(4u32.to_le_bytes());
        cmd(v, 101, &[], &[msj]);
        cmd(v, 102, &[2], &[b"Yes", b"No"]);
        cmd(v, 122, &[1, 2], &[b"save01.dat"]);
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

    #[test]
    fn lee_mapa_y_comunes() {
        let m = mapa();
        let (t, utf8) = textos_de(&m, Path::new("Data/MapData/a.mps")).unwrap();
        assert!(!utf8);
        let s: Vec<_> = t.into_iter().map(|x| x.1).collect();
        assert_eq!(s, ["こんにちは\n元気？", "Yes", "No"]);
        let c = comunes();
        let (t, utf8) = textos_de(&c, Path::new("Data/BasicData/CommonEvent.dat")).unwrap();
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
        let j = detectar(&raiz).unwrap();
        assert_eq!(j.textos().unwrap().len(), 6);
        let tr = |t: &str| match t {
            "こんにちは\n元気？" => Some("Hola\n¿Qué tal estás?".to_string()),
            "Yes" => Some("Sí".to_string()),
            "Hola, ¿qué tal?" => Some("Hello, how are you?".to_string()),
            _ => None,
        };
        let (n, malos) = j.aplicar(&tr).unwrap();
        assert_eq!((n, malos), (4, 0));
        let b = fs::read(raiz.join("Data/MapData/a.mps")).unwrap();
        let (t, _) = textos_de(&b, Path::new("a.mps")).unwrap();
        assert_eq!(t[0].1, "Hola\nQue tal estas?"); // Shift-JIS: sin tildes ni ¿
        assert!(b.windows(4).any(|w| w == b"\r\nQu"));
        let b = fs::read(raiz.join("Data/BasicData/CommonEvent.dat")).unwrap();
        assert!(b.ends_with(&[0x8F, 0xAA, 0xBB, 0x91]));
        // Aplicar otra vez parte del original (no traduce lo ya traducido).
        j.aplicar(&tr).unwrap();
        j.deshacer().unwrap();
        assert_eq!(fs::read(raiz.join("Data/MapData/a.mps")).unwrap(), mapa());
        assert_eq!(fs::read(raiz.join("Data/BasicData/CommonEvent.dat")).unwrap(), comunes());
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
