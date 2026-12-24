//! Partidas de Ren'Py (6.99 a 8.x): leer y cambiar los números y los sí/no de la historia.
//! Un .save es un zip; dentro, «log» es un pickle de Python: (variables, historial). REX no
//! ejecuta nada de ese pickle: lo recorre apuntando dónde está cada número y cambia solo sus
//! bytes. El historial también guarda el valor anterior de cada variable, y al cargar Ren'Py
//! retrocede un paso: si no se cambia ahí también, el juego vuelve al número de antes.
//! Autor: CAZU.

use super::perfiles::{Campo, Ficha, Seccion};
use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};

const MAX: u64 = 300 << 20;
const TOPE: f64 = 999_999_999.0;
const POR_SECCION: usize = 3000;

/// Carpeta de partidas si es un juego Ren'Py (vale la del juego o su «game»).
pub fn carpeta(juego: &Path) -> Option<PathBuf> {
    let s = [juego.join("game").join("saves"), juego.join("saves")].into_iter().find(|p| p.is_dir())?;
    let raiz = s.parent()?.parent()?;
    let guion = |d: &Path| std::fs::read_dir(d).ok().is_some_and(|d| d.flatten().any(|e| {
        let n = e.file_name().to_string_lossy().to_lowercase();
        n.ends_with(".rpyc") || n.ends_with(".rpy") || n.ends_with(".rpa")
    }));
    (raiz.join("renpy").is_dir() || guion(s.parent()?)).then_some(s)
}

pub fn es_partida(n: &str) -> bool {
    n.ends_with(".save") && !n.starts_with("_reload")
}

/// «1-3-LT1.save» → «Página 1, hueco 3».
pub fn titulo(n: &str) -> String {
    let base = n.trim_end_matches(".save");
    let base = base.rsplit_once("-LT").map_or(base, |x| x.0);
    match base.split_once('-') {
        Some(("auto", k)) => format!("Autoguardado {k}"),
        Some(("quick", k)) => format!("Guardado rápido {k}"),
        Some((p, k)) if p.parse::<u32>().is_ok() => format!("Página {p}, hueco {k}"),
        _ => base.to_string(),
    }
}

/* ---------- recorrer el pickle ---------- */

type Tramo = (usize, usize);

#[derive(Debug, Clone)]
enum Nodo {
    Nada,
    Si(bool),
    Ent(i64),
    Dec(f64),
    Txt(String),
    Clase(String),
    /// Lista, tupla o conjunto.
    Lista(Vec<usize>),
    Mapa(Vec<(usize, usize)>),
    /// Clase, campos, y lo que lleve dentro si también es lista o diccionario.
    Obj(String, Vec<(usize, usize)>, Vec<usize>, Vec<(usize, usize)>),
    Otro,
}

#[derive(Default)]
struct Pickle {
    nodos: Vec<Nodo>,
    tramos: Vec<Tramo>,
    /// Python 3 moderno parte el pickle en marcos con su largo delante: (dónde está el largo, dónde acaba).
    marcos: Vec<Tramo>,
    raiz: usize,
}

const CORTADA: &str = "La partida está cortada o dañada: no la toco";

