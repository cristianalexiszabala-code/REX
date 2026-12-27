//! rex-monitor: monitoreo ligero para REX (CPU, RAM, GPU, VRAM/memoria compartida, temperaturas, batería).
//!
//! - No necesita permisos de administrador.
//! - CPU y RAM: crate `sysinfo` (MIT).
//! - GPU: contadores de rendimiento de Windows (PDH "GPU Engine" y "GPU Adapter Memory"),
//!   los mismos que usa el Administrador de tareas. Funciona con AMD, NVIDIA e Intel.
//! - Temperaturas: lo que Windows exponga por `sysinfo` (puede venir vacío en portátiles AMD;
//!   para la temperatura de la GPU AMD usar ADLX, ver el informe).
//!
//! - FPS y cuadros generados: `fps` (PresentMon de Intel, proceso aparte).
//! - Mini panel encima del juego: `mini` (Win32/GDI nativo, sin WebView).
//!
//! Uso típico desde Tauri: crear un `Monitor` una vez, llamar `sample()` cada 1 s en un hilo
//! y emitir el `Snapshot` al frontend con `app.emit("rex://monitor", &snap)`.

pub mod fps;
#[cfg(windows)]
pub mod mini;
pub mod reparto;
pub mod ventilador;

use serde::Serialize;
use sysinfo::{Components, Pid, ProcessesToUpdate, System};

