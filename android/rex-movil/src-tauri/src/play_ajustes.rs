//! Los ajustes de los emuladores aparte (PPSSPP, PCSX2/ARMSX2 y RPCS3) y cómo se escriben en su .ini. Lo comparten la
//! app del celular (play.rs) y la del PC (con #[path], src-tauri/src/lib.rs). Firmado: CAZU
use serde_json::{json, Value};
use std::collections::BTreeMap;

/* ---------------- ajustes de cada consola ---------------- */

/// Una sola tabla: la página la dibuja y REX escribe estos valores.
pub(crate) struct Ajuste {
    pub(crate) consola: &'static str,
    /// Nombre de la clave en el .ini.
    pub(crate) id: &'static str,
    pub(crate) seccion: &'static str,
    pub(crate) nombre: &'static str,
    pub(crate) explica: &'static str,
    /// Cuánto ayuda al rendimiento: "mucho", "algo", "poco" o "imagen" (solo se ve mejor).
    pub(crate) ayuda: &'static str,
    pub(crate) valores: &'static [(&'static str, &'static str)],
    pub(crate) ahorro: &'static str,
    pub(crate) equilibrado: &'static str,
    pub(crate) bonito: &'static str,
}

macro_rules! aj {
    ($c:expr, $s:expr, $id:expr, $n:expr, $e:expr, $a:expr, $v:expr, $x:expr, $y:expr, $z:expr) => {
        Ajuste { consola: $c, seccion: $s, id: $id, nombre: $n, explica: $e, ayuda: $a, valores: $v, ahorro: $x, equilibrado: $y, bonito: $z }
    };
}

const PSP_NO: &[(&str, &str)] = &[("False", "No"), ("True", "Sí")];
const PS2_NO: &[(&str, &str)] = &[("false", "No"), ("true", "Sí")];

/// Un PC dibuja mucho más que un celular: sus calidades de fábrica son más altas.
const PC: bool = !cfg!(target_os = "android");
/// Lo que solo entienden los emuladores del celular. MSAA es al revés: el de PS3 del celular no lo cambia con el juego abierto.
fn sirve(consola: &str, id: &str, valor: &str) -> bool {
    if consola != "ps3" { return true }
    if PC { id != "ZeroFG Frame Generation" && !valor.starts_with("Snapdragon") } else { id != "MSAA" }
}

