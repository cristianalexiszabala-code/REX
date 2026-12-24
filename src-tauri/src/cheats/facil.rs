//! Partidas de RPG Maker MV/MZ como «ficha» (secciones con números), para el modo
//! «Partida guardada» del menú de trucos. Es lo mismo que cambia el editor de Guardados.
//! Autor: CAZU.

use super::perfiles::{Campo, Ficha, Seccion};
use super::rpgmaker::{Cambios, Estado, Objeto, Personaje, Valor};
use serde_json::Value;
use std::collections::HashMap;

const MAX: f64 = 99_999_999.0;

fn campo(clave: String, nombre: String, valor: f64, min: f64, max: f64) -> Campo {
    Campo { clave, nombre, valor, min: min.min(valor), max: max.max(valor), entero: valor.fract() == 0.0 }
}

fn si_no(clave: String, nombre: String, v: bool) -> Campo {
    Campo { clave, nombre, valor: v as u8 as f64, min: 0.0, max: 1.0, entero: true }
}

fn con_numero(id: impl std::fmt::Display, nombre: &str) -> String {
    if nombre.trim().is_empty() { format!("{id} (sin nombre)") } else { nombre.to_string() }
}

pub fn ficha(e: &Estado) -> Ficha {
    let mut s = vec![Seccion {
        titulo: "💰 Dinero y grupo".into(),
        explica: "El dinero y, de cada personaje, su nivel, vida y magia actuales.".into(),
        campos: vec![campo("oro".into(), "Oro".into(), e.oro as f64, 0.0, MAX)],
    }];
    for p in &e.personajes {
        let (i, n) = (p.indice, con_numero(p.indice, &p.nombre));
        s[0].campos.push(campo(format!("niv:{i}"), format!("{n} › Nivel"), p.nivel as f64, 1.0, 99.0));
        s[0].campos.push(campo(format!("hp:{i}"), format!("{n} › Vida (HP)"), p.hp as f64, 1.0, 9999.0));
        s[0].campos.push(campo(format!("mp:{i}"), format!("{n} › Magia (MP)"), p.mp as f64, 0.0, 9999.0));
    }
    for (tipo, titulo) in [("objeto", "🎒 Objetos"), ("arma", "⚔ Armas"), ("armadura", "🛡 Armaduras")] {
        s.push(Seccion {
            titulo: titulo.into(),
            explica: "Cuántos tienes de cada uno. Con 0 no lo tienes: pon 1 o más para dártelo.".into(),
            campos: e
                .objetos
                .iter()
                .filter(|o| o.tipo == tipo)
                .map(|o| campo(format!("obj:{tipo}:{}", o.id), con_numero(o.id, &o.nombre), o.cantidad as f64, 0.0, 9999.0))
                .collect(),
        });
    }
    for p in &e.personajes {
        let Some(h) = &p.habilidades else { continue };
        s.push(Seccion {
            titulo: format!("✨ Habilidades de {}", con_numero(p.indice, &p.nombre)),
            explica: "Marca las que quieres que sepa.".into(),
            campos: e.habilidades_bd.iter().map(|(id, n)| si_no(format!("hab:{}:{id}", p.indice), n.clone(), h.contains(id))).collect(),
        });
    }
    let variable = |v: &Valor| {
        let n = if v.valor.is_null() { 0.0 } else { v.valor.as_f64()? };
        Some(campo(format!("var:{}", v.id), con_numero(v.id, &v.nombre), n, -MAX, MAX))
    };
    let (amor, otras): (Vec<&Valor>, Vec<&Valor>) = e.variables.iter().partition(|v| e.relaciones.contains(&v.id));
    s.push(Seccion {
        titulo: "💗 Relaciones".into(),
        explica: "Afecto, confianza y otras relaciones con los personajes.".into(),
        campos: amor.into_iter().filter_map(variable).collect(),
    });
    s.push(Seccion {
        titulo: "🔢 Variables del juego".into(),
        explica: "Números que usa la historia. Cambia solo los que entiendas por su nombre.".into(),
        campos: otras.into_iter().filter_map(variable).collect(),
    });
    s.push(Seccion {
        titulo: "🔘 Interruptores".into(),
        explica: "Cosas que ya pasaron (marcado) o no. Cambiarlos puede romper la historia.".into(),
        campos: e.interruptores.iter().map(|v| si_no(format!("int:{}", v.id), con_numero(v.id, &v.nombre), v.valor.as_bool().unwrap_or(false))).collect(),
    });
    s.retain(|x| !x.campos.is_empty());
    Ficha { perfil: "RPG Maker".into(), secciones: super::unity::con_comunes(s) }
}

