//! Partidas de consola entre el celular y el PC. Lo que viaja entero es una «unidad»: la tarjeta de PS1 del
//! juego, o una carpeta de partida de PSP o de PS2 (suelta o dentro de una tarjeta .ps2 de PCSX2).
//! Este archivo es el mismo en los dos lados. Antes de escribir se vuelve a leer el destino: si ya no es lo
//! que se vio al comparar (`espera`), no se toca. De lo reemplazado siempre queda copia. Firmado: CAZU
use crate::intercambio::poner_fecha;
use crate::intercambio_psp::{self as psp, Archivos};
use rex_ps1::{guardadas, partidas, tarjeta2};
use std::path::{Path, PathBuf};

/// La unidad de PS1 (una por juego) y el único archivo que lleva.
pub const UNIDAD_PS1: &str = "tarjeta";
const ARCHIVO_PS1: &str = "tarjeta.mcr";
/// `espera` cuando en el destino no había nada.
pub const NADA: &str = "-";
pub const CAMBIO: &str = "La partida cambió mientras se pasaba: queda para la próxima vuelta.";

#[derive(Debug, Clone)]
pub enum Lugar {
    /// La tarjeta .mcr de UN juego de PS1.
    Tarjeta1 { archivo: PathBuf, copias: PathBuf },
    /// Carpetas de partida sueltas (PSP, PS2 del celular y tarjetas-carpeta de PCSX2).
    Carpetas { dir: PathBuf, temporal: PathBuf, copias: PathBuf, serie: String, contiene: bool },
    /// Una tarjeta .ps2: las carpetas van dentro.
    Tarjeta2 { archivo: PathBuf, copias: PathBuf, serie: String },
}

pub fn alnum(s: &str) -> String {
    s.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_ascii_uppercase()
}

fn es_del_juego(carpeta: &str, serie: &str, contiene: bool) -> bool {
    if !contiene {
        return psp::de_la_serie(carpeta, serie);
    }
    let s = alnum(serie);
    s.len() >= 8 && psp::carpeta_ok(carpeta) && alnum(carpeta).contains(&s)
}

fn segundos(m: &std::fs::Metadata) -> u64 {
    crate::intercambio::ms(m) / 1000
}

/// Una tarjeta que existe tiene que poder leerse: si no, no se toca ni se da por vacía.
fn tarjeta1(p: &Path) -> Result<Option<Vec<u8>>, String> {
    if !p.exists() {
        return Ok(None);
    }
    let d = std::fs::read(p).map_err(|e| format!("No pude leer la tarjeta: {e}"))?;
    if !partidas::tarjeta_buena(&d) {
        return Err("La tarjeta de PS1 está dañada: REX no la toca".into());
    }
    // Sin ninguna partida dentro cuenta como «no está».
    Ok((!guardadas::leer(guardadas::Tipo::Ps1, &d)?.is_empty()).then_some(d))
}

fn leer_tarjeta2(p: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(p).map_err(|e| format!("No pude leer la tarjeta: {e}"))
}

/// Los nombres de las unidades que hay (sin leerlas enteras).
pub fn nombres(l: &Lugar) -> Result<Vec<String>, String> {
    let mut r: Vec<String> = match l {
        Lugar::Tarjeta1 { archivo, .. } => archivo.exists().then(|| UNIDAD_PS1.to_string()).into_iter().collect(),
        Lugar::Carpetas { dir, serie, contiene, .. } => std::fs::read_dir(dir).into_iter().flatten().flatten()
            .filter(|f| f.file_type().is_ok_and(|t| t.is_dir()))
            .filter_map(|f| f.file_name().into_string().ok())
            .filter(|n| es_del_juego(n, serie, *contiene)).collect(),
        Lugar::Tarjeta2 { archivo, serie, .. } => tarjeta2::carpetas(&leer_tarjeta2(archivo)?)?.into_iter()
            .map(|c| c.0).filter(|n| es_del_juego(n, serie, true)).collect(),
    };
    r.sort();
    Ok(r)
}

