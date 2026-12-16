//! «¿Qué misiones llevo?» para Price for Freedom.
//! Cruza el catálogo sacado del juego (pff_misiones.json: QuestData de los AssetBundles,
//! v0.39.8) con la partida: estado de cada misión y objetivo, y para las que no han
//! empezado, qué pide el juego para que empiecen (beginQuestConditions).
//! Estados del juego (QuestState, banderas): 1 inactiva, 2 activa, 4 actual, 8 hecha, 16 fallida.
//! Autor: CAZU.

use serde::Serialize;
use serde_json::Value;
use std::sync::LazyLock;

static CATALOGO: LazyLock<Value> = LazyLock::new(|| serde_json::from_str(include_str!("pff_misiones.json")).unwrap_or_default());

#[derive(Serialize, Debug)]
pub struct Objetivo {
    pub texto: String,
    pub detalle: String,
    /// "hecho" | "en_curso" | "fallido" | "pendiente"
    pub estado: &'static str,
}

#[derive(Serialize, Debug)]
pub struct Requisito {
    pub texto: String,
    /// Some(true/false) si REX puede comprobarlo con la partida; None si depende de algo que no se guarda igual.
    pub cumple: Option<bool>,
}

#[derive(Serialize, Debug)]
pub struct Mision {
    pub id: String,
    pub nombre: String,
    pub descripcion: String,
    /// "hecha" | "en_curso" | "fallida" | "sin_empezar"
    pub estado: &'static str,
    /// Misión interna del juego (sin objetivos que mostrar).
    pub interna: bool,
    /// Marcada en el juego como contenido de mecenas (solo informativo).
    pub mecenas: bool,
    pub objetivos: Vec<Objetivo>,
    pub requisitos: Vec<Requisito>,
    pub empieza_en: Vec<String>,
    pub marcas: Vec<String>,
}

#[derive(Serialize, Debug)]
pub struct Informe {
    pub juego: String,
    pub dia: f64,
    pub hechas: usize,
    pub en_curso: usize,
    pub sin_empezar: usize,
    pub fallidas: usize,
    pub misiones: Vec<Mision>,
}

fn estado_mision(q: i64) -> &'static str {
    if q & 8 != 0 {
        "hecha"
    } else if q & 16 != 0 {
        "fallida"
    } else if q & 6 != 0 {
        "en_curso"
    } else {
        "sin_empezar"
    }
}

fn estado_objetivo(q: i64) -> &'static str {
    match estado_mision(q) {
        "hecha" => "hecho",
        "fallida" => "fallido",
        "en_curso" => "en_curso",
        _ => "pendiente",
    }
}

fn texto_estados(m: i64) -> String {
    let mut v = vec![];
    for (b, t) in [(1, "sin empezar"), (2, "activa"), (4, "en curso"), (8, "terminada con éxito"), (16, "fallida")] {
        if m & b != 0 {
            v.push(t);
        }
    }
    if m == 24 {
        return "terminada".into();
    }
    if m == 6 {
        return "en curso".into();
    }
    v.join(" o ")
}

