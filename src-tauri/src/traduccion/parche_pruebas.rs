use super::*;
use rex_parche_nucleo::instalar::{aplicar, quitar, Estado};
use serde_json::json;

fn pon(p: PathBuf, t: impl AsRef<[u8]>) { fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, t).unwrap(); }
fn lee(p: PathBuf) -> String { fs::read_to_string(p).unwrap() }

/// Hace el parche de `mio` (ya traducido), lo pone en `amigo` (sin traducir) y devuelve el parche.
fn compartir(d: &Path, tmp: &Path) -> contenedor::Parche {
    let mio = d.join("mio");
    let j = juego_de(&mio.to_string_lossy()).unwrap();
    let (raiz, mut r) = receta(&j, &mio, tmp).unwrap();
    assert_eq!(raiz, mio);
    r.anclas = crear::anclas(&raiz, &HashSet::new());
    let salida = d.join("p.rexparche");
    crear::crear(r, None, &salida, &|_, _| {}).unwrap();
    let p = contenedor::abrir(&salida).unwrap();
    let rev = instalar::comprobar(&p.ficha, &d.join("amigo"), &|_, _| {}).unwrap();
    assert_eq!(rev.estado, Estado::Listo);
    aplicar(&p, &d.join("amigo"), false, &|_, _| {}).unwrap();
    p
}
fn foto(d: &Path) -> Vec<(String, Vec<u8>)> { todos(d).into_iter().map(|r| (r.clone(), fs::read(d.join(r)).unwrap())).collect() }

#[test]
fn rpg_maker_queda_igual_en_el_pc_del_amigo() {
    let t = Tmp::nuevo().unwrap();
    let d = t.0.clone();
    for q in ["mio", "amigo"] {
        let w = d.join(q).join("www");
        pon(d.join(q).join("Game.exe"), "MZ");
        pon(w.join("data/System.json"), json!({"gameTitle": "The Lost Forest", "terms": {"commands": ["Fight"]}}).to_string());
        pon(w.join("data/Map001.json"), json!({"displayName": "Dark Forest", "events": []}).to_string());
        pon(w.join("js/plugins.js"), "var $plugins =\n[\n{\"name\":\"A\",\"status\":true,\"description\":\"\",\"parameters\":{\"Help Text\":\"Open the old door\"}}\n];\n");
    }
    let m = Memoria::abrir(&d.join("m.sqlite")).unwrap();
    m.guardar("en", "es", "Dark Forest", "Bosque Oscuro", "deepl").unwrap();
    m.guardar("en", "es", "Open the old door", "Abre la puerta vieja", "deepl").unwrap();
    assert_eq!(m.quien("en", "es", "Dark Forest").and_then(|p| bonito(&p)).as_deref(), Some("DeepL"));
    let antes = foto(&d.join("amigo"));
    let data = super::super::rpgmaker::carpeta_data(&d.join("mio")).unwrap();
    assert!(receta(&Juego::Rpg(data.clone()), &d.join("mio"), &d).err().unwrap().contains("todavía no"));
    super::super::aplicar_en(&data, &m, "en", "es").unwrap();
    let p = compartir(&d, &d);
    assert!(p.ficha.archivos.iter().all(|a| !a.ruta.ends_with("System.json")), "lo que no cambió no viaja");
    for f in ["www/data/Map001.json", "www/js/plugins/REX_Ajuste.js"] { assert_eq!(lee(d.join("amigo").join(f)), lee(d.join("mio").join(f))); }
    let (_, a, _) = crate::plugins_js::leer_plugins(&d.join("amigo/www/js/plugins.js")).unwrap();
    let (_, mut b, _) = crate::plugins_js::leer_plugins(&d.join("mio/www/js/plugins.js")).unwrap();
    // El corrector de frases (F8) no va en el parche.
    b.retain(|p| p["name"] != "REX_Corregir");
    assert!(!d.join("amigo/www/js/plugins/REX_Corregir.js").exists());
    assert_eq!(a, b);
    assert_eq!(a[0]["parameters"]["Help Text"], "Abre la puerta vieja");
    quitar(&d.join("amigo")).unwrap();
    assert_eq!(foto(&d.join("amigo")), antes);
}

