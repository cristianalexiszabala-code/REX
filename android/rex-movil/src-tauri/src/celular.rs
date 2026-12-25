//! Puntaje del teléfono (0 a 100) según procesador, gráfica y RAM, y qué consolas aguanta.
//! Índices internos: 100 = Snapdragon 870 (Adreno 650). Son aproximados: mandan el calor y el juego.
//! Firmado: CAZU
use serde::Serialize;

/* ---------------- gráfica ---------------- */

/// Adreno por número: índice de velocidad.
const ADRENO: &[(u32, u32)] = &[
    (306, 1), (308, 1), (405, 2), (418, 7), (420, 8), (430, 12), (504, 2), (505, 2), (506, 3), (508, 5), (509, 6), (510, 6), (512, 8),
    (530, 25), (540, 38), (610, 9), (612, 11), (613, 13), (615, 15), (616, 18), (618, 25), (619, 28), (620, 36), (629, 26), (630, 55),
    (640, 78), (642, 62), (643, 58), (644, 60), (650, 100), (660, 135), (710, 45), (720, 90), (722, 110), (725, 170), (730, 230),
    (732, 200), (735, 230), (740, 310), (750, 410), (810, 60), (812, 65), (825, 350), (829, 440), (830, 580), (840, 650), (845, 670), (850, 750),
];

/// Mali, Immortalis, Xclipse, PowerVR y Maleoon: (nombre, núcleos, índice). La primera fila de cada
/// modelo es la más común: se usa cuando el teléfono no dice cuántos núcleos tiene.
const OTRAS: &[(&str, u32, u32)] = &[
    ("t720", 2, 1), ("t760", 8, 11), ("t760", 4, 4), ("t830", 2, 2), ("t860", 2, 3), ("t860", 4, 8), ("t880", 4, 6), ("t880", 12, 17),
    ("g31", 2, 3), ("g51", 4, 6), ("g52", 2, 17), ("g52", 1, 8), ("g52", 6, 36), ("g57", 2, 29), ("g57", 1, 13), ("g57", 3, 37), ("g57", 5, 48),
    ("g68", 4, 52), ("g68", 2, 30), ("g68", 5, 60), ("g71", 2, 4), ("g71", 8, 20), ("g71", 20, 40), ("g72", 3, 13), ("g72", 12, 45), ("g72", 18, 58),
    ("g76", 4, 45), ("g76", 10, 65), ("g76", 12, 72), ("g76", 16, 82), ("g77", 9, 85), ("g77", 7, 78), ("g77", 11, 100),
    ("g78", 14, 125), ("g78", 10, 110), ("g78", 20, 145), ("g78", 24, 160), ("g310", 2, 18), ("g510", 2, 40),
    ("g610", 4, 95), ("g610", 2, 45), ("g610", 3, 65), ("g610", 6, 140), ("g615", 2, 68), ("g615", 6, 180), ("g625", 2, 85),
    ("g710", 10, 220), ("g710", 7, 150), ("g715", 7, 190), ("g715", 11, 290), ("g720", 7, 270), ("g720", 8, 300), ("g720", 12, 420),
    ("g925", 12, 520), ("g1", 12, 640),
    ("xclipse 530", 0, 65), ("xclipse 540", 0, 100), ("xclipse 550", 0, 130), ("xclipse 920", 0, 180), ("xclipse 940", 0, 360),
    ("xclipse 950", 0, 450), ("xclipse 960", 0, 620),
    ("ge8100", 0, 2), ("ge8300", 0, 3), ("ge8320", 0, 6), ("ge8322", 0, 6), ("gm9446", 0, 20), ("bxm-8-256", 0, 28), ("dxt-48", 0, 250), ("cxtp-48", 0, 270),
    ("maleoon 910", 0, 120), ("maleoon 920", 0, 180), ("maleoon 935", 0, 270),
];

