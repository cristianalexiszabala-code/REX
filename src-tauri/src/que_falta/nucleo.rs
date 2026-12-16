//! REX · «¿Qué me falta?» (idea 8.3, parte sin IA) · Firmado: CAZU
//!
//! Lee los mapas de un juego RPG Maker MV/MZ y la partida del jugador, y dice qué
//! cofres, regalos y objetos escondidos quedan por recoger. No inventa nada: compara
//! lo que dicen los mapas (`data/MapXXX.json`) con lo que dice la partida.
//!
//! Cómo reconoce un "tesoro": una página de evento que DA algo (oro, objeto, arma o
//! armadura, siempre sumando) y que además ENCIENDE una marca para no volver a darlo
//! (interruptor propio A–D o un interruptor normal). Así quedan fuera las tiendas y
//! los eventos que se repiten.
//!
//! Este archivo no depende de Tauri: se prueba solo con `cargo test`.

use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

/// Cómo está un tesoro en la partida del jugador.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Estado {
    /// Se puede recoger ya.
    Falta,
    /// Ya lo recogiste.
    Tomado,
    /// Aún no se puede (falta avanzar en la historia). No se dice qué da, para no hacer spoiler.
    Despues,
}

#[derive(Serialize, Clone, Debug)]
pub struct Tesoro {
    pub mapa_id: u64,
    pub evento_id: u64,
    /// Nombre del evento en el editor (p. ej. "Chest", "宝箱"). Puede venir vacío.
    pub nombre: String,
    pub x: i64,
    pub y: i64,
    /// "Poción ×2", "150 G"… Vacío si está oculto por spoiler.
    pub recompensas: Vec<String>,
    pub estado: Estado,
    /// El evento no tiene dibujo: es algo escondido (brillo en el suelo, pared falsa…).
    pub escondido: bool,
    /// Se abre con el botón de acción (0) o al tocarlo (1, 2).
    pub disparo: u64,
    /// Pasos desde el jugador (solo en el mapa actual).
    pub pasos: Option<i64>,
}

#[derive(Serialize, Clone, Debug)]
pub struct ResumenMapa {
    pub id: u64,
    pub nombre: String,
    pub total: usize,
    pub tomados: usize,
    pub faltan: usize,
    pub despues: usize,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct Informe {
    pub mapa_actual: u64,
    pub mapa_actual_nombre: String,
    /// Mapa cuyos tesoros vienen en `tesoros` (el actual u otro que se pidió).
    pub mapa_visto: u64,
    pub jugador: (i64, i64),
    /// Tamaño en casillas del mapa visto (para dibujar el radar).
    pub ancho: u64,
    pub alto: u64,
    pub tesoros: Vec<Tesoro>,
    /// Todos los mapas con al menos un tesoro, el actual primero.
    pub mapas: Vec<ResumenMapa>,
    pub total: usize,
    pub tomados: usize,
    pub faltan: usize,
    pub despues: usize,
    pub avisos: Vec<String>,
}

/* ---------------- lectura de la partida ---------------- */

/// Lo que importa de la partida para saber qué página de cada evento está activa.
pub struct Partida {
    interruptores: Vec<bool>,
    variables: Vec<f64>,
    propios: HashSet<String>,
    objetos: HashMap<u64, i64>,
    grupo: HashSet<u64>,
    pub mapa: u64,
    pub x: i64,
    pub y: i64,
}

/// Los arrays de MV a veces vienen envueltos como {"@a": [...]} (JsonEx).
fn arr(v: &Value) -> Option<&Vec<Value>> {
    v.as_array().or_else(|| v.get("@a").and_then(Value::as_array))
}

impl Partida {
    pub fn desde(g: &Value) -> Partida {
        let interruptores = arr(&g["switches"]["_data"])
            .map(|a| a.iter().map(|v| v.as_bool().unwrap_or(false)).collect())
            .unwrap_or_default();
        let variables = arr(&g["variables"]["_data"])
            .map(|a| a.iter().map(|v| v.as_f64().unwrap_or(0.0)).collect())
            .unwrap_or_default();
        let propios = g["selfSwitches"]["_data"]
            .as_object()
            .map(|o| {
                o.iter()
                    .filter(|(k, v)| !k.starts_with('@') && v.as_bool() == Some(true))
                    .map(|(k, _)| k.clone())
                    .collect()
            })
            .unwrap_or_default();
        let mut objetos = HashMap::new();
        if let Some(o) = g["party"]["_items"].as_object() {
            for (k, v) in o {
                if let (Ok(id), Some(n)) = (k.parse::<u64>(), v.as_i64()) {
                    objetos.insert(id, n);
                }
            }
        }
        let grupo = arr(&g["party"]["_actors"])
            .map(|a| a.iter().filter_map(Value::as_u64).collect())
            .unwrap_or_default();
        Partida {
            interruptores,
            variables,
            propios,
            objetos,
            grupo,
            mapa: g["map"]["_mapId"].as_u64().unwrap_or(0),
            x: g["player"]["_x"].as_i64().unwrap_or(0),
            y: g["player"]["_y"].as_i64().unwrap_or(0),
        }
    }

