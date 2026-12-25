//! Listas de trucos ya hechos por la comunidad. REX no las trae dentro: las baja de su sitio cuando la persona las pide.
//! Aquí solo se leen y se escoge lo del juego. Firmado: CAZU
use crate::{memoria, programa::renglones, vivo::{leer_codigo, Consola}};
use serde::Serialize;

#[derive(Serialize, Debug, PartialEq, Clone, Default)]
pub struct Hecho { pub nombre: String, pub grupo: String, pub nota: String, pub codigo: String, pub fps: bool,
    /// Hasta qué número acepta, si el código trae «??» para que la persona ponga el suyo (goles, dinero…).
    pub pide: u32 }

/// Serie de PS1 → archivo de la lista de libretro (sale de su catálogo Redump).
const PS1: &str = include_str!("listas_ps1.txt");

fn llave(t: &str) -> String { t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }

pub fn archivos_ps1(serie: &str) -> Vec<&'static str> {
    let s = llave(serie);
    if s.is_empty() { return vec![] }
    PS1.lines().filter_map(|l| l.split_once('|')).filter(|(x, _)| llave(x) == s).map(|(_, a)| a).collect()
}

fn sumar(r: &mut Vec<Hecho>, c: Consola, h: Hecho) {
    let prueba = h.codigo.replace('?', "0");
    let bien = match c { Consola::Ps1 => memoria::leer_codigo(&prueba).is_ok(), Consola::Ps3 => leer_codigo(c, &prueba).is_ok(), _ => renglones(c, &prueba).is_ok() };
    // Solo si el hueco está en el valor (la última parte), no en la dirección.
    let huecos = h.codigo.lines().filter_map(|l| l.rsplit(' ').next()).map(|v| v.matches('?').count()).max().unwrap_or(0);
    if h.codigo.lines().any(|l| l.rsplit_once(' ').is_some_and(|x| x.0.contains('?'))) { return }
    let pide = if huecos == 0 { 0 } else { (1u64 << (4 * huecos.min(8))).wrapping_sub(1) as u32 };
    if bien && !h.nombre.is_empty() && !r.iter().any(|x| x.codigo == h.codigo) {
        let t = llave(&h.nombre);
        // Dos con el mismo nombre se pisarían al encenderlos.
        let veces = r.iter().filter(|x| x.nombre == h.nombre || x.nombre.strip_prefix(h.nombre.as_str()).is_some_and(|x| x.starts_with(" ("))).count();
        let nombre = if veces > 0 { format!("{} ({})", h.nombre, veces + 1) } else { h.nombre.clone() };
        r.push(Hecho { nombre, fps: t.contains("60fps") || t.contains("fps60"), pide, ..h })
    }
}

/// .cht de RetroArch (PS1).
pub fn cht(t: &str) -> Vec<Hecho> {
    let (mut r, mut nombre) = (vec![], String::new());
    for l in t.lines() {
        let Some((k, v)) = l.split_once('=') else { continue };
        let v = v.trim().trim_matches('"');
        if k.trim().ends_with("_desc") { nombre = v.trim().to_string() }
        if k.trim().ends_with("_code") {
            let p: Vec<&str> = v.split(|c: char| !c.is_ascii_hexdigit() && c != '?').filter(|x| !x.is_empty()).collect();
            let codigo = p.chunks(2).map(|x| x.join(" ")).collect::<Vec<_>>().join("\n");
            sumar(&mut r, Consola::Ps1, Hecho { nombre: nombre.clone(), codigo, ..Default::default() });
        }
    }
    r
}

