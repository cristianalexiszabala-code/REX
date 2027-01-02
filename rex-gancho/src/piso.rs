//! Lo que comparten los rayos de DirectX 11 y 9 (rex-gancho9 usa este mismo archivo): el nivel elegido, lo que se le
//! cuenta a REX y deducir dónde está el piso.
use crate::taller;
use std::sync::{Mutex, OnceLock};

/// 0 = apagado; 1 a 4 (4 = 3 y el sol, para juegos sin sombras). Lo dice rex_hd/rayos.txt, junto a la .dll.
pub fn nivel() -> u32 {
    static N: OnceLock<u32> = OnceLock::new();
    *N.get_or_init(|| (|| {
        let t = std::fs::read_to_string(std::env::current_exe().ok()?.parent()?.join("rex_hd").join("rayos.txt")).ok()?;
        t.lines().find_map(|l| l.trim().strip_prefix("nivel=")?.trim().parse().ok())
    })().unwrap_or(0).min(4))
}

/// Para la pantalla de REX: si funcionó con este juego y, si no, por qué.
pub fn anotar(que: &str) {
    static ULTIMA: Mutex<String> = Mutex::new(String::new());
    let mut u = ULTIMA.lock().unwrap_or_else(|p| p.into_inner());
    // La causa de que no funcione no se tapa con un «no funcionó».
    if *u == que || (u.starts_with("error=") && que.starts_with("rayos=0")) { return; }
    *u = que.into();
    taller::traza(que);
    if let Some(d) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("rex_hd"))) { let _ = std::fs::write(d.join("rayos_estado.txt"), que); }
}

/// Un número de 16 bits de la gráfica.
pub fn media(h: u16) -> f32 {
    let (s, e, m) = (if h >> 15 == 1 { -1.0 } else { 1.0 }, (h >> 10 & 31) as i32, (h & 1023) as f32);
    s * match e { 0 => m / 1024.0 * 2f32.powi(-14), 31 => 0.0, _ => (1.0 + m / 1024.0) * 2f32.powi(e - 15) }
}

/// El ángulo que más se repite entre las caras que miran hacia arriba, y si son bastantes.
pub fn piso(v: impl Iterator<Item = [f32; 3]>) -> (f32, bool) {
    const CAJAS: usize = 48;
    let grados = |y: f32, z: f32| (-z).atan2(y);
    let (mut c, mut lista, mut n) = ([0u32; CAJAS], vec![], 0u32);
    for [x, y, z] in v {
        n += 1;
        if x.abs() > 0.06 || y < 0.5 { continue; }
        // De −60° a 60°, en cajas de 2,5°.
        let a = grados(y, z);
        let k = ((a.to_degrees() + 60.0) / 2.5) as usize;
        if k < CAJAS { c[k] += 1; lista.push(a); }
    }
    let k = (0..CAJAS - 1).max_by_key(|&k| c[k] + c[k + 1]).unwrap();
    let centro = ((k + 1) as f32 * 2.5 - 60.0).to_radians();
    let suyas: Vec<f32> = lista.into_iter().filter(|a| (a - centro).abs() < 3f32.to_radians()).collect();
    (suyas.iter().sum::<f32>() / suyas.len().max(1) as f32, suyas.len() as u32 * 25 > n)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn encuentra_el_piso_y_no_lo_confunde_con_la_pared() {
        // Cámara que mira 20° hacia abajo: piso, pared del frente y pared de lado.
        let a = 20f32.to_radians();
        let v = (0..300).map(|i| match i % 3 { 0 => [0.0, a.cos(), -a.sin()], 1 => [0.01, -a.sin(), -a.cos()], _ => [1.0, 0.0, 0.0] });
        let (r, si) = piso(v);
        assert!(si && (r - a).abs() < 0.02, "{r}");
        assert!(!piso((0..300).map(|_| [0.0, 0.0, -1.0])).1);
        assert_eq!((media(0x3c00), media(0xc000), media(0)), (1.0, -2.0, 0.0));
    }
}
