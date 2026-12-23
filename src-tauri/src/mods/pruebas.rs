use super::nucleo::*;
use super::reglas::{self, Familia};
use std::fs;
use std::path::{Path, PathBuf};

fn base(n: &str) -> (PathBuf, PathBuf, PathBuf) {
    let b = std::env::temp_dir().join(format!("rex_mods_{n}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&b);
    let (d, j, m) = (b.join("datos"), b.join("juego"), b.join("bajados"));
    for x in [&d, &j, &m] { fs::create_dir_all(x).unwrap(); }
    (d, j, m)
}
fn poner(b: &Path, l: &[(&str, &str)]) { for (r, t) in l { let p = b.join(r); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, t).unwrap(); } }
fn lee(j: &Path, r: &str) -> String { fs::read_to_string(j.join(r)).unwrap_or_else(|_| "—".into()) }
fn todo(j: &Path) -> Vec<(String, String)> { listar(j).unwrap().into_iter().map(|(r, _)| { let t = lee(j, &r); (r, t) }).collect() }
fn plan(f: Familia, j: &Path, l: &[&str]) -> Result<Vec<String>, String> {
    reglas::planear(f, j, "Mi mod", &l.iter().map(|x| x.to_string()).collect::<Vec<_>>(), None, &|_| vec![]).map(|p| p.archivos.into_iter().map(|x| x.1).collect())
}
fn activar(d: &Path, j: &Path, id: &str, si: bool) { cambiar(d, j, false, |e| { e.mods.iter_mut().find(|m| m.id == id).unwrap().activo = si; Ok(()) }).unwrap(); }

#[test]
fn gta5_cada_cosa_en_su_sitio() {
    let (_, j, _) = base("gta5");
    poner(&j, &[("GTA5.exe", ""), ("x64e.rpf", "7FPR"), ("update/update.rpf", "7FPR"), ("update/x64/dlcpacks/a/dlc.rpf", ""), ("update/x64/dlcpacks/b/dlc.rpf", "")]);
    let f = reglas::familia("RAGE (Rockstar) · GTA V", &j);
    assert_eq!(f, Familia::GtaV);
    // Script Hook V tal como viene en su .zip.
    assert_eq!(plan(f, &j, &["bin/ScriptHookV.dll", "bin/dinput8.dll", "bin/NativeTrainer.asi", "readme.txt"]).unwrap(), ["ScriptHookV.dll", "dinput8.dll", "NativeTrainer.asi"]);
    assert_eq!(plan(f, &j, &["Autos v2/Autos.dll", "Autos v2/Autos.ini"]).unwrap(), ["scripts/Autos.dll", "scripts/Autos.ini"]);
    assert_eq!(plan(f, &j, &["Menu/Menu.asi", "Menu/Menu.ini"]).unwrap(), ["Menu.asi", "Menu.ini"]);
    // Nunca encima de un .rpf original.
    assert_eq!(plan(f, &j, &["x64e.rpf"]).unwrap(), ["mods/x64e.rpf"]);
    assert_eq!(plan(f, &j, &["Mod/update/update.rpf"]).unwrap(), ["mods/update/update.rpf"]);
    assert_eq!(plan(f, &j, &["micarro/dlc.rpf"]).unwrap(), ["mods/update/x64/dlcpacks/micarro/dlc.rpf"]);
    assert!(plan(f, &j, &["adder.ytd", "adder.yft"]).unwrap_err().contains("OpenIV"));
    assert!(plan(f, &j, &["update/update.rpf/common/data/handling.meta"]).unwrap_err().contains("OpenIV"));
    assert!(plan(f, &j, &["paquete.oiv"]).unwrap_err().contains("OpenIV"));
    assert!(plan(f, &j, &["GTA5.exe"]).is_err());
    let c = reglas::cargadores(f, "", &j, &["menu.asi".into(), "mods/x64e.rpf".into()]);
    assert_eq!(c.iter().filter(|c| c.hace_falta).map(|c| c.id).collect::<Vec<_>>(), ["scripthookv", "openiv"]);
}

#[test]
fn otros_motores_cada_cosa_en_su_sitio() {
    let (_, j, _) = base("otros");
    assert_eq!(plan(Familia::Rdr2, &j, &["Ropa/install.xml", "Ropa/stream/a.ytd"]).unwrap(), ["lml/Ropa/install.xml", "lml/Ropa/stream/a.ytd"]);
    assert_eq!(plan(Familia::Rdr2, &j, &["lml/Ropa/install.xml"]).unwrap(), ["lml/Ropa/install.xml"]);
    assert_eq!(plan(Familia::Unity, &j, &["BepInExPack/BepInEx/core/a.dll", "BepInExPack/winhttp.dll"]).unwrap(), ["BepInEx/core/a.dll", "winhttp.dll"]);
    assert_eq!(plan(Familia::Unity, &j, &["X/X.dll", "X/recursos", "X/manifest.json"]).unwrap(), ["BepInEx/plugins/Mi mod/X.dll", "BepInEx/plugins/Mi mod/recursos"]);
    assert_eq!(plan(Familia::Unity, &j, &["plugins/X.dll"]).unwrap(), ["BepInEx/plugins/X.dll"]);
    let l = reglas::planear(Familia::Unity, &j, "M", &["M.dll".into()], None, &|_| b"..MelonLoader..".to_vec()).unwrap();
    assert_eq!(l.archivos[0].1, "Mods/M.dll");
    assert_eq!(plan(Familia::RenPy, &j, &["Mod-1.0/game/a.rpy"]).unwrap(), ["game/a.rpy"]);
    assert_eq!(plan(Familia::RenPy, &j, &["a.rpa"]).unwrap(), ["game/a.rpa"]);
    fs::create_dir_all(j.join("Gameface/Content/Paks")).unwrap();
    fs::create_dir_all(j.join("Gameface/Binaries/Win64")).unwrap();
    assert_eq!(plan(Familia::Unreal, &j, &["a_P.pak", "a_P.utoc"]).unwrap(), ["Gameface/Content/Paks/~mods/{orden}_Mi mod/a_P.pak", "Gameface/Content/Paks/~mods/{orden}_Mi mod/a_P.utoc"]);
    assert_eq!(plan(Familia::Unreal, &j, &["Vuelo/Scripts/main.lua"]).unwrap(), ["Gameface/Binaries/Win64/ue4ss/Mods/Vuelo/Scripts/main.lua", "Gameface/Binaries/Win64/ue4ss/Mods/Vuelo/enabled.txt"]);
    assert_eq!(plan(Familia::Unreal, &j, &["dwmapi.dll", "ue4ss/UE4SS.dll", "ue4ss/Mods/mods.txt"]).unwrap(), ["Gameface/Binaries/Win64/dwmapi.dll", "Gameface/Binaries/Win64/ue4ss/UE4SS.dll", "Gameface/Binaries/Win64/ue4ss/Mods/mods.txt"]);
    // Motor sin sistema de mods: reemplaza al único archivo con ese nombre, o lo dice.
    poner(&j, &[("res/fondo.dat", "")]);
    assert_eq!(plan(Familia::Otro, &j, &["cosa/fondo.dat"]).unwrap(), ["res/fondo.dat"]);
    assert!(plan(Familia::Otro, &j, &["raro.bin"]).unwrap_err().contains("elegirla"));
    for mala in ["../a.dll", "a/../../b.dll", "C:/x.dll", "a:b.dll", "/a.dll", "con.dll"] { assert!(plan(Familia::Unity, &j, &[mala]).is_err(), "{mala}"); }
}

#[test]
fn encender_ordenar_apagar_y_volver_exacto() {
    let (d, j, m) = base("ciclo");
    poner(&j, &[("models/gta3.img", "original"), ("data/x.dat", "uno")]);
    let limpio = todo(&j);
    poner(&m, &[("A/models/gta3.img", "de A"), ("A/cleo/a.cs", "a"), ("B/models/gta3.img", "de B")]);
    let f = Familia::GtaClasico;
    let a = agregar(&d, &j, f, &m.join("A"), None, 1).unwrap();
    let b = agregar(&d, &j, f, &m.join("B"), None, 1).unwrap();
    assert_eq!(todo(&j), limpio, "agregar no toca el juego");
    activar(&d, &j, &a, true);
    activar(&d, &j, &b, true);
    assert_eq!(lee(&j, "models/gta3.img"), "de B", "el último agregado queda arriba y gana");
    let c = choques(&leer(&d, "").unwrap());
    assert_eq!((c.len(), c[0].gana.as_str(), c[0].cuantos), (1, "B", 1));
    let (foto, _) = cambiar(&d, &j, false, |e| { e.mods.reverse(); Ok(()) }).unwrap();
    assert_eq!(lee(&j, "models/gta3.img"), "de A");
    cambiar(&d, &j, false, |e| { e.volver(&foto); Ok(()) }).unwrap();
    assert_eq!(lee(&j, "models/gta3.img"), "de B", "deshacer");
    activar(&d, &j, &b, false);
    assert_eq!(lee(&j, "models/gta3.img"), "de A", "al quitar B vuelve A, no el original");
    cambiar(&d, &j, false, |e| { e.puestos = false; Ok(()) }).unwrap();
    assert_eq!(todo(&j), limpio, "interruptor general: juego exacto al original");
    assert!(!j.join("cleo").exists(), "ni carpetas vacías");
    cambiar(&d, &j, false, |e| { e.puestos = true; Ok(()) }).unwrap();
    assert_eq!(lee(&j, "cleo/a.cs"), "a", "recuerda cuáles estaban encendidos");
    borrar(&d, &j, &a).unwrap();
    borrar(&d, &j, &b).unwrap();
    assert_eq!(todo(&j), limpio);
    assert!(!d.join(&a).exists());
}

fn envejecer(p: &Path) { fs::File::options().write(true).open(p).unwrap().set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(900)).unwrap(); }

