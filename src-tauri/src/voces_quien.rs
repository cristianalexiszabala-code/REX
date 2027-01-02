// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Quién habla, para el doblaje: cada personaje recibe una voz al azar, se queda con ella y se recuerda
//! por juego. Solo se guardan huellas de voz (números) y la voz puesta: nada de sonido ni de texto.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

/// (voz del modelo, es de mujer).
const VOCES: [(u8, bool); 10] = [(4, true), (2, true), (0, true), (3, true), (1, true), (6, false), (9, false), (7, false), (8, false), (5, false)];
/// Parecido (coseno) desde el que es la misma persona. Medido con música encima: 98 % de aciertos.
const ES_EL: f32 = 0.45;
/// Para una frase corta basta menos.
const CORTA_ES_EL: f32 = 0.30;
const MAXIMO: usize = 40;

#[derive(Serialize, Deserialize)]
struct Personaje {
    /// Suma de las huellas; se compara normalizada.
    huella: Vec<f32>,
    frases: u32,
    voz: u8,
}

#[derive(Default)]
struct Gente {
    lista: Vec<Personaje>,
    /// Los 2 últimos que hablaron, el más reciente primero. No se guarda.
    ultimos: Vec<usize>,
}

fn coseno(a: &[f32], b: &[f32]) -> f32 {
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (x, y) in a.iter().zip(b) {
        ab += x * y;
        aa += x * x;
        bb += y * y;
    }
    ab / (aa * bb).sqrt().max(1e-9)
}

impl Gente {
    /// Al azar entre las menos usadas de ese sexo, quitando las de los 2 últimos que hablaron. `menos`: el personaje que la pide.
    fn voz_libre(&self, mujer: bool, menos: Option<usize>, azar: u64) -> u8 {
        let recientes: Vec<u8> = self.ultimos.iter().filter(|&&i| Some(i) != menos).map(|&i| self.lista[i].voz).collect();
        let usos = |v: u8| self.lista.iter().enumerate().filter(|(i, p)| Some(*i) != menos && p.voz == v).count();
        let pueden: Vec<u8> = VOCES.iter().filter(|v| v.1 == mujer && !recientes.contains(&v.0)).map(|v| v.0).collect();
        let poco = pueden.iter().map(|&v| usos(v)).min().unwrap_or(0);
        let mejores: Vec<u8> = pueden.into_iter().filter(|&v| usos(v) == poco).collect();
        // Con 5 voces y 2 quitadas siempre queda alguna.
        mejores[(azar % mejores.len() as u64) as usize]
    }

    fn hablo(&mut self, i: usize) {
        self.ultimos.retain(|&x| x != i);
        self.ultimos.insert(0, i);
        self.ultimos.truncate(2);
    }

    /// Índice del personaje que dijo la frase. None solo si no hay huella y aún no hay nadie.
    fn quien(&mut self, huella: Option<&[f32]>, tono: Option<f32>, segundos: f32, azar: u64) -> Option<usize> {
        let Some(h) = huella else { return self.ultimos.first().copied() };
        let mejor = (0..self.lista.len())
            .map(|i| (i, coseno(&self.lista[i].huella, h)))
            .max_by(|a, b| a.1.total_cmp(&b.1));
        let corta = segundos < 1.0;
        let i = match mejor {
            Some((i, s)) if s >= ES_EL => {
                let p = &mut self.lista[i];
                if !corta && p.frases < 50 && p.huella.len() == h.len() {
                    p.huella.iter_mut().zip(h).for_each(|(a, b)| *a += b);
                    p.frases += 1;
                }
                i
            }
            // Una frase corta no crea personaje.
            Some((i, s)) if corta => {
                if s >= CORTA_ES_EL { i } else { self.ultimos.first().copied().unwrap_or(i) }
            }
            _ => {
                if self.lista.len() >= MAXIMO {
                    self.quitar_el_que_menos_habla();
                }
                let mujer = tono.map_or(azar & 1 == 0, |t| t >= 165.0);
                let voz = self.voz_libre(mujer, None, azar >> 1);
                self.lista.push(Personaje { huella: h.to_vec(), frases: 1, voz });
                self.lista.len() - 1
            }
        };
        self.hablo(i);
        Some(i)
    }

    fn quitar_el_que_menos_habla(&mut self) {
        let Some(i) = (0..self.lista.len()).min_by_key(|&i| self.lista[i].frases) else { return };
        self.lista.remove(i);
        self.ultimos.retain(|&x| x != i);
        self.ultimos.iter_mut().for_each(|x| *x -= usize::from(*x > i));
    }