pub(crate) const AJUSTES: &[Ajuste] = &[
    aj!("psp", "Graphics", "InternalResolution", "Resolución", "Con cuánto detalle se dibuja el juego. Menos detalle = va más rápido.", "mucho",
        &[("1", "Original"), ("2", "×2"), ("3", "×3"), ("0", "La de la pantalla")], "1", "2", "3"),
    aj!("psp", "Graphics", "FrameSkip", "Saltar cuadros", "Dibuja menos imágenes para que el juego no vaya lento. Se ve menos suave.", "mucho",
        &[("0", "Ninguno"), ("1", "1"), ("2", "2"), ("3", "3")], "1", "0", "0"),
    aj!("psp", "Graphics", "AutoFrameSkip", "Saltar solo cuando haga falta", "Salta cuadros únicamente si el celular no alcanza.", "algo", PSP_NO, "True", "False", "False"),
    aj!("psp", "Graphics", "SkipBufferEffects", "Quitar efectos pesados", "Acelera mucho, pero en algunos juegos la pantalla sale negra o rara. Si te pasa, ponlo en «No».", "mucho", PSP_NO, "True", "False", "False"),
    aj!("psp", "Graphics", "RenderDuplicateFrames", "Repetir cuadros", "Suaviza juegos de 30 cuadros, pero cansa más al celular.", "algo", PSP_NO, "False", "False", "False"),
    aj!("psp", "Graphics", "TexScalingLevel", "Agrandar texturas", "Redibuja las texturas más grandes. Gasta bastante.", "mucho",
        &[("1", "No"), ("2", "×2"), ("3", "×3")], "1", "1", "1"),
    aj!("psp", "Graphics", "TextureFiltering", "Suavizado de texturas", "Cómo se ven las texturas de cerca.", "imagen",
        &[("1", "Automático"), ("2", "Cuadritos"), ("3", "Suave"), ("4", "Lo mejor")], "1", "1", "4"),
    // PPSSPP guarda estos dos como potencias de 2: 0 = no, 1 = ×2, 2 = ×4…
    aj!("psp", "Graphics", "MultiSampleLevel", "Bordes perfectos (MSAA)", "Alisa los bordes en forma de escalera. Solo funciona con el motor gráfico Vulkan.", "mucho",
        &[("0", "No"), ("1", "×2"), ("2", "×4")], "0", "0", "0"),
    aj!("psp", "Graphics", "AnisotropyLevel", "Texturas nítidas a lo lejos", "El césped y las calles se ven mejor a la distancia.", "poco",
        &[("0", "No"), ("2", "×4"), ("4", "×16")], "0", "2", "4"),
    aj!("psp", "Graphics", "ReplaceTextures", "Usar paquetes de texturas HD", "Si pusiste un paquete de texturas HD en PPSSPP, lo usa. Sin paquete no cambia nada.", "imagen", PSP_NO, "False", "True", "True"),
    aj!("psp", "CPU", "CPUSpeed", "Velocidad de la PSP", "La velocidad que finge tener la consola. «Automático» es lo mejor casi siempre.", "poco",
        &[("0", "Automático"), ("222", "222 MHz"), ("333", "333 MHz")], "0", "0", "0"),
    // Sin cifrar, PPSSPP la abre igual y no le revisa la firma: así REX puede cambiarla.
    aj!("psp", "SystemParam", "EncryptSave", "Partida que se puede cambiar", "«Sí» guarda la partida sin candado, para cambiarla en «💾 Cambiar mi partida». «No» la guarda como una PSP de verdad.", "poco",
        &[("False", "Sí"), ("True", "No")], "False", "False", "False"),

    aj!("ps2", "EmuCore/GS", "upscale_multiplier", "Resolución", "Con cuánto detalle se dibuja el juego. Es lo que más pesa en la gráfica.", "mucho",
        &[("1", "Original"), ("1.5", "×1,5"), ("2", "×2"), ("3", "×3"), ("4", "×4"), ("6", "×6")], "1", if PC { "2" } else { "1" }, if PC { "4" } else { "2" }),
    aj!("ps2", "EmuCore/Speedhacks", "EECycleRate", "Velocidad del procesador de la PS2", "Bajarla ayuda a celulares flojos. Algunos juegos se ven entrecortados.", "mucho",
        &[("-3", "Mitad"), ("-2", "60 %"), ("-1", "75 %"), ("0", "Normal"), ("1", "130 %")], "-1", "0", "0"),
    aj!("ps2", "EmuCore/Speedhacks", "EECycleSkip", "Saltar trabajo del procesador", "Acelera a la fuerza. Puede causar tirones o sonido raro.", "mucho",
        &[("0", "Nada"), ("1", "Poco"), ("2", "Medio"), ("3", "Mucho")], "1", "0", "0"),
    aj!("ps2", "EmuCore/Speedhacks", "vuThread", "Usar otro núcleo para los gráficos 3D", "Reparte el trabajo entre más núcleos del celular.", "mucho", PS2_NO, "true", "true", "true"),
    aj!("ps2", "EmuCore/GS", "HWDownloadMode", "Lecturas de la gráfica", "«Sin lecturas» acelera, pero algunos efectos o marcadores pueden fallar.", "mucho",
        &[("0", "Exactas"), ("2", "Sin lecturas")], "2", "0", "0"),
    aj!("ps2", "EmuCore/GS", "accurate_blending_unit", "Precisión de los colores", "Transparencias y brillos más fieles. Menos precisión = más rápido.", "algo",
        &[("0", "Mínima"), ("1", "Básica"), ("2", "Media"), ("3", "Alta")], "0", "1", "2"),
    aj!("ps2", "EmuCore/GS", "Renderer", "Motor gráfico", "Con qué dibuja el celular. Si un juego se ve mal, prueba el otro.", "algo",
        &[("-1", "Automático"), ("14", "Vulkan"), ("12", "OpenGL")], "-1", "-1", "-1"),
    aj!("ps2", "EmuCore/GS", "filter", "Suavizado de texturas", "Cómo se ven las texturas de cerca.", "imagen",
        &[("0", "Cuadritos"), ("2", "Como en la PS2"), ("1", "Suave")], "2", "2", "1"),
    aj!("ps2", "EmuCore/GS", "fxaa", "Quitar el serrucho", "Suaviza los bordes en forma de escalera. Casi no gasta, pero la imagen queda un poco más blanda.", "imagen", PS2_NO, "false", "false", "true"),
    aj!("ps2", "EmuCore/GS", "CASMode", "Nitidez", "Marca los bordes para que la imagen no se vea borrosa (la nitidez de AMD). Casi no gasta.", "imagen",
        &[("0", "Apagada"), ("1", "Encendida")], "0", "0", "1"),
    aj!("ps2", "EmuCore/GS", "MaxAnisotropy", "Texturas nítidas a lo lejos", "El césped y las calles se ven mejor a la distancia.", "poco",
        &[("0", "No"), ("4", "×4"), ("16", "×16")], "0", if PC { "4" } else { "0" }, "16"),
    aj!("ps2", "EmuCore/GS", "LoadTextureReplacements", "Usar paquetes de texturas HD", "Si pusiste un paquete de texturas HD en la carpeta «textures» del emulador, lo usa. Sin paquete no cambia nada.", "imagen", PS2_NO, "false", "false", "true"),

    // PS3: REX los pone por la burbuja, con «REX PS3». Solo los que ese emulador acepta con el juego abierto.
    aj!("ps3", "Video", "Resolution Scale", "Resolución", "Con cuánto detalle se dibuja el juego. Es lo que más pesa en la gráfica.", "mucho",
        &[("50", "Mitad"), ("75", "75 %"), ("100", "Original"), ("150", "×1,5"), ("200", "×2"), ("300", "×3")], if PC { "100" } else { "50" }, "100", if PC { "200" } else { "150" }),
    aj!("ps3", "Video", "Output Scaling Mode", "Reescalado inteligente", "Dibuja pequeño y agranda con nitidez, como hacen los juegos nuevos. Así la resolución baja se ve mucho mejor.", "algo",
        &[("Bilinear", "Normal"), ("Snapdragon Game Super Resolution", "SGSR (liviano)"), ("FidelityFX Super Resolution", "FSR (más nítido)")],
        if PC { "Bilinear" } else { "Snapdragon Game Super Resolution" }, if PC { "FidelityFX Super Resolution" } else { "Snapdragon Game Super Resolution" }, "FidelityFX Super Resolution"),
    aj!("ps3", "Video", "ZeroFG Frame Generation", "Multiplicador de FPS", "El emulador inventa imágenes entre las del juego para que se vea más suave. Suma algo de retraso al control y, en un celular flojo, puede ir peor.", "imagen",
        &[("Off", "No"), ("x2", "×2"), ("x3", "×3"), ("x4", "×4")], "Off", "Off", "Off"),
    aj!("ps3", "Video", "Frame limit", "Tope de imágenes por segundo", "Ponerle un tope de 30 evita tirones y calienta menos el celular.", "algo",
        &[("Auto", "Automático"), ("30", "30"), ("60", "60"), ("Off", "Sin tope")], "30", "Auto", "Auto"),
    aj!("ps3", "Core", "Preferred SPU Threads", "Trabajos a la vez", "Cuántos trabajos pesados de la PS3 corren juntos. Con pocos núcleos rápidos, 1 o 2 suele ir mejor.", "algo",
        &[("0", "Automático"), ("1", "1"), ("2", "2"), ("3", "3")], "1", "0", "0"),
    aj!("ps3", "Video", "MSAA", "Quitar el serrucho", "Suaviza los bordes como lo hacía la PS3. Se nota al abrir el juego.", "algo",
        &[("Disabled", "No"), ("Auto", "Sí")], "Disabled", "Auto", "Auto"),
    aj!("ps3", "Video", "Anisotropic Filter Override", "Nitidez de texturas lejanas", "Pisos y canchas más nítidos a lo lejos.", "imagen",
        &[("0", "La del juego"), ("4", "×4"), ("16", "×16")], "0", "0", "16"),
];

