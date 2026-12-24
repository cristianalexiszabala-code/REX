//! Dinero de GTA V en modo historia (partidas SGTA5xxxx de PC, Legacy y Enhanced) — CAZU — GPL-3.0-or-later
//! Solo toca archivos de partida del modo historia: el dinero de GTA Online está en los servidores de Rockstar.
//!
//! Formato: 0x000 versión (1) · 0x004 título UTF-16 · 0x104 huella del título · 0x108 cuerpo AES-256-ECB.
//! El cuerpo son bloques (4 letras + tamaño, big-endian) y termina en CHKS, con el largo y la suma de control.
//! El dinero está en la tabla de estadísticas de PSIN: parejas (huella del nombre, valor) ordenadas por huella.
//! REX no trae la clave de las partidas: la busca en el .exe del juego que el usuario ya tiene instalado.

use super::perfiles::{Campo, Ficha, Seccion};
use aes::cipher::{generic_array::GenericArray, BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes256;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

type Clave = [u8; 32];

pub const EXE: &str = "GTA5.exe";
pub const EXE_ENHANCED: &str = "GTA5_Enhanced.exe";
const CUERPO: usize = 0x108;
/// Tope del editor: por debajo del máximo del juego (2.147.483.647), para que seguir ganando dinero no lo desborde.
const MAX_DINERO: i32 = 2_000_000_000;
const PERSONAJES: [(&str, &str); 3] = [("SP0_TOTAL_CASH", "Michael"), ("SP1_TOTAL_CASH", "Franklin"), ("SP2_TOTAL_CASH", "Trevor")];
/// Menos parejas seguidas en orden que esto no es la tabla de estadísticas, es casualidad.
const MIN_TABLA: usize = 16;

/// SGTA50000…SGTA50015, sin extensión (los .bak son copias del propio juego).
pub fn es_partida(nombre: &str) -> bool {
    nombre.len() == 9 && nombre.to_ascii_uppercase().starts_with("SGTA5") && nombre[5..].bytes().all(|b| b.is_ascii_digit())
}

/// Carpeta de partidas: Documentos\Rockstar Games\<juego>\Profiles\<perfil>. Con varios perfiles, el último usado.
pub fn carpeta_partidas(enhanced: bool) -> Option<PathBuf> {
    let juego = if enhanced { "GTAV Enhanced" } else { "GTA V" };
    let perfiles = dirs::document_dir()?.join("Rockstar Games").join(juego).join("Profiles");
    Some(perfil_reciente(&perfiles).unwrap_or(perfiles))
}

fn perfil_reciente(perfiles: &Path) -> Option<PathBuf> {
    fs::read_dir(perfiles)
        .ok()?
        .flatten()
        .filter_map(|p| {
            let ultima = fs::read_dir(p.path())
                .ok()?
                .flatten()
                .filter(|a| es_partida(&a.file_name().to_string_lossy()))
                .filter_map(|a| a.metadata().ok()?.modified().ok())
                .max()?;
            Some((ultima, p.path()))
        })
        .max()
        .map(|x| x.1)
}

/// Nombre que muestra el juego (última misión y porcentaje). Va sin cifrar.
pub fn titulo(ruta: &Path) -> Option<String> {
    use std::io::Read;
    let mut b = [0u8; 0x104];
    fs::File::open(ruta).ok()?.read_exact(&mut b).ok()?;
    let letras: Vec<u16> = b[4..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|&c| c != 0).collect();
    let t = String::from_utf16_lossy(&letras).trim().to_string();
    (!t.is_empty()).then_some(t)
}

/// Huella «uno a uno» de Jenkins. La suma de control usa los bytes con signo.
fn jenkins(semilla: u32, datos: impl Iterator<Item = u32>) -> u32 {
    let mut h = semilla;
    for b in datos {
        h = h.wrapping_add(b);
        h = h.wrapping_add(h << 10);
        h ^= h >> 6;
    }
    h = h.wrapping_add(h << 3);
    h ^= h >> 11;
    h.wrapping_add(h << 15)
}

fn huella(nombre: &str) -> u32 {
    jenkins(0, nombre.bytes().map(|b| b.to_ascii_lowercase() as u32))
}

fn be(d: &[u8], i: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(i..i + 4)?.try_into().ok()?))
}