impl Pickle {
    fn leer(b: &[u8]) -> Result<Self, String> {
        let mut p = Self::default();
        let mut pila: Vec<usize> = vec![];
        let mut marcas: Vec<usize> = vec![];
        let mut memo: HashMap<u32, usize> = HashMap::new();
        let mut i = 0usize;
        let trozo = |i: &mut usize, n: usize| -> Result<&[u8], String> {
            let f = i.checked_add(n).ok_or(CORTADA)?;
            let d = b.get(*i..f).ok_or(CORTADA)?;
            *i = f;
            Ok(d)
        };
        let num = |i: &mut usize, n: usize| -> Result<u64, String> { Ok(trozo(i, n)?.iter().rev().fold(0u64, |a, x| a << 8 | *x as u64)) };
        let linea = |i: &mut usize| -> Result<String, String> {
            let n = b[(*i).min(b.len())..].iter().position(|c| *c == b'\n').ok_or(CORTADA)?;
            let t = String::from_utf8_lossy(trozo(i, n)?).into_owned();
            *i += 1;
            Ok(t)
        };
        let largo = |d: &[u8]| -> Nodo {
            // Entero largo de Python: más de 8 bytes no cabe y se deja como está.
            if d.len() > 8 {
                return Nodo::Otro;
            }
            let ini = if d.last().is_some_and(|x| x & 0x80 != 0) { -1i64 } else { 0 };
            Nodo::Ent(d.iter().rev().fold(ini, |a, x| a << 8 | *x as i64))
        };
        loop {
            let ini = i;
            let op = trozo(&mut i, 1)?[0];
            macro_rules! saca {
                () => {
                    pila.pop().filter(|_| marcas.last().is_none_or(|m| pila.len() >= *m)).ok_or(CORTADA)?
                };
            }
            macro_rules! marca {
                () => {{
                    let m = marcas.pop().filter(|m| *m <= pila.len()).ok_or(CORTADA)?;
                    pila.split_off(m)
                }};
            }
            let nuevo = match op {
                b'.' => {
                    p.raiz = saca!();
                    return Ok(p);
                }
                0x80 => {
                    trozo(&mut i, 1)?;
                    continue;
                }
                0x95 => {
                    let n = num(&mut i, 8)? as usize;
                    p.marcos.push((ini + 1, i.checked_add(n).filter(|f| *f <= b.len()).ok_or(CORTADA)?));
                    continue;
                }
                b'(' => {
                    marcas.push(pila.len());
                    continue;
                }
                b'0' => {
                    saca!();
                    continue;
                }
                b'1' => {
                    drop(marca!());
                    continue;
                }
                b'2' => {
                    let k = *pila.last().ok_or(CORTADA)?;
                    pila.push(k);
                    continue;
                }
                // Apuntar en la memoria y traer de ella.
                b'q' | b'r' | b'p' | 0x94 => {
                    let k = match op {
                        b'q' => num(&mut i, 1)? as u32,
                        b'r' => num(&mut i, 4)? as u32,
                        b'p' => linea(&mut i)?.trim().parse().map_err(|_| CORTADA)?,
                        _ => memo.len() as u32,
                    };
                    memo.insert(k, *pila.last().ok_or(CORTADA)?);
                    continue;
                }
                b'h' | b'j' | b'g' => {
                    let k = match op {
                        b'h' => num(&mut i, 1)? as u32,
                        b'j' => num(&mut i, 4)? as u32,
                        _ => linea(&mut i)?.trim().parse().map_err(|_| CORTADA)?,
                    };
                    pila.push(*memo.get(&k).ok_or(CORTADA)?);
                    continue;
                }
                // Meter cosas en el objeto que está debajo.
                b'a' | b'e' | b's' | b'u' | 0x90 => {
                    let v = match op {
                        b'a' => vec![saca!()],
                        b's' => {
                            let v = saca!();
                            vec![saca!(), v]
                        }
                        _ => marca!(),
                    };
                    let donde = *pila.last().ok_or(CORTADA)?;
                    let pares = || v.chunks_exact(2).map(|c| (c[0], c[1]));
                    match (&mut p.nodos[donde], op) {
                        (Nodo::Lista(l), b'a' | b'e' | 0x90) | (Nodo::Obj(_, _, l, _), b'a' | b'e' | 0x90) => l.extend(v),
                        (Nodo::Mapa(m), b's' | b'u') | (Nodo::Obj(_, _, _, m), b's' | b'u') => m.extend(pares()),
                        _ => {}
                    }
                    continue;
                }
                b'b' => {
                    let estado = saca!();
                    let donde = *pila.last().ok_or(CORTADA)?;
                    // El estado puede ser (campos, campos con __slots__).
                    let partes = if let Nodo::Lista(l) = &p.nodos[estado] { l.clone() } else { vec![estado] };
                    let nuevos: Vec<_> = partes.iter().filter_map(|k| if let Nodo::Mapa(m) = &p.nodos[*k] { Some(m.clone()) } else { None }).flatten().collect();
                    if let Nodo::Obj(_, c, ..) = &mut p.nodos[donde] {
                        c.extend(nuevos);
                    }
                    continue;
                }
                b'N' => Nodo::Nada,
                0x88 => Nodo::Si(true),
                0x89 => Nodo::Si(false),
                b'K' => Nodo::Ent(num(&mut i, 1)? as i64),
                b'M' => Nodo::Ent(num(&mut i, 2)? as i64),
                b'J' => Nodo::Ent(num(&mut i, 4)? as u32 as i32 as i64),
                0x8a => {
                    let n = num(&mut i, 1)? as usize;
                    largo(trozo(&mut i, n)?)
                }
                0x8b => {
                    let n = num(&mut i, 4)? as usize;
                    largo(trozo(&mut i, n)?)
                }
                b'I' | b'L' => match linea(&mut i)?.trim().trim_end_matches('L') {
                    "00" => Nodo::Si(false),
                    "01" => Nodo::Si(true),
                    t => t.parse().map_or(Nodo::Otro, Nodo::Ent),
                },
                b'G' => Nodo::Dec(f64::from_be_bytes(trozo(&mut i, 8)?.try_into().unwrap())),
                b'F' => linea(&mut i)?.trim().parse().map_or(Nodo::Otro, Nodo::Dec),
                b'S' | b'V' => Nodo::Txt(linea(&mut i)?.trim_matches(['\'', '"']).to_string()),
                b'U' | b'T' | b'X' | 0x8c | 0x8d | b'C' | b'B' | 0x8e | 0x96 => {
                    let n = num(&mut i, match op { b'U' | 0x8c | b'C' => 1, 0x8d | 0x8e | 0x96 => 8, _ => 4 })? as usize;
                    Nodo::Txt(String::from_utf8_lossy(trozo(&mut i, n)?).into_owned())
                }
                b')' | b']' | 0x8f => Nodo::Lista(vec![]),
                b'}' => Nodo::Mapa(vec![]),
                b't' | b'l' | 0x91 => Nodo::Lista(marca!()),
                0x85..=0x87 => {
                    let mut v = vec![];
                    for _ in 0..op - 0x84 {
                        v.insert(0, saca!());
                    }
                    Nodo::Lista(v)
                }
                b'd' => Nodo::Mapa(marca!().chunks_exact(2).map(|c| (c[0], c[1])).collect()),
                b'c' => Nodo::Clase(format!("{}.{}", linea(&mut i)?, linea(&mut i)?)),
                0x93 => {
                    let (n, m) = (saca!(), saca!());
                    match (&p.nodos[m], &p.nodos[n]) {
                        (Nodo::Txt(m), Nodo::Txt(n)) => Nodo::Clase(format!("{m}.{n}")),
                        _ => Nodo::Otro,
                    }
                }
                b'R' | 0x81 | 0x92 => {
                    if op == 0x92 {
                        saca!();
                    }
                    let (args, clase) = (saca!(), saca!());
                    let nombre = |k: usize| if let Nodo::Clase(c) = &p.nodos[k] { Some(c.clone()) } else { None };
                    // copyreg._reconstructor(clase, base, estado): el nombre bueno es el primer dato.
                    let dentro = if let Nodo::Lista(l) = &p.nodos[args] { l.first().and_then(|k| nombre(*k)) } else { None };
                    let suyo = nombre(clase).unwrap_or_default();
                    Nodo::Obj(if suyo.ends_with("_reconstructor") { dentro.unwrap_or(suyo) } else { suyo }, vec![], vec![], vec![])
                }
                b'i' => {
                    let c = format!("{}.{}", linea(&mut i)?, linea(&mut i)?);
                    drop(marca!());
                    Nodo::Obj(c, vec![], vec![], vec![])
                }
                b'o' => {
                    drop(marca!());
                    Nodo::Otro
                }
                b'P' => {
                    linea(&mut i)?;
                    Nodo::Otro
                }
                b'Q' => {
                    saca!();
                    Nodo::Otro
                }
                0x82..=0x84 => {
                    num(&mut i, [1, 2, 4][op as usize - 0x82])?;
                    Nodo::Otro
                }
                0x97 | 0x98 => Nodo::Otro,
                _ => return Err("La partida usa algo de Python que REX no conoce: no la toco".into()),
            };
            pila.push(p.nodos.len());
            p.nodos.push(nuevo);
            p.tramos.push((ini, i));
        }
    }

