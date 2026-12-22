// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! v0.39: puntaje del PC y FPS aproximados por juego. Solo cálculo (sin red ni Windows),
//! para poder probarlo aparte. Escala: GTX 1050 Ti = 100 (gráfica), i5-8400 = 100 (CPU).

use serde::Serialize;

/// Tabla de gráficas (recursos/gpus.tsv): clave normalizada, puntaje, VRAM (GB).
pub struct TablaGpu(Vec<(Vec<String>, u32, f32)>);

const QUITAR: &[&str] = &["nvidia", "amd", "ati", "intel", "graphics", "gpu", "series", "geforce", "radeon", "r", "tm", "card", "video", "with", "or", "better", "equivalent", "dedicated", "vram", "ram", "memory", "directx", "dx11", "dx12", "compatible"];

/// "NVIDIA GeForce RTX 4060 Laptop GPU" -> ["rtx","4060","mobile"].
pub fn tokens(s: &str) -> Vec<String> {
    let s = s.to_lowercase().replace(['®', '™'], " ").replace("laptop", "mobile").replace("max-q", "mobile");
    let s: String = s.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' }).collect();
    let mut v = Vec::new();
    for t in s.split_whitespace() {
        // "6gb" -> "6","gb"; "4060ti" -> "4060","ti"
        let (num, resto) = t.split_at(t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len()));
        if !num.is_empty() && matches!(resto, "gb" | "ti" | "xt" | "mb") {
            v.push(num.to_string());
            v.push(resto.to_string());
        } else if !QUITAR.contains(&t) {
            v.push(t.to_string());
        }
    }
    v
}

impl TablaGpu {
    pub fn cargar(tsv: &str) -> Self {
        TablaGpu(
            tsv.lines()
                .filter(|l| !l.starts_with('#'))
                .filter_map(|l| {
                    let p: Vec<&str> = l.split('\t').collect();
                    let t = tokens(p.first()?);
                    let pts = p.get(1)?.parse().ok()?;
                    (!t.is_empty()).then(|| (t, pts, p.get(2).and_then(|x| x.parse().ok()).unwrap_or(0.0)))
                })
                .collect(),
        )
    }

    /// Busca la gráfica: la clave más larga cuyas palabras estén todas en el nombre.
    /// Si no hay, la más corta que contenga todo el nombre ("rtx 3060" -> "rtx 3060 12 gb").
    pub fn buscar(&self, nombre: &str) -> Option<(u32, f32)> {
        let q = tokens(nombre);
        if !q.iter().any(|t| t.chars().any(|c| c.is_ascii_digit()) || matches!(t.as_str(), "uhd" | "iris" | "arc")) {
            return None;
        }
        let movil = q.iter().any(|t| t == "mobile");
        let dentro = |a: &[String], b: &[String]| a.iter().all(|t| b.contains(t));
        let mut mejor: Option<(usize, &(Vec<String>, u32, f32))> = None;
        for f in &self.0 {
            if dentro(&f.0, &q) {
                let peso = f.0.len() * 2 + (f.0.contains(&"mobile".to_string()) == movil) as usize;
                if mejor.is_none_or(|m| peso > m.0) {
                    mejor = Some((peso, f));
                }
            }
        }
        // Que la clave encontrada tenga el número de modelo del nombre (no "rtx" solo).
        let num = |v: &[String]| v.iter().filter(|t| t.chars().any(|c| c.is_ascii_digit()) && t.len() >= 3).cloned().collect::<Vec<_>>();
        if let Some((_, f)) = mejor {
            if num(&q).iter().all(|n| f.0.contains(n)) || num(&q).is_empty() {
                return Some((f.1, f.2));
            }
        }
        let q2: Vec<String> = q.iter().filter(|t| *t != "mobile").cloned().collect();
        self.0
            .iter()
            .filter(|f| dentro(&q2, &f.0) && (f.0.contains(&"mobile".to_string()) == movil))
            .min_by_key(|f| f.0.len())
            .map(|f| (f.1, f.2))
    }
}

/// Gráfica sin modelo conocido: estimar por la VRAM que pide ("2 GB de video").
pub fn gpu_por_vram(gb: f32) -> u32 {
    match gb {
        g if g >= 12.0 => 400,
        g if g >= 8.0 => 250,
        g if g >= 6.0 => 170,
        g if g >= 4.0 => 110,
        g if g >= 3.0 => 85,
        g if g >= 2.0 => 60,
        g if g >= 1.0 => 35,
        _ => 15,
    }
}

