use super::{mundos::*, nbt::{self, *}, objetos};
use std::fs;
use std::path::{Path, PathBuf};

fn g(v: Vec<(&str, Tag)>) -> Tag { Tag::Grupo(Grupo(v.into_iter().map(|(k, t)| (k.as_bytes().to_vec(), t)).collect())) }
fn arch(t: Tag) -> Archivo { let Tag::Grupo(raiz) = t else { panic!() }; Archivo { nombre: vec![], raiz } }
fn carpeta(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("rex_mc_{n}_{}", std::process::id())).join("saves").join("Mi mundo"); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
fn java(p: PathBuf, t: Tag) { fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, escribir_java(&arch(t)).unwrap()).unwrap(); }
fn lee(p: PathBuf) -> Grupo { leer_java(&fs::read(p).unwrap()).unwrap().raiz }
fn pedir(s: &str) -> Cambios { serde_json::from_str(s).unwrap() }
fn jugador(dv: i32) -> Vec<(&'static str, Tag)> {
    vec![("DataVersion", Tag::Int(dv)), ("XpLevel", Tag::Int(3)), ("Health", Tag::Float(4.5)), ("foodLevel", Tag::Int(2)), ("playerGameType", Tag::Int(0)),
        ("Inventory", Tag::Lista(10, vec![g(vec![("Slot", Tag::Byte(0)), ("id", Tag::texto("minecraft:dirt"))]), g(vec![("Slot", Tag::Byte(100)), ("id", Tag::texto("minecraft:iron_boots"))])]))]
}
const TODO: &str = r#"{"trucos":true,"modo":1,"dificultad":1,"extremo":false,"reglas":{"keepInventory":true},"hora":"dia","sol":true,"nivel":100,"curar":true,"poderes":{"resistance":true},"objetos":[{"id":"netherite_sword","cantidad":1,"encantado":true},{"id":"diamond","cantidad":130}]}"#;

fn objeto<'a>(y: &'a Grupo, id: &str) -> Vec<&'a Grupo> {
    let Some(Tag::Lista(_, l)) = y.ver("Inventory") else { panic!() };
    l.iter().filter_map(|x| if let Tag::Grupo(x) = x { (x.cadena("id")? == format!("minecraft:{id}")).then_some(x) } else { None }).collect()
}

#[test]
fn nbt_ida_y_vuelta_igual() {
    // Texto con UTF-8 modificado (emoji de Java), lista vacía con tipo y NaN raro: todo debe volver igual.
    let a = arch(g(vec![("n", Tag::Texto(vec![0xed, 0xa0, 0xbd, 0xed, 0xb8, 0x80, 0xc0, 0x80])), ("v", Tag::Lista(3, vec![])), ("i", Tag::Ints(vec![1, -2])), ("l", Tag::Longs(vec![i64::MIN])), ("d", Tag::Double(f64::from_bits(0x7ff8_0000_0000_0001)))]));
    for le in [false, true] { let b = escribir(&a, le); assert_eq!(escribir(&nbt::leer(&b, le).unwrap(), le), b); }
    // Un archivo cortado en cualquier punto da error, nunca se cae.
    let b = escribir(&a, false);
    for n in 0..b.len() { assert!(nbt::leer(&b[..n], false).is_err()); }
    assert!(nbt::leer(&[10, 0, 0, 7, 0, 1, b'x', 0x7f, 0xff, 0xff, 0xff], false).is_err());
}

