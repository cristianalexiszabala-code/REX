//! Ajustes de PS1: una sola tabla con lo que hace cada uno, para que la página los muestre todos.
//! Las claves y valores son los de PCSX-ReARMed (frontend/libretro_core_options.h). Firmado: CAZU
use serde::Serialize;
use std::collections::HashMap;

#[derive(Serialize)]
pub struct Valor { pub v: &'static str, pub t: &'static str }
#[derive(Serialize)]
pub struct Opcion {
    pub id: &'static str,
    pub nombre: &'static str,
    pub explica: &'static str,
    /// mucho | algo | poco | vista (solo cambia cómo se ve)
    pub ayuda: &'static str,
    pub valores: &'static [Valor],
    pub ahorro: &'static str,
    pub equilibrado: &'static str,
    pub bonito: &'static str,
}
const fn v(v: &'static str, t: &'static str) -> Valor { Valor { v, t } }

pub const OPCIONES: &[Opcion] = &[
    Opcion { id: "frameskip_type", nombre: "Saltar cuadros", explica: "Si el celular no alcanza, dibuja menos imágenes para que el juego y el sonido no se pongan lentos.", ayuda: "mucho",
        valores: &[v("disabled", "Nunca"), v("auto", "Solo si hace falta"), v("auto_threshold", "Antes de que se note"), v("fixed_interval", "Siempre")], ahorro: "auto_threshold", equilibrado: "auto", bonito: "disabled" },
    Opcion { id: "frameskip_threshold", nombre: "Qué tan pronto salta cuadros", explica: "Solo cuenta con «Antes de que se note». Más alto = salta antes y el sonido se corta menos.", ayuda: "algo",
        valores: &[v("33", "Normal"), v("45", "Pronto"), v("60", "Muy pronto")], ahorro: "60", equilibrado: "33", bonito: "33" },
    Opcion { id: "frameskip_interval", nombre: "Cuántos cuadros seguidos puede saltar", explica: "El límite al saltar cuadros. 1 = dibuja al menos la mitad de las imágenes; 3 = al menos una de cada cuatro.", ayuda: "mucho",
        valores: &[v("1", "1"), v("2", "2"), v("3", "3")], ahorro: "2", equilibrado: "1", bonito: "1" },
    Opcion { id: "neon_enhancement_enable", nombre: "Resolución doble", explica: "Los jugadores y los estadios se ven más nítidos. Pide más al celular.", ayuda: "mucho",
        valores: &[v("disabled", "Original"), v("enabled", "Doble")], ahorro: "disabled", equilibrado: "disabled", bonito: "enabled" },
    Opcion { id: "neon_enhancement_no_main", nombre: "Atajo de la resolución doble", explica: "Hace más liviana la resolución doble, pero en algunos juegos salen fallos en la imagen.", ayuda: "algo",
        valores: &[v("disabled", "Apagado"), v("enabled", "Encendido")], ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "gpu_thread_rendering", nombre: "Dibujar en otro núcleo", explica: "Reparte el trabajo entre dos núcleos del procesador. Si ves fallos en la imagen, apágalo.", ayuda: "mucho",
        valores: &[v("auto", "Automático"), v("enabled", "Encendido"), v("disabled", "Apagado")], ahorro: "enabled", equilibrado: "auto", bonito: "auto" },
    Opcion { id: "spu_thread", nombre: "Sonido en otro núcleo", explica: "Libera el núcleo principal. En algunos juegos el sonido puede fallar.", ayuda: "algo",
        valores: &[v("disabled", "Apagado"), v("enabled", "Encendido")], ahorro: "enabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "spu_interpolation", nombre: "Calidad del sonido", explica: "Cómo se suaviza el sonido.", ayuda: "poco",
        valores: &[v("off", "Básica"), v("simple", "Normal"), v("gaussian", "Como la consola"), v("cubic", "Mejor")], ahorro: "off", equilibrado: "simple", bonito: "gaussian" },
    Opcion { id: "spu_reverb", nombre: "Eco del sonido", explica: "El eco de los estadios y las cuevas.", ayuda: "poco",
        valores: &[v("disabled", "Apagado"), v("enabled", "Encendido")], ahorro: "disabled", equilibrado: "enabled", bonito: "enabled" },
    Opcion { id: "dithering", nombre: "Tramado de colores", explica: "Los puntitos que usaba la consola para suavizar los colores.", ayuda: "poco",
        valores: &[v("disabled", "Apagado"), v("enabled", "Como la consola")], ahorro: "disabled", equilibrado: "enabled", bonito: "enabled" },
    Opcion { id: "cd_readahead", nombre: "Leer el disco por adelantado", explica: "Evita tirones cuando el juego carga desde una tarjeta de memoria lenta. Más alto usa un poco más de memoria.", ayuda: "algo",
        valores: &[v("0", "Nada"), v("12", "Normal"), v("64", "Mucho")], ahorro: "64", equilibrado: "12", bonito: "12" },
    Opcion { id: "cd_turbo", nombre: "Cargas rápidas", explica: "Acorta las pantallas de carga. Cuidado: hay juegos que se cierran con esto; guarda antes.", ayuda: "poco",
        valores: &[v("disabled", "Apagado"), v("enabled", "Encendido")], ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "psxclock", nombre: "Velocidad de la consola", explica: "Más baja pide menos al celular, pero el juego puede ir más lento o fallar. Déjala en automático si no hace falta.", ayuda: "mucho",
        valores: &[v("auto", "Automática"), v("50", "Un poco menos"), v("40", "Baja"), v("30", "Muy baja")], ahorro: "auto", equilibrado: "auto", bonito: "auto" },
    Opcion { id: "region", nombre: "Región", explica: "Europa va a 50 cuadros por segundo y América y Japón a 60. Automática casi siempre acierta.", ayuda: "poco",
        valores: &[v("auto", "Automática"), v("NTSC", "América y Japón"), v("PAL", "Europa")], ahorro: "auto", equilibrado: "auto", bonito: "auto" },
];

/// Lo que se le contesta al núcleo. Un ajuste que no esté en la tabla se ignora.
pub fn para_nucleo(calidad: &str, ajustes: &HashMap<String, String>) -> HashMap<String, String> {
    OPCIONES.iter().map(|o| {
        let base = match calidad { "ahorro" => o.ahorro, "bonito" => o.bonito, _ => o.equilibrado };
        let valor = ajustes.get(o.id).and_then(|x| o.valores.iter().find(|y| y.v == x)).map_or(base, |y| y.v);
        (format!("pcsx_rearmed_{}", o.id), valor.to_string())
    }).collect()
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn tabla_coherente_y_el_jugador_manda() {
        for o in OPCIONES {
            for x in [o.ahorro, o.equilibrado, o.bonito] { assert!(o.valores.iter().any(|y| y.v == x), "{} {x}", o.id) }
            assert!(["mucho", "algo", "poco", "vista"].contains(&o.ayuda));
        }
        let a = HashMap::from([("frameskip_type".to_string(), "disabled".to_string()), ("psxclock".into(), "rm -rf".into())]);
        let r = para_nucleo("ahorro", &a);
        assert_eq!((r["pcsx_rearmed_frameskip_type"].as_str(), r["pcsx_rearmed_psxclock"].as_str()), ("disabled", "auto"));
    }
}
