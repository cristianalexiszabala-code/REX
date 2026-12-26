//! Entradas a la memoria de los emuladores que corren al lado de REX, siempre dentro del mismo aparato:
//! PINE (ARMSX2 en PS2 y «REX PS3») y el depurador de PPSSPP (PSP). Firmado: CAZU
use crate::vivo::{Consola, Puerta, R};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::time::{Duration, Instant};

const ESPERA: Duration = Duration::from_secs(5);
const SE_FUE: &str = "Se cortó la conexión con el juego";

fn conectar(puerto: u16) -> std::io::Result<TcpStream> {
    let s = TcpStream::connect_timeout(&SocketAddr::from((Ipv4Addr::LOCALHOST, puerto)), Duration::from_millis(800))?;
    s.set_read_timeout(Some(ESPERA))?;
    s.set_write_timeout(Some(ESPERA))?;
    s.set_nodelay(true)?;
    Ok(s)
}

/// Lo que se sabe al entrar: la puerta, el código del juego (para guardar sus trucos) y su nombre.
pub struct Entrada { pub puerta: Box<dyn Puerta>, pub id: String, pub titulo: String }

pub fn entrar(c: Consola, puerto: u16) -> R<Entrada> {
    match c {
        Consola::Psp => Psp::entrar(puerto),
        Consola::Ps2 | Consola::Ps3 => Pine::entrar(c, puerto),
        Consola::Ps1 => Err("PS1 no necesita puerta".into()),
    }
}

/* ---------------- PINE ---------------- */
/// `sitios`: con el RPCS3 de siempre, que no dice qué memoria usa el juego ni la da por trozos, REX la busca (PC).
pub struct Pine { s: TcpStream, puerto: u16, ps3: bool, sitios: Option<(Option<Instant>, Vec<(u32, u32)>)> }

/// Lecturas de 8 bytes que caben en una respuesta (450000).
const POR_TANDA: usize = 50_000;
/// ARMSX2 corta los pedidos de más de 650000 bytes; una escritura de 4 bytes ocupa 9.
const ESCRITURAS: usize = 20_000;

impl Pine {
    fn entrar(c: Consola, puerto: u16) -> R<Entrada> {
        let s = conectar(puerto).map_err(|_| if c == Consola::Ps2 {
            "No encontré el juego. Ábrelo en ARMSX2 y revisa que «Activar PINE» esté encendido en sus ajustes"
        } else { "No encontré el juego. Ábrelo en «REX PS3»: el ARMSX3 normal no deja entrar a los trucos" }.to_string())?;
        let mut yo = Pine { s, puerto, ps3: c == Consola::Ps3, sitios: None };
        // 0 = jugando, 1 = en pausa
        if yo.pedir(&[0x0f])?.first().is_none_or(|x| *x > 1) { return Err("Abre primero un juego".into()) }
        if yo.ps3 && yo.pedir(&[0xE1]).is_err() { yo.sitios = Some((None, vec![])) }
        let (id, titulo) = (yo.quien()?, yo.texto(0x0b).unwrap_or_default());
        Ok(Entrada { titulo: if titulo.is_empty() { id.clone() } else { titulo }, id, puerta: Box::new(yo) })
    }
    fn uno(&mut self, que: &[u8]) -> std::io::Result<Vec<u8>> {
        let mut m = (que.len() as u32 + 4).to_le_bytes().to_vec();
        m.extend_from_slice(que);
        self.s.write_all(&m)?;
        let mut n = [0; 4];
        self.s.read_exact(&mut n)?;
        let n = u32::from_le_bytes(n);
        if !(5..=1 << 20).contains(&n) { return Err(std::io::ErrorKind::InvalidData.into()) }
        let mut r = vec![0; n as usize - 4];
        self.s.read_exact(&mut r)?;
        Ok(r)
    }
    fn pedir(&mut self, que: &[u8]) -> R<Vec<u8>> {
        let r = match self.uno(que) {
            Ok(r) => r,
            // El emulador cierra la entrada si pasa un rato sin uso: se vuelve a entrar una vez.
            Err(_) => { self.s = conectar(self.puerto).map_err(|_| SE_FUE)?; self.uno(que).map_err(|_| SE_FUE)? }
        };
        if r[0] != 0 { return Err("El emulador no aceptó el cambio".into()) }
        Ok(r[1..].to_vec())
    }
    fn texto(&mut self, op: u8) -> R<String> { cadena(&self.pedir(&[op])?) }
}
fn cadena(r: &[u8]) -> R<String> {
    let n = r.get(..4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize).ok_or(SE_FUE)?;
    let b = r.get(4..4 + n).ok_or(SE_FUE)?;
    Ok(String::from_utf8_lossy(b).trim_end_matches('\0').trim().to_string())
}

