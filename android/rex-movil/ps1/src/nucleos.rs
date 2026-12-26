//! Los procesadores de celular traen núcleos rápidos y lentos. Aquí se dejan los hilos del juego en los rápidos.
//! RexPs1.kt lo prueba solo si el juego va lento, y se queda solo si de verdad va mejor.
//! Firmado: CAZU
/// Los núcleos que no son del grupo más lento. Vacío si todos son iguales o no se sabe.
pub fn rapidos(mhz: &[u32]) -> Vec<usize> {
    let Some(&menor) = mhz.iter().min() else { return vec![] };
    if menor == 0 { return vec![] }
    let l: Vec<usize> = (0..mhz.len()).filter(|&i| mhz[i] > menor).collect();
    if l.len() < 2 { vec![] } else { l }
}

fn frecuencias() -> Vec<u32> {
    (0..64).map_while(|i| {
        let d = format!("/sys/devices/system/cpu/cpu{i}");
        std::path::Path::new(&d).exists().then(|| std::fs::read_to_string(d + "/cpufreq/cpuinfo_max_freq").ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0))
    }).collect()
}

/// `hilos` va del que más trabaja al que menos: solo se fijan tantos como núcleos rápidos haya. Devuelve cuántos quedaron.
#[cfg(any(target_os = "android", target_os = "linux"))]
pub fn fijar(hilos: &[i32], si: bool) -> usize {
    let mhz = frecuencias();
    let rapidos = rapidos(&mhz);
    if rapidos.is_empty() { return 0 }
    let donde: Vec<usize> = if si { rapidos.clone() } else { (0..mhz.len()).collect() };
    // SAFETY: cpu_set_t es un arreglo de bits; los índices son menores que 64.
    unsafe {
        let mut c: libc::cpu_set_t = std::mem::zeroed();
        for i in donde { libc::CPU_SET(i, &mut c) }
        hilos.iter().take(rapidos.len()).filter(|&&h| h > 0 && libc::sched_setaffinity(h, std::mem::size_of_val(&c), &c) == 0).count()
    }
}
#[cfg(not(any(target_os = "android", target_os = "linux")))]
pub fn fijar(_: &[i32], _: bool) -> usize { 0 }

#[cfg(test)]
mod pruebas {
    use super::rapidos;
    #[test]
    fn separa_los_rapidos() {
        assert_eq!(rapidos(&[1900, 1900, 1900, 1900, 2400, 2400, 2400, 2400]), [4, 5, 6, 7]);
        assert_eq!(rapidos(&[1800, 1800, 1800, 1800, 2420, 2420, 2420, 2840]), [4, 5, 6, 7]);
        assert_eq!(rapidos(&[2000, 2000, 2000]), [] as [usize; 0]);
        assert_eq!(rapidos(&[1800, 0, 2400, 2400]), [] as [usize; 0]);
        assert_eq!(rapidos(&[]), [] as [usize; 0]);
    }
}