#[derive(Debug, Clone, Default, Serialize)]
pub struct Snapshot {
    /// Uso total de CPU, 0–100.
    pub cpu_percent: f32,
    /// Uso por hilo lógico, 0–100.
    pub cpu_per_core: Vec<f32>,
    pub cpu_freq_mhz: u64,
    pub ram_total_bytes: u64,
    pub ram_used_bytes: u64,
    /// Uso de la GPU, 0–100 (motor más ocupado, como el Administrador de tareas). None si no está disponible.
    pub gpu_percent: Option<f32>,
    /// Memoria de GPU dedicada en uso (en la 780M es pequeña: la "VRAM" reservada por la BIOS).
    pub gpu_dedicated_bytes: Option<u64>,
    /// Memoria compartida (RAM del sistema) usada por la GPU. Clave en gráficas integradas.
    pub gpu_shared_bytes: Option<u64>,
    /// Datos del juego vigilado (si se indicó su PID).
    pub game: Option<GameUsage>,
    /// Sensores de temperatura que Windows expone (°C). Puede estar vacío.
    pub temperatures: Vec<Temperature>,
    pub battery: Option<Battery>,
    /// Temperatura de la GPU (la misma que el Administrador de tareas, sin administrador).
    pub gpu_temp: Option<f32>,
    /// Vatios del procesador entero (en una APU incluye la gráfica). None si el equipo no los da.
    pub vatios: Option<f32>,
    /// Gráfica que usa el juego vigilado, si se sabe.
    pub grafica_juego: Option<reparto::Grafica>,
    /// FPS del juego si el mini panel los está midiendo (lo rellena REX, no `sample`).
    pub fps: Option<fps::Fps>,
}

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct GameUsage {
    pub pid: u32,
    pub cpu_percent: f32,
    pub ram_bytes: u64,
    pub gpu_percent: Option<f32>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Temperature {
    pub label: String,
    pub celsius: f32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Battery {
    pub plugged_in: bool,
    pub percent: Option<u8>,
}

pub struct Monitor {
    sys: System,
    components: Option<Components>,
    #[cfg(windows)]
    gpu: Option<win::GpuCounters>,
}

impl Monitor {
    /// Falla solo si el sistema no deja leer CPU/RAM. Si la GPU o los sensores
    /// no están disponibles, sigue funcionando sin ellos.
    pub fn new() -> Result<Self, String> {
        let mut sys = System::new().map_err(|e| format!("sysinfo: {e:?}"))?;
        sys.refresh_cpu_all();
        sys.refresh_memory();
        Ok(Self {
            sys,
            components: Components::new_with_refreshed_list().ok(),
            #[cfg(windows)]
            gpu: win::GpuCounters::open().ok(),
        })
    }

    /// Toma una muestra. Llamar como mucho una vez por segundo: el uso de CPU y GPU
    /// se calcula como diferencia con la muestra anterior.
    pub fn sample(&mut self, game_pid: Option<u32>) -> Snapshot {
        self.sys.refresh_cpu_all();
        self.sys.refresh_memory();
        if let Some(c) = self.components.as_mut() {
            c.refresh(false);
        }

        let cpus = self.sys.cpus();
        let mut snap = Snapshot {
            cpu_percent: self.sys.global_cpu_usage(),
            cpu_per_core: cpus.iter().map(|c| c.usage()).collect(),
            cpu_freq_mhz: cpus.iter().map(|c| c.frequency()).max().unwrap_or(0),
            ram_total_bytes: self.sys.total_memory(),
            ram_used_bytes: self.sys.used_memory(),
            temperatures: self
                .components
                .iter()
                .flat_map(|c| c.iter())
                .filter_map(|c| {
                    c.temperature()
                        .filter(|t| t.is_finite() && *t > 0.0 && *t < 125.0)
                        .map(|t| Temperature {
                            label: c.label().to_string(),
                            celsius: t,
                        })
                })
                .collect(),
            battery: battery(),
            ..Default::default()
        };

        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut engines: Vec<(String, f64)> = Vec::new();
        #[cfg(windows)]
        if let Some(gpu) = self.gpu.as_mut()
            && let Ok(s) = gpu.collect()
        {
            engines = s.engines;
            snap.vatios = vatios(&s.energia);
            snap.gpu_dedicated_bytes = Some(s.dedicated_bytes);
            snap.gpu_shared_bytes = Some(s.shared_bytes);
            for (nombre, decimas_k) in s.thermal {
                let c = (decimas_k / 10.0 - 273.15) as f32;
                if c > 0.0 && c < 125.0 {
                    let zona = nombre.rsplit('.').next().unwrap_or(&nombre).to_uppercase();
                    snap.temperatures.push(Temperature {
                        label: format!("Placa / CPU ({zona})"),
                        celsius: c,
                    });
                }
            }
        }
        #[cfg(windows)]
        {
            snap.gpu_temp = win::gpu_temp();
        }
        if !engines.is_empty() {
            snap.gpu_percent = Some(gpu_usage(&engines, None));
        }
        #[cfg(target_os = "linux")]
        {
            let (uso, vram, gtt) = gpu_linux();
            snap.gpu_percent = uso;
            snap.gpu_dedicated_bytes = vram;
            snap.gpu_shared_bytes = gtt;
        }

        if let Some(pid) = game_pid {
            let p = Pid::from_u32(pid);
            self.sys
                .refresh_processes(ProcessesToUpdate::Some(&[p]), true);
            snap.grafica_juego = reparto::grafica_del_juego(&engines, pid, reparto::graficas()).cloned();
            if let Some(proc_) = self.sys.process(p) {
                let cores = self.sys.cpus().len().max(1) as f32;
                snap.game = Some(GameUsage {
                    pid,
                    // sysinfo da el % sobre un solo núcleo; se normaliza a 0–100 del total.
                    cpu_percent: (proc_.cpu_usage() / cores).min(100.0),
                    ram_bytes: proc_.memory(),
                    gpu_percent: (!engines.is_empty()).then(|| gpu_usage(&engines, Some(pid))),
                });
            }
        }
        snap
    }
}

/// Vatios del procesador entre los medidores que enseña Windows (en milivatios). El del paquete
/// (`RAPL_Package0_PKG`) ya incluye los demás, que son sus partes: no se suman.
#[cfg_attr(not(windows), allow(dead_code))]
fn vatios(medidores: &[(String, f64)]) -> Option<f32> {
    let w: f64 = medidores
        .iter()
        .filter(|(n, _)| n.to_uppercase().ends_with("_PKG"))
        .map(|(_, mw)| mw / 1000.0)
        .sum();
    (w > 0.5 && w < 1000.0).then_some(w as f32)
}

/// Uso de GPU estilo Administrador de tareas: suma por tipo de motor (3D, Copy, VideoDecode…)
/// y se queda con el tipo más ocupado. `pid` = Some filtra un proceso.
/// Nombres de instancia: `pid_1234_luid_0x0_0x1_phys_0_eng_0_engtype_3D`.
pub fn gpu_usage(engines: &[(String, f64)], pid: Option<u32>) -> f32 {
    use std::collections::HashMap;
    let mut by_type: HashMap<&str, f64> = HashMap::new();
    for (name, value) in engines {
        let Some((p, engtype)) = parse_engine_instance(name) else {
            continue;
        };
        if pid.is_some_and(|want| want != p) {
            continue;
        }
        *by_type.entry(engtype).or_default() += value.max(0.0);
    }
    by_type.values().cloned().fold(0.0, f64::max).min(100.0) as f32
}

fn parse_engine_instance(name: &str) -> Option<(u32, &str)> {
    let rest = name.strip_prefix("pid_")?;
    let pid: u32 = rest.split('_').next()?.parse().ok()?;
    let engtype = name.rsplit_once("engtype_")?.1;
    Some((pid, engtype))
}

#[cfg(windows)]
fn battery() -> Option<Battery> {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    let mut st = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut st) }.ok()?;
    if st.BatteryFlag == 128 {
        return None; // sin batería (PC de escritorio)
    }
    Some(Battery {
        plugged_in: st.ACLineStatus == 1,
        percent: (st.BatteryLifePercent <= 100).then_some(st.BatteryLifePercent),
    })
}