/// De cuánto en cuánto reparte la memoria la PS3, y hasta dónde llega la de los juegos.
const PAGINA: u32 = 0x1_0000;
const FIN_PS3: u32 = 0x5000_0000;
impl Pine {
    /// Qué partes existen: se lee un número de cada página, y donde no hay nada el emulador contesta que no.
    fn buscar_sitios(&mut self) -> R<Vec<(u32, u32)>> {
        if let Some((t, l)) = &self.sitios { if t.is_some_and(|t| t.elapsed() < Duration::from_secs(60)) { return Ok(l.clone()) } }
        let mut l: Vec<(u32, u32)> = vec![];
        for d in (PAGINA..FIN_PS3).step_by(PAGINA as usize) {
            let r = self.uno(&[&[3][..], &d.to_le_bytes()].concat()).map_err(|_| SE_FUE)?;
            if r[0] != 0 { continue }
            match l.last_mut() { Some(x) if x.0 + x.1 == d => x.1 += PAGINA, _ => l.push((d, PAGINA)) }
        }
        if l.is_empty() { return Err("El juego todavía no arranca".into()) }
        self.sitios = Some((Some(Instant::now()), l.clone()));
        Ok(l)
    }
}

impl Puerta for Pine {
    fn quien(&mut self) -> R<String> {
        let id = self.texto(0x0c)?;
        Ok(if self.ps3 { id } else { format!("{id}_{}", self.texto(0x0d).unwrap_or_default()) })
    }
    fn zonas(&mut self) -> R<Vec<(u32, u32)>> {
        if !self.ps3 { return Ok(vec![(0x10_0000, 0x1F0_0000)]) }
        if self.sitios.is_some() { return self.buscar_sitios() }
        let r = self.pedir(&[0xE1])?;
        let u = |i: usize| r.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()));
        // Desde 0xC0000000 es la memoria de video.
        Ok((0..u(0).ok_or(SE_FUE)? as usize).map_while(|i| Some((u(4 + 8 * i)?, u(8 + 8 * i)?))).filter(|(d, _)| *d < 0xC000_0000).collect())
    }
    fn leer(&mut self, d: u32, n: u32) -> R<Vec<u8>> {
        let mut r = Vec::with_capacity(n as usize);
        if self.ps3 && self.sitios.is_none() {
            while (r.len() as u32) < n {
                let (a, k) = (d + r.len() as u32, (n - r.len() as u32).min(400_000));
                let b = self.pedir(&[&[0xE0][..], &a.to_le_bytes(), &k.to_le_bytes()].concat())?;
                if b.len() != k as usize { return Err(SE_FUE.into()) }
                r.extend(b);
            }
            return Ok(r);
        }
        let (ini, fin) = (d & !7, (d as u64 + n as u64).div_ceil(8) * 8);
        let sitios: Vec<u32> = (ini as u64..fin).step_by(8).map(|x| x as u32).collect();
        for t in sitios.chunks(POR_TANDA) {
            let m: Vec<u8> = t.iter().flat_map(|a| { let a = a.to_le_bytes(); [3, a[0], a[1], a[2], a[3]] }).collect();
            let b = self.pedir(&m)?;
            if b.len() != t.len() * 8 { return Err(SE_FUE.into()) }
            r.extend(b);
        }
        // El número llega al derecho para el PC; en la PS3 los bytes van al revés.
        if self.ps3 { r.chunks_exact_mut(8).for_each(|x| x.reverse()) }
        let o = (d - ini) as usize;
        Ok(r[o..o + n as usize].to_vec())
    }
    fn escribir(&mut self, cosas: &[(u32, Vec<u8>)]) -> R<()> {
        // En PS3 el número viaja en otro orden que los bytes: de a uno no hay duda.
        let mut m: Vec<Vec<u8>> = vec![];
        for (d, b) in cosas {
            let op = match b.len() { 2 if !self.ps3 && d % 2 == 0 => 5, 4 if !self.ps3 && d % 4 == 0 => 6, _ => 4 };
            if op == 4 { m.extend(b.iter().enumerate().map(|(i, x)| [&[4][..], &(d + i as u32).to_le_bytes(), &[*x]].concat())) }
            else { m.push([&[op][..], &d.to_le_bytes(), b].concat()) }
        }
        for t in m.chunks(ESCRITURAS) { self.pedir(&t.concat())?; }
        Ok(())
    }
    fn grande(&self) -> bool { self.ps3 }
    fn ajuste(&mut self, seccion: &str, clave: &str, valor: Option<&str>) -> R<String> {
        let s = |t: &str| [&(t.len() as u32).to_le_bytes()[..], t.as_bytes()].concat();
        if self.ps3 {
            let q = match valor { Some(v) => [vec![0x12], s(seccion), s(clave), s(v)].concat(), None => [vec![0x11], s(seccion), s(clave)].concat() };
            let j: Value = serde_json::from_str(&cadena(&self.pedir(&q)?)?).map_err(|_| "Ese ajuste no existe en esta versión del emulador")?;
            return Ok(match &j["value"] { Value::String(t) => t.clone(), v => v.to_string() });
        }
        if let Some(v) = valor {
            let r = cadena(&self.pedir(&[vec![0x12], s(seccion), s(clave), s(v)].concat())?)?;
            if serde_json::from_str::<Value>(&r).is_ok_and(|j| j["ok"] == false) { return Err("ARMSX2 no aceptó ese ajuste".into()) }
        }
        cadena(&self.pedir(&[vec![0x11], s(seccion), s(clave)].concat())?)
    }
}

