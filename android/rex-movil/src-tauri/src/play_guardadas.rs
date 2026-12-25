//! Cambiar la partida guardada sin abrir el juego: PS1 (la tarjeta de REX), PS2 (las tarjetas de ARMSX2)
//! y PSP (SAVEDATA de PPSSPP, solo las que no van cifradas). Antes de escribir, siempre una copia.
//! Los formatos están en ps1/src/guardadas.rs. Firmado: CAZU
use crate::play::{aparte, fd, orden};
use rex_ps1::guardadas::{self as g, Tipo, Zona};
use rex_ps1::partidas;
use rex_ps1::vivo::{a_crudo, buscar_ficha, Buscador, Pide, Ram, DECIMAL};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};

type R<T> = Result<T, String>;
const MAX: u64 = 70 << 20;

/// Qué juego y qué partida. `cual` = «ruta|zona», tal como lo dio `guardadas_lista`.
#[derive(Deserialize, Clone)]
pub struct Juego {
    consola: String,
    /// Nombre del archivo del juego sin extensión (PS1).
    id: String,
    serie: String,
    #[serde(default)]
    cual: String,
}

struct Sitio {
    tipo: Tipo,
    consola: String,
    /// PS1: archivo propio de REX. PS2 y PSP: ruta dentro de la carpeta elegida.
    ruta: String,
    zona: String,
    propio: Option<PathBuf>,
    copias: PathBuf,
}

fn datos(app: &AppHandle) -> R<PathBuf> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

fn ruta_buena(r: &str) -> bool {
    r.split('/').all(|p| !p.is_empty() && p != "." && p != "..")
}

fn sitio(app: &AppHandle, j: &Juego) -> R<Sitio> {
    let (ruta, zona) = j.cual.split_once('|').ok_or("Elige primero la partida")?;
    let (ruta, zona) = (ruta.to_string(), zona.to_string());
    if j.consola == "ps1" {
        let dir = datos(app)?.join("ps1/partidas");
        let id = partidas::limpio(&j.id);
        // La misma carpeta de copias que usa el juego.
        return Ok(Sitio { tipo: Tipo::Ps1, consola: j.consola.clone(), ruta, zona, propio: Some(dir.join(format!("{id}.mcr"))), copias: dir.join("copias").join(id) });
    }
    if !["ps2", "psp"].contains(&j.consola.as_str()) || !ruta_buena(&ruta) {
        return Err("No sé abrir esa partida".into());
    }
    let tipo = if j.consola == "ps2" && !zona.is_empty() { Tipo::Ps2 } else { Tipo::Archivo };
    let marca: String = format!("{}-{ruta}", j.consola).chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect();
    Ok(Sitio { tipo, consola: j.consola.clone(), ruta, zona, propio: None, copias: datos(app)?.join("guardadas_copias").join(partidas::limpio(&marca)) })
}

fn de_la_carpeta(para: &str, ruta: &str) -> R<Vec<u8>> {
    let mut v = Vec::new();
    fd(json!({ "que": "fd_en", "para": para, "ruta": ruta, "modo": "r" }))?.take(MAX).read_to_end(&mut v).map_err(|e| format!("No pude leer: {e}"))?;
    Ok(v)
}

fn leer(s: &Sitio) -> R<Vec<u8>> {
    match &s.propio {
        Some(p) => std::fs::read(p).map_err(|_| "Este juego todavía no tiene partida guardada: juégalo y guarda una vez.".into()),
        None => de_la_carpeta(&s.consola, &s.ruta),
    }
}

fn escribir(s: &Sitio, d: &[u8]) -> R<()> {
    match &s.propio {
        Some(p) => partidas::escribir(p, d),
        None => {
            let mut f = fd(json!({ "que": "fd_en", "para": s.consola, "ruta": s.ruta, "modo": "wt" }))?;
            f.write_all(d).and_then(|_| f.sync_all()).map_err(|e| format!("No pude guardar: {e}"))
        }
    }
}

