//! Reparto de energía entre el procesador y la gráfica integrada.
//!
//! En una gráfica integrada los dos gastan de los mismos vatios. Si la gráfica va a tope y al
//! procesador le sobra, su turbo solo le quita energía al juego: se le quita el turbo. Si
//! entonces pasa a frenar el procesador, se le devuelve. Aquí solo se decide; lo aplica el
//! ayudante de administrador de REX.

/// Muestras seguidas (una cada 10 s) antes de cambiar algo: un menú o una carga no cuentan.
const PARA_CEDER: u8 = 3;
const PARA_VOLVER: u8 = 2;
/// Si ya hubo que devolver el turbo estas veces, este juego necesita al procesador: se deja.
const INTENTOS: u8 = 2;

#[derive(Default)]
pub struct Reparto {
    cedido: bool,
    seguidas: u8,
    vueltas: u8,
}

impl Reparto {
    /// `cpu` = uso total, `nucleo` = el núcleo más ocupado, `gpu` = uso de la gráfica (0–100).
    /// Some(true) = quitar el turbo del procesador; Some(false) = devolverlo; None = seguir igual.
    pub fn paso(&mut self, cpu: f32, nucleo: f32, gpu: f32) -> Option<bool> {
        let toca = if self.cedido {
            gpu < 80.0 && (cpu >= 85.0 || nucleo >= 90.0)
        } else {
            self.vueltas < INTENTOS && gpu >= 90.0 && cpu < 60.0 && nucleo < 90.0
        };
        self.seguidas = if toca { self.seguidas + 1 } else { 0 };
        if self.seguidas < if self.cedido { PARA_VOLVER } else { PARA_CEDER } {
            return None;
        }
        self.seguidas = 0;
        self.cedido = !self.cedido;
        self.vueltas += u8::from(!self.cedido);
        Some(self.cedido)
    }
}

/// Lo medido en los últimos 5 s.
#[derive(Clone, Copy, Default)]
pub struct Muestra {
    pub cpu: f32,
    pub nucleo: f32,
    pub gpu: f32,
    pub fps: f32,
    pub bajo1: f32,
}

/// Repartos que se prueban, de menos a más energía para la gráfica.
/// 0 = como lo tiene el usuario; 1 = turbo del procesador suave; 2 = sin turbo.
pub const NIVELES: u8 = 2;
/// Cada tramo de prueba son 4 muestras (20 s) y la primera no cuenta: el reloj tarda en cambiar.
const TRAMO: u8 = 4;
/// Muestras seguidas (30 s) con la gráfica al límite antes de probar.
const ESPERA: u8 = 6;
/// Por debajo de esto no se distingue del ruido.
const GANA: f32 = 1.02;

enum Fase {
    Mirando,
    /// Se alterna reparto de ahora y candidato, dos veces: así un cambio de escena no engaña.
    Probando { candidato: u8, tramo: usize, n: u8, fps: [f32; 4], bajo: [f32; 4] },
    Listo,
}

/// Busca el reparto con más FPS de verdad: prueba, mide y se queda solo con lo que mejora.
pub struct Afinador {
    nivel: u8,
    siguiente: u8,
    fase: Fase,
    seguidas: u8,
    fallidas: u8,
    vueltas: u8,
    /// FPS medios sin tocar nada y con el reparto elegido (de la misma prueba).
    pub antes: f32,
    pub ahora: f32,
    /// Repartos que se llegaron a medir bien.
    pub medidos: u8,
}

impl Default for Afinador {
    fn default() -> Self {
        Self { nivel: 0, siguiente: 1, fase: Fase::Mirando, seguidas: 0, fallidas: 0, vueltas: 0, antes: 0.0, ahora: 0.0, medidos: 0 }
    }
}

impl Afinador {
    pub fn nivel(&self) -> u8 {
        self.nivel
    }
    pub fn listo(&self) -> bool {
        matches!(self.fase, Fase::Listo)
    }
    /// Cuánto ganó, en % (0 si se quedó como estaba).
    pub fn mejora(&self) -> f32 {
        if self.nivel == 0 || self.antes <= 0.0 { 0.0 } else { (self.ahora / self.antes - 1.0) * 100.0 }
    }