/* ---------------- PPSSPP: WebSocket en /debugger ---------------- */
pub struct Psp { s: TcpStream, puerto: u16, turno: u32 }

impl Psp {
    fn entrar(puerto: u16) -> R<Entrada> {
        let s = abrir_ws(puerto).map_err(|_| "No encontré el juego. Ábrelo en PPSSPP y revisa que «Permitir depurador remoto» esté encendido (Ajustes › Herramientas › Herramientas de desarrollo)")?;
        let mut yo = Psp { s, puerto, turno: 0 };
        let r = yo.pedir(vec![json!({ "event": "game.status" })])?.remove(0);
        let j = &r["game"];
        let Some(id) = j["id"].as_str().filter(|x| !x.is_empty()) else { return Err("Abre primero un juego".into()) };
        Ok(Entrada { id: id.into(), titulo: j["title"].as_str().unwrap_or(id).into(), puerta: Box::new(yo) })
    }
    /// Manda todo junto y espera todas las respuestas: cada una puede tardar un cuadro del juego.
    fn pedir(&mut self, q: Vec<Value>) -> R<Vec<Value>> {
        match self.tanda(&q) {
            Err(e) if e == SE_FUE => { self.s = abrir_ws(self.puerto).map_err(|_| SE_FUE)?; self.tanda(&q) }
            r => r,
        }
    }
    fn tanda(&mut self, q: &[Value]) -> R<Vec<Value>> {
        let base = self.turno;
        self.turno = self.turno.wrapping_add(q.len() as u32) & 0xF_FFFF;
        let mut m = vec![];
        for (i, x) in q.iter().enumerate() {
            let mut x = x.clone();
            x["ticket"] = json!(base + i as u32);
            marco(&mut m, 1, x.to_string().as_bytes());
        }
        self.s.write_all(&m).map_err(|_| SE_FUE)?;
        let mut r = vec![Value::Null; q.len()];
        let mut faltan = q.len();
        // Los avisos llegan sin parar: sin este tope, una respuesta perdida dejaría el menú esperando para siempre.
        let tope = std::time::Instant::now() + ESPERA * 3;
        while faltan > 0 {
            if std::time::Instant::now() > tope { return Err(SE_FUE.into()) }
            let j: Value = serde_json::from_slice(&self.mensaje()?).map_err(|_| SE_FUE)?;
            // También llegan avisos sin pedirlos (pausas, registro): no traen turno.
            let Some(i) = j["ticket"].as_u64().and_then(|t| (t as usize).checked_sub(base as usize)).filter(|i| *i < r.len() && r[*i].is_null()) else { continue };
            if j["event"] == "error" { return Err(format!("PPSSPP: {}", j["message"].as_str().unwrap_or("no se pudo"))) }
            r[i] = j;
            faltan -= 1;
        }
        Ok(r)
    }
    fn mensaje(&mut self) -> R<Vec<u8>> {
        let mut todo = vec![];
        loop {
            let mut c = [0; 2];
            self.s.read_exact(&mut c).map_err(|_| SE_FUE)?;
            let mut n = (c[1] & 127) as u64;
            if n >= 126 {
                let mut l = [0; 8];
                let k = if n == 126 { 2 } else { 8 };
                self.s.read_exact(&mut l[8 - k..]).map_err(|_| SE_FUE)?;
                n = u64::from_be_bytes(l);
            }
            if n > 64 << 20 || c[1] & 128 != 0 { return Err(SE_FUE.into()) }
            let ini = todo.len();
            let mut b = vec![0; n as usize];
            self.s.read_exact(&mut b).map_err(|_| SE_FUE)?;
            match c[0] & 15 {
                0..=2 => { todo.splice(ini.., b); if c[0] & 128 != 0 { return Ok(todo) } }
                9 => { let mut m = vec![]; marco(&mut m, 10, &b); self.s.write_all(&m).map_err(|_| SE_FUE)? }
                8 => return Err(SE_FUE.into()),
                _ => {}
            }
        }
    }
}