    fn texto(&self, n: usize) -> Option<String> {
        match &self.nodos[n] {
            Nodo::Txt(t) => Some(t.clone()),
            Nodo::Ent(v) => Some(v.to_string()),
            _ => None,
        }
    }
    fn campo(&self, n: usize, nombre: &str) -> Option<usize> {
        let (Nodo::Obj(_, pares, ..) | Nodo::Mapa(pares)) = &self.nodos[n] else { return None };
        pares.iter().rev().find(|(k, _)| matches!(&self.nodos[*k], Nodo::Txt(t) if t == nombre)).map(|x| x.1)
    }
    fn elementos(&self, n: usize) -> &[usize] {
        match &self.nodos[n] {
            Nodo::Lista(l) | Nodo::Obj(_, _, l, _) => l,
            _ => &[],
        }
    }

    /// Bytes nuevos para un número o sí/no, en la forma que entienden Python 2 y 3.
    fn escribir(&self, n: usize, v: f64) -> Vec<u8> {
        match self.nodos[n] {
            Nodo::Si(_) => vec![if v != 0.0 { 0x88 } else { 0x89 }],
            Nodo::Dec(_) => [&b"G"[..], &v.to_be_bytes()].concat(),
            _ => {
                let v = v.round() as i64;
                match v {
                    0..=0xFF => vec![b'K', v as u8],
                    0x100..=0xFFFF => vec![b'M', v as u8, (v >> 8) as u8],
                    _ => match i32::try_from(v) {
                        Ok(v) => [&b"J"[..], &v.to_le_bytes()].concat(),
                        Err(_) => [&[0x8a, 8][..], &v.to_le_bytes()].concat(),
                    },
                }
            }
        }
    }

