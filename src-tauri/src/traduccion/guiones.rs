//! Menús escritos en los guiones de RPG Maker XP, VX y VX Ace (Data/Scripts.r*data).
//! El archivo es Marshal 4.8 de Ruby: una lista de [número, nombre, guion comprimido].
//! Solo cambian el largo y los bytes del guion tocado; todo lo demás se copia igual.
//! Solo textos de sitios conocidos, y nunca los que algún guion compara. · CAZU

use super::literales::{self, Ficha};
use regex::Regex;
use std::collections::HashSet;
use std::io::{Read, Write};
use std::ops::Range;
use std::sync::LazyLock;

pub struct Guion {
    pub nombre: Vec<u8>,
    /// Dónde están el largo y los bytes del guion comprimido.
    sitio: Range<usize>,
    /// Dónde empiezan los bytes (después del largo).
    datos: usize,
}

struct Lector<'a> {
    b: &'a [u8],
    p: usize,
}

impl Lector<'_> {
    fn byte(&mut self) -> Option<u8> {
        let x = *self.b.get(self.p)?;
        self.p += 1;
        Some(x)
    }

    fn entero(&mut self) -> Option<i64> {
        let c = self.byte()? as i8 as i64;
        Some(match c {
            0 => 0,
            5..=127 => c - 5,
            -128..=-5 => c + 5,
            _ => {
                let mut x: i64 = if c > 0 { 0 } else { -1 };
                for i in 0..c.unsigned_abs() {
                    let b = self.byte()? as i64;
                    x = (x & !(0xff << (8 * i))) | (b << (8 * i));
                }
                x
            }
        })
    }

    /// Largo + bytes.
    fn trozo(&mut self) -> Option<Range<usize>> {
        let n = usize::try_from(self.entero()?).ok()?;
        let r = self.p..self.p.checked_add(n)?;
        if r.end > self.b.len() {
            return None;
        }
        self.p = r.end;
        Some(r)
    }

    fn simbolo(&mut self) -> Option<()> {
        match self.byte()? {
            b':' => self.trozo().map(|_| ()),
            b';' => self.entero().map(|_| ()),
            _ => None,
        }
    }

    /// Cadena, con o sin la marca de codificación: (sitio del largo+bytes, inicio de los bytes).
    fn cadena(&mut self) -> Option<(Range<usize>, usize)> {
        let mut c = self.byte()?;
        let con_marca = c == b'I';
        if con_marca {
            c = self.byte()?;
        }
        if c != b'"' {
            return None;
        }
        let ini = self.p;
        let datos = self.trozo()?;
        if con_marca {
            for _ in 0..self.entero()? {
                self.simbolo()?;
                match self.byte()? {
                    b'T' | b'F' => {}
                    b'"' => {
                        self.trozo()?;
                    }
                    _ => return None,
                }
            }
        }
        Some((ini..datos.end, datos.start))
    }
}

/// Los guiones del archivo. None: tiene algo que no se entiende.
pub fn leer(b: &[u8]) -> Option<Vec<Guion>> {
    let mut l = Lector { b, p: 0 };
    if !b.starts_with(&[4, 8, b'[']) {
        return None;
    }
    l.p = 3;
    let mut v = Vec::new();
    for _ in 0..l.entero()? {
        if l.byte()? != b'[' || l.entero()? != 3 || l.byte()? != b'i' {
            return None;
        }
        l.entero()?;
        let (n, ini) = l.cadena()?;
        let nombre = b[ini..n.end].to_vec();
        let (sitio, datos) = l.cadena()?;
        v.push(Guion { nombre, sitio, datos });
    }
    (l.p == b.len()).then_some(v)
}

fn codigo(b: &[u8], g: &Guion) -> Option<String> {
    let mut s = String::new();
    flate2::read::ZlibDecoder::new(&b[g.datos..g.sitio.end]).read_to_string(&mut s).ok()?;
    Some(s)
}

fn escribir_entero(v: &mut Vec<u8>, n: usize) {
    if n == 0 {
        v.push(0);
    } else if n < 123 {
        v.push(n as u8 + 5);
    } else {
        let b = (n as u32).to_le_bytes();
        let cuantos = 4 - (n as u32).leading_zeros() as usize / 8;
        v.push(cuantos as u8);
        v.extend_from_slice(&b[..cuantos]);
    }
}

/// Un texto traducible dentro de un guion.
struct Sitio {
    ini: usize,
    fin: usize,
    comilla: char,
    texto: String,
}

static MODULO_VOCAB: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?m)^([ \t]*)module[ \t]+Vocab\b").unwrap());

/// De dónde a dónde va `module Vocab` (hasta el `end` con su misma sangría).
fn vocab(codigo: &str) -> Option<Range<usize>> {
    let c = MODULO_VOCAB.captures(codigo)?;
    let ini = c.get(0)?.end();
    let fin = Regex::new(&format!(r"(?m)^{}end\b", regex::escape(&c[1]))).ok()?.find_at(codigo, ini)?;
    Some(ini..fin.start())
}