/// Puntaje aproximado de un procesador por su nombre (i5-8400 = 100 en juegos).
/// `hilos`: los reales si es el del equipo; si no, se suponen por gama y año.
pub fn cpu_puntaje(nombre: &str, hilos: Option<u32>) -> Option<u32> {
    let n = nombre.to_lowercase().replace(['-', '(', ')', '®', '™'], " ");
    let p: Vec<&str> = n.split_whitespace().collect();
    let num = |s: &str| s.trim_start_matches(|c: char| !c.is_ascii_digit()).chars().take_while(|c| c.is_ascii_digit()).collect::<String>();
    let sufijo = |s: &str| s.trim_start_matches(|c: char| !c.is_ascii_digit()).trim_start_matches(|c: char| c.is_ascii_digit()).to_string();
    let pos = |w: &str| p.iter().position(|x| *x == w);
    // (año aproximado, gama 3/5/7/9, sufijo del modelo, factor extra)
    let (anio, gama, suf, extra): (f32, u32, String, f32) = if let Some(i) = pos("ultra") {
        let g = p.get(i + 1).and_then(|x| x.parse().ok()).unwrap_or(5);
        let m = p.get(i + 2).copied().unwrap_or("");
        (if num(m).starts_with('2') { 2024.8 } else { 2023.9 }, g, sufijo(m), 1.0)
    } else if let Some(i) = p.iter().position(|x| x.len() == 2 && x.starts_with('i') && x[1..].parse::<u32>().is_ok()) {
        let g: u32 = p[i][1..].parse().unwrap_or(5);
        let m = p.get(i + 1).copied().unwrap_or("");
        let d = num(m);
        let gen: u32 = if d.len() == 5 { d[..2].parse().unwrap_or(10) } else { d.get(..1).and_then(|x| x.parse().ok()).unwrap_or(4) };
        let anio = match gen { 1 => 2010.0, 2 => 2011.0, 3 => 2012.0, 4 => 2013.5, 5 | 6 => 2015.5, 7 => 2017.0, 8 => 2017.8, 9 => 2018.8, 10 => 2020.0, 11 => 2021.0, 12 => 2021.9, 13 => 2022.9, _ => 2023.8 };
        (anio, g.clamp(3, 9), sufijo(m), 1.0)
    } else if let Some(i) = pos("ryzen") {
        let mut j = i + 1;
        if p.get(j) == Some(&"ai") { j += 1; }
        let g = p.get(j).and_then(|x| x.parse().ok()).unwrap_or(5);
        let m = p.iter().skip(j + 1).find(|x| !num(x).is_empty()).copied().unwrap_or("");
        let d = num(m);
        let anio = if p.get(i + 1) == Some(&"ai") || d.len() == 3 { 2024.6 } else {
            match d.chars().next() { Some('1') => 2017.2, Some('2') => 2018.3, Some('3') => 2019.5, Some('4') => 2020.3, Some('5') => 2020.9, Some('6') => 2022.0, Some('7') => 2022.8, Some('8') => 2024.0, _ => 2024.6 }
        };
        let x3d = if sufijo(m).contains("x3d") { 1.15 } else { 1.0 };
        (anio, g.clamp(3, 9), sufijo(m), x3d)
    } else if p.iter().any(|x| x.starts_with("fx")) {
        (2012.0, 5, String::new(), 0.62)
    } else if p.contains(&"phenom") || (p.contains(&"athlon") && p.contains(&"ii")) {
        (2009.0, 3, String::new(), 0.6)
    } else if p.contains(&"core") && (p.contains(&"2") || p.iter().any(|x| x.starts_with("duo") || x.starts_with("quad"))) {
        (2008.0, 3, String::new(), 0.6)
    } else if p.contains(&"pentium") || p.contains(&"celeron") || p.contains(&"athlon") {
        (2017.0, 3, String::new(), 0.6)
    } else if p.contains(&"xeon") {
        (2014.0, 7, String::new(), 0.95)
    } else if p.iter().any(|x| x.starts_with('m') && x.len() == 2) && p.contains(&"apple") {
        (2022.0, 7, String::new(), 1.1)
    } else {
        return None;
    };
    let gama_f = match gama { 3 => 0.85, 5 => 1.0, 7 => 1.08, _ => 1.15 };
    let movil = match suf.as_str() {
        s if s.ends_with('u') || s.ends_with("ue") => 0.7,
        s if s.ends_with('y') => 0.55,
        s if s.starts_with('h') || s.starts_with('p') => 0.8,
        _ => 1.0,
    };
    let hilos = hilos.unwrap_or_else(|| match (gama, anio) {
        (3, a) if a < 2019.0 => 4,
        (3, _) => 8,
        (5, a) if a < 2017.5 => 4,
        (5, a) if a < 2019.5 => 6,
        (5, a) if a < 2021.5 => 12,
        (5, _) => 14,
        (7, a) if a < 2017.5 => 8,
        (7, a) if a < 2021.5 => 16,
        (7, _) => 20,
        (_, a) if a < 2017.5 => 8,
        _ => 24,
    });
    let un_hilo = 100.0 * 1.10f32.powf(anio - 2017.8) * gama_f * movil * extra;
    Some((un_hilo * (hilos.clamp(2, 24) as f32 / 6.0).powf(0.3)).round() as u32)
}