/// Tamaños y fechas: si no cambiaron, la firma de la última vez sigue valiendo.
pub fn sello(l: &Lugar, nombre: &str) -> String {
    let uno = |p: &Path| std::fs::metadata(p).map(|m| format!("{}:{}", m.len(), crate::intercambio::ms(&m))).unwrap_or_default();
    match l {
        Lugar::Tarjeta1 { archivo, .. } | Lugar::Tarjeta2 { archivo, .. } => uno(archivo),
        Lugar::Carpetas { dir, .. } => {
            let mut v: Vec<String> = std::fs::read_dir(dir.join(nombre)).into_iter().flatten().flatten()
                .map(|f| format!("{}={}", f.file_name().to_string_lossy(), uno(&f.path()))).collect();
            v.sort();
            v.join("|")
        }
    }
}

/// La unidad entera y la fecha (segundos) de lo más nuevo. None = no está (o está vacía).
pub fn leer(l: &Lugar, nombre: &str) -> Result<Option<(Archivos, u64)>, String> {
    let (mut a, fecha) = match l {
        Lugar::Tarjeta1 { archivo, .. } => {
            if nombre != UNIDAD_PS1 {
                return Err("Ese nombre de partida no vale".into());
            }
            let Some(d) = tarjeta1(archivo)? else { return Ok(None) };
            (vec![(ARCHIVO_PS1.to_string(), d)], std::fs::metadata(archivo).map(|m| segundos(&m)).unwrap_or(0))
        }
        Lugar::Carpetas { dir, serie, contiene, .. } => {
            if !es_del_juego(nombre, serie, *contiene) {
                return Err("Ese nombre de partida no vale".into());
            }
            let p = dir.join(nombre);
            if !p.is_dir() {
                return Ok(None);
            }
            psp::leer(&p)?
        }
        Lugar::Tarjeta2 { archivo, serie, .. } => {
            if !es_del_juego(nombre, serie, true) {
                return Err("Ese nombre de partida no vale".into());
            }
            let t = leer_tarjeta2(archivo)?;
            let Some((_, fecha)) = tarjeta2::carpetas(&t)?.into_iter().find(|c| c.0 == nombre) else { return Ok(None) };
            (tarjeta2::sacar(&t, nombre)?, fecha)
        }
    };
    // Los índices propios de las tarjetas-carpeta de PCSX2 no son parte de la partida.
    a.retain(|x| !x.0.starts_with("_pcsx2"));
    a.sort();
    Ok((!a.iter().all(|x| x.1.is_empty())).then_some((a, fecha)))
}

