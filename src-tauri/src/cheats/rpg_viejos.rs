//! Partidas de RPG Maker 2000/2003 (SaveNN.lsd) y XP/VX/VX Ace (SaveNN.rxdata/.rvdata/.rvdata2):
//! leer y cambiar dinero, nivel, vida, magia, atributos, objetos, habilidades, variables e
//! interruptores sin tocar nada más del archivo.
//! Lo usan el PC (cheats/mod.rs) y la app del celular (android/rex-movil, trucos.rs).
//! - 2000/2003: formato LCF (trozos «número, largo, datos»), ids de liblcf (MIT).
//! - XP/VX/Ace: Marshal de Ruby (marshal.rs). No lleva largos por fuera, así que cambiar un
//!   número es reemplazar sus bytes.
//! Firmado: CAZU

#[path = "marshal.rs"]
mod marshal;

use marshal::{Arbol, Nodo, Tramo};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::Path;

pub const ORO_MAX: i64 = 9_999_999;

pub fn es_partida(n: &str) -> bool {
    let b = n.to_ascii_lowercase();
    b.starts_with("save") && [".lsd", ".rxdata", ".rvdata", ".rvdata2"].iter().any(|e| b.ends_with(e))
}

const VAR_MAX: f64 = 99_999_999.0;

/// Un dato que se puede cambiar. La clave es la misma que usa facil.rs para MV/MZ
/// (oro, niv:, hp:, mp:, obj:, hab:, var:, int:), así las pantallas los pintan igual.
struct Dato {
    seccion: usize,
    clave: String,
    nombre: String,
    valor: f64,
    min: f64,
    max: f64,
    sitio: Sitio,
}

/// Dónde está el dato en la partida.
#[derive(Clone, Copy)]
enum Sitio {
    Lsd,
    Numero(usize),
    /// Actor (para poner también la experiencia de ese nivel).
    Nivel(usize),
    Bolsa(usize, i64),
    Habilidad(usize, i64),
    /// Lista @data de variables o interruptores, y posición.
    Lista(usize, usize),
}

const SECCIONES: [(&str, &str); 8] = [
    ("💰 Dinero y grupo", "El dinero y, de cada personaje, su nivel, vida y magia. Si pones más de su máximo, el juego lo baja al máximo."),
    ("🎒 Objetos", "Cuántos tienes de cada uno. Con 0 no lo tienes: pon 1 o más para dártelo."),
    ("⚔ Armas", "Cuántas tienes de cada una (sin contar las que llevan puestas)."),
    ("🛡 Armaduras", "Cuántas tienes de cada una (sin contar las que llevan puestas)."),
    ("💪 Atributos extra", "Puntos que se suman a los normales de cada personaje."),
    ("✨ Habilidades", "1 = la sabe, 0 = no."),
    ("🔢 Variables del juego", "Números que usa la historia. Cambia solo los que entiendas por su nombre."),
    ("🔘 Interruptores", "Cosas que ya pasaron (1) o no (0). Cambiarlos puede romper la historia."),
];

fn dato(seccion: usize, clave: String, nombre: String, valor: f64, (min, max): (f64, f64), sitio: Sitio) -> Dato {
    Dato { seccion, clave, nombre, valor, min: min.min(valor), max: max.max(valor), sitio }
}

fn llamado(n: Option<&String>, si_no: String) -> String {
    n.filter(|n| !n.trim().is_empty()).cloned().unwrap_or(si_no)
}

/// Ficha con la misma forma que los perfiles del PC: { secciones: [{ titulo, campos: [...] }] }.
pub fn ficha(b: &[u8], juego: &Path) -> Result<Value, String> {
    let datos = if b.starts_with(CAB_LSD) { datos_lsd(&Lsd::leer(b)?, &Nombres::leer(juego))? } else { Ruby::leer(b, juego)?.datos() };
    let secciones: Vec<Value> = SECCIONES
        .iter()
        .enumerate()
        .filter_map(|(i, (titulo, explica))| {
            let campos: Vec<Value> = datos
                .iter()
                .filter(|d| d.seccion == i)
                .map(|d| json!({ "clave": d.clave, "nombre": d.nombre, "valor": d.valor, "min": d.min, "max": d.max, "entero": d.valor.fract() == 0.0 }))
                .collect();
            (!campos.is_empty()).then(|| json!({ "titulo": titulo, "explica": explica, "campos": campos }))
        })
        .collect();
    if secciones.is_empty() {
        return Err("No encontré nada que cambiar en esta partida (el juego la guarda a su manera).".into());
    }
    Ok(json!({ "secciones": secciones }))
}

/// Lo pedido que de verdad cambia algo, ya dentro de sus límites.
fn pedidos<'a>(datos: &'a [Dato], cambios: &HashMap<String, f64>) -> Vec<(&'a Dato, f64)> {
    datos
        .iter()
        .filter_map(|d| {
            let v = *cambios.get(&d.clave).filter(|v| v.is_finite())?;
            let v = if matches!(d.sitio, Sitio::Numero(_) | Sitio::Lista(..)) && d.valor.fract() != 0.0 { v } else { v.round() }.clamp(d.min, d.max);
            (v != d.valor).then_some((d, v))
        })
        .collect()
}

