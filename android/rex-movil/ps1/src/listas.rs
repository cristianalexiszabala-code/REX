//! Listas de trucos ya hechos por la comunidad. REX no las trae dentro: las baja de su sitio cuando la persona las pide.
//! Aquí solo se leen y se escoge lo del juego. Firmado: CAZU
use crate::{memoria, programa::renglones, vivo::{leer_codigo, Consola}};
use serde::Serialize;

#[derive(Serialize, Debug, PartialEq, Clone, Default)]
pub struct Hecho { pub nombre: String, pub grupo: String, pub nota: String, pub codigo: String, pub fps: bool,
    /// Hasta qué número acepta, si el código trae «??» para que la persona ponga el suyo (goles, dinero…).
    pub pide: u32,
    /// Orden en «Toca y listo» (menor = antes). `MAESTRO`: código que otros necesitan; nunca se enseña solo.
    pub tema: u32,
    /// Distinto de 0: opciones que se contradicen («Scores 0 / 99»); las del mismo número van en una fila.
    pub opcion: u32,
    /// No vacío: hay varios juegos parecidos o varias versiones (uno por línea si sirve para varios) y la
    /// persona tiene que decir cuál es el suyo.
    pub juego: String,
    /// El «Master Code» que se enciende con este (vacío: ninguno; uno por línea si cambia con la versión).
    pub maestro: String }

pub const MAESTRO: u32 = 255;

fn tiene(t: &str, claves: &[&str]) -> bool {
    // «=ki» = la palabra entera; lo demás vale como trozo.
    claves.iter().any(|c| match c.strip_prefix('=') {
        Some(p) => t.split(|x: char| !x.is_alphanumeric()).any(|x| x == p),
        None => t.contains(c),
    })
}

const VIDA: &[&str] = &["health", "=hp", "=life", "energy", "vida", "invincib"];
const DINERO: &[&str] = &["money", "gold", "=cash", "zeni", "zeny", "zenny", "zenni", "d point", "d pts", "dpoint", "=gp", "credit", "points"];
const TIEMPO: &[&str] = &["time", "reloj"];
const KI: &[&str] = &["=ki", "=mp", "magic", "power", "stamina"];
const TODOS: &[&str] = &["unlock", "all char", "all team"];
const FUTBOL: &[&[&str]] = &[&["goal", "score"], &["master league", "liga master", "liga máster", "presupuesto", "funds", "money"], TIEMPO, &["ability", "habilidad", "character point"]];
const DRAGON: &[&[&str]] = &[VIDA, KI, &["zeni", "zeny", "zenny", "zenni", "d point", "d pts", "dpoint", "money"], &["all char"], &["capsule", "cápsula", "capsula"]];
const OTROS: &[&[&str]] = &[VIDA, DINERO, &["ammo", "bullet", "weapon"], TODOS, TIEMPO, KI];

/// ¿Escriben cosas distintas en el mismo sitio?
fn contradicen(a: &str, b: &str) -> bool {
    let sitios = |c: &str| c.lines().filter_map(|l| l.rsplit_once(' ').map(|x| (x.0.to_string(), x.1.to_string()))).collect::<Vec<_>>();
    let b = sitios(b);
    sitios(a).iter().any(|x| b.iter().any(|y| x.0 == y.0 && x.1 != y.1))
}

/// Del mismo juego o versión (vacío = de todos).
fn juntos(a: &Hecho, b: &Hecho) -> bool {
    a.juego.is_empty() || b.juego.is_empty() || a.juego.split('\n').any(|x| b.juego.split('\n').any(|y| x == y))
}