/// Nombre limpio y su índice. Sin tabla (gráfica nueva o nombre tapado) devuelve None en el índice.
pub fn gpu(renderer: &str) -> (String, Option<u32>) {
    // «ANGLE (Qualcomm, Adreno (TM) 650, OpenGL ES 3.2)» → «Adreno 650»
    let limpio = renderer.replace("(TM)", "").replace("(tm)", "");
    let dentro = limpio.trim().strip_prefix("ANGLE (").map(|s| s.split(',').nth(1).unwrap_or(s)).unwrap_or(&limpio);
    let nombre = dentro.split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches(')').to_string();
    let bajo = nombre.to_lowercase();
    if let Some(i) = bajo.find("adreno") {
        let n: String = bajo[i + 6..].chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
        let n: u32 = n.parse().unwrap_or(0);
        // Una variante que no está en la lista vale lo que la anterior de su serie (651 → 650).
        let v = ADRENO.iter().filter(|(m, _)| *m <= n && m / 100 == n / 100).max_by_key(|(m, _)| *m).map(|x| x.1);
        return (nombre, v);
    }
    let palabras: Vec<&str> = bajo.split(|c: char| c == ' ' || c == '-').collect();
    let nucleos: Option<u32> = palabras.iter().find_map(|p| p.strip_prefix("mc").or_else(|| p.strip_prefix("mp"))?.parse().ok());
    let del = |m: &str| if m.contains([' ', '-']) || m.starts_with("ge") || m.starts_with("gm") { bajo.contains(m) } else { palabras.contains(&m) };
    let mut filas = OTRAS.iter().filter(|f| del(f.0));
    let v = match nucleos {
        Some(n) => filas.min_by_key(|f| f.1.abs_diff(n)),
        None => filas.next(),
    };
    (nombre, v.map(|f| f.2))
}

/* ---------------- procesador ---------------- */

/// (nombre, puntos por GHz con un núcleo) según fabricante y número de pieza de /proc/cpuinfo.
fn nucleo(fabricante: u32, pieza: u32) -> Option<(&'static str, f32)> {
    Some(match (fabricante, pieza) {
        (0x41, 0xd03) => ("Cortex-A53", 100.),
        (0x41, 0xd04) => ("Cortex-A35", 80.),
        (0x41, 0xd05) => ("Cortex-A55", 110.),
        (0x41, 0xd07) => ("Cortex-A57", 150.),
        (0x41, 0xd08) => ("Cortex-A72", 180.),
        (0x41, 0xd09) => ("Cortex-A73", 175.),
        (0x41, 0xd0a) => ("Cortex-A75", 190.),
        (0x41, 0xd0b) => ("Cortex-A76", 330.),
        (0x41, 0xd0d) => ("Cortex-A77", 350.),
        (0x41, 0xd41) => ("Cortex-A78", 405.),
        (0x41, 0xd44) => ("Cortex-X1", 520.),
        (0x41, 0xd46) => ("Cortex-A510", 130.),
        (0x41, 0xd47) => ("Cortex-A710", 430.),
        (0x41, 0xd48) => ("Cortex-X2", 550.),
        (0x41, 0xd4d) => ("Cortex-A715", 440.),
        (0x41, 0xd4e) => ("Cortex-X3", 610.),
        (0x41, 0xd80) => ("Cortex-A520", 150.),
        (0x41, 0xd81) => ("Cortex-A720", 470.),
        (0x41, 0xd82) => ("Cortex-X4", 665.),
        (0x41, 0xd87) => ("Cortex-A725", 500.),
        (0x41, 0xd85) => ("Cortex-X925", 760.),
        (0x41, 0xd8a) => ("C1-Nano", 160.),
        (0x41, 0xd8b) => ("C1-Pro", 540.),
        (0x41, 0xd90) => ("C1-Premium", 740.),
        (0x41, 0xd8c) => ("C1-Ultra", 800.),
        (0x51, 0x800) => ("Kryo (A73)", 175.),
        (0x51, 0x802) => ("Kryo (A75)", 210.),
        (0x51, 0x804) => ("Kryo (A76)", 330.),
        (0x51, 0x801 | 0x803 | 0x805) => ("Kryo pequeño", 110.),
        (0x51, 0x001 | 0x002) => ("Oryon", 705.),
        (0x53, 0x001) => ("Exynos M1", 170.),
        (0x53, 0x002) => ("Exynos M3", 240.),
        (0x53, 0x003) => ("Exynos M4", 290.),
        (0x53, 0x004) => ("Exynos M5", 330.),
        _ => return None,
    })
}