#[test]
fn actualizacion_del_juego_y_ajustes_editados() {
    let (d, j, m) = base("actualiza");
    poner(&j, &[("data/x.dat", "v1")]);
    poner(&m, &[("A/data/x.dat", "mod"), ("A/cleo/a.ini", "vel=1")]);
    let a = agregar(&d, &j, Familia::GtaClasico, &m.join("A"), None, 1).unwrap();
    activar(&d, &j, &a, true);
    // El jugador cambia un ajuste: apagar y encender lo conserva.
    fs::write(j.join("cleo/a.ini"), "vel=99").unwrap();
    activar(&d, &j, &a, false);
    activar(&d, &j, &a, true);
    assert_eq!(lee(&j, "cleo/a.ini"), "vel=99");
    // El juego se actualiza: no se devuelve el original viejo encima del nuevo.
    fs::write(j.join("data/x.dat"), "version 2").unwrap();
    assert_eq!(perdidos(&d, &j, &leer(&d, "").unwrap()), 1);
    cambiar(&d, &j, true, |_| Ok(())).unwrap();
    assert_eq!((lee(&j, "data/x.dat").as_str(), perdidos(&d, &j, &leer(&d, "").unwrap())), ("mod", 0));
    activar(&d, &j, &a, false);
    assert_eq!(lee(&j, "data/x.dat"), "version 2");
    activar(&d, &j, &a, true);
    fs::write(j.join("data/x.dat"), "version 3!").unwrap();
    envejecer(&j.join("data/x.dat"));
    activar(&d, &j, &a, false);
    assert_eq!(lee(&j, "data/x.dat"), "version 3!");
}