    /// `pref`: "auto" (una por personaje), "mujer", "hombre" o el número de una voz para todos.
    fn voz(&mut self, huella: Option<&[f32]>, tono: Option<f32>, segundos: f32, pref: &str, azar: u64) -> u8 {
        if let Some(n) = pref.parse::<u8>().ok().filter(|n| *n < 10) {
            return n;
        }
        let forzada = match pref {
            "mujer" => Some(true),
            "hombre" => Some(false),
            _ => None,
        };
        let tono = match forzada {
            Some(mujer) => Some(if mujer { 200.0 } else { 100.0 }),
            None => tono,
        };
        let Some(i) = self.quien(huella, tono, segundos, azar) else {
            let mujer = tono.map_or(azar & 1 == 0, |t| t >= 165.0);
            return self.voz_libre(mujer, None, azar >> 1);
        };
        // Se pidió un sexo y este personaje tenía del otro.
        if let Some(mujer) = forzada {
            if !VOCES.iter().any(|v| v.0 == self.lista[i].voz && v.1 == mujer) {
                self.lista[i].voz = self.voz_libre(mujer, Some(i), azar >> 1);
            }
        }
        self.lista[i].voz
    }
}

// ─────────────── lo recordado ───────────────

struct Recuerdo {
    /// Archivo del juego que se tiene en memoria; None = juego sin ruta, no se guarda.
    archivo: Option<PathBuf>,
    gente: Gente,
    sucio: bool,
}

static RECUERDO: Mutex<Option<Recuerdo>> = Mutex::new(None);

fn recuerdo() -> MutexGuard<'static, Option<Recuerdo>> {
    RECUERDO.lock().unwrap_or_else(|e| e.into_inner())
}

/// Donde se recuerdan los personajes del juego `exe`. `datos` = la carpeta de datos de REX.
pub(crate) fn archivo(datos: &Path, exe: &Path) -> PathBuf {
    let s = <sha2::Sha256 as sha2::Digest>::digest(exe.to_string_lossy().to_lowercase().as_bytes());
    let hash: String = s.iter().take(8).map(|x| format!("{x:02x}")).collect();
    datos.join("voces_personajes").join(format!("{hash}.json"))
}

fn escribir(r: &mut Recuerdo) {
    let (true, Some(a)) = (r.sucio, &r.archivo) else { return };
    if let (Some(dir), Ok(j)) = (a.parent(), serde_json::to_vec(&r.gente.lista)) {
        if std::fs::create_dir_all(dir).is_ok() && std::fs::write(a, j).is_ok() {
            r.sucio = false;
        }
    }
}