/// Piezas por número de núcleo: (fabricante, pieza). Los núcleos dormidos no salen en el archivo.
pub fn leer_cpuinfo(t: &str) -> Vec<(usize, u32, u32)> {
    let hex = |s: &str| u32::from_str_radix(s.trim().trim_start_matches("0x"), 16).unwrap_or(0);
    let (mut v, mut n, mut f) = (Vec::new(), None, 0);
    for l in t.lines() {
        let Some((k, x)) = l.split_once(':') else { continue };
        match k.trim() {
            "processor" => n = x.trim().parse().ok(),
            "CPU implementer" => f = hex(x),
            "CPU part" => v.extend(n.map(|n| (n, f, hex(x)))),
            _ => {}
        }
    }
    v
}

/// Índice del procesador. `mhz` = máximo de cada núcleo (0 = no se sabe).
/// Los emuladores dependen sobre todo de un núcleo rápido: por eso pesa 70 %.
pub fn cpu(mhz: &[u32], piezas: &[(usize, u32, u32)]) -> (u32, String) {
    // Un núcleo dormido es igual a otro despierto con la misma velocidad.
    let pieza = |i: usize| {
        let directa = piezas.iter().find(|p| p.0 == i);
        directa.or_else(|| piezas.iter().find(|p| mhz[i] > 0 && mhz.get(p.0) == Some(&mhz[i]))).and_then(|p| nucleo(p.1, p.2))
    };
    let (mut mejor, mut suma, mut nombre) = (0f32, 0f32, "");
    for i in 0..mhz.len() {
        let g = if mhz[i] == 0 { 1.8 } else { mhz[i] as f32 / 1000. };
        // Pieza desconocida: un núcleo grande y nuevo pasa de 2,3 GHz.
        let (n, p) = pieza(i).unwrap_or(("", if g > 3.0 { 500. } else if g > 2.3 { 330. } else { 120. }));
        suma += g * p;
        if g * p > mejor {
            (mejor, nombre) = (g * p, n);
        }
    }
    let indice = (0.7 * mejor / 1120. + 0.3 * suma / 4453.) * 100.;
    (indice.round() as u32, nombre.to_string())
}

/* ---------------- puntaje y consolas ---------------- */

/// RAM de la caja: Android descuenta la que usa el sistema (8 GB salen como ~7,3).
pub fn ram_caja(mb: u64) -> u32 {
    let gb = mb as f32 / 1024.;
    [1, 2, 3, 4, 6, 8, 12, 16, 18, 24].into_iter().find(|&c| gb <= c as f32).unwrap_or(gb.ceil() as u32)
}

/// De índice (sin techo) a 0–100: cada vez que se dobla la velocidad sube lo mismo.
fn a_cien(i: u32) -> u32 {
    (100. * (i.max(1) as f32).ln() / 600f32.ln()).round().clamp(1., 100.) as u32
}

fn ram_puntos(gb: u32) -> u32 {
    match gb {
        0 | 1 => 5,
        2 => 15,
        3 => 28,
        4 => 40,
        5..=6 => 60,
        7..=8 => 75,
        9..=12 => 90,
        _ => 100,
    }
}

pub fn gama(puntaje: u32) -> &'static str {
    match puntaje {
        0..=34 => "Básico",
        35..=52 => "De entrada",
        53..=73 => "Gama media",
        74..=86 => "Gama alta",
        _ => "Tope de gama",
    }
}

