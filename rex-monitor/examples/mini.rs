//! Prueba del mini panel nativo y de cuánta RAM gasta (lo corre GitHub Actions en Windows).
//! cargo run --release --example mini -- [segundos] [ruta PresentMon.exe]
//! Imprime la RAM del proceso sin panel y con panel, y la de PresentMon si se le pasa.

#[cfg(windows)]
fn ram_propia_mb() -> f64 {
    use windows::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS_EX};
    use windows::Win32::System::Threading::GetCurrentProcess;
    let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
    unsafe {
        let _ = GetProcessMemoryInfo(
            GetCurrentProcess(),
            &mut c as *mut _ as *mut _,
            std::mem::size_of_val(&c) as u32,
        );
    }
    // Memoria privada en uso (la columna «Memoria» del Administrador de tareas).
    c.PrivateUsage as f64 / 1_048_576.0
}

#[cfg(windows)]
fn main() {
    use rex_monitor::mini::{Config, Trozo, mostrar, poner};
    let args: Vec<String> = std::env::args().collect();
    let seg: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(8);
    let mut m = rex_monitor::Monitor::new().expect("monitor");
    std::thread::sleep(std::time::Duration::from_secs(1));
    let _ = m.sample(None);
    let antes = ram_propia_mb();

    let mut pm = args.get(2).map(|p| {
        rex_monitor::fps::Medidor::arrancar(std::path::Path::new(p), std::process::id())
            .expect("PresentMon")
    });
    mostrar(Config {
        pos: "si".into(),
        escala: 1.0,
        opacidad: 85,
    });
    for i in 0..seg {
        std::thread::sleep(std::time::Duration::from_secs(1));
        let s = m.sample(None);
        let t = |e: &str, v: String| Trozo {
            etiqueta: e.into(),
            valor: v,
            alto: false,
        };
        let f = pm.as_mut().map(|p| p.tomar()).unwrap_or_default();
        poner(vec![
            t("FPS", format!("{}", 140 + i % 5)),
            t("FG", "+70".into()),
            t("CPU", format!("{:.0}%", s.cpu_percent)),
            t(
                "GPU",
                s.gpu_percent
                    .map(|g| {
                        format!(
                            "{g:.0}%{}",
                            s.gpu_temp.map(|c| format!(" {c:.0}°")).unwrap_or_default()
                        )
                    })
                    .unwrap_or("n/d".into()),
            ),
            t(
                "RAM",
                format!("{:.1} GB", s.ram_used_bytes as f64 / 1_073_741_824.0),
            ),
            t("PM", format!("{:.0}", f.fps)),
        ]);
    }
    let con = ram_propia_mb();
    println!("RAM del proceso sin panel: {antes:.1} MB");
    println!(
        "RAM del proceso con panel: {con:.1} MB (el panel suma {:.1} MB)",
        con - antes
    );
    if let Some(p) = pm.as_mut() {
        let mut sys = sysinfo::System::new().expect("sysinfo");
        let pid = sysinfo::Pid::from_u32(p.pid_hijo());
        sys.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[pid]), true);
        let mb = sys
            .process(pid)
            .map(|x| x.memory() as f64 / 1_048_576.0)
            .unwrap_or(0.0);
        println!("PresentMon: {mb:.1} MB (estado {:?})", p.estado());
    }
    // Deja el panel a la vista un momento para la captura de pantalla.
    std::thread::sleep(std::time::Duration::from_secs(4));
}

#[cfg(not(windows))]
fn main() {
    println!("El mini panel nativo es solo para Windows.");
}
