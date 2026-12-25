//! «Hacer más liviano»: pasa un .iso de PSP a .cso (versión 1, el que leen PPSSPP y play_disco).
//! Va por trozos y con varios hilos. El .iso no se toca: la copia se relee entera y se compara antes de
//! dar nada por bueno; si algo falla o se cancela, se borra la copia a medias. Firmado: CAZU
use crate::play_disco::Cso;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use tauri::{AppHandle, Emitter};

const BLOQUE: usize = 2048;
/// Bloques que se leen de una vez y se reparten entre los hilos.
const TANDA: usize = 2048;
const CABECERA: u64 = 24;
const SIN_COMPRIMIR: u32 = 0x8000_0000;
const CANCELADO: &str = "Cancelado";

static CANCELAR: AtomicBool = AtomicBool::new(false);
static OCUPADO: AtomicBool = AtomicBool::new(false);

fn mal(e: impl std::fmt::Display) -> String { format!("No pude hacer la copia: {e}") }

/// Desplazamiento de las posiciones del índice: solo hace falta si el archivo puede pasar de 2 GB.
fn alineacion(total: u64) -> u8 {
    let n = total.div_ceil(BLOQUE as u64);
    let peor = |a: u8| CABECERA + 4 * (n + 1) + n * (BLOQUE as u64 + (1 << a) - 1);
    (0..16).find(|a| peor(*a) >> a < SIN_COMPRIMIR as u64).unwrap_or(16)
}

/// Un bloque comprimido en `sal`; false = no sale a cuenta y va tal cual.
fn apretar(c: &mut flate2::Compress, bloque: &[u8], sal: &mut Vec<u8>) -> bool {
    c.reset();
    sal.clear();
    sal.reserve(BLOQUE);
    matches!(c.compress_vec(bloque, sal, flate2::FlushCompress::Finish), Ok(flate2::Status::StreamEnd)) && sal.len() < BLOQUE
}

fn nuevo_compresor() -> flate2::Compress { flate2::Compress::new(flate2::Compression::new(9), false) }

/// Escribe el .cso en `sal` (desde el principio) y devuelve la huella del .iso leído.
pub fn comprimir(iso: &mut impl Read, total: u64, sal: &mut (impl Write + Seek), hilos: usize, cancelar: &AtomicBool,
    avance: &mut dyn FnMut(u64)) -> Result<[u8; 32], String> {
    let n = total.div_ceil(BLOQUE as u64) as usize;
    let corre = alineacion(total);
    let mut indice = Vec::with_capacity(n + 1);
    let mut pos = CABECERA + 4 * (n as u64 + 1);
    sal.seek(SeekFrom::Start(0)).map_err(mal)?;
    std::io::copy(&mut std::io::repeat(0).take(pos), sal).map_err(mal)?;
    let mut huella = Sha256::new();
    let mut tanda = vec![0u8; TANDA * BLOQUE];
    let mut leido = 0u64;
    let ceros = [0u8; 1 << 16];
    let alinear = |sal: &mut dyn Write, pos: &mut u64| -> Result<(), String> {
        let falta = pos.next_multiple_of(1 << corre) - *pos;
        sal.write_all(&ceros[..falta as usize]).map_err(mal)?;
        *pos += falta;
        Ok(())
    };
    while leido < total {
        if cancelar.load(SeqCst) { return Err(CANCELADO.into()) }
        let largo = (total - leido).min(tanda.len() as u64) as usize;
        iso.read_exact(&mut tanda[..largo]).map_err(mal)?;
        huella.update(&tanda[..largo]);
        // Un último bloque incompleto se rellena con ceros; al leer manda el tamaño de la cabecera.
        let entero = largo.next_multiple_of(BLOQUE);
        tanda[largo..entero].fill(0);
        let cuantos = entero / BLOQUE;
        let parte = cuantos.div_ceil(hilos.max(1)) * BLOQUE;
        let hechos: Vec<Vec<(Vec<u8>, bool)>> = std::thread::scope(|s| {
            let h: Vec<_> = tanda[..entero].chunks(parte).map(|p| s.spawn(move || {
                let mut c = nuevo_compresor();
                p.chunks(BLOQUE).map(|b| {
                    let mut v = Vec::new();
                    if apretar(&mut c, b, &mut v) { (v, true) } else { (b.to_vec(), false) }
                }).collect()
            })).collect();
            h.into_iter().map(|x| x.join().map_err(|_| mal("falló un hilo"))).collect::<Result<_, _>>()
        })?;
        for (datos, apretado) in hechos.into_iter().flatten() {
            alinear(sal, &mut pos)?;
            indice.push((pos >> corre) as u32 | if apretado { 0 } else { SIN_COMPRIMIR });
            sal.write_all(&datos).map_err(mal)?;
            pos += datos.len() as u64;
        }
        leido += largo as u64;
        avance(leido);
    }
    alinear(sal, &mut pos)?;
    indice.push((pos >> corre) as u32);
    sal.seek(SeekFrom::Start(0)).map_err(mal)?;
    let mut c = Vec::with_capacity(CABECERA as usize + indice.len() * 4);
    c.extend_from_slice(b"CISO");
    c.extend_from_slice(&(CABECERA as u32).to_le_bytes());
    c.extend_from_slice(&total.to_le_bytes());
    c.extend_from_slice(&(BLOQUE as u32).to_le_bytes());
    c.extend_from_slice(&[1, corre, 0, 0]);
    indice.iter().for_each(|x| c.extend_from_slice(&x.to_le_bytes()));
    sal.write_all(&c).map_err(mal)?;
    sal.flush().map_err(mal)?;
    Ok(huella.finalize().into())
}

