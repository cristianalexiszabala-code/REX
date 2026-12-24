use super::super::{aplicar_en, copiar_carpeta, reaplicar, respaldo_de, rpgmaker};
use super::*;

fn base(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rex_corregir_{nombre}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

fn mv(raiz: &Path) -> PathBuf {
    fs::create_dir_all(raiz.join("www/data")).unwrap();
    fs::create_dir_all(raiz.join("www/js")).unwrap();
    fs::write(raiz.join("www/data/System.json"), json!({"gameTitle": "Forest"}).to_string()).unwrap();
    fs::write(raiz.join("www/data/Map001.json"), json!({"events": [null, {"pages": [{"list": [{"code": 401, "parameters": ["The door is locked."]}]}]}]}).to_string()).unwrap();
    fs::write(raiz.join("www/js/plugins.js"), "var $plugins =\n[\n{\"name\":\"A\",\"status\":true,\"description\":\"\",\"parameters\":{}}\n];\n").unwrap();
    rpgmaker::carpeta_data(raiz).unwrap()
}

fn correccion(f: &Path, o: &str, a: &str, t: &str) {
    fs::write(f, json!({"origen": "en", "destino": "es", "lista": [{"o": o, "a": a, "t": t}]}).to_string()).unwrap();
}

#[test]
fn mv_aplica_corrige_y_deshace() {
    let raiz = base("mv");
    let data = mv(&raiz);
    let original = fs::read(raiz.join("www/js/plugins.js")).unwrap();
    let m = Memoria::abrir(&raiz.join("m.sqlite")).unwrap();
    m.guardar("en", "es", "The door is locked.", "La puerta está cerrada.", "local").unwrap();
    aplicar_en(&data, &m, "en", "es").unwrap();
    let dir = raiz.join("www/js/plugins");
    assert!(dir.join("REX_Corregir.js").is_file());
    assert!(fs::read_to_string(dir.join(MAPA)).unwrap().contains("La puerta está cerrada."));
    let pj = fs::read_to_string(raiz.join("www/js/plugins.js")).unwrap();
    assert!(pj.find("REX_Ajuste").unwrap() < pj.find("REX_Corregir").unwrap());

    let hechas = dir.join(HECHAS);
    correccion(&hechas, "The door is locked.", "La puerta está cerrada.", "Está con llave.");
    assert_eq!(archivo(&raiz), Some(hechas.clone()));
    assert_eq!(archivo(&raiz.join("www")), Some(hechas.clone()));
    let c = importar(&raiz, &m).unwrap();
    assert_eq!(c.cuantas, 1);
    aplicar_en(&data, &m, "en", "es").unwrap();
    c.borrar();
    assert!(!hechas.exists());
    assert!(fs::read_to_string(data.join("Map001.json")).unwrap().contains("Está con llave."));
    // Traducir otra vez no pisa lo corregido a mano.
    m.guardar("en", "es", "The door is locked.", "Otra.", "local").unwrap();
    m.guardar_muchos("en", "es", &[("The door is locked.".into(), "Otra.".into())], "catalogo").unwrap();
    assert_eq!(m.buscar("en", "es", "The door is locked.").as_deref(), Some("Está con llave."));
    assert_eq!(m.quien("en", "es", "The door is locked.").as_deref(), Some("manual"));

    copiar_carpeta(&respaldo_de(&data), &data).unwrap();
    crate::traduccion::ajuste::quitar_ajuste(&data);
    quitar(&Destino::Rpg(data.clone()));
    assert_eq!(fs::read(raiz.join("www/js/plugins.js")).unwrap(), original);
    assert!(!dir.join("REX_Corregir.js").exists() && !dir.join(MAPA).exists());
    let _ = fs::remove_dir_all(&raiz);
}

/// Corregir, que REX lo guarde al abrirse, y luego «Volver a como estaba» dentro del juego.
#[test]
fn volver_a_como_estaba_tambien_en_la_memoria() {
    let raiz = base("volver");
    mv(&raiz);
    fs::create_dir_all(raiz.join("www/js/plugins")).unwrap();
    let f = raiz.join("www/js/plugins").join(HECHAS);
    let m = Memoria::abrir(&raiz.join("m.sqlite")).unwrap();
    m.guardar("en", "es", "Hi", "Hola", "local").unwrap();
    for (o, a) in [("Hi", "Hola"), ("Bye", "Bye")] {
        correccion(&f, o, a, "Mía");
        importar(&raiz, &m).unwrap();
        assert_eq!(m.buscar("en", "es", o).as_deref(), Some("Mía"));
        correccion(&f, o, a, a);
        importar(&raiz, &m).unwrap();
    }
    assert_eq!(m.buscar("en", "es", "Hi").as_deref(), Some("Hola"));
    assert_eq!(m.buscar("en", "es", "Bye"), None);
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn danado_no_falla_ni_se_borra() {
    let raiz = base("danado");
    mv(&raiz);
    fs::create_dir_all(raiz.join("www/js/plugins")).unwrap();
    let f = raiz.join("www/js/plugins").join(HECHAS);
    fs::write(&f, "{roto").unwrap();
    let m = Memoria::abrir(&raiz.join("m.sqlite")).unwrap();
    assert!(importar(&raiz, &m).is_none() && f.exists());
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn tyrano_y_renpy_quedan_como_estaban() {
    let raiz = base("tyr");
    fs::create_dir_all(raiz.join("data/scenario")).unwrap();
    let html = "<html>\n<body>\n<div></div>\n</body>\n</html>\n";
    fs::write(raiz.join("index.html"), html).unwrap();
    let d = Destino::Tyrano(raiz.clone());
    poner(&d, "ja", "es", &Anotador::default());
    poner(&d, "ja", "es", &Anotador::default());
    assert_eq!(fs::read_to_string(raiz.join("index.html")).unwrap().matches(TYRANO_ARCHIVO).count(), 1);
    assert!(d.puesto());
    quitar(&d);
    assert_eq!(fs::read_to_string(raiz.join("index.html")).unwrap(), html);
    assert!(!d.puesto() && !raiz.join("data/others").join(MAPA).exists());

    let game = raiz.join("game");
    fs::create_dir_all(&game).unwrap();
    let r = Destino::RenPy(game.clone());
    poner(&r, "en", "es", &Anotador::default());
    assert!(r.puesto() && game.join(RPY_IDIOMAS).is_file());
    quitar(&r);
    assert_eq!(fs::read_dir(&game).unwrap().count(), 0);
    let _ = fs::remove_dir_all(&raiz);
}

#[test]
fn al_dia_no_instala_y_la_tecla_no_parece_actualizacion() {
    assert_eq!((tecla_si("F8"), tecla_si("Ctrl+F8"), tecla_si("Insert")), ("F6", "F8", "F8"));
    let raiz = base("dia");
    let data = mv(&raiz);
    poner_al_dia_con(&raiz, "F6");
    assert!(!raiz.join("www/js/plugins/REX_Corregir.js").exists());
    let antes = reaplicar::foto(&raiz);
    poner_en(&Destino::Rpg(data), "en", "es", &Anotador::default(), "F8").unwrap();
    let huellas = raiz.with_extension("huellas.json");
    let carpeta = raiz.to_string_lossy().to_string();
    reaplicar::anotar(&huellas, &carpeta, "en", "es", &antes);
    poner_al_dia_con(&raiz, "F6");
    let js = fs::read_to_string(raiz.join("www/js/plugins/REX_Corregir.js")).unwrap();
    assert!(js.contains(r#""n":"F6""#));
    assert!(reaplicar::revisar(&huellas, &[carpeta]).is_empty());
    let _ = fs::remove_file(&huellas);
    let _ = fs::remove_dir_all(&raiz);
}