/// Lo que pide un juego (mínimos o recomendados), en puntajes.
#[derive(Default, Debug, Clone, Serialize, serde::Deserialize, PartialEq)]
pub struct Requisito {
    pub gpu: Option<u32>,
    pub cpu: Option<u32>,
    pub ram_gb: Option<f32>,
    pub vram_gb: Option<f32>,
    /// Texto original, para mostrarlo.
    pub gpu_texto: String,
    pub cpu_texto: String,
}

fn quitar_html(h: &str) -> String {
    let h = h.replace("<br>", "\n").replace("<br/>", "\n").replace("<br />", "\n").replace("</li>", "\n");
    let mut out = String::new();
    let mut dentro = false;
    for c in h.chars() {
        match c {
            '<' => dentro = true,
            '>' => dentro = false,
            _ if !dentro => out.push(c),
            _ => {}
        }
    }
    out.replace("&nbsp;", " ").replace("&amp;", "&").replace("&reg;", "").replace("&trade;", "")
}

fn gb_en(s: &str) -> Option<f32> {
    let l: String = s.to_lowercase().replace(',', ".").chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' { c } else { ' ' }).collect();
    let p: Vec<&str> = l.split_whitespace().collect();
    for (i, w) in p.iter().enumerate() {
        let (n, u) = w.split_at(w.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(w.len()));
        let u = if u.is_empty() { p.get(i + 1).copied().unwrap_or("") } else { u };
        if let Ok(v) = n.parse::<f32>() {
            if u.starts_with("gb") { return Some(v); }
            if u.starts_with("mb") { return Some(v / 1024.0); }
        }
    }
    None
}