pub fn informe(estado: &Value) -> Informe {
    let partida: Vec<&Value> = estado["quests"]["values"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    let buscar = |id: &str| partida.iter().copied().find(|q| q["questId"].as_str() == Some(id));
    let estado_de = |id: &str| buscar(id).and_then(|q| q["questState"].as_i64()).unwrap_or(1);
    let nombre_de = |id: &str| {
        CATALOGO["misiones"].as_array().into_iter().flatten().find(|m| m["id"].as_str() == Some(id)).and_then(|m| m["nombre"].as_str()).unwrap_or(id).to_string()
    };
    let grupo: Vec<&str> = estado["party"]["charactersId"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let dia = estado["timeDays"].as_f64().unwrap_or(0.0);

    let mut misiones = vec![];
    for c in CATALOGO["misiones"].as_array().into_iter().flatten() {
        let id = c["id"].as_str().unwrap_or("").to_string();
        let q = buscar(&id);
        let est = estado_mision(q.and_then(|q| q["questState"].as_i64()).unwrap_or(1));
        let marcas: Vec<String> = q.and_then(|q| q["tags"].as_array()).into_iter().flatten().filter_map(|t| t.as_str().map(String::from)).collect();

        // Objetivos: los de la partida si existen (traen su estado); si no, los del catálogo.
        let mut objetivos = vec![];
        let guardados = q.and_then(|q| q["objectives"].as_array()).cloned().unwrap_or_default();
        for o in c["objetivos"].as_array().into_iter().flatten() {
            let oid = o["id"].as_str().unwrap_or("");
            let g = guardados.iter().find(|g| g["objectiveId"].as_str() == Some(oid));
            objetivos.push(Objetivo {
                texto: o["texto"].as_str().unwrap_or(oid).to_string(),
                detalle: o["detalle"].as_str().unwrap_or("").to_string(),
                estado: g.and_then(|g| g["objectiveState"].as_i64()).map_or("pendiente", estado_objetivo),
            });
        }
        for g in &guardados {
            let oid = g["objectiveId"].as_str().unwrap_or("");
            if !c["objetivos"].as_array().into_iter().flatten().any(|o| o["id"].as_str() == Some(oid)) {
                objetivos.push(Objetivo {
                    texto: g["objectiveDescription"].as_str().unwrap_or(oid).to_string(),
                    detalle: g["objectiveDetails"].as_str().unwrap_or("").to_string(),
                    estado: estado_objetivo(g["objectiveState"].as_i64().unwrap_or(1)),
                });
            }
        }

        let mut requisitos = vec![];
        if est == "sin_empezar" {
            for r in c["requisitos"].as_array().into_iter().flatten() {
                let no = r["no"].as_bool().unwrap_or(false);
                let mision = r["mision"].as_str().unwrap_or("");
                if mision == id {
                    continue;
                }
                let pj = r["personaje"].as_str().unwrap_or("alguien");
                let (texto, cumple): (String, Option<bool>) = match r["tipo"].as_str().unwrap_or("") {
                    "QuestState" => {
                        let m = r["estados"].as_i64().unwrap_or(0);
                        (format!("Misión «{}» {}", nombre_de(mision), texto_estados(m)), Some(estado_de(mision) & m != 0))
                    }
                    "QuestTag" => {
                        let marca = r["marca"].as_str().unwrap_or("");
                        let tiene = r["tiene"].as_bool().unwrap_or(true);
                        let hay = buscar(mision).and_then(|q| q["tags"].as_array()).is_some_and(|t| t.iter().any(|x| x.as_str() == Some(marca)));
                        (format!("En «{}»: {}«{marca}»", nombre_de(mision), if tiene { "tener " } else { "no tener " }), Some(hay == tiene))
                    }
                    "QuestHistory" => (format!("Que pase un tiempo (unos {} cambios de zona) desde «{}»", r["escenas"].as_i64().unwrap_or(0), nombre_de(mision)), None),
                    "QuestVariable" => {
                        let var = r["variable"].as_str().unwrap_or("");
                        let quiere = r["valor"].as_str().unwrap_or("");
                        let actual = buscar(mision).and_then(|q| {
                            let k = q["variables"]["keys"].as_array()?;
                            let i = k.iter().position(|x| x.as_str() == Some(var))?;
                            q["variables"]["values"].get(i).map(|v| v.as_str().map(String::from).unwrap_or(v.to_string()))
                        });
                        (format!("En «{}», {var} = {quiere} (ahora {})", nombre_de(mision), actual.clone().unwrap_or("0".into())), Some(actual.as_deref() == Some(quiere)))
                    }
                    "Party" => (format!("Llevar a {pj} en el grupo"), Some(grupo.contains(&pj))),
                    "Time" => {
                        let d = r["dia"].as_f64().unwrap_or(0.0);
                        (format!("Llegar al día {d}"), Some(dia >= d))
                    }
                    "Character" => (format!("Que {pj} esté presente"), None),
                    "CharacterRelationship" => (format!("Tener buena relación con {pj}"), None),
                    "CharacterIsLewded" => ("Una condición de una escena para adultos".into(), None),
                    "Scene" => (format!("Ir a la zona {}", r["escena"].as_str().unwrap_or("?")), None),
                    "Random" => (format!("Suerte: {}% de probabilidad al entrar", (r["azar"].as_f64().unwrap_or(0.0) * 100.0).round()), None),
                    "SpokenTo" => ("Haber hablado con alguien antes".into(), None),
                    "CinematicUnlocked" => ("Haber visto una escena concreta".into(), None),
                    "GameUnlocked" => ("Una parte del juego desbloqueada".into(), None),
                    "And" | "Or" => continue,
                    otro => (format!("Condición del juego: {otro}"), None),
                };
                let (texto, cumple) = if no { (format!("NO: {texto}"), cumple.map(|c| !c)) } else { (texto, cumple) };
                requisitos.push(Requisito { texto, cumple });
            }
        }

        misiones.push(Mision {
            nombre: c["nombre"].as_str().unwrap_or(&id).to_string(),
            descripcion: c["descripcion"].as_str().unwrap_or("").to_string(),
            estado: est,
            interna: objetivos.is_empty(),
            mecenas: c["mecenas"].as_bool().unwrap_or(false),
            objetivos,
            requisitos,
            empieza_en: c["empieza_en"].as_array().into_iter().flatten().filter_map(|x| x.as_str().map(String::from)).collect(),
            marcas,
            id,
        });
    }
    // Primero las que llevas, luego las que faltan, luego las hechas.
    let orden = |e: &str| match e {
        "en_curso" => 0,
        "sin_empezar" => 1,
        "fallida" => 2,
        _ => 3,
    };
    misiones.sort_by_key(|m| (m.interna, orden(m.estado)));
    let cuenta = |e: &str| misiones.iter().filter(|m| !m.interna && m.estado == e).count();
    Informe {
        juego: "Price for Freedom".into(),
        dia,
        hechas: cuenta("hecha"),
        en_curso: cuenta("en_curso"),
        sin_empezar: cuenta("sin_empezar"),
        fallidas: cuenta("fallida"),
        misiones,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[ignore]
    fn misiones_pff_real() {
        let ruta = std::env::var("REX_PFF").expect("REX_PFF");
        let estado = super::super::perfiles::estado_pff(&std::fs::read(ruta).unwrap()).unwrap();
        let inf = super::informe(&estado);
        println!("hechas {} en curso {} sin empezar {} fallidas {}", inf.hechas, inf.en_curso, inf.sin_empezar, inf.fallidas);
        for m in inf.misiones.iter().filter(|m| !m.interna).take(12) {
            println!("[{}] {} · {} objetivos", m.estado, m.nombre, m.objetivos.len());
            for r in &m.requisitos {
                println!("    {:?} {}", r.cumple, r.texto);
            }
        }
        assert!(inf.en_curso > 0);
    }
}
