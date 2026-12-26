//! Jugar con amigos: cómo se encuentran dos celulares en el mismo wifi, sin internet ni cuentas. El que invita contesta
//! mientras tiene el juego abierto; el que busca le pregunta a cada dirección de su red (así no hace falta el permiso de
//! Android para los mensajes a todos). Solo se dice el nombre del juego. Firmado: CAZU
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::{atomic::{AtomicBool, Ordering::SeqCst}, Arc};
use std::time::{Duration, Instant};

const PUERTO: u16 = 28020;
const PREGUNTA: &[u8] = b"REX-AMIGOS-1?";
const RESPUESTA: &[u8] = b"REX-AMIGOS-1!";

pub fn de_casa(ip: Ipv4Addr) -> bool { ip.is_private() || ip.is_link_local() }

/// Las direcciones de este celular en redes de casa; primero la del wifi o la zona wifi que él mismo comparte.
#[cfg(unix)]
pub fn mis_ip() -> Vec<Ipv4Addr> {
    let mut l: Vec<(u8, Ipv4Addr)> = vec![];
    unsafe {
        let mut p = std::ptr::null_mut();
        if libc::getifaddrs(&mut p) != 0 { return vec![] }
        let mut i = p;
        while let Some(x) = i.as_ref() {
            if x.ifa_addr.as_ref().is_some_and(|a| a.sa_family as i32 == libc::AF_INET) && x.ifa_flags as i32 & libc::IFF_UP != 0 {
                let ip = Ipv4Addr::from(u32::from_be((*(x.ifa_addr as *const libc::sockaddr_in)).sin_addr.s_addr));
                let n = std::ffi::CStr::from_ptr(x.ifa_name).to_string_lossy();
                // Los datos móviles y las VPN no llegan al otro celular.
                let peso = if ["wlan", "swlan", "ap", "softap"].iter().any(|y| n.starts_with(y)) { 0 } else if ["rmnet", "ccmni", "tun", "ppp", "dummy", "v4-"].iter().any(|y| n.starts_with(y)) { 9 } else { 1 };
                if de_casa(ip) && peso < 9 { l.push((peso, ip)); }
            }
            i = x.ifa_next;
        }
        libc::freeifaddrs(p);
    }
    l.sort();
    l.into_iter().map(|x| x.1).collect()
}
#[cfg(not(unix))]
pub fn mis_ip() -> Vec<Ipv4Addr> { vec![] }

/// Contesta a quien busque mientras viva.
pub struct Invito { fin: Arc<AtomicBool>, hilo: Option<std::thread::JoinHandle<()>> }
impl Invito {
    pub fn nuevo(ip: Ipv4Addr, juego: &str) -> std::io::Result<Self> {
        let s = UdpSocket::bind((ip, PUERTO))?;
        s.set_read_timeout(Some(Duration::from_millis(400)))?;
        let fin = Arc::new(AtomicBool::new(false));
        let (f, r) = (fin.clone(), [RESPUESTA, juego.chars().take(80).collect::<String>().as_bytes()].concat());
        let hilo = std::thread::spawn(move || {
            let mut b = [0u8; 64];
            while !f.load(SeqCst) {
                if let Ok((n, SocketAddr::V4(de))) = s.recv_from(&mut b) { if &b[..n] == PREGUNTA && de_casa(*de.ip()) { let _ = s.send_to(&r, de); } }
            }
        });
        Ok(Invito { fin, hilo: Some(hilo) })
    }
}
impl Drop for Invito { fn drop(&mut self) { self.fin.store(true, SeqCst); if let Some(h) = self.hilo.take() { let _ = h.join(); } } }

/// Quién está invitando ahora: (su dirección, el juego). Tarda lo que diga `espera`.
pub fn buscar(espera: Duration) -> Result<Vec<(Ipv4Addr, String)>, String> {
    let mias = mis_ip();
    if mias.is_empty() { return Err("Conéctate al mismo wifi que tu amigo, o a la zona wifi de su celular.".into()) }
    let mal = |e: std::io::Error| format!("No pude buscar en tu wifi: {e}");
    let s = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(mal)?;
    s.set_read_timeout(Some(Duration::from_millis(50))).map_err(mal)?;
    let (t, mut hallados, mut b) = (Instant::now(), vec![], [0u8; 512]);
    // Tres vueltas: el primer mensaje a un celular suele perderse mientras el wifi averigua dónde está.
    for vuelta in 0u32.. {
        if vuelta < 3 {
            for yo in &mias {
                let [a, c, d, _] = yo.octets();
                for x in 1..255 { let ip = Ipv4Addr::new(a, c, d, x); if ip != *yo { let _ = s.send_to(PREGUNTA, (ip, PUERTO)); } if x % 32 == 0 { std::thread::sleep(Duration::from_millis(4)); } }
            }
        }
        let hasta = (espera * (vuelta + 1) / 3).min(espera);
        while t.elapsed() < hasta {
            let Ok((n, SocketAddr::V4(de))) = s.recv_from(&mut b) else { continue };
            let Some(j) = b[..n].strip_prefix(RESPUESTA) else { continue };
            if de_casa(*de.ip()) && !mias.contains(de.ip()) && !hallados.iter().any(|(ip, _)| ip == de.ip()) { hallados.push((*de.ip(), String::from_utf8_lossy(j).chars().filter(|c| !c.is_control()).collect())); }
        }
        if vuelta >= 2 { break }
    }
    Ok(hallados)
}