    /// Una muestra cada 5 s. Some(n) = poner ya el reparto n.
    pub fn paso(&mut self, m: Muestra) -> Option<u8> {
        let limita_gpu = m.gpu >= 90.0 && m.nucleo < 95.0 && m.fps > 0.0;
        match &mut self.fase {
            Fase::Mirando => {
                self.seguidas = if limita_gpu { self.seguidas + 1 } else { 0 };
                if self.seguidas < ESPERA {
                    return None;
                }
                self.seguidas = 0;
                self.fase = Fase::Probando { candidato: self.siguiente, tramo: 0, n: 0, fps: [0.0; 4], bajo: [0.0; 4] };
                None
            }
            Fase::Probando { candidato, tramo, n, fps, bajo } => {
                if m.fps <= 0.0 {
                    return self.repetir(); // minimizado o cargando
                }
                *n += 1;
                if *n > 1 {
                    let k = f32::from(TRAMO - 1);
                    fps[*tramo] += m.fps / k;
                    bajo[*tramo] += m.bajo1 / k;
                }
                if *n < TRAMO {
                    return None;
                }
                *n = 0;
                *tramo += 1;
                let (c, f, b) = (*candidato, *fps, *bajo);
                match *tramo {
                    1 | 3 => Some(c),
                    2 => Some(self.nivel),
                    _ => self.decidir(c, f, b),
                }
            }
            Fase::Listo => {
                // El juego pasó a depender del procesador (otra zona): se le devuelve la energía.
                let falta_cpu = self.nivel > 0 && m.gpu < 80.0 && m.fps > 0.0 && (m.cpu >= 85.0 || m.nucleo >= 90.0);
                self.seguidas = if falta_cpu { self.seguidas + 1 } else { 0 };
                if self.seguidas < 4 {
                    return None;
                }
                self.vueltas += 1;
                let (vueltas, medidos) = (self.vueltas, self.medidos);
                *self = Self { vueltas, medidos, ..Self::default() };
                if vueltas >= INTENTOS {
                    self.fase = Fase::Listo;
                }
                Some(0)
            }
        }
    }

    /// La prueba no valió: volver al reparto de ahora y esperar otro momento.
    fn repetir(&mut self) -> Option<u8> {
        self.fallidas += 1;
        self.fase = if self.fallidas >= 5 { Fase::Listo } else { Fase::Mirando };
        Some(self.nivel)
    }

    fn decidir(&mut self, c: u8, fps: [f32; 4], bajo: [f32; 4]) -> Option<u8> {
        let [a1, b1, a2, b2] = fps;
        // Si los dos tramos iguales no se parecen, cambió la escena.
        if (a1 / a2 - 1.0).abs() > 0.08 || (b1 / b2 - 1.0).abs() > 0.08 {
            return self.repetir();
        }
        self.medidos += 1;
        let (a, b) = ((a1 + a2) / 2.0, (b1 + b2) / 2.0);
        // Más FPS en las dos rondas y sin empeorar los momentos lentos.
        let gana = b >= a * GANA && b1 > a1 && b2 > a2 && bajo[1] + bajo[3] >= (bajo[0] + bajo[2]) * 0.95;
        if gana {
            // Con dos mejoras seguidas, «antes» sigue siendo sin tocar nada.
            self.antes = if self.nivel == 0 { a } else { b * self.antes / (self.ahora * b / a) };
            self.ahora = b;
            self.nivel = c;
        }
        self.siguiente = c + 1;
        self.fase = if c >= NIVELES { Fase::Listo } else { Fase::Mirando };
        Some(self.nivel)
    }
}

/// Una gráfica de verdad (no la básica de Windows ni las de software), según DirectX.
#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Grafica {
    pub nombre: String,
    /// Usa la misma memoria que el procesador (APU).
    pub integrada: bool,
    /// Memoria propia; en una integrada, la que le reserva la BIOS.
    pub vram_mb: u64,
    /// `luid_0x…_0x…`, como la nombran los contadores de Windows: para saber cuál usa un juego.
    pub luid: String,
}

/// Las gráficas del equipo (se mira una vez). Vacío si no se pudo saber.
pub fn graficas() -> &'static [Grafica] {
    static TODAS: std::sync::OnceLock<Vec<Grafica>> = std::sync::OnceLock::new();
    #[cfg(windows)]
    return TODAS.get_or_init(|| mirar().unwrap_or_default());
    #[cfg(not(windows))]
    TODAS.get_or_init(Vec::new)
}

/// true si todas las gráficas son integradas: comparten RAM y energía con el procesador.
/// false si hay una dedicada o no se pudo saber.
pub fn solo_integrada() -> bool {
    !graficas().is_empty() && graficas().iter().all(|g| g.integrada)
}

