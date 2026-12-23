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

/// Qué contesta un puerto del PC: "abierto", "cerrado" (el PC está encendido, pero ese programa no)
/// o "mudo" (nadie contesta: apagado, otra red o el Firewall).
async fn puerto(ip: IpAddr, p: u16) -> &'static str {
    match tokio::time::timeout(Duration::from_millis(2500), tokio::net::TcpStream::connect(SocketAddr::new(ip, p))).await {
        Ok(Ok(_)) => "abierto",
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::ConnectionRefused => "cerrado",
        _ => "mudo",
    }
}

#[derive(Serialize)]
pub struct Camino {
    mi_ip: Option<String>,
    /// El teléfono y el PC están en la misma red de casa (mismos tres primeros números).
    misma_red: bool,
    rex: &'static str,
    /// Sunshine (47989), el que manda la imagen.
    sunshine: &'static str,
}

/// Mira el camino hasta el PC, puerto por puerto (para «Comprobar y arreglar»).
#[tauri::command]
pub async fn camino_al_pc(host: String) -> Result<Camino, String> {
    let ip: IpAddr = host.parse().map_err(|_| "Esa dirección no es una IP".to_string())?;
    let mias = mis_ips();
    let misma_red = match ip {
        IpAddr::V4(v) => v.is_loopback() || mias.iter().any(|m| m.octets()[..3] == v.octets()[..3]),
        _ => true,
    };
    let (rex, sunshine) = tokio::join!(puerto(ip, PUERTO), puerto(ip, 47989));
    Ok(Camino { mi_ip: mias.first().map(|i| i.to_string()), misma_red, rex, sunshine })
}

fn paquete_magico(mac: &str) -> Option<Vec<u8>> {
    let m: Vec<u8> = mac.split(['-', ':']).map(|x| u8::from_str_radix(x, 16)).collect::<Result<_, _>>().ok()?;
    (m.len() == 6).then(|| [vec![0xff; 6], m.repeat(16)].concat())
}

/// Despierta el PC dormido (Wake-on-LAN). No hay respuesta: solo se sabe si el PC aparece después.
#[tauri::command]
pub fn despertar_pc(mac: String) -> Result<(), String> {
    let p = paquete_magico(&mac).ok_or("No sé la dirección del PC todavía. Conéctalo una vez encendido.")?;
    let s = UdpSocket::bind("0.0.0.0:0").and_then(|s| s.set_broadcast(true).map(|_| s)).map_err(|e| e.to_string())?;
    let mut destinos = vec![Ipv4Addr::BROADCAST];
    destinos.extend(mis_ips().iter().map(|i| Ipv4Addr::new(i.octets()[0], i.octets()[1], i.octets()[2], 255)));
    // Unos equipos escuchan en el 9 y otros en el 7.
    let n = destinos.iter().flat_map(|d| [(*d, 9u16), (*d, 7)]).filter(|d| s.send_to(&p, d).is_ok()).count();
    (n > 0).then_some(()).ok_or("El teléfono no está en un Wi-Fi.".into())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn paquete_para_despertar() {
        let p = paquete_magico("0A-1b-2C-3D-4E-5F").unwrap();
        assert_eq!((p.len(), p[0], p[6], p[101]), (102, 0xff, 0x0a, 0x5f));
        assert!(paquete_magico("").is_none() && paquete_magico("zz-1b-2C-3D-4E-5F").is_none());
    }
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