fn abrir_ws(puerto: u16) -> std::io::Result<TcpStream> { saludar(puerto, ESPERA) }
fn saludar(puerto: u16, espera: Duration) -> std::io::Result<TcpStream> {
    let mut s = conectar(puerto)?;
    s.set_read_timeout(Some(espera))?;
    // De una vez: en pedacitos, el otro lado puede contestar antes de leerlo todo.
    let pide = format!("GET /debugger HTTP/1.1\r\nHost: 127.0.0.1:{puerto}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: UkVYIGVuIGVsIGNlbA==\r\nSec-WebSocket-Protocol: debugger.ppsspp.org\r\n\r\n");
    s.write_all(pide.as_bytes())?;
    let mut c = vec![];
    let mut x = [0];
    while !c.ends_with(b"\r\n\r\n") && c.len() < 4096 { s.read_exact(&mut x)?; c.push(x[0]) }
    if c.starts_with(b"HTTP/1.1 101") { s.set_read_timeout(Some(ESPERA))?; Ok(s) } else { Err(std::io::ErrorKind::InvalidData.into()) }
}
/// Marco de cliente: siempre lleva máscara (con ceros vale igual; aquí no hay intermediarios).
fn marco(m: &mut Vec<u8>, tipo: u8, b: &[u8]) {
    m.push(128 | tipo);
    match b.len() {
        n @ 0..=125 => m.push(128 | n as u8),
        n @ 126..=65535 => { m.push(128 | 126); m.extend((n as u16).to_be_bytes()) }
        n => { m.push(128 | 127); m.extend((n as u64).to_be_bytes()) }
    }
    m.extend([0; 4]);
    m.extend_from_slice(b);
}