type Pide = (u32, u32, u32); // procesador, gráfica, RAM
struct Fila {
    id: &'static str,
    nombre: &'static str,
    fifa: &'static str,
    solo64: bool,
    /// Lo que pide para: algunos juegos, la mayoría, y todo con mejor imagen.
    pide: [Pide; 3],
}
const NUNCA: Pide = (u32::MAX, u32::MAX, u32::MAX);
// PSP, N64 y Dreamcast se bajaron con datos reales: el celular de Qol (2,8 GHz, 8 GB) corre PSP a 96–100 %.
// PS2, Vita, GameCube y PS3 salen de guías publicadas; los corrige lo que mida cada celular (`medir`).
const CONSOLAS: &[Fila] = &[
    Fila { id: "rpg", nombre: "RPG Maker, novelas y juegos 2D", fifa: "", solo64: false, pide: [(12, 2, 2), (25, 6, 3), (55, 20, 4)] },
    Fila { id: "ps1", nombre: "PlayStation 1", fifa: "FIFA 96 a FIFA 2005", solo64: false, pide: [(12, 2, 1), (20, 5, 2), (28, 8, 3)] },
    Fila { id: "n64", nombre: "Nintendo 64", fifa: "FIFA 64, 98 y 99", solo64: false, pide: [(18, 4, 2), (30, 8, 3), (60, 22, 4)] },
    Fila { id: "psp", nombre: "PSP", fifa: "hasta FIFA 14", solo64: false, pide: [(14, 3, 2), (28, 8, 3), (60, 22, 4)] },
    Fila { id: "dreamcast", nombre: "Dreamcast", fifa: "", solo64: false, pide: [(20, 5, 2), (35, 8, 3), (65, 25, 4)] },
    Fila { id: "3ds", nombre: "Nintendo 3DS", fifa: "FIFA 12 a FIFA 15", solo64: true, pide: [(55, 25, 4), (90, 60, 6), (150, 200, 8)] },
    Fila { id: "ps2", nombre: "PlayStation 2", fifa: "FIFA 2001 a FIFA 14", solo64: true, pide: [(70, 45, 4), (95, 90, 6), (130, 220, 8)] },
    Fila { id: "gamecube", nombre: "GameCube y Wii", fifa: "FIFA 2002 a FIFA 15", solo64: true, pide: [(70, 45, 4), (100, 100, 6), (165, 280, 8)] },
    Fila { id: "vita", nombre: "PS Vita", fifa: "FIFA Football a FIFA 15", solo64: true, pide: [(70, 45, 4), (100, 100, 6), (165, 280, 8)] },
    Fila { id: "ps3", nombre: "PlayStation 3", fifa: "FIFA 08 a FIFA 19", solo64: true, pide: [(165, 280, 8), (250, 550, 12), NUNCA] },
];

#[derive(Serialize, Debug, Clone)]
pub struct Consola {
    pub id: &'static str,
    pub nombre: &'static str,
    pub fifa: &'static str,
    /// 0 = no aguanta, 1 = algunos juegos, 2 = la mayoría, 3 = de sobra.
    pub nivel: u8,
    /// Qué le falta para el nivel siguiente: "procesador", "grafica", "ram", "64bits" o "".
    pub falta: &'static str,
    /// Velocidad media real en este celular (100 = completa) y en cuántos juegos se midió.
    pub medida: Option<(u32, u32)>,
}

/// Lo jugado manda sobre el cálculo, pero solo hacia arriba: un juego pesado no baja la consola entera.
/// `medidas` = {"psp|Título": {"v": 97, "s": 300}}, lo escribe RexPs1.kt al jugar un minuto o más.
pub fn medir(consolas: &mut [Consola], medidas: &serde_json::Value) {
    for c in consolas {
        let v: Vec<u64> = medidas.as_object().into_iter().flatten().filter(|(k, _)| k.split('|').next() == Some(c.id)).filter_map(|(_, x)| x["v"].as_u64()).collect();
        if v.is_empty() {
            continue;
        }
        let media = (v.iter().sum::<u64>() / v.len() as u64) as u32;
        c.medida = Some((media, v.len() as u32));
        // Con un solo juego no se puede decir «la mayoría».
        let real = if media >= 93 && v.len() >= 2 { 2 } else if media >= 80 { 1 } else { 0 };
        if real > c.nivel {
            c.nivel = real;
            c.falta = "";
        }
    }
}

