//! El hilo que no estorba al juego: lee de la gráfica lo que pidió el gancho, le saca el nombre,
//! busca la mejorada, la sube y anota las que no conoce.
use crate::formato::{bloque, fila, guardar, leer, nombre, Cabeza};
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Mutex, OnceLock};

pub struct Ajustes {
    pub hd: PathBuf,
    /// Memoria de la gráfica que se puede gastar en mejoradas.
    pub tope: u64,
    /// Disco que se puede gastar anotando imágenes nuevas (0 = no anotar).
    pub vistas: u64,
    /// Filtro anisotrópico (2 a 16) para suelos y paredes; 0 = no tocar.
    pub filtro: u32,
}

/// rex_hd/gancho.txt junto a la .dll. Sin él, el gancho no hace nada.
pub fn ajustes() -> Option<&'static Ajustes> {
    static A: OnceLock<Option<Ajustes>> = OnceLock::new();
    A.get_or_init(|| {
        let hd = std::env::current_exe().ok()?.parent()?.join("rex_hd");
        let t = std::fs::read_to_string(hd.join("gancho.txt")).ok()?;
        let n = |k: &str| t.lines().find_map(|l| l.trim().strip_prefix(k)?.trim().strip_prefix('=')?.trim().parse::<u64>().ok()).unwrap_or(0) << 20;
        Some(Ajustes { tope: n("memoria"), vistas: n("vistas"), filtro: (n("filtro") >> 20).min(16) as u32, hd })
    }).as_ref()
}

/// Lo que se ve desde REX: si el gancho funcionó con este juego y qué hizo.
#[derive(Default)]
pub struct Cuentas { pub miradas: AtomicUsize, pub puestas: AtomicUsize, pub anotadas: AtomicUsize, pub filtros: AtomicUsize, pub gastada: AtomicU64 }
pub static CUENTAS: Cuentas = Cuentas { miradas: AtomicUsize::new(0), puestas: AtomicUsize::new(0), anotadas: AtomicUsize::new(0), filtros: AtomicUsize::new(0), gastada: AtomicU64::new(0) };

pub fn anotar_estado(extra: &str) {
    let Some(a) = ajustes() else { return };
    let c = &CUENTAS;
    let _ = std::fs::write(a.hd.join("estado.txt"), format!("gancho=1\nmiradas={}\npuestas={}\nanotadas={}\nmemoria={}\nfiltros={}\n{extra}", c.miradas.load(Relaxed), c.puestas.load(Relaxed), c.anotadas.load(Relaxed), c.gastada.load(Relaxed) >> 20, c.filtros.load(Relaxed)));
}

/// Cuenta un filtro cambiado. El primero despierta al taller, que lo deja en estado.txt.
pub fn filtrado() {
    if CUENTAS.filtros.fetch_add(1, Relaxed) == 0 { encargar(Box::new(|_| {})); }
}

/// Por dónde va, solo si se pide (REX_TRAZA=1): para saber en qué paso se cerró un juego.
pub fn traza(que: &str) {
    static SI: OnceLock<bool> = OnceLock::new();
    if *SI.get_or_init(|| std::env::var_os("REX_TRAZA").is_some()) { eprintln!("gancho: {que}"); }
}

/// Una imagen leída de la gráfica, todavía con el relleno que le pone cada fila.
pub struct Leida { pub c: Cabeza, pub datos: *const u8, pub paso: usize }
unsafe impl Send for Leida {}

impl Leida {
    fn limpia(&self) -> Option<Vec<u8>> {
        let (f, n) = fila(self.c.ancho, self.c.alto, self.c.formato)?;
        if self.paso < f { return None; }
        let mut v = Vec::with_capacity(f * n);
        for i in 0..n { v.extend_from_slice(unsafe { std::slice::from_raw_parts(self.datos.add(i * self.paso), f) }); }
        Some(v)
    }
}

type Tarea = Box<dyn FnOnce(&mut Libro) + Send>;
pub struct Libro { vistas: HashSet<String>, gastado: u64, ultimo: std::time::Instant }

pub fn encargar(t: Tarea) {
    static C: OnceLock<Mutex<Sender<Tarea>>> = OnceLock::new();
    let c = C.get_or_init(|| {
        let (tx, rx) = channel::<Tarea>();
        let _ = std::thread::Builder::new().name("rex-texturas".into()).spawn(move || {
            let mut l = Libro::nuevo();
            anotar_estado("");
            let (mut nuevo, mut filtros) = (false, 0);
            loop {
                match rx.recv_timeout(std::time::Duration::from_millis(1000)) {
                    Ok(t) => { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| t(&mut l))); nuevo = true; }
                    Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                    Err(_) => return,
                }
                let f = CUENTAS.filtros.load(Relaxed);
                nuevo |= std::mem::replace(&mut filtros, f) != f;
                if nuevo && l.ultimo.elapsed().as_millis() >= 900 { l.ultimo = std::time::Instant::now(); nuevo = false; anotar_estado(""); }
            }
        });
        Mutex::new(tx)
    });
    let _ = c.lock().unwrap_or_else(|p| p.into_inner()).send(t);
}

impl Libro {
    fn nuevo() -> Libro {
        let mut l = Libro { vistas: HashSet::new(), gastado: 0, ultimo: std::time::Instant::now() };
        if let Some(a) = ajustes() {
            for e in std::fs::read_dir(a.hd.join("vistas")).into_iter().flatten().flatten() {
                l.gastado += e.metadata().map_or(0, |m| m.len());
                l.vistas.insert(e.path().file_stem().unwrap_or_default().to_string_lossy().into_owned());
            }
        }
        l
    }

    /// Saca los puntos de la memoria prestada. Lo demás ya no la necesita.
    pub fn copiar(&self, l: &Leida) -> Option<Vec<u8>> { l.limpia() }

    /// La mejorada de esta imagen, si la hay; si no la hay, la anota.
    pub fn buscar(&mut self, c: Cabeza, datos: Vec<u8>) -> Option<(Cabeza, Vec<u8>)> {
        let a = ajustes()?;
        CUENTAS.miradas.fetch_add(1, Relaxed);
        let c = Cabeza { niveles: 1, ..c };
        let n = nombre(&c, &datos);
        let p = a.hd.join("mejoradas").join(format!("{n}.rxt"));
        if p.is_file() {
            return leer(&p).filter(|(m, _)| matches!(m.formato, 98 | 28) && m.ancho == c.ancho * 2 && m.alto == c.alto * 2);
        }
        if self.gastado < a.vistas && !self.vistas.contains(&n) && !lisa(&c, &datos) {
            let p = a.hd.join("vistas").join(format!("{n}.rxt"));
            if guardar(&p, &c, &datos).is_ok() {
                self.gastado += std::fs::metadata(&p).map_or(0, |m| m.len());
                CUENTAS.anotadas.fetch_add(1, Relaxed);
            }
            self.vistas.insert(n);
        }
        None
    }
}

/// De un solo color: no hay nada que mejorar.
fn lisa(c: &Cabeza, d: &[u8]) -> bool {
    let n = bloque(c.formato).map_or(4, |b| b.0 as usize);
    d.chunks_exact(n).all(|x| x == &d[..n])
}