    fn interruptor(&self, id: u64) -> bool {
        self.interruptores.get(id as usize).copied().unwrap_or(false)
    }
    fn propio(&self, mapa: u64, ev: u64, letra: &str) -> bool {
        self.propios.contains(&format!("{mapa},{ev},{letra}"))
    }
}

/* ---------------- lectura del juego ---------------- */

fn leer_json(ruta: &Path) -> Option<Value> {
    let t = fs::read_to_string(ruta).ok()?;
    serde_json::from_str(t.trim_start_matches('\u{feff}')).ok()
}

fn nombres_de(data: &Path, archivo: &str) -> Vec<String> {
    leer_json(&data.join(archivo))
        .and_then(|v| {
            v.as_array().map(|a| {
                a.iter()
                    .map(|o| o["name"].as_str().unwrap_or("").to_string())
                    .collect()
            })
        })
        .unwrap_or_default()
}

/// Nombres para mostrar "Poción ×2" en vez de "objeto 7".
pub struct Nombres {
    objetos: Vec<String>,
    armas: Vec<String>,
    armaduras: Vec<String>,
    moneda: String,
}

impl Nombres {
    pub fn leer(data: &Path) -> Nombres {
        let moneda = leer_json(&data.join("System.json"))
            .and_then(|s| s["currencyUnit"].as_str().map(str::to_string))
            .filter(|m| !m.trim().is_empty())
            .unwrap_or_else(|| "G".into());
        Nombres {
            objetos: nombres_de(data, "Items.json"),
            armas: nombres_de(data, "Weapons.json"),
            armaduras: nombres_de(data, "Armors.json"),
            moneda,
        }
    }
    fn de(lista: &[String], id: u64, tipo: &str) -> String {
        lista
            .get(id as usize)
            .filter(|n| !n.trim().is_empty())
            .cloned()
            .unwrap_or_else(|| format!("{tipo} {id}"))
    }
}

/// Mapas del juego: (id, nombre), en el orden del editor.
fn lista_mapas(data: &Path) -> Vec<(u64, String)> {
    leer_json(&data.join("MapInfos.json"))
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
        .iter()
        .filter_map(|m| {
            let id = m["id"].as_u64()?;
            Some((id, m["name"].as_str().unwrap_or("").to_string()))
        })
        .collect()
}

/* ---------------- análisis de eventos ---------------- */

/// La marca que pone un evento para no volver a dar el premio.
#[derive(Debug, PartialEq)]
enum Marca {
    Propio(String),
    Interruptores(u64, u64),
}

/// Qué da una página y qué marca enciende. None si no es un tesoro.
fn tesoro_de_pagina(pagina: &Value, n: &Nombres) -> Option<(Vec<String>, Marca)> {
    let lista = pagina["list"].as_array()?;
    let mut da = Vec::new();
    let mut marca = None;
    for c in lista {
        let p = &c["parameters"];
        let num = |i: usize| p[i].as_i64().unwrap_or(0);
        let cantidad = |tipo_i: usize, valor_i: usize| -> String {
            if num(tipo_i) == 0 {
                num(valor_i).to_string()
            } else {
                "?".into()
            }
        };
        match c["code"].as_u64().unwrap_or(0) {
            // Cambiar oro: [operación, tipo de operando, operando]; operación 0 = sumar.
            125 if num(0) == 0 => da.push(format!("{} {}", cantidad(1, 2), n.moneda)),
            // Cambiar objetos/armas/armaduras: [id, operación, tipo, operando, …].
            126 if num(1) == 0 => da.push(format!(
                "{} ×{}",
                Nombres::de(&n.objetos, num(0) as u64, "Objeto"),
                cantidad(2, 3)
            )),
            127 if num(1) == 0 => da.push(format!(
                "{} ×{}",
                Nombres::de(&n.armas, num(0) as u64, "Arma"),
                cantidad(2, 3)
            )),
            128 if num(1) == 0 => da.push(format!(
                "{} ×{}",
                Nombres::de(&n.armaduras, num(0) as u64, "Armadura"),
                cantidad(2, 3)
            )),
            // Interruptor propio: [letra, valor]; valor 0 = ENCENDER.
            123 if num(1) == 0 && marca.is_none() => {
                marca = p[0].as_str().map(|l| Marca::Propio(l.to_string()))
            }
            // Interruptores: [desde, hasta, valor]; valor 0 = ENCENDER.
            121 if num(2) == 0 && marca.is_none() => {
                marca = Some(Marca::Interruptores(num(0) as u64, num(1) as u64))
            }
            _ => {}
        }
    }
    if da.is_empty() {
        return None;
    }
    Some((da, marca?))
}

/// ¿Se cumplen las condiciones de esta página con la partida actual?
fn condiciones_ok(pagina: &Value, mapa: u64, ev: u64, p: &Partida) -> bool {
    let c = &pagina["conditions"];
    let si = |k: &str| c[k].as_bool().unwrap_or(false);
    let id = |k: &str| c[k].as_u64().unwrap_or(0);
    if si("switch1Valid") && !p.interruptor(id("switch1Id")) {
        return false;
    }
    if si("switch2Valid") && !p.interruptor(id("switch2Id")) {
        return false;
    }
    if si("variableValid") {
        let v = p.variables.get(id("variableId") as usize).copied().unwrap_or(0.0);
        if v < c["variableValue"].as_f64().unwrap_or(0.0) {
            return false;
        }
    }
    if si("selfSwitchValid") && !p.propio(mapa, ev, c["selfSwitchCh"].as_str().unwrap_or("A")) {
        return false;
    }
    if si("itemValid") && p.objetos.get(&id("itemId")).copied().unwrap_or(0) <= 0 {
        return false;
    }
    if si("actorValid") && !p.grupo.contains(&id("actorId")) {
        return false;
    }
    true
}

fn sin_dibujo(pagina: &Value) -> bool {
    let img = &pagina["image"];
    img["tileId"].as_u64().unwrap_or(0) == 0 && img["characterName"].as_str().unwrap_or("").is_empty()
}

/// Todos los tesoros de un mapa, con su estado para esta partida.
pub fn tesoros_del_mapa(mapa_json: &Value, mapa_id: u64, p: &Partida, n: &Nombres) -> Vec<Tesoro> {
    let mut v = Vec::new();
    let Some(eventos) = mapa_json["events"].as_array() else {
        return v;
    };
    for e in eventos.iter().filter(|e| e.is_object()) {
        let ev = e["id"].as_u64().unwrap_or(0);
        let Some(paginas) = e["pages"].as_array() else {
            continue;
        };
        // RPG Maker usa la ÚLTIMA página cuyas condiciones se cumplen.
        let activa = paginas
            .iter()
            .enumerate()
            .rev()
            .find(|(_, pg)| condiciones_ok(pg, mapa_id, ev, p))
            .map(|(i, _)| i);
        for (i, pg) in paginas.iter().enumerate() {
            // Las escenas automáticas (3) y en paralelo (4) son de la historia, no tesoros.
            let disparo = pg["trigger"].as_u64().unwrap_or(0);
            if disparo > 2 {
                continue;
            }
            let Some((da, marca)) = tesoro_de_pagina(pg, n) else {
                continue;
            };
            let tomado = match &marca {
                Marca::Propio(l) => p.propio(mapa_id, ev, l),
                Marca::Interruptores(a, b) => (*a..=*b).any(|s| p.interruptor(s)),
            };
            let estado = if tomado {
                Estado::Tomado
            } else if activa == Some(i) {
                Estado::Falta
            } else {
                Estado::Despues
            };
            v.push(Tesoro {
                mapa_id,
                evento_id: ev,
                nombre: e["name"].as_str().unwrap_or("").to_string(),
                x: e["x"].as_i64().unwrap_or(0),
                y: e["y"].as_i64().unwrap_or(0),
                recompensas: da,
                estado,
                escondido: sin_dibujo(pg),
                disparo,
                pasos: None,
            });
            break; // un tesoro por evento
        }
    }
    v
}

/// Informe completo. `ver_mapa`: None = el mapa donde está el jugador.
/// `revelar`: mostrar también qué dan los tesoros de «más adelante» (spoilers).
pub fn analizar(data: &Path, g: &Value, ver_mapa: Option<u64>, revelar: bool) -> Result<Informe, String> {
    if !data.join("MapInfos.json").exists() {
        return Err("No encontré los mapas del juego (data/MapInfos.json). Puede que estén cifrados o que no sea RPG Maker MV/MZ.".into());
    }
    let p = Partida::desde(g);
    let n = Nombres::leer(data);
    let mapas = lista_mapas(data);
    let visto = ver_mapa.unwrap_or(p.mapa);
    let mut inf = Informe {
        mapa_actual: p.mapa,
        mapa_visto: visto,
        jugador: (p.x, p.y),
        ..Default::default()
    };
    let mut ilegibles = 0;
    for (id, nombre) in &mapas {
        if *id == p.mapa {
            inf.mapa_actual_nombre = nombre.clone();
        }
        let Some(mj) = leer_json(&data.join(format!("Map{id:03}.json"))) else {
            ilegibles += 1;
            continue;
        };
        let mut t = tesoros_del_mapa(&mj, *id, &p, &n);
        if t.is_empty() {
            continue;
        }
        let cuenta = |e: Estado| t.iter().filter(|x| x.estado == e).count();
        let r = ResumenMapa {
            id: *id,
            nombre: nombre.clone(),
            total: t.len(),
            tomados: cuenta(Estado::Tomado),
            faltan: cuenta(Estado::Falta),
            despues: cuenta(Estado::Despues),
        };
        inf.total += r.total;
        inf.tomados += r.tomados;
        inf.faltan += r.faltan;
        inf.despues += r.despues;
        inf.mapas.push(r);
        if *id == visto {
            inf.ancho = mj["width"].as_u64().unwrap_or(0);
            inf.alto = mj["height"].as_u64().unwrap_or(0);
            for x in t.iter_mut() {
                if *id == p.mapa {
                    x.pasos = Some((x.x - p.x).abs() + (x.y - p.y).abs());
                }
                if x.estado == Estado::Despues && !revelar {
                    x.recompensas.clear();
                }
            }
            // Primero lo que falta (lo más cerca primero), luego lo de después y lo tomado.
            let orden = |e: Estado| match e {
                Estado::Falta => 0,
                Estado::Despues => 1,
                Estado::Tomado => 2,
            };
            t.sort_by_key(|x| (orden(x.estado), x.pasos.unwrap_or(0), x.evento_id));
            inf.tesoros = t;
        }
    }
    // El mapa actual primero; luego los que tienen algo pendiente.
    inf.mapas.sort_by_key(|m| (m.id != p.mapa, m.faltan == 0, m.id));
    if ilegibles > 0 {
        inf.avisos.push(format!("{ilegibles} mapas no se pudieron leer (¿cifrados o dañados?)."));
    }
    if mapas.is_empty() {
        inf.avisos.push("El juego no tiene mapas en MapInfos.json.".into());
    }
    Ok(inf)
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;
    use std::fs;
    fn pagina(cond: serde_json::Value, trigger: u64, lista: serde_json::Value, img: &str) -> serde_json::Value {
        let mut c = json!({"switch1Valid":false,"switch1Id":1,"switch2Valid":false,"switch2Id":1,"variableValid":false,"variableId":1,"variableValue":0,"selfSwitchValid":false,"selfSwitchCh":"A","itemValid":false,"itemId":1,"actorValid":false,"actorId":1});
        for (k, v) in cond.as_object().unwrap() { c[k] = v.clone(); }
        json!({"conditions": c, "trigger": trigger, "image": {"tileId":0,"characterName":img}, "list": lista})
    }
    fn juego(n: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("rex_prueba_qf_{n}/data"));
        let _ = fs::remove_dir_all(d.parent().unwrap());
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("MapInfos.json"), "\u{feff}".to_string() + &json!([null,{"id":1,"name":"Pueblo"},{"id":2,"name":"Cueva"}]).to_string()).unwrap();
        fs::write(d.join("Items.json"), json!([null,{"name":"Poción"},{"name":"Éter"}]).to_string()).unwrap();
        fs::write(d.join("Weapons.json"), json!([null,{"name":"Espada"}]).to_string()).unwrap();
        fs::write(d.join("Armors.json"), json!([null]).to_string()).unwrap();
        fs::write(d.join("System.json"), json!({"currencyUnit":"Oro"}).to_string()).unwrap();
        let cofre = |id, x, y, lista| json!({"id":id,"name":"Cofre","x":x,"y":y,"pages":[
            pagina(json!({}), 0, lista, "!Chest"),
            pagina(json!({"selfSwitchValid":true}), 0, json!([{"code":0,"parameters":[]}]), "!Chest")]});
        let map1 = json!({"events":[null,
            cofre(1, 5, 5, json!([{"code":126,"parameters":[1,0,0,2]},{"code":123,"parameters":["A",0]}])),
            cofre(2, 10, 3, json!([{"code":125,"parameters":[0,0,150]},{"code":123,"parameters":["A",0]}])),
            // escondido: sin dibujo, da un arma, marca interruptor 7
            {"id":3,"name":"brillo","x":1,"y":1,"pages":[pagina(json!({}), 0, json!([{"code":127,"parameters":[1,0,0,1,false]},{"code":121,"parameters":[7,7,0]}]), "")]},
            // bloqueado: requiere interruptor 9
            {"id":4,"name":"Cofre","x":2,"y":2,"pages":[pagina(json!({}),0,json!([{"code":101,"parameters":[]}]),"!Chest"), pagina(json!({"switch1Valid":true,"switch1Id":9}), 0, json!([{"code":126,"parameters":[2,0,0,1]},{"code":123,"parameters":["B",0]}]), "!Chest")]},
            // tienda: da pero no marca → no es tesoro
            {"id":5,"name":"tienda","x":0,"y":0,"pages":[pagina(json!({}),0,json!([{"code":126,"parameters":[1,0,0,1]}]),"Actor1")]},
            // escena automática → fuera
            {"id":6,"name":"intro","x":0,"y":0,"pages":[pagina(json!({}),3,json!([{"code":126,"parameters":[1,0,0,1]},{"code":123,"parameters":["A",0]}]),"")]},
            // quita objetos (operación 1) → fuera
            {"id":7,"name":"ladron","x":0,"y":0,"pages":[pagina(json!({}),0,json!([{"code":126,"parameters":[1,1,0,1]},{"code":123,"parameters":["A",0]}]),"")]}
        ]});
        fs::write(d.join("Map001.json"), map1.to_string()).unwrap();
        let map2 = json!({"events":[null, cofre(1, 3, 3, json!([{"code":126,"parameters":[2,0,1,5]},{"code":123,"parameters":["A",0]}]))]});
        fs::write(d.join("Map002.json"), map2.to_string()).unwrap();
        d
    }
    fn partida() -> serde_json::Value {
        // Cofre 1 del pueblo ya abierto (A encendido). Formato MV con @a.
        json!({"switches":{"_data":{"@a":[null,false]}},"variables":{"_data":[]},
            "selfSwitches":{"@":"Game_SelfSwitches","_data":{"@":1,"1,1,A":true,"1,2,B":true}},
            "party":{"_items":{"@":1,"1":3},"_actors":{"@a":[1]}},
            "map":{"_mapId":1},"player":{"_x":9,"_y":3}})
    }
    #[test]
    fn mapa_actual() {
        let d = juego("mapa_actual");
        let i = analizar(&d, &partida(), None, false).unwrap();
        assert_eq!(i.mapa_actual_nombre, "Pueblo");
        assert_eq!(i.tesoros.len(), 4, "{:#?}", i.tesoros);
        let t: Vec<(u64, Estado)> = i.tesoros.iter().map(|t| (t.evento_id, t.estado)).collect();
        // falta: cofre 2 (1 paso) y brillo (10 pasos); después: 4; tomado: 1
        assert_eq!(t, vec![(2, Estado::Falta), (3, Estado::Falta), (4, Estado::Despues), (1, Estado::Tomado)]);
        assert_eq!(i.tesoros[0].recompensas, vec!["150 Oro"]);
        assert_eq!(i.tesoros[0].pasos, Some(1));
        assert!(i.tesoros[1].escondido && i.tesoros[1].recompensas == vec!["Espada ×1"]);
        assert!(i.tesoros[2].recompensas.is_empty(), "sin spoilers");
        assert_eq!((i.total, i.tomados, i.faltan, i.despues), (5, 1, 3, 1));
        assert_eq!(i.mapas[0].nombre, "Pueblo");
    }
    #[test]
    fn otro_mapa_y_revelar() {
        let d = juego("otro_mapa_y_revelar");
        let i = analizar(&d, &partida(), Some(2), true).unwrap();
        assert_eq!(i.tesoros.len(), 1);
        assert_eq!(i.tesoros[0].recompensas, vec!["Éter ×?"]);
        assert_eq!(i.tesoros[0].pasos, None);
        let i = analizar(&d, &partida(), None, true).unwrap();
        assert_eq!(i.tesoros[2].recompensas, vec!["Éter ×1"]);
    }
    #[test]
    fn interruptor_marca_tomado() {
        let d = juego("interruptor_marca_tomado");
        let mut g = partida();
        g["switches"]["_data"]["@a"] = json!([null,false,false,false,false,false,false,true]);
        let i = analizar(&d, &g, None, false).unwrap();
        assert_eq!(i.tesoros.iter().find(|t| t.evento_id == 3).unwrap().estado, Estado::Tomado);
    }
    #[test]
    fn sin_mapas() {
        let d = std::env::temp_dir().join("rex_prueba_qf_vacio");
        let _ = fs::create_dir_all(&d);
        assert!(analizar(&d, &partida(), None, false).is_err());
    }
}