/// None si DirectX falla en alguna.
#[cfg(windows)]
fn mirar() -> Option<Vec<Grafica>> {
    use windows::Win32::Foundation::HMODULE;
    use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_UNKNOWN;
    use windows::Win32::Graphics::Direct3D11::*;
    use windows::Win32::Graphics::Dxgi::*;
    let mut v = Vec::new();
    unsafe {
        let f: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        for i in 0.. {
            let Ok(a) = f.EnumAdapters1(i) else { break };
            let d = a.GetDesc1().ok()?;
            // 0x1414 = Microsoft: la gráfica básica de Windows o la de una máquina virtual.
            if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 || d.VendorId == 0x1414 {
                continue;
            }
            let mut disp: Option<ID3D11Device> = None;
            D3D11CreateDevice(
                &a,
                D3D_DRIVER_TYPE_UNKNOWN,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_FLAG(0),
                None,
                D3D11_SDK_VERSION,
                Some(&mut disp),
                None,
                None,
            )
            .ok()?;
            let mut o = D3D11_FEATURE_DATA_D3D11_OPTIONS2::default();
            disp?
                .CheckFeatureSupport(
                    D3D11_FEATURE_D3D11_OPTIONS2,
                    (&raw mut o).cast(),
                    std::mem::size_of_val(&o) as u32,
                )
                .ok()?;
            let fin = d.Description.iter().position(|c| *c == 0).unwrap_or(d.Description.len());
            v.push(Grafica {
                nombre: String::from_utf16_lossy(&d.Description[..fin]).trim().to_string(),
                integrada: o.UnifiedMemoryArchitecture.as_bool(),
                vram_mb: d.DedicatedVideoMemory as u64 / 1_048_576,
                luid: format!("luid_0x{:08X}_0x{:08X}", d.AdapterLuid.HighPart, d.AdapterLuid.LowPart),
            });
        }
    }
    Some(v)
}