/// Copia, escribe y vuelve a leer; si no quedó igual, deja lo de antes.
fn reemplazar(s: &Sitio, antes: &[u8], nuevo: &[u8]) -> R<()> {
    g::copiar(&s.copias, antes, if s.tipo == Tipo::Ps1 { "mcr" } else { "bak" })?;
    let fallo = escribir(s, nuevo).and_then(|_| if leer(s)? == nuevo { Ok(()) } else { Err("La partida no quedó bien escrita".into()) });
    fallo.map_err(|e| {
        let volvio = escribir(s, antes).is_ok();
        format!("{e}. {}", if volvio { "Quedó como estaba." } else { "Usa «Volver a una copia»." })
    })
}

fn zona(archivo: &[u8], s: &Sitio) -> R<Zona> {
    g::leer(s.tipo, archivo)?.into_iter().find(|z| s.tipo == Tipo::Archivo || z.nombre == s.zona).ok_or_else(|| "Esa partida no está ahí".into())
}

/* ---------------- lista ---------------- */

#[derive(Serialize)]
pub struct Partida {
    cual: String,
    titulo: String,
    nombre: String,
    bytes: u64,
    /// Segundos desde 1970; 0 = no se sabe.
    fecha: u64,
    protegida: bool,
}

#[derive(Deserialize)]
struct En {
    nombre: String,
    carpeta: bool,
    #[serde(default)]
    bytes: u64,
    #[serde(default)]
    fecha: u64,
}

fn listar(para: &str, ruta: &str) -> R<Option<Vec<En>>> {
    serde_json::from_value(orden(json!({ "que": "listar", "para": para, "ruta": ruta }))?).map_err(|e| e.to_string())
}

fn alnum(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_uppercase()
}

/// ¿La carpeta de la partida es de este juego? («BASLUS-21328…» ↔ serie «SLUS-21328»).
fn del_juego(carpeta: &str, serie: &str, todas: bool) -> bool {
    let serie = alnum(serie);
    todas || (!serie.is_empty() && alnum(carpeta).contains(&serie))
}

/// Los archivos sueltos de una carpeta de partida.
fn sueltos(r: &mut Vec<Partida>, para: &str, dir: &str, titulo: &str) -> R<()> {
    for f in listar(para, dir)?.unwrap_or_default().into_iter().filter(|f| !f.carpeta && g::es_de_partida(&f.nombre) && f.bytes > 0 && f.bytes <= MAX) {
        let ruta = format!("{dir}/{}", f.nombre);
        let protegida = para == "psp" && f.bytes >= 4096 && g::cifrada(&de_la_carpeta(para, &ruta)?);
        r.push(Partida { cual: format!("{ruta}|"), titulo: titulo.to_string(), nombre: f.nombre, bytes: f.bytes, fecha: f.fecha, protegida });
    }
    Ok(())
}

fn lista_ps2(j: &Juego, todas: bool) -> R<Vec<Partida>> {
    let tarjetas = listar("ps2", "memcards")?.ok_or("En esa carpeta no veo «memcards». Elige la carpeta de datos de ARMSX2 y guarda una vez en el juego.")?;
    let mut r = Vec::new();
    for t in tarjetas.into_iter().filter(|t| t.nombre.to_ascii_lowercase().ends_with(".ps2")) {
        let ruta = format!("memcards/{}", t.nombre);
        if t.carpeta {
            for d in listar("ps2", &ruta)?.unwrap_or_default().into_iter().filter(|d| d.carpeta && del_juego(&d.nombre, &j.serie, todas)) {
                sueltos(&mut r, "ps2", &format!("{ruta}/{}", d.nombre), &d.nombre)?;
            }
        } else if t.bytes <= MAX {
            let Ok(zonas) = de_la_carpeta("ps2", &ruta).and_then(|a| g::leer(Tipo::Ps2, &a)) else { continue };
            for z in zonas.into_iter().filter(|z| del_juego(z.nombre.split('/').next().unwrap_or(""), &j.serie, todas)) {
                r.push(Partida { cual: format!("{ruta}|{}", z.nombre), titulo: z.titulo, nombre: z.nombre, bytes: z.bytes.len() as u64, fecha: t.fecha, protegida: false });
            }
        }
    }
    Ok(r)
}