    fn reemplazar(&self, b: &[u8], cambios: &HashMap<usize, f64>) -> Vec<u8> {
        let mut c: Vec<(Tramo, Vec<u8>)> = cambios.iter().map(|(n, v)| (self.tramos[*n], self.escribir(*n, *v))).collect();
        for &(sitio, fin) in &self.marcos {
            let crece: i64 = c.iter().filter(|x| x.0 .0 >= sitio + 8 && x.0 .1 <= fin).map(|x| x.1.len() as i64 - (x.0 .1 - x.0 .0) as i64).sum();
            c.push(((sitio, sitio + 8), ((fin - sitio - 8) as i64 + crece).to_le_bytes().to_vec()));
        }
        c.sort_by_key(|x| x.0);
        let (mut r, mut i) = (Vec::with_capacity(b.len() + 64), 0);
        for ((ini, fin), nuevo) in c {
            r.extend(&b[i..ini]);
            r.extend(nuevo);
            i = fin;
        }
        r.extend(&b[i..]);
        r
    }
}

/* ---------- qué se puede cambiar ---------- */

struct Dato {
    clave: String,
    nombre: String,
    valor: f64,
    nodo: usize,
    /// Variable de la historia, o campo del objeto que lo lleva: para buscarlo en el historial.
    dueno: Dueno,
}

