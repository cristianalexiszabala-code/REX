//! Juegos metidos en un solo .exe con Enigma Virtual Box: saca los archivos y rehace el .exe limpio.
//! Formato según evbunpack (mos9527, Apache-2.0). Nunca se ejecuta nada: solo se lee.
//! Si algo no cuadra se devuelve un error y no se escribe el .exe.
use std::collections::HashSet;
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

type E<T> = Result<T, String>;

fn u16_(b: &[u8], p: usize) -> E<usize> {
    b.get(p..p + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize).ok_or_else(|| "archivo cortado".into())
}
fn u32_(b: &[u8], p: usize) -> E<usize> {
    b.get(p..p + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize).ok_or_else(|| "archivo cortado".into())
}
fn trozo(b: &[u8], p: usize, n: usize) -> E<&[u8]> {
    p.checked_add(n).and_then(|f| b.get(p..f)).ok_or_else(|| "archivo cortado".into())
}
fn poner32(b: &mut [u8], p: usize, v: usize) {
    b[p..p + 4].copy_from_slice(&(v as u32).to_le_bytes());
}

#[derive(Clone, Debug)]
struct Seccion { cabeza: usize, nombre: Vec<u8>, va: usize, vtam: usize, crudo: usize, tam: usize }

struct Pe { coff: usize, opt: usize, x64: bool, secciones: Vec<Seccion> }

impl Pe {
    fn leer(b: &[u8]) -> E<Pe> {
        if b.get(..2) != Some(b"MZ") { return Err("no es un .exe".into()); }
        let pe = u32_(b, 0x3c)?;
        if trozo(b, pe, 4)? != b"PE\0\0" { return Err("no es un .exe".into()); }
        let coff = pe + 4;
        let opt = coff + 20;
        let x64 = match u16_(b, opt)? { 0x20b => true, 0x10b => false, _ => return Err("tipo de .exe desconocido".into()) };
        let tabla = opt + u16_(b, coff + 16)?;
        let mut secciones = Vec::new();
        for i in 0..u16_(b, coff + 2)? {
            let c = tabla + i * 40;
            let n = trozo(b, c, 8)?;
            secciones.push(Seccion { cabeza: c, nombre: n.iter().copied().take_while(|x| *x != 0).collect(), vtam: u32_(b, c + 8)?, va: u32_(b, c + 12)?, tam: u32_(b, c + 16)?, crudo: u32_(b, c + 20)? });
        }
        Ok(Pe { coff, opt, x64, secciones })
    }
    /// Sitio (en la cabecera) de una tabla: 1 importaciones, 3 excepciones, 5 reubicación, 9 TLS.
    fn tabla(&self, n: usize) -> usize { self.opt + if self.x64 { 112 } else { 96 } + n * 8 }
    fn crudo(&self, rva: usize) -> Option<usize> {
        self.secciones.iter().find(|s| rva >= s.va && rva < s.va + s.tam).map(|s| rva - s.va + s.crudo)
    }
    fn enigma(&self) -> Option<(&Seccion, &Seccion)> {
        match &self.secciones[..] {
            [.., a, b] if a.nombre == b".enigma1" && b.nombre == b".enigma2" => Some((a, b)),
            _ => None,
        }
    }
}

/// ¿Está hecho con Enigma Virtual Box? Solo lee la cabecera.
pub fn es(exe: &Path) -> bool {
    use std::io::Read;
    let mut b = Vec::new();
    File::open(exe).and_then(|f| f.take(4096).read_to_end(&mut b)).is_ok() && Pe::leer(&b).is_ok_and(|p| p.enigma().is_some())
}

#[derive(Debug, Clone)]
pub struct Archivo { pub ruta: String, pub tam: usize, guardado: usize, desde: usize }

/// Nodo suelto de la lista, en orden (cada carpeta va seguida de lo suyo).
struct Nodo { nombre: String, carpeta: bool, hijos: usize, tam: usize, guardado: usize, desde: usize }