pub fn consolas(cpu: u32, gpu: u32, ram: u32, arm64: bool) -> Vec<Consola> {
    CONSOLAS
        .iter()
        .map(|f| {
            let pasa = |p: &Pide| cpu >= p.0 && gpu >= p.1 && ram >= p.2;
            let nivel = if f.solo64 && !arm64 { 0 } else { f.pide.iter().take_while(|p| pasa(p)).count() };
            let falta = match f.pide.get(nivel) {
                _ if f.solo64 && !arm64 => "64bits",
                None => "",
                Some(p) if *p == NUNCA => "",
                Some(p) => {
                    // La pieza más lejos de lo que pide.
                    let c = [("procesador", cpu as f32 / p.0 as f32), ("grafica", gpu as f32 / p.1 as f32), ("ram", ram as f32 / p.2 as f32)];
                    c.into_iter().min_by(|a, b| a.1.total_cmp(&b.1)).map_or("", |x| x.0)
                }
            };
            Consola { id: f.id, nombre: f.nombre, fifa: f.fifa, nivel: nivel as u8, falta, medida: None }
        })
        .collect()
}

#[derive(Serialize)]
pub struct Pieza {
    id: &'static str,
    /// Lo que se le muestra a la persona («Adreno 650», «8 GB»).
    detalle: String,
    puntos: u32,
}

#[derive(Serialize)]
pub struct Celular {
    modelo: String,
    chip: String,
    android: String,
    puntaje: u32,
    gama: &'static str,
    piezas: Vec<Pieza>,
    /// La pieza que más lo frena.
    limita: &'static str,
    /// true si no se reconoció la gráfica y se calculó por el procesador.
    aproximado: bool,
    consolas: Vec<Consola>,
}

/// Junta todo. Sin gráfica conocida se supone una acorde al procesador.
pub fn evaluar(mhz: &[u32], cpuinfo: &str, ram_mb: u64, renderer: &str, arm64: bool) -> Celular {
    let (cpu_i, nucleo) = cpu(mhz, &leer_cpuinfo(cpuinfo));
    let (gpu_nombre, gpu_i) = gpu(renderer);
    let gpu_v = gpu_i.unwrap_or((cpu_i as f32 * cpu_i as f32 / 130.) as u32);
    let ram = ram_caja(ram_mb);
    let max = mhz.iter().max().copied().unwrap_or(0);
    let mut cpu_txt = format!("{} núcleos", mhz.len());
    if max > 0 {
        cpu_txt += &format!(" · hasta {:.1} GHz", max as f32 / 1000.).replace('.', ",");
    }
    if !nucleo.is_empty() {
        cpu_txt += &format!(" · {nucleo}");
    }
    let piezas = vec![
        Pieza { id: "procesador", detalle: cpu_txt, puntos: a_cien(cpu_i * 2) },
        Pieza { id: "grafica", detalle: gpu_nombre, puntos: a_cien(gpu_v) },
        Pieza { id: "ram", detalle: format!("{ram} GB"), puntos: ram_puntos(ram) },
    ];
    let puntaje = (0.35 * piezas[0].puntos as f32 + 0.45 * piezas[1].puntos as f32 + 0.2 * piezas[2].puntos as f32).round() as u32;
    let limita = piezas.iter().min_by_key(|p| p.puntos).map_or("", |p| p.id);
    Celular {
        modelo: String::new(),
        chip: String::new(),
        android: String::new(),
        puntaje,
        gama: gama(puntaje),
        limita,
        piezas,
        aproximado: gpu_i.is_none(),
        consolas: consolas(cpu_i, gpu_v, ram, arm64),
    }
}

/* ---------------- lectura del teléfono ---------------- */

fn propiedad(n: &str) -> String {
    if !cfg!(target_os = "android") {
        return String::new();
    }
    let s = std::process::Command::new("/system/bin/getprop").arg(n).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    s.ok().filter(|s| s != "unknown").unwrap_or_default()
}

fn frecuencias() -> Vec<u32> {
    let n = (0..64).take_while(|i| std::path::Path::new(&format!("/sys/devices/system/cpu/cpu{i}")).exists()).count();
    let n = if n == 0 { std::thread::available_parallelism().map_or(1, |x| x.get()) } else { n };
    let leer = |i| std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{i}/cpufreq/cpuinfo_max_freq")).ok()?.trim().parse::<u32>().ok();
    (0..n).map(|i| leer(i).unwrap_or(0) / 1000).collect()
}