pub fn aplicar(b: &[u8], cambios: &HashMap<String, f64>, juego: &Path) -> Result<(Vec<u8>, Vec<String>), String> {
    let lsd = b.starts_with(CAB_LSD);
    let (nuevo, pedido, despues) = if lsd {
        let (mut g, n) = (Lsd::leer(b)?, Nombres::leer(juego));
        let datos = datos_lsd(&g, &n)?;
        let p = pedidos(&datos, cambios);
        for (d, v) in &p {
            g.poner(&d.clave, *v as i64)?;
        }
        let nuevo = g.escribir(b);
        let despues = datos_lsd(&Lsd::leer(&nuevo)?, &n)?;
        (nuevo, p.iter().map(|(d, v)| (d.clave.clone(), d.nombre.clone(), d.valor, *v)).collect::<Vec<_>>(), despues)
    } else {
        let r = Ruby::leer(b, juego)?;
        let datos = r.datos();
        let p = pedidos(&datos, cambios);
        let nuevo = marshal::reemplazar(b, r.cambios(&p)?)?;
        let despues = Ruby { a: Arbol::leer(&nuevo)?, n: r.n }.datos();
        (nuevo, p.iter().map(|(d, v)| (d.clave.clone(), d.nombre.clone(), d.valor, *v)).collect(), despues)
    };
    if pedido.is_empty() {
        return Err("No hay cambios que guardar".into());
    }
    // Antes de entregar nada: lo pedido tiene que leerse igual en la partida nueva.
    let ahora: HashMap<&str, f64> = despues.iter().map(|d| (d.clave.as_str(), d.valor)).collect();
    if pedido.iter().any(|(k, _, _, v)| ahora.get(k.as_str()).map_or(*v != 0.0, |x| x != v)) {
        return Err("La comprobación final falló; no se tocó la partida".into());
    }
    Ok((nuevo, pedido.into_iter().map(|(_, n, antes, v)| format!("{n}: {antes} → {v}")).collect()))
}

/* ---------- XP, VX y VX Ace ---------- */

const ATRIBUTOS: [(&str, &str); 11] = [
    ("@maxhp_plus", "Vida máxima (HP)"), ("@maxsp_plus", "Magia máxima (SP)"), ("@maxmp_plus", "Magia máxima (MP)"), ("@str_plus", "Fuerza"), ("@dex_plus", "Destreza"),
    ("@agi_plus", "Agilidad"), ("@int_plus", "Inteligencia"), ("@atk_plus", "Ataque"), ("@def_plus", "Defensa"), ("@spi_plus", "Espíritu"), ("@luk_plus", "Suerte"),
];
/// @param_plus de VX Ace, en su orden.
const ATRIBUTOS_ACE: [&str; 8] = ["Vida máxima (HP)", "Magia máxima (MP)", "Ataque", "Defensa", "Ataque mágico", "Defensa mágica", "Agilidad", "Suerte"];

#[derive(Default)]
struct NombresRuby {
    actores: Vec<String>,
    /// Objetos, armas y armaduras.
    bolsas: [Vec<String>; 3],
    habilidades: Vec<String>,
    variables: Vec<String>,
    interruptores: Vec<String>,
    /// Curva de experiencia de cada clase (solo VX Ace).
    curvas: Vec<Option<[f64; 4]>>,
}

fn textos(a: &Arbol, lista: usize) -> Vec<String> {
    a.lista(lista).unwrap_or(&[]).iter().map(|n| if let Nodo::Txt(t) = &a.nodos[*n] { texto(t) } else { String::new() }).collect()
}

impl NombresRuby {
    fn leer(juego: &Path, ext: &str) -> Self {
        let de = |archivo: &str| -> Vec<String> {
            let Some(a) = marshal::datos(juego, archivo, ext) else { return vec![] };
            let v = a.lista(a.raices[0]).unwrap_or(&[]);
            v.iter().map(|o| if let Some(Nodo::Txt(t)) = a.campo(*o, "@name").map(|n| &a.nodos[n]) { texto(t) } else { String::new() }).collect()
        };
        let mut n = Self { actores: de("Actors"), bolsas: [de("Items"), de("Weapons"), de("Armors")], habilidades: de("Skills"), ..Default::default() };
        if let Some(a) = marshal::datos(juego, "System", ext) {
            let lista = |c| a.campo(a.raices[0], c).map(|l| textos(&a, l)).unwrap_or_default();
            (n.variables, n.interruptores) = (lista("@variables"), lista("@switches"));
        }
        if let Some(a) = marshal::datos(juego, "Classes", ext) {
            let num = |k: &usize| match a.nodos[*k] {
                Nodo::Ent(v) => Some(v as f64),
                Nodo::Dec(v) => Some(v),
                _ => None,
            };
            let curva = |o: &usize| a.lista(a.campo(*o, "@exp_params")?)?.iter().map(num).collect::<Option<Vec<f64>>>()?.try_into().ok().filter(|c: &[f64; 4]| c[3] != 0.0);
            n.curvas = a.lista(a.raices[0]).unwrap_or(&[]).iter().map(curva).collect();
        }
        n
    }
}

struct Ruby {
    a: Arbol,
    n: NombresRuby,
}