/// Pone a cada truco su orden, su «Master Code» y junta los que se contradicen. `juego` = el nombre, si
/// la lista lo dice.
fn temas(r: &mut [Hecho], juego: &str) {
    let j = juego.to_lowercase();
    let nombres: Vec<String> = r.iter().map(|h| h.nombre.to_lowercase()).collect();
    let futbol = tiene(&j, &["fifa", "=pes", "pro evolution", "winning eleven"]) || (j.is_empty() && nombres.iter().filter(|n| n.contains("goal")).count() > 1);
    let temas = if futbol { FUTBOL } else if tiene(&j, &["dragon ball", "dragonball", "=dbz"]) { DRAGON } else { OTROS };
    let mut maestros: Vec<usize> = (0..r.len()).filter(|&i| tiene(&nombres[i], &["master code", "must be on", "enable code"])).collect();
    // Los que se contradicen entre sí («Always Black / Blue (Must Be On…)») son opciones, no maestros.
    let opciones: Vec<usize> = maestros.iter().copied().filter(|&i| maestros.iter().any(|&k| k != i && juntos(&r[i], &r[k]) && contradicen(&r[i].codigo, &r[k].codigo))).collect();
    maestros.retain(|i| !opciones.contains(i));
    // Cada truco pide el maestro de su grupo; si no se sabe, el primero.
    for i in 0..r.len() {
        if maestros.contains(&i) { continue }
        // Uno por cada versión en la que sirve el truco: el «Must Be On» cambia de una a otra.
        let mut suyos: Vec<&str> = vec![];
        for v in r[i].juego.split('\n') {
            let vale = |k: usize| v.is_empty() || r[k].juego.is_empty() || r[k].juego.split('\n').any(|y| y == v);
            let k = maestros.iter().find(|&&k| vale(k) && !r[i].grupo.is_empty() && r[k].grupo == r[i].grupo).or_else(|| maestros.iter().find(|&&k| vale(k)));
            if let Some(&k) = k { if !suyos.contains(&r[k].nombre.as_str()) { suyos.push(&r[k].nombre) } }
        }
        let suyos = suyos.join("\n");
        r[i].maestro = suyos;
    }
    // Un maestro que nadie pide se enseña como los demás.
    maestros.retain(|&k| r.iter().any(|h| juntos(h, &r[k]) && h.maestro.split('\n').any(|m| m == r[k].nombre)));
    let mut vistos = std::collections::HashSet::new();
    for (i, (h, n)) in r.iter_mut().zip(&nombres).enumerate() {
        h.tema = if maestros.contains(&i) { MAESTRO }
            else if h.fps || tiene(n, &["camera", "[default]", "disable", "fps"]) { 200 }
            else if let Some(t) = temas.iter().position(|c| tiene(n, c)) {
                // Primero uno de cada tema; los repetidos, después.
                if vistos.insert((h.juego.clone(), t)) { t as u32 } else { 50 + t as u32 }
            } else { 90 };
    }
    let base = |n: &str| (n.ends_with(|c: char| c.is_ascii_digit()) && tiene(n, &["goal", "score"])).then(|| llave(n.trim_end_matches(|c: char| c.is_ascii_digit())));
    let bases: Vec<Option<String>> = nombres.iter().zip(r.iter()).map(|(n, h)| base(n).map(|b| format!("{b}/{}", h.juego))).collect();
    for (h, b) in r.iter_mut().zip(&bases) {
        let Some(b) = b else { continue };
        if bases.iter().flatten().filter(|x| *x == b).count() > 1 {
            h.opcion = b.bytes().fold(0x811c9dc5u32, |a, x| (a ^ x as u32).wrapping_mul(0x01000193)) | 1;
        }
    }
}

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
    temas(&mut r, "");
    r
}

/// cheat.db de CWCheat (PSP): los del juego `serie` («ULUS10537»).
pub fn cwcheat(t: &str, serie: &str) -> Vec<Hecho> {
    let serie = llave(serie);
    let (mut r, mut mio, mut h) = (vec![], false, Hecho::default());
    let mut grupo = String::new();
    let mut juego = String::new();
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
        } else if mio && l.starts_with("_G") {
            juego = l.get(3..).unwrap_or("").trim().to_string();
        } else if mio && l.starts_with("_C") {
            cerrar(&mut h, &mut grupo);
            h.nombre = l.get(3..).unwrap_or("").trim().to_string();
        } else if mio && l.starts_with("_L") { h.codigo += l; h.codigo.push('\n') }
    }
    if mio { cerrar(&mut h, &mut grupo) }
    temas(&mut r, &juego);
    r
}

/// .pnach de PCSX2 (PS2): una sección por parche.
pub fn pnach(t: &str) -> Vec<Hecho> {
    let (mut r, mut h) = (vec![], Hecho::default());
    let juego = t.lines().find_map(|l| l.trim().strip_prefix("gametitle=")).unwrap_or("").to_string();
    for l in t.lines().map(str::trim).chain(["[]"]) {
        if l.starts_with('[') {
            let h = std::mem::take(&mut h);
            if !h.codigo.is_empty() { sumar(&mut r, Consola::Ps2, h) }
        }
        if let Some(n) = l.strip_prefix('[') { h.nombre = n.trim_end_matches(']').to_string() }
        else if let Some(n) = l.strip_prefix("description=") { h.nota = n.to_string() }
        else if l.starts_with("patch=") { h.codigo += l.split("//").next().unwrap_or("").trim(); h.codigo.push('\n') }
    }
    temas(&mut r, &juego);
    r
}

