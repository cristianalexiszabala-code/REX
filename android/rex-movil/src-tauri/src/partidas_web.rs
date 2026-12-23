//! Partidas de los motores que guardan dentro del navegador (EasyRPG, mkxp-z, Ren'Py Web):
//! dónde las deja cada uno en IndexedDB y cómo llegan a la carpeta del juego (rex-partidas.js).
//! Firmado: CAZU

use crate::intercambio as inter;
use base64::Engine;
use serde_json::{json, Value};
use std::fs;
use std::io::Read;
use std::path::Path;

/// { bd: base de datos, sub: carpeta dentro (null = aún no se sabe), patron: nombre de partida, pre: carpeta en el juego }
pub fn idb(motor: &str, id: &str, web: &Path) -> Option<Value> {
    if crate::rgss::es_rgss(motor) {
        // mkxp-z no usa base de datos: solo la carpeta (rex-partidas.js, entrarFS).
        return Some(json!({ "sub": format!("/mkxp-z/Saves/{}", carpeta_mkxp(&if web.join("mkxp.json").is_file() { titulo_ini(web) } else { crate::rgss::TITULO.into() })) }));
    }
    if motor == crate::kirikiri::MOTOR || motor == crate::alicesoft::MOTOR {
        // Kirikiri guarda en <juego>/savedata y AliceSoft en <juego>/SaveData, igual que en el PC (rex-partidas.js, entrarFS/vigilarFS).
        return Some(json!({ "sub": "" }));
    }
    let (bd, sub, patron) = match motor {
        "rpgmaker-2k" => (format!("/easyrpg/{id}/Save"), Some(String::new()), r"^save\d\d\.lsd$"),
        "renpy" => ("/home/web_user/.renpy".into(), carpeta_renpy(web).map(|c| format!("/{c}")), r"\.save$"),
        _ => return None,
    };
    Some(json!({ "bd": bd, "sub": sub, "patron": patron, "pre": inter::carpeta_partidas(motor)? }))
}

pub fn datos(id: &str, motor: &str, web: &Path) -> Value {
    json!({ "id": id, "motor": motor, "idb": idb(motor, id, web) })
}

/// Título de Game.ini (Shift-JIS, GBK o UTF-8, como lo lee mkxp-z).
fn titulo_ini(web: &Path) -> String {
    let Some(p) = fs::read_dir(web).ok().and_then(|d| d.flatten().find(|e| e.file_name().eq_ignore_ascii_case("game.ini"))) else { return String::new() };
    let b = fs::read(p.path()).unwrap_or_default();
    let t = match std::str::from_utf8(&b) {
        Ok(t) => t.to_string(),
        Err(_) => {
            let (t, _, malo) = encoding_rs::SHIFT_JIS.decode(&b);
            if malo { encoding_rs::WINDOWS_1252.decode(&b).0.into_owned() } else { t.into_owned() }
        }
    };
    t.trim_start_matches('\u{feff}').lines().find_map(|l| l.split_once('=').filter(|(k, _)| k.trim().eq_ignore_ascii_case("title")).map(|(_, v)| v.trim().to_string())).unwrap_or_default()
}

/// mkxp-z (libretro) nombra la carpeta con el título: cambia los signos prohibidos y lo pasa a Punycode.
fn carpeta_mkxp(titulo: &str) -> String {
    let t = if titulo.is_empty() { "Game" } else { titulo };
    let limpio: Vec<char> = t
        .chars()
        .map(|c| match c {
            c if (c as u32) < 32 || "/\\*?|".contains(c) => '_',
            '"' => '\'',
            ':' => ';',
            '<' => '(',
            '>' => ')',
            c => c,
        })
        .collect();
    punycode(&limpio)
}

/// Punycode (RFC 3492) sin el «xn--».
fn punycode(e: &[char]) -> String {
    let mut s: String = e.iter().filter(|c| c.is_ascii()).collect();
    let b = s.len() as u32;
    if b > 0 {
        s.push('-');
    }
    let (mut n, mut delta, mut sesgo, mut h) = (128u32, 0u32, 72u32, b);
    let digito = |d: u32| (if d < 26 { b'a' + d as u8 } else { b'0' + (d - 26) as u8 }) as char;
    while (h as usize) < e.len() {
        let m = e.iter().map(|&c| c as u32).filter(|&c| c >= n).min().unwrap_or(n);
        delta = delta.wrapping_add((m - n).wrapping_mul(h + 1));
        n = m;
        for &c in e {
            let c = c as u32;
            if c < n {
                delta += 1;
            }
            if c == n {
                let (mut q, mut k) = (delta, 36);
                loop {
                    let t = if k <= sesgo { 1 } else { (k - sesgo).min(26) };
                    if q < t {
                        break;
                    }
                    s.push(digito(t + (q - t) % (36 - t)));
                    q = (q - t) / (36 - t);
                    k += 36;
                }
                s.push(digito(q));
                let mut d = if h == b { delta / 700 } else { delta / 2 };
                d += d / (h + 1);
                let mut k = 0;
                while d > 455 {
                    d /= 35;
                    k += 36;
                }
                sesgo = k + 36 * d / (d + 38);
                delta = 0;
                h += 1;
            }
        }
        delta += 1;
        n += 1;
    }
    s
}