impl Ruby {
    fn leer(b: &[u8], juego: &Path) -> Result<Self, String> {
        let a = Arbol::leer(b)?;
        // Cada motor guarda la magia y los atributos con otro nombre: dice cuál es sin mirar el archivo.
        let tiene = |c: &str| a.objetos("Game_Actor").any(|o| a.campo(o, c).is_some());
        let ext = if tiene("@param_plus") { "rvdata2" } else if tiene("@sp") { "rxdata" } else { "rvdata" };
        Ok(Self { n: NombresRuby::leer(juego, ext), a })
    }
    fn valor(&self, n: usize) -> Option<f64> {
        match self.a.nodos[n] {
            Nodo::Ent(v) => Some(v as f64),
            Nodo::Dec(v) if v.is_finite() => Some(v),
            _ => None,
        }
    }
    /// Número escrito dentro del propio objeto (no un enlace a otro sitio).
    fn numero(&self, obj: usize, campo: &str) -> Option<(usize, f64)> {
        let n = self.a.campo(obj, campo)?;
        Some((n, self.valor(n).filter(|_| self.a.dentro(n, obj))?))
    }
    /// (nodo de la experiencia, la que toca a ese nivel).
    fn experiencia(&self, actor: usize, nivel: i64) -> Option<(usize, i64)> {
        let a = &self.a;
        let e = a.campo(actor, "@exp")?;
        if let Nodo::Mapa(_, pares, _) = &a.nodos[e] {
            let clase = a.entero(a.campo(actor, "@class_id")?)?;
            let nodo = pares.iter().find(|p| a.entero(p.0) == Some(clase))?.1;
            a.entero(nodo)?;
            let [basis, extra, x, y] = (*self.n.curvas.get(usize::try_from(clase).ok()?)?)?;
            let n = nivel as f64;
            return Some((nodo, (basis * (n - 1.0).powf(0.9 + x / 250.0) * n * (n + 1.0) / (6.0 + n * n / 50.0 / y) + (n - 1.0) * extra).round() as i64));
        }
        a.entero(e)?;
        let lista = a.lista(a.campo(actor, "@exp_list")?)?;
        Some((e, a.entero(*lista.get(nivel as usize)?)?))
    }

    fn datos(&self) -> Vec<Dato> {
        let (a, n) = (&self.a, &self.n);
        let mut v = vec![];
        let uno = |clase: &str| a.objetos(clase).next();
        // Algunos juegos cambian el nombre de la clase: vale el objeto que lleve el dinero.
        let grupo = uno("Game_Party").or_else(|| (0..a.nodos.len()).find(|o| a.campo(*o, "@gold").is_some()));
        if let Some((k, oro)) = grupo.and_then(|g| self.numero(g, "@gold")) {
            v.push(dato(0, "oro".into(), "Dinero".into(), oro, (0.0, ORO_MAX as f64), Sitio::Numero(k)));
        }
        // Personajes: posición = id del actor.
        let actores: Vec<(usize, usize)> = uno("Game_Actors")
            .and_then(|g| a.lista(a.campo(g, "@data")?))
            .unwrap_or(&[])
            .iter()
            .enumerate()
            .filter(|(_, o)| matches!(a.nodos[**o], Nodo::Obj(..)))
            .map(|(i, o)| (i, *o))
            .collect();
        for &(id, o) in &actores {
            let suyo = a.campo(o, "@name").and_then(|k| if let Nodo::Txt(t) = &a.nodos[k] { Some(texto(t)) } else { None });
            let quien = llamado(suyo.as_ref().or(n.actores.get(id)), format!("Personaje {id}"));
            if let Some((_, nivel)) = self.numero(o, "@level").filter(|x| self.experiencia(o, x.1 as i64).is_some()) {
                v.push(dato(0, format!("niv:{id}"), format!("{quien} › Nivel"), nivel, (1.0, 99.0), Sitio::Nivel(o)));
            }
            for (campo, k, t, min) in [("@hp", "hp", "Vida (HP)", 1.0), ("@mp", "mp", "Magia (MP)", 0.0), ("@sp", "mp", "Magia (SP)", 0.0), ("@tp", "tp", "Energía (TP)", 0.0)] {
                if let Some((nodo, x)) = self.numero(o, campo) {
                    v.push(dato(0, format!("{k}:{id}"), format!("{quien} › {t}"), x, (min, if k == "tp" { 100.0 } else { 9999.0 }), Sitio::Numero(nodo)));
                }
            }
            for (campo, t) in ATRIBUTOS {
                if let Some((nodo, x)) = self.numero(o, campo) {
                    v.push(dato(4, format!("atr:{id}:{campo}"), format!("{quien} › {t} extra"), x, (-9999.0, 9999.0), Sitio::Numero(nodo)));
                }
            }
            if let Some(l) = a.campo(o, "@param_plus").filter(|l| a.dentro(*l, o)) {
                for (i, (nodo, t)) in a.lista(l).unwrap_or(&[]).iter().zip(ATRIBUTOS_ACE).enumerate() {
                    if let Some(x) = self.valor(*nodo).filter(|_| a.dentro(*nodo, l)) {
                        v.push(dato(4, format!("atr:{id}:{i}"), format!("{quien} › {t} extra"), x, (-9999.0, 9999.0), Sitio::Numero(*nodo)));
                    }
                }
            }
            if let Some(l) = a.campo(o, "@skills").filter(|l| a.dentro(*l, o)) {
                if let Some(sabe) = a.lista(l).and_then(|x| x.iter().map(|k| a.entero(*k)).collect::<Option<Vec<_>>>()) {
                    for (h, nombre) in n.habilidades.iter().enumerate().filter(|x| !x.1.trim().is_empty()) {
                        v.push(dato(5, format!("hab:{id}:{h}"), format!("{quien} › {nombre}"), sabe.contains(&(h as i64)) as u8 as f64, (0.0, 1.0), Sitio::Habilidad(l, h as i64)));
                    }
                }
            }
        }
        for (i, (campo, tipo, t)) in [("@items", "objeto", "Objeto"), ("@weapons", "arma", "Arma"), ("@armors", "armadura", "Armadura")].into_iter().enumerate() {
            let Some(bolsa) = grupo.and_then(|g| a.campo(g, campo).filter(|b| a.dentro(*b, g))) else { continue };
            let Nodo::Mapa(_, pares, _) = &a.nodos[bolsa] else { continue };
            // Solo si es «número de objeto → cuántos»; si el juego lo guarda de otra forma, no se toca.
            let Some(tiene) = pares.iter().map(|(k, c)| Some((a.entero(*k)?, a.entero(*c)?))).collect::<Option<HashMap<i64, i64>>>() else { continue };
            let mut ids: Vec<i64> = tiene.keys().copied().chain(n.bolsas[i].iter().enumerate().skip(1).filter(|x| !x.1.trim().is_empty()).map(|x| x.0 as i64)).collect();
            ids.sort_unstable();
            ids.dedup();
            for id in ids {
                let nombre = llamado(usize::try_from(id).ok().and_then(|k| n.bolsas[i].get(k)), format!("{t} {id}"));
                v.push(dato(1 + i, format!("obj:{tipo}:{id}"), nombre, tiene.get(&id).copied().unwrap_or(0) as f64, (0.0, 99.0), Sitio::Bolsa(bolsa, id)));
            }
        }
        for (s, clase, k, t, nombres) in [(6, "Game_Variables", "var", "Variable", &n.variables), (7, "Game_Switches", "int", "Interruptor", &n.interruptores)] {
            let Some(l) = uno(clase).and_then(|g| a.campo(g, "@data").filter(|l| a.dentro(*l, g))) else { continue };
            let Some(datos) = a.lista(l) else { continue };
            for id in 1..datos.len().max(nombres.len()) {
                let x = match datos.get(id) {
                    None => 0.0,
                    Some(e) if !a.dentro(*e, l) => continue,
                    Some(e) => match (&a.nodos[*e], k) {
                        (Nodo::Nada, _) => 0.0,
                        (Nodo::Si(x), "int") => *x as u8 as f64,
                        (Nodo::Ent(_) | Nodo::Dec(_), "var") => match self.valor(*e) {
                            Some(x) => x,
                            None => continue,
                        },
                        _ => continue,
                    },
                };
                let nombre = nombres.get(id).filter(|n| !n.trim().is_empty());
                if nombre.is_some() || x != 0.0 {
                    let rango = if k == "int" { (0.0, 1.0) } else { (-VAR_MAX, VAR_MAX) };
                    v.push(dato(s, format!("{k}:{id}"), llamado(nombre, format!("{t} {id}")), x, rango, Sitio::Lista(l, id)));
                }
            }
        }
        v
    }