fn cifrar(datos: &mut [u8], clave: &Clave) {
    let c = Aes256::new(clave.into());
    datos.chunks_exact_mut(16).for_each(|b| c.encrypt_block(GenericArray::from_mut_slice(b)));
}

fn descifrar(datos: &mut [u8], clave: &Clave) {
    let c = Aes256::new(clave.into());
    datos.chunks_exact_mut(16).for_each(|b| c.decrypt_block(GenericArray::from_mut_slice(b)));
}

/// Una partida descifrada y comprobada.
struct Partida {
    cuerpo: Vec<u8>,
    /// Dónde empieza CHKS y dónde está el dinero de cada personaje.
    chks: usize,
    dinero: [usize; 3],
}

/// Suma de control del juego: hasta el final de CHKS, con sus campos de largo y suma en cero.
fn suma(cuerpo: &[u8], chks: usize, fin: usize) -> u32 {
    jenkins(
        0x3FAC_7125,
        cuerpo[..fin].iter().enumerate().map(|(i, &b)| if (chks + 8..chks + 16).contains(&i) { 0 } else { b as i8 as u32 }),
    )
}

impl Partida {
    fn abrir(archivo: &[u8], clave: &Clave) -> Result<Partida, String> {
        let mut cuerpo = cifrado(archivo)?.to_vec();
        descifrar(&mut cuerpo, clave);
        let (mut i, mut psin) = (0, None);
        let chks = loop {
            let largo = be(&cuerpo, i + 4).unwrap_or(0) as usize;
            if largo < 8 || largo > cuerpo.len() - i {
                return Err("No pude leer la partida: no tiene el formato que REX conoce. No se tocó nada.".into());
            }
            match &cuerpo[i..i + 4] {
                b"PSIN" => psin = Some((i + 8, i + largo)),
                b"CHKS" => break i,
                _ => {}
            }
            i += largo;
        };
        let fin = chks + be(&cuerpo, chks + 4).unwrap_or(0) as usize;
        if fin < chks + 16 || be(&cuerpo, chks + 8) != Some(fin as u32) || be(&cuerpo, chks + 12) != Some(suma(&cuerpo, chks, fin)) {
            return Err("Esta partida está dañada (su suma de control no cuadra). REX no la toca: prueba con otra.".into());
        }
        let (a, b) = psin.ok_or("La partida no tiene datos del jugador.")?;
        let dinero = tabla(&cuerpo[..b], a).ok_or("No encontré el dinero en esta partida. Puede ser de una versión del juego que REX aún no conoce.")?;
        Ok(Partida { cuerpo, chks, dinero })
    }

    fn valor(&self, n: usize) -> i32 {
        be(&self.cuerpo, self.dinero[n]).unwrap_or(0) as i32
    }

    /// Archivo listo para escribir: misma cabecera, suma de control nueva y cuerpo cifrado.
    fn cerrar(&self, original: &[u8], clave: &Clave) -> Vec<u8> {
        let mut c = self.cuerpo.clone();
        let fin = be(&c, self.chks + 8).unwrap_or(0) as usize;
        let s = suma(&c, self.chks, fin);
        c[self.chks + 12..self.chks + 16].copy_from_slice(&s.to_be_bytes());
        cifrar(&mut c, clave);
        [&original[..CUERPO], &c].concat()
    }
}

fn cifrado(archivo: &[u8]) -> Result<&[u8], String> {
    if archivo.len() < CUERPO + 32 || (archivo.len() - CUERPO) % 16 != 0 || be(archivo, 0) != Some(1) {
        return Err("No parece una partida del modo historia de GTA V para PC.".into());
    }
    Ok(&archivo[CUERPO..])
}

