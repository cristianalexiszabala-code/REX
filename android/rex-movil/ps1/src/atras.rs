//! «Retroceder»: los últimos momentos del juego, apretados en la memoria (nada va al disco). Solo si la persona lo enciende:
//! tomar cada uno frena el juego un instante, y juntos gastan memoria. Firmado: CAZU
use crate::partidas;
use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard};

/// Diez minutos de uno cada 15 segundos.
const CUANTOS: usize = 40;
type Fila = Arc<Mutex<VecDeque<(u32, Vec<u8>)>>>;

#[derive(Default)]
pub struct Atras { fila: Fila, hilo: Option<std::thread::JoinHandle<()>> }

fn abrir(f: &Fila) -> MutexGuard<'_, VecDeque<(u32, Vec<u8>)>> { f.lock().unwrap_or_else(|e| e.into_inner()) }

impl Atras {
    /// Todavía aprieta el anterior: uno sin apretar ocupa unos 80 MB y no se tienen dos a la vez.
    pub fn ocupado(&self) -> bool { self.hilo.as_ref().is_some_and(|h| !h.is_finished()) }
    /// `s` = en qué segundo de juego va; `tope` = bytes para todos. Se sueltan los más viejos.
    pub fn poner(&mut self, s: u32, momento: Vec<u8>, tope: usize) {
        self.esperar();
        let f = self.fila.clone();
        self.hilo = Some(std::thread::spawn(move || {
            // Hereda la prioridad del juego y le quitaría procesador.
            #[cfg(unix)]
            unsafe { libc::setpriority(libc::PRIO_PROCESS, 0, 10); }
            let b = partidas::apretar(&momento);
            drop(momento);
            let mut f = abrir(&f);
            f.push_back((s, b));
            while f.len() > CUANTOS || (f.len() > 1 && f.iter().map(|x| x.1.len()).sum::<usize>() > tope) { f.pop_front(); }
        }));
    }
    fn esperar(&mut self) { if let Some(h) = self.hilo.take() { let _ = h.join(); } }
    /// En qué segundos hay momentos, del más viejo al más nuevo, y cuánto ocupan.
    pub fn lista(&mut self) -> (Vec<u32>, usize) {
        self.esperar();
        let f = abrir(&self.fila);
        (f.iter().map(|x| x.0).collect(), f.iter().map(|x| x.1.len()).sum())
    }
    /// El del segundo `s`. Se queda en la fila, y los de después se van: ya no pasaron.
    pub fn volver(&mut self, s: u32) -> Option<Vec<u8>> {
        self.esperar();
        let mut f = abrir(&self.fila);
        let i = f.iter().position(|x| x.0 == s)?;
        f.truncate(i + 1);
        f.back().map(|x| x.1.clone())
    }
    pub fn vaciar(&mut self) { self.esperar(); abrir(&self.fila).clear(); }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn guarda_suelta_y_vuelve() {
        let mut a = Atras::default();
        for s in 0..50 { a.poner(s * 15, vec![s as u8; 5000], usize::MAX); }
        let (l, _) = a.lista();
        assert_eq!((l.len(), l[0], l[39]), (CUANTOS, 150, 735));
        let b = a.volver(300).unwrap();
        assert_eq!(partidas::soltar(&b).unwrap().unwrap(), vec![20u8; 5000]);
        assert_eq!(a.lista().0.last(), Some(&300));
        assert!(a.volver(735).is_none());
        // Con poca memoria quedan los más nuevos, y siempre uno.
        a.poner(315, vec![1; 5000], 1);
        assert_eq!(a.lista().0, [315]);
        a.vaciar();
        assert_eq!(a.lista(), (vec![], 0));
    }
}