fn lista_psp(j: &Juego, todas: bool) -> R<Vec<Partida>> {
    let base = if listar("psp", "PSP/SAVEDATA")?.is_some() { "PSP/SAVEDATA" } else { "SAVEDATA" };
    let carpetas = listar("psp", base)?.ok_or("No veo partidas de PSP en esa carpeta. Elige la carpeta de PPSSPP (la que tiene «PSP» dentro) y guarda una vez en el juego.")?;
    let mut r = Vec::new();
    for d in carpetas.into_iter().filter(|d| d.carpeta && del_juego(&d.nombre, &j.serie, todas)) {
        let dir = format!("{base}/{}", d.nombre);
        let titulo = de_la_carpeta("psp", &format!("{dir}/PARAM.SFO")).ok().and_then(|b| {
            let campos = crate::play_disco::sfo(&b);
            ["SAVEDATA_TITLE", "TITLE"].iter().find_map(|k| campos.iter().find(|c| c.0 == *k && !c.1.is_empty()).map(|c| c.1.clone()))
        }).unwrap_or_else(|| d.nombre.clone());
        sueltos(&mut r, "psp", &dir, &titulo)?;
    }
    Ok(r)
}

fn lista_ps1(app: &AppHandle, j: &Juego) -> R<Vec<Partida>> {
    let s = sitio(app, &Juego { cual: "|".into(), ..j.clone() })?;
    let a = leer(&s)?;
    let fecha = s.propio.as_ref().and_then(|p| p.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs());
    Ok(g::leer(Tipo::Ps1, &a)?.into_iter()
        .map(|z| Partida { cual: format!("|{}", z.nombre), titulo: z.titulo, nombre: z.nombre, bytes: z.bytes.len() as u64, fecha, protegida: false })
        .collect())
}

#[tauri::command]
pub async fn guardadas_lista(app: AppHandle, juego: Juego, todas: bool) -> R<Vec<Partida>> {
    aparte(move || match juego.consola.as_str() {
        "ps1" => lista_ps1(&app, &juego),
        "ps2" => lista_ps2(&juego, todas),
        "psp" => lista_psp(&juego, todas),
        _ => Err("Todavía no sé cambiar partidas de esa consola".into()),
    })
    .await
}

/* ---------------- buscar y cambiar ---------------- */

/// Lo que se veía en una copia anterior, para quedarse solo con los sitios que cambiaron así.
#[derive(Deserialize)]
pub struct Antes {
    copia: String,
    valor: f64,
}

fn buscar(hoy: &mut [u8], antes: Option<(&mut [u8], f64)>, valor: f64, tipo: u8) -> R<Value> {
    if !matches!(tipo, 0 | 1 | 2 | 4 | DECIMAL) {
        return Err("Tamaño desconocido".into());
    }
    let mut b = Buscador::default();
    if let Some((viejo, v)) = antes {
        b.buscar(&mut Ram(viejo), tipo, Pide::Igual(v))?;
    }
    let cuantos = b.buscar(&mut Ram(hoy), tipo, Pide::Igual(valor))?;
    let lista: Vec<Value> = b.ver(&mut Ram(hoy), 30)?.into_iter().map(|(d, v, t)| json!({ "d": d, "valor": v, "tipo": t })).collect();
    Ok(json!({ "cuantos": cuantos, "lista": lista }))
}

#[tauri::command]
pub async fn guardadas_buscar(app: AppHandle, juego: Juego, valor: f64, tipo: u8, antes: Option<Antes>) -> R<Value> {
    aparte(move || {
        let s = sitio(&app, &juego)?;
        let mut hoy = zona(&leer(&s)?, &s)?.bytes;
        match antes {
            None => buscar(&mut hoy, None, valor, tipo),
            Some(a) => {
                let p = g::copia(&s.copias, &a.copia)?;
                let mut viejo = zona(&std::fs::read(p).map_err(|e| e.to_string())?, &s)?.bytes;
                if viejo.len() != hoy.len() {
                    return Err("Esa copia es de otra forma: busca sin ella".into());
                }
                buscar(&mut hoy, Some((&mut viejo, a.valor)), valor, tipo)
            }
        }
    })
    .await
}

/// Una ficha (las estadísticas de un jugador): 3 o más números seguidos.
#[tauri::command]
pub async fn guardadas_ficha(app: AppHandle, juego: Juego, valores: Vec<u32>) -> R<Value> {
    aparte(move || {
        if valores.len() < 3 || valores.len() > 40 {
            return Err("Escribe de 3 a 40 números de la ficha, en orden".into());
        }
        let s = sitio(&app, &juego)?;
        let mut b = zona(&leer(&s)?, &s)?.bytes;
        let l: Vec<Value> = buscar_ficha(&mut Ram(&mut b), &valores, 30)?.into_iter()
            .map(|(d, sep, tipo)| json!({ "d": d, "sep": sep, "tipo": tipo }))
            .collect();
        Ok(json!(l))
    })
    .await
}

