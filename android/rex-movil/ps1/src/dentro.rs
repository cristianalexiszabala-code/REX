//! «Qué trae este juego por dentro»: mira el disco (.iso) o el .pbp sin cambiar nada y dice con qué está hecho.
//! Firmado: CAZU
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs::File;
use std::os::unix::fs::FileExt;

const S: u64 = 2048;
const MAX_EXE: u64 = 24 << 20;
/// Texto que deja cada herramienta en el programa → cómo se llama.
const PISTAS: &[(&str, &str)] = &[("Lua 5.", "Lua"), ("OneLua", "OneLua"), ("LuaPlayer", "Lua Player"), ("oslib", "OSLib"), ("SDL_", "SDL"), ("raylib", "raylib"),
    ("intraFont", "intraFont"), ("libpng", "PNG"), ("stb_image", "stb_image"), ("minimp3", "minimp3"), ("libmad", "libmad"), ("vorbis", "Ogg Vorbis"), ("YoYo", "GameMaker"),
    ("Stackless", "Python"), ("Simple2D", "Simple2D"), ("LOVE", "LÖVE"), ("mGBA", "mGBA"), ("gpSP", "gpSP"), ("NesterJ", "NesterJ"), ("Snes9x", "Snes9x")];

fn u32le(d: &[u8], p: usize) -> u64 { d.get(p..p + 4).map_or(0, |x| u32::from_le_bytes(x.try_into().unwrap()) as u64) }
fn leer(f: &File, en: u64, n: u64) -> Vec<u8> {
    let mut v = vec![0; n as usize];
    let mut k = 0;
    while k < v.len() { match f.read_at(&mut v[k..], en + k as u64) { Ok(0) | Err(_) => break, Ok(x) => k += x } }
    v.truncate(k);
    v
}
/// (ruta, dónde empieza, cuánto mide)
fn listar(f: &File) -> Option<Vec<(String, u64, u64)>> {
    let v = leer(f, 16 * S, S);
    if v.get(1..6)? != b"CD001" { return None }
    let mut faltan = vec![(String::new(), u32le(&v, 158), u32le(&v, 166))];
    let (mut r, mut vistas) = (vec![], std::collections::HashSet::new());
    while let Some((base, lba, largo)) = faltan.pop() {
        if !vistas.insert(lba) || r.len() > 50_000 { continue }
        let d = leer(f, lba * S, largo.min(4 << 20));
        for s in d.chunks(S as usize) {
            let mut p = 0;
            while p + 34 <= s.len() && s[p] as usize >= 34 && p + s[p] as usize <= s.len() {
                let e = &s[p..p + s[p] as usize];
                p += e.len();
                let Some(n) = e.get(33..33 + e[32] as usize) else { continue };
                if n.len() == 1 && n[0] < 2 { continue }
                let n = format!("{base}{}", String::from_utf8_lossy(n).split(';').next().unwrap_or(""));
                if e[25] & 2 != 0 { faltan.push((n + "/", u32le(e, 2), u32le(e, 10))) } else { r.push((n, u32le(e, 2) * S, u32le(e, 10))) }
            }
        }
    }
    Some(r)
}
fn ejecutable(d: &[u8]) -> Value {
    let como = match d.get(..4) { Some(b"\x7fELF") => "abierto", Some(b"~PSP") => "protegido", _ => "otro" };
    let tiene = |t: &str| d.windows(t.len()).any(|w| w == t.as_bytes());
    let pistas: Vec<_> = if como == "abierto" { PISTAS.iter().filter(|(t, _)| tiene(t)).map(|x| x.1).collect() } else { vec![] };
    json!({ "como": como, "mide": d.len(), "pistas": pistas })
}
pub fn mirar(f: &File) -> Result<Value, String> {
    let tam = f.metadata().map_err(|e| e.to_string())?.len();
    let c = leer(f, 0, 40);
    if c.starts_with(b"\0PBP") {
        let (a, b) = (u32le(&c, 32), u32le(&c, 36));
        return Ok(json!({ "mide": tam, "exe": ejecutable(&leer(f, a, b.saturating_sub(a).min(MAX_EXE))), "tipos": [], "grandes": [], "archivos": 1 }));
    }
    if c.starts_with(b"\x7fELF") { return Ok(json!({ "mide": tam, "exe": ejecutable(&leer(f, 0, tam.min(MAX_EXE))), "tipos": [], "grandes": [], "archivos": 1 })) }
    let mut l = listar(f).ok_or("REX todavía no sabe mirar por dentro este tipo de archivo. Con un .iso sí puede.")?;
    // EBOOT.BIN es el que arranca; si va protegido, BOOT.BIN a veces trae el mismo sin proteger.
    let exe = |n: &str| l.iter().find(|x| x.0.eq_ignore_ascii_case(n)).map(|x| ejecutable(&leer(f, x.1, x.2.min(MAX_EXE))));
    let exe = match exe("PSP_GAME/SYSDIR/EBOOT.BIN") { Some(e) if e["como"] == "abierto" => e, e => exe("PSP_GAME/SYSDIR/BOOT.BIN").filter(|b| b["como"] == "abierto").or(e).unwrap_or(Value::Null) };
    let mut t: HashMap<String, (u64, u64)> = HashMap::new();
    for (n, _, m) in &l {
        let n = n.rsplit('/').next().unwrap_or(n);
        let e = t.entry(n.rsplit_once('.').map_or(String::new(), |x| x.1.to_lowercase())).or_default();
        *e = (e.0 + 1, e.1 + m);
    }
    let mut t: Vec<_> = t.into_iter().collect();
    t.sort_by_key(|x| std::cmp::Reverse(x.1 .1));
    l.sort_by_key(|x| std::cmp::Reverse(x.2));
    Ok(json!({ "mide": tam, "exe": exe, "archivos": l.len(),
        "tipos": t.iter().take(12).map(|(e, (n, m))| json!([e, n, m])).collect::<Vec<_>>(),
        "grandes": l.iter().take(12).map(|x| json!([x.0, x.2])).collect::<Vec<_>>() }))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn mira_un_disco_y_no_se_cuelga_con_basura() {
        let mut d = vec![0u8; 22 * 2048];
        fn e(d: &mut [u8], en: usize, n: &[u8], lba: u32, largo: u32, carpeta: bool) -> usize {
            let l = 34 + n.len(); let x = &mut d[en..en + l];
            x[0] = l as u8; x[2..6].copy_from_slice(&lba.to_le_bytes()); x[10..14].copy_from_slice(&largo.to_le_bytes());
            x[25] = if carpeta { 2 } else { 0 }; x[32] = n.len() as u8; x[33..33 + n.len()].copy_from_slice(n);
            en + l
        }
        d[16 * 2048 + 1..16 * 2048 + 6].copy_from_slice(b"CD001");
        e(&mut d, 16 * 2048 + 156, b"\0", 17, 2048, true);
        let p = e(&mut d, 17 * 2048, b"PSP_GAME", 18, 2048, true);
        // Una carpeta que se contiene a sí misma no puede dejarlo dando vueltas.
        e(&mut d, p, b"BUCLE", 17, 2048, true);
        e(&mut d, 18 * 2048, b"SYSDIR", 19, 2048, true);
        let p = e(&mut d, 19 * 2048, b"EBOOT.BIN;1", 20, 40, false);
        e(&mut d, p, b"fondo.PNG;1", 21, 900, false);
        d[20 * 2048..20 * 2048 + 4].copy_from_slice(b"\x7fELF"); d[20 * 2048 + 8..20 * 2048 + 15].copy_from_slice(b"Lua 5.1");
        let r = std::env::temp_dir().join(format!("rex_dentro_{}", std::process::id()));
        std::fs::write(&r, &d).unwrap();
        let v = mirar(&File::open(&r).unwrap()).unwrap();
        assert_eq!((v["archivos"].as_u64(), v["exe"]["como"].as_str(), v["exe"]["pistas"][0].as_str()), (Some(2), Some("abierto"), Some("Lua")));
        assert_eq!(v["tipos"][0], json!(["png", 1, 900]));
        std::fs::write(&r, b"nada").unwrap();
        assert!(mirar(&File::open(&r).unwrap()).is_err());
        let _ = std::fs::remove_file(&r);
    }
}