/// Relee el .cso entero como lo haría el emulador y compara con la huella del original.
pub fn comprobar(cso: impl Read + Seek, total: u64, huella: &[u8; 32], cancelar: &AtomicBool, avance: &mut dyn FnMut(u64)) -> Result<(), String> {
    let mut r = Cso::abrir(cso)?;
    let mut h = Sha256::new();
    let mut b = vec![0u8; 1 << 16];
    let mut leido = 0u64;
    loop {
        if cancelar.load(SeqCst) { return Err(CANCELADO.into()) }
        let n = r.read(&mut b).map_err(mal)?;
        if n == 0 { break }
        h.update(&b[..n]);
        leido += n as u64;
        avance(leido);
    }
    if leido != total || <[u8; 32]>::from(h.finalize()) != *huella { return Err("La copia no salió igual al original; la borré".into()) }
    Ok(())
}

/// Lo que va a ocupar, mirando bloques repartidos por todo el disco. Con 10 % y 100 MB de margen.
fn calcular(iso: &mut (impl Read + Seek), total: u64) -> Result<u64, String> {
    let n = total / BLOQUE as u64;
    let muestras = n.min(512);
    let (mut c, mut b, mut v, mut suma) = (nuevo_compresor(), [0u8; BLOQUE], Vec::new(), 0u64);
    for i in 0..muestras {
        // Uno de cada tramo, no siempre el primero: un disco con dibujo regular engañaría la cuenta.
        let tramo = n / muestras;
        iso.seek(SeekFrom::Start((i * tramo + i * 7919 % tramo) * BLOQUE as u64)).map_err(mal)?;
        iso.read_exact(&mut b).map_err(mal)?;
        suma += if apretar(&mut c, &b, &mut v) { v.len() as u64 } else { BLOQUE as u64 };
    }
    iso.seek(SeekFrom::Start(0)).map_err(mal)?;
    let datos = if muestras == 0 { total } else { (total as u128 * suma as u128 / (muestras as u128 * BLOQUE as u128)) as u64 };
    Ok(datos + datos / 10 + total.div_ceil(BLOQUE as u64) * 4 + (100 << 20))
}

/// Dónde queda la copia. Se escribe con nombre «.parcial» y solo al final toma el suyo.
enum Copia {
    Ruta { parcial: std::path::PathBuf, fin: std::path::PathBuf },
    Documento(String),
}