#[derive(Clone)]
enum Dueno {
    Variable(String),
    Campo(usize, String),
    Ninguno,
}

/// Variables del propio Ren'Py, no de la historia.
const DEL_MOTOR: &[&str] = &[
    "suppress_overlay", "mouse_visible", "main_menu", "block_rollback", "nvl_list", "nvl_variant", "default_mouse", "adv", "nvl", "narrator", "name_only", "centered", "vcentered", "extend",
    "menu", "save_name", "bubble", "renpy", "config", "style", "library", "layout", "mr", "persistent", "audio", "gui", "build", "preferences", "define", "rng", "say", "skip_unseen",
];

struct Recorrido<'a> {
    p: &'a Pickle,
    vistos: HashSet<usize>,
    v: Vec<Dato>,
}

impl Recorrido<'_> {
    fn entrar(&mut self, n: usize, clave: &str, nombre: &str, dueno: Dueno, hondo: u32) {
        if self.v.len() > 50_000 {
            return;
        }
        let valor = match &self.p.nodos[n] {
            Nodo::Ent(v) => *v as f64,
            Nodo::Dec(v) if v.is_finite() => *v,
            Nodo::Si(v) => *v as u8 as f64,
            _ => return self.dentro(n, clave, nombre, hondo),
        };
        let tipo = if matches!(self.p.nodos[n], Nodo::Si(_)) { "int" } else { "var" };
        self.v.push(Dato { clave: format!("{tipo}:{clave}"), nombre: nombre.into(), valor, nodo: n, dueno });
    }
    fn dentro(&mut self, n: usize, clave: &str, nombre: &str, hondo: u32) {
        let (campos, lista, pares): (&[(usize, usize)], &[usize], &[(usize, usize)]) = match &self.p.nodos[n] {
            // Objetos de Ren'Py (pantallas, personajes que hablan…): solo sus listas y diccionarios.
            Nodo::Obj(c, ..) if c.starts_with("renpy.") && !c.contains("Revertable") => return,
            Nodo::Obj(_, c, l, m) => (c, l, m),
            Nodo::Lista(l) => (&[], l, &[]),
            Nodo::Mapa(m) => (&[], &[], m),
            _ => return,
        };
        if hondo >= 6 || !self.vistos.insert(n) {
            return;
        }
        for (k, v) in campos.iter().chain(pares) {
            let Some(t) = self.p.texto(*k).filter(|t| !t.starts_with('_')) else { continue };
            self.entrar(*v, &format!("{clave}/{t}"), &format!("{nombre} › {t}"), Dueno::Campo(n, t.clone()), hondo + 1);
        }
        for (i, v) in lista.iter().enumerate() {
            // «inventario › Poción › cantidad» se entiende mejor que «inventario › 3 › cantidad».
            let suyo = ["nombre", "name", "title", "id"].iter().find_map(|c| self.p.texto(self.p.campo(*v, c)?)).unwrap_or_else(|| (i + 1).to_string());
            self.entrar(*v, &format!("{clave}/{i}"), &format!("{nombre} › {suyo}"), Dueno::Ninguno, hondo + 1);
        }
    }
}

fn datos(p: &Pickle) -> Result<Vec<Dato>, String> {
    let raices = *p.elementos(p.raiz).first().ok_or("Esta partida de Ren'Py no tiene la forma que REX conoce")?;
    let (Nodo::Mapa(pares) | Nodo::Obj(_, _, _, pares)) = &p.nodos[raices] else {
        return Err("Esta partida de Ren'Py no tiene la forma que REX conoce".into());
    };
    let mut r = Recorrido { p, vistos: HashSet::new(), v: vec![] };
    for (k, v) in pares {
        let Some(todo) = p.texto(*k) else { continue };
        let Some(nombre) = todo.strip_prefix("store.").filter(|n| !n.split('.').any(|x| x.starts_with('_')) && !DEL_MOTOR.contains(&n.split('.').next().unwrap_or(""))) else { continue };
        r.entrar(*v, nombre, nombre, Dueno::Variable(nombre.into()), 0);
    }
    Ok(r.v)
}