/// Pone la unidad `a` (con fecha `fecha`, en segundos). `espera` = firma que se vio al comparar (`-` si no
/// había; None = celular viejo, no se mira). Devuelve la firma de lo que quedó.
pub fn poner(l: &Lugar, nombre: &str, a: &Archivos, fecha: u64, espera: Option<&str>) -> Result<String, String> {
    if a.iter().all(|x| x.1.is_empty()) {
        return Err("La partida vino vacía".into());
    }
    let nueva = psp::huella(a);
    let habia = leer(l, nombre)?.map(|x| psp::huella(&x.0));
    if habia.as_deref() == Some(nueva.as_str()) {
        return Ok(nueva);
    }
    if espera.is_some_and(|e| e != habia.as_deref().unwrap_or(NADA)) {
        return Err(CAMBIO.into());
    }
    match l {
        Lugar::Tarjeta1 { archivo, copias } => {
            let d = match &a[..] {
                [(n, d)] if n == ARCHIVO_PS1 && partidas::tarjeta_buena(d) => d,
                _ => return Err("Eso no es una tarjeta de memoria de PS1".into()),
            };
            if guardadas::leer(guardadas::Tipo::Ps1, d)?.is_empty() {
                return Err("La partida vino vacía".into());
            }
            if archivo.exists() {
                guardadas::copiar(copias, &std::fs::read(archivo).map_err(|e| e.to_string())?, "mcr")?;
            }
            partidas::escribir(archivo, d)?;
            poner_fecha(archivo, fecha * 1000);
        }
        Lugar::Carpetas { dir, temporal, copias, .. } => {
            let destino = dir.join(nombre);
            psp::reemplazar(&destino, temporal, &copias.join(nombre), a)?;
            // Al pasar solas, las copias crecerían sin fin: quedan las 20 más nuevas de cada partida.
            for (n, _) in guardadas::copias(&copias.join(nombre)).into_iter().skip(20) {
                let _ = std::fs::remove_dir_all(copias.join(nombre).join(n));
            }
            for (n, _) in a {
                poner_fecha(&destino.join(n), fecha * 1000);
            }
        }
        Lugar::Tarjeta2 { archivo, copias, .. } => {
            let t = leer_tarjeta2(archivo)?;
            let puesta = tarjeta2::meter(&t, nombre, a, fecha)?;
            guardadas::copiar(&copias.join(partidas::limpio(&archivo.file_name().unwrap_or_default().to_string_lossy())), &t, "ps2")?;
            partidas::escribir(archivo, &puesta)?;
        }
    }
    // Se vuelve a leer: es lo que se va a comparar la próxima vez.
    Ok(leer(l, nombre)?.map(|x| psp::huella(&x.0)).unwrap_or(nueva))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Una tarjeta con una partida: el primer bloque del directorio dice «en uso».
    pub(crate) fn tarjeta(marca: u8) -> Vec<u8> {
        let mut t = vec![0u8; 0x20000];
        t[0] = b'M';
        t[1] = b'C';
        for i in 1..16 {
            t[i * 128] = 0xA0;
            t[i * 128 + 8..i * 128 + 10].copy_from_slice(&[0xFF, 0xFF]);
        }
        t[128] = 0x51;
        t[132..136].copy_from_slice(&8192u32.to_le_bytes());
        t[138..150].copy_from_slice(b"BASLUS-00000");
        t[8192] = b'S';
        t[8193] = b'C';
        t[8192 + 4000] = marca;
        t
    }
    fn vacia() -> Vec<u8> {
        let mut t = tarjeta(0);
        t[128] = 0xA0;
        t
    }
    fn carpeta(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_cons_{n}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn ps1_espera_copia_y_vacias() {
        let d = carpeta("ps1");
        let l = Lugar::Tarjeta1 { archivo: d.join("j.mcr"), copias: d.join("copias") };
        let una = |m| vec![(ARCHIVO_PS1.to_string(), tarjeta(m))];
        // Sin tarjeta, o con una sin partidas: «no está».
        assert!(leer(&l, UNIDAD_PS1).unwrap().is_none());
        std::fs::write(d.join("j.mcr"), vacia()).unwrap();
        assert!(leer(&l, UNIDAD_PS1).unwrap().is_none());
        assert!(poner(&l, UNIDAD_PS1, &vec![(ARCHIVO_PS1.into(), vacia())], 0, Some(NADA)).is_err());
        let h1 = poner(&l, UNIDAD_PS1, &una(1), 1000, Some(NADA)).unwrap();
        assert_eq!(leer(&l, UNIDAD_PS1).unwrap().unwrap().1, 1000);
        // La firma esperada no coincide: no se escribe.
        assert_eq!(poner(&l, UNIDAD_PS1, &una(2), 2000, Some(NADA)), Err(CAMBIO.to_string()));
        assert_eq!(std::fs::read(d.join("j.mcr")).unwrap(), tarjeta(1));
        poner(&l, UNIDAD_PS1, &una(2), 2000, Some(&h1)).unwrap();
        assert!(guardadas::copias(&d.join("copias")).iter().any(|c| std::fs::read(d.join("copias").join(&c.0)).unwrap() == tarjeta(1)));
        // Una tarjeta rota no se da por vacía ni se pisa.
        std::fs::write(d.join("j.mcr"), b"").unwrap();
        assert!(leer(&l, UNIDAD_PS1).is_err() && poner(&l, UNIDAD_PS1, &una(3), 0, None).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn carpetas_de_ps2_y_corte_a_medias() {
        let d = carpeta("car");
        let l = Lugar::Carpetas { dir: d.join("mc"), temporal: d.join("tmp"), copias: d.join("copias"), serie: "SLUS-21328".into(), contiene: true };
        let a = |t: &str| vec![("data.bin".to_string(), t.as_bytes().to_vec())];
        let h = poner(&l, "BASLUS-21328AFS", &a("uno"), 1000, Some(NADA)).unwrap();
        // Restos de un corte a la mitad: la vuelta siguiente los quita.
        std::fs::create_dir_all(d.join("tmp")).unwrap();
        std::fs::write(d.join("tmp/data.bin"), b"a medias").unwrap();
        poner(&l, "BASLUS-21328AFS", &a("dos"), 2000, Some(&h)).unwrap();
        assert_eq!(leer(&l, "BASLUS-21328AFS").unwrap().unwrap(), (a("dos"), 2000));
        assert!(!d.join("tmp").exists());
        assert_eq!(nombres(&l).unwrap(), ["BASLUS-21328AFS"]);
        assert!(poner(&l, "BASLUS-99999", &a("x"), 0, None).is_err());
        assert!(poner(&l, "BASLUS-21328AFS", &a(""), 0, None).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// REX_PS2=<tarjeta .ps2>: del PC (tarjeta de PCSX2) al celular (carpeta suelta) y de vuelta. La corre pruebas/playstation/tarjeta2.py.
    #[test]
    fn ps2_del_pc_al_celular_y_vuelta() {
        let Ok(de) = std::env::var("REX_PS2") else { return };
        let d = carpeta("ps2pc");
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::copy(&de, d.join("Mcd001.ps2")).unwrap();
        let (serie, n) = ("SLUS-21328".to_string(), "BASLUS-21328");
        let pc = Lugar::Tarjeta2 { archivo: d.join("Mcd001.ps2"), copias: d.join("copias_pc"), serie: serie.clone() };
        let cel = Lugar::Carpetas { dir: d.join("mc0"), temporal: d.join("tmp"), copias: d.join("copias"), serie, contiene: true };
        assert_eq!(nombres(&pc).unwrap(), [n]);
        // Viaja en zip, como por el wifi.
        let viaje = |a: &Archivos| psp::desempacar(&psp::empacar(a).unwrap()).unwrap();
        let (a, fecha) = leer(&pc, n).unwrap().unwrap();
        let h = poner(&cel, n, &viaje(&a), fecha, Some(NADA)).unwrap();
        assert_eq!((h.as_str(), leer(&cel, n).unwrap().unwrap()), (psp::huella(&a).as_str(), (a.clone(), fecha)));
        // Se juega en el celular: la partida crece.
        std::fs::write(d.join("mc0").join(n).join("uno.dat"), vec![7u8; 90_001]).unwrap();
        let (b, f2) = leer(&cel, n).unwrap().unwrap();
        assert_eq!(poner(&pc, n, &viaje(&b), f2, Some(NADA)), Err(CAMBIO.to_string()));
        assert_eq!(poner(&pc, n, &viaje(&b), f2, Some(&h)).unwrap(), psp::huella(&b));
        assert_eq!(leer(&pc, n).unwrap().unwrap(), (b, f2));
        // La tarjeta de antes quedó entera en las copias.
        let c = d.join("copias_pc/Mcd001.ps2");
        assert_eq!(std::fs::read(c.join(&guardadas::copias(&c)[0].0)).unwrap(), std::fs::read(&de).unwrap());
        let _ = std::fs::remove_dir_all(&d);
    }
}