/// Posición del dinero de los tres personajes en la tabla de estadísticas.
/// La huella puede salir en otro sitio por casualidad: vale el tramo ordenado más largo.
fn tabla(d: &[u8], desde: usize) -> Option<[usize; 3]> {
    let h = PERSONAJES.map(|p| huella(p.0));
    let mut mejor: Option<(usize, [usize; 3])> = None;
    for i in desde..d.len().saturating_sub(7) {
        if be(d, i) != Some(h[0]) {
            continue;
        }
        let (mut a, mut z) = (i, i);
        while a >= desde + 8 && be(d, a - 8).is_some_and(|x| x != 0 && Some(x) < be(d, a)) {
            a -= 8;
        }
        while z + 16 <= d.len() && be(d, z + 8) > be(d, z) {
            z += 8;
        }
        let n = (z - a) / 8 + 1;
        let donde = h.map(|x| (a..=z).step_by(8).find(|&p| be(d, p) == Some(x)).map(|p| p + 4));
        if let [Some(m), Some(f), Some(t)] = donde {
            if n >= MIN_TABLA && mejor.is_none_or(|b| n > b.0) {
                mejor = Some((n, [m, f, t]));
            }
        }
    }
    mejor.map(|b| b.1)
}

/// Busca en el .exe los 32 bytes que descifran el principio de la partida («PSIN»).
/// Primero las posiciones múltiplo de 16 (lo normal) y luego las demás múltiplo de 4.
fn buscar_clave(exe: &[u8], archivo: &[u8]) -> Option<Clave> {
    let primero: [u8; 16] = cifrado(archivo).ok()?[..16].try_into().ok()?;
    let hilos = std::thread::available_parallelism().map_or(2, |n| n.get());
    let sirve = |i: usize| -> Option<Clave> {
        let k: Clave = exe.get(i..i + 32)?.try_into().ok()?;
        // Zonas vacías o de relleno: no son una clave.
        if k[..4] == k[4..8] && k[..8] == k[8..16] {
            return None;
        }
        let mut b = primero;
        descifrar(&mut b, &k);
        (b.starts_with(b"PSIN") && Partida::abrir(archivo, &k).is_ok()).then_some(k)
    };
    let pasada = |paso: usize, salta: Option<usize>| -> Option<Clave> {
        let hallada = Mutex::new(None);
        let listo = AtomicBool::new(false);
        std::thread::scope(|s| {
            for h in 0..hilos {
                let (hallada, listo, sirve) = (&hallada, &listo, &sirve);
                s.spawn(move || {
                    for i in (h * paso..exe.len()).step_by(paso * hilos) {
                        if salta.is_some_and(|x| i % x == 0) {
                            continue;
                        }
                        if listo.load(Ordering::Relaxed) {
                            return;
                        }
                        if let Some(k) = sirve(i) {
                            *hallada.lock().unwrap() = Some(k);
                            listo.store(true, Ordering::Relaxed);
                        }
                    }
                });
            }
        });
        hallada.into_inner().unwrap()
    };
    pasada(16, None).or_else(|| pasada(4, Some(16)))
}

/// Clave ya encontrada en cada .exe, solo en memoria: REX no la guarda en el disco.
static CLAVES: Mutex<Vec<(PathBuf, Clave)>> = Mutex::new(Vec::new());

fn clave(juego: &Path, archivo: &[u8]) -> Result<Clave, String> {
    cifrado(archivo)?;
    let exe = [EXE_ENHANCED, EXE].iter().map(|n| juego.join(n)).find(|p| p.is_file()).ok_or("No encuentro el .exe de GTA V en la carpeta del juego.")?;
    if let Some((_, k)) = CLAVES.lock().unwrap().iter().find(|c| c.0 == exe) {
        return Ok(*k);
    }
    let datos = fs::read(&exe).map_err(|e| format!("No pude leer {}: {e}", exe.display()))?;
    let k = buscar_clave(&datos, archivo).ok_or(
        "No pude abrir esta partida con tu instalación de GTA V. Puede estar dañada o ser de otra versión del juego (Legacy y Enhanced van aparte). No se tocó nada.",
    )?;
    CLAVES.lock().unwrap().push((exe, k));
    Ok(k)
}