fn alternativas(s: &str) -> Vec<String> {
    let mut v = vec![s.to_string()];
    for sep in [" or ", " OR ", " Or ", " / ", "/", ",", ";", "|", " o "] {
        v = v.iter().flat_map(|x| x.split(sep).map(str::to_string).collect::<Vec<_>>()).collect();
    }
    v.into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

fn promedio(v: &[u32]) -> Option<u32> {
    (!v.is_empty()).then(|| v.iter().sum::<u32>() / v.len() as u32)
}

/// Lee los requisitos de Steam (pc_requirements.minimum/recommended, en inglés).
pub fn leer_requisito(html: &str, tabla: &TablaGpu) -> Option<Requisito> {
    let txt = quitar_html(html);
    let mut r = Requisito::default();
    for l in txt.lines() {
        let Some((et, valor)) = l.split_once(':') else { continue };
        let et = et.trim().to_lowercase();
        let valor = valor.trim();
        if et.contains("processor") || et == "cpu" {
            r.cpu_texto = valor.to_string();
            r.cpu = promedio(&alternativas(valor).iter().filter_map(|a| cpu_puntaje(a, None)).collect::<Vec<_>>());
        } else if et.contains("graphics") || et.contains("video") || et == "gpu" {
            r.gpu_texto = valor.to_string();
            r.vram_gb = gb_en(valor).filter(|g| *g <= 48.0);
            r.gpu = promedio(&alternativas(valor).iter().filter_map(|a| tabla.buscar(a).map(|x| x.0)).collect::<Vec<_>>())
                .or(r.vram_gb.map(gpu_por_vram));
        } else if et.contains("memory") && !et.contains("video") {
            r.ram_gb = gb_en(valor);
        }
    }
    (r.gpu.is_some() || r.cpu.is_some() || r.ram_gb.is_some()).then_some(r)
}

/// El equipo, ya puntuado.
#[derive(Debug, Clone, Serialize)]
pub struct Equipo {
    pub gpu: u32,
    pub cpu: u32,
    pub ram_gb: f32,
    pub vram_gb: f32,
    /// Ancho x alto de la pantalla principal (para escalar los FPS).
    pub ancho: u32,
    pub alto: u32,
    pub hz: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Estimacion {
    /// FPS aproximados a la resolución de la pantalla, en calidad baja y alta.
    pub fps_bajo: u32,
    pub fps_alto: u32,
    /// Ultra | Alta | Media | Baja | — (no llega)
    pub calidad: &'static str,
    /// sobrado | bien | justo | no
    pub nivel: &'static str,
    /// Qué lo frena: gpu | cpu | "".
    pub limita: &'static str,
    pub avisos: Vec<String>,
}

/// Mínimos ≈ 30 FPS en bajo a 1080p; recomendados ≈ 60 FPS en alto a 1080p.
pub fn estimar(pc: &Equipo, min: Option<&Requisito>, rec: Option<&Requisito>) -> Option<Estimacion> {
    let g_rec = rec.and_then(|r| r.gpu).map(|g| g as f32).or(min.and_then(|m| m.gpu).map(|g| g as f32 * 1.6))?;
    let g_min = min.and_then(|m| m.gpu).map(|g| g as f32).unwrap_or(g_rec / 2.0).min(g_rec);
    let c_rec = rec.and_then(|r| r.cpu).map(|c| c as f32).or(min.and_then(|m| m.cpu).map(|c| c as f32 * 1.5));
    let pixeles = (pc.ancho.max(640) * pc.alto.max(480)) as f32 / (1920.0 * 1080.0);
    let res = pixeles.powf(0.6);
    let g = pc.gpu.max(1) as f32;
    let alto_gpu = 60.0 * (g / g_rec).powf(0.85) / res;
    let bajo_gpu = (30.0 * (g / g_min).powf(0.85) / res).max(alto_gpu * 1.35);
    // Los recomendados de CPU suelen pasarse: con ese procesador se llega a ~90 FPS.
    let cpu_fps = c_rec.map(|c| 90.0 * (pc.cpu.max(1) as f32 / c).powf(0.6)).unwrap_or(f32::MAX);
    let alto = alto_gpu.min(cpu_fps).min(300.0);
    let bajo = bajo_gpu.min(cpu_fps * 1.1).min(300.0);
    let limita = if cpu_fps < alto_gpu { "cpu" } else { "gpu" };
    let (calidad, nivel) = match (bajo, alto) {
        (_, a) if a >= 100.0 => ("Ultra", "sobrado"),
        (_, a) if a >= 55.0 => ("Alta", "bien"),
        (b, a) if b >= 55.0 && a >= 38.0 => ("Media", "bien"),
        (b, _) if b >= 45.0 => ("Baja", "justo"),
        (b, _) if b >= 28.0 => ("Baja", "justo"),
        _ => ("—", "no"),
    };
    let mut avisos = Vec::new();
    if let Some(m) = min.and_then(|m| m.ram_gb) {
        if pc.ram_gb + 0.5 < m {
            avisos.push(format!("Pide {m:.0} GB de RAM y tienes {:.0} GB: puede ir a tirones.", pc.ram_gb));
        }
    }
    if let Some(v) = rec.and_then(|r| r.vram_gb).or(min.and_then(|m| m.vram_gb)) {
        if pc.vram_gb > 0.0 && pc.vram_gb + 0.3 < v {
            avisos.push(format!("Pide {v:.0} GB de memoria de video y tu gráfica tiene {:.0} GB: baja las texturas.", pc.vram_gb));
        }
    }
    if limita == "cpu" {
        avisos.push("Aquí manda el procesador: bajar gráficos casi no sube los FPS.".into());
    }
    Some(Estimacion { fps_bajo: bajo.round() as u32, fps_alto: alto.round() as u32, calidad, nivel, limita, avisos })
}

/// Puntaje total del PC y su gama.
pub fn puntaje_total(pc: &Equipo) -> (u32, &'static str) {
    let ram = (pc.ram_gb / 16.0 * 100.0).min(200.0);
    let t = (0.6 * pc.gpu as f32 + 0.3 * pc.cpu as f32 + 0.1 * ram).round() as u32;
    let gama = match t {
        0..=59 => "Básica: juegos 2D, novelas visuales, indies y juegos viejos",
        60..=139 => "De entrada: la mayoría de juegos en calidad baja o media",
        140..=279 => "Media: casi todo a 1080p en calidad media o alta",
        280..=519 => "Alta: juegos nuevos a 1080p/1440p en calidad alta",
        _ => "Entusiasta: todo al máximo, incluso en 4K",
    };
    (t, gama)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    fn tabla() -> TablaGpu {
        TablaGpu::cargar(include_str!("../../recursos/gpus.tsv"))
    }

    #[test]
    fn gpus_conocidas() {
        let t = tabla();
        assert_eq!(t.buscar("NVIDIA GeForce GTX 1050 Ti").map(|x| x.0), Some(100));
        assert_eq!(t.buscar("NVIDIA GeForce RTX 4060").map(|x| x.0), Some(300));
        let lap = t.buscar("NVIDIA GeForce RTX 4060 Laptop GPU").unwrap().0;
        assert!((200..300).contains(&lap), "{lap}");
        assert_eq!(t.buscar("AMD Radeon RX 6600").map(|x| x.0), Some(270));
        assert!(t.buscar("AMD Radeon RX 6600 XT").unwrap().0 > 270);
        assert!(t.buscar("NVIDIA GeForce GTX 1060 6GB").is_some());
        assert!(t.buscar("GTX 970").is_some());
        assert!(t.buscar("Radeon R9 280").is_some());
        assert!(t.buscar("RTX 3060").is_some());
        assert!(t.buscar("Intel(R) Iris(R) Xe Graphics").is_some());
        assert!(t.buscar("Intel(R) UHD Graphics 620").is_some());
        assert!(t.buscar("AMD Radeon(TM) Graphics").is_none());
        assert!(t.buscar("Microsoft Basic Display Adapter").is_none());
    }

    #[test]
    fn cpus() {
        let i5 = cpu_puntaje("Intel(R) Core(TM) i5-8400 CPU @ 2.80GHz", Some(6)).unwrap();
        assert!((95..=105).contains(&i5), "{i5}");
        let viejo = cpu_puntaje("Intel Core i5-4460", None).unwrap();
        let r5 = cpu_puntaje("AMD Ryzen 5 5600X 6-Core Processor", Some(12)).unwrap();
        let x3d = cpu_puntaje("AMD Ryzen 7 7800X3D", Some(16)).unwrap();
        assert!(viejo < i5 && i5 < r5 && r5 < x3d, "{viejo} {i5} {r5} {x3d}");
        assert!(cpu_puntaje("AMD FX-6300", None).unwrap() < viejo);
        assert!(cpu_puntaje("Intel Core i7-12700H", None).is_some());
        assert!(cpu_puntaje("Intel(R) Core(TM) Ultra 7 155H", None).is_some());
        assert!(cpu_puntaje("AMD Ryzen AI 9 HX 370", None).is_some());
        assert!(cpu_puntaje("3.0 GHz", None).is_none());
    }

    #[test]
    fn steam() {
        let t = tabla();
        let min = leer_requisito("<strong>Minimum:</strong><br><ul class=\"bb_ul\"><li>Requires a 64-bit processor and operating system<br></li><li><strong>OS:</strong> Windows 10<br></li><li><strong>Processor:</strong> Intel Core i5-4460 or AMD FX-6300<br></li><li><strong>Memory:</strong> 8 GB RAM<br></li><li><strong>Graphics:</strong> NVIDIA GeForce GTX 960 2GB or AMD Radeon R7 370 2GB<br></li></ul>", &t).unwrap();
        assert!(min.gpu.is_some() && min.cpu.is_some());
        assert_eq!(min.ram_gb, Some(8.0));
        assert_eq!(min.vram_gb, Some(2.0));
        let rec = leer_requisito("<li><strong>Processor:</strong> Intel Core i7-6700 / AMD Ryzen 5 1600</li><li><strong>Memory:</strong> 12 GB RAM</li><li><strong>Graphics:</strong> NVIDIA GeForce GTX 1060 6GB / AMD Radeon RX 580 8GB</li>", &t).unwrap();
        let pc = Equipo { gpu: 300, cpu: 165, ram_gb: 16.0, vram_gb: 8.0, ancho: 1920, alto: 1080, hz: 144 };
        let e = estimar(&pc, Some(&min), Some(&rec)).unwrap();
        assert!(e.fps_alto >= 90 && e.nivel != "no", "{e:?}");
        let flojo = Equipo { gpu: 40, cpu: 60, ram_gb: 8.0, vram_gb: 0.0, ancho: 1920, alto: 1080, hz: 60 };
        let e2 = estimar(&flojo, Some(&min), Some(&rec)).unwrap();
        assert!(e2.fps_alto < 30, "{e2:?}");
        // Solo VRAM: "DirectX 11 card with 2 GB"
        let v = leer_requisito("<li><strong>Graphics:</strong> DirectX 11 compatible card with 2 GB VRAM</li>", &t).unwrap();
        assert_eq!(v.gpu, Some(60));
    }
}