/// cheat.db de CWCheat (PSP): los del juego `serie` («ULUS10537»).
pub fn cwcheat(t: &str, serie: &str) -> Vec<Hecho> {
    let serie = llave(serie);
    let (mut r, mut mio, mut h) = (vec![], false, Hecho::default());
    let mut grupo = String::new();
    let mut cerrar = |h: &mut Hecho, grupo: &mut String| {
        let h = std::mem::take(h);
        let vacio = h.codigo.split_whitespace().all(|x| x == "_L" || x.trim_start_matches("0x").chars().all(|c| c == '0'));
        if !vacio { return sumar(&mut r, Consola::Psp, Hecho { grupo: grupo.clone(), ..h }) }
        // Sin código de verdad: es un título («____[>>>FPS Cheats<<<]____») o la explicación del de arriba («↑[#…]»).
        let limpio = h.nombre.trim_matches(|c: char| !c.is_alphanumeric() && c != '%').to_string();
        if h.nombre.starts_with('↑') { if let Some(u) = r.last_mut() { u.nota = limpio } } else if h.nombre.contains(">>>") || h.nombre.contains("___") { *grupo = limpio }
    };
    for l in t.lines().map(str::trim) {
        if let Some(s) = l.strip_prefix("_S") {
            if mio { cerrar(&mut h, &mut grupo) }
            mio = llave(s) == serie && !serie.is_empty();
            h = Hecho::default();
        } else if mio && l.starts_with("_C") {
            cerrar(&mut h, &mut grupo);
            h.nombre = l.get(3..).unwrap_or("").trim().to_string();
        } else if mio && l.starts_with("_L") { h.codigo += l; h.codigo.push('\n') }
    }
    if mio { cerrar(&mut h, &mut grupo) }
    r
}

/// .pnach de PCSX2 (PS2): una sección por parche.
pub fn pnach(t: &str) -> Vec<Hecho> {
    let (mut r, mut h) = (vec![], Hecho::default());
    for l in t.lines().map(str::trim).chain(["[]"]) {
        if l.starts_with('[') {
            let h = std::mem::take(&mut h);
            if !h.codigo.is_empty() { sumar(&mut r, Consola::Ps2, h) }
        }
        if let Some(n) = l.strip_prefix('[') { h.nombre = n.trim_end_matches(']').to_string() }
        else if let Some(n) = l.strip_prefix("description=") { h.nota = n.to_string() }
        else if l.starts_with("patch=") { h.codigo += l.split("//").next().unwrap_or("").trim(); h.codigo.push('\n') }
    }
    r
}

fn sin_parentesis(t: &str) -> String {
    let mut dentro = 0i32;
    t.chars().filter(|c| { if "([".contains(*c) { dentro += 1 } let si = dentro <= 0; if ")]".contains(*c) { dentro -= 1 } si }).collect()
}