/// Un archivo roto es empezar de cero.
fn leer(archivo: Option<&Path>) -> Gente {
    let lista: Vec<Personaje> = archivo.and_then(|a| std::fs::read(a).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let sano = lista.len() <= MAXIMO && lista.iter().all(|p| p.voz < 10);
    Gente { lista: if sano { lista } else { Vec::new() }, ultimos: Vec::new() }
}

/// La voz para una frase.
pub(crate) fn voz(archivo: Option<&Path>, huella: Option<&[f32]>, tono: Option<f32>, segundos: f32, pref: &str) -> u8 {
    let mut azar = [0u8; 8];
    let _ = getrandom::getrandom(&mut azar);
    let mut g = recuerdo();
    if g.as_ref().is_none_or(|r| r.archivo.as_deref() != archivo) {
        if let Some(r) = g.as_mut() {
            escribir(r);
        }
        *g = Some(Recuerdo { archivo: archivo.map(Path::to_path_buf), gente: leer(archivo), sucio: false });
    }
    let r = g.as_mut().expect("recién puesto");
    r.sucio = true;
    r.gente.voz(huella, tono, segundos, pref, u64::from_le_bytes(azar))
}

/// Al parar la escucha o cerrar el juego.
pub(crate) fn guardar() {
    if let Some(r) = recuerdo().as_mut() {
        escribir(r);
    }
}

/// «Repartir las voces otra vez»: olvida los personajes de todos los juegos.
pub(crate) fn repartir(datos: &Path) -> std::io::Result<()> {
    let mut g = recuerdo();
    *g = None;
    match std::fs::remove_dir_all(datos.join("voces_personajes")) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Huellas bien distintas entre sí.
    fn h(i: usize) -> Vec<f32> {
        (0..64).map(|k| f32::from(k == i)).collect()
    }

    fn mujer(v: u8) -> bool {
        VOCES.iter().any(|x| x.0 == v && x.1)
    }

    #[test]
    fn cada_uno_conserva_su_voz() {
        let mut g = Gente::default();
        let ana = g.voz(Some(&h(1)), Some(220.0), 2.0, "auto", 12345);
        let luis = g.voz(Some(&h(2)), Some(100.0), 2.0, "auto", 999);
        assert!(mujer(ana) && !mujer(luis));
        // Aunque otro día suene más grave.
        assert_eq!(g.voz(Some(&h(1)), Some(120.0), 2.0, "auto", 7), ana);
        assert_eq!(g.voz(Some(&h(2)), None, 2.0, "auto", 8), luis);
        assert_eq!(g.lista.len(), 2);
        assert_eq!(g.voz(Some(&h(2)), None, 2.0, "3", 8), 3);
    }

    #[test]
    fn seguidos_no_suenan_igual_y_se_reparten() {
        for semilla in 0..200u64 {
            let mut g = Gente::default();
            let voces: Vec<u8> = (0..12).map(|i| g.voz(Some(&h(i)), Some(220.0), 2.0, "auto", semilla.wrapping_mul(0x9e3779b97f4a7c15) + i as u64)).collect();
            assert!(voces.windows(3).all(|w| w[0] != w[1] && w[1] != w[2] && w[0] != w[2]), "{voces:?}");
            let mut primeras = voces[..5].to_vec();
            primeras.sort();
            assert_eq!(primeras, [0, 1, 2, 3, 4], "{voces:?}");
        }
    }

    #[test]
    fn una_frase_corta_no_crea_personaje() {
        let mut g = Gente::default();
        assert_eq!(g.quien(Some(&h(1)), None, 0.5, 0), Some(0));
        g.quien(Some(&h(2)), None, 2.0, 1);
        assert_eq!(g.quien(Some(&h(3)), None, 0.5, 2), Some(1));
        let mut parecida = h(1);
        parecida[5] = 2.5; // coseno 0.37
        assert_eq!(g.quien(Some(&parecida), None, 0.5, 2), Some(0));
        assert_eq!(g.lista.len(), 2);
        assert_eq!(g.lista[0].frases, 1);
        assert_eq!(g.quien(None, None, 2.0, 3), Some(0));
    }

    #[test]
    fn no_pasa_de_cuarenta_y_se_va_el_que_menos_habla() {
        let mut g = Gente::default();
        for i in 0..40 {
            g.quien(Some(&h(i)), None, 2.0, i as u64);
            g.quien(Some(&h(i)), None, 2.0, i as u64);
        }
        g.lista[7].frases = 1;
        g.quien(Some(&h(50)), None, 2.0, 3);
        assert_eq!(g.lista.len(), 40);
        assert!(g.lista.iter().all(|p| coseno(&p.huella, &h(7)) < 0.5));
        assert_eq!(g.ultimos, [39, 38]);
    }

    #[test]
    fn obligar_el_sexo() {
        let mut g = Gente::default();
        let v = g.voz(Some(&h(1)), Some(220.0), 2.0, "hombre", 5);
        assert!(!mujer(v));
        assert_eq!(g.voz(Some(&h(1)), Some(220.0), 2.0, "hombre", 6), v);
        assert!(mujer(g.voz(Some(&h(1)), None, 2.0, "mujer", 6)));
    }

    #[test]
    fn se_recuerda_por_juego() {
        let d = std::env::temp_dir().join(format!("rex_quien_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let (a, b) = (archivo(&d, Path::new("C:/Juegos/A.exe")), archivo(&d, Path::new("C:/Juegos/B.exe")));
        assert_ne!(a, b);
        let v = voz(Some(&a), Some(&h(1)), Some(220.0), 2.0, "auto");
        guardar();
        voz(Some(&b), Some(&h(2)), Some(100.0), 2.0, "auto");
        assert_eq!(voz(Some(&a), Some(&h(1)), Some(100.0), 2.0, "auto"), v);
        std::fs::write(&b, b"roto").unwrap();
        assert!(leer(Some(&b)).lista.is_empty());
        repartir(&d).unwrap();
        assert!(!a.exists() && recuerdo().is_none());
        repartir(&d).unwrap();
    }
}
