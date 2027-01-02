//! Banco: el lazo de rex-consola con una tarjeta de sonido simulada. ritmo_ps2 <núcleo> <iso> <segundos>
use rex_ps1::nucleo::{poner_hora, Partida, Pedido};
use rex_ps1::sistema::ns;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ruta = std::path::PathBuf::from(&a[2]);
    let lista = vec![(ruta.file_name().unwrap().to_string_lossy().into_owned(), std::fs::File::open(&ruta).unwrap())];
    let p = Pedido { ruta: None, nucleo: a[1].clone().into(), datos: std::env::temp_dir().join("rex_ritmo"), rapidas: String::new(), titulo: "x".into(), id: "ritmo".into(), consola: "ps2".into(),
        principal: lista[0].0.clone(), calidad: "ahorro".into(), ajustes: Default::default() };
    let j = Partida::abrir(p, lista).unwrap();
    while !j.arranco() && !j.se_cerro() { j.cuadro(0, [0; 4], 50); std::thread::sleep(std::time::Duration::from_millis(5)); }
    let (fps, hz, _) = j.av();
    let limite = hz * 0.12;
    let mut ritmo = rex_ps1::ritmo::Ritmo::nuevo(1e9 / fps);
    let (mut cola, mut ult, ini) = (0f64, ns(), ns());
    let (mut proximo, mut cortes, mut falto, mut vacios, mut n, mut total, mut maxc, mut suma) = (ns(), 0, 0f64, 0, 0, 0usize, 0f64, 0f64);
    let mut en_corte = true;
    let mut hist = std::collections::BTreeMap::new();
    while ns() - ini < a[3].parse::<i64>().unwrap() * 1_000_000_000 {
        let gastar = |cola: &mut f64, ult: &mut i64, falto: &mut f64, cortes: &mut i32, en: &mut bool| {
            let t = ns(); let g = (t - *ult) as f64 / 1e9 * hz; *ult = t;
            if *cola >= g { *cola -= g; *en = false } else { *falto += g - *cola; *cola = 0.0; if !*en { *cortes += 1; *en = true } }
        };
        gastar(&mut cola, &mut ult, &mut falto, &mut cortes, &mut en_corte);
        let lleno = (cola * 100.0 / limite).min(100.0) as u32;
        let cuadro = 1e9 / fps;
        let ahora = ns();
        if ahora - proximo > (cuadro * 4.0) as i64 { proximo = ahora }
        poner_hora(proximo);
        let s = j.cuadro(0, [0; 4], lleno).len() / 2;
        *hist.entry(s).or_insert(0) += 1;
        gastar(&mut cola, &mut ult, &mut falto, &mut cortes, &mut en_corte);
        cola += s as f64; maxc = maxc.max(cola); suma += cola; total += s; n += 1;
        if s == 0 { vacios += 1 }
        proximo += ritmo.paso(cuadro, s as f64 / hz * 1e9, lleno);
        let falta = proximo - ns() - 2_000_000;
        if falta > 0 { std::thread::sleep(std::time::Duration::from_nanos(falta as u64)) }
    }
    let seg = (ns() - ini) as f64 / 1e9;
    println!("{n} vueltas en {seg:.1} s ({:.1}/s), sonido {:.1} % del tiempo, cortes {cortes}, faltó {:.0} ms, vacíos {vacios}, cola media {:.0} ms, máx {:.0} ms", n as f64 / seg, total as f64 / hz / seg * 100.0, falto / hz * 1e3, suma / n as f64 / hz * 1e3, maxc / hz * 1e3);
    println!("tamaños {hist:?}");
}
