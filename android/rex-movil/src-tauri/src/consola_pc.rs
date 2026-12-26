//! Partidas de PS1, PSP y PS2 entre lo guardado al jugar dentro de REX y el PC emparejado, lado del celular.
//! Se compara con la última vez que quedaron iguales; antes de pisar, siempre una copia. Firmado: CAZU
use crate::enlace::{self, Pc};
use crate::intercambio::{self as inter, Estado};
use crate::intercambio_consola::{self as consola, Lugar, NADA};
use crate::intercambio_psp as psp;
use crate::play_guardadas::{copias_auto, raiz_rex};
use base64::Engine;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

type R<T> = Result<T, String>;

pub(crate) fn lugar(datos: &Path, cons: &str, serie: &str, id: &str) -> R<Lugar> {
    let serie = serie.to_string();
    Ok(match cons {
        "ps1" => {
            if id.is_empty() { return Err("Falta saber qué juego es".into()) }
            let (d, id) = (datos.join("ps1/partidas"), rex_ps1::partidas::limpio(id));
            Lugar::Tarjeta1 { archivo: d.join(format!("{id}.mcr")), copias: d.join("copias").join(id) }
        }
        // Las copias quedan donde «Cambiar mi partida» ya busca las del juego.
        "psp" => Lugar::Carpetas { dir: raiz_rex(datos, "psp"), temporal: datos.join("psp/rex.nueva"), copias: datos.join("psp/partidas/copias"), serie, contiene: false },
        "ps2" => Lugar::Carpetas { dir: raiz_rex(datos, "ps2"), temporal: datos.join("ps2/rex.nueva"), copias: copias_auto(datos, "ps2"), serie, contiene: true },
        _ => return Err("De esa consola no se pasan partidas".into()),
    })
}

/* ---------- lo de la última vez ---------- */