fn sin_parentesis(t: &str) -> String {
    let mut dentro = 0i32;
    t.chars().filter(|c| { if "([".contains(*c) { dentro += 1 } let si = dentro <= 0; if ")]".contains(*c) { dentro -= 1 } si }).collect()
}

/// Las palabras de un nombre, sin importar el orden: «dragonball» junto y, en FIFA, «06» = «2006».
fn palabras(t: &str) -> Vec<String> {
    let t = sin_parentesis(t).to_lowercase().replace("dragon ball", "dragonball");
    let mut p: Vec<String> = t.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).map(String::from).collect();
    if p.iter().any(|x| x == "fifa") {
        for x in p.iter_mut() {
            if x.len() == 2 && x.bytes().all(|c| c.is_ascii_digit()) { *x = format!("{}{x}", if x.as_str() >= "90" { "19" } else { "20" }) }
        }
    }
    p.sort();
    p
}

/// CheatDatabase.txt de Cheat Device (PS2): se busca por el nombre del juego. Si está escrito de otra
/// forma se comparan las palabras; si hay varios parecidos no se adivina: cada uno sale con su `juego`.
pub fn cheat_device(t: &str, titulo: &str) -> Vec<Hecho> {
    // Dentro de REX el título es el nombre del archivo: «Dragon Ball Z - Budokai 3 (USA) [!]».
    let busca = llave(&sin_parentesis(titulo));
    if busca.is_empty() { return vec![] }
    let mut r = del_juego(t, |l| llave(&sin_parentesis(l)) == busca);
    if !r.is_empty() { temas(&mut r, titulo); return r }
    let quiero = palabras(titulo);
    let mut parecidos: Vec<(String, String)> = vec![];
    for l in t.lines().map(str::trim).filter(|l| l.starts_with('"')) {
        let k = llave(&sin_parentesis(l));
        if palabras(l) == quiero && !parecidos.iter().any(|x| x.0 == k) {
            parecidos.push((k, sin_parentesis(l.trim_matches('"')).trim().to_string()));
        }
    }
    let varios = parecidos.len() > 1;
    for (k, nombre) in parecidos {
        let mut suyos = del_juego(t, |l| llave(&sin_parentesis(l)) == k);
        temas(&mut suyos, &nombre);
        if varios {
            for h in suyos.iter_mut() {
                h.juego = if h.juego.is_empty() { nombre.clone() } else { h.juego.split('\n').map(|v| format!("{nombre} · {v}")).collect::<Vec<_>>().join("\n") };
            }
        }
        r.extend(suyos);
    }
    r
}