pub fn ficha(archivo: &[u8], juego: &Path, nombre: &str) -> Result<Ficha, String> {
    let p = Partida::abrir(archivo, &clave(juego, archivo)?)?;
    let campos = PERSONAJES
        .iter()
        .enumerate()
        .map(|(i, (stat, quien))| Campo {
            clave: stat.to_string(),
            nombre: format!("Dinero de {quien}"),
            valor: p.valor(i) as f64,
            min: 0.0,
            max: MAX_DINERO.max(p.valor(i)) as f64,
            entero: true,
        })
        .collect();
    Ok(Ficha {
        perfil: nombre.into(),
        secciones: vec![Seccion {
            titulo: "💵 Dinero".into(),
            explica: "🧪 Función nueva, sin probar aún con todas las versiones del juego: empieza por una partida que no te importe. Dinero de cada personaje en el modo historia. Cierra GTA V antes de guardar y luego carga esta misma partida desde «Cargar partida». Si el juego vuelve a mostrar el dinero de antes, apaga la copia en la nube de las partidas en el Launcher de Rockstar (o en Steam) y repite el cambio. GTA Online no se toca: ese dinero está en los servidores de Rockstar y cambiarlo es motivo de baneo.".into(),
            campos,
        }],
    })
}

pub fn aplicar(archivo: &[u8], cambios: &HashMap<String, f64>, juego: &Path) -> Result<(Vec<u8>, Vec<String>), String> {
    aplicar_con(archivo, cambios, &clave(juego, archivo)?)
}