    /// Qué bytes hay que reemplazar para lo pedido.
    fn cambios(&self, pedido: &[(&Dato, f64)]) -> Result<Vec<(Tramo, Vec<u8>)>, String> {
        let a = &self.a;
        let mut r: Vec<(Tramo, Vec<u8>)> = vec![];
        let numero = |n: usize, v: f64| (a.tramos[n], if matches!(a.nodos[n], Nodo::Dec(_)) { marshal::decimal(v) } else { marshal::entero(v) });
        // Lo que cambia la cuenta de una lista o bolsa se junta: la cuenta se escribe una sola vez.
        let mut bolsas: HashMap<usize, Vec<(i64, i64)>> = HashMap::new();
        let mut habilidades: HashMap<usize, Vec<(i64, bool)>> = HashMap::new();
        let mut alargar: HashMap<usize, HashMap<usize, Vec<u8>>> = HashMap::new();
        for (d, v) in pedido {
            match d.sitio {
                Sitio::Lsd => return Err("Cambio no válido".into()),
                Sitio::Numero(n) => r.push(numero(n, *v)),
                Sitio::Nivel(o) => {
                    let (exp, cuanta) = self.experiencia(o, *v as i64).ok_or("Ese nivel no existe en este juego")?;
                    r.push(numero(a.campo(o, "@level").ok_or("Sin nivel")?, *v));
                    r.push(numero(exp, cuanta as f64));
                }
                Sitio::Bolsa(b, id) => bolsas.entry(b).or_default().push((id, *v as i64)),
                Sitio::Habilidad(l, h) => habilidades.entry(l).or_default().push((h, *v != 0.0)),
                Sitio::Lista(l, id) => {
                    let bytes = if d.clave.starts_with("int:") { vec![if *v != 0.0 { b'T' } else { b'F' }] } else { marshal::entero(*v) };
                    match a.lista(l).and_then(|x| x.get(id)) {
                        Some(n) if d.clave.starts_with("var:") && matches!(a.nodos[*n], Nodo::Dec(_)) => r.push(numero(*n, *v)),
                        Some(n) => r.push((a.tramos[*n], bytes)),
                        None => {
                            alargar.entry(l).or_default().insert(id, bytes);
                        }
                    }
                }
            }
        }
        for (b, cs) in bolsas {
            let Nodo::Mapa(cuenta, pares, fin) = &a.nodos[b] else { continue };
            let (mut n, mut nuevos) = (pares.len() as i64, vec![]);
            for (id, v) in cs {
                match pares.iter().find(|p| a.entero(p.0) == Some(id)) {
                    // Con 0 se quita: VX Ace enseña en el menú los que siguen en la bolsa.
                    Some((k, c)) if v == 0 => {
                        n -= 1;
                        r.push(((a.tramos[*k].0, a.tramos[*c].1), vec![]));
                    }
                    Some((_, c)) => r.push(numero(*c, v as f64)),
                    None => {
                        n += 1;
                        nuevos.extend(marshal::entero(id as f64));
                        nuevos.extend(marshal::entero(v as f64));
                    }
                }
            }
            r.push((*cuenta, marshal::largo(n)));
            r.push(((*fin, *fin), nuevos));
        }
        for (l, cs) in habilidades {
            let mut ids: Vec<i64> = a.lista(l).unwrap_or(&[]).iter().filter_map(|n| a.entero(*n)).collect();
            for (h, sabe) in cs {
                ids.retain(|x| *x != h);
                if sabe {
                    ids.push(h);
                }
            }
            ids.sort_unstable();
            let Nodo::Lista(cuenta, _) = &a.nodos[l] else { continue };
            let mut b = marshal::largo(ids.len() as i64);
            ids.iter().for_each(|x| b.extend(marshal::entero(*x as f64)));
            r.push(((cuenta.0, a.tramos[l].1), b));
        }
        for (l, cs) in alargar {
            let Nodo::Lista(cuenta, v) = &a.nodos[l] else { continue };
            let hasta = cs.keys().max().map_or(0, |m| m + 1);
            let fin = a.tramos[l].1;
            r.push((*cuenta, marshal::largo(hasta as i64)));
            r.push(((fin, fin), (v.len()..hasta).flat_map(|i| cs.get(&i).cloned().unwrap_or(vec![b'0'])).collect()));
        }
        Ok(r)
    }
}