impl Copia {
    fn abrir(&self, escribir: bool) -> Result<std::fs::File, String> {
        match self {
            Copia::Ruta { parcial, .. } if escribir => std::fs::File::create(parcial).map_err(mal),
            Copia::Ruta { parcial, .. } => std::fs::File::open(parcial).map_err(mal),
            Copia::Documento(u) if escribir => crate::play::fd(json!({ "que": "fd_escribir", "uri": u })),
            Copia::Documento(u) => crate::play::abrir_uri(u),
        }
    }
    fn borrar(&self) {
        match self {
            Copia::Ruta { parcial, .. } => { let _ = std::fs::remove_file(parcial); }
            Copia::Documento(u) => { let _ = crate::play::orden(json!({ "que": "borrar_uri", "uri": u })); }
        }
    }
    fn terminar(&self, nombre: &str) -> Result<String, String> {
        match self {
            Copia::Ruta { parcial, fin } => std::fs::rename(parcial, fin).map(|_| crate::play::uri_de(fin)).map_err(mal),
            Copia::Documento(u) => Ok(crate::play::orden(json!({ "que": "renombrar", "uri": u, "nombre": nombre }))?.as_str().unwrap_or(u).to_string()),
        }
    }
}

fn en_ruta(fin: std::path::PathBuf, libre: u64, pide: u64) -> Result<Copia, String> {
    if fin.exists() { return Err("Ya hay un .cso con ese nombre junto al juego".into()) }
    if libre < pide { return Err(format!("Faltan {} MB libres para hacer la copia. Libera espacio y prueba otra vez.", ((pide - libre) >> 20) + 1)) }
    let mut parcial = fin.clone().into_os_string();
    parcial.push(".parcial");
    Ok(Copia::Ruta { parcial: parcial.into(), fin })
}

/// Al lado del juego; si es uno abierto suelto (sin carpeta), en la carpeta de REX (`aparte`).
fn donde(uri: &str, nombre: &str, pide: u64) -> Result<(Copia, bool), String> {
    let propia = || -> Result<(std::path::PathBuf, u64), String> {
        let v = crate::play::orden(json!({ "que": "propia" }))?;
        Ok((v["ruta"].as_str().ok_or("No encuentro la carpeta de REX")?.into(), v["libre"].as_u64().unwrap_or(u64::MAX)))
    };
    if let Some(p) = crate::play::ruta_de(uri) {
        return Ok((en_ruta(p.with_extension("cso"), propia()?.1, pide)?, false));
    }
    let parcial = format!("{nombre}.parcial");
    let v = crate::play::orden(json!({ "que": "junto", "uri": uri, "nombre": nombre, "parcial": parcial, "bytes": pide }))?;
    if let Some(u) = v.as_str() { return Ok((Copia::Documento(u.to_string()), false)) }
    let (base, libre) = propia()?;
    Ok((en_ruta(base.join(nombre), libre, pide)?, true))
}

fn hacer(app: &AppHandle, uri: &str, nombre: &str) -> Result<Value, String> {
    let base = nombre.len().checked_sub(4).filter(|i| nombre.get(*i..).is_some_and(|x| x.eq_ignore_ascii_case(".iso")))
        .and_then(|i| nombre.get(..i)).filter(|b| !b.contains(['/', '\\'])).ok_or("Solo se puede con un .iso")?;
    let nuevo = format!("{base}.cso");
    let mut iso = crate::play::abrir_uri(uri)?;
    let total = iso.metadata().map_err(mal)?.len();
    if total == 0 { return Err("Ese juego está vacío".into()) }
    let pide = calcular(&mut iso, total)?;
    let (copia, aparte) = donde(uri, &nuevo, pide)?;
    let mut antes = (false, 101);
    let mut avisar = |comprobando: bool, hechos: u64| {
        let pct = hechos * 100 / total;
        if (comprobando, pct) != antes {
            antes = (comprobando, pct);
            let _ = app.emit("cso-avance", json!({ "fase": if comprobando { "comprobando" } else { "comprimiendo" }, "pct": pct }));
        }
    };
    let hilos = std::thread::available_parallelism().map_or(2, |n| n.get()).saturating_sub(1).clamp(1, 6);
    let r = (|| {
        let mut sal = BufWriter::with_capacity(1 << 20, copia.abrir(true)?);
        let huella = comprimir(&mut iso, total, &mut sal, hilos, &CANCELAR, &mut |n| avisar(false, n))?;
        sal.into_inner().map_err(mal)?.sync_all().map_err(mal)?;
        let f = copia.abrir(false)?;
        let bytes = f.metadata().map_err(mal)?.len();
        comprobar(f, total, &huella, &CANCELAR, &mut |n| avisar(true, n))?;
        Ok::<_, String>((copia.terminar(&nuevo)?, bytes))
    })();
    let (uri, bytes) = r.inspect_err(|_| copia.borrar())?;
    Ok(json!({ "uri": uri, "nombre": nuevo, "bytes": bytes, "aparte": aparte }))
}