/// Valores anteriores de lo pedido en el historial de retroceso.
fn en_historial(p: &Pickle, pedido: &[(&Dato, f64)]) -> HashMap<usize, f64> {
    let mut r = HashMap::new();
    let Some(pasos) = p.elementos(p.raiz).get(1).and_then(|l| p.campo(*l, "log")) else { return r };
    let sirve = |n: usize| matches!(p.nodos[n], Nodo::Ent(_) | Nodo::Dec(_) | Nodo::Si(_));
    // Objeto → sus campos pedidos, para no repetir la búsqueda en cada paso.
    let mut objetos: HashMap<usize, Vec<(&str, f64)>> = HashMap::new();
    let mut variables = vec![];
    for (d, v) in pedido {
        match &d.dueno {
            Dueno::Variable(n) => variables.push((n.rsplit_once('.').map_or(("store".to_string(), n.as_str()), |(a, b)| (format!("store.{a}"), b)), *v)),
            Dueno::Campo(o, c) => objetos.entry(*o).or_default().push((c, *v)),
            Dueno::Ninguno => {}
        }
    }
    for paso in p.elementos(pasos) {
        if let Some(almacenes) = p.campo(*paso, "stores") {
            for ((almacen, nombre), v) in &variables {
                if let Some(n) = p.campo(almacenes, almacen).and_then(|a| p.campo(a, nombre)).filter(|n| sirve(*n)) {
                    r.insert(n, *v);
                }
            }
        }
        for par in p.campo(*paso, "objects").map(|o| p.elementos(o)).unwrap_or(&[]) {
            let [o, antes, ..] = p.elementos(*par) else { continue };
            for (campo, v) in objetos.get(o).into_iter().flatten() {
                // Un objeto guarda sus campos; un diccionario, su lista de pares.
                let n = p.campo(*antes, campo).or_else(|| {
                    p.elementos(*antes).iter().find_map(|x| if let [k, v] = p.elementos(*x) { (p.texto(*k).as_deref() == Some(campo)).then_some(*v) } else { None })
                });
                if let Some(n) = n.filter(|n| sirve(*n)) {
                    r.insert(n, *v);
                }
            }
        }
    }
    r
}

/* ---------- zip ---------- */

fn sacar_log(b: &[u8]) -> Result<Vec<u8>, String> {
    let mal = |_| "Este archivo no es una partida de Ren'Py que REX sepa abrir".to_string();
    let mut z = zip::ZipArchive::new(Cursor::new(b)).map_err(mal)?;
    let f = z.by_name("log").map_err(mal)?;
    let mut v = vec![];
    f.take(MAX + 1).read_to_end(&mut v).map_err(|_| CORTADA)?;
    if v.len() as u64 > MAX { Err("La partida es demasiado grande".into()) } else { Ok(v) }
}

/// El mismo zip con otro «log»; lo demás (captura, nombre, firma) se copia sin tocar.
fn con_log(b: &[u8], log: &[u8]) -> Result<Vec<u8>, String> {
    let e = |e: zip::result::ZipError| e.to_string();
    let mut z = zip::ZipArchive::new(Cursor::new(b)).map_err(e)?;
    let mut w = zip::ZipWriter::new(Cursor::new(vec![]));
    for i in 0..z.len() {
        let f = z.by_index_raw(i).map_err(e)?;
        if f.name() == "log" {
            w.start_file("log", zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)).map_err(e)?;
            w.write_all(log).map_err(|e| e.to_string())?;
        } else {
            w.raw_copy_file(f).map_err(e)?;
        }
    }
    Ok(w.finish().map_err(e)?.into_inner())
}