/// `renderer` = nombre de la gráfica que da WebGL en la página (Rust no la puede leer sin permisos).
#[tauri::command]
pub async fn celular_evaluar(app: tauri::AppHandle, renderer: String) -> Result<Celular, String> {
    let ram_mb = crate::unity::ram_mb();
    if ram_mb == 0 {
        return Err("No pude leer los componentes de este equipo.".into());
    }
    let cpuinfo = std::fs::read_to_string("/proc/cpuinfo").unwrap_or_default();
    let mut c = evaluar(&frecuencias(), &cpuinfo, ram_mb, &renderer, cfg!(target_arch = "aarch64"));
    use tauri::Manager;
    let medidas = app.path().app_data_dir().ok().and_then(|d| std::fs::read(d.join("medidas.json")).ok());
    if let Some(m) = medidas.and_then(|b| serde_json::from_slice(&b).ok()) {
        medir(&mut c.consolas, &m);
    }
    let (marca, modelo) = (propiedad("ro.product.manufacturer"), propiedad("ro.product.model"));
    c.modelo = if modelo.to_lowercase().starts_with(&marca.to_lowercase()) { modelo } else { format!("{marca} {modelo}") };
    c.chip = format!("{} {}", propiedad("ro.soc.manufacturer"), propiedad("ro.soc.model")).trim().to_string();
    if c.chip.is_empty() {
        c.chip = propiedad("ro.board.platform"); // antes de Android 12
    }
    c.android = propiedad("ro.build.version.release");
    Ok(c)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Teléfono de mentira: grupos de (cantidad, MHz, pieza ARM).
    fn tel(g: &[(usize, u32, u32)], ram_mb: u64, gpu: &str) -> Celular {
        let (mut mhz, mut info) = (vec![], String::new());
        for &(n, f, p) in g {
            for _ in 0..n {
                info += &format!("processor\t: {}\nCPU implementer\t: 0x41\nCPU part\t: {p:#x}\n\n", mhz.len());
                mhz.push(f);
            }
        }
        evaluar(&mhz, &info, ram_mb, gpu, true)
    }
    fn nivel(c: &Celular, id: &str) -> u8 {
        c.consolas.iter().find(|x| x.id == id).unwrap().nivel
    }

    #[test]
    fn graficas() {
        assert_eq!(gpu("Adreno (TM) 650"), ("Adreno 650".into(), Some(100)));
        assert_eq!(gpu("ANGLE (Qualcomm, Adreno (TM) 740, OpenGL ES 3.2)"), ("Adreno 740".into(), Some(310)));
        assert_eq!(gpu("Adreno (TM) 651").1, Some(100));
        assert_eq!(gpu("Mali-G57 MC2").1, Some(29));
        assert_eq!(gpu("Mali-G57").1, Some(29));
        assert_eq!(gpu("Mali-G78 MP22").1, Some(145));
        assert_eq!(gpu("Immortalis-G720 MC12").1, Some(420));
        assert_eq!(gpu("ANGLE (Samsung Xclipse 940) on Vulkan 1.3").1, Some(360));
        assert_eq!(gpu("PowerVR Rogue GE8320").1, Some(6));
        assert_eq!(gpu("Google SwiftShader").1, None);
        assert_eq!(gpu("").1, None);
    }

    #[test]
    fn telefonos_en_orden() {
        let helio_g85 = tel(&[(6, 1800, 0xd05), (2, 2000, 0xd0a)], 3700, "Mali-G52 MC2");
        let sd695 = tel(&[(6, 1800, 0xd05), (2, 2200, 0xd41)], 5500, "Adreno (TM) 619");
        let sd778 = tel(&[(4, 1800, 0xd05), (3, 2400, 0xd41), (1, 2400, 0xd41)], 7400, "Adreno (TM) 642L");
        let sd870 = tel(&[(4, 1800, 0xd05), (3, 2420, 0xd0d), (1, 3200, 0xd0d)], 7400, "Adreno (TM) 650");
        let gen2 = tel(&[(3, 2000, 0xd46), (4, 2800, 0xd4d), (1, 3200, 0xd4e)], 11200, "Adreno (TM) 740");
        let v = [&helio_g85, &sd695, &sd778, &sd870, &gen2];
        eprintln!("{:?}", v.map(|c| (c.puntaje, c.gama, c.piezas.iter().map(|p| p.puntos).collect::<Vec<_>>(), c.consolas.iter().map(|x| x.nivel).collect::<Vec<_>>())));
        assert!(v.windows(2).all(|p| p[0].puntaje < p[1].puntaje));
        assert_eq!(v.map(|c| nivel(c, "ps1")), [3, 3, 3, 3, 3]);
        assert_eq!(v.map(|c| nivel(c, "ps2")), [0, 0, 1, 2, 3]);
        assert_eq!(v.map(|c| nivel(c, "ps3")), [0, 0, 0, 0, 1]);
        assert_eq!(helio_g85.limita, "ram");
    }

    /// Snapdragon 680 con 8 GB (el celular que dio Qol): mucha RAM no tapa una gráfica floja.
    #[test]
    fn snapdragon_680() {
        let c = tel(&[(4, 1900, 0xd03), (4, 2400, 0xd09)], 7400, "Adreno (TM) 610");
        // El mismo chip a 2,8 GHz (Snapdragon 685): así se ve el celular de Qol.
        let q = tel(&[(4, 1900, 0xd03), (4, 2800, 0xd09)], 7400, "Adreno (TM) 610");
        for c in [&c, &q] {
            eprintln!("{} {} {:?}", c.puntaje, c.gama, c.piezas.iter().map(|p| p.puntos).collect::<Vec<_>>());
            assert_eq!((c.gama, c.limita), ("Gama media", "grafica"));
            assert_eq!((nivel(c, "ps1"), nivel(c, "psp"), nivel(c, "ps2")), (3, 2, 0));
        }
    }

    #[test]
    fn lo_jugado_manda() {
        let de = |t: &str| {
            let mut c = consolas(43, 9, 8, true);
            medir(&mut c, &serde_json::from_str(t).unwrap());
            c.into_iter().map(|x| (x.id, (x.nivel, x.medida))).collect::<std::collections::HashMap<_, _>>()
        };
        assert_eq!(de("{}")["ps2"], (0, None));
        assert_eq!(de(r#"{"ps2|A":{"v":98,"s":90}}"#)["ps2"], (1, Some((98, 1))));
        assert_eq!(de(r#"{"ps2|A":{"v":98,"s":90},"ps2|B":{"v":94,"s":90}}"#)["ps2"], (2, Some((96, 2))));
        assert_eq!(de(r#"{"ps2|A":{"v":45,"s":90}}"#)["ps2"], (0, Some((45, 1))));
        // Un juego pesado no baja la consola, y un archivo raro no rompe nada.
        assert_eq!(de(r#"{"psp|A":{"v":50,"s":90}}"#)["psp"], (2, Some((50, 1))));
        assert_eq!(de(r#"[1,2]"#)["psp"], (2, None));
    }

    #[test]
    fn casos_raros() {
        // Gráfica tapada: se calcula igual y se avisa.
        let c = tel(&[(8, 0, 0xd05)], 1900, "");
        assert!(c.aproximado && c.puntaje > 0 && c.gama == "Básico");
        // Núcleo grande dormido: toma la pieza de su gemelo.
        let info = "processor : 0\nCPU implementer : 0x41\nCPU part : 0xd0b\n";
        assert_eq!(cpu(&[2200, 2200], &leer_cpuinfo(info)), cpu(&[2200, 2200], &[(0, 0x41, 0xd0b), (1, 0x41, 0xd0b)]));
        assert_eq!([1900, 3700, 5500, 7400, 11200, 15500].map(ram_caja), [2, 4, 6, 8, 12, 16]);
        // 32 bits: PS2 no, PS1 sí.
        let c = consolas(200, 400, 8, false);
        assert_eq!(c.iter().filter(|x| x.falta == "64bits").count(), 5);
        assert!(c.iter().find(|x| x.id == "ps1").unwrap().nivel == 3);
    }
}