fn sitios(codigo: &str, f: &[Ficha]) -> Vec<Sitio> {
    let vocab = vocab(codigo);
    let es = |k: usize, s: &str| f.get(k).is_some_and(|x| x.es(s));
    // El paréntesis o corchete que sigue abierto antes de `k`.
    let abierto = |k: usize| {
        let mut hondo = 0;
        for i in (0..k).rev() {
            if es(i, ")") || es(i, "]") || es(i, "}") {
                hondo += 1;
            } else if es(i, "(") || es(i, "[") || es(i, "{") {
                if hondo == 0 {
                    return Some(i);
                }
                hondo -= 1;
            }
        }
        None
    };
    let mut v = Vec::new();
    for (i, x) in f.iter().enumerate() {
        let Ficha::Cadena { ini, fin, comilla, valor: Some(t) } = x else { continue };
        let antes = |n: usize, s: &str| i >= n && es(i - n, s);
        let termina = i + 1 == f.len() || es(i + 1, "\n") || es(i + 1, ";");
        // Constante de Vocab: `Nombre = "…"`.
        let constante = vocab.as_ref().is_some_and(|r| r.contains(ini))
            && antes(1, "=")
            && termina
            && i >= 2
            && matches!(&f[i - 2], Ficha::Id(n) if n.starts_with(|c: char| c.is_uppercase()));
        let comando = antes(1, "(") && antes(2, "add_command") && (es(i + 1, ",") || es(i + 1, ")"));
        // Último argumento de draw_text (o el penúltimo, si detrás solo va la alineación).
        let dibuja = antes(1, ",")
            && abierto(i).is_some_and(|p| p > 0 && es(p, "(") && es(p - 1, "draw_text"))
            && (es(i + 1, ")") || (es(i + 1, ",") && matches!(f.get(i + 2), Some(Ficha::Id(n)) if n.chars().all(|c| c.is_ascii_digit())) && es(i + 3, ")")));
        // Window_Command.new(ancho, ["…", …])
        let lista = (antes(1, "[") || antes(1, ",")) && (es(i + 1, ",") || es(i + 1, "]")) && {
            abierto(i).filter(|&c| es(c, "[") && c > 0 && es(c - 1, ",")).and_then(|c| abierto(c)).is_some_and(|p| {
                p >= 3 && es(p, "(") && es(p - 1, "new") && es(p - 2, ".") && es(p - 3, "Window_Command")
            })
        };
        if (constante || comando || dibuja || lista) && super::rpgmaker::traducible(t) {
            v.push(Sitio { ini: *ini, fin: *fin, comilla: *comilla, texto: t.clone() });
        }
    }
    v
}

/// Todos los guiones, con su código y sus textos ya filtrados.
fn analizar(b: &[u8]) -> Option<Vec<(Guion, String, Vec<Sitio>)>> {
    let mut comparados = HashSet::new();
    let mut v = Vec::new();
    for g in leer(b)? {
        // Un guion que no se entiende se deja como está, pero los demás sirven.
        let c = codigo(b, &g).unwrap_or_default();
        let s = match literales::fichas(&c, true) {
            Some(f) => {
                literales::comparados(&f, &mut comparados);
                sitios(&c, &f)
            }
            None => Vec::new(),
        };
        v.push((g, c, s));
    }
    for x in &mut v {
        x.2.retain(|s| !comparados.contains(&s.texto));
    }
    Some(v)
}

/// Textos de menús escritos en los guiones. None: no se entiende el archivo.
pub fn textos(b: &[u8]) -> Option<Vec<String>> {
    Some(analizar(b)?.into_iter().flat_map(|x| x.2.into_iter().map(|s| s.texto)).collect())
}

static FORMATOS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"%[-+ #0]*\d*(?:\.\d+)?[sdif]").unwrap());

/// Los `%s`, `%d`… en orden: si la traducción los cambia, el juego se cierra.
fn formatos(t: &str) -> Vec<&str> {
    FORMATOS.find_iter(t).map(|m| m.as_str()).collect()
}