fn nombre(b: &[u8], p: &mut usize) -> E<String> {
    let mut v = Vec::new();
    loop {
        let c = u16_(b, *p)? as u16;
        *p += 2;
        if c == 0 { break; }
        v.push(c);
        if v.len() > 1000 { return Err("nombre roto".into()); }
    }
    String::from_utf16(&v).map_err(|_| "nombre roto".into())
}

/// Desde la 9.x: primero la lista y luego todo el contenido seguido.
fn lista_nueva(b: &[u8], ini: usize) -> E<(usize, Vec<Nodo>)> {
    let m = ini + 64;
    let (largo, hijos) = (u32_(b, m)?, u32_(b, m + 12)?);
    let mut contenido = m + 16 + largo.checked_sub(12).ok_or("lista rota")?;
    let mut p = m + 15;
    let (mut v, mut faltan) = (Vec::new(), hijos);
    while faltan > 0 {
        faltan -= 1;
        let n_hijos = u32_(b, p + 12)?;
        p += 16;
        let nombre = nombre(b, &mut p)?;
        let tipo = trozo(b, p, 1)?[0];
        p += 1;
        match tipo {
            2 => {
                let (tam, guardado) = (u32_(b, p + 2)?, u32_(b, p + 49)?);
                p += 53;
                trozo(b, contenido, guardado)?;
                v.push(Nodo { nombre, carpeta: false, hijos: 0, tam, guardado, desde: contenido });
                contenido += guardado;
            }
            3 => {
                p += 25;
                faltan += n_hijos;
                v.push(Nodo { nombre, carpeta: true, hijos: n_hijos, tam: 0, guardado: 0, desde: 0 });
            }
            _ => return Err("lista de otro formato".into()),
        }
    }
    Ok((hijos, v))
}

/// Versiones viejas (7.x): cada archivo lleva su contenido detrás.
fn lista_vieja(b: &[u8], ini: usize) -> E<(usize, Vec<Nodo>)> {
    let mut p = ini + 64;
    let (mut v, mut faltan, mut raiz) = (Vec::new(), 1usize, None);
    while faltan > 0 {
        faltan -= 1;
        let (de, largo, hijos) = (p, u32_(b, p)?, u32_(b, p + 12)?);
        p += 16;
        let nombre = nombre(b, &mut p)?;
        let tipo = trozo(b, p, 1)?[0];
        let fin = de + largo + 4;
        match (tipo, raiz) {
            (0, None) => { raiz = Some(hijos); faltan = hijos; p = fin; }
            (2, Some(_)) => {
                let o = fin.checked_sub(49).ok_or("lista rota")?;
                let (tam, guardado) = (u32_(b, o + 2)?, u32_(b, o + 41)?);
                trozo(b, fin, guardado)?;
                v.push(Nodo { nombre, carpeta: false, hijos: 0, tam, guardado, desde: fin });
                p = fin + guardado;
            }
            (3, Some(_)) => {
                faltan += hijos;
                v.push(Nodo { nombre, carpeta: true, hijos, tam: 0, guardado: 0, desde: 0 });
                p = fin;
            }
            _ => return Err("lista de otro formato".into()),
        }
    }
    Ok((raiz.unwrap_or(0), v))
}