#[test]
fn renpy_y_tyrano() {
    let t = Tmp::nuevo().unwrap();
    let d = t.0.join("renpy");
    for q in ["mio", "amigo"] {
        pon(d.join(q).join("Novela.exe"), "MZ");
        pon(d.join(q).join("game/script.rpy"), "label start:\n    \"Hi there.\"\n");
    }
    let Juego::RenPy(j) = juego_de(&d.join("mio").to_string_lossy()).unwrap() else { panic!() };
    j.aplicar(&|t| (t == "Hi there.").then(|| "Hola.".into())).unwrap();
    let antes = foto(&d.join("amigo"));
    compartir(&d, &d);
    assert!(lee(d.join("amigo/game/rex_traduccion.json")).contains("Hola."));
    pon(d.join("amigo/game/zzz_rex_traductor.rpyc"), "lo crea Ren'Py");
    quitar(&d.join("amigo")).unwrap();
    assert_eq!(foto(&d.join("amigo")), antes);

    let d = t.0.join("tyrano");
    for q in ["mio", "amigo"] { pon(d.join(q).join("data/scenario/first.ks"), "*start\nHello friend[p]\n"); }
    let Juego::Novela(j) = juego_de(&d.join("mio").to_string_lossy()).unwrap() else { panic!() };
    j.aplicar(&|t| t.contains("Hello").then(|| "Hola amigo".into())).unwrap();
    let antes = foto(&d.join("amigo"));
    compartir(&d, &d);
    assert!(lee(d.join("amigo/data/scenario/first.ks")).contains("Hola amigo"));
    quitar(&d.join("amigo")).unwrap();
    assert_eq!(foto(&d.join("amigo")), antes);
}

#[test]
fn unity_sale_sin_la_clave_de_rex() {
    let t = Tmp::nuevo().unwrap();
    let d = t.0.clone();
    for q in ["mio", "amigo"] {
        pon(d.join(q).join("Juego.exe"), "MZ");
        pon(d.join(q).join("Juego_Data/Managed/Assembly-CSharp.dll"), "x");
        pon(d.join(q).join("Juego_Data/globalgamemanagers"), "x");
    }
    let m = d.join("mio");
    pon(m.join("winhttp.dll"), "a");
    pon(m.join("BepInEx/core/BepInEx.dll"), "b");
    pon(m.join("BepInEx/plugins/XUnity.AutoTranslator/XUnity.dll"), "c");
    pon(m.join("BepInEx/LogOutput.log"), "no va");
    pon(m.join("BepInEx/cache/otra"), "no va");
    pon(m.join(unity::CONFIG), "[Service]\r\nEndpoint=CustomTranslate\r\n[Custom]\r\nUrl=http://127.0.0.1:47917/xunity/secreto\r\n");
    pon(m.join("BepInEx/Translation/es/Text/_AutoGeneratedTranslations.txt"), "はい=Sí\r\n");
    pon(m.join(unity::LISTA), json!({"archivos": ["winhttp.dll", "BepInEx/core/BepInEx.dll", "BepInEx/plugins/XUnity.AutoTranslator/XUnity.dll", unity::CONFIG], "carpetas": ["BepInEx"], "respaldos": []}).to_string());
    let antes = foto(&d.join("amigo"));
    let p = compartir(&d, &d);
    assert!(p.ficha.trae_programas());
    let c = lee(d.join("amigo").join(unity::CONFIG));
    assert!(!c.contains("secreto") && !c.contains("CustomTranslate"), "{c}");
    assert!(d.join("amigo/BepInEx/Translation/es/Text/_AutoGeneratedTranslations.txt").is_file() && !d.join("amigo/BepInEx/cache").exists());
    pon(d.join("amigo/BepInEx/LogOutput.log"), "creado al jugar");
    quitar(&d.join("amigo")).unwrap();
    assert_eq!(foto(&d.join("amigo")), antes);
}