#[test]
fn si_algo_falla_todo_queda_como_estaba() {
    let (d, j, m) = base("falla");
    poner(&j, &[("data/x.dat", "original"), ("data/z.dat/ocupado", "")]);
    let limpio = todo(&j);
    // z.dat es una carpeta en el juego: el segundo archivo no se puede poner.
    poner(&m, &[("A/data/x.dat", "mod"), ("A/data/z.dat", "mod")]);
    let a = agregar(&d, &j, Familia::GtaClasico, &m.join("A"), None, 1).unwrap();
    let e = cambiar(&d, &j, false, |e| { e.mods[0].activo = true; Ok(()) }).unwrap_err();
    assert!(e.contains("Dejé todo como estaba"), "{e}");
    assert_eq!(todo(&j), limpio);
    let e = leer(&d, "").unwrap();
    assert!(!e.mods[0].activo && e.archivos.is_empty() && e.mods[0].id == a);
}

#[test]
fn se_va_la_luz_a_mitad() {
    let (d, j, m) = base("luz");
    poner(&j, &[("data/x.dat", "original"), ("data/y.dat", "original y")]);
    let limpio = todo(&j);
    poner(&m, &[("A/data/x.dat", "mod"), ("A/data/y.dat", "mod"), ("A/cleo/n.cs", "mod")]);
    let a = agregar(&d, &j, Familia::GtaClasico, &m.join("A"), None, 1).unwrap();
    activar(&d, &j, &a, true);
    // Como si solo se hubiera escrito x.dat: todo anotado sin fecha, y.dat sin copia y sin pisar, n.cs sin crear.
    let t = fs::read_to_string(d.join("mods.json")).unwrap();
    let mut v: serde_json::Value = serde_json::from_str(&t).unwrap();
    for (_, p) in v["archivos"].as_object_mut().unwrap() { p["fecha"] = 0.into(); }
    fs::write(d.join("mods.json"), v.to_string()).unwrap();
    fs::write(j.join("data/y.dat"), "original y").unwrap();
    fs::remove_file(d.join("originales/data/y.dat")).unwrap();
    fs::remove_file(j.join("cleo/n.cs")).unwrap();
    assert!(perdidos(&d, &j, &leer(&d, "").unwrap()) > 0);
    activar(&d, &j, &a, false);
    assert_eq!(todo(&j), limpio);
}