#[derive(Deserialize)]
pub struct Cambio {
    d: u32,
    tipo: u8,
    valor: f64,
}

fn aplicar(b: &mut [u8], cambios: &[Cambio]) -> R<()> {
    for c in cambios {
        if !matches!(c.tipo, 1 | 2 | 4 | DECIMAL) {
            return Err("Tamaño desconocido".into());
        }
        let n = if c.tipo == DECIMAL { 4 } else { c.tipo as usize };
        let v = a_crudo(c.valor, c.tipo)?.to_le_bytes();
        let d = c.d as usize;
        b.get_mut(d..d + n).ok_or("Ese sitio está fuera de la partida")?.copy_from_slice(&v[..n]);
    }
    Ok(())
}

#[tauri::command]
pub async fn guardadas_cambiar(app: AppHandle, juego: Juego, cambios: Vec<Cambio>) -> R<()> {
    aparte(move || {
        let s = sitio(&app, &juego)?;
        let antes = leer(&s)?;
        let mut datos = zona(&antes, &s)?.bytes;
        aplicar(&mut datos, &cambios)?;
        let nombre = if s.tipo == Tipo::Archivo { "" } else { &s.zona };
        reemplazar(&s, &antes, &g::poner(s.tipo, &antes, nombre, &datos)?)
    })
    .await
}

#[tauri::command]
pub async fn guardadas_copias(app: AppHandle, juego: Juego) -> R<Value> {
    aparte(move || Ok(json!(g::copias(&sitio(&app, &juego)?.copias).into_iter().map(|(c, f)| json!({ "copia": c, "fecha": f })).collect::<Vec<_>>()))).await
}

/// Vuelve a una copia (guardando antes la de ahora). Ojo: vuelve la tarjeta entera.
#[tauri::command]
pub async fn guardadas_volver(app: AppHandle, juego: Juego, copia: String) -> R<()> {
    aparte(move || {
        let s = sitio(&app, &juego)?;
        let vieja = std::fs::read(g::copia(&s.copias, &copia)?).map_err(|e| e.to_string())?;
        let antes = leer(&s)?;
        reemplazar(&s, &antes, &vieja)
    })
    .await
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn busca_comparando_y_cambia() {
        let mut viejo = vec![0u8; 4096];
        let mut hoy = viejo.clone();
        viejo[100..104].copy_from_slice(&500u32.to_le_bytes());
        hoy[100..104].copy_from_slice(&350u32.to_le_bytes());
        hoy[200..204].copy_from_slice(&350u32.to_le_bytes());
        assert_eq!(buscar(&mut hoy, None, 350.0, 0).unwrap()["cuantos"], 2);
        let r = buscar(&mut hoy, Some((&mut viejo, 500.0)), 350.0, 0).unwrap();
        assert_eq!((r["cuantos"].as_u64(), r["lista"][0]["d"].as_u64()), (Some(1), Some(100)));
        aplicar(&mut hoy, &[Cambio { d: 100, tipo: 4, valor: 999999.0 }]).unwrap();
        assert_eq!(hoy[100..104], 999999u32.to_le_bytes());
        assert!(aplicar(&mut hoy, &[Cambio { d: 4095, tipo: 4, valor: 1.0 }]).is_err());
        assert!(aplicar(&mut hoy, &[Cambio { d: 0, tipo: 1, valor: 300.0 }]).is_err());
    }

    #[test]
    fn partidas_del_juego_y_rutas() {
        assert!(del_juego("BASLUS-21328FIFA", "SLUS-21328", false) && del_juego("ULUS10537DATA00", "ULUS10537", false));
        assert!(!del_juego("BASLUS-21328", "SLUS-99999", false) && !del_juego("X", "", false) && del_juego("X", "", true));
        assert!(ruta_buena("memcards/Mcd001.ps2") && !ruta_buena("../x") && !ruta_buena("a//b"));
    }
}
