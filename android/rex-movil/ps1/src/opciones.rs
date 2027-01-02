//! Ajustes de PS1: una sola tabla con lo que hace cada uno, para que la página los muestre todos.
//! Las claves y valores son los de PCSX-ReARMed (frontend/libretro_core_options.h). Firmado: CAZU
use crate::vivo::Consola;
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
    Opcion { id: "rex_bordes", nombre: "Quitar el serrucho", explica: "Alisa los escalones que se ven en los bordes de personajes, canchas y edificios. Es un filtro propio de REX y gasta poco. En el celular, si todos los filtros de REX estaban apagados, se nota al abrir el juego otra vez.", ayuda: "poco",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte")], ahorro: "0", equilibrado: "0", bonito: "1" },
    Opcion { id: "rex_escalado", nombre: "Escalado REX", explica: "REX agranda la imagen hasta tu pantalla siguiendo cada borde, y se ve más limpia que estirada. Sirve cuando la resolución del juego es menor que la de la pantalla. Descansa mientras uses las imágenes intermedias.", ayuda: "algo",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "enabled" },
    Opcion { id: "rex_luz", nombre: "Luces y sombras con rayos", explica: "REX lanza rayos de luz: sombras suaves en las esquinas y bajo las cosas, y color que rebota entre ellas. Los dos «Ray tracing real» chocan con los objetos del juego, también los que no se ven en pantalla, y añaden la sombra del sol y sus rayos en el aire; las lámparas y las cosas que brillan alumbran lo que tienen cerca. Solo en juegos 3D y con el motor de PS1 que baja REX. Pide bastante gráfica. En el celular, si todo lo de REX estaba apagado, se nota al abrir el juego otra vez.", ayuda: "mucho",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte"), v("3", "Máximo"), v("4", "Ray tracing real"), v("5", "Ray tracing real, máximo")], ahorro: "0", equilibrado: "0", bonito: "0" },
    Opcion { id: "rex_reflejos", nombre: "Reflejos en el piso", explica: "El piso brilla y refleja lo que tiene encima, como mojado o recién pulido. Solo en juegos 3D y con el motor de PS1 que baja REX.", ayuda: "algo",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte")], ahorro: "0", equilibrado: "0", bonito: "0" },
    Opcion { id: "rex_detalle", nombre: "Realzar los detalles", explica: "Saca a la vista las arrugas, el césped y las paredes que se ven lavadas. «Con relieve» además hunde las juntas y levanta las piedras, según la luz. No toca los marcadores ni los menús. Solo en juegos 3D y con el motor de PS1 que baja REX.", ayuda: "poco",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte"), v("3", "Con relieve")], ahorro: "0", equilibrado: "0", bonito: "0" },
    Opcion { id: "rex_nitidez", nombre: "Nitidez", explica: "Marca los bordes de jugadores, letras y césped para que la imagen no se vea borrosa. Casi no gasta.", ayuda: "poco",
        valores: &[v("0", "Apagada"), v("50", "Normal"), v("100", "Fuerte")], ahorro: "0", equilibrado: "0", bonito: "50" },
    Opcion { id: "rex_vivos", nombre: "Colores más vivos", explica: "Le da más fuerza a los colores apagados. Casi no gasta.", ayuda: "poco",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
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

const NO_SI: &[Valor] = &[v("disabled", "No"), v("enabled", "Sí")];
/// PSP: las claves y valores de PPSSPP (libretro/libretro_core_options.h).
pub const PSP: &[Opcion] = &[
    Opcion { id: "rex_grafica", nombre: "Cómo hablarle a la gráfica", explica: "Vulkan suele dar más velocidad en celulares nuevos; OpenGL es el más probado. Si uno se ve mal o va lento, prueba el otro. Se nota al abrir el juego otra vez.", ayuda: "mucho",
        valores: &[v("opengl", "OpenGL"), v("vulkan", "Vulkan")], ahorro: "opengl", equilibrado: "opengl", bonito: "opengl" },
    Opcion { id: "internal_resolution", nombre: "Resolución", explica: "Con cuánto detalle se dibuja el juego. Menos detalle = va más rápido.", ayuda: "mucho",
        valores: &[v("480x272", "Original"), v("960x544", "Doble"), v("1440x816", "Triple"), v("1920x1088", "×4")], ahorro: "480x272", equilibrado: "960x544", bonito: "1440x816" },
    Opcion { id: "rex_bordes", nombre: "Quitar el serrucho", explica: "Alisa los escalones que se ven en los bordes de personajes, canchas y edificios. Es un filtro propio de REX y gasta poco.", ayuda: "poco",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte")], ahorro: "0", equilibrado: "1", bonito: "1" },
    Opcion { id: "rex_escalado", nombre: "Escalado REX", explica: "REX agranda la imagen hasta tu pantalla siguiendo cada borde, y se ve más limpia que estirada. Sirve cuando la resolución del juego es menor que la de la pantalla. Descansa mientras uses las imágenes intermedias.", ayuda: "algo",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "enabled" },
    Opcion { id: "rex_luz", nombre: "Luces y sombras con rayos (solo PSREX)", explica: "REX lanza rayos de luz: sombras suaves en las esquinas y bajo las cosas, y color que rebota entre ellas. Los dos «Ray tracing real» chocan con los objetos del juego, también los que no se ven en pantalla, y añaden la sombra del sol y sus rayos en el aire; las lámparas y las cosas que brillan alumbran lo que tienen cerca. Solo en juegos 3D y con el motor PSREX. Pide bastante gráfica.", ayuda: "mucho",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte"), v("3", "Máximo"), v("4", "Ray tracing real"), v("5", "Ray tracing real, máximo")], ahorro: "0", equilibrado: "0", bonito: "0" },
    Opcion { id: "rex_reflejos", nombre: "Reflejos en el piso (solo PSREX)", explica: "El piso brilla y refleja lo que tiene encima, como mojado o recién pulido. Solo en juegos 3D y con el motor PSREX.", ayuda: "algo",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte")], ahorro: "0", equilibrado: "0", bonito: "0" },
    Opcion { id: "rex_detalle", nombre: "Realzar los detalles (solo PSREX)", explica: "Saca a la vista las arrugas, el césped y las paredes que se ven lavadas. «Con relieve» además hunde las juntas y levanta las piedras, según la luz. No toca los marcadores ni los menús. Solo en juegos 3D y con el motor PSREX.", ayuda: "poco",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte"), v("3", "Con relieve")], ahorro: "0", equilibrado: "0", bonito: "1" },
    Opcion { id: "rex_texturas", nombre: "Texturas finas de cerca (solo PSREX)", explica: "Las texturas pequeñas se ven más definidas y sin rombos cuando la cámara se acerca. No gasta memoria.", ayuda: "poco",
        valores: &[v("0", "Apagado"), v("1", "Encendido")], ahorro: "0", equilibrado: "0", bonito: "1" },
    Opcion { id: "rex_nitidez", nombre: "Nitidez", explica: "Marca los bordes de jugadores, letras y césped para que la imagen no se vea borrosa. Casi no gasta.", ayuda: "poco",
        valores: &[v("0", "Apagada"), v("50", "Normal"), v("100", "Fuerte")], ahorro: "0", equilibrado: "50", bonito: "50" },
    Opcion { id: "rex_medias", nombre: "Más de 60 FPS: imágenes intermedias (experimental)", explica: "REX pinta una imagen nueva entre cada dos del juego: de 30 a 60, o de 60 a 120 si tu pantalla es de 120 Hz. El juego no se acelera. Pide más gráfica y en movimientos bruscos puede verse una mancha.", ayuda: "vista",
        valores: &[v("disabled", "Apagadas"), v("enabled", "Encendidas")], ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "rex_vivos", nombre: "Colores más vivos", explica: "Le da más fuerza a los colores apagados. Casi no gasta.", ayuda: "poco",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "auto_frameskip", nombre: "Saltar cuadros solo si hace falta", explica: "Si el celular no alcanza, dibuja menos imágenes para que el juego no se ponga lento.", ayuda: "mucho",
        valores: NO_SI, ahorro: "enabled", equilibrado: "enabled", bonito: "disabled" },
    Opcion { id: "frameskip", nombre: "Cuántos cuadros puede saltar", explica: "Más alto = más liviano, pero se ve menos suave.", ayuda: "mucho",
        valores: &[v("disabled", "Ninguno"), v("1", "1"), v("2", "2"), v("3", "3")], ahorro: "2", equilibrado: "1", bonito: "disabled" },
    Opcion { id: "skip_buffer_effects", nombre: "Quitar efectos pesados", explica: "Acelera mucho, pero en algunos juegos la pantalla sale negra o rara. Si te pasa, ponlo en «No».", ayuda: "mucho",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "skip_gpu_readbacks", nombre: "No esperar a la gráfica", explica: "Quita esperas entre la gráfica y el procesador. En pocos juegos faltan sombras o brillos.", ayuda: "algo",
        valores: NO_SI, ahorro: "enabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "lower_resolution_for_effects", nombre: "Efectos más livianos", explica: "Dibuja los brillos y el humo con menos detalle.", ayuda: "algo",
        valores: &[v("disabled", "Apagado"), v("Safe", "Un poco"), v("Balanced", "Medio"), v("Aggressive", "Mucho")], ahorro: "Balanced", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "depth_raster", nombre: "Destellos tapados por objetos", explica: "Calcula si algo tapa el sol y las luces. Sin esto va más rápido, pero algún destello se ve a través de las paredes.", ayuda: "algo",
        valores: &[v("off", "No"), v("low", "Rápido"), v("auto", "Completo")], ahorro: "off", equilibrado: "low", bonito: "auto" },
    Opcion { id: "cache_iso", nombre: "Cargar el juego entero en la memoria", explica: "Quita tirones de lectura, pero tarda más en abrir y usa mucha memoria. Se nota al abrir el juego otra vez.", ayuda: "poco",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "frame_duplication", nombre: "Repetir cuadros", explica: "Ayuda a que los juegos de 30 cuadros se vean parejos, pero cansa más al celular.", ayuda: "poco",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "locked_cpu_speed", nombre: "Velocidad de la PSP", explica: "Más alta quita la lentitud que ya tenía el juego en la consola, si tu celular puede. En «Automática», REX la sube solo si ve que al juego le hace falta.", ayuda: "algo",
        valores: &[v("disabled", "Automática"), v("222MHz", "222 MHz"), v("333MHz", "333 MHz"), v("444MHz", "444 MHz"), v("555MHz", "555 MHz"), v("666MHz", "666 MHz"), v("777MHz", "777 MHz"), v("999MHz", "999 MHz")], ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "texture_anisotropic_filtering", nombre: "Texturas nítidas a lo lejos", explica: "El césped y las calles se ven mejor a la distancia.", ayuda: "poco",
        valores: &[v("disabled", "Apagado"), v("4x", "×4"), v("16x", "×16")], ahorro: "disabled", equilibrado: "4x", bonito: "16x" },
    Opcion { id: "texture_scaling_level", nombre: "Agrandar texturas", explica: "Redibuja las texturas más grandes. Gasta bastante.", ayuda: "mucho",
        valores: &[v("disabled", "Apagado"), v("2x", "×2"), v("3x", "×3")], ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "mulitsample_level", nombre: "Bordes perfectos (MSAA)", explica: "Alisa los bordes en forma de escalera. Solo funciona con Vulkan y se nota al abrir el juego otra vez.", ayuda: "mucho",
        valores: &[v("Disabled", "Apagado"), v("x2", "×2"), v("x4", "×4")], ahorro: "Disabled", equilibrado: "Disabled", bonito: "Disabled" },
    Opcion { id: "texture_shader", nombre: "Texturas redibujadas por la gráfica", explica: "La gráfica redibuja las texturas más finas. Solo funciona con Vulkan y manda sobre «Agrandar texturas».", ayuda: "mucho",
        valores: &[v("disabled", "Apagado"), v("2xBRZ", "×2"), v("4xBRZ", "×4"), v("MMPX", "Dibujos y letras")], ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "texture_scaling_type", nombre: "Cómo agrandar las texturas", explica: "Solo cuenta con «Agrandar texturas» encendido.", ayuda: "vista",
        valores: &[v("xbrz", "Bordes limpios"), v("hybrid", "Equilibrado"), v("bicubic", "Suave"), v("hybrid_bicubic", "Lo mejor")], ahorro: "xbrz", equilibrado: "xbrz", bonito: "xbrz" },
    Opcion { id: "texture_deposterize", nombre: "Quitar franjas de color", explica: "Suaviza los saltos de color en cielos y sombras.", ayuda: "poco",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "enabled" },
    Opcion { id: "texture_replacement", nombre: "Usar paquete de texturas HD", explica: "Usa las texturas del paquete que hayas puesto con «Poner texturas HD». Sin paquete no cambia nada.", ayuda: "mucho",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "inflight_frames", nombre: "Preparar cuadros por adelantado", explica: "Más cuadros listos = más velocidad, pero los botones responden un poquito más tarde.", ayuda: "algo",
        valores: &[v("No buffer", "Ninguno"), v("Up to 1", "1"), v("Up to 2", "2")], ahorro: "Up to 2", equilibrado: "Up to 1", bonito: "Up to 1" },
    Opcion { id: "language", nombre: "Idioma de la PSP", explica: "Muchos juegos se ponen solos en este idioma, si lo traen.", ayuda: "vista",
        valores: &[v("Spanish", "Español"), v("English", "Inglés"), v("Portuguese", "Portugués"), v("Japanese", "Japonés")], ahorro: "Spanish", equilibrado: "Spanish", bonito: "Spanish" },
];
/// PS2: las claves de Play! (libretro). Este motor se ajusta solo en casi todo.
pub const PS2: &[Opcion] = &[
    Opcion { id: "res_multi", nombre: "Resolución", explica: "Con cuánto detalle se dibuja el juego. Menos detalle = va más rápido.", ayuda: "mucho",
        valores: &[v("1x", "Original"), v("2x", "Doble"), v("4x", "×4")], ahorro: "1x", equilibrado: "1x", bonito: "2x" },
    Opcion { id: "rex_bordes", nombre: "Quitar el serrucho", explica: "Alisa los escalones que se ven en los bordes de personajes, canchas y edificios. Es un filtro propio de REX y gasta poco.", ayuda: "poco",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte")], ahorro: "0", equilibrado: "1", bonito: "1" },
    Opcion { id: "rex_escalado", nombre: "Escalado REX", explica: "REX agranda la imagen hasta tu pantalla siguiendo cada borde, y se ve más limpia que estirada. Sirve cuando la resolución del juego es menor que la de la pantalla. Descansa mientras uses las imágenes intermedias.", ayuda: "algo",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "enabled" },
    Opcion { id: "rex_nitidez", nombre: "Nitidez", explica: "Marca los bordes de jugadores, letras y césped para que la imagen no se vea borrosa. Casi no gasta.", ayuda: "poco",
        valores: &[v("0", "Apagada"), v("50", "Normal"), v("100", "Fuerte")], ahorro: "0", equilibrado: "50", bonito: "50" },
    Opcion { id: "rex_medias", nombre: "Más de 60 FPS: imágenes intermedias (experimental)", explica: "REX pinta una imagen nueva entre cada dos del juego: de 30 a 60, o de 60 a 120 si tu pantalla es de 120 Hz. El juego no se acelera. Pide más gráfica y en movimientos bruscos puede verse una mancha.", ayuda: "vista",
        valores: &[v("disabled", "Apagadas"), v("enabled", "Encendidas")], ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "rex_vivos", nombre: "Colores más vivos", explica: "Le da más fuerza a los colores apagados. Casi no gasta.", ayuda: "poco",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "rex_luz", nombre: "Luces y sombras con rayos (solo PS2REX)", explica: "REX lanza rayos de luz: sombras suaves en las esquinas y bajo las cosas, y color que rebota entre ellas. Los dos «Ray tracing real» chocan con los objetos del juego, también los que no se ven en pantalla, y añaden la sombra del sol y sus rayos en el aire; las lámparas y las cosas que brillan alumbran lo que tienen cerca. Solo en juegos 3D y con el motor PS2REX. Pide bastante gráfica.", ayuda: "mucho",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte"), v("3", "Máximo"), v("4", "Ray tracing real"), v("5", "Ray tracing real, máximo")], ahorro: "0", equilibrado: "0", bonito: "0" },
    Opcion { id: "rex_reflejos", nombre: "Reflejos en el piso (solo PS2REX)", explica: "El piso brilla y refleja lo que tiene encima, como mojado o recién pulido. Solo en juegos 3D y con el motor PS2REX.", ayuda: "algo",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte")], ahorro: "0", equilibrado: "0", bonito: "0" },
    Opcion { id: "rex_detalle", nombre: "Realzar los detalles (solo PS2REX)", explica: "Saca a la vista las arrugas, el césped y las paredes que se ven lavadas. «Con relieve» además hunde las juntas y levanta las piedras, según la luz. No toca los marcadores ni los menús. Solo en juegos 3D y con el motor PS2REX.", ayuda: "poco",
        valores: &[v("0", "Apagado"), v("1", "Suave"), v("2", "Fuerte"), v("3", "Con relieve")], ahorro: "0", equilibrado: "0", bonito: "1" },
    Opcion { id: "ee_velocidad", nombre: "Velocidad del procesador de la PS2", explica: "Más baja = menos trabajo para tu celular. Unos juegos van más fluidos y otros se ponen lentos o fallan: si te pasa, vuelve a «Normal». Se nota al abrir el juego otra vez.", ayuda: "mucho",
        valores: &[v("1/1", "Normal"), v("3/4", "Un poco menos"), v("1/2", "La mitad")], ahorro: "1/1", equilibrado: "1/1", bonito: "1/1" },
    Opcion { id: "bilinear_filtering", nombre: "Suavizar texturas", explica: "Las texturas se ven menos cuadradas. Casi no gasta.", ayuda: "poco",
        valores: &[v("false", "Como el juego"), v("true", "Siempre suaves")], ahorro: "false", equilibrado: "false", bonito: "true" },
    Opcion { id: "widescreen", nombre: "Pantalla ancha", explica: "Estira la imagen a 16:9. Úsalo con juegos que tengan modo ancho en sus opciones. Se nota al abrir el juego otra vez.", ayuda: "vista",
        valores: &[v("false", "No"), v("true", "Sí")], ahorro: "false", equilibrado: "false", bonito: "false" },
    Opcion { id: "language", nombre: "Idioma de la PS2", explica: "Muchos juegos se ponen solos en este idioma, si lo traen. Se nota al abrir el juego otra vez.", ayuda: "vista",
        valores: &[v("3", "Español"), v("1", "Inglés"), v("7", "Portugués"), v("0", "Japonés")], ahorro: "3", equilibrado: "3", bonito: "3" },
];
/// PS2 con el motor que pide BIOS (PCSX2): sus claves en libretro.
pub const PS2_PCSX2: &[Opcion] = &[
    Opcion { id: "upscale_multiplier", nombre: "Resolución", explica: "Con cuánto detalle se dibuja el juego. Menos detalle = va más rápido.", ayuda: "mucho",
        valores: &[v("1", "Original"), v("2", "Doble"), v("3", "×3"), v("4", "×4")], ahorro: "1", equilibrado: "1", bonito: "2" },
    Opcion { id: "rex_nitidez", nombre: "Nitidez", explica: "Marca los bordes de jugadores, letras y césped para que la imagen no se vea borrosa. Casi no gasta.", ayuda: "poco",
        valores: &[v("0", "Apagada"), v("50", "Normal"), v("100", "Fuerte")], ahorro: "0", equilibrado: "50", bonito: "50" },
    Opcion { id: "rex_medias", nombre: "Más de 60 FPS: imágenes intermedias (experimental)", explica: "REX pinta una imagen nueva entre cada dos del juego: de 30 a 60, o de 60 a 120 si tu pantalla es de 120 Hz. El juego no se acelera. Pide más gráfica y en movimientos bruscos puede verse una mancha.", ayuda: "vista",
        valores: &[v("disabled", "Apagadas"), v("enabled", "Encendidas")], ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "rex_vivos", nombre: "Colores más vivos", explica: "Le da más fuerza a los colores apagados. Casi no gasta.", ayuda: "poco",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "ee_cycle_rate", nombre: "Velocidad del procesador de la PS2", explica: "Más baja = menos trabajo para tu celular. Unos juegos van más fluidos y otros se ponen lentos: si te pasa, vuelve a «Normal».", ayuda: "mucho",
        valores: &[v("100", "Normal"), v("75", "Un poco menos"), v("60", "Bastante menos"), v("50", "La mitad")], ahorro: "75", equilibrado: "100", bonito: "100" },
    Opcion { id: "ee_cycle_skip", nombre: "Saltar trabajo del procesador", explica: "Ayuda en juegos pesados, pero el juego puede moverse a tirones. Úsalo solo si lo demás no alcanza.", ayuda: "mucho",
        valores: &[v("disabled", "No"), v("mild", "Poco"), v("moderate", "Medio")], ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
    Opcion { id: "hw_download_mode", nombre: "Efectos que leen la pantalla", explica: "Unos juegos leen su propia imagen para hacer brillos y sombras. «Rápido» quita esa espera y ayuda mucho en celulares, pero alguna sombra puede faltar.", ayuda: "algo",
        valores: &[v("accurate", "Exactos"), v("unsynchronized", "Rápidos")], ahorro: "unsynchronized", equilibrado: "accurate", bonito: "accurate" },
    Opcion { id: "blending_accuracy", nombre: "Transparencias y luces", explica: "Qué tan exactos salen el humo, el agua y las luces. Más exacto pide más gráfica.", ayuda: "algo",
        valores: &[v("minimum", "Mínimo"), v("basic", "Normal"), v("medium", "Mejor")], ahorro: "minimum", equilibrado: "basic", bonito: "medium" },
    Opcion { id: "texture_filtering", nombre: "Suavizar texturas", explica: "Las texturas se ven menos cuadradas. Casi no gasta.", ayuda: "poco",
        valores: &[v("bilinear_ps2", "Como el juego"), v("bilinear_forced", "Siempre suaves")], ahorro: "bilinear_ps2", equilibrado: "bilinear_ps2", bonito: "bilinear_forced" },
    Opcion { id: "widescreen_patches", nombre: "Pantalla ancha", explica: "Muestra más juego a los lados, en los juegos que tienen ese arreglo. Se nota al abrir el juego otra vez.", ayuda: "vista",
        valores: NO_SI, ahorro: "disabled", equilibrado: "disabled", bonito: "disabled" },
];
/// Los motores de PS2 se conocen por el nombre del archivo. El que pide BIOS (PCSX2):
pub fn es_pcsx2(nucleo: &std::path::Path) -> bool { empieza(nucleo, "pcee2_") }
/// Play! compilado por REX (android/ps2): ya trae adentro lo que al de siempre se le hace desde afuera (enganche.rs).
pub fn es_play_rex(nucleo: &std::path::Path) -> bool { empieza(nucleo, "rexps2_") }
fn empieza(nucleo: &std::path::Path, con: &str) -> bool { nucleo.file_name().is_some_and(|n| n.to_string_lossy().starts_with(con)) }
/// Con cuál motor está abierto el juego de PS2: cada uno tiene sus ajustes.
static PS2_ES_PCSX2: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn motor_ps2(pcsx2: bool) { PS2_ES_PCSX2.store(pcsx2, std::sync::atomic::Ordering::SeqCst) }
fn con_pcsx2() -> bool { PS2_ES_PCSX2.load(std::sync::atomic::Ordering::SeqCst) }
/// Con qué empiezan las opciones del núcleo de esa consola.
pub fn prefijo(c: Consola) -> &'static str { match c { Consola::Psp => "ppsspp", Consola::Ps2 if con_pcsx2() => "pcsx2", Consola::Ps2 => "play", _ => "pcsx_rearmed" } }
pub fn de(c: Consola) -> &'static [Opcion] { match c { Consola::Psp => PSP, Consola::Ps2 if con_pcsx2() => PS2_PCSX2, Consola::Ps2 => PS2, _ => OPCIONES } }
/// Ajustes que solo hacen algo con Vulkan, que en el PC no está: ahí no se enseñan.
pub fn solo_vulkan(id: &str) -> bool { ["mulitsample_level", "texture_shader"].contains(&id) }

/// Lo que se le contesta al núcleo. Un ajuste que no esté en la tabla se ignora.
/// PSP: si nadie le contesta «cpu_core», PPSSPP se queda en su intérprete, unas 20 veces más lento que su traductor.
const FIJAS: &[(&str, &str)] = &[("ppsspp_cheats", "enabled"), ("ppsspp_cpu_core", "JIT"), ("ppsspp_fast_memory", "enabled"),
    ("ppsspp_ignore_bad_memory_access", "enabled"), ("ppsspp_io_timing_method", "Fast")];
/// El dibujante del motor de PS2 va con lo mismo que REX tenga abierto. Sus avisos en inglés sobre la imagen, no.
const FIJAS_PCSX2: &[(&str, &str)] = &[("pcsx2_renderer", "opengl"), ("pcsx2_osd_messages", "disabled")];
/// Modo seguro (`rex_seguro`): lo pide la página cuando el juego se cerró solo. Todo en lo más liviano y, en PSP, sin los
/// atajos que en algún celular pueden tumbarlo. Lo que la persona eligió no se pierde: solo no cuenta esta vez.
const SEGURAS: &[(&str, &str)] = &[("ppsspp_cpu_core", "IR JIT"), ("ppsspp_fast_memory", "disabled"), ("ppsspp_io_timing_method", "Simulate UMD delays")];
pub fn seguro(ajustes: &HashMap<String, String>) -> bool { ajustes.get("rex_seguro").is_some_and(|x| x == "1") }
pub fn para_nucleo(c: Consola, calidad: &str, ajustes: &HashMap<String, String>) -> HashMap<String, String> {
    if seguro(ajustes) {
        let suyo = ajustes.iter().filter(|(k, _)| ["language", "widescreen"].contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
        let mut o = para_nucleo(c, "ahorro", &suyo);
        for (k, v) in SEGURAS { if let Some(x) = o.get_mut(*k) { *x = v.to_string() } }
        return o;
    }
    let pre = prefijo(c);
    de(c).iter().map(|o| {
        let base = match calidad { "ahorro" => o.ahorro, "bonito" => o.bonito, _ => o.equilibrado };
        let valor = ajustes.get(o.id).and_then(|x| o.valores.iter().find(|y| y.v == x)).map_or(base, |y| y.v);
        (format!("{pre}_{}", o.id), valor.to_string())
    }).chain(FIJAS_PCSX2.iter().filter(|_| pre == "pcsx2").map(|(k, v)| (k.to_string(), v.to_string()))).chain(FIJAS.iter().filter(|_| c == Consola::Psp).map(|(k, v)| (k.to_string(), v.to_string()))).chain(amigos(c, ajustes)).collect()
}
/// Jugar con amigos por el mismo wifi (ad hoc de la PSP). `rex_amigos` = «anfitrion:IP» en el que invita (su propia IP
/// del wifi) o «IP» del anfitrión en los demás; `rex_mac` = la tarjeta de red de la PSP, distinta en cada celular.
/// El anfitrión no puede decir «localhost»: PPSSPP dejaría de escuchar a los de afuera.
fn amigos(c: Consola, ajustes: &HashMap<String, String>) -> Vec<(String, String)> {
    let Some((invita, ip)) = ajustes.get("rex_amigos").filter(|_| c == Consola::Psp).map(|x| x.strip_prefix("anfitrion:").map_or((false, x.as_str()), |y| (true, y))) else { return vec![] };
    let Ok(ip) = ip.parse::<std::net::Ipv4Addr>() else { return vec![] };
    if !crate::amigos::de_casa(ip) { return vec![] }
    let mac: Vec<char> = ajustes.get("rex_mac").map(|m| m.chars().filter(char::is_ascii_hexdigit).collect()).unwrap_or_default();
    let mut o: Vec<(String, String)> = [("enable_wlan", "enabled"), ("enable_builtin_pro_ad_hoc_server", if invita { "enabled" } else { "disabled" }), ("wlan_channel", "0"),
        ("enable_upnp", "disabled"), ("port_offset", "10000")].iter().map(|(k, v)| (format!("ppsspp_{k}"), v.to_string())).collect();
    o.push(("ppsspp_change_pro_ad_hoc_server_address".into(), ip.to_string()));
    if mac.len() == 12 { for (i, d) in mac.iter().enumerate() { o.push((format!("ppsspp_change_mac_address{:02}", i + 1), d.to_ascii_lowercase().to_string())) } }
    o
}
/// PPSSPP decide si va tarde con su propio reloj. REX lleva otro (el del sonido), y por esa diferencia mínima se
/// creía atrasado siempre: saltaba cuadros con el juego al 100 % y dejaba 12 FPS donde había 20. Solo se le deja
/// saltar cuando REX mide que el celular no alcanza.
pub fn al_momento(mut ops: HashMap<String, String>, saltar: bool) -> HashMap<String, String> {
    if !saltar && ops.get("ppsspp_auto_frameskip").is_some_and(|x| x == "enabled") {
        for k in ["ppsspp_auto_frameskip", "ppsspp_frameskip"] { ops.insert(k.into(), "disabled".into()); }
    }
    ops
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn modo_seguro_no_usa_lo_elegido_salvo_el_idioma() {
        let m = |x: &[(&str, &str)]| x.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect::<HashMap<_, _>>();
        let o = para_nucleo(Consola::Ps2, "bonito", &m(&[("rex_seguro", "1"), ("rex_medias", "enabled"), ("language", "1")]));
        assert_eq!((o["play_rex_medias"].as_str(), o["play_rex_nitidez"].as_str(), o["play_language"].as_str()), ("disabled", "0", "1"));
        assert_eq!(para_nucleo(Consola::Psp, "bonito", &m(&[("rex_seguro", "1")]))["ppsspp_cpu_core"], "IR JIT");
        assert_eq!(para_nucleo(Consola::Psp, "bonito", &m(&[]))["ppsspp_cpu_core"], "JIT");
    }
    #[test]
    fn amigos_solo_por_la_red_de_casa() {
        let a = |v: &str| para_nucleo(Consola::Psp, "", &HashMap::from([("rex_amigos".to_string(), v.to_string()), ("rex_mac".into(), "02:AB:cd:00:11:22".into())]));
        let (yo, otro) = (a("anfitrion:192.168.1.5"), a("192.168.1.5"));
        assert_eq!((yo["ppsspp_enable_builtin_pro_ad_hoc_server"].as_str(), otro["ppsspp_enable_builtin_pro_ad_hoc_server"].as_str()), ("enabled", "disabled"));
        assert_eq!((otro["ppsspp_change_pro_ad_hoc_server_address"].as_str(), otro["ppsspp_change_mac_address04"].as_str()), ("192.168.1.5", "b"));
        for x in ["8.8.8.8", "socom.cc", "127.0.0.1", ""] { assert!(!a(x).contains_key("ppsspp_enable_wlan"), "{x}") }
    }
    #[test]
    fn tabla_coherente_y_el_jugador_manda() {
        for o in OPCIONES.iter().chain(PSP).chain(PS2).chain(PS2_PCSX2) {
            for x in [o.ahorro, o.equilibrado, o.bonito] { assert!(o.valores.iter().any(|y| y.v == x), "{} {x}", o.id) }
            assert!(["mucho", "algo", "poco", "vista"].contains(&o.ayuda));
        }
        let a = HashMap::from([("frameskip_type".to_string(), "disabled".to_string()), ("psxclock".into(), "rm -rf".into())]);
        let r = para_nucleo(Consola::Ps1, "ahorro", &a);
        let p = para_nucleo(Consola::Psp, "ahorro", &a);
        assert_eq!(p["ppsspp_cpu_core"], "JIT");
        assert_eq!((al_momento(p.clone(), false)["ppsspp_frameskip"].as_str(), al_momento(p, true)["ppsspp_frameskip"].as_str()), ("disabled", "2"));
        // Quien pidió saltar siempre, salta siempre.
        let fijo = HashMap::from([("auto_frameskip".to_string(), "disabled".to_string()), ("frameskip".into(), "1".into())]);
        assert_eq!(al_momento(para_nucleo(Consola::Psp, "", &fijo), false)["ppsspp_frameskip"], "1");
        assert_eq!((r["pcsx_rearmed_frameskip_type"].as_str(), r["pcsx_rearmed_psxclock"].as_str()), ("disabled", "auto"));
    }
}
