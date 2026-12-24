//! Cuánta gráfica gasta este programa según Windows: la misma cuenta que el Administrador de tareas.
//! Medir solo el shader se queda corto, porque mostrar cada cuadro en el escritorio también cuesta.
use std::time::Instant;
use windows_sys::Wdk::Graphics::Direct3D::*;
use windows_sys::Win32::Foundation::LUID;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

pub struct Gasto { graficas: Vec<LUID>, antes: Vec<i64>, desde: Instant }

impl Gasto {
    pub fn nuevo() -> Self {
        let mut graficas = Vec::new();
        unsafe {
            let mut l: D3DKMT_ENUMADAPTERS2 = std::mem::zeroed();
            if D3DKMTEnumAdapters2(&mut l) >= 0 && l.NumAdapters > 0 {
                let mut v = vec![std::mem::zeroed::<D3DKMT_ADAPTERINFO>(); l.NumAdapters as usize];
                l.pAdapters = v.as_mut_ptr();
                if D3DKMTEnumAdapters2(&mut l) >= 0 {
                    for a in v.iter().take(l.NumAdapters as usize) {
                        graficas.push(a.AdapterLuid);
                        D3DKMTCloseAdapter(&D3DKMT_CLOSEADAPTER { hAdapter: a.hAdapter });
                    }
                }
            }
        }
        let mut g = Self { graficas, antes: Vec::new(), desde: Instant::now() };
        g.reiniciar();
        g
    }

    /// Tiempo trabajado para este proceso en cada motor de cada gráfica (unidades de 100 ns).
    fn motores(&self) -> Vec<i64> {
        let mut v = Vec::new();
        for &luid in &self.graficas {
            for n in 0..32 {
                unsafe {
                    let mut q: D3DKMT_QUERYSTATISTICS = std::mem::zeroed();
                    q.Type = D3DKMT_QUERYSTATISTICS_PROCESS_NODE;
                    q.AdapterLuid = luid;
                    q.hProcess = GetCurrentProcess();
                    q.Anonymous.QueryProcessNode = D3DKMT_QUERYSTATISTICS_QUERY_NODE { NodeId: n };
                    let q = &raw mut q; // Windows escribe el resultado en la misma estructura
                    v.push(if D3DKMTQueryStatistics(q) >= 0 { (*q).QueryResult.ProcessNodeInformation.RunningTime } else { 0 });
                }
            }
        }
        v
    }

    pub fn reiniciar(&mut self) {
        self.antes = self.motores();
        self.desde = Instant::now();
    }

    /// % del motor más ocupado desde la última vez. Nada si Windows no lo dice.
    pub fn uso(&mut self) -> Option<f32> {
        let (antes, desde) = (std::mem::take(&mut self.antes), self.desde);
        self.reiniciar();
        let mas = self.antes.iter().zip(&antes).map(|(a, b)| a - b).max().filter(|&m| m > 0)?;
        Some(mas as f32 / 1e7 / desde.elapsed().as_secs_f32() * 100.0)
    }
}
