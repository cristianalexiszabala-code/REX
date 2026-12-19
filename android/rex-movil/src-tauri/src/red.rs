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

/// IPs del teléfono en el Wi-Fi (la mejor primero). Antes se «conectaba» un socket UDP a
/// 192.168.1.1/10.0.0.1: con datos móviles encendidos Android podía elegir la red del
/// operador (10.x) y REX buscaba el PC en una red equivocada.
fn mis_ips() -> Vec<Ipv4Addr> {
    let mut v: Vec<(u8, Ipv4Addr)> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|i| !i.is_loopback() && !i.is_p2p())
        .filter_map(|i| match i.addr {
            if_addrs::IfAddr::V4(ref a) if a.ip.is_private() => Some((rango(&i.name), a.ip)),
            _ => None,
        })
        .filter(|x| x.0 < 9)
        .collect();
    if v.is_empty() {
        // Plan B (como antes) si el sistema no deja listar las redes.
        if let Ok(s) = UdpSocket::bind("0.0.0.0:0") {
            for destino in ["192.168.1.1:9", "192.168.0.1:9", "10.0.0.1:9", "172.16.0.1:9"] {
                if let (Ok(()), Ok(SocketAddr::V4(a))) = (s.connect(destino), s.local_addr()) {
                    if a.ip().is_private() {
                        v.push((5, *a.ip()));
                    }
                }
            }
        }
    }
    v.sort();
    v.dedup_by_key(|x| x.1);
    v.into_iter().map(|x| x.1).collect()
}

/// Menor = mejor: Wi-Fi, luego cable/zona Wi-Fi; 9 = datos móviles o VPN (no se buscan ahí).
fn rango(nombre: &str) -> u8 {
    let n = nombre.to_lowercase();
    if ["rmnet", "ccmni", "pdp", "wwan", "tun", "ppp", "dummy", "clat", "v4-"].iter().any(|x| n.starts_with(x)) {
        9
    } else if n.starts_with("wlan") || n.starts_with("wifi") {
        0
    } else if n.starts_with("eth") || n.starts_with("ap") || n.starts_with("swlan") || n.starts_with("rndis") {
        1
    } else {
        2
    }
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
    let ips = mis_ips();
    let Some(&ip) = ips.first() else {
        return Ok(Busqueda { mi_ip: None, encontrados: vec![] });
    };
    let cliente = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_millis(1500))
        .build()
        .map_err(|e| e.to_string())?;
    // Hasta 2 redes (p. ej. Wi-Fi y cable/zona Wi-Fi): unos 500 intentos a la vez, ~2 s.
    let tareas: Vec<_> = ips.iter().take(2).flat_map(|&i| candidatos(i)).map(|c| tokio::spawn(probar(c, cliente.clone()))).collect();
    let mut encontrados = vec![];
    for t in tareas {
        if let Ok(Some(p)) = t.await {
            if !encontrados.iter().any(|e: &PcEncontrado| e.base == p.base) {
                encontrados.push(p);
            }
        }
    }
    Ok(Busqueda { mi_ip: Some(ip.to_string()), encontrados })
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn wifi_antes_que_datos_moviles() {
        assert!(rango("wlan0") < rango("eth0"));
        assert_eq!(rango("rmnet_data0"), 9);
        assert_eq!(rango("ccmni1"), 9);
        assert_eq!(rango("tun0"), 9);
    }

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
