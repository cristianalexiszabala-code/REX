//! Pruebas de los textos nuevos de MV/MZ: una por cada caso, y que lo demás no se toque.
use super::*;
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

fn carpeta(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rex_rpg_{nombre}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn mapa(lista: Value) -> Value {
    json!({"events": [null, {"pages": [{"list": lista}]}]})
}

fn textos(v: &[Linea]) -> Vec<&str> {
    v.iter().map(|l| l.texto.as_str()).collect()
}

/// Escribe el mapa, lo traduce todo con «ES …» y devuelve los parámetros de los comandos.
fn traducir(nombre: &str, json: &Value, tr: &dyn Fn(&str) -> Option<String>) -> (usize, Value) {
    let d = carpeta(nombre);
    fs::write(d.join("Map001.json"), json.to_string()).unwrap();
    let c = comparados(&d);
    let n = reescribir(&d.join("Map001.json"), "Map001.json", &c, tr).unwrap();
    let v = serde_json::from_str(&fs::read_to_string(d.join("Map001.json")).unwrap()).unwrap();
    let _ = fs::remove_dir_all(&d);
    (n, v)
}

fn p(v: &Value, i: usize, resto: &str) -> String {
    v.pointer(&format!("/events/1/pages/0/list/{i}/parameters/{resto}")).unwrap().as_str().unwrap().into()
}

#[test]
fn un_json_roto_no_tumba_todo() {
    let d = carpeta("roto");
    fs::write(d.join("Items.json"), json!([null, {"name": "Magic potion"}]).to_string()).unwrap();
    fs::write(d.join("Plugin.json"), "// comentario\n{}").unwrap();
    fs::write(d.join("Empty.json"), "").unwrap();
    let (v, saltados) = extraer_todo(&d).unwrap();
    assert_eq!(textos(&v), ["Magic potion"]);
    assert_eq!(saltados, ["Empty.json", "Plugin.json"]);
    assert_eq!(reescribir(&d.join("Plugin.json"), "Plugin.json", &Default::default(), &|_| None).unwrap(), 0);
    assert_eq!(fs::read_to_string(d.join("Plugin.json")).unwrap(), "// comentario\n{}");
    fs::remove_file(d.join("Items.json")).unwrap();
    assert!(extraer_todo(&d).is_err());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn busca_data_mas_adentro_y_sin_mayusculas() {
    let d = carpeta("data");
    let poner = |r: &str| {
        fs::create_dir_all(d.join(r)).unwrap();
        fs::write(d.join(r).join("system.JSON"), "{}").unwrap();
    };
    poner("node_modules/x/data");
    poner("Juego/data_original_REX");
    assert_eq!(carpeta_data(&d), None);
    poner("a/b/c/Data");
    assert_eq!(carpeta_data(&d), Some(d.join("a/b/c/Data")));
    poner("Game/WWW/data");
    assert_eq!(carpeta_data(&d), Some(d.join("Game/WWW/data")));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn textos_dentro_de_scripts() {
    let m = mapa(json!([
        {"code": 355, "parameters": ["$gameMessage.add(\"Hello \\\\C[1]friend\");"]},
        {"code": 655, "parameters": ["$gameMessage.setSpeakerName('Old Man'); $gameMessage.setChoices([\"Go north\", x, 'Go ' + y, \"Stay here\"], 0);"]},
        {"code": 655, "parameters": ["$gameActors.actor($v(1)).setNickname(\"The Brave\"); $gameVariables.setValue(f(1, 2), \"A red key\");"]},
        {"code": 655, "parameters": ["$gameMessage.add(\"a\" + b); $gameMessage.add(`x ${y}`); this.log(\"Do not touch\"); // $gameMessage.add(\"no\")"]},
    ]));
    let v = extraer_archivo("Map001.json", &m);
    assert_eq!(textos(&v), ["Hello \\C[1]friend", "Old Man", "Go north", "Stay here", "The Brave", "A red key"]);
    assert!(v.iter().all(|l| l.seccion == "Guiones"));
    let (n, r) = traducir("scripts", &m, &|t| Some(format!("ES \"{t}\" it's\nok")));
    assert_eq!(n, 6);
    assert_eq!(p(&r, 0, "0"), r#"$gameMessage.add("ES \"Hello \\C[1]friend\" it's\nok");"#);
    assert!(p(&r, 1, "0").contains(r#"setSpeakerName('ES "Old Man" it\'s\nok'); $gameMessage.setChoices(["ES \"Go north\" it's\nok", x, 'Go ' + y, "ES"#));
    assert_eq!(p(&r, 3, "0"), m["events"][1]["pages"][0]["list"][3]["parameters"][0].as_str().unwrap());
}

#[test]
fn variable_con_script() {
    let m = mapa(json!([
        {"code": 122, "parameters": [1, 1, 0, 4, "\"The old tower\""]},
        {"code": 122, "parameters": [1, 1, 0, 4, "\"sword\""]},
        {"code": 122, "parameters": [1, 1, 0, 4, "'a b' + c"]},
        {"code": 122, "parameters": [1, 1, 0, 0, 5]},
    ]));
    assert_eq!(textos(&extraer_archivo("Map001.json", &m)), ["The old tower"]);
    let (_, r) = traducir("var", &m, &|_| Some("La torre".into()));
    assert_eq!(p(&r, 0, "4"), "\"La torre\"");
    assert_eq!(p(&r, 2, "4"), "'a b' + c");
}

#[test]
fn lo_que_se_compara_no_se_toca() {
    let m = mapa(json!([
        {"code": 355, "parameters": ["$gameVariables.setValue(1, \"Red door\"); $gameVariables.setValue(2, \"Blue door\"); $gameVariables.setValue(3, \"Free text here\");"]},
        {"code": 111, "parameters": [12, "$gameVariables.value(1) === 'Red door'"]},
        {"code": 122, "parameters": [1, 1, 0, 4, "\"Blue door\""]},
        {"code": 355, "parameters": ["if ($gameVariables.value(2)"]},
        {"code": 655, "parameters": ["  == \"Blue door\") this.go();"]},
    ]));
    let d = carpeta("comp");
    fs::write(d.join("Map001.json"), m.to_string()).unwrap();
    assert_eq!(textos(&extraer(&d).unwrap()), ["Free text here"]);
    let _ = fs::remove_dir_all(&d);
    let (n, r) = traducir("comp2", &m, &|_| Some("X".into()));
    assert_eq!(n, 1);
    assert!(p(&r, 0, "0").contains("\"Red door\"") && p(&r, 0, "0").contains("\"Blue door\""));
}

#[test]
fn comandos_de_plugin_mv() {
    let m = mapa(json!([
        {"code": 356, "parameters": ["D_TEXT Chapter one \\V[2] 32"]},
        {"code": 356, "parameters": ["GabText You got it"]},
        {"code": 356, "parameters": ["D_TEXT_SETTING ALIGN center"]},
        {"code": 356, "parameters": ["PlaySound big bell"]},
    ]));
    assert_eq!(textos(&extraer_archivo("Map001.json", &m)), ["Chapter one \\V[2]", "You got it"]);
    let (_, r) = traducir("mv", &m, &|_| Some("Uno\ndos".into()));
    assert_eq!(p(&r, 0, "0"), "D_TEXT Uno dos 32");
    assert_eq!(p(&r, 1, "0"), "GabText Uno dos");
    assert_eq!(p(&r, 3, "0"), "PlaySound big bell");
}

#[test]
fn argumentos_json_de_mz() {
    let dentro = json!([json!({"Text:str": "Find the ring", "Icon File:str": "my big ring", "Help:json": "\"Two words\""}).to_string()]).to_string();
    let m = mapa(json!([{"code": 357, "parameters": ["VisuMZ", "Cmd", "", {"Choices:arraystruct": dentro, "Text Help": dentro, "title": "Plain title", "id": "[1,2]"}]}]));
    let v = extraer_archivo("Map001.json", &m);
    assert_eq!(textos(&v), ["Find the ring", "Two words", "Find the ring", "Two words", "Plain title"]);
    let (n, r) = traducir("mz", &m, &|t| Some(format!("ES {t}")));
    assert_eq!(n, 5);
    let lista: Vec<String> = serde_json::from_str(&p(&r, 0, "3/Text Help")).unwrap();
    let ficha: Value = serde_json::from_str(&lista[0]).unwrap();
    assert_eq!(ficha, json!({"Text:str": "ES Find the ring", "Icon File:str": "my big ring", "Help:json": "\"ES Two words\""}));
    assert_eq!(p(&r, 0, "3/title"), "ES Plain title");
    assert_eq!(p(&r, 0, "3/id"), "[1,2]");
}

#[test]
fn notas_con_texto() {
    let nota = "<Help Description>\nDeals fire damage\nto all foes.\n</Help Description>\n<Price: 20>\n<SGDescription:A hot blade>\n<SG説明:熱い刃>\n<Custom Effect>\nvalue += user.atk\n</Custom Effect>";
    let d = carpeta("notas");
    let f = d.join("Weapons.json");
    fs::write(&f, json!([null, {"name": "", "description": "", "note": nota}]).to_string()).unwrap();
    let v = extraer(&d).unwrap();
    assert_eq!(textos(&v), ["Deals fire damage\nto all foes.", "A hot blade", "熱い刃"]);
    let tr = |t: &str| Some(if t == "A hot blade" { "Una <hoja>".into() } else { format!("ES {t}") });
    assert_eq!(reescribir(&f, "Weapons.json", &Default::default(), &tr).unwrap(), 2);
    let r: Value = serde_json::from_str(&fs::read_to_string(&f).unwrap()).unwrap();
    assert_eq!(r[1]["note"], nota.replace("Deals fire", "ES Deals fire").replace("熱い刃", "ES 熱い刃"));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn quien_habla_en_mv() {
    let m = mapa(json!([
        {"code": 401, "parameters": ["\\n<Villager>Hello there,"]},
        {"code": 401, "parameters": ["my friend."]},
        {"code": 0, "parameters": []},
        {"code": 401, "parameters": ["\\NC<Old Bob>"]},
        {"code": 401, "parameters": ["Good day to you."]},
        {"code": 0, "parameters": []},
        {"code": 401, "parameters": ["【Alice】"]},
        {"code": 401, "parameters": ["Who are you?"]},
    ]));
    let v = extraer_archivo("Map001.json", &m);
    assert_eq!(textos(&v), ["Villager", "Hello there, my friend.", "Old Bob", "Good day to you.", "【Alice】", "Who are you?"]);
    assert_eq!(v[1].hablante.as_deref(), Some("Villager"));
    assert_eq!(v[5].hablante.as_deref(), Some("Alice"));
    assert_eq!(super::super::pistas::terminos(&v), ["Villager", "Old Bob", "Alice"]);
    let (_, r) = traducir("habla", &m, &|t| {
        Some(match t {
            "Villager" => "Aldeano",
            "Hello there, my friend." => "Hola, amigo.",
            "Old Bob" => "Viejo Bob",
            "Good day to you." => "Buen día.",
            _ => return None,
        }.into())
    });
    assert_eq!(p(&r, 0, "0"), "\\n<Aldeano>Hola, amigo.");
    assert_eq!(p(&r, 1, "0"), "");
    assert_eq!(p(&r, 3, "0"), "\\NC<Viejo Bob>");
    assert_eq!(p(&r, 4, "0"), "Buen día.");
}

#[test]
fn lo_desconocido_queda_identico() {
    let m = mapa(json!([
        {"code": 355, "parameters": ["this.doSomething(\"Some words here\");"]},
        {"code": 655, "parameters": ["var s = 'More words here';"]},
        {"code": 356, "parameters": ["ShowThing Big red thing"]},
        {"code": 357, "parameters": ["P", "c", "", {"filename": "my big file", "data": "{\"Switch Text\": \"not this one\"}"}]},
        {"code": 122, "parameters": [1, 1, 0, 4, "foo(\"two words\")"]},
    ]));
    let d = carpeta("igual");
    let f = d.join("Map001.json");
    let antes = m.to_string();
    fs::write(&f, &antes).unwrap();
    assert!(extraer(&d).unwrap().is_empty());
    assert_eq!(reescribir(&f, "Map001.json", &Default::default(), &|_| Some("X".into())).unwrap(), 0);
    assert_eq!(fs::read_to_string(&f).unwrap(), antes);
    let _ = fs::remove_dir_all(&d);
}