fn aplicar_con(archivo: &[u8], cambios: &HashMap<String, f64>, clave: &Clave) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut p = Partida::abrir(archivo, clave)?;
    let mut hecho = Vec::new();
    for (i, (stat, quien)) in PERSONAJES.iter().enumerate() {
        let antes = p.valor(i);
        let Some(nuevo) = cambios.get(*stat).filter(|n| n.is_finite()) else { continue };
        let nuevo = nuevo.round().clamp(0.0, MAX_DINERO.max(antes) as f64) as i32;
        if nuevo != antes {
            let d = p.dinero[i];
            p.cuerpo[d..d + 4].copy_from_slice(&nuevo.to_be_bytes());
            hecho.push(format!("Dinero de {quien}: {antes} → {nuevo}"));
        }
    }
    let bytes = p.cerrar(archivo, clave);
    let q = Partida::abrir(&bytes, clave)?;
    if bytes.len() != archivo.len() || (0..3).any(|i| q.valor(i) != p.valor(i)) {
        return Err("La comprobación final falló; no se escribió nada".into());
    }
    Ok((bytes, hecho))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const DINERO: [i32; 3] = [1500, 32_000, 7];

    fn clave_prueba() -> Clave {
        std::array::from_fn(|i| (i as u8).wrapping_mul(73).wrapping_add(41))
    }

    /// Partida inventada con el mismo formato que las del juego.
    fn partida() -> Vec<u8> {
        let mut stats: Vec<(u32, u32)> = (0..200).map(|i| (huella(&format!("OTRA_{i}")), i)).collect();
        stats.extend(PERSONAJES.iter().zip(DINERO).map(|(p, d)| (huella(p.0), d as u32)));
        stats.sort();
        let mut datos = huella(PERSONAJES[0].0).to_be_bytes().to_vec(); // la huella suelta, que no es la tabla
        datos.extend([0xF0; 24]);
        stats.iter().for_each(|(h, v)| datos.extend([h.to_be_bytes(), v.to_be_bytes()].concat()));
        datos.extend([0; 24]);
        let mut c = Vec::new();
        for (id, d) in [(b"PSIN", &datos[..]), (b"PMAP", &[9; 12]), (b"CHKS", &[0; 12])] {
            c.extend(id);
            c.extend((d.len() as u32 + 8).to_be_bytes());
            c.extend(d);
        }
        let (fin, chks) = (c.len(), c.len() - 20);
        c[chks + 8..chks + 12].copy_from_slice(&(fin as u32).to_be_bytes());
        let s = suma(&c, chks, fin);
        c[chks + 12..chks + 16].copy_from_slice(&s.to_be_bytes());
        c.resize(fin.next_multiple_of(16), 0);
        cifrar(&mut c, &clave_prueba());
        let mut f = vec![0u8; CUERPO];
        f[3] = 1;
        for (i, u) in "Autoguardado (38,4%)".encode_utf16().enumerate() {
            f[4 + i * 2..6 + i * 2].copy_from_slice(&u.to_le_bytes());
        }
        f[0x104..0x108].copy_from_slice(&[1, 2, 3, 4]);
        f.extend(c);
        f
    }

    #[test]
    fn huellas_conocidas() {
        assert_eq!(huella("adder"), 0xB779_A091); // modelo de coche muy documentado
        assert_eq!(huella("ADDER"), huella("adder"));
    }

    #[test]
    fn reconoce_las_partidas() {
        assert!(es_partida("SGTA50000") && es_partida("SGTA50015"));
        for n in ["SGTA50000.bak", "PGTA50000", "SGTA5000", "SGTA5000ñ", "cfg.dat", "SGTA50000.rextmp"] {
            assert!(!es_partida(n), "{n}");
        }
    }

    #[test]
    fn cambia_solo_el_dinero_pedido() {
        let (f, k) = (partida(), clave_prueba());
        let antes = Partida::abrir(&f, &k).unwrap();
        assert_eq!([0, 1, 2].map(|i| antes.valor(i)), DINERO);
        // Sin cambios, el archivo sale idéntico.
        assert_eq!(aplicar_con(&f, &HashMap::new(), &k).unwrap(), (f.clone(), vec![]));
        let (nuevo, hecho) = aplicar_con(&f, &HashMap::from([("SP1_TOTAL_CASH".into(), 5e12), ("OTRA_1".into(), 9.0)]), &k).unwrap();
        assert_eq!(hecho, ["Dinero de Franklin: 32000 → 2000000000"]);
        let despues = Partida::abrir(&nuevo, &k).unwrap();
        assert_eq!([0, 1, 2].map(|i| despues.valor(i)), [1500, MAX_DINERO, 7]);
        assert_eq!(nuevo[..CUERPO], f[..CUERPO]);
        let (d, c) = (antes.dinero[1], antes.chks);
        for (i, (a, b)) in antes.cuerpo.iter().zip(&despues.cuerpo).enumerate() {
            assert!(a == b || (d..d + 4).contains(&i) || (c + 12..c + 16).contains(&i), "cambió el byte {i}");
        }
    }

    #[test]
    fn no_toca_partidas_danadas() {
        let (mut f, k) = (partida(), clave_prueba());
        f[CUERPO + 200] ^= 1;
        assert!(Partida::abrir(&f, &k).is_err());
        assert!(Partida::abrir(&f[..CUERPO + 40], &k).is_err());
        assert!(Partida::abrir(b"hola", &k).is_err());
        assert!(Partida::abrir(&partida(), &[7; 32]).is_err());
    }

    /// Todo el camino: carpeta del juego con un .exe que lleva la clave dentro.
    #[test]
    fn saca_la_clave_del_exe() {
        let f = partida();
        for lugar in [4096usize, 50_004] {
            let d = std::env::temp_dir().join(format!("rex_prueba_gtav_{lugar}"));
            fs::create_dir_all(&d).unwrap();
            let mut exe: Vec<u8> = (0..100_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
            exe[lugar..lugar + 32].copy_from_slice(&clave_prueba());
            fs::write(d.join(EXE), &exe).unwrap();
            let ficha = ficha(&f, &d, "GTA V").unwrap();
            assert_eq!(ficha.secciones[0].campos[2].valor, 7.0);
            let r = aplicar(&f, &HashMap::from([("SP2_TOTAL_CASH".into(), 1_000_000.0)]), &d).unwrap();
            assert_eq!(r.1, ["Dinero de Trevor: 7 → 1000000"]);
            fs::write(d.join("SGTA50015"), &f).unwrap();
            assert_eq!(titulo(&d.join("SGTA50015")).as_deref(), Some("Autoguardado (38,4%)"));
            let _ = fs::remove_dir_all(&d);
        }
        assert!(buscar_clave(&vec![3; 4096], &f).is_none());
    }
}