impl Puerta for Psp {
    fn quien(&mut self) -> R<String> { Ok(self.pedir(vec![json!({ "event": "game.status" })])?[0]["game"]["id"].as_str().unwrap_or("").into()) }
    /// La memoria del juego. Los pocos que usan la ampliada (PSP Slim) también guardan ahí lo importante.
    fn zonas(&mut self) -> R<Vec<(u32, u32)>> { Ok(vec![(0x0880_4000, 0x017F_C000)]) }
    fn leer(&mut self, d: u32, n: u32) -> R<Vec<u8>> {
        let r = self.pedir(vec![json!({ "event": "memory.read", "address": d, "size": n })])?;
        B64.decode(r[0]["base64"].as_str().unwrap_or("")).ok().filter(|b| b.len() == n as usize).ok_or_else(|| SE_FUE.into())
    }
    fn escribir(&mut self, cosas: &[(u32, Vec<u8>)]) -> R<()> {
        for t in cosas.chunks(64) { self.pedir(t.iter().map(|(d, b)| json!({ "event": "memory.write", "address": d, "base64": B64.encode(b) })).collect())?; }
        Ok(())
    }
    // Cada lectura espera un cuadro del juego: mejor pocas y grandes.
    fn hueco(&self) -> u32 { 128 << 10 }
    fn fps(&mut self) -> Option<(f64, f64)> {
        let r = self.pedir(vec![json!({ "event": "gpu.stats.get" })]).ok()?;
        Some((r[0]["fps"]["actual"].as_f64()?, r[0]["vblanksPerSecond"]["actual"].as_f64()?))
    }
}

/// El que REX le deja puesto a PPSSPP en su ppsspp.ini (RemoteISOPort).
pub const PUERTO_PSP: u16 = 28013;