/* ---------- LCF (2000/2003) ---------- */

const CAB_LSD: &[u8] = b"\x0bLcfSaveData";
const CAB_LDB: &[u8] = b"\x0bLcfDataBase";
const ACTORES: u32 = 0x6C;
const INVENTARIO: u32 = 0x6D;
const ORO: u32 = 0x15;
const OBJ_IDS: u32 = 0x0C;
const OBJ_CUANTOS: u32 = 0x0D;
const VIDA: u32 = 0x47;
const MAGIA: u32 = 0x48;
const NIVEL: u32 = 0x1F;
const EXPERIENCIA: u32 = 0x20;
const SISTEMA: u32 = 0x65;
/// (trozo con la cuenta, trozo con los datos)
const INTERRUPTORES: (u32, u32) = (0x1F, 0x20);
const VARIABLES: (u32, u32) = (0x21, 0x22);
/// Clave, trozo del personaje, nombre, mínimo y máximo.
const DE_ACTOR: [(&str, u32, &str, f64, f64); 4] = [
    ("niv", NIVEL, "Nivel", 1.0, 50.0),
    ("hp", VIDA, "Vida (HP)", 1.0, 9999.0),
    ("mp", MAGIA, "Magia (MP)", 0.0, 9999.0),
    ("exp", EXPERIENCIA, "Experiencia", 0.0, 9_999_999.0),
];
const ATRIBUTOS_LSD: [(u32, &str); 6] = [(0x21, "Vida máxima (HP)"), (0x22, "Magia máxima (MP)"), (0x29, "Ataque"), (0x2A, "Defensa"), (0x2B, "Espíritu"), (0x2C, "Agilidad")];

type Trozos = Vec<(u32, Vec<u8>)>;

fn ber(mut n: u32) -> Vec<u8> {
    let mut v = vec![(n & 0x7f) as u8];
    n >>= 7;
    while n > 0 {
        v.push((n & 0x7f) as u8 | 0x80);
        n >>= 7;
    }
    v.reverse();
    v
}

fn leer_ber(b: &[u8], i: &mut usize) -> Result<u32, String> {
    let mut n = 0u32;
    for _ in 0..5 {
        let c = *b.get(*i).ok_or("La partida está cortada")?;
        *i += 1;
        n = (n << 7) | (c & 0x7f) as u32;
        if c & 0x80 == 0 {
            return Ok(n);
        }
    }
    Err("La partida tiene un número que no entiendo".into())
}

/// Trozos hasta el 0 final (o hasta que se acaba, en la raíz).
fn trozos(b: &[u8], i: &mut usize) -> Result<Trozos, String> {
    let mut v = vec![];
    while *i < b.len() {
        let id = leer_ber(b, i)?;
        if id == 0 {
            break;
        }
        let n = leer_ber(b, i)? as usize;
        let f = i.checked_add(n).ok_or("La partida está cortada")?;
        v.push((id, b.get(*i..f).ok_or("La partida está cortada")?.to_vec()));
        *i = f;
    }
    Ok(v)
}

fn escribir(t: &Trozos, fin: bool) -> Vec<u8> {
    let mut v = vec![];
    for (id, d) in t {
        v.extend(ber(*id));
        v.extend(ber(d.len() as u32));
        v.extend(d);
    }
    if fin {
        v.push(0);
    }
    v
}

fn poner_trozo(t: &mut Trozos, id: u32, d: Vec<u8>) {
    match t.iter_mut().find(|x| x.0 == id) {
        Some(x) => x.1 = d,
        None => {
            let i = t.iter().position(|x| x.0 > id).unwrap_or(t.len());
            t.insert(i, (id, d));
        }
    }
}