#[tauri::command]
pub async fn play_cso_hacer(app: AppHandle, uri: String, nombre: String) -> Result<Value, String> {
    if OCUPADO.swap(true, SeqCst) { return Err("Ya hay un juego comprimiéndose".into()) }
    CANCELAR.store(false, SeqCst);
    let r = crate::play::aparte(move || hacer(&app, &uri, &nombre)).await;
    OCUPADO.store(false, SeqCst);
    r
}

#[tauri::command]
pub fn play_cso_cancelar() { CANCELAR.store(true, SeqCst); }

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Cursor;

    /// Mitad repetido (comprime), mitad ruido (va tal cual).
    fn disco(n: usize) -> Vec<u8> {
        let mut x = 0x2545_f491u32;
        (0..n).map(|i| if (i / BLOQUE) % 2 == 0 { (i % 7) as u8 } else { x ^= x << 13; x ^= x >> 17; x ^= x << 5; x as u8 }).collect()
    }
    fn ida(d: &[u8], hilos: usize) -> (Vec<u8>, [u8; 32]) {
        let mut s = Cursor::new(vec![]);
        let h = comprimir(&mut &d[..], d.len() as u64, &mut s, hilos, &AtomicBool::new(false), &mut |_| {}).unwrap();
        (s.into_inner(), h)
    }

    #[test]
    fn ida_y_vuelta() {
        for n in [1, 2047, 2048, 2049, 3 * 2048, TANDA * BLOQUE + 5000] {
            let d = disco(n);
            let (cso, h) = ida(&d, 3);
            let mut vuelta = vec![];
            Cso::abrir(Cursor::new(&cso)).unwrap().read_to_end(&mut vuelta).unwrap();
            assert_eq!(vuelta, d, "{n}");
            comprobar(Cursor::new(&cso), n as u64, &h, &AtomicBool::new(false), &mut |_| {}).unwrap();
            assert_eq!(cso, ida(&d, 1).0, "con un hilo o con varios sale igual");
        }
        let d = disco(64 * BLOQUE);
        assert!(ida(&d, 4).0.len() < d.len() * 6 / 10);
    }

    #[test]
    fn copia_danada_o_cancelada() {
        let d = disco(8 * BLOQUE);
        let (mut cso, h) = ida(&d, 2);
        let quieto = AtomicBool::new(false);
        let u = cso.len() - 10;
        cso[u] ^= 1;
        assert!(comprobar(Cursor::new(&cso), d.len() as u64, &h, &quieto, &mut |_| {}).is_err());
        let ya = AtomicBool::new(true);
        let mut s = Cursor::new(vec![]);
        assert_eq!(comprimir(&mut &d[..], d.len() as u64, &mut s, 2, &ya, &mut |_| {}), Err(CANCELADO.into()));
        assert_eq!(comprobar(Cursor::new(&ida(&d, 2).0), d.len() as u64, &h, &ya, &mut |_| {}), Err(CANCELADO.into()));
    }

    #[test]
    fn alinea_los_grandes() {
        assert_eq!(alineacion(1 << 30), 0);
        assert_eq!(alineacion(2200 << 20), 1);
        assert!(alineacion(8 << 30) >= 3);
    }

    #[test]
    fn calcula_el_espacio() {
        let d = disco(1024 * BLOQUE);
        let pide = calcular(&mut Cursor::new(&d), d.len() as u64).unwrap() - (100 << 20);
        let real = ida(&d, 2).0.len() as u64;
        assert!(pide > real && pide < d.len() as u64, "{pide} {real}");
    }
}