/// PPSSPP elige solo el puerto si nadie se lo fijó: se busca entre los abiertos de este aparato.
pub fn buscar_psp(sabido: u16) -> Option<u16> {
    // Un celular cargado puede tardar en contestar; si el puerto está cerrado, falla al instante y no se espera nada.
    if let Some(p) = [PUERTO_PSP, sabido].into_iter().find(|p| *p != 0 && saludar(*p, Duration::from_secs(6)).is_ok()) { return Some(p) }
    // Sin puerto fijo, el sistema le da uno de este tramo. Android tarda en cada intento (pasa por netd), así que
    // van varias partes a la vez, y un puerto de otra app que no contesta no frena a los demás.
    // Con el celular cargado, alguno no alcanza a contestar: si no sale, una segunda vuelta.
    const PARTES: u32 = 16;
    (0..2).find_map(|_| std::thread::scope(|t| {
        let partes: Vec<_> = (0..PARTES).map(|k| t.spawn(move || {
            (32768 + k..61000).step_by(PARTES as usize).map(|p| p as u16)
                .find(|p| saludar(*p, Duration::from_millis(1500)).is_ok())
        })).collect();
        partes.into_iter().filter_map(|h| h.join().ok().flatten()).next()
    }))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::vivo::Juego;
    use std::net::TcpListener;
    /// El buscador toca todos los puertos, también los de las otras pruebas: van de una en una.
    static TURNO: std::sync::Mutex<()> = std::sync::Mutex::new(());

    /// Emulador de mentira: 32 MB de memoria y las órdenes de PINE tal como están escritas en su documento.
    fn pine_falso(ps3: bool) -> u16 { pine_de(ps3, false) }
    /// `normal`: el RPCS3 de siempre, solo con las órdenes del documento.
    fn pine_de(ps3: bool, normal: bool) -> u16 {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let puerto = l.local_addr().unwrap().port();
        std::thread::spawn(move || {
            let mut ram = vec![0u8; 0x200_0000];
            let v = 500u32;
            ram[0x50_0010..0x50_0014].copy_from_slice(&if ps3 { v.to_be_bytes() } else { v.to_le_bytes() });
            for s in l.incoming() {
                let mut s = s.unwrap();
                loop {
                    let mut n = [0; 4];
                    if s.read_exact(&mut n).is_err() { break }
                    let n = u32::from_le_bytes(n);
                    assert!((5..=650_000).contains(&n));
                    let mut m = vec![0; n as usize - 4];
                    s.read_exact(&mut m).unwrap();
                    let (mut r, mut i) = (vec![0u8], 0);
                    let u = |i: usize| u32::from_le_bytes(m[i..i + 4].try_into().unwrap());
                    let texto = |t: &str| [&(t.len() as u32 + 1).to_le_bytes()[..], t.as_bytes(), &[0]].concat();
                    while i < m.len() {
                        let op = m[i];
                        i += 1;
                        match op {
                            3 => {
                                let d = u(i) as usize;
                                assert_eq!(d % 8, 0);
                                i += 4;
                                if d + 8 > ram.len() || (normal && (0x80_0000..0x100_0000).contains(&d)) { r = vec![0xFF]; break }
                                let b = &ram[d..d + 8];
                                if normal { r.extend(b.iter().rev()) } else { r.extend(b) }
                            }
                            4..=6 => { let (d, k) = (u(i) as usize, 1 << (op - 4)); assert!(!ps3 || k == 1); ram[d..d + k].copy_from_slice(&m[i + 4..i + 4 + k]); i += 4 + k }
                            0x0b => r.extend(texto("Juego")), 0x0c => r.extend(texto("SLUS-20001")), 0x0d => r.extend(texto("abcd1234")),
                            0x0f => r.extend([0; 4]),
                            0x11 | 0x12 => { while i < m.len() { i += 4 + u(i) as usize } r.extend(texto(if ps3 { r#"{"type":"uint","value":"75"}"# } else if op == 0x11 { "2" } else { r#"{"ok":true,"restart_required":false}"# })) }
                            0xE0 if ps3 && !normal => { let (d, k) = (u(i) as usize, u(i + 4) as usize); r.extend(&ram[d..d + k]); i += 8 }
                            0xE1 if ps3 && !normal => { r.extend([2, 0, 0, 0]); for x in [0x1_0000u32, 0x1FF_0000, 0xC000_0000, 0x1000_0000] { r.extend(x.to_le_bytes()) } }
                            _ => { r = vec![0xFF]; i = m.len() }
                        }
                    }
                    assert!(r.len() + 4 <= 450_000);
                    s.write_all(&[&(r.len() as u32 + 4).to_le_bytes()[..], &r].concat()).unwrap();
                }
            }
        });
        puerto
    }

    fn jugar(c: Consola, puerto: u16, d: u32) {
        let e = entrar(c, puerto).unwrap();
        let dir = std::env::temp_dir().join(format!("rex-vivo-{}-{}", c.id(), std::process::id()));
        let mut j = Juego::nuevo(e.puerta, c, e.id, e.titulo, dir.clone());
        assert_eq!(j.titulo, "Juego");
        assert_eq!(j.orden("buscar", &json!({ "pide": "igual", "valor": 500, "ancho": 0 })).unwrap()["cuantos"], 1);
        assert_eq!(j.orden("resultados", &Value::Null).unwrap()["lista"], json!([[d, 500.0, 4]]));
        j.orden("poner", &json!({ "d": d, "ancho": 4, "valor": 9999 })).unwrap();
        assert_eq!(j.orden("buscar", &json!({ "pide": "subio" })).unwrap()["cuantos"], 1);
        let c1 = j.orden("codigo", &json!({ "d": d, "ancho": 4, "valor": 777 })).unwrap()["codigo"].clone();
        j.orden("trucos_poner", &json!([{ "nombre": "Vida", "codigo": c1, "activo": true }])).unwrap();
        j.repetir().unwrap();
        assert_eq!(j.orden("resultados", &Value::Null).unwrap()["lista"][0][1], 777.0);
        // Se guardan para la próxima vez. (RPCS3 atiende una sola conexión: primero se suelta la otra.)
        drop(j);
        let e = entrar(c, puerto).unwrap();
        let mut j = Juego::nuevo(e.puerta, c, e.id, e.titulo, dir.clone());
        assert_eq!(j.orden("trucos", &Value::Null).unwrap()[0]["nombre"], "Vida");
        j.orden("poner", &json!({ "d": d, "ancho": 4, "valor": 1 })).unwrap();
        j.orden("volver_antes", &Value::Null).unwrap();
        assert_eq!(j.orden("trucos", &Value::Null).unwrap()[0]["activo"], false);
        assert_eq!(j.orden("buscar", &json!({ "pide": "igual", "valor": 777, "ancho": 4 })).unwrap()["cuantos"], 1);
        std::fs::remove_dir_all(dir).ok();
    }
    #[test]
    fn ps2_por_pine() {
        let _t = TURNO.lock().unwrap_or_else(|e| e.into_inner());
        let p = pine_falso(false);
        jugar(Consola::Ps2, p, 0x50_0010);
        let mut e = entrar(Consola::Ps2, p).unwrap();
        assert_eq!(e.puerta.ajuste("EmuCore/GS", "upscale_multiplier", Some("2")), Ok("2".into()));
        assert_eq!(e.puerta.leer(0x50_000F, 4).unwrap().len(), 4); // fuera de los múltiplos de 8
    }
    #[test]
    fn ps3_por_pine() {
        let _t = TURNO.lock().unwrap_or_else(|e| e.into_inner());
        let p = pine_falso(true);
        jugar(Consola::Ps3, p, 0x50_0010);
        assert_eq!(entrar(Consola::Ps3, p).unwrap().puerta.ajuste("Video", "Resolution Scale", Some("75")), Ok("75".into()));
    }
    #[test]
    fn ps3_con_el_rpcs3_de_siempre() {
        let _t = TURNO.lock().unwrap_or_else(|e| e.into_inner());
        let p = pine_de(true, true);
        assert_eq!(entrar(Consola::Ps3, p).unwrap().puerta.zonas(), Ok(vec![(0x1_0000, 0x7F_0000), (0x100_0000, 0x100_0000)]));
        jugar(Consola::Ps3, p, 0x50_0010);
    }
    /// Encuentra a PPSSPP aunque otra app tenga puertos que aceptan y no contestan.
    #[test]
    fn busca_a_ppsspp() {
        let _t = TURNO.lock().unwrap_or_else(|e| e.into_inner());
        let mudos: Vec<_> = (0..4).map(|_| TcpListener::bind(("127.0.0.1", 0)).unwrap()).collect();
        let l = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let p = l.local_addr().unwrap().port();
        std::thread::spawn(move || for s in l.incoming().flatten() {
            let mut s = s; let mut b = [0; 512];
            if s.read(&mut b).unwrap_or(0) > 0 { let _ = s.write_all(b"HTTP/1.1 101 Switching Protocols\r\n\r\n"); }
        });
        let t = std::time::Instant::now();
        assert_eq!(buscar_psp(0), Some(p));
        assert!(t.elapsed() < Duration::from_secs(12), "{:?}", t.elapsed());
        drop(mudos);
    }
    #[test]
    fn sin_juego() { assert!(entrar(Consola::Ps2, 1).is_err() && entrar(Consola::Psp, 1).is_err()) }
}