fn entero_de(t: &Trozos, id: u32) -> Option<i64> {
    let d = &t.iter().find(|x| x.0 == id)?.1;
    leer_ber(d, &mut 0).ok().map(|v| v as i32 as i64)
}

fn lista_de(b: &[u8]) -> Result<Vec<(u32, Trozos)>, String> {
    let mut i = 0;
    let n = leer_ber(b, &mut i)?;
    (0..n).map(|_| Ok((leer_ber(b, &mut i)?, trozos(b, &mut i)?))).collect()
}

struct Lsd(Trozos);
impl Lsd {
    fn leer(b: &[u8]) -> Result<Self, String> {
        let mut i = CAB_LSD.len();
        let t = trozos(b, &mut i)?;
        if !t.iter().any(|x| x.0 == INVENTARIO) {
            return Err("La partida no trae inventario: no la toco".into());
        }
        Ok(Self(t))
    }
    fn escribir(&self, original: &[u8]) -> Vec<u8> {
        let mut v = CAB_LSD.to_vec();
        // El 0 del final solo si el original lo traía.
        let sin = escribir(&self.0, false);
        let mut i = CAB_LSD.len();
        let largo: usize = trozos(original, &mut i).map(|t| escribir(&t, false).len()).unwrap_or(0);
        v.extend(sin);
        v.extend(original.get(CAB_LSD.len() + largo..).unwrap_or(&[]));
        v
    }
    fn parte(&self, id: u32) -> Result<Trozos, String> {
        trozos(self.0.iter().find(|x| x.0 == id).map(|x| &x.1[..]).unwrap_or(&[]), &mut 0)
    }
    fn poner_parte(&mut self, id: u32, t: Trozos) {
        poner_trozo(&mut self.0, id, escribir(&t, true));
    }
    fn oro(&self) -> i64 {
        self.parte(INVENTARIO).ok().and_then(|t| entero_de(&t, ORO)).unwrap_or(0)
    }
    fn actores(&self) -> Result<Vec<(u32, Trozos)>, String> {
        self.0.iter().find(|x| x.0 == ACTORES).map(|x| lista_de(&x.1)).unwrap_or(Ok(vec![]))
    }
    fn objetos(&self) -> Result<Vec<(u32, u8)>, String> {
        let inv = self.parte(INVENTARIO)?;
        let de = |id| inv.iter().find(|x| x.0 == id).map(|x| x.1.clone()).unwrap_or_default();
        Ok(de(OBJ_IDS).chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]]) as u32).zip(de(OBJ_CUANTOS)).collect())
    }
}

impl Lsd {
    /// Cambia un dato por su clave (las de `datos_lsd`).
    fn poner(&mut self, clave: &str, v: i64) -> Result<(), String> {
        let malo = || "Cambio no válido".to_string();
        let mut p = clave.split(':');
        let (que, a, b) = (p.next().unwrap_or(""), p.next().and_then(|x| x.parse::<u32>().ok()), p.next());
        match (que, a) {
            ("oro", _) => {
                let mut inv = self.parte(INVENTARIO)?;
                poner_trozo(&mut inv, ORO, ber(v as u32));
                self.poner_parte(INVENTARIO, inv);
            }
            ("var" | "int", Some(id)) => {
                let mut s = self.parte(SISTEMA)?;
                let (cuenta, trozo, tam) = if que == "var" { (VARIABLES.0, VARIABLES.1, 4) } else { (INTERRUPTORES.0, INTERRUPTORES.1, 1) };
                let mut d = s.iter().find(|x| x.0 == trozo).map(|x| x.1.clone()).unwrap_or_default();
                let i = (id as usize).checked_sub(1).ok_or_else(malo)? * tam;
                if d.len() < i + tam {
                    d.resize(i + tam, 0);
                }
                d[i..i + tam].copy_from_slice(&(v as i32).to_le_bytes()[..tam]);
                poner_trozo(&mut s, cuenta, ber((d.len() / tam) as u32));
                poner_trozo(&mut s, trozo, d);
                self.poner_parte(SISTEMA, s);
            }
            ("obj", Some(id)) => {
                let i = self.objetos()?.iter().position(|x| x.0 == id).ok_or_else(malo)?;
                let mut inv = self.parte(INVENTARIO)?;
                *inv.iter_mut().find(|x| x.0 == OBJ_CUANTOS).and_then(|x| x.1.get_mut(i)).ok_or_else(malo)? = v as u8;
                self.poner_parte(INVENTARIO, inv);
            }
            (_, Some(id)) => {
                let trozo = DE_ACTOR.iter().find(|x| x.0 == que).map(|x| x.1).or_else(|| b?.parse().ok()).ok_or_else(malo)?;
                let mut act = self.actores()?;
                let suyo = act.iter_mut().find(|x| x.0 == id).ok_or_else(malo)?;
                poner_trozo(&mut suyo.1, trozo, ber(v as i32 as u32));
                let mut o = ber(act.len() as u32);
                for (id, a) in act {
                    o.extend(ber(id));
                    o.extend(escribir(&a, true));
                }
                poner_trozo(&mut self.0, ACTORES, o);
            }
            _ => return Err(malo()),
        }
        Ok(())
    }
}

