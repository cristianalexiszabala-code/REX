//! buscar: quién invita a jugar en esta red.
fn main() { println!("mías {:?}, invitan {:?}", rex_ps1::amigos::mis_ip(), rex_ps1::amigos::buscar(std::time::Duration::from_millis(1500))) }
