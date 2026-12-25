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

/// true si todas las gráficas de verdad del equipo son integradas (comparten RAM y energía con el
/// procesador), según DirectX. false si hay una dedicada o no se pudo saber.
#[cfg(windows)]
pub fn solo_integrada() -> bool {
    static SI: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SI.get_or_init(|| mirar().is_some_and(|v| !v.is_empty() && v.iter().all(|x| *x)))
}
#[cfg(not(windows))]
pub fn solo_integrada() -> bool {
    false
}

/// Por cada gráfica, si usa la misma memoria que el procesador. None si DirectX falla en alguna.
#[cfg(windows)]
fn mirar() -> Option<Vec<bool>> {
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
            v.push(o.UnifiedMemoryArchitecture.as_bool());
        }
    }
    Some(v)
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

    /// En cualquier Windows: se puede preguntar sin fallar (el resultado depende del equipo).
    #[test]
    #[cfg(windows)]
    fn se_puede_mirar() {
        println!("graficas={:?} solo_integrada={}", mirar(), solo_integrada());
    }
}