/// Ren'Py 8.1 y posteriores firman la partida; al cambiarla, el juego pregunta antes de abrirla.
pub fn firmada(b: &[u8]) -> bool {
    zip::ZipArchive::new(Cursor::new(b)).ok().is_some_and(|mut z| z.by_name("signatures").is_ok_and(|f| f.size() > 0))
}

/* ---------- lo que usa mod.rs ---------- */

pub fn ficha(b: &[u8]) -> Result<Ficha, String> {
    let log = sacar_log(b)?;
    let datos = datos(&Pickle::leer(&log)?)?;
    if datos.is_empty() {
        return Err("En esta partida no hay números ni sí/no que se puedan cambiar.".into());
    }
    let mut s = [
        ("💗 Relaciones", "Afecto, confianza y otras relaciones con los personajes."),
        ("🔢 Números de la historia", "Solo salen los que ya cambiaron alguna vez en la partida. Cambia los que entiendas por su nombre."),
        ("🔘 Sí / no", "Cosas que ya pasaron (marcado) o no. Cambiarlas puede romper la historia."),
    ]
    .map(|(t, e)| Seccion { titulo: t.into(), explica: e.into(), campos: vec![] });
    for d in datos {
        let si_no = d.clave.starts_with("int:");
        let i = if si_no { 2 } else { !super::rpgmaker::es_relacion(&d.nombre) as usize };
        if s[i].campos.len() < POR_SECCION {
            let (min, max) = if si_no { (0.0, 1.0) } else { ((-TOPE).min(d.valor), TOPE.max(d.valor)) };
            s[i].campos.push(Campo { clave: d.clave, nombre: d.nombre, valor: d.valor, min, max, entero: d.valor.fract() == 0.0 });
        }
    }
    let s: Vec<Seccion> = s.into_iter().filter(|x| !x.campos.is_empty()).collect();
    Ok(Ficha { perfil: "Ren'Py".into(), secciones: super::unity::con_comunes(s) })
}