/// CheatDatabase.txt de Cheat Device (PS2): se busca por el nombre del juego.
pub fn cheat_device(t: &str, titulo: &str) -> Vec<Hecho> {
    // Dentro de REX el título es el nombre del archivo: «Dragon Ball Z - Budokai 3 (USA) [!]».
    let busca = llave(&sin_parentesis(titulo));
    let (mut r, mut mio, mut h, mut version) = (vec![], false, Hecho::default(), String::new());
    let es_codigo = |l: &str| l.len() == 17 && l.as_bytes()[8] == b' ' && l.bytes().enumerate().all(|(i, c)| i == 8 || c.is_ascii_hexdigit());
    for l in t.lines().map(str::trim) {
        if l.starts_with('"') {
            let h = std::mem::take(&mut h);
            if mio && !h.codigo.is_empty() { sumar(&mut r, Consola::Ps2, h) }
            mio = !busca.is_empty() && llave(&sin_parentesis(l)) == busca;
            // «(Version 1.0)»: los códigos cambian de una versión a otra, así que se dice cuál es.
            version = l.split_once('(').and_then(|x| x.1.split_once(')')).map(|x| x.0.replace("Version", "Versión")).unwrap_or_default();
        } else if mio && es_codigo(l) { h.codigo += l; h.codigo.push('\n') }
        else if mio && !l.is_empty() {
            let h = std::mem::replace(&mut h, Hecho { nombre: l.to_string(), grupo: version.clone(), ..Default::default() });
            if !h.codigo.is_empty() { sumar(&mut r, Consola::Ps2, h) }
        }
    }
    if !h.codigo.is_empty() { sumar(&mut r, Consola::Ps2, h) }
    r
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn cada_lista() {
        let l = cht("cheat0_desc = \"Score\"\ncheat0_code = \"8004F7B4+0000+8004F7B6+0001\"\ncheat1_desc = \"X\"\ncheat1_code = \"C2000000+0000\"\ncheat2_desc = \"Goles\"\ncheat2_code = \"80034D40+00??\"");
        assert_eq!((l.len(), l[0].codigo.as_str(), l[0].pide, l[1].pide), (2, "8004F7B4 0000\n8004F7B6 0001", 0, 255));
        let l = cwcheat("_S ULUS-10537\n_G DBZ\n_C0 ____[>>>FPS Cheats<<<]____\n_L 0x00000000 0x00000000\n_C0 60 FPS\n_L 0x202B7EC8 0x34040001\n_C0 ↑[#Force 60 FPS]\n_L 0x00000000 0x00000000\n_S ULUS-1\n_C0 Otro\n_L 0x20000000 0x1", "ULUS10537");
        assert_eq!(l, vec![Hecho { nombre: "60 FPS".into(), grupo: "FPS Cheats".into(), nota: "Force 60 FPS".into(), codigo: "_L 0x202B7EC8 0x34040001\n".into(), fps: true, pide: 0 }]);
        let l = pnach("gametitle=SSX\n\n[Widescreen 16:9]\ngsaspectratio=16:9\npatch=1,EE,005ADF80,word,2\n\n[50/60 FPS]\ndescription=Rápido\npatch=1,EE,0031338C,word,26310002 //26310001");
        assert_eq!((l.len(), l[1].fps, l[1].nota.as_str()), (2, true, "Rápido"));
        let l = cheat_device("\"FIFA 1\"\nA\n20000000 00000001\n\"FIFA Soccer 2005\"\nEnable Code (Must Be On)\n9034539C 0C04EC72\nPoints\n20100000 0000270F\n\"Z\"\nB\n20000000 00000002", "FIFA: Soccer 2005 (USA) [v1.0]");
        assert_eq!((l.len(), l[0].nombre.as_str()), (1, "Points"));
        let l = cheat_device("\"Jak (Version 1.0)\"\nA\n20100000 00000001\n\"Jak (Version 2.0)\"\nA\n20100000 00000002\n\"Z\"\nB\n20000000 00000002", "Jak (USA)");
        assert_eq!((l.len(), l[1].grupo.as_str(), l[1].codigo.as_str()), (2, "Versión 2.0", "20100000 00000002\n"));
        assert!(!archivos_ps1("SLUS-00594").is_empty() && archivos_ps1("").is_empty());
    }
    /// Con las listas reales, si están: REX_LISTAS=/tmp/db cargo test listas_reales -- --nocapture
    #[test]
    fn listas_reales() {
        let Ok(d) = std::env::var("REX_LISTAS") else { return };
        let lee = |p: &str| String::from_utf8_lossy(&std::fs::read(format!("{d}/{p}")).unwrap()).into_owned();
        let db = lee("cw/cheat.db");
        for s in ["ULUS-10537", "ULES-01578", "ULES-01454"] { let l = cwcheat(&db, s); println!("{s}: {} {:?}", l.len(), l.iter().take(4).map(|h| &h.nombre).collect::<Vec<_>>()) }
        let db = lee("cd2/CheatDatabase.txt");
        for s in ["FIFA Soccer 2005", "Grand Theft Auto: San Andreas", "Dragon Ball Z: Budokai 3"] { println!("{s}: {}", cheat_device(&db, s).len()) }
    }
}