/// Pone a cada archivo su ruta. «%DEFAULT FOLDER%» es la carpeta del .exe; otras (%TEMP%…) no se sacan.
fn rutas((raiz, nodos): (usize, Vec<Nodo>)) -> E<Vec<Archivo>> {
    let mut pila: Vec<(Option<String>, usize)> = vec![(Some(String::new()), raiz)];
    let (mut v, mut vistos) = (Vec::new(), HashSet::new());
    for n in nodos {
        while pila.last().is_some_and(|x| x.1 == 0) { pila.pop(); }
        let cima = pila.last_mut().ok_or("lista rota")?;
        cima.1 -= 1;
        let base = cima.0.clone();
        let especial = n.nombre.starts_with('%') && n.nombre.ends_with('%');
        let ruta = match base {
            Some(b) if n.nombre.eq_ignore_ascii_case("%DEFAULT FOLDER%") => Some(b),
            Some(b) if !especial => Some(if b.is_empty() { n.nombre.clone() } else { format!("{b}/{}", n.nombre) }),
            _ => None,
        };
        if n.carpeta {
            pila.push((ruta, n.hijos));
        } else if let Some(ruta) = ruta {
            if !crate::segura(&ruta) { return Err(format!("nombre raro: {ruta}")); }
            if vistos.insert(ruta.to_lowercase()) { v.push(Archivo { ruta, tam: n.tam, guardado: n.guardado, desde: n.desde }); }
        }
    }
    Ok(v)
}

/// Archivos que lleva dentro.
pub fn lista(b: &[u8]) -> E<Vec<Archivo>> {
    let pe = Pe::leer(b)?;
    let (e, _) = pe.enigma().ok_or("no es de Enigma Virtual Box")?;
    let s = &trozo(b, e.crudo, e.tam)?;
    let ini = e.crudo + s.windows(4).position(|w| w == b"EVB\0").ok_or("no encontré los archivos dentro del .exe")?;
    let v = lista_nueva(b, ini).and_then(rutas).or_else(|_| lista_vieja(b, ini).and_then(rutas))?;
    if v.is_empty() { return Err("el .exe no trae archivos dentro".into()); }
    Ok(v)
}

/// Escribe un archivo de la lista.
pub fn sacar(b: &[u8], a: &Archivo, salida: &mut impl Write) -> E<()> {
    let disco = |e: io::Error| format!("{}: {e}", a.ruta);
    let datos = trozo(b, a.desde, a.guardado)?;
    if a.guardado == a.tam { return salida.write_all(datos).map_err(disco); }
    // Comprimido: tamaño de la tabla, y cada 12 bytes el tamaño de un trozo.
    let tabla = u32_(datos, 0)?;
    let (mut p, mut total) = (tabla, 0);
    for t in trozo(datos, 8, tabla.checked_sub(8).ok_or("tabla rota")?)?.chunks(12) {
        if p >= datos.len() { break; }
        let n = u32_(t, 0)?.min(datos.len() - p);
        let d = aplib(&datos[p..p + n], a.tam - total).ok_or_else(|| format!("no pude descomprimir {}", a.ruta))?;
        salida.write_all(&d).map_err(disco)?;
        total += d.len();
        p += n;
    }
    if total != a.tam { return Err(format!("{} salió incompleto", a.ruta)); }
    Ok(())
}