#[test]
fn java_de_antes() {
    let d = carpeta("vieja");
    java(d.join("level.dat"), g(vec![("Data", g(vec![("LevelName", Tag::texto("Casa")), ("DataVersion", Tag::Int(3465)), ("GameType", Tag::Int(0)), ("hardcore", Tag::Byte(1)), ("allowCommands", Tag::Byte(0)),
        ("Difficulty", Tag::Byte(2)), ("DayTime", Tag::Long(24000 * 5 + 18000)), ("raining", Tag::Byte(1)), ("clearWeatherTime", Tag::Int(0)), ("LastPlayed", Tag::Long(1_700_000_000_000)),
        ("GameRules", g(vec![("keepInventory", Tag::texto("false")), ("otra", Tag::texto("7"))])), ("Player", g(jugador(3465)))]))]));
    let antes = fs::read(d.join("level.dat")).unwrap();
    let f = ver(&d).unwrap();
    assert!(f.mundo.extremo && !f.mundo.trucos && f.hora && f.clima && f.mundo.jugado == 1_700_000_000);
    assert_eq!((f.dificultad, f.reglas.len(), f.jugador.unwrap().huecos), (Some(2), 1, 35));
    let (_, copias) = aplicar(&d, &pedir(TODO)).unwrap();
    let r = lee(d.join("level.dat")); let w = r.grupo("Data").unwrap(); let y = w.grupo("Player").unwrap();
    assert_eq!(w.ver("Difficulty"), Some(&Tag::Byte(1)));
    assert_eq!(w.ver("DayTime"), Some(&Tag::Long(24000 * 6 + 1000)));
    assert_eq!((w.numero("GameType"), y.numero("playerGameType"), w.numero("hardcore"), w.numero("raining")), (Some(1.0), Some(1.0), Some(0.0), Some(0.0)));
    assert_eq!(w.grupo("GameRules").unwrap().cadena("keepInventory").unwrap(), "true");
    assert_eq!((y.ver("Health"), y.ver("XpLevel")), (Some(&Tag::Float(20.0)), Some(&Tag::Int(100))));
    let e = objeto(y, "netherite_sword")[0];
    assert_eq!(e.ver("Count"), Some(&Tag::Byte(1)));
    assert!(matches!(e.grupo("tag").unwrap().ver("Enchantments"), Some(Tag::Lista(10, l)) if l.len() == 7));
    assert_eq!(objeto(y, "diamond").iter().map(|x| x.numero("Count").unwrap() as i32).collect::<Vec<_>>(), [64, 64, 2]);
    assert!(y.ver("ActiveEffects").is_some() && y.ver("active_effects").is_none());
    // Quitar el poder no deja la lista vacía, y deshacer deja el archivo idéntico.
    aplicar(&d, &pedir(r#"{"poderes":{"resistance":false}}"#)).unwrap();
    assert!(lee(d.join("level.dat")).grupo("Data").unwrap().grupo("Player").unwrap().ver("ActiveEffects").is_none());
    crate::historial::nucleo::restaurar(&copias).unwrap();
    assert_eq!(fs::read(d.join("level.dat")).unwrap(), antes);
}

#[test]
fn java_26() {
    let d = carpeta("nueva");
    let uuid = [0x11223344, 0x55667788, 0x99aabbccu32 as i32, 0x0d0e0f00];
    java(d.join("level.dat"), g(vec![("Data", g(vec![("LevelName", Tag::texto("Nuevo")), ("DataVersion", Tag::Int(5141)), ("GameType", Tag::Int(0)), ("allowCommands", Tag::Byte(0)),
        ("difficulty_settings", g(vec![("difficulty", Tag::texto("hard")), ("hardcore", Tag::Byte(1)), ("locked", Tag::Byte(0))])), ("singleplayer_uuid", Tag::Ints(uuid.to_vec()))]))]));
    let p = d.join("players/data/11223344-5566-7788-99aa-bbcc0d0e0f00.dat");
    java(p.clone(), g(jugador(5141)));
    let m = |n: &str| d.join("data/minecraft").join(n);
    java(m("game_rules.dat"), g(vec![("data", g(vec![("minecraft:keep_inventory", Tag::Byte(0))])), ("DataVersion", Tag::Int(5141))]));
    java(m("weather.dat"), g(vec![("data", g(vec![("raining", Tag::Byte(1)), ("clear_weather_time", Tag::Int(0))]))]));
    java(m("world_clocks.dat"), g(vec![("data", g(vec![("minecraft:overworld", g(vec![("total_ticks", Tag::Long(500))]))]))]));
    let f = ver(&d).unwrap();
    assert!(f.mundo.extremo && f.hora && f.clima);
    assert_eq!(f.dificultad, Some(3));
    let (_, copias) = aplicar(&d, &pedir(TODO)).unwrap();
    assert_eq!(copias.len(), 5);
    let y = lee(p);
    assert_eq!(y.numero("playerGameType"), Some(1.0));
    let e = objeto(&y, "netherite_sword")[0];
    assert_eq!(e.ver("count"), Some(&Tag::Int(1)));
    assert_eq!(e.grupo("components").unwrap().grupo("minecraft:enchantments").unwrap().ver("minecraft:sweeping_edge"), Some(&Tag::Int(3)));
    assert!(matches!(y.ver("active_effects"), Some(Tag::Lista(10, l)) if l.len() == 1));
    let w = lee(d.join("level.dat")); let w = w.grupo("Data").unwrap();
    assert_eq!(w.grupo("difficulty_settings").unwrap().cadena("difficulty").unwrap(), "easy");
    assert!(w.ver("Difficulty").is_none() && w.ver("hardcore").is_none() && w.ver("Player").is_none());
    assert_eq!(lee(m("game_rules.dat")).grupo("data").unwrap().ver("minecraft:keep_inventory"), Some(&Tag::Byte(1)));
    assert_eq!(lee(m("world_clocks.dat")).grupo("data").unwrap().grupo("minecraft:overworld").unwrap().ver("total_ticks"), Some(&Tag::Long(25000)));
    // Un pedido malo no toca nada.
    let antes = fs::read(d.join("level.dat")).unwrap();
    assert!(aplicar(&d, &pedir(r#"{"trucos":false,"objetos":[{"id":"no_existe","cantidad":1}]}"#)).is_err());
    assert!(aplicar(&d, &pedir(r#"{"trucos":false,"objetos":[{"id":"elytra","cantidad":99}]}"#)).is_err());
    assert_eq!(fs::read(d.join("level.dat")).unwrap(), antes);
}

#[test]
fn bedrock() {
    let d = carpeta("bedrock");
    let a = arch(g(vec![("LevelName", Tag::texto("Peña")), ("GameType", Tag::Int(0)), ("Difficulty", Tag::Int(2)), ("commandsEnabled", Tag::Byte(0)), ("cheatsEnabled", Tag::Byte(0)), ("keepinventory", Tag::Byte(0)),
        ("Time", Tag::Long(100)), ("rainLevel", Tag::Float(1.0)), ("lastOpenedWithVersion", Tag::Lista(3, [1, 21, 120, 0, 0].map(Tag::Int).to_vec()))]));
    fs::write(d.join("level.dat"), escribir_bedrock(10, &a)).unwrap();
    let f = ver(&d).unwrap();
    assert!(f.mundo.edicion == Edicion::Bedrock && f.jugador.is_none() && f.mundo.version == "1.21.120" && f.mundo.nombre == "Peña" && f.hora);
    aplicar(&d, &pedir(r#"{"trucos":true,"modo":1,"dificultad":0,"reglas":{"keepInventory":true},"hora":"noche","sol":true}"#)).unwrap();
    let (v, r) = leer_bedrock(&fs::read(d.join("level.dat")).unwrap()).unwrap();
    assert_eq!(v, 10);
    let r = r.raiz;
    assert_eq!((r.ver("commandsEnabled"), r.ver("keepinventory"), r.ver("Difficulty"), r.ver("Time")), (Some(&Tag::Byte(1)), Some(&Tag::Byte(1)), Some(&Tag::Int(0)), Some(&Tag::Long(37000))));
    assert!(aplicar(&d, &pedir(r#"{"nivel":5}"#)).is_err());
    assert_eq!(listar(&[d.parent().unwrap().to_path_buf()]).len(), 1);
    assert!(valido(&d.display().to_string(), &[d.parent().unwrap().to_path_buf()]).is_ok() && valido(&d.display().to_string(), &[PathBuf::from("/")]).is_err());
}

#[test]
fn objetos_segun_version() {
    let hay = |dv, id: &str| objetos::lista(dv).iter().any(|o| o.id == id);
    assert!(!hay(1343, "diamond") && hay(1519, "diamond") && !hay(1519, "crossbow") && !hay(2230, "netherite_sword") && hay(2566, "netherite_sword") && !hay(4325, "netherite_spear") && hay(5141, "mace"));
    let t = objetos::lista(99999);
    assert_eq!(t.iter().map(|o| o.id).collect::<std::collections::HashSet<_>>().len(), t.len());
}

/// Con un mundo de verdad: REX_MUNDO=carpeta cargo test mundo_real -- --ignored --nocapture
#[test]
#[ignore]
fn mundo_real() {
    let o = std::env::var("REX_MUNDO").unwrap();
    let b = fs::read(Path::new(&o).join("level.dat")).unwrap();
    match leer_bedrock(&b) {
        Ok((v, a)) => assert_eq!(escribir_bedrock(v, &a), b),
        _ => { let a = leer_java(&b).unwrap(); assert_eq!(leer_java(&escribir_java(&a).unwrap()).unwrap(), a) }
    }
    println!("{}", serde_json::to_string_pretty(&ver(Path::new(&o)).unwrap()).unwrap());
}

/* ---------- mods, Fabric y perfiles ---------- */
mod mods {
    use crate::minecraft::{fabric, tienda::{self, *}};
    use serde_json::{json, Value};
    use std::collections::HashMap;
    use std::fs;
    use std::path::{Path, PathBuf};

    #[derive(Default)]
    struct Falsa { json: HashMap<String, Value>, archivos: HashMap<String, Vec<u8>> }
    impl Red for Falsa {
        fn texto(&self, url: &str) -> Result<String, String> {
            // La clave es un trozo de la dirección; gana la más larga.
            self.json.iter().filter(|(k, _)| url.contains(k.as_str())).max_by_key(|(k, _)| k.len()).map(|(_, v)| v.to_string()).ok_or(format!("sin respuesta: {url}"))
        }
        fn bajar(&self, _: &str, _: &str, url: &str, destino: &Path) -> Result<(), String> { fs::write(destino, self.archivos.get(url).ok_or("no está")?).map_err(|e| e.to_string()) }
    }
    fn raiz(n: &str) -> PathBuf { let d = std::env::temp_dir().join(format!("rex_mcm_{n}_{}", std::process::id())); let _ = fs::remove_dir_all(&d); fs::create_dir_all(&d).unwrap(); d }
    fn huella(d: &Path, b: &[u8]) -> String { let f = d.join("h"); fs::write(&f, b).unwrap(); sha512(&f).unwrap() }
    impl Falsa {
        /// Un proyecto con una versión: `deps` = (proyecto, clase).
        fn mod_(&mut self, d: &Path, id: &str, deps: &[(&str, &str)]) {
            let url = format!("https://cdn.modrinth.com/data/{id}.jar");
            let datos = format!("jar de {id}").into_bytes();
            let deps: Vec<Value> = deps.iter().map(|(p, c)| json!({"project_id": p, "dependency_type": c})).collect();
            self.json.insert(format!("/project/{id}/version"), json!([
                {"id": "beta", "project_id": id, "version_type": "beta", "files": []},
                {"id": format!("v_{id}"), "project_id": id, "version_type": "release", "version_number": "1", "dependencies": deps,
                 "files": [{"filename": "otro.jar", "url": "x"}, {"primary": true, "filename": format!("{id}.jar"), "url": url, "hashes": {"sha512": huella(d, &datos)}}]}]));
            self.json.insert(format!("/project/{id}"), json!({"title": id.to_uppercase()}));
            self.archivos.insert(url, datos);
        }
    }
    const V: &str = "1.21.11";
    fn pide(id: &str) -> [(String, Tipo); 1] { [(id.into(), Tipo::Mod)] }
    fn jar(d: &Path, id: &str) -> PathBuf { d.join("rex").join(V).join("mods").join(format!("{id}.jar")) }

    #[test]
    fn versiones_y_nombres() {
        for v in ["1.14", "1.21.11", "26.1", "26.4.1"] { assert!(version_ok(v), "{v}"); }
        for v in ["1.13.2", "1.8", "26.4-rc-1", "25w14a", "../x", "1.21/..", ""] { assert!(!version_ok(v), "{v}"); }
        let mut l = ["1.21.9", "26.1", "1.21.11", "26.1"].map(String::from).to_vec(); ordenar(&mut l);
        assert_eq!(l, ["26.1", "1.21.11", "1.21.9"]);
        assert_eq!(nombre_seguro("../../a/b\\..\\Mod-1.jar", Tipo::Mod).unwrap(), "Mod-1.jar");
        for n in ["..", "../", ".oculto.jar", "virus.exe", "c:x.jar", "a.jar.exe"] { assert!(nombre_seguro(n, Tipo::Mod).is_err(), "{n}"); }
        assert!(nombre_seguro("t.jar", Tipo::Textura).is_err());
        let l = json!([{"id": "a", "version_type": "beta"}, {"id": "b", "version_type": "release"}]);
        assert_eq!(elegir_version(&l).unwrap()["id"], "b");
        assert_eq!(elegir_version(&json!([{"id": "a", "version_type": "alpha"}])).unwrap()["id"], "a");
        assert_eq!(elegir_archivo(&json!({"files": [{"filename": "1"}, {"filename": "2", "primary": true}]})).unwrap()["filename"], "2");
    }

    #[test]
    fn dependencias_en_circulo_apagar_y_quitar() {
        let d = raiz("deps"); let mut r = Falsa::default();
        r.mod_(&d, "a", &[("b", "required")]);
        r.mod_(&d, "b", &[("c", "required"), ("a", "required")]);
        r.mod_(&d, "c", &[("a", "required")]);
        let h = instalar(&r, &d, V, &pide("a"), false).unwrap();
        assert_eq!(h.puestos.len(), 3);
        for x in ["a", "b", "c"] { assert!(jar(&d, x).is_file()); }
        let l = leer(&d, V).unwrap();
        assert!(l.iter().all(|p| p.pedido == (p.proyecto == "a")));
        // Apagar y volver a encender «a» enciende lo que necesita.
        encender(&d, V, "b", false, false).unwrap(); encender(&d, V, "a", false, false).unwrap();
        assert!(!jar(&d, "a").is_file() && !jar(&d, "b").is_file());
        encender(&d, V, "a", true, false).unwrap();
        assert!(jar(&d, "a").is_file() && jar(&d, "b").is_file());
        assert!(encender(&d, V, "a", false, true).is_err());
        quitar(&d, V, "a", true, false).unwrap();
        assert!(leer(&d, V).unwrap().is_empty() && !jar(&d, "b").exists());
    }

    #[test]
    fn nada_cambia_si_algo_viene_mal() {
        let d = raiz("mal"); let mut r = Falsa::default();
        r.mod_(&d, "a", &[("b", "required")]); r.mod_(&d, "b", &[]);
        r.archivos.insert("https://cdn.modrinth.com/data/b.jar".into(), b"cambiado".to_vec());
        assert!(instalar(&r, &d, V, &pide("a"), false).err().unwrap().contains("dañado"));
        assert!(!jar(&d, "a").exists() && !jar(&d, "b").exists() && leer(&d, V).unwrap().is_empty());
        assert!(!d.join("rex").join(V).join("bajando").exists());
        // Una dirección que no es de Modrinth no se baja.
        r.mod_(&d, "c", &[]);
        let k = "/project/c/version".to_string();
        r.json.get_mut(&k).unwrap()[1]["files"][1]["url"] = json!("https://cdn.modrinth.com.malo.com/c.jar");
        assert!(instalar(&r, &d, V, &pide("c"), false).err().unwrap().contains("oficial"));
        // Uno que no se lleva con otro ya puesto.
        r.mod_(&d, "x", &[]); r.mod_(&d, "y", &[("x", "incompatible")]);
        instalar(&r, &d, V, &pide("x"), false).unwrap();
        assert!(instalar(&r, &d, V, &pide("y"), false).err().unwrap().contains("«X»"));
        assert!(!jar(&d, "y").exists());
        // Lo que no existe para esa versión se salta.
        r.json.insert("/project/nada/version".into(), json!([]));
        let h = instalar(&r, &d, V, &[("nada".into(), Tipo::Mod), ("x".into(), Tipo::Mod)], false).unwrap();
        assert_eq!(h.faltan, ["nada"]);
    }

    #[test]
    fn actualizar_cambia_el_archivo_y_respeta_apagado() {
        let d = raiz("act"); let mut r = Falsa::default();
        r.mod_(&d, "a", &[]);
        instalar(&r, &d, V, &pide("a"), false).unwrap();
        encender(&d, V, "a", false, false).unwrap();
        let v2 = &mut r.json.get_mut("/project/a/version").unwrap()[1];
        v2["id"] = json!("v2"); v2["files"][1]["filename"] = json!("a-2.jar");
        // Sin pedir actualizar, no cambia (y lo vuelve a encender).
        assert!(instalar(&r, &d, V, &pide("a"), false).unwrap().puestos.is_empty());
        assert!(jar(&d, "a").is_file());
        encender(&d, V, "a", false, false).unwrap();
        assert_eq!(instalar(&r, &d, V, &para_actualizar(&d, V).unwrap(), true).unwrap().puestos, ["A"]);
        assert_eq!(leer(&d, V).unwrap()[0].archivo, "a-2.jar");
        assert!(!jar(&d, "a").exists() && d.join("rex").join(V).join("mods/a-2.jar").is_file());
    }

    #[test]
    fn options_txt() {
        let o = "version:1\r\nresourcePacks:[\"vanilla\"]\r\nfov:0.5\r\n";
        let n = opciones_textura(o, "Mi pack.zip", true);
        assert_eq!(n, "version:1\r\nresourcePacks:[\"vanilla\",\"file/Mi pack.zip\"]\r\nfov:0.5\r\n");
        assert_eq!(opciones_textura(&n, "Mi pack.zip", true), n);
        assert_eq!(opciones_textura(&n, "Mi pack.zip", false), o);
        assert_eq!(opciones_textura("fov:1\n", "a.zip", true), "fov:1\nresourcePacks:[\"vanilla\",\"file/a.zip\"]\n");
    }

    #[test]
    fn perfil_del_lanzador_conserva_lo_ajeno() {
        let d = raiz("perfil");
        let antes = r#"{"profiles":{"mio":{"name":"Mío","javaArgs":"-Xmx2G","z":1}},"settings":{"b":true,"a":2},"version":3}"#;
        fs::write(d.join("launcher_profiles.json"), antes).unwrap();
        let mut r = Falsa::default();
        r.json.insert("/versions/loader/1.21.11".into(), json!([{"loader": {"version": "9.9-beta", "stable": false}}, {"loader": {"version": "0.20.1", "stable": true}}]));
        r.json.insert("/versions/loader/1.21.11/0.20.1/profile/json".into(), json!({"id": "fabric-loader-0.20.1-1.21.11", "inheritsFrom": V}));
        assert!(fabric::preparar(&d, V, &r, 16 << 30, true, false, false).err().unwrap().contains("Cierra"));
        assert_eq!(fs::read_to_string(d.join("launcher_profiles.json")).unwrap(), antes);
        fabric::preparar(&d, V, &r, 16 << 30, false, false, false).unwrap();
        let t = fs::read_to_string(d.join("launcher_profiles.json")).unwrap();
        let j: Value = serde_json::from_str(&t).unwrap();
        assert_eq!(j["profiles"]["mio"], json!({"name":"Mío","javaArgs":"-Xmx2G","z":1}));
        assert!(t.find("\"b\"").unwrap() < t.find("\"a\"").unwrap() && t.find("\"mio\"").unwrap() < t.find("\"rex-1.21.11\"").unwrap());
        let p = &j["profiles"]["rex-1.21.11"];
        assert_eq!(p["lastVersionId"], "fabric-loader-0.20.1-1.21.11");
        let a = p["javaArgs"].as_str().unwrap();
        assert!(a.starts_with("-Xmx6G ") && a.ends_with("-Dfabric.addMods=rex/1.21.11/mods"));
        assert!(d.join("versions/fabric-loader-0.20.1-1.21.11/fabric-loader-0.20.1-1.21.11.json").is_file());
        assert_eq!(fs::read_dir(d.join("rex_copias/historial")).unwrap().count(), 1);
        // Ya puesto: no pide cerrar el lanzador ni vuelve a la red.
        fabric::preparar(&d, V, &Falsa::default(), 16 << 30, true, false, false).unwrap();
        // «Actualizar todo» pasa al cargador nuevo y respeta la memoria que puso el jugador.
        let f = d.join("launcher_profiles.json");
        fs::write(&f, fs::read_to_string(&f).unwrap().replace("-Xmx6G", "-Xmx9G")).unwrap();
        let mut n = Falsa::default();
        n.json.insert(format!("/versions/loader/{V}"), json!([{"loader": {"version": "9.9.9", "stable": true}}]));
        n.json.insert(format!("/versions/loader/{V}/9.9.9/profile/json"), json!({"id": format!("fabric-loader-9.9.9-{V}")}));
        fabric::preparar(&d, V, &n, 16 << 30, false, false, true).unwrap();
        let p: Value = serde_json::from_slice(&fs::read(&f).unwrap()).unwrap();
        let p = &p["profiles"][format!("rex-{V}")];
        assert!(p["lastVersionId"] == format!("fabric-loader-9.9.9-{V}") && p["javaArgs"].as_str().unwrap().starts_with("-Xmx9G"));
        assert_eq!((fabric::gb(4 << 30), fabric::gb(8 << 30), fabric::gb(15_800_000_000), fabric::gb(32 << 30)), (2, 4, 4, 6));
        assert_eq!(fabric::iso(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(fabric::iso(1_798_761_599_999), "2026-12-31T23:59:59.999Z");
        let _ = tienda::FPS;
    }
}

/// Contra Modrinth y Fabric de verdad: `cargo test --lib minecraft::pruebas::internet -- --ignored --nocapture`.
#[test]
#[ignore]
fn internet() {
    use super::{fabric, tienda::{self, *}};
    struct Curl;
    impl Red for Curl {
        fn texto(&self, url: &str) -> Result<String, String> {
            let o = std::process::Command::new("curl").args(["-sSfg", "-A", "REX-app/pruebas", url]).output().map_err(|e| e.to_string())?;
            if o.status.success() { String::from_utf8(o.stdout).map_err(|e| e.to_string()) } else { Err(format!("{url}: {}", String::from_utf8_lossy(&o.stderr))) }
        }
        fn bajar(&self, _: &str, _: &str, url: &str, destino: &Path) -> Result<(), String> {
            let o = std::process::Command::new("curl").args(["-sSfgL", url, "-o"]).arg(destino).output().map_err(|e| e.to_string())?;
            if o.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&o.stderr).into()) }
        }
    }
    for v in ["1.21.11", "26.1"] {
        let d = carpeta(&format!("net{v}"));
        fs::write(d.join("launcher_profiles.json"), "{\"profiles\":{}}").unwrap();
        fabric::preparar(&d, v, &Curl, 16 << 30, false, false, false).unwrap();
        assert!(!buscar(&Curl, "", Tipo::Mod, v, 0).unwrap()["lista"].as_array().unwrap().is_empty());
        assert!(!buscar(&Curl, "fresh animations", Tipo::Textura, v, 0).unwrap()["lista"].as_array().unwrap().is_empty());
        let mut p: Vec<(String, Tipo)> = tienda::FPS.iter().map(|x| (x.to_string(), Tipo::Mod)).collect();
        p.push(("iris".into(), Tipo::Mod));
        let h = instalar(&Curl, &d, v, &p, false).unwrap_or_else(|e| panic!("{v}: {e}"));
        println!("{v}: {:?} faltan {:?}", h.puestos, h.faltan);
        for f in filas(&d, v).unwrap() { println!("  {}", serde_json::to_string(&f).unwrap()); }
    }
}