#[test]
fn plugins_de_rpg_maker() {
    let (d, j, m) = base("rpg");
    let original = "var $plugins =\n[\n{\"name\":\"Base\",\"status\":true,\"description\":\"\",\"parameters\":{}}\n];\n";
    poner(&j, &[("www/js/plugins.js", original), ("www/js/plugins/Base.js", "")]);
    poner(&m, &[("Vuelo.js", "/*:\n * @plugindesc Vuela\n * @param Velocidad\n * @type number\n * @default 5\n * @param Tecla\n */\n")]);
    let a = agregar(&d, &j, Familia::RpgMv, &m.join("Vuelo.js"), None, 1).unwrap();
    activar(&d, &j, &a, true);
    let (_, l, _) = crate::modmenu::leer_plugins(&j.join("www/js/plugins.js")).unwrap();
    assert_eq!((l.len(), l[1]["name"].as_str(), l[1]["parameters"]["Velocidad"].as_str()), (2, Some("Vuelo"), Some("5")));
    assert!(j.join("www/js/plugins/Vuelo.js").is_file());
    activar(&d, &j, &a, false);
    assert_eq!(lee(&j, "www/js/plugins.js"), original);
    assert!(!j.join("www/js/plugins/Vuelo.js").exists());
}

#[test]
fn unreal_ordena_con_numeros_y_zip_malo_no_entra() {
    let (d, j, m) = base("zip");
    poner(&j, &[("Juego/Content/Paks/base.pak", "")]);
    use std::io::Write;
    let zip = |n: &str, l: &[(&str, &str)]| { let p = m.join(n); let mut z = zip::ZipWriter::new(fs::File::create(&p).unwrap()); for (r, t) in l { z.start_file(*r, zip::write::SimpleFileOptions::default()).unwrap(); z.write_all(t.as_bytes()).unwrap(); } z.finish().unwrap(); p };
    let a = agregar(&d, &j, Familia::Unreal, &zip("Uno-12-1-0-1690000000.zip", &[("u_P.pak", "u")]), None, 1).unwrap();
    let b = agregar(&d, &j, Familia::Unreal, &zip("Dos.zip", &[("d_P.pak", "d")]), None, 1).unwrap();
    activar(&d, &j, &a, true);
    activar(&d, &j, &b, true);
    let v: Vec<String> = todo(&j).into_iter().map(|x| x.0).filter(|r| r.contains("~mods")).collect();
    assert_eq!(v, ["Juego/Content/Paks/~mods/001_Uno/u_P.pak", "Juego/Content/Paks/~mods/002_Dos/d_P.pak"], "el de arriba lleva el número más alto y gana");
    assert!(agregar(&d, &j, Familia::Unreal, &zip("malo.zip", &[("../../fuera.pak", "x")]), None, 1).unwrap_err().contains("no válida"));
    assert_eq!(leer(&d, "").unwrap().mods.len(), 2, "lo que falla no deja restos");
    assert!(agregar(&d, &j, Familia::Unreal, &j, None, 1).unwrap_err().contains("carpeta del juego"));
    let _ = (reglas::PAGINAS, reglas::explicar(Familia::Unreal));
}