pub fn aplicar(b: &[u8], cambios: &HashMap<String, f64>) -> Result<(Vec<u8>, Vec<String>), String> {
    let log = sacar_log(b)?;
    let p = Pickle::leer(&log)?;
    let datos = datos(&p)?;
    let pedido: Vec<(&Dato, f64)> = datos
        .iter()
        .filter_map(|d| {
            let v = *cambios.get(&d.clave).filter(|v| v.is_finite())?;
            let v = match p.nodos[d.nodo] {
                Nodo::Si(_) => (v != 0.0) as u8 as f64,
                Nodo::Dec(_) => v,
                _ => v.round(),
            };
            (v != d.valor).then_some((d, v.clamp((-TOPE).min(d.valor), TOPE.max(d.valor))))
        })
        .collect();
    if pedido.is_empty() {
        return Err("No hay cambios que guardar".into());
    }
    let mut nodos = en_historial(&p, &pedido);
    nodos.extend(pedido.iter().map(|(d, v)| (d.nodo, *v)));
    let log = p.reemplazar(&log, &nodos);
    let nuevo = con_log(b, &log)?;
    // Antes de entregar nada: solo cambió lo pedido y todo lo demás se lee igual.
    let ahora = self::datos(&Pickle::leer(&sacar_log(&nuevo)?)?)?;
    let quiero: HashMap<&str, f64> = pedido.iter().map(|(d, v)| (d.clave.as_str(), *v)).collect();
    let bien = ahora.len() == datos.len() && ahora.iter().zip(&datos).all(|(a, d)| a.clave == d.clave && (a.valor == quiero.get(d.clave.as_str()).copied().unwrap_or(d.valor) || a.nodo == d.nodo && nodos.contains_key(&d.nodo)));
    if !bien {
        return Err("La comprobación final falló; no se tocó la partida".into());
    }
    Ok((nuevo, pedido.iter().map(|(d, v)| format!("{}: {} → {v}", d.nombre, d.valor)).collect()))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Partidas hechas por Ren'Py 7.4.11 (Python 2) y 8.1.3 (Python 3) con pruebas_renpy/script.rpy.
    const PARTIDAS: [&[u8]; 2] = [include_bytes!("pruebas_renpy/py2.save"), include_bytes!("pruebas_renpy/py3.save")];

    fn valores(b: &[u8]) -> HashMap<String, f64> {
        datos(&Pickle::leer(&sacar_log(b).unwrap()).unwrap()).unwrap().into_iter().map(|d| (d.clave, d.valor)).collect()
    }

    #[test]
    fn lee_y_cambia_partidas_de_verdad() {
        for (i, b) in PARTIDAS.into_iter().enumerate() {
            let v = valores(b);
            for (k, x) in [("var:money", 55.0), ("var:amor_ana", 3.5), ("int:conocido", 1.0), ("var:jugador/hp", 70.0), ("var:jugador/stats/suerte", 300.0), ("var:bolsa/pocion", 3.0), ("var:lista/0/precio", 70_000.0), ("var:grande", 1_099_511_627_776.0)] {
                assert_eq!(v.get(k), Some(&x), "{k} en {i}: {v:?}");
            }
            let f = ficha(b).unwrap();
            assert!(f.secciones[0].titulo.contains("Lo más común"));
            assert!(f.secciones.iter().any(|s| s.titulo.contains("Relaciones") && s.campos[0].nombre == "amor_ana"));
            let pido: HashMap<String, f64> = [("var:money", 999_999.0), ("var:amor_ana", 100.0), ("int:conocido", 0.0), ("var:jugador/hp", 9999.0), ("var:jugador/stats/suerte", 2.0), ("var:bolsa/pocion", 300.0), ("var:lista/0/precio", 1.0), ("var:grande", 7.0)].map(|(k, x)| (k.to_string(), x)).into();
            let (n, h) = aplicar(b, &pido).unwrap();
            assert_eq!(h.len(), pido.len());
            let w = valores(&n);
            assert_eq!(w.len(), v.len());
            for (k, x) in &v {
                assert_eq!(w[k], *pido.get(k).unwrap_or(x), "{k}");
            }
            if let Ok(d) = std::env::var("REX_SALIDA_RENPY") {
                std::fs::write(format!("{d}/{i}.save"), &n).unwrap();
            }
        }
    }

    #[test]
    fn cortada_o_danada_no_rompe() {
        for b in PARTIDAS {
            let log = sacar_log(b).unwrap();
            for i in (0..log.len()).step_by(7) {
                let _ = Pickle::leer(&log[..i]).and_then(|p| datos(&p));
                let mut m = log.clone();
                m[i] ^= 0x15;
                let _ = Pickle::leer(&m).and_then(|p| datos(&p));
            }
        }
        assert!(ficha(b"no es un zip").is_err());
    }

    #[test]
    fn marcos_de_python_moderno() {
        // pickle.dumps(({"store.oro": 5}, None), 4)
        let b = b"\x80\x04\x95\x15\x00\x00\x00\x00\x00\x00\x00}\x94\x8c\x09store.oro\x94K\x05sN\x86\x94.";
        let p = Pickle::leer(b).unwrap();
        let d = datos(&p).unwrap();
        let n = p.reemplazar(b, &HashMap::from([(d[0].nodo, 70_000.0)]));
        assert_eq!(n[3], 0x15 + 3);
        assert_eq!(datos(&Pickle::leer(&n).unwrap()).unwrap()[0].valor, 70_000.0);
    }

    #[test]
    fn titulos() {
        assert_eq!(titulo("1-3-LT1.save"), "Página 1, hueco 3");
        assert_eq!(titulo("auto-2-LT1.save"), "Autoguardado 2");
        assert_eq!(titulo("quick-1.save"), "Guardado rápido 1");
    }
}
