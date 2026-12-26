// REX Consola — CAZU — GPL-3.0-or-later
// Pantalla llena sin bordes (F11) y cada cuánto se refresca el monitor. minifb no lo trae.
use minifb::Window;

#[cfg(windows)]
mod sis {
    pub type H = isize;
    #[repr(C)]
    pub struct Monitor { pub tam: u32, pub todo: [i32; 4], pub util: [i32; 4], pub llaves: u32 }
    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn GetWindowLongPtrW(v: H, n: i32) -> isize;
        pub fn SetWindowLongPtrW(v: H, n: i32, x: isize) -> isize;
        pub fn GetWindowRect(v: H, r: *mut [i32; 4]) -> i32;
        pub fn SetWindowPos(v: H, tras: H, x: i32, y: i32, w: i32, h: i32, ll: u32) -> i32;
        pub fn MonitorFromWindow(v: H, ll: u32) -> H;
        pub fn GetMonitorInfoW(m: H, i: *mut Monitor) -> i32;
        pub fn GetDC(v: H) -> H;
        pub fn ReleaseDC(v: H, d: H) -> i32;
        pub fn SetProcessDpiAwarenessContext(c: H) -> i32;
        pub fn SetForegroundWindow(v: H) -> i32;
    }
    #[link(name = "gdi32")]
    unsafe extern "system" { pub fn GetDeviceCaps(d: H, n: i32) -> i32; }
}

pub struct Pantalla { asa: usize, #[cfg(windows)] antes: Option<(isize, [i32; 4])>, #[cfg(not(windows))] llena: bool }

/// Antes de crear la ventana: sin esto Windows la estira y la imagen sale borrosa.
pub fn nitida() { #[cfg(windows)] unsafe { sis::SetProcessDpiAwarenessContext(-4); } }

#[cfg(windows)]
impl Pantalla {
    pub fn nueva(asa: usize) -> Self { let p = Pantalla { asa, antes: None }; p.al_frente(); p }
    pub fn al_frente(&self) { unsafe { sis::SetForegroundWindow(self.asa as isize); } }
    /// Dónde está en la pantalla: x, y, ancho, alto.
    pub fn donde(&self, _: &Window) -> (i32, i32, i32, i32) { let mut r = [0; 4]; unsafe { sis::GetWindowRect(self.asa as isize, &mut r); } (r[0], r[1], r[2] - r[0], r[3] - r[1]) }
    pub fn hz(&self) -> u32 { unsafe { let d = sis::GetDC(self.asa as isize); let n = sis::GetDeviceCaps(d, 116); sis::ReleaseDC(self.asa as isize, d); if n > 1 { n as u32 } else { 60 } } }
    pub fn cambiar(&mut self, _: &mut Window) { unsafe {
        const ESTILO: i32 = -16;
        const CON_MARCO: u32 = 0x20 | 0x40;
        let v = self.asa as isize;
        if let Some((estilo, r)) = self.antes.take() {
            sis::SetWindowLongPtrW(v, ESTILO, estilo);
            sis::SetWindowPos(v, 0, r[0], r[1], r[2] - r[0], r[3] - r[1], CON_MARCO);
            return;
        }
        let (mut r, mut m) = ([0; 4], sis::Monitor { tam: 40, todo: [0; 4], util: [0; 4], llaves: 0 });
        sis::GetWindowRect(v, &mut r);
        if sis::GetMonitorInfoW(sis::MonitorFromWindow(v, 2), &mut m) == 0 { return }
        let estilo = sis::GetWindowLongPtrW(v, ESTILO);
        self.antes = Some((estilo, r));
        // Sin título ni bordes (WS_OVERLAPPEDWINDOW fuera).
        sis::SetWindowLongPtrW(v, ESTILO, estilo & !0x00CF_0000);
        sis::SetWindowPos(v, 0, m.todo[0], m.todo[1], m.todo[2] - m.todo[0], m.todo[3] - m.todo[1], CON_MARCO);
    } }
}

#[cfg(not(windows))]
impl Pantalla {
    pub fn nueva(asa: usize) -> Self { Pantalla { asa, llena: false } }
    pub fn al_frente(&self) {}
    pub fn donde(&self, v: &Window) -> (i32, i32, i32, i32) { let (p, t) = (v.get_position(), v.get_size()); (p.0 as i32, p.1 as i32, t.0 as i32, t.1 as i32) }
    pub fn hz(&self) -> u32 { 60 }
    /// Se le pide al escritorio con el mensaje de siempre (_NET_WM_STATE).
    pub fn cambiar(&mut self, _: &mut Window) {
        self.llena = !self.llena;
        #[cfg(target_os = "linux")]
        rex_ps1::pantalla_llena(self.asa, self.llena);
        let _ = self.asa;
    }
}