/// config.save_directory de Ren'Py («MiJuego-1412345678»): en options.rpy o dentro de options.rpyc.
fn carpeta_renpy(web: &Path) -> Option<String> {
    let buscar = |t: &str| -> Option<String> {
        static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"["']([^"'/\\\x00-\x1f]{1,80}-\d{6,12})["']"#).unwrap());
        let i = t.find("save_directory")?;
        RE.captures(&t[i..]).or_else(|| RE.captures(t)).map(|c| c[1].to_string())
    };
    let g = web.join("game");
    if let Some(x) = fs::read_to_string(g.join("options.rpy")).ok().and_then(|t| buscar(&t)) {
        return Some(x);
    }
    let b = fs::read(g.join("options.rpyc")).ok()?;
    // «RENPY RPC2» y luego casillas (número, inicio, largo) con zlib; los juegos viejos son zlib directo.
    let mut trozos = vec![];
    if b.starts_with(b"RENPY RPC2") {
        let u = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize);
        let mut i = 10;
        while let (Some(n), Some(ini), Some(largo)) = (u(i), u(i + 4), u(i + 8)) {
            if n == 0 {
                break;
            }
            trozos.push(b.get(ini..ini.saturating_add(largo))?);
            i += 12;
        }
    } else {
        trozos.push(&b[..]);
    }
    trozos.into_iter().find_map(|t| {
        let mut v = vec![];
        flate2::read::ZlibDecoder::new(t).take(8 << 20).read_to_end(&mut v).ok()?;
        buscar(&String::from_utf8_lossy(&v))
    })
}

const OTROS: &str = ".rex_save";

/// Lo que el juego tiene guardado: partidas y (mkxp-z) sus otros archivos.
pub fn guardado(web: &Path, motor: &str) -> Vec<inter::Partida> {
    let mut v = inter::partidas(web, motor);
    if crate::rgss::es_rgss(motor) {
        v.extend(inter::listar_todo(&web.join(OTROS)).into_iter().map(|a| inter::Partida { r: a.r, b: a.b, m: a.m, h: String::new() }));
    }
    v
}

pub fn leer(web: &Path, motor: &str, r: &str) -> Option<Vec<u8>> {
    if !inter::ruta_ok(r) {
        return None;
    }
    let base = if inter::es_partida(motor, r) { web.to_path_buf() } else if crate::rgss::es_rgss(motor) { web.join(OTROS) } else { return None };
    fs::read(base.join(r)).ok()
}

/// Un trozo de partida: «i/total/fecha/ruta(base64)/datos(base64)». El último la escribe.
pub fn poner(x: &str, llegando: &mut Vec<u8>, web: &Path, motor: &str) -> Result<(), String> {
    let p: Vec<&str> = x.split('/').collect();
    let [i, total, m, r, d] = p[..] else { return Err("trozo no válido".into()) };
    let n = |x: &str| x.parse::<u64>().map_err(|_| "trozo no válido".to_string());
    let dec = |x: &str| base64::engine::general_purpose::URL_SAFE_NO_PAD.decode(x).map_err(|e| e.to_string());
    let (i, total, m) = (n(i)?, n(total)?, n(m)?);
    if i == 0 {
        llegando.clear();
    }
    llegando.extend(dec(d)?);
    if llegando.len() > inter::PARTIDA_MAX {
        llegando.clear();
        return Err("partida demasiado grande".into());
    }
    if i + 1 == total {
        let b = std::mem::take(llegando);
        let r = String::from_utf8(dec(r)?).map_err(|e| e.to_string())?;
        if !inter::es_partida(motor, &r) {
            if !crate::rgss::es_rgss(motor) || !inter::ruta_ok(&r) || inter::es_programa(&r) {
                return Err("no es una partida".into());
            }
            // Ajustes y otros archivos que escribe el juego: aparte, no viajan al PC.
            let p = web.join(OTROS).join(&r);
            fs::create_dir_all(p.parent().unwrap_or(web)).map_err(|e| e.to_string())?;
            return fs::write(p, &b).map_err(|e| e.to_string());
        }
        inter::poner_partida(web, motor, &r, &b, m)?;
    }
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use std::io::Write;

    #[test]
    fn punycode_como_mkxp() {
        assert_eq!(carpeta_mkxp("Mi juego"), "Mi juego-");
        assert_eq!(carpeta_mkxp("bücher"), "bcher-kva");
        assert_eq!(carpeta_mkxp("他们为什么不说中文"), "ihqwcrb4cv8a8dqg056pqjye");
        assert_eq!(carpeta_mkxp(""), "Game-");
    }

    #[test]
    fn carpeta_de_renpy_en_rpyc() {
        let d = std::env::temp_dir().join(format!("rex_pw_{}", std::process::id()));
        fs::create_dir_all(d.join("game")).unwrap();
        let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::fast());
        z.write_all(b"\x80\x02X\x0e\x00save_directoryq\x01X\x10\"MiJuego-1412345678\"q").unwrap();
        let c = z.finish().unwrap();
        let mut b = b"RENPY RPC2".to_vec();
        for x in [1u32, 34, c.len() as u32, 0, 0, 0] {
            b.extend(x.to_le_bytes());
        }
        b.extend(&c);
        fs::write(d.join("game/options.rpyc"), b).unwrap();
        assert_eq!(carpeta_renpy(&d).as_deref(), Some("MiJuego-1412345678"));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn trozos() {
        let d = std::env::temp_dir().join(format!("rex_pw2_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let e = |b: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b);
        let mut l = vec![];
        poner(&format!("0/2/1700000000000/{}/{}", e(b"Save01.lsd"), e(b"ho")), &mut l, &d, "rpgmaker-2k").unwrap();
        poner(&format!("1/2/1700000000000/{}/{}", e(b"Save01.lsd"), e(b"la")), &mut l, &d, "rpgmaker-2k").unwrap();
        assert_eq!(fs::read(d.join("Save01.lsd")).unwrap(), b"hola");
        assert!(poner(&format!("0/1/0/{}/{}", e(b"../x.lsd"), e(b"a")), &mut l, &d, "rpgmaker-2k").is_err());
        let _ = fs::remove_dir_all(d);
    }
}
