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