/// clave → firmas (celular, PC) de cuando quedaron iguales.
fn bases(datos: &Path) -> HashMap<String, (String, String)> {
    std::fs::read(datos.join("al_dia_base.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}
fn clave(cons: &str, serie: &str, carpeta: &str) -> String {
    format!("{cons}/{}/{carpeta}", consola::alnum(serie))
}
fn anotar(datos: &Path, k: String, cel: &str, pc: &str) {
    let mut b = bases(datos);
    let v = (cel.to_string(), pc.to_string());
    if b.get(&k) != Some(&v) {
        b.insert(k, v);
        let _ = rex_ps1::partidas::escribir(&datos.join("al_dia_base.json"), &serde_json::to_vec(&b).unwrap_or_default());
    }
}
/// Lo que anotó la versión anterior para PSP.
fn base_vieja(datos: &Path, carpeta: &str) -> Option<(String, String)> {
    let v: Value = serde_json::from_slice(&std::fs::read(datos.join("psp_pc_base.json")).ok()?).ok()?;
    let h = v[carpeta].as_str()?.to_string();
    Some((h.clone(), h))
}

/// Las unidades del teléfono: nombre → (firma, fecha). Si tamaños y fechas no cambiaron, no se releen.
fn del_telefono(datos: &Path, l: &Lugar, cons: &str, serie: &str) -> R<BTreeMap<String, (String, u64)>> {
    let guardado = datos.join("al_dia_sellos.json");
    let mut sellos: HashMap<String, (String, String, u64)> = std::fs::read(&guardado).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
    let (mut r, mut cambio) = (BTreeMap::new(), false);
    for n in consola::nombres(l)? {
        let (k, s) = (clave(cons, serie, &n), consola::sello(l, &n));
        let x = match sellos.get(&k).filter(|x| x.0 == s) {
            Some(x) => (x.1.clone(), x.2),
            None => {
                let v = consola::leer(l, &n)?.map(|(a, f)| (psp::huella(&a), f)).unwrap_or_default();
                sellos.insert(k, (s, v.0.clone(), v.1));
                cambio = true;
                v
            }
        };
        if !x.0.is_empty() { r.insert(n, x); }
    }
    if cambio {
        let _ = rex_ps1::partidas::escribir(&guardado, &serde_json::to_vec(&sellos).unwrap_or_default());
    }
    Ok(r)
}

/* ---------- comparar y pasar ---------- */

pub(crate) struct Fila {
    pub carpeta: String,
    pub estado: Estado,
    /// (firma, fecha en segundos); None = no está.
    pub cel: Option<(String, u64)>,
    pub pc: Option<(String, u64)>,
}

pub(crate) struct Vista {
    pub abierto: bool,
    pub repetida: bool,
    /// El REX del PC es de antes: solo sabe de PSP.
    pub viejo: bool,
    pub filas: Vec<Fila>,
}

pub(crate) fn es_viejo(e: &str) -> bool {
    e.starts_with("El REX del PC es más viejo")
}

pub(crate) async fn mirar(datos: &Path, pc: &Pc, cons: &str, serie: &str, id: &str) -> R<Vista> {
    let l = lugar(datos, cons, serie, id)?;
    let args = json!({ "consola": cons, "serie": serie });
    let (v, viejo) = match enlace::pedir(pc, "inter_consola_lista", args.clone()).await {
        Err(e) if es_viejo(&e) && cons == "psp" => (enlace::pedir(pc, "inter_psp_lista", args).await?, true),
        r => (r?, false),
    };
    let (abierto, repetida) = (v["abierto"].as_bool().unwrap_or(false), v["repetida"].as_bool().unwrap_or(false));
    if repetida || (abierto && !viejo) {
        return Ok(Vista { abierto, repetida, viejo, filas: vec![] });
    }
    // carpeta → (celular, pc)
    let mut todas = BTreeMap::<String, [Option<(String, u64)>; 2]>::new();
    for (n, x) in del_telefono(datos, &l, cons, serie)? {
        todas.entry(n).or_default()[0] = Some(x);
    }
    for p in v["partidas"].as_array().into_iter().flatten() {
        let (Some(n), Some(h)) = (p["carpeta"].as_str(), p["huella"].as_str()) else { continue };
        // Un nombre que no es de este juego no entra (lo decide el mismo filtro que al escribir).
        if consola::leer(&l, n).is_err() { continue }
        todas.entry(n.into()).or_default()[1] = Some((h.into(), p["fecha"].as_u64().unwrap_or(0)));
    }
    let base = bases(datos);
    let filas = todas.into_iter().map(|(carpeta, [cel, pc])| {
        let k = clave(cons, serie, &carpeta);
        let b = base.get(&k).cloned().or_else(|| (cons == "psp").then(|| base_vieja(datos, &carpeta)).flatten());
        let estado = inter::comparar(cel.as_ref().map(|x| x.0.as_str()), pc.as_ref().map(|x| x.0.as_str()), b.as_ref());
        if let (Estado::Igual, Some(c), Some(p)) = (estado, &cel, &pc) { anotar(datos, k, &c.0, &p.0) }
        Fila { carpeta, estado, cel, pc }
    }).collect();
    Ok(Vista { abierto, repetida, viejo, filas })
}

/// Pasa una unidad. `sentido` = Traer (del PC al celular) o Llevar. Devuelve false si no tocó nada.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn pasar(datos: &Path, pc: &Pc, cons: &str, serie: &str, id: &str, f: &Fila, sentido: Estado, viejo: bool, ocupado: &(dyn Fn() -> bool + Sync)) -> R<bool> {
    let l = lugar(datos, cons, serie, id)?;
    let k = clave(cons, serie, &f.carpeta);
    let mio = |h: &Option<(String, u64)>| h.as_ref().map_or(NADA.to_string(), |x| x.0.clone());
    if sentido == Estado::Llevar {
        let Some((a, fecha)) = consola::leer(&l, &f.carpeta)? else { return Ok(false) };
        let paquete = psp::empacar(&a)?;
        let h = psp::huella(&a);
        let alla = if viejo {
            enlace::mandar(pc, &["api", "psp", &f.carpeta], &[("serie", serie)], paquete).await?
        } else {
            enlace::mandar(pc, &["api", "consola", cons, &f.carpeta], &[("serie", serie), ("espera", &mio(&f.pc)), ("m", &fecha.to_string())], paquete).await?
        };
        anotar(datos, k, &h, alla.as_str().unwrap_or(&h));
    } else {
        let (cmd, args) = (if viejo { "inter_psp_leer" } else { "inter_consola_leer" }, json!({ "consola": cons, "serie": serie, "carpeta": f.carpeta }));
        let r = enlace::pedir(pc, cmd, args).await?;
        let z = base64::engine::general_purpose::STANDARD.decode(r["zip"].as_str().unwrap_or("")).map_err(|_| "La partida llegó dañada. Pásala otra vez.")?;
        let a = psp::desempacar(&z)?;
        if ocupado() { return Ok(false) }
        let fecha = r["fecha"].as_u64().or_else(|| f.pc.as_ref().map(|x| x.1)).unwrap_or(0);
        let h = consola::poner(&l, &f.carpeta, &a, fecha, Some(&mio(&f.cel)))?;
        anotar(datos, k, &h, &psp::huella(&a));
    }
    Ok(true)
}

/* ---------- a mano, desde la ficha del juego ---------- */

/// El nombre que la propia partida se pone (PSP).
fn titulo(l: &Lugar, carpeta: &str) -> Option<String> {
    let (a, _) = consola::leer(l, carpeta).ok()??;
    let campos = crate::play_disco::sfo(&a.iter().find(|x| x.0 == "PARAM.SFO")?.1);
    ["SAVEDATA_TITLE", "TITLE"].iter().find_map(|k| campos.iter().find(|c| c.0 == *k && !c.1.is_empty())).map(|c| c.1.clone())
}

fn datos(app: &AppHandle) -> R<PathBuf> { app.path().app_data_dir().map_err(|e| e.to_string()) }

#[tauri::command]
pub async fn consola_comparar(app: AppHandle, pc: Pc, consola: String, serie: String, id: String) -> R<Value> {
    let d = datos(&app)?;
    let _t = crate::al_dia::esperar_turno(&d).await;
    let v = mirar(&d, &pc, &consola, &serie, &id).await?;
    let l = lugar(&d, &consola, &serie, &id)?;
    let filas: Vec<Value> = v.filas.iter().map(|f| {
        let t = if consola == "ps1" { "Tarjeta de memoria".to_string() } else { titulo(&l, &f.carpeta).unwrap_or_else(|| f.carpeta.clone()) };
        json!({ "carpeta": f.carpeta, "titulo": t, "estado": f.estado, "cel": f.cel.as_ref().map(|x| x.1), "pc": f.pc.as_ref().map(|x| x.1) })
    }).collect();
    Ok(json!({ "abierto": v.abierto, "repetida": v.repetida, "filas": filas }))
}

/// `sentido`: «traer» (del PC al celular) o «llevar».
#[tauri::command]
pub async fn consola_pasar(app: AppHandle, pc: Pc, consola: String, serie: String, id: String, carpeta: String, sentido: String) -> R<()> {
    let d = datos(&app)?;
    let _t = crate::al_dia::esperar_turno(&d).await;
    let v = mirar(&d, &pc, &consola, &serie, &id).await?;
    if v.abierto { return Err("El juego o su emulador está abierto en el PC. Ciérralo y vuelve a pasar la partida.".into()) }
    if v.repetida { return Err("Hay dos juegos con la misma serie en el PC: no toco sus partidas.".into()) }
    let f = v.filas.iter().find(|f| f.carpeta == carpeta).ok_or("Esa partida ya no está")?;
    let s = if sentido == "llevar" { Estado::Llevar } else { Estado::Traer };
    if !pasar(&d, &pc, &consola, &serie, &id, f, s, v.viejo, &|| crate::al_dia::ocupado(&app)).await? {
        return Err("Tienes un juego abierto. Sal del juego y vuelve a pasar la partida.".into());
    }
    Ok(())
}