pub fn opciones(consola: &str) -> Value {
    Value::Array(AJUSTES.iter().filter(|a| a.consola == consola && sirve(consola, a.id, "")).map(|a| json!({
        "id": a.id, "nombre": a.nombre, "explica": a.explica, "ayuda": a.ayuda,
        "valores": a.valores.iter().filter(|x| sirve(consola, a.id, x.0)).map(|(v, t)| json!({ "v": v, "t": t })).collect::<Vec<_>>(),
        "ahorro": a.ahorro, "equilibrado": a.equilibrado, "bonito": a.bonito,
    })).collect())
}

/// Solo claves y valores de la tabla: nada que venga de la página se escribe tal cual.
pub(crate) fn cambios(consola: &str, elegidos: &BTreeMap<String, String>) -> Vec<(&'static str, &'static str, &'static str)> {
    AJUSTES.iter().filter(|a| a.consola == consola).filter_map(|a| {
        let v = elegidos.get(a.id)?;
        let (v, _) = a.valores.iter().find(|x| x.0 == v)?;
        Some((a.seccion, a.id, *v))
    }).collect()
}

pub(crate) fn seccion(consola: &str, id: &str) -> &'static str { AJUSTES.iter().find(|a| a.consola == consola && a.id == id).map_or("", |a| a.seccion) }

/* ---------------- .ini ---------------- */

pub(crate) fn seccion_de(l: &str) -> Option<&str> {
    l.trim().strip_prefix('[')?.strip_suffix(']')
}

/// Cambia o agrega claves sin tocar lo demás.
pub(crate) fn poner_ini(texto: &str, cambios: &[(&str, &str, &str)]) -> String {
    let fin = if texto.contains("\r\n") { "\r\n" } else { "\n" };
    let mut l: Vec<String> = texto.trim_start_matches('\u{feff}').lines().map(String::from).collect();
    for &(sec, clave, valor) in cambios {
        let nueva = format!("{clave} = {valor}");
        let Some(ini) = l.iter().position(|x| seccion_de(x) == Some(sec)) else {
            l.extend([format!("[{sec}]"), nueva]);
            continue;
        };
        let fin_sec = l[ini + 1..].iter().position(|x| seccion_de(x).is_some()).map_or(l.len(), |p| ini + 1 + p);
        match l[ini + 1..fin_sec].iter().position(|x| x.split_once('=').is_some_and(|(k, _)| k.trim() == clave)) {
            Some(p) => l[ini + 1 + p] = nueva,
            None => l.insert(ini + 1, nueva),
        }
    }
    l.join(fin) + fin
}
