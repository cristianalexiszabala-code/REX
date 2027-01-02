// REX Consola — CAZU — GPL-3.0-or-later
// Controles a gusto: qué tecla, clic o botón del mando hace cada cosa, y el ratón como palanca.
// El perfil es el JSON que guarda REX:
//   { "con":"teclado|raton|mando", "teclas":{ "equis":["Space"], … },
//     "raton":{ "mueve":""|"der"|"izq"|"cruz", "fuerza":5, "invertir":false }, "mando":{ "equis":["Pad0"], … } }
// Sin perfil (o sin «teclas» o «mando») queda todo como siempre. Lo que no se entiende se ignora.
// Las teclas de REX (Esc, F1, Insert, F5, F6, F9, F11) no se pueden poner: no están en la tabla.
use minifb::{Key, MouseButton, Window};
use serde_json::Value;

/// Bits = ids libretro. Palancas: izquierda x, y; derecha x, y.
#[derive(Default, Clone, Copy, PartialEq, Debug)]
pub struct Control { pub botones: u16, pub palancas: [i16; 4] }

// Una acción: 0..15 = botón libretro; 16..23 = un lado de una palanca; 24 = cámara rápida.
const RAPIDO: u8 = 24;
const ACCIONES: [(&str, u8); 25] = [
    ("equis", 0), ("cuadrado", 1), ("select", 2), ("start", 3), ("arriba", 4), ("abajo", 5), ("izquierda", 6), ("derecha", 7),
    ("circulo", 8), ("triangulo", 9), ("l1", 10), ("r1", 11), ("l2", 12), ("r2", 13), ("l3", 14), ("r3", 15),
    ("li_izquierda", 16), ("li_derecha", 17), ("li_arriba", 18), ("li_abajo", 19),
    ("ld_izquierda", 20), ("ld_derecha", 21), ("ld_arriba", 22), ("ld_abajo", 23), ("rapido", RAPIDO),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Entrada { Tecla(Key), Raton(u8), RuedaArriba, RuedaAbajo }

/// Nombres de `KeyboardEvent.code`.
fn entrada(n: &str) -> Option<Entrada> {
    use Key::*;
    const LETRAS: [Key; 26] = [A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X, Y, Z];
    const CIFRAS: [Key; 10] = [Key0, Key1, Key2, Key3, Key4, Key5, Key6, Key7, Key8, Key9];
    const NUMEROS: [Key; 10] = [NumPad0, NumPad1, NumPad2, NumPad3, NumPad4, NumPad5, NumPad6, NumPad7, NumPad8, NumPad9];
    let uno = |resto: &str| resto.bytes().next().filter(|_| resto.len() == 1);
    if let Some(c) = n.strip_prefix("Key").and_then(uno).filter(u8::is_ascii_uppercase) { return Some(Entrada::Tecla(LETRAS[(c - b'A') as usize])) }
    if let Some(c) = n.strip_prefix("Digit").and_then(uno).filter(u8::is_ascii_digit) { return Some(Entrada::Tecla(CIFRAS[(c - b'0') as usize])) }
    if let Some(c) = n.strip_prefix("Numpad").and_then(uno).filter(u8::is_ascii_digit) { return Some(Entrada::Tecla(NUMEROS[(c - b'0') as usize])) }
    Some(Entrada::Tecla(match n {
        "ArrowUp" => Up, "ArrowDown" => Down, "ArrowLeft" => Left, "ArrowRight" => Right,
        "Space" => Space, "Enter" => Enter, "Tab" => Tab, "Backspace" => Backspace, "Delete" => Delete,
        "Home" => Home, "End" => End, "PageUp" => PageUp, "PageDown" => PageDown, "CapsLock" => CapsLock,
        "ShiftLeft" => LeftShift, "ShiftRight" => RightShift, "ControlLeft" => LeftCtrl, "ControlRight" => RightCtrl,
        "AltLeft" => LeftAlt, "AltRight" => RightAlt,
        "Comma" => Comma, "Period" => Period, "Slash" => Slash, "Semicolon" => Semicolon, "Quote" => Apostrophe,
        "Backquote" => Backquote, "Backslash" => Backslash, "BracketLeft" => LeftBracket, "BracketRight" => RightBracket,
        "Minus" => Minus, "Equal" => Equal,
        "NumpadAdd" => NumPadPlus, "NumpadSubtract" => NumPadMinus, "NumpadMultiply" => NumPadAsterisk,
        "NumpadDivide" => NumPadSlash, "NumpadDecimal" => NumPadDot, "NumpadEnter" => NumPadEnter,
        "Raton0" => return Some(Entrada::Raton(0)), "Raton1" => return Some(Entrada::Raton(1)), "Raton2" => return Some(Entrada::Raton(2)),
        "RuedaArriba" => return Some(Entrada::RuedaArriba), "RuedaAbajo" => return Some(Entrada::RuedaAbajo),
        _ => return None,
    }))
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Mueve { #[default] Nada, Izquierda, Derecha, Cruz }

#[derive(Debug)]
pub struct Perfil {
    teclas: Vec<(Entrada, u8)>,
    /// None = el mando como siempre.
    mando: Option<Vec<(u8, u8)>>,
    raton: bool,
    mueve: Mueve,
    fuerza: f32,
    invertir: bool,
    /// Las teclas las eligió la persona: entonces dos lados contrarios a la vez no hacen nada.
    propias: bool,
}

/// Las de siempre: las de las clásicas, y las de más de PS1 y PSP (L2, R2 y las dos palancas).
fn de_siempre(clasica: bool) -> Vec<(Entrada, u8)> {
    let mut t = vec![("KeyZ", 0), ("KeyA", 1), ("ShiftRight", 2), ("Enter", 3), ("ArrowUp", 4), ("ArrowDown", 5),
        ("ArrowLeft", 6), ("ArrowRight", 7), ("KeyX", 8), ("KeyS", 9), ("KeyQ", 10), ("KeyW", 11), ("Space", RAPIDO)];
    if !clasica {
        t.extend([("Digit1", 12), ("Digit2", 13), ("KeyJ", 16), ("KeyL", 17), ("KeyI", 18), ("KeyK", 19),
            ("Numpad4", 20), ("Numpad6", 21), ("Numpad8", 22), ("Numpad2", 23)]);
    }
    t.into_iter().filter_map(|(n, a)| Some((entrada(n)?, a))).collect()
}

/// `{ "acción": ["entrada", …] }` → pares. None si no es un objeto.
fn pares<T: Copy>(v: &Value, f: impl Fn(&str) -> Option<T>) -> Option<Vec<(T, u8)>> {
    let o = v.as_object()?;
    let mut r = Vec::new();
    for (nombre, lista) in o {
        let Some(a) = ACCIONES.iter().find(|x| x.0 == nombre).map(|x| x.1) else { continue };
        for e in lista.as_array().into_iter().flatten().filter_map(Value::as_str) {
            if let Some(e) = f(e) { r.push((e, a)) }
        }
    }
    Some(r)
}

impl Perfil {
    /// `raton_libre`: en DS el ratón es el lápiz y no se puede usar para otra cosa.
    pub fn leer(v: &Value, clasica: bool, raton_libre: bool) -> Perfil {
        let teclas = pares(&v["teclas"], entrada);
        let mando = pares(&v["mando"], |n| n.strip_prefix("Pad")?.parse::<u8>().ok().filter(|p| *p <= 16));
        let raton = raton_libre && v["con"] == "raton";
        let r = &v["raton"];
        Perfil {
            propias: teclas.is_some(),
            teclas: teclas.unwrap_or_else(|| de_siempre(clasica)),
            mando,
            raton,
            mueve: match r["mueve"].as_str() { _ if !raton => Mueve::Nada, Some("izq") => Mueve::Izquierda, Some("der") => Mueve::Derecha, Some("cruz") => Mueve::Cruz, _ => Mueve::Nada },
            fuerza: r["fuerza"].as_f64().unwrap_or(5.0).clamp(1.0, 10.0) as f32,
            invertir: r["invertir"] == true,
        }
    }

    /// Lo que hacen el teclado y los botones del ratón: (control, cámara rápida).
    pub fn teclado(&self, apretada: impl Fn(Entrada) -> bool) -> (Control, bool) {
        let (mut lados, mut rapido) = (0u32, false);
        for (e, a) in &self.teclas {
            if !self.raton && !matches!(e, Entrada::Tecla(_)) { continue }
            if !apretada(*e) { continue }
            if *a == RAPIDO { rapido = true } else { lados |= 1 << a }
        }
        (de_bits(lados, self.propias), rapido)
    }

    /// Lo que hace el mando según el perfil: `apretado(n)` con los números de la Gamepad API.
    fn con_mando(&self, mapa: &[(u8, u8)], apretado: impl Fn(u8) -> bool) -> (Control, bool) {
        let (mut lados, mut rapido) = (0u32, false);
        for (p, a) in mapa {
            if !apretado(*p) { continue }
            if *a == RAPIDO { rapido = true } else { lados |= 1 << a }
        }
        (de_bits(lados, true), rapido)
    }
}

fn de_bits(mut l: u32, contrarias: bool) -> Control {
    // Arriba/abajo e izquierda/derecha de la cruz.
    if contrarias { for par in [0b11 << 4, 0b11 << 6] { if l & par == par { l &= !par } } }
    let eje = |menos: u32, mas: u32| ((l >> mas & 1) as i16 - (l >> menos & 1) as i16) * 32767;
    Control { botones: l as u16, palancas: [eje(16, 17), eje(18, 19), eje(20, 21), eje(22, 23)] }
}

fn cruz_a_palanca(b: u16) -> Control {
    let eje = |menos: u16, mas: u16| ((b >> mas & 1) as i16 - (b >> menos & 1) as i16) * 32767;
    Control { botones: 0, palancas: [eje(6, 7), eje(4, 5), 0, 0] }
}

pub fn juntar(a: Control, b: Control) -> Control {
    let mut p = a.palancas;
    for (x, y) in p.iter_mut().zip(b.palancas) { if *x == 0 { *x = y } }
    Control { botones: a.botones | b.botones, palancas: p }
}

/// El movimiento del ratón hecho palanca: salta la zona muerta, tiene tope y vuelve suave al centro.
#[derive(Default)]
pub struct Curva { x: f32, y: f32, quedan: u8 }

impl Curva {
    /// `dx`, `dy`: puntos que se movió en este cuadro. Sale la palanca, de -1 a 1.
    pub fn paso(&mut self, dx: f32, dy: f32, fuerza: f32) -> (f32, f32) {
        let largo = dx.hypot(dy);
        if largo > 0.0 {
            let m = (0.25 + 0.75 * largo * fuerza / 100.0).min(1.0);
            (self.x, self.y, self.quedan) = (dx / largo * m, dy / largo * m, 3);
        } else {
            self.quedan = self.quedan.saturating_sub(1);
        }
        let k = self.quedan as f32 / 3.0;
        (self.x * k, self.y * k)
    }
}

#[cfg(windows)]
mod sis {
    #[link(name = "user32")]
    unsafe extern "system" {
        pub fn GetCursorPos(p: *mut [i32; 2]) -> i32;
        pub fn SetCursorPos(x: i32, y: i32) -> i32;
        pub fn GetWindowRect(v: isize, r: *mut [i32; 4]) -> i32;
    }
}

/// Lo que se ha leído en un cuadro.
#[derive(Default)]
pub struct Lectura { pub control: Control, pub rapido: bool }

pub struct Controles {
    perfil: Perfil,
    clasica: bool,
    raton_libre: bool,
    curva: Curva,
    /// El cursor está escondido y atrapado.
    atrapado: bool,
    #[cfg(not(windows))]
    antes: Option<(f32, f32)>,
    /// Cuadros que le quedan a la «pulsación» de la rueda: arriba, abajo.
    rueda: [u8; 2],
    /// Algunos escritorios de Linux nunca avisan del foco: solo se cuenta perderlo si alguna vez se tuvo.
    tuvo_foco: bool,
    /// El clic que devuelve el foco no es un ataque: se espera a que se suelten los botones.
    sin_clics: bool,
    flechas_dobles: bool,
}

impl Controles {
    pub fn nuevo(v: &Value, clasica: bool, raton_libre: bool) -> Self {
        Controles {
            perfil: Perfil::leer(v, clasica, raton_libre), clasica, raton_libre, curva: Curva::default(), atrapado: false,
            #[cfg(not(windows))]
            antes: None,
            rueda: [0; 2], tuvo_foco: false, sin_clics: false, flechas_dobles: false,
        }
    }

    /// PS2: sin un perfil propio, las flechas son la cruz y también la palanca izquierda. Muchos juegos solo se mueven con ella.
    pub fn con_flechas_dobles(mut self, si: bool) -> Self { self.flechas_dobles = si; self }

    /// Cambia el perfil con el juego abierto (null = lo de siempre).
    pub fn poner(&mut self, v: &Value) { self.perfil = Perfil::leer(v, self.clasica, self.raton_libre); }

    /// En pausa, al perder el foco y al salir: el cursor vuelve a ser de la persona.
    pub fn soltar(&mut self, v: &mut Window) {
        if self.atrapado { v.set_cursor_visibility(true); self.atrapado = false; }
        (self.curva, self.rueda, self.sin_clics) = (Curva::default(), [0; 2], true);
    }

    /// El teclado y el ratón en este cuadro.
    pub fn leer(&mut self, v: &mut Window) -> Lectura {
        let activa = v.is_active();
        self.tuvo_foco |= activa;
        if self.tuvo_foco && !activa { self.soltar(v); return Lectura::default() }
        let botones = [MouseButton::Left, MouseButton::Middle, MouseButton::Right].map(|b| v.get_mouse_down(b));
        if self.sin_clics && !botones.contains(&true) { self.sin_clics = false }
        if self.perfil.raton {
            let y = v.get_scroll_wheel().map_or(0.0, |s| s.1);
            for (q, va) in self.rueda.iter_mut().zip([y > 0.0, y < 0.0]) { *q = if va { 3 } else { q.saturating_sub(1) } }
        }
        let (mut control, rapido) = self.perfil.teclado(|e| match e {
            Entrada::Tecla(k) => v.is_key_down(k),
            Entrada::Raton(i) => !self.sin_clics && botones[i as usize],
            Entrada::RuedaArriba => self.rueda[0] > 0,
            Entrada::RuedaAbajo => self.rueda[1] > 0,
        });
        if self.flechas_dobles && !self.perfil.propias { control = juntar(control, cruz_a_palanca(control.botones)); }
        if self.perfil.mueve == Mueve::Nada {
            if self.atrapado { v.set_cursor_visibility(true); self.atrapado = false; }
        } else {
            let (dx, dy) = self.movimiento(v);
            let (x, mut y) = self.curva.paso(dx, dy, self.perfil.fuerza);
            if self.perfil.invertir { y = -y }
            let mut r = Control::default();
            let a = |v: f32| (v * 32767.0) as i16;
            match self.perfil.mueve {
                Mueve::Izquierda => r.palancas = [a(x), a(y), 0, 0],
                Mueve::Derecha => r.palancas = [0, 0, a(x), a(y)],
                _ => for (va, bit) in [(y < -0.35, 4), (y > 0.35, 5), (x < -0.35, 6), (x > 0.35, 7)] { if va { r.botones |= 1 << bit } },
            }
            control = juntar(control, r);
        }
        Lectura { control, rapido }
    }

    /// Cuánto se movió desde el cuadro anterior. En Windows el cursor vuelve al centro cada vez.
    #[cfg(windows)]
    fn movimiento(&mut self, v: &mut Window) -> (f32, f32) {
        let (mut r, mut p) = ([0; 4], [0; 2]);
        if unsafe { sis::GetWindowRect(v.get_window_handle() as isize, &mut r) } == 0 || unsafe { sis::GetCursorPos(&mut p) } == 0 { return (0.0, 0.0) }
        let (cx, cy) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
        unsafe { sis::SetCursorPos(cx, cy) };
        // La primera vez el cursor venía de cualquier parte: ese salto no cuenta.
        if !self.atrapado { v.set_cursor_visibility(false); self.atrapado = true; return (0.0, 0.0) }
        ((p[0] - cx) as f32, (p[1] - cy) as f32)
    }
    #[cfg(not(windows))]
    fn movimiento(&mut self, v: &mut Window) -> (f32, f32) {
        let ahora = v.get_mouse_pos(minifb::MouseMode::Pass);
        if !self.atrapado { v.set_cursor_visibility(false); self.atrapado = true; self.antes = None; }
        let antes = std::mem::replace(&mut self.antes, ahora);
        match (antes, ahora) { (Some(a), Some(b)) => (b.0 - a.0, b.1 - a.1), _ => (0.0, 0.0) }
    }

    /// Un mando. En las clásicas la palanca izquierda también es la cruz: no hay otra.
    pub fn mando(&self, m: &gilrs::Gamepad) -> Lectura {
        use gilrs::Axis::*;
        let (mut control, rapido) = match &self.perfil.mando {
            Some(mapa) => self.perfil.con_mando(mapa, |n| m.is_pressed(BOTONES[n as usize].0)),
            None => (Control { botones: BOTONES.iter().take(16).filter(|b| m.is_pressed(b.0)).fold(0, |x, b| x | 1 << b.1), palancas: [0; 4] }, false),
        };
        let mut r = Control::default();
        if self.clasica {
            let (x, y) = (m.value(LeftStickX), m.value(LeftStickY));
            for (va, bit) in [(y > 0.5, 4), (y < -0.5, 5), (x < -0.5, 6), (x > 0.5, 7)] { if va { r.botones |= 1 << bit } }
        } else {
            let e = |a, s: f32| { let x = m.value(a) * s; if x.abs() < 0.12 { 0 } else { (x * 32767.0) as i16 } };
            r.palancas = [e(LeftStickX, 1.0), e(LeftStickY, -1.0), e(RightStickX, 1.0), e(RightStickY, -1.0)];
        }
        // La palanca de verdad manda sobre un botón puesto como palanca.
        control = juntar(r, control);
        Lectura { control, rapido }
    }
}

/// En el orden de la Gamepad API (Pad0…Pad16), con el bit libretro de siempre de cada uno.
/// Botón de abajo del mando = B de SNES, derecho = A (como en RetroArch).
const BOTONES: [(gilrs::Button, u16); 17] = {
    use gilrs::Button::*;
    [(South, 0), (East, 8), (West, 1), (North, 9), (LeftTrigger, 10), (RightTrigger, 11), (LeftTrigger2, 12), (RightTrigger2, 13),
        (Select, 2), (Start, 3), (LeftThumb, 14), (RightThumb, 15), (DPadUp, 4), (DPadDown, 5), (DPadLeft, 6), (DPadRight, 7), (Mode, 0)]
};

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    fn con(p: &Perfil, t: &[&str]) -> (Control, bool) {
        let t: Vec<Entrada> = t.iter().map(|n| entrada(n).unwrap()).collect();
        p.teclado(|e| t.contains(&e))
    }

    #[test]
    fn sin_perfil_es_lo_de_siempre() {
        let cl = Perfil::leer(&Value::Null, true, true);
        for (t, bit) in [("KeyZ", 0), ("KeyA", 1), ("ShiftRight", 2), ("Enter", 3), ("ArrowUp", 4), ("ArrowDown", 5), ("ArrowLeft", 6), ("ArrowRight", 7), ("KeyX", 8), ("KeyS", 9), ("KeyQ", 10), ("KeyW", 11)] {
            assert_eq!(con(&cl, &[t]), (Control { botones: 1 << bit, palancas: [0; 4] }, false), "{t}");
        }
        assert!(con(&cl, &["Space"]).1);
        assert_eq!(con(&cl, &["KeyJ", "Digit1", "Raton0"]).0, Control::default());
        let ps = Perfil::leer(&json!({}), false, true);
        assert_eq!(con(&ps, &["Digit1", "Digit2"]).0.botones, 1 << 12 | 1 << 13);
        assert_eq!(con(&ps, &["KeyL", "KeyI", "Numpad4", "Numpad2"]).0.palancas, [32767, -32767, -32767, 32767]);
        assert_eq!(con(&ps, &["KeyJ", "KeyL"]).0.palancas[0], 0);
        assert_eq!(con(&ps, &["ArrowUp", "ArrowDown"]).0.botones, 1 << 4 | 1 << 5, "como hoy");
    }

    #[test]
    fn flechas_como_palanca() {
        assert_eq!(cruz_a_palanca(1 << 4 | 1 << 7 | 1), Control { botones: 0, palancas: [32767, -32767, 0, 0] });
        assert_eq!(cruz_a_palanca(1 << 4 | 1 << 5), Control::default());
    }

    #[test]
    fn una_entrada_dos_acciones_y_contrarias() {
        let p = Perfil::leer(&json!({ "teclas": { "arriba": ["KeyW"], "li_arriba": ["KeyW"], "abajo": ["KeyS"], "li_abajo": ["KeyS"] } }), false, true);
        assert_eq!(con(&p, &["KeyW"]).0, Control { botones: 1 << 4, palancas: [0, -32767, 0, 0] });
        assert_eq!(con(&p, &["KeyW", "KeyS"]).0, Control::default());
        assert!(!con(&p, &["Space"]).1, "si no la puso, no hay cámara rápida");
    }

    #[test]
    fn la_basura_no_rompe() {
        for v in [json!(7), json!([1]), json!("x"), json!({ "teclas": 3, "raton": "no", "mando": [], "con": 9 })] {
            assert_eq!(con(&Perfil::leer(&v, true, true), &["KeyZ"]).0.botones, 1, "{v}");
        }
        let p = Perfil::leer(&json!({ "teclas": { "equis": ["Escape", "F5", "KeyÑ", 4, "Space"], "volar": ["KeyV"], "circulo": "KeyC" }, "mando": { "equis": ["Pad99", "Pad1"] } }), false, true);
        assert_eq!(p.teclas, vec![(Entrada::Tecla(Key::Space), 0)]);
        assert_eq!(p.mando, Some(vec![(1, 0)]));
    }

    #[test]
    fn el_raton_solo_si_se_eligio() {
        let v = json!({ "con": "raton", "teclas": { "cuadrado": ["Raton0"] }, "raton": { "mueve": "der", "fuerza": 40 } });
        let p = Perfil::leer(&v, false, true);
        assert_eq!((p.mueve, p.fuerza, con(&p, &["Raton0"]).0.botones), (Mueve::Derecha, 10.0, 2));
        let ds = Perfil::leer(&v, true, false);
        assert_eq!((ds.mueve, con(&ds, &["Raton0"]).0.botones), (Mueve::Nada, 0));
    }

    #[test]
    fn curva_del_raton() {
        let mut c = Curva::default();
        assert_eq!(c.paso(0.0, 0.0, 5.0), (0.0, 0.0));
        let (x, y) = c.paso(1.0, 0.0, 5.0);
        assert!(x > 0.25 && x < 0.35 && y == 0.0, "salta la zona muerta: {x}");
        assert_eq!(c.paso(500.0, 0.0, 5.0).0, 1.0);
        assert!((c.paso(0.0, 0.0, 5.0).0 - 2.0 / 3.0).abs() < 0.001);
        assert!((c.paso(0.0, 0.0, 5.0).0 - 1.0 / 3.0).abs() < 0.001);
        assert_eq!(c.paso(0.0, 0.0, 5.0).0, 0.0);
    }
}