fn datos_lsd(g: &Lsd, n: &Nombres) -> Result<Vec<Dato>, String> {
    let mut v = vec![dato(0, "oro".into(), "Dinero".into(), g.oro() as f64, (0.0, ORO_MAX as f64), Sitio::Lsd)];
    for (id, a) in g.actores()? {
        let quien = llamado(n.actores.get(&id), format!("Personaje {id}"));
        for (k, trozo, t, min, max) in DE_ACTOR {
            if let Some(x) = entero_de(&a, trozo).filter(|x| *x >= 0) {
                v.push(dato(0, format!("{k}:{id}"), format!("{quien} › {t}"), x as f64, (min, max), Sitio::Lsd));
            }
        }
        for (trozo, t) in ATRIBUTOS_LSD {
            if let Some(x) = entero_de(&a, trozo) {
                v.push(dato(4, format!("atr:{id}:{trozo}"), format!("{quien} › {t} extra"), x as f64, (-999.0, 9999.0), Sitio::Lsd));
            }
        }
    }
    for (id, k) in g.objetos()? {
        v.push(dato(1, format!("obj:{id}"), llamado(n.objetos.get(&id), format!("Objeto {id}")), k as f64, (0.0, 99.0), Sitio::Lsd));
    }
    let s = g.parte(SISTEMA)?;
    let de = |id: u32| s.iter().find(|x| x.0 == id).map(|x| &x.1[..]).unwrap_or(&[]);
    let mut lista = |seccion, k: &str, t: &str, valores: Vec<i32>, nombres: &HashMap<u32, String>, rango: (f64, f64)| {
        let hasta = nombres.keys().copied().max().unwrap_or(0).max(valores.len() as u32).min(99_999);
        for id in 1..=hasta {
            let x = valores.get(id as usize - 1).copied().unwrap_or(0);
            if x != 0 || nombres.contains_key(&id) {
                v.push(dato(seccion, format!("{k}:{id}"), llamado(nombres.get(&id), format!("{t} {id}")), x as f64, rango, Sitio::Lsd));
            }
        }
    };
    lista(6, "var", "Variable", de(VARIABLES.1).chunks_exact(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect(), &n.variables, (-9_999_999.0, 9_999_999.0));
    lista(7, "int", "Interruptor", de(INTERRUPTORES.1).iter().map(|x| (*x != 0) as i32).collect(), &n.interruptores, (0.0, 1.0));
    Ok(v)
}

#[derive(Default)]
struct Nombres {
    actores: HashMap<u32, String>,
    objetos: HashMap<u32, String>,
    interruptores: HashMap<u32, String>,
    variables: HashMap<u32, String>,
}
impl Nombres {
    fn leer(juego: &Path) -> Self {
        let dentro = || -> Option<Self> {
            let p = std::fs::read_dir(juego).ok()?.flatten().find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case("rpg_rt.ldb"))?.path();
            let b = std::fs::read(p).ok()?;
            let t = b.starts_with(CAB_LDB).then(|| trozos(&b, &mut CAB_LDB.len().clone()).ok()).flatten()?;
            let de = |id: u32| -> HashMap<u32, String> {
                t.iter()
                    .find(|x| x.0 == id)
                    .and_then(|x| lista_de(&x.1).ok())
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|(i, c)| Some((i, texto(&c.into_iter().find(|x| x.0 == 1)?.1))).filter(|x| !x.1.trim().is_empty()))
                    .collect()
            };
            Some(Self { actores: de(0x0B), objetos: de(0x0D), interruptores: de(0x17), variables: de(0x18) })
        };
        dentro().unwrap_or_default()
    }
}