/// CAZU (Linux): batería desde /sys/class/power_supply.
#[cfg(target_os = "linux")]
fn battery() -> Option<Battery> {
    let mut bat = None;
    let mut red = None;
    for e in std::fs::read_dir("/sys/class/power_supply").ok()?.flatten() {
        let d = e.path();
        let tipo = std::fs::read_to_string(d.join("type")).unwrap_or_default();
        match tipo.trim() {
            "Battery" if bat.is_none() => {
                bat = Some(
                    std::fs::read_to_string(d.join("capacity"))
                        .ok()
                        .and_then(|c| c.trim().parse::<u8>().ok())
                        .filter(|p| *p <= 100),
                );
            }
            "Mains" | "USB" => {
                if std::fs::read_to_string(d.join("online")).is_ok_and(|o| o.trim() == "1") {
                    red = Some(true);
                } else if red.is_none() {
                    red = Some(false);
                }
            }
            _ => {}
        }
    }
    let percent = bat?;
    Some(Battery {
        plugged_in: red.unwrap_or(false),
        percent,
    })
}

#[cfg(not(any(windows, target_os = "linux")))]
fn battery() -> Option<Battery> {
    None
}

/// CAZU (Linux): uso de la GPU que da el driver (AMD amdgpu e Intel xe lo exponen en
/// gpu_busy_percent) y memoria de vídeo usada. NVIDIA no lo pone en /sys: queda vacío.
#[cfg(target_os = "linux")]
fn gpu_linux() -> (Option<f32>, Option<u64>, Option<u64>) {
    let mut uso: Option<f32> = None;
    let (mut vram, mut gtt) = (None, None);
    for e in std::fs::read_dir("/sys/class/drm")
        .into_iter()
        .flatten()
        .flatten()
    {
        let n = e.file_name().to_string_lossy().to_string();
        if !n.starts_with("card") || n.contains('-') {
            continue;
        }
        let d = e.path().join("device");
        let leer = |f: &str| {
            std::fs::read_to_string(d.join(f))
                .ok()
                .and_then(|t| t.trim().parse::<u64>().ok())
        };
        if let Some(p) = leer("gpu_busy_percent") {
            uso = Some(uso.unwrap_or(0.0).max(p as f32));
        }
        if let Some(v) = leer("mem_info_vram_used") {
            vram = Some(vram.unwrap_or(0) + v);
        }
        if let Some(g) = leer("mem_info_gtt_used") {
            gtt = Some(gtt.unwrap_or(0) + g);
        }
    }
    (uso, vram, gtt)
}

#[cfg(windows)]
mod win {
    use windows::Win32::System::Performance::*;
    use windows::core::{PCWSTR, w};