/// Qué gráfica usa un juego, según los contadores de Windows
/// (`pid_1234_luid_0x00000000_0x0000C3F1_phys_0_eng_0_engtype_3D`). None si casi no la usa.
pub fn grafica_del_juego<'a>(motores: &[(String, f64)], pid: u32, graficas: &'a [Grafica]) -> Option<&'a Grafica> {
    let prefijo = format!("pid_{pid}_");
    let uso = |g: &Grafica| -> f64 {
        let luid = g.luid.to_lowercase();
        motores
            .iter()
            .filter(|(n, _)| n.starts_with(&prefijo) && n.to_lowercase().contains(&luid) && n.ends_with("engtype_3D"))
            .map(|(_, v)| v)
            .sum()
    };
    graficas.iter().map(|g| (g, uso(g))).filter(|(_, u)| *u >= 10.0).max_by(|a, b| a.1.total_cmp(&b.1)).map(|(g, _)| g)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn cede_solo_si_la_grafica_frena_un_rato() {
        let mut r = Reparto::default();
        assert_eq!(r.paso(30.0, 60.0, 97.0), None);
        assert_eq!(r.paso(30.0, 60.0, 97.0), None);
        assert_eq!(r.paso(30.0, 60.0, 40.0), None); // un menú: vuelve a contar
        assert_eq!(r.paso(30.0, 60.0, 97.0), None);
        assert_eq!(r.paso(30.0, 60.0, 97.0), None);
        assert_eq!(r.paso(30.0, 60.0, 97.0), Some(true));
        assert_eq!(r.paso(30.0, 60.0, 97.0), None);
        // Límite de FPS o menú: ni la gráfica ni el procesador frenan, no se toca.
        assert_eq!(r.paso(20.0, 40.0, 30.0), None);
        assert_eq!(r.paso(20.0, 40.0, 30.0), None);
    }

    #[test]
    fn devuelve_y_se_rinde_si_el_juego_necesita_al_procesador() {
        let mut r = Reparto::default();
        for _ in 0..INTENTOS {
            let c: Vec<_> = (0..3).map(|_| r.paso(40.0, 70.0, 95.0)).collect();
            assert_eq!(c[2], Some(true));
            assert_eq!(r.paso(50.0, 99.0, 60.0), None);
            assert_eq!(r.paso(50.0, 99.0, 60.0), Some(false));
        }
        assert!((0..20).all(|_| r.paso(40.0, 70.0, 95.0).is_none()));
    }

    #[test]
    fn un_nucleo_lleno_no_se_frena() {
        let mut r = Reparto::default();
        assert!((0..10).all(|_| r.paso(25.0, 98.0, 95.0).is_none()));
    }

    /// Juego de mentira: `fps(nivel)` y la carga. Devuelve el afinador tras `pasos` muestras.
    fn jugar(pasos: usize, mut m: impl FnMut(u8, usize) -> Muestra) -> Afinador {
        let (mut a, mut puesto) = (Afinador::default(), 0);
        for i in 0..pasos {
            if let Some(n) = a.paso(m(puesto, i)) {
                puesto = n;
            }
        }
        assert_eq!(puesto, a.nivel(), "lo puesto y lo elegido no coinciden");
        a
    }
    fn gpu_limita(fps: f32) -> Muestra {
        Muestra { cpu: 30.0, nucleo: 60.0, gpu: 97.0, fps, bajo1: fps * 0.7 }
    }

    #[test]
    fn se_queda_con_lo_que_mas_fps_da() {
        // El ruido (±1 %) no impide ver que sin turbo va mejor.
        let a = jugar(80, |n, i| gpu_limita([50.0, 52.0, 56.0][n as usize] * (1.0 + (i % 3) as f32 * 0.01 - 0.01)));
        assert!(a.listo() && a.nivel() == 2 && a.medidos == 2);
        assert!((a.mejora() - 12.0).abs() < 1.5, "{}", a.mejora());
    }

    #[test]
    fn si_no_mejora_deja_todo_igual() {
        let a = jugar(80, |n, _| gpu_limita([50.0, 50.5, 47.0][n as usize]));
        assert!(a.listo() && a.nivel() == 0 && a.mejora() == 0.0);
        // Más FPS pero con peores tirones: tampoco.
        let a = jugar(80, |n, _| Muestra { bajo1: [35.0, 20.0, 20.0][n as usize], ..gpu_limita([50.0, 54.0, 54.0][n as usize]) });
        assert_eq!(a.nivel(), 0);
    }

    #[test]
    fn un_cambio_de_escena_no_cuenta_como_mejora() {
        let a = jugar(600, |_, i| gpu_limita(50.0 + ((i / 5) * 37 % 60) as f32));
        assert!(a.listo() && a.nivel() == 0, "nivel {}", a.nivel());
    }

    #[test]
    fn no_prueba_si_frena_el_procesador_o_no_hay_fps() {
        let a = jugar(60, |_, _| Muestra { gpu: 60.0, nucleo: 99.0, ..gpu_limita(50.0) });
        assert!(!a.listo() && a.medidos == 0);
        assert_eq!(jugar(60, |_, _| gpu_limita(0.0)).medidos, 0);
    }

    #[test]
    fn devuelve_la_energia_si_pasa_a_frenar_el_procesador() {
        let a = jugar(100, |n, i| if i < 80 { gpu_limita([50.0, 53.0, 56.0][n as usize]) } else { Muestra { gpu: 60.0, nucleo: 99.0, ..gpu_limita(70.0) } });
        assert_eq!(a.nivel(), 0);
    }

    #[test]
    fn sabe_que_grafica_usa_el_juego() {
        let g = |n: &str, i, l: &str| Grafica { nombre: n.into(), integrada: i, vram_mb: 0, luid: l.into() };
        let v = [g("Integrada", true, "luid_0x00000000_0x0000AAAA"), g("RTX", false, "luid_0x00000000_0x0000BBBB")];
        let m = |pid: u32, l: &str, u: f64| (format!("pid_{pid}_luid_0x00000000_0x0000{l}_phys_0_eng_0_engtype_3D"), u);
        let motores = [m(7, "AAAA", 80.0), m(7, "BBBB", 2.0), m(70, "BBBB", 90.0)];
        assert_eq!(grafica_del_juego(&motores, 7, &v).unwrap().nombre, "Integrada");
        assert_eq!(grafica_del_juego(&motores, 70, &v).unwrap().nombre, "RTX");
        assert!(grafica_del_juego(&motores, 8, &v).is_none());
    }

    /// En cualquier Windows: se puede preguntar sin fallar (el resultado depende del equipo).
    #[test]
    #[cfg(windows)]
    fn se_puede_mirar() {
        println!("graficas={:?} solo_integrada={}", graficas(), solo_integrada());
    }
}