/// Los juegos 2000/2003 guardan en la página de códigos de su país.
fn texto(b: &[u8]) -> String {
    if let Ok(t) = std::str::from_utf8(b) {
        return t.to_string();
    }
    let (t, _, malo) = encoding_rs::SHIFT_JIS.decode(b);
    // Un nombre occidental leído como japonés sale con katakana de media anchura.
    if malo || t.chars().any(|c| ('\u{ff61}'..='\u{ff9f}').contains(&c)) {
        encoding_rs::WINDOWS_1252.decode(b).0.into_owned()
    } else {
        t.into_owned()
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Partida y datos hechos con Ruby de verdad (pruebas_rgss/crear.rb).
    const ACE: &[u8] = include_bytes!("pruebas_rgss/Save01.rvdata2");
    /// Vale desde el PC y desde la app del celular, que incluye este mismo archivo.
    fn juego_ace() -> std::path::PathBuf {
        Path::new(file!()).parent().unwrap().join("pruebas_rgss")
    }

    fn valores(b: &[u8], juego: &Path) -> HashMap<String, (String, f64)> {
        let f = ficha(b, juego).unwrap();
        f["secciones"].as_array().unwrap().iter().flat_map(|s| s["campos"].as_array().unwrap()).map(|c| (c["clave"].as_str().unwrap().to_string(), (c["nombre"].as_str().unwrap().to_string(), c["valor"].as_f64().unwrap()))).collect()
    }

    #[test]
    fn ace_lee_y_cambia_todo() {
        for carpeta in ["", "empaquetado"] {
            let juego = juego_ace().join(carpeta);
            let v = valores(ACE, &juego);
            let es = |k: &str, n: &str, x: f64| assert_eq!(v.get(k), Some(&(n.to_string(), x)), "{k} {carpeta}");
            es("oro", "Dinero", 1234.0);
            es("niv:1", "Érica › Nivel", 5.0);
            es("obj:objeto:1", "Poción", 3.0);
            es("obj:objeto:2", "Éter", 0.0);
            es("var:2", "Afecto de Ana", 2.5);
            es("var:6", "Karma", 0.0);
            es("int:1", "Puerta abierta", 1.0);
            es("hab:1:2", "Érica › Hielo", 0.0);
            es("atr:1:2", "Érica › Ataque extra", 0.0);
            let pido: HashMap<String, f64> = [
                ("oro", 999_999.0), ("niv:1", 20.0), ("hp:1", 5000.0), ("tp:1", 100.0), ("obj:objeto:1", 0.0), ("obj:objeto:2", 99.0), ("obj:arma:1", 7.0), ("hab:1:2", 1.0), ("hab:1:1", 0.0),
                ("atr:1:2", 300.0), ("var:1", -5000.0), ("var:2", 7.0), ("var:6", 12.0), ("int:1", 0.0), ("int:2", 1.0), ("int:4", 1.0),
            ].map(|(k, v)| (k.to_string(), v)).into();
            let (n, h) = aplicar(ACE, &pido, &juego).unwrap();
            assert_eq!(h.len(), pido.len(), "{h:?}");
            let w = valores(&n, &juego);
            for (k, x) in &pido {
                assert_eq!(w[k].1, *x, "{k}");
            }
            for (k, x) in v.iter().filter(|x| !pido.contains_key(x.0)) {
                assert_eq!(&w[k], x);
            }
            if let Ok(s) = std::env::var("REX_SALIDA_ACE") {
                std::fs::write(s, &n).unwrap();
            }
        }
    }

    #[test]
    fn ace_cortada_no_rompe() {
        for i in 0..ACE.len() {
            let _ = ficha(&ACE[..i], Path::new("no existe"));
            let mut b = ACE.to_vec();
            b[i] ^= 0x55;
            let _ = ficha(&b, Path::new("no existe"));
        }
    }

    #[test]
    fn xp_usa_su_lista_de_experiencia() {
        let xp = include_bytes!("pruebas_rgss/Save1.rxdata");
        let nada = Path::new("no existe");
        let (n, _) = aplicar(xp, &HashMap::from([("niv:1".into(), 3.0), ("mp:1".into(), 77.0), ("oro".into(), 5.0)]), nada).unwrap();
        let r = Ruby::leer(&n, nada).unwrap();
        let o = r.a.objetos("Game_Actor").next().unwrap();
        assert_eq!(r.numero(o, "@exp").unwrap().1, 300.0);
        assert_eq!(valores(&n, nada)["mp:1"].1, 77.0);
    }

    #[test]
    fn numeros_de_ruby() {
        for (v, b) in [(0i64, vec![0u8]), (122, vec![127]), (123, vec![1, 123]), (-123, vec![128]), (-124, vec![255, 132]), (-256, vec![255, 0]), (-257, vec![254, 255, 254]), (70_000, vec![3, 112, 17, 1])] {
            assert_eq!(marshal::largo(v), b, "{v}");
        }
    }

    #[test]
    fn lsd_cambia_solo_lo_pedido() {
        let inv: Trozos = vec![(1, vec![1]), (2, vec![1, 0]), (OBJ_IDS, vec![5, 0, 44, 1]), (OBJ_CUANTOS, vec![3, 1]), (0x2A, ber(900))];
        let act: Trozos = vec![(1, b"Alex".to_vec()), (VIDA, ber(40)), (MAGIA, ber(0))];
        let mut lista = ber(1);
        lista.extend(ber(1));
        lista.extend(escribir(&act, true));
        let raiz: Trozos = vec![(0x64, vec![9, 9, 0]), (0x65, vec![0]), (ACTORES, lista), (INVENTARIO, escribir(&inv, true)), (0x6F, vec![7; 200])];
        for cola in [&b""[..], b"\0"] {
            let mut b = CAB_LSD.to_vec();
            b.extend(escribir(&raiz, false));
            b.extend(cola);
            let (n, h) = aplicar(&b, &HashMap::from([("oro".into(), 5000.0), ("hp:1".into(), 999.0), ("obj:300".into(), 99.0)]), Path::new("")).unwrap();
            assert_eq!(h.len(), 3);
            let g = Lsd::leer(&n).unwrap();
            assert_eq!(g.oro(), 5000);
            assert_eq!(g.objetos().unwrap(), [(5, 3), (300, 99)]);
            assert_eq!(entero_de(&g.actores().unwrap()[0].1, VIDA), Some(999));
            // Volver a los valores de antes deja el archivo igual (salvo el dinero, que no estaba).
            let (m, _) = aplicar(&n, &HashMap::from([("oro".into(), 0.0), ("hp:1".into(), 40.0), ("obj:300".into(), 1.0)]), Path::new("")).unwrap();
            assert_eq!(m.len(), b.len() + 3);
            assert_eq!(m.ends_with(b"\0"), b.ends_with(b"\0"));
            // Variables e interruptores que aún no existían: la lista crece.
            let mut g = Lsd::leer(&b).unwrap();
            g.poner("var:3", -8).unwrap();
            g.poner("int:2", 1).unwrap();
            let d = datos_lsd(&Lsd::leer(&g.escribir(&b)).unwrap(), &Nombres::default()).unwrap();
            let de = |k: &str| d.iter().find(|x| x.clave == k).map(|x| x.valor);
            assert_eq!((de("var:3"), de("int:2"), de("oro")), (Some(-8.0), Some(1.0), Some(0.0)));
        }
    }
}