/// Descompresor aPLib. `tope`: nunca escribe más que eso.
fn aplib(b: &[u8], tope: usize) -> Option<Vec<u8>> {
    let b = if b.starts_with(b"AP32") { b.get(u32_(b, 4).ok()?..)? } else { b };
    struct L<'a> { b: &'a [u8], p: usize, marca: u8, quedan: u8 }
    impl L<'_> {
        fn byte(&mut self) -> Option<usize> { let v = *self.b.get(self.p)?; self.p += 1; Some(v as usize) }
        fn bit(&mut self) -> Option<usize> {
            if self.quedan == 0 { self.marca = self.byte()? as u8; self.quedan = 8; }
            self.quedan -= 1;
            let v = self.marca >> 7;
            self.marca <<= 1;
            Some(v as usize)
        }
        fn gamma(&mut self) -> Option<usize> {
            let mut r = 1usize;
            loop {
                r = r.checked_mul(2)? + self.bit()?;
                if r > 1 << 30 { return None; }
                if self.bit()? == 0 { return Some(r); }
            }
        }
    }
    fn copiar(v: &mut Vec<u8>, atras: usize, n: usize, tope: usize) -> Option<()> {
        if atras == 0 || atras > v.len() || n > tope - v.len() { return None; }
        for _ in 0..n { v.push(v[v.len() - atras]); }
        Some(())
    }
    let mut l = L { b, p: 0, marca: 0, quedan: 0 };
    let mut v = vec![l.byte()? as u8];
    let (mut previo, mut tras_copia) = (0, false);
    loop {
        if v.len() > tope { return None; }
        if l.bit()? == 0 {
            v.push(l.byte()? as u8);
            tras_copia = false;
        } else if l.bit()? == 0 {
            let g = l.gamma()?;
            if !tras_copia && g == 2 {
                let n = l.gamma()?;
                copiar(&mut v, previo, n, tope)?;
            } else {
                let d = (g - if tras_copia { 2 } else { 3 }) * 256 + l.byte()?;
                let n = l.gamma()? + usize::from(d >= 32000) + usize::from(d >= 1280) + if d < 128 { 2 } else { 0 };
                copiar(&mut v, d, n, tope)?;
                previo = d;
            }
            tras_copia = true;
        } else if l.bit()? == 0 {
            let x = l.byte()?;
            if x >> 1 == 0 { return Some(v); }
            copiar(&mut v, x >> 1, 2 + (x & 1), tope)?;
            previo = x >> 1;
            tras_copia = true;
        } else {
            let mut d = 0;
            for _ in 0..4 { d = d * 2 + l.bit()?; }
            if d == 0 { v.push(0); } else { copiar(&mut v, d, 1, tope)?; }
            tras_copia = false;
        }
    }
}