/// De los números cambiados en la ficha al formato del editor de RPG Maker.
pub fn cambios(e: &Estado, c: &HashMap<String, f64>) -> Cambios {
    let mut r = Cambios::default();
    let mut gente: HashMap<usize, Personaje> = HashMap::new();
    for (clave, &v) in c {
        let mut p = clave.splitn(3, ':');
        let (que, a, b) = (p.next().unwrap_or(""), p.next().unwrap_or(""), p.next().unwrap_or(""));
        let n = v.round() as i64;
        match que {
            "oro" => r.oro = Some(n),
            "obj" => r.objetos.extend(e.objetos.iter().filter(|o| o.tipo == a && o.id.to_string() == b).map(|o| Objeto { cantidad: n, ..o.clone() })),
            "var" | "int" => {
                let Ok(id) = a.parse::<usize>() else { continue };
                if que == "int" {
                    r.interruptores.push(Valor { id, nombre: String::new(), valor: Value::Bool(v != 0.0) });
                } else {
                    r.variables.push(Valor { id, nombre: String::new(), valor: if v.fract() == 0.0 { n.into() } else { v.into() } });
                }
            }
            "niv" | "hp" | "mp" | "hab" => {
                let Some(orig) = a.parse::<usize>().ok().and_then(|i| e.personajes.iter().find(|p| p.indice == i)) else { continue };
                // 0 / -1 / None = «no cambiar» para rpgmaker::aplicar.
                let g = gente.entry(orig.indice).or_insert_with(|| Personaje { nivel: 0, hp: 0, mp: -1, habilidades: None, ..orig.clone() });
                match que {
                    "niv" => g.nivel = n,
                    "hp" => g.hp = n,
                    "mp" => g.mp = n,
                    _ => {
                        let Ok(id) = b.parse::<u64>() else { continue };
                        let h = g.habilidades.get_or_insert_with(|| orig.habilidades.clone().unwrap_or_default());
                        h.retain(|x| *x != id);
                        if v != 0.0 {
                            h.push(id);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    r.personajes = gente.into_values().collect();
    r
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    fn estado() -> Estado {
        serde_json::from_value(json!({
            "oro": 120,
            "habilidades_bd": [[1, "Fuego"], [2, "Hielo"]],
            "relaciones": [2],
            "objetos": [{"tipo": "objeto", "id": 1, "nombre": "Poción", "cantidad": 3}, {"tipo": "arma", "id": 1, "nombre": "Espada", "cantidad": 0}],
            "personajes": [{"indice": 1, "nombre": "Reid", "nivel": 4, "hp": 50, "mp": 10, "habilidades": [1]}],
            "variables": [{"id": 1, "nombre": "Fama", "valor": 7}, {"id": 2, "nombre": "Amor de Ana", "valor": 5}, {"id": 3, "nombre": "Texto", "valor": "hola"}],
            "interruptores": [{"id": 9, "nombre": "Puerta", "valor": null}]
        }))
        .unwrap()
    }

    #[test]
    fn lo_comun_va_primero() {
        let f = ficha(&estado());
        assert!(f.secciones[0].titulo.contains("Lo más común"));
        assert!(f.secciones[0].campos[0].nombre.starts_with("💰 Dinero"));
        let claves: Vec<&str> = f.secciones.iter().flat_map(|s| &s.campos).map(|c| c.clave.as_str()).collect();
        for k in ["oro", "niv:1", "hp:1", "obj:arma:1", "hab:1:2", "var:1", "var:2", "int:9"] {
            assert!(claves.contains(&k), "{k}");
        }
        assert!(!claves.contains(&"var:3"), "un texto no se puede editar como número");
    }

    #[test]
    fn solo_cambia_lo_pedido() {
        let e = estado();
        let c = cambios(&e, &[("oro", 999.0), ("hab:1:2", 1.0), ("obj:arma:1", 1.0), ("var:1", 2.5), ("int:9", 1.0)].map(|(k, v)| (k.to_string(), v)).into());
        assert_eq!(c.oro, Some(999));
        let p = &c.personajes[0];
        assert_eq!((p.nivel, p.hp, p.mp, p.habilidades.clone()), (0, 0, -1, Some(vec![1, 2])));
        assert_eq!((c.objetos[0].tipo.as_str(), c.objetos[0].cantidad), ("arma", 1));
        assert_eq!(c.variables[0].valor, json!(2.5));
        assert_eq!(c.interruptores[0].valor, json!(true));
    }
}
