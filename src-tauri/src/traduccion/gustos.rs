//! «¿Cuál suena mejor?»: el jugador compara a ciegas dos traducciones de la misma frase de su
//! juego. La que elige queda en la memoria de REX y es la que se usa al poner la traducción.

use super::{juego_de, lineas, proveedores, ruta_memoria, sin_repetir, Memoria};
use std::collections::BTreeMap;
use std::time::Duration;
use tauri::AppHandle;

/// Frases que se pueden comparar: diálogos completos y sin códigos del motor. Un código roto por
/// otro traductor estropearía el juego, así que esas no entran.
fn sirve(t: &str) -> bool {
    let n = t.chars().count();
    (12..=180).contains(&n) && !t.contains(['\\', '{', '}', '<', '>', '%', '[', ']', '\n', '@', '$', '_', '='])
}

/// Hasta `cuantas` frases del juego que ya tienen traducción, repartidas por toda la historia.
#[tauri::command(async)]
pub fn gustos_frases(app: AppHandle, carpeta: String, origen: String, destino: String, cuantas: usize, vistas: Vec<String>) -> Result<Vec<(String, String)>, String> {
    let m = Memoria::abrir(&ruta_memoria(&app)?)?;
    let mut v: Vec<(String, String)> = sin_repetir(lineas(&juego_de(&carpeta)?, &origen)?)
        .into_iter()
        .filter(|t| sirve(t) && !vistas.contains(t))
        .filter_map(|t| m.buscar(&origen, &destino, &t).filter(|x| *x != t && sirve(x)).map(|x| (t, x)))
        .collect();
    Ok(repartir(&mut v, cuantas.clamp(1, 20)))
}

/// Una de cada tramo, con un corrimiento al azar para que no salgan siempre las mismas.
fn repartir(v: &mut Vec<(String, String)>, n: usize) -> Vec<(String, String)> {
    if v.len() <= n {
        return std::mem::take(v);
    }
    let paso = v.len() / n;
    let mut b = [0u8; 4];
    let _ = getrandom::getrandom(&mut b);
    let corre = u32::from_le_bytes(b) as usize % paso;
    (0..n).map(|i| v[i * paso + corre].clone()).collect()
}

/// La misma frase con otro traductor. No toca la memoria.
#[tauri::command]
pub async fn gustos_otra(cfg: proveedores::Config, origen: String, destino: String, textos: Vec<String>) -> Result<Vec<Option<String>>, String> {
    if textos.is_empty() || textos.len() > 20 {
        return Err("Entre 1 y 20 frases".into());
    }
    let cliente = reqwest::Client::builder().timeout(Duration::from_secs(120)).build().map_err(|e| e.to_string())?;
    let l: BTreeMap<String, String> = textos.iter().enumerate().map(|(i, t)| (i.to_string(), t.clone())).collect();
    match proveedores::traducir(&cliente, &cfg, &origen, &destino, &l).await {
        Ok(m) => Ok((0..textos.len()).map(|i| m.get(&i.to_string()).map(|t| t.trim().to_string()).filter(|t| sirve(t))).collect()),
        Err(proveedores::Fallo::Esperar(_)) => Err("Ese traductor llegó a su límite. Espera un minuto.".into()),
        Err(proveedores::Fallo::Grave(e) | proveedores::Fallo::Leve(e) | proveedores::Fallo::Rota(e)) => Err(e),
    }
}

/// Guarda la que ganó.
#[tauri::command(async)]
pub fn gustos_elegir(app: AppHandle, origen: String, destino: String, texto: String, traduccion: String) -> Result<(), String> {
    if !sirve(&texto) || !sirve(&traduccion) {
        return Err("Esa frase no se puede cambiar desde aquí".into());
    }
    Memoria::abrir(&ruta_memoria(&app)?)?.guardar(&origen, &destino, &texto, &traduccion, "elegida")
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_frases_sin_codigos_y_repartidas() {
        assert!(sirve("Where did everyone go last night?"));
        assert!(!sirve(r"\C[2]Hello there my friend"));
        assert!(!sirve("Corto"));
        let mut v: Vec<(String, String)> = (0..100).map(|i| (i.to_string(), String::new())).collect();
        let r: Vec<usize> = repartir(&mut v, 10).iter().map(|x| x.0.parse().unwrap()).collect();
        assert_eq!(r.len(), 10);
        assert!(r.windows(2).all(|w| w[1] - w[0] == 10));
    }
}
