//! «Partidas al día solas»: una vuelta completa entre el celular y el PC emparejado, con los juegos y las
//! consolas que están en los dos. `ronda` no necesita la app abierta (ni AppHandle ni JNI): la llama la
//! página y también puede llamarla una tarea de Android. Nunca pisa una partida que cambió en los dos:
//! la deja anotada en «pendientes» para preguntar. Firmado: CAZU
use crate::consola_pc;
use crate::enlace::{self, Pc};
use crate::fondo;
use crate::intercambio::{self as inter, Estado};
use crate::juegos::JuegoLocal;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;
use tauri::{AppHandle, Manager};

type R<T> = Result<T, String>;

#[derive(Serialize, Deserialize, Clone)]
pub struct PcGuardado {
    pub base: String,
    pub llave: String,
    #[serde(default)]
    pub nombre: String,
}

/// Un juego de consola del teléfono. `id` es el nombre con el que guarda aquí (PS1).
#[derive(Serialize, Deserialize, Clone)]
pub struct Consola {
    pub consola: String,
    pub serie: String,
    pub id: String,
    #[serde(default)]
    pub nombre: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Pendiente {
    pub clave: String,
    /// «partida» y «consola»: avanzó en los dos. «versiones»: las dos copias del juego no son iguales.
    pub tipo: String,
    pub id: String,
    pub consola: String,
    pub serie: String,
    pub carpeta: String,
    pub nombre: String,
    /// Segundos desde 1970 de cada lado.
    pub cel: Option<u64>,
    pub pc: Option<u64>,
    pub detalle: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub struct Ultima {
    pub cuando: u64,
    pub traidas: usize,
    pub llevadas: usize,
    pub error: String,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Cfg {
    pub activo: bool,
    pub pc: Option<PcGuardado>,
    pub consolas: Vec<Consola>,
    pub pendientes: Vec<Pendiente>,
    pub ultima: Ultima,
}
impl Default for Cfg {
    fn default() -> Self {
        Self { activo: true, pc: None, consolas: vec![], pendientes: vec![], ultima: Ultima::default() }
    }
}

#[derive(Serialize, Default, Debug)]
pub struct Resumen {
    pub traidas: usize,
    pub llevadas: usize,
    pub pendientes: usize,
    /// Ya había una vuelta en marcha: esta no hizo nada.
    pub ocupada: bool,
    pub error: String,
}

/* ---------- al_dia.json ---------- */

static ARCHIVO: Mutex<()> = Mutex::new(());

pub fn leer(datos: &Path) -> Cfg {
    std::fs::read(datos.join("al_dia.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn cambiar(datos: &Path, f: impl FnOnce(&mut Cfg)) -> R<Cfg> {
    let _uno = ARCHIVO.lock().unwrap_or_else(|e| e.into_inner());
    let mut c = leer(datos);
    f(&mut c);
    rex_ps1::partidas::escribir(&datos.join("al_dia.json"), &serde_json::to_vec(&c).map_err(|e| e.to_string())?)?;
    Ok(c)
}

/* ---------- una cosa a la vez ---------- */

/// Para lo que se pide a mano: espera a que acabe la vuelta (aunque sea la de la tarea de Android).
pub(crate) async fn esperar_turno(datos: &Path) -> fondo::Cerrojo {
    loop {
        if let Some(t) = fondo::cerrojo(datos) {
            return t;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// ¿Hay un juego abierto en el teléfono (en el visor o en el emulador)? Solo con la app abierta.
pub(crate) fn ocupado(app: &AppHandle) -> bool {
    app.path().app_data_dir().is_ok_and(|d| fondo::hay_juego(&d)) || crate::play::orden(json!({ "que": "jugando" })).is_ok_and(|v| v == true)
}

/* ---------- la vuelta ---------- */

fn ahora() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn sin_red(e: &str) -> bool {
    e.starts_with("Se perdió la conexión")
}

struct Vuelta {
    r: Resumen,
    pendientes: Vec<Pendiente>,
    /// Lo que se miró: sus pendientes de antes se cambian por los de ahora.
    miradas: HashSet<String>,
}

impl Vuelta {
    /// Anota el primer error. false = se cayó el Wi-Fi y no tiene sentido seguir.
    fn fallo(&mut self, que: &str, e: String) -> bool {
        let sigue = !sin_red(&e);
        if self.r.error.is_empty() {
            self.r.error = if que.is_empty() { e } else { format!("{que}: {e}") };
        }
        sigue
    }
}

fn locales(datos: &Path) -> Vec<JuegoLocal> {
    let mut v: Vec<JuegoLocal> = std::fs::read_dir(datos.join("juegos")).into_iter().flatten().flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| std::fs::read(e.path()).ok().and_then(|b| serde_json::from_slice(&b).ok()))
        .collect();
    v.sort_by(|a, b| a.id.cmp(&b.id));
    v
}

/// Une los que son sin duda el mismo: mismo motor y nombre, sin diferencias y uno solo en cada lado.
async fn unir_solos(datos: &Path, pc: &Pc, juegos: &[JuegoLocal], bib: &[(String, String)]) {
    for j in juegos.iter().filter(|j| j.pc.is_none() && !j.no_unir && inter::carpeta_partidas(&j.motor).is_some()) {
        let n = inter::nombre_simple(&j.nombre);
        if n.is_empty() || juegos.iter().filter(|x| x.motor == j.motor && inter::nombre_simple(&x.nombre) == n).count() != 1 {
            continue;
        }
        let mut valen = vec![];
        for (id, nombre) in bib.iter().filter(|x| inter::nombre_simple(&x.1) == n && !juegos.iter().any(|y| y.pc.as_ref().is_some_and(|e| e.id == x.0))) {
            let Ok(v) = enlace::pedir(pc, "inter_partidas", json!({ "id": id })).await else { continue };
            let alla: inter::Huella = serde_json::from_value(v["huella"].clone()).unwrap_or_default();
            if v["motor"].as_str() == Some(j.motor.as_str()) && inter::diferencias(&inter::huella(Path::new(&j.carpeta), Path::new(&j.web), &j.motor), &alla).is_empty() {
                valen.push((id.clone(), nombre.clone()));
            }
        }
        if let [(id, nombre)] = &valen[..] {
            let _ = enlace::enlazar_en(datos, &j.id, Some(id.clone()), Some(nombre.clone()), Some(true));
        }
    }
}

async fn motores(datos: &Path, pc: &Pc, solo: Option<&str>, ocupado: &(dyn Fn() -> bool + Sync), v: &mut Vuelta) -> bool {
    let mios = locales(datos);
    let hay = mios.iter().any(|j| solo.is_none_or(|s| s == j.id) && (j.pc.as_ref().is_some_and(|e| e.auto) || (j.pc.is_none() && !j.no_unir && inter::carpeta_partidas(&j.motor).is_some())));
    if !hay {
        return true;
    }
    let bib: Vec<(String, String)> = match enlace::pedir(pc, "biblioteca_listar", json!({})).await {
        Ok(l) => l.as_array().into_iter().flatten().filter_map(|g| Some((g["id"].as_str()?.to_string(), g["nombre"].as_str()?.to_string()))).collect(),
        Err(e) => return v.fallo("", e),
    };
    let elegidos: Vec<JuegoLocal> = mios.iter().filter(|j| solo.is_none_or(|s| s == j.id)).cloned().collect();
    // Para saber si un nombre es único hay que mirar todos, aunque la vuelta sea de uno.
    if solo.is_none() {
        unir_solos(datos, pc, &mios, &bib).await;
    }
    for j in locales(datos).into_iter().filter(|j| elegidos.iter().any(|x| x.id == j.id)) {
        if !j.pc.as_ref().is_some_and(|e| e.auto && bib.iter().any(|g| g.0 == e.id)) {
            continue;
        }
        if ocupado() {
            break;
        }
        let k = format!("m:{}", j.id);
        match enlace::al_dia_en(datos, pc, &j.id, None, None, None, ocupado).await {
            Ok(x) => {
                v.r.traidas += x["traidas"].as_u64().unwrap_or(0) as usize;
                v.r.llevadas += x["llevadas"].as_u64().unwrap_or(0) as usize;
                if x["abierto"] == true {
                    continue;
                }
                v.miradas.insert(k.clone());
                let detalle: Vec<String> = x["distinto"].as_array().into_iter().flatten().filter_map(|d| d.as_str().map(String::from)).collect();
                let choques = x["choques"].as_array().is_some_and(|c| !c.is_empty());
                if choques || !detalle.is_empty() {
                    let seg = |c: &str| x[c].as_u64().map(|m| m / 1000);
                    v.pendientes.push(Pendiente { clave: k, tipo: if choques { "partida" } else { "versiones" }.into(), id: j.id.clone(), nombre: j.nombre.clone(), cel: seg("cel"), pc: seg("pc"), detalle, ..Default::default() });
                }
            }
            Err(err) => {
                if !v.fallo(&j.nombre, err) {
                    return false;
                }
            }
        }
    }
    true
}

async fn consolas(datos: &Path, pc: &Pc, cfg: &Cfg, solo: Option<&str>, ocupado: &(dyn Fn() -> bool + Sync), v: &mut Vuelta) {
    let mut vistas = HashSet::new();
    let mias: Vec<&Consola> = cfg.consolas.iter()
        .filter(|c| !c.serie.is_empty() && solo.is_none_or(|s| s == format!("{}:{}", c.consola, c.serie)))
        .filter(|c| vistas.insert((c.consola.clone(), crate::intercambio_consola::alnum(&c.serie))))
        .collect();
    if mias.is_empty() {
        return;
    }
    // La lista del PC se pide una vez por vuelta.
    let del_pc: HashSet<(String, String)> = match enlace::pedir(pc, "inter_consolas", json!({})).await {
        Ok(l) => l.as_array().into_iter().flatten().filter_map(|g| Some((g["consola"].as_str()?.to_string(), crate::intercambio_consola::alnum(g["serie"].as_str()?)))).collect(),
        Err(e) => {
            v.fallo("", e);
            return;
        }
    };
    for c in mias {
        let serie = crate::intercambio_consola::alnum(&c.serie);
        if !del_pc.contains(&(c.consola.clone(), serie.clone())) {
            continue;
        }
        if ocupado() {
            break;
        }
        // PS1 guarda una tarjeta por juego: con dos de la misma serie no se sabe cuál es.
        if c.consola == "ps1" && cfg.consolas.iter().any(|x| x.consola == "ps1" && crate::intercambio_consola::alnum(&x.serie) == serie && x.id != c.id) {
            v.fallo(&c.nombre, "tienes dos juegos con la misma serie: no toco sus partidas.".into());
            continue;
        }
        let pref = format!("c:{}:{serie}:", c.consola);
        let vista = match consola_pc::mirar(datos, pc, &c.consola, &c.serie, &c.id).await {
            Ok(x) => x,
            Err(e) => {
                if !v.fallo(&c.nombre, e) {
                    return;
                }
                continue;
            }
        };
        if vista.abierto {
            continue;
        }
        if vista.repetida {
            v.fallo(&c.nombre, "en el PC hay dos juegos con la misma serie: no toco sus partidas.".into());
            continue;
        }
        v.miradas.insert(pref.clone());
        for f in &vista.filas {
            match f.estado {
                Estado::Igual => {}
                Estado::Choque => v.pendientes.push(Pendiente { clave: format!("{pref}{}", f.carpeta), tipo: "consola".into(), id: c.id.clone(), consola: c.consola.clone(), serie: c.serie.clone(), carpeta: f.carpeta.clone(), nombre: c.nombre.clone(), cel: f.cel.as_ref().map(|x| x.1), pc: f.pc.as_ref().map(|x| x.1), detalle: vec![] }),
                s => match consola_pc::pasar(datos, pc, &c.consola, &c.serie, &c.id, f, s, vista.viejo, ocupado).await {
                    Ok(true) if s == Estado::Traer => v.r.traidas += 1,
                    Ok(true) => v.r.llevadas += 1,
                    Ok(false) => {}
                    Err(e) => {
                        if !v.fallo(&c.nombre, e) {
                            return;
                        }
                    }
                },
            }
        }
    }
}

/// El PC emparejado (quizá con otra dirección, que se guarda). None = no está en esta red.
async fn del_pc_emparejado(datos: &Path, g: &PcGuardado) -> Option<Pc> {
    let pc = fondo::encontrar_pc(&Pc { base: g.base.clone(), llave: g.llave.clone() }).await?;
    if pc.base != g.base {
        let _ = cambiar(datos, |c| {
            if let Some(x) = c.pc.as_mut().filter(|x| x.llave == pc.llave) {
                x.base = pc.base.clone();
            }
        });
    }
    Some(pc)
}

/// Una vuelta. `solo` = el id de un juego del teléfono o «consola:serie»; None = todo.
/// `ocupado` se mira antes de cada escritura en el celular.
pub async fn ronda(datos: &Path, solo: Option<&str>, ocupado: &(dyn Fn() -> bool + Sync)) -> Result<Value, String> {
    vuelta(datos, solo, ocupado).await.and_then(|r| serde_json::to_value(r).map_err(|e| e.to_string()))
}

async fn vuelta(datos: &Path, solo: Option<&str>, ocupado: &(dyn Fn() -> bool + Sync)) -> R<Resumen> {
    let Some(_turno) = fondo::cerrojo(datos) else { return Ok(Resumen { ocupada: true, ..Default::default() }) };
    let ocupado = &|| ocupado() || fondo::hay_juego(datos);
    let cfg = leer(datos);
    let Some(g) = cfg.pc.clone().filter(|_| cfg.activo) else { return Ok(Resumen { pendientes: cfg.pendientes.len(), ..Default::default() }) };
    if ocupado() {
        return Ok(Resumen { pendientes: cfg.pendientes.len(), ..Default::default() });
    }
    // Antes de dar la llave a nadie: ¿es el PC de la persona? Si no está, se termina sin avisar.
    let Some(pc) = del_pc_emparejado(datos, &g).await else { return Ok(Resumen { pendientes: cfg.pendientes.len(), ..Default::default() }) };
    let mut v = Vuelta { r: Resumen::default(), pendientes: vec![], miradas: HashSet::new() };
    let de_consola = solo.is_some_and(|s| s.contains(':'));
    let sigue = de_consola || motores(datos, &pc, solo, ocupado, &mut v).await;
    if sigue && (solo.is_none() || de_consola) {
        consolas(datos, &pc, &cfg, solo, ocupado, &mut v).await;
    }
    let Vuelta { mut r, pendientes, miradas } = v;
    let quedan = cambiar(datos, |c| {
        c.pendientes.retain(|p| !miradas.iter().any(|m| p.clave == *m || (m.ends_with(':') && p.clave.starts_with(m.as_str()))));
        c.pendientes.extend(pendientes);
        let paso = r.traidas + r.llevadas > 0;
        // «La última vez» es la última en que el PC contestó.
        if !sin_red(&r.error) {
            c.ultima.cuando = ahora();
            if paso || solo.is_none() {
                c.ultima.traidas = r.traidas;
                c.ultima.llevadas = r.llevadas;
            }
        }
        c.ultima.error = r.error.clone();
    })?;
    r.pendientes = quedan.pendientes.len();
    Ok(r)
}

/* ---------- lo que pide la página ---------- */

fn datos(app: &AppHandle) -> R<PathBuf> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

/// Lo que ve la página: sin la llave.
fn para_la_pagina(c: Cfg) -> Value {
    json!({ "activo": c.activo, "pc": c.pc.map(|p| p.nombre), "pendientes": c.pendientes, "ultima": c.ultima })
}

/// La página cuenta con qué PC está (`sin_pc` borra la llave), sus juegos de consola y el interruptor.
#[tauri::command]
pub fn al_dia_config(app: AppHandle, pc: Option<PcGuardado>, sin_pc: Option<bool>, consolas: Option<Vec<Consola>>, activo: Option<bool>) -> R<Value> {
    let d = datos(&app)?;
    let c = cambiar(&d, |c| {
        if sin_pc == Some(true) {
            c.pc = None;
            c.pendientes.clear();
        }
        if let Some(p) = pc {
            // Otro PC: se vuelve a encender y lo pendiente del anterior no vale.
            if c.pc.as_ref().is_none_or(|x| x.llave != p.llave) {
                c.activo = true;
                c.pendientes.clear();
            }
            c.pc = Some(p);
        }
        if let Some(l) = consolas { c.consolas = l }
        if let Some(a) = activo { c.activo = a }
    })?;
    // La tarea de Android (con REX cerrado) sigue al interruptor.
    if let Err(e) = fondo::programar(c.activo && c.pc.is_some()) {
        eprintln!("al día: {e}");
    }
    Ok(para_la_pagina(c))
}

#[tauri::command]
pub fn al_dia_estado(app: AppHandle) -> R<Value> {
    Ok(para_la_pagina(leer(&datos(&app)?)))
}

#[tauri::command]
pub async fn al_dia_ronda(app: AppHandle, solo: Option<String>) -> R<Value> {
    let d = datos(&app)?;
    ronda(&d, solo.as_deref(), &|| ocupado(&app)).await
}

/// Contesta un pendiente. `que`: «celular» o «pc» (cuál se queda), «pasar» o «no» (versiones distintas).
#[tauri::command]
pub async fn al_dia_resolver(app: AppHandle, clave: String, que: String) -> R<Value> {
    let d = datos(&app)?;
    let cfg = leer(&d);
    let p = cfg.pendientes.iter().find(|p| p.clave == clave).cloned().ok_or("Eso ya no está pendiente")?;
    let g = cfg.pc.ok_or("Conecta primero el PC")?;
    let _t = esperar_turno(&d).await;
    let pc = del_pc_emparejado(&d, &g).await.ok_or("No encuentro tu PC en esta red")?;
    let ocupado = || ocupado(&app);
    if p.tipo == "consola" {
        let v = consola_pc::mirar(&d, &pc, &p.consola, &p.serie, &p.id).await?;
        if v.abierto { return Err("El juego está abierto en el PC: ciérralo primero.".into()) }
        if v.repetida { return Err("En el PC hay dos juegos con la misma serie: no toco sus partidas.".into()) }
        if let Some(f) = v.filas.iter().find(|f| f.carpeta == p.carpeta && f.estado != Estado::Igual) {
            let s = if que == "celular" { Estado::Llevar } else { Estado::Traer };
            if !consola_pc::pasar(&d, &pc, &p.consola, &p.serie, &p.id, f, s, v.viejo, &ocupado).await? {
                return Err("Tienes un juego abierto. Sal y vuelve a elegir.".into());
            }
        }
    } else if que == "no" {
        enlace::enlazar_en(&d, &p.id, None, None, Some(false))?;
    } else {
        let (choque, versiones) = if que == "pasar" { (None, Some(true)) } else { (Some(que.clone()), None) };
        // Si además las versiones son distintas, elegir un lado ya es aceptarlo.
        let versiones = versiones.or((!p.detalle.is_empty()).then_some(true));
        let x = enlace::al_dia_en(&d, &pc, &p.id, None, choque, versiones, &ocupado).await?;
        if x["abierto"] == true { return Err("El juego está abierto en el PC: ciérralo primero.".into()) }
        if x["distinto"].as_array().is_some_and(|a| !a.is_empty()) { return Err("Las dos copias del juego no son la misma versión.".into()) }
    }
    Ok(para_la_pagina(cambiar(&d, |c| c.pendientes.retain(|x| x.clave != clave))?))
}