/// El archivo con las traducciones puestas y cuántas. Err: no se debe escribir nada.
pub fn traducir(b: &[u8], buscar: &dyn Fn(&str) -> Option<String>) -> Result<(Vec<u8>, usize), String> {
    let guiones = analizar(b).ok_or("no entiendo cómo está guardado")?;
    let mut salida = Vec::with_capacity(b.len());
    let (mut copiado, mut puestos) = (0, 0);
    for (g, mut c, sitios) in guiones.into_iter() {
        let mut n = 0;
        // De derecha a izquierda, para que los de antes no se muevan.
        for s in sitios.into_iter().rev() {
            let Some(t) = buscar(&s.texto).filter(|t| *t != s.texto && formatos(t) == formatos(&s.texto)) else { continue };
            c.replace_range(s.ini..s.fin, &literales::escapar(&t, s.comilla, true));
            n += 1;
        }
        if n == 0 {
            continue;
        }
        puestos += n;
        let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        let z = z.write_all(c.as_bytes()).and_then(|_| z.finish()).map_err(|e| e.to_string())?;
        salida.extend_from_slice(&b[copiado..g.sitio.start]);
        escribir_entero(&mut salida, z.len());
        salida.extend_from_slice(&z);
        copiado = g.sitio.end;
    }
    salida.extend_from_slice(&b[copiado..]);
    // Se vuelve a leer: mismos guiones, con los mismos nombres.
    let nombres = |x: &[u8]| leer(x).map(|v| v.into_iter().map(|g| g.nombre).collect::<Vec<_>>());
    if nombres(&salida).is_none() || nombres(&salida) != nombres(b) {
        return Err("el archivo nuevo no quedaba igual por dentro".into());
    }
    Ok((salida, puestos))
}

#[cfg(test)]
pub(super) mod pruebas {
    use super::*;

    /// Un Scripts armado como el de Ruby. `marca`: con codificación (VX Ace) o sin ella (XP).
    pub fn armar(guiones: &[(&str, &str)], marca: bool) -> Vec<u8> {
        let mut v = vec![4, 8, b'['];
        escribir_entero(&mut v, guiones.len());
        let mut primera = true;
        for (i, (nombre, codigo)) in guiones.iter().enumerate() {
            v.extend([b'[', 8, b'i']);
            escribir_entero(&mut v, i + 1);
            let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
            z.write_all(codigo.as_bytes()).unwrap();
            let z = z.finish().unwrap();
            for datos in [nombre.as_bytes(), &z[..]] {
                if marca {
                    v.push(b'I');
                }
                v.push(b'"');
                escribir_entero(&mut v, datos.len());
                v.extend_from_slice(datos);
                if marca {
                    // Un atributo: E => true (el símbolo E se define la primera vez).
                    v.push(6);
                    v.extend_from_slice(if primera { &[b':', 6, b'E'] } else { &[b';', 0] });
                    v.push(b'T');
                    primera = false;
                }
            }
        }
        v
    }

    const VOCAB: &str = "module Vocab\n  Attack = \"Attack\"\n  Win = '%s wins!'\n  def self.x\n    1\n  end\n  Key = \"Guard\"\nend\nNO = \"Outside vocab\"\n";
    const MENU: &str = "class Menu\n  def make\n    add_command(\"New Game\", :new)\n    add_command(\"Secret\", :s)\n    draw_text(0, 0, w(1), 24, \"Play Time\", 2)\n    draw_text(r, \"Total #{n}\")\n    @w = Window_Command.new(160, [\"Yes please\", 'No thanks'])\n    p(\"Debug only\")\n    x = 1 if name == \"Secret\"\n    y = data[\"Guard\"]\n  end\nend\n";

    #[test]
    fn saca_y_escribe() {
        for marca in [false, true] {
            // Más de 255 bytes, para que el largo ocupe varios.
            let largo = format!("# {}\n", "abcdefghij ".repeat(3000).chars().enumerate().map(|(i, c)| if i % 7 == 3 { char::from(b'a' + (i % 23) as u8) } else { c }).collect::<String>());
            let b = armar(&[("Vocab", VOCAB), ("Menu", MENU), ("Big", &largo), ("Empty", "")], marca);
            let t = textos(&b).unwrap();
            assert_eq!(t, ["Attack", "%s wins!", "New Game", "Play Time", "Yes please", "No thanks"]);
            // Sin traducciones, ni un byte cambia.
            assert_eq!(traducir(&b, &|_| None).unwrap(), (b.clone(), 0));
            let (n, puestos) = traducir(&b, &|t| Some(if t == "%s wins!" { "¡gana!".into() } else { format!("ES \"{t}\" #{{x}}") })).unwrap();
            // Sin %s no se pone.
            assert_eq!(puestos, 5);
            let g = leer(&n).unwrap();
            assert_eq!(g.len(), 4);
            let menu = codigo(&n, &g[1]).unwrap();
            assert!(menu.contains(r##"add_command("ES \"New Game\" \#{x}", :new)"##), "{menu}");
            assert!(menu.contains("'ES \"No thanks\" #{x}'") && menu.contains("name == \"Secret\""), "{menu}");
            assert!(codigo(&n, &g[0]).unwrap().contains("Win = '%s wins!'"));
            assert_eq!(codigo(&n, &g[2]).unwrap(), largo);
        }
        assert!(leer(b"no es marshal").is_none());
        assert!(traducir(&[4, 8, b'[', 6, b'0'], &|_| None).is_err());
    }
}