fn del_juego(t: &str, es: impl Fn(&str) -> bool) -> Vec<Hecho> {
    let (mut r, mut mio, mut h, mut version) = (vec![], false, Hecho::default(), String::new());
    let mut versiones = std::collections::BTreeSet::new();
    let es_codigo = |l: &str| l.len() == 17 && l.as_bytes()[8] == b' ' && l.bytes().enumerate().all(|(i, c)| i == 8 || c.is_ascii_hexdigit());
    let poner = |r: &mut Vec<Hecho>, h: Hecho| {
        let (codigo, v) = (h.codigo.clone(), h.juego.clone());
        let antes = r.len();
        sumar(r, Consola::Ps2, h);
        // El mismo código en otra versión sale una vez, y sirve para las dos.
        if r.len() == antes {
            if let Some(x) = r.iter_mut().find(|x| x.codigo == codigo && !x.juego.split('\n').any(|y| y == v)) {
                x.juego = format!("{}\n{v}", x.juego);
            }
        }
    };
    for l in t.lines().map(str::trim) {
        if l.starts_with('"') {
            let h = std::mem::take(&mut h);
            if mio && !h.codigo.is_empty() { poner(&mut r, h) }
            mio = es(l);
            // «(Version 1.0)»: los códigos cambian de una versión a otra, así que se dice cuál es.
            version = l.split_once('(').and_then(|x| x.1.split_once(')')).map(|x| x.0.replace("Version", "Versión")).unwrap_or_default();
            if mio { versiones.insert(version.clone()); }
        } else if mio && es_codigo(l) { h.codigo += l; h.codigo.push('\n') }
        else if mio && !l.is_empty() {
            let juego = if version.is_empty() { "Sin número de versión".into() } else { version.clone() };
            let h = std::mem::replace(&mut h, Hecho { nombre: l.to_string(), grupo: version.clone(), juego, ..Default::default() });
            if !h.codigo.is_empty() { poner(&mut r, h) }
        }
    }
    if !h.codigo.is_empty() { poner(&mut r, h) }
    // Con una sola versión no hay nada que preguntar.
    if versiones.len() < 2 { for x in r.iter_mut() { x.juego.clear() } }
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
        assert_eq!(l, vec![Hecho { nombre: "60 FPS".into(), grupo: "FPS Cheats".into(), nota: "Force 60 FPS".into(), codigo: "_L 0x202B7EC8 0x34040001\n".into(), fps: true, tema: 200, ..Default::default() }]);
        let l = pnach("gametitle=SSX\n\n[Widescreen 16:9]\ngsaspectratio=16:9\npatch=1,EE,005ADF80,word,2\n\n[50/60 FPS]\ndescription=Rápido\npatch=1,EE,0031338C,word,26310002 //26310001");
        assert_eq!((l.len(), l[1].fps, l[1].nota.as_str()), (2, true, "Rápido"));
        let l = cheat_device("\"FIFA 1\"\nA\n20000000 00000001\n\"FIFA Soccer 2005\"\nEnable Code (Must Be On)\n9034539C 0C04EC72\nPoints\n20100000 0000270F\n\"Z\"\nB\n20000000 00000002", "FIFA: Soccer 2005 (USA) [v1.0]");
        assert_eq!((l.len(), l[0].nombre.as_str()), (1, "Points"));
        let l = cheat_device("\"Jak (Version 1.0)\"\nA\n20100000 00000001\n\"Jak (Version 2.0)\"\nA\n20100000 00000002\n\"Z\"\nB\n20000000 00000002", "Jak (USA)");
        assert_eq!((l.len(), l[1].grupo.as_str(), l[1].codigo.as_str()), (2, "Versión 2.0", "20100000 00000002\n"));
        assert_eq!((l[0].juego.as_str(), l[1].juego.as_str()), ("Versión 1.0", "Versión 2.0"));
        assert!(!archivos_ps1("SLUS-00594").is_empty() && archivos_ps1("").is_empty());
    }
    #[test]
    fn orden_opciones_y_parecidos() {
        let db = "_S ULES-1\n_G FIFA 12\n_C0 (@) Master Code [Must Be On]\n_L 0x20000010 0x1\n_C0 Camera Zoom\n_L 0x20000020 0x1\n_C0 Unlimited Money\n_L 0x20000030 0x1\n_C0 Home Team Scores 0\n_L 0x20000040 0x0\n_C0 Home Team Scores 99\n_L 0x20000040 0x63";
        let l = cwcheat(db, "ULES-1");
        let t: Vec<u32> = l.iter().map(|h| h.tema).collect();
        assert_eq!(t, [MAESTRO, 200, 1, 0, 50]);
        assert!(l[3].opcion != 0 && l[3].opcion == l[4].opcion && l[2].opcion == 0);
        let cd = "\"FIFA Soccer 2006\"\nPoints\n20100000 00000001\n\"Winning Eleven 9-World Soccer\"\nA\n20100000 00000002\n\"DragonBall Z - Budokai 2\"\nB\n20100000 00000003\n\"Dragon Ball Z: Budokai 3\"\nC\n20100000 00000004\n\"Uno Dos\"\nD\n20100000 00000005\n\"Dos Uno\"\nE\n20100000 00000006";
        let nombres = |t: &str| cheat_device(cd, t).iter().map(|h| (h.nombre.clone(), h.juego.clone())).collect::<Vec<_>>();
        assert_eq!(nombres("FIFA Soccer 06 (USA)"), [("Points".into(), String::new())]);
        assert_eq!(nombres("World Soccer Winning Eleven 9"), [("A".into(), String::new())]);
        assert_eq!(nombres("Dragonball Z Budokai 3"), [("C".into(), String::new())]);
        // Dos parecidos: salen los dos con su nombre, para que la persona escoja.
        assert_eq!(nombres("Uno, el Dos"), []);
        assert_eq!(nombres("Dos: Uno!"), [("E".into(), String::new())]);
        let cd2 = cd.replace("\"Uno Dos\"", "\"Tres Uno Dos\"").replace("\"Dos Uno\"", "\"Dos Uno Tres\"");
        let l = cheat_device(&cd2, "Uno Dos Tres");
        assert_eq!(l.iter().map(|h| h.juego.as_str()).collect::<Vec<_>>(), ["Tres Uno Dos", "Dos Uno Tres"]);
    }
    #[test]
    fn maestro_de_cada_version() {
        let db = "\"X (Version 1.0)\"\nMust Be On\n20100000 00000001\nMoney\n20200000 00000009\n\"X (Version 1.1)\"\nMust Be On\n20100004 00000001\nMoney\n20200000 00000009";
        let l = cheat_device(db, "X");
        let dinero = l.iter().find(|h| h.nombre == "Money").unwrap();
        assert_eq!(dinero.maestro.lines().count(), 2, "{l:?}");
        assert!(l.iter().filter(|h| h.tema == MAESTRO).count() == 2);
    }

    #[test]
    fn varios_maestros() {
        // Colores que se contradicen: son opciones, ninguno se enciende solo.
        let db = "_S UCES-1\n_C0 Always Black (Must Be On When Game Starts)\n_L 0x2032CBE0 0x1\n_C0 Always Blue (Must Be On When Game Starts)\n_L 0x2032CBE0 0x2\n_C0 Money\n_L 0x20000030 0x1";
        let l = cwcheat(db, "UCES-1");
        assert!(l.iter().all(|h| h.tema != MAESTRO && h.maestro.is_empty()));
        // Dos maestros que no chocan: el de su grupo, y el otro (que nadie pide) se enseña.
        let db = "_S ULUS-1\n_C0 Master Code\n_L 0x20000010 0x1\n_C0 Master Code 2\n_L 0x20000014 0x1\n_C0 Money\n_L 0x20000030 0x1";
        let l = cwcheat(db, "ULUS-1");
        assert_eq!((l[0].tema, l[2].maestro.as_str()), (MAESTRO, "Master Code"));
        assert!(l[1].tema != MAESTRO);
    }
    /// Con las listas reales, si están: REX_LISTAS=/tmp/db cargo test listas_reales -- --nocapture
    #[test]
    fn listas_reales() {
        let Ok(d) = std::env::var("REX_LISTAS") else { return };
        let lee = |p: &str| String::from_utf8_lossy(&std::fs::read(format!("{d}/{p}")).unwrap()).into_owned();
        let db = lee("cw/cheat.db");
        // Lo mismo que pinta «Toca y listo»: por `tema`, una fila por grupo de opciones, seis filas.
        let seis = |mut l: Vec<Hecho>| {
            l.retain(|h| h.pide == 0 && !h.fps && h.tema != MAESTRO);
            l.sort_by_key(|h| h.tema);
            let mut g = vec![];
            l.retain(|h| h.opcion == 0 || (!g.contains(&h.opcion) && { g.push(h.opcion); true }));
            l.iter().take(6).map(|h| if h.opcion == 0 { h.nombre.clone() } else { format!("{} [opciones]", h.nombre) }).collect::<Vec<_>>()
        };
        for s in ["ULES-01541", "ULES-01542", "ULES-01543", "ULES-01596", "ULUS-10537", "ULUS-10234", "ULES-01578", "ULES-01454"] { let l = cwcheat(&db, s); println!("{s}: {} {:#?}", l.len(), seis(l)) }
        let db = lee("cd2/CheatDatabase.txt");
        // Varias versiones: cada truco dice de cuál es.
        let l = cheat_device(&db, "Grand Theft Auto: Vice City (USA)");
        let v: std::collections::BTreeSet<&str> = l.iter().flat_map(|h| h.juego.split('\n')).collect();
        assert!(v.contains("Versión 1.0") && v.contains("Versión 1.1") && !v.contains(""), "{v:?}");
        println!("Vice City: {} {v:?}", l.len());
        for s in ["UCES-01059", "ULUS-10582"] {
            let l = cwcheat(&lee("cw/cheat.db"), s);
            let m: Vec<&str> = l.iter().filter(|h| h.tema == MAESTRO).map(|h| h.nombre.as_str()).collect();
            println!("{s}: {} maestros {m:?}", l.len());
            assert!(m.len() < 2);
        }
        for s in ["FIFA Soccer 2005", "Grand Theft Auto: San Andreas", "Dragon Ball Z: Budokai 3"] { println!("{s}: {}", cheat_device(&db, s).len()) }
    }
}