/// El programa sin la caja: importaciones, reubicación, TLS y excepciones en su sitio.
pub fn exe_limpio(b: &[u8], salida: &mut impl Write) -> E<()> {
    let pe = Pe::leer(b)?;
    let (e1, e2) = pe.enigma().ok_or("no es de Enigma Virtual Box")?;
    let caja = trozo(b, e1.crudo, 256.min(e1.tam))?;
    let propias = &pe.secciones[..pe.secciones.len() - 2];
    // Cada versión del empaquetador guarda las direcciones originales en otro sitio: vale el que cuadra.
    let sitios: &[usize] = if pe.x64 { &[120, 108, 104] } else { &[84, 80, 76] };
    let dentro = |va: usize, n: usize| propias.iter().any(|s| va >= s.va && va + n <= s.va + s.tam.max(s.vtam));
    let tls_tam = if pe.x64 { 40 } else { 24 };
    let bueno = sitios.iter().copied().find(|&o| {
        let n = |k: usize| u32_(caja, o + k * 4).unwrap_or(usize::MAX >> 1);
        n(1) >= 20 && dentro(n(0), n(1)) && ((n(2) == 0 && n(3) == 0) || dentro(n(2), n(3))) && ((n(4) == 0 && n(5) == 0) || (n(5) == tls_tam && dentro(n(4), n(5))))
    }).ok_or("no reconozco la versión de Enigma Virtual Box")?;
    let dato = |k: usize| u32_(caja, bueno + k * 4);

    let mut n = trozo(b, 0, e1.crudo)?.to_vec();
    poner32(&mut n, pe.tabla(1), dato(0)?);
    poner32(&mut n, pe.tabla(1) + 4, dato(1)?);
    poner32(&mut n, pe.tabla(5), dato(2)?);
    poner32(&mut n, pe.tabla(5) + 4, dato(3)?);

    // Excepciones (solo 64 bits): la lista trae primero las del programa y luego las de la caja.
    let (va, tam) = (u32_(b, pe.tabla(3))?, u32_(b, pe.tabla(3) + 4)?);
    let (mut exc_va, mut exc_tam) = (0, 0);
    if pe.x64 && tam > 0 {
        let datos = trozo(b, pe.crudo(va).ok_or("tabla de excepciones rota")?, tam)?;
        let cuantas = datos.chunks_exact(12).take_while(|c| { let x = u32_(c, 0).unwrap_or(0); x != 0 && x < e1.va }).count();
        let datos = &datos[..cuantas * 12];
        if !datos.is_empty() {
            // Su sitio de siempre es .pdata, que la caja deja en ceros.
            let s = propias.iter().find(|s| s.nombre == b".pdata" && s.tam >= datos.len() && n.get(s.crudo..s.crudo + datos.len()).is_some_and(|x| x == datos || x.iter().all(|c| *c == 0)))
                .ok_or("no pude rehacer la tabla de excepciones del programa")?;
            n[s.crudo..s.crudo + datos.len()].copy_from_slice(datos);
            (exc_va, exc_tam) = (s.va, datos.len());
        }
    }
    poner32(&mut n, pe.tabla(3), exc_va);
    poner32(&mut n, pe.tabla(3) + 4, exc_tam);

    // TLS: la caja guarda una copia al principio; el original sigue en su sección.
    let marca = &caja[..12];
    let tls = if marca.iter().all(|c| *c == 0) { None } else {
        propias.iter().find_map(|s| n.get(s.crudo..s.crudo + s.tam)?.windows(12).position(|w| w == marca).map(|p| s.va + p))
    };
    poner32(&mut n, pe.tabla(9), tls.unwrap_or(0));
    poner32(&mut n, pe.tabla(9) + 4, tls.map_or(0, |_| tls_tam));

    // Fuera las dos secciones de la caja.
    n[pe.coff + 2..pe.coff + 4].copy_from_slice(&(propias.len() as u16).to_le_bytes());
    for s in [e1, e2] { n[s.cabeza..s.cabeza + 40].fill(0); }
    let u = propias.last().ok_or("programa sin secciones")?;
    let al = u32_(b, pe.opt + 32)?.max(1);
    poner32(&mut n, pe.opt + 56, (u.va + u.vtam.max(1)).div_ceil(al) * al);
    poner32(&mut n, pe.opt + 64, 0);
    let mal = |e: io::Error| e.to_string();
    salida.write_all(&n).map_err(mal)?;
    salida.write_all(b.get(e2.crudo + e2.tam..).unwrap_or(&[])).map_err(mal)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn descomprime() {
        let b = b"T\x00he quick\xecb\x0erown\xcef\xaex\x80jumps\xed\xe4veur`t?lazy\xead\xfeg\xc0\x00";
        assert_eq!(aplib(b, 100).as_deref(), Some(&b"The quick brown fox jumps over the lazy dog"[..]));
        assert_eq!(aplib(b, 10), None);
    }

    #[test]
    fn abre_los_de_muestra() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("muestras");
        for e in std::fs::read_dir(dir).unwrap().flatten().filter(|e| e.path().extension().is_some_and(|x| x == "exe")) {
            let b = std::fs::read(e.path()).unwrap();
            assert!(es(&e.path()));
            let v = lista(&b).unwrap();
            assert_eq!(v.iter().map(|a| a.ruta.as_str()).collect::<Vec<_>>(), ["README.txt"], "{:?}", e.path());
            let mut t = Vec::new();
            sacar(&b, &v[0], &mut t).unwrap();
            assert_eq!(t.len(), v[0].tam);
            let mut x = Vec::new();
            exe_limpio(&b, &mut x).unwrap_or_else(|m| panic!("{:?}: {m}", e.path()));
            let p = Pe::leer(&x).unwrap();
            assert!(p.enigma().is_none() && x.len() < b.len());
            // Las importaciones se leen: el primer nombre de biblioteca termina en .dll.
            let i = p.crudo(u32_(&x, p.tabla(1)).unwrap()).unwrap();
            let n = p.crudo(u32_(&x, i + 12).unwrap()).unwrap();
            let dll: String = x[n..].iter().take_while(|c| **c != 0).map(|c| *c as char).collect();
            assert!(dll.to_lowercase().ends_with(".dll"), "{dll}");
        }
    }
}
