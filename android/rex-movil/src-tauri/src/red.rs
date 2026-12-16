//! Buscar REX del PC en el mismo Wi-Fi, sin QR ni escribir la dirección.
//! Prueba el puerto 47800 en las 254 direcciones de la red de casa (todo a la vez,
//! menos de 2 segundos) y confirma con /api/hola que de verdad es REX.
//! Firmado: CAZU
use serde::Serialize;
use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

const PUERTO: u16 = 47800;

#[derive(Serialize, Clone)]
pub struct PcEncontrado {
    pub base: String,
    pub pc: String,
    pub version: String,
}

#[derive(Serialize)]
pub struct Busqueda {
    /// IP de este teléfono (para explicar si no está en la red de casa).
    pub mi_ip: Option<String>,
    pub encontrados: Vec<PcEncontrado>,
}

/// La IP del teléfono en el Wi-Fi. "Conectar" un socket UDP no manda nada.
fn mi_ip() -> Option<Ipv4Addr> {
    let s = UdpSocket::bind("0.0.0.0:0").ok()?;
    for destino in ["192.168.1.1:9", "10.0.0.1:9", "172.16.0.1:9"] {
        if s.connect(destino).is_ok() {
            if let Ok(SocketAddr::V4(a)) = s.local_addr() {
                if a.ip().is_private() {
                    return Some(*a.ip());
                }
            }
        }
    }
    None
}

pub fn candidatos(ip: Ipv4Addr) -> Vec<Ipv4Addr> {
    let [a, b, c, d] = ip.octets();
    (1..=254u8).filter(|&x| x != d).map(|x| Ipv4Addr::new(a, b, c, x)).collect()
}

async fn probar(ip: Ipv4Addr, cliente: reqwest::Client) -> Option<PcEncontrado> {
    let dir = SocketAddr::new(IpAddr::V4(ip), PUERTO);
    tokio::time::timeout(Duration::from_millis(700), tokio::net::TcpStream::connect(dir)).await.ok()?.ok()?;
    let base = format!("http://{ip}:{PUERTO}");
    let v: serde_json::Value = cliente.get(format!("{base}/api/hola")).send().await.ok()?.json().await.ok()?;
    (v["app"] == "REX").then(|| PcEncontrado {
        base,
        pc: v["pc"].as_str().unwrap_or("PC").to_string(),
        version: v["version"].as_str().unwrap_or("").to_string(),
    })
}

#[tauri::command]
pub async fn buscar_pc() -> Result<Busqueda, String> {
    let Some(ip) = mi_ip() else {
        return Ok(Busqueda { mi_ip: None, encontrados: vec![] });
    };
    let cliente = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_millis(1500))
        .build()
        .map_err(|e| e.to_string())?;
    let tareas: Vec<_> = candidatos(ip).into_iter().map(|c| tokio::spawn(probar(c, cliente.clone()))).collect();
    let mut encontrados = vec![];
    for t in tareas {
        if let Ok(Some(p)) = t.await {
            encontrados.push(p);
        }
    }
    Ok(Busqueda { mi_ip: Some(ip.to_string()), encontrados })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn candidatos_de_la_red() {
        let c = candidatos(Ipv4Addr::new(192, 168, 1, 7));
        assert_eq!(c.len(), 253);
        assert!(!c.contains(&Ipv4Addr::new(192, 168, 1, 7)));
        assert!(c.contains(&Ipv4Addr::new(192, 168, 1, 5)));
    }

    /// Busca un REX de verdad (o el simulador) en la red: cargo test buscar -- --ignored
    #[tokio::test]
    #[ignore]
    async fn buscar_en_la_red() {
        let b = buscar_pc().await.unwrap();
        println!("{} → {:?}", b.mi_ip.unwrap_or_default(), b.encontrados.iter().map(|p| &p.base).collect::<Vec<_>>());
        // Con el simulador encendido en este mismo equipo:
        let c = reqwest::Client::builder().no_proxy().build().unwrap();
        assert!(probar(Ipv4Addr::LOCALHOST, c).await.is_some());
    }
}