    pub struct GpuSample {
        pub engines: Vec<(String, f64)>,
        pub dedicated_bytes: u64,
        pub shared_bytes: u64,
        /// Zonas térmicas ACPI (décimas de Kelvin). Sin administrador; puede venir vacío.
        pub thermal: Vec<(String, f64)>,
        /// Medidores de energía, en milivatios. Muchos equipos no tienen.
        pub energia: Vec<(String, f64)>,
    }

    pub struct GpuCounters {
        query: PDH_HQUERY,
        engine: PDH_HCOUNTER,
        dedicated: PDH_HCOUNTER,
        shared: PDH_HCOUNTER,
        thermal: Option<PDH_HCOUNTER>,
        energia: Option<PDH_HCOUNTER>,
    }

    // Los handles de PDH se pueden usar desde otro hilo si no hay acceso simultáneo.
    unsafe impl Send for GpuCounters {}

    impl GpuCounters {
        pub fn open() -> Result<Self, u32> {
            unsafe {
                let mut query = PDH_HQUERY::default();
                check(PdhOpenQueryW(PCWSTR::null(), 0, &mut query))?;
                let add = |path: PCWSTR| -> Result<PDH_HCOUNTER, u32> {
                    let mut c = PDH_HCOUNTER::default();
                    check(PdhAddEnglishCounterW(query, path, 0, &mut c))?;
                    Ok(c)
                };
                let built = (|| {
                    Ok::<_, u32>((
                        add(w!("\\GPU Engine(*)\\Utilization Percentage"))?,
                        add(w!("\\GPU Adapter Memory(*)\\Dedicated Usage"))?,
                        add(w!("\\GPU Adapter Memory(*)\\Shared Usage"))?,
                    ))
                })();
                let (engine, dedicated, shared) = match built {
                    Ok(v) => v,
                    Err(e) => {
                        PdhCloseQuery(query);
                        return Err(e);
                    }
                };
                // Opcional: si el equipo no tiene zonas térmicas, seguimos sin ellas.
                let thermal = add(w!(
                    "\\Thermal Zone Information(*)\\High Precision Temperature"
                ))
                .ok();
                let energia = add(w!("\\Energy Meter(*)\\Power")).ok();
                // Primera lectura: los contadores de porcentaje necesitan dos muestras.
                let _ = PdhCollectQueryData(query);
                Ok(Self {
                    query,
                    engine,
                    dedicated,
                    shared,
                    thermal,
                    energia,
                })
            }
        }

        pub fn collect(&mut self) -> Result<GpuSample, u32> {
            unsafe {
                check(PdhCollectQueryData(self.query))?;
                let engines = read_array(self.engine)?;
                let sum = |c| {
                    read_array(c).map(|v| v.iter().map(|(_, x)| x.max(0.0)).sum::<f64>() as u64)
                };
                Ok(GpuSample {
                    engines,
                    dedicated_bytes: sum(self.dedicated).unwrap_or(0),
                    shared_bytes: sum(self.shared).unwrap_or(0),
                    thermal: self
                        .thermal
                        .and_then(|c| read_array(c).ok())
                        .unwrap_or_default(),
                    energia: self
                        .energia
                        .and_then(|c| read_array(c).ok())
                        .unwrap_or_default(),
                })
            }
        }
    }

    impl Drop for GpuCounters {
        fn drop(&mut self) {
            unsafe {
                PdhCloseQuery(self.query);
            }
        }
    }

