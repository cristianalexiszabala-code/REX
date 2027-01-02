//! Cuánto dura cada vuelta del emulador en el PC, medido por el sonido que da. Es el mismo cálculo de RexPs1.kt.
//! Hay motores (Play!) que en una vuelta no dan sonido y en la siguiente dan el de dos cuadros: contar las dos enteras
//! ponía el juego al 65 % y el sonido a tirones. Firmado: CAZU

pub struct Ritmo { medio: f64, callados: u32 }

impl Ritmo {
    /// `cuadro`: lo que dura un cuadro, en nanosegundos.
    pub fn nuevo(cuadro: f64) -> Self { Ritmo { medio: cuadro, callados: 0 } }

    /// Lo que hay que avanzar tras una vuelta que dio `sonido` nanosegundos, con el sonido por sonar `lleno` (0 a 100).
    pub fn paso(&mut self, cuadro: f64, sonido: f64, lleno: u32) -> i64 {
        if sonido <= 0.0 {
            self.callados += 1;
            if self.callados > 8 { self.medio = cuadro } // menús y cargas sin sonido
        } else {
            self.medio = (self.medio + (sonido / (self.callados.min(8) + 1) as f64 - self.medio) * 0.05).clamp(5e6, 1e8);
            self.callados = 0;
        }
        let corrige = if self.callados > 8 { 0.0 } else { ((lleno as f64 - 50.0) * 0.001).clamp(-0.05, 0.05) };
        (self.medio * (1.0 + corrige)) as i64
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    const C: f64 = 1e9 / 60.0;

    fn velocidad(da: impl Fn(u32) -> f64) -> f64 {
        let (mut r, mut sono, mut paso) = (Ritmo::nuevo(C), 0.0, 0.0);
        for n in 0..1200 { let s = da(n); let p = r.paso(C, s, 50) as f64; if n >= 200 { sono += s; paso += p } }
        sono / paso
    }

    #[test]
    fn va_al_paso_del_sonido() {
        for (que, v) in [("parejo", velocidad(|_| C)), ("uno sí y uno no", velocidad(|n| if n % 2 == 1 { C * 2.0 } else { 0.0 })),
            ("uno de tres", velocidad(|n| if n % 3 == 2 { C * 3.0 } else { 0.0 })), ("PAL", velocidad(|_| 2e7)), ("dos cuadros", velocidad(|_| C * 2.0))] {
            assert!((v - 1.0).abs() < 0.02, "{que}: {v}");
        }
    }

    #[test]
    fn sin_sonido_va_por_cuadros() {
        let mut r = Ritmo::nuevo(C);
        for _ in 0..20 { r.paso(C, 0.0, 0); }
        assert_eq!(r.paso(C, 0.0, 0), C as i64);
    }
}
