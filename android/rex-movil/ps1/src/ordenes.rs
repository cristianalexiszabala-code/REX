//! Lo que piden los menús (el del celular y el panel del PC) al juego abierto dentro de REX. Se llama desde el hilo del
//! juego, entre cuadro y cuadro. Firmado: CAZU
use crate::nucleo::Partida;
use crate::vivo;
use serde_json::{json, Value};

pub fn orden(p: &mut Partida, que: &str, v: &Value) -> Result<Value, String> {
    let n = |k: &str| v[k].as_u64().unwrap_or(0) as u32;
    let bien = Ok(json!({}));
    match que {
        "tarjeta" => p.guardar_tarjeta().map(|g| json!({ "guardo": g })),
        "tarjeta_sacar" => { p.guardar_tarjeta()?; std::fs::write(v["ruta"].as_str().unwrap_or(""), p.tarjeta().unwrap_or_default()).map_err(|e| e.to_string())?; bien }
        "tarjeta_meter" => { let d = std::fs::read(v["ruta"].as_str().unwrap_or("")).map_err(|e| e.to_string())?; p.meter_tarjeta(&d)?; bien }
        "pintados" => Ok(json!({ "n": p.pintados(), "vk": p.con_vulkan(), "m": crate::grafica::INVENTADAS.swap(0, std::sync::atomic::Ordering::Relaxed), "mal": crate::grafica::SIN_MEDIAS.load(std::sync::atomic::Ordering::Relaxed) })),
        "hz" => { crate::grafica::poner_hz(v["n"].as_u64().unwrap_or(0).min(480) as u32); bien }
        "nucleos" => {
            let hilos: Vec<i32> = v["hilos"].as_array().into_iter().flatten().filter_map(|h| h.as_i64()).map(|h| h as i32).collect();
            Ok(json!({ "n": crate::nucleos::fijar(&hilos, v["si"] == true) }))
        }
        "saltar" => { p.saltar(v["si"] == true); bien }
        "por_dentro" => p.por_dentro(),
        "rapidas" => Ok(json!((0..6).map(|i| p.hay_rapida(i)).collect::<Vec<_>>())),
        "guardar" => { p.guardar_rapida(n("n"))?; bien }
        "guardar_aparte" => { p.guardar_aparte(n("n"))?; bien }
        "apartar" => { p.apartar_rapida(n("n"), n("a")); bien }
        "retro_tomar" => { p.retro_tomar(n("s"), n("mb") as usize)?; bien }
        "retro_lista" => { let (s, pesa) = p.retro_lista(); Ok(json!({ "s": s, "mb": pesa >> 20 })) }
        "retro_volver" => { p.retro_volver(n("s"))?; bien }
        "retro_vaciar" => { p.retro_vaciar(); bien }
        "borrar_rapida" => { p.borrar_rapida(n("n")); bien }
        "cargar" => { p.cargar_rapida(n("n"))?; bien }
        "reiniciar" => { p.reiniciar(); bien }
        "discos" => { let (a, b) = p.discos(); Ok(json!({ "puesto": a, "cuantos": b })) }
        "disco" => if p.cambiar_disco(n("n")) { bien } else { Err("No pude cambiar el disco".into()) },
        "palancas" => { p.palancas(v["si"].as_bool().unwrap_or(false)); bien }
        "aviso" => Ok(json!({ "aviso": p.aviso(), "cerro": p.se_cerro() })),
        "opciones" => Ok(json!(crate::opciones::de(p.consola).iter().filter(|o| cfg!(target_os = "android") || !crate::opciones::solo_vulkan(o.id)).collect::<Vec<_>>())),
        "ajustes" => { p.cambiar_ajustes(v["calidad"].as_str().unwrap_or("").into(), serde_json::from_value(v["ajustes"].clone()).unwrap_or_default()); bien }
        // Antes de tocar nada se guarda el momento (lugar 4).
        "antes" => { p.guardar_rapida(4)?; bien }
        "hay_antes" => Ok(json!({ "si": p.hay_rapida(4) })),
        "volver_antes" => {
            p.cargar_rapida(4)?;
            let mut t = p.trucos().to_vec();
            t.iter_mut().for_each(|x| x.activo = false);
            p.poner_trucos(t)?;
            bien
        }
        "trucos" => Ok(json!(p.trucos())),
        "trucos_poner" => { p.poner_trucos(serde_json::from_value(v.clone()).map_err(|e| e.to_string())?)?; bien }
        _ => {
            let mut ram = p.ram()?;
            vivo::orden(&mut ram, &mut p.buscador, &mut vec![], p.consola, que, v).unwrap_or_else(|| Err("Orden desconocida".into()))
        }
    }
}