    /// Temperatura de la GPU más caliente vía D3DKMT (WDDM 2.4+, Windows 10 1803+).
    /// Las integradas suelen dar 0: se ignoran.
    pub fn gpu_temp() -> Option<f32> {
        use windows::Wdk::Graphics::Direct3D::*;
        unsafe {
            let mut lista = D3DKMT_ENUMADAPTERS2::default();
            if D3DKMTEnumAdapters2(&mut lista).is_err() || lista.NumAdapters == 0 {
                return None;
            }
            let mut ad = vec![D3DKMT_ADAPTERINFO::default(); lista.NumAdapters as usize];
            lista.pAdapters = ad.as_mut_ptr();
            if D3DKMTEnumAdapters2(&mut lista).is_err() {
                return None;
            }
            let mut mejor: Option<f32> = None;
            for a in &ad[..lista.NumAdapters as usize] {
                let mut perf = D3DKMT_ADAPTER_PERFDATA::default();
                let mut q = D3DKMT_QUERYADAPTERINFO {
                    hAdapter: a.hAdapter,
                    Type: KMTQAITYPE_ADAPTERPERFDATA,
                    pPrivateDriverData: &mut perf as *mut _ as *mut _,
                    PrivateDriverDataSize: std::mem::size_of::<D3DKMT_ADAPTER_PERFDATA>() as u32,
                };
                if D3DKMTQueryAdapterInfo(&mut q).is_ok() {
                    let c = perf.Temperature as f32 / 10.0; // décimas de °C
                    if c > 1.0 && c < 125.0 {
                        mejor = Some(mejor.map_or(c, |m| m.max(c)));
                    }
                }
                let _ = D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER {
                    hAdapter: a.hAdapter,
                });
            }
            mejor
        }
    }

    fn check(status: u32) -> Result<(), u32> {
        if status == 0 { Ok(()) } else { Err(status) }
    }

    unsafe fn read_array(counter: PDH_HCOUNTER) -> Result<Vec<(String, f64)>, u32> {
        let mut size = 0u32;
        let mut count = 0u32;
        let st = unsafe {
            PdhGetFormattedCounterArrayW(counter, PDH_FMT_DOUBLE, &mut size, &mut count, None)
        };
        if st != PDH_MORE_DATA {
            return if st == 0 { Ok(Vec::new()) } else { Err(st) };
        }
        // Buffer alineado a u64; PDH escribe primero los items y después los nombres.
        let mut buf = vec![0u64; (size as usize).div_ceil(8)];
        let items = buf.as_mut_ptr() as *mut PDH_FMT_COUNTERVALUE_ITEM_W;
        check(unsafe {
            PdhGetFormattedCounterArrayW(
                counter,
                PDH_FMT_DOUBLE,
                &mut size,
                &mut count,
                Some(items),
            )
        })?;
        let slice = unsafe { std::slice::from_raw_parts(items, count as usize) };
        Ok(slice
            .iter()
            .filter(|it| it.FmtValue.CStatus == 0) // PDH_CSTATUS_VALID_DATA
            .map(|it| {
                let name = unsafe { it.szName.to_string() }.unwrap_or_default();
                (name, unsafe { it.FmtValue.Anonymous.doubleValue })
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(name: &str, v: f64) -> (String, f64) {
        (name.to_string(), v)
    }

    #[test]
    fn suma_por_tipo_y_toma_el_maximo() {
        let engines = vec![
            e("pid_10_luid_0x0_0x1_phys_0_eng_0_engtype_3D", 30.0),
            e("pid_20_luid_0x0_0x1_phys_0_eng_0_engtype_3D", 25.0),
            e("pid_10_luid_0x0_0x1_phys_0_eng_4_engtype_VideoDecode", 40.0),
        ];
        assert_eq!(gpu_usage(&engines, None), 55.0); // 3D = 30 + 25
        assert_eq!(gpu_usage(&engines, Some(10)), 40.0); // VideoDecode de pid 10
        assert_eq!(gpu_usage(&engines, Some(99)), 0.0);
    }

    #[test]
    fn ignora_nombres_raros_y_limita_a_100() {
        let engines = vec![
            e("basura", 50.0),
            e("pid_1_x_engtype_3D", 80.0),
            e("pid_2_x_engtype_3D", 70.0),
        ];
        assert_eq!(gpu_usage(&engines, None), 100.0);
    }

    #[test]
    fn muestra_en_linux_no_falla() {
        let mut m = Monitor::new().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(250));
        let s = m.sample(Some(std::process::id()));
        assert!(s.ram_total_bytes > 0);
        assert!(s.cpu_percent >= 0.0 && s.cpu_percent <= 100.0);
        assert!(s.game.is_some());
        assert!(serde_json::to_string(&s).unwrap().contains("cpu_percent"));
    }
}
