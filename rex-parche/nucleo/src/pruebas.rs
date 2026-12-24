use super::*;
use crate::contenedor::{abrir, escribir};
use crate::crear::{crear, entre_carpetas, Cambio, Receta};
use std::sync::atomic::{AtomicU32, Ordering};

struct Casa(PathBuf);
impl Casa {
    fn nueva() -> Self {
        static N: AtomicU32 = AtomicU32::new(0);
        let d = std::env::temp_dir().join(format!("rex_parche_{}_{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        Casa(d)
    }
    fn pon(&self, r: &str, t: impl AsRef<[u8]>) { let p = self.0.join(r); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, t).unwrap(); }
    fn lee(&self, r: &str) -> String { fs::read_to_string(self.0.join(r)).unwrap() }
    fn hay(&self, r: &str) -> bool { self.0.join(r).exists() }
    fn d(&self, r: &str) -> PathBuf { self.0.join(r) }
}
impl Drop for Casa { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

const NADA: &dyn Fn(usize, usize) = &|_, _| {};
const PLUGINS: &str = "var $plugins =\n[\n{\"name\":\"A\",\"status\":true,\"description\":\"\",\"parameters\":{}}\n];\n";

/// original/ y traducido/ → parche; destinos: copias del original.
fn preparar(c: &Casa) -> Parche {
    for d in ["original", "traducido", "amigo"] {
        c.pon(&format!("{d}/Game.exe"), "MZ juego");
        c.pon(&format!("{d}/www/data/Map001.json"), "{\"t\":\"Hello there, traveler of the north\"}");
        c.pon(&format!("{d}/www/data/Map002.json"), "{\"t\":\"Bye\"}");
        c.pon(&format!("{d}/www/js/plugins.js"), PLUGINS);
        c.pon(&format!("{d}/www/save/file1.rpgsave"), d);
    }
    c.pon("traducido/www/data/Map001.json", "{\"t\":\"Hola, viajero del norte\"}");
    c.pon("traducido/www/data/Map002.json", "{\"t\":\"Adiós\"}");
    c.pon("traducido/www/fuentes/es/letra.ttf", "ñ");
    let cambios = entre_carpetas(&c.d("original"), &c.d("traducido")).unwrap();
    assert_eq!(cambios.len(), 3, "las partidas no van en el parche");
    let r = Receta {
        datos: Datos { juego: "Aventura".into(), autor: "Qol".into(), version_juego: "1.2".into(), ..Default::default() },
        cambios,
        anclas: crate::crear::anclas(&c.d("original"), &Default::default()),
        restos: vec!["www/cache_rex/".into(), "www/save/".into()],
        parcial: true,
        plugin: Some(Plugin { ruta: "www/js/plugins.js".into(), nombre: "REX_Ajuste".into(), entrada: serde_json::json!({"name":"REX_Ajuste","status":true}), textos: vec![] }),
        ..Default::default()
    };
    crear(r, None, &c.d("p.rexparche"), NADA).unwrap();
    abrir(&c.d("p.rexparche")).unwrap()
}

#[test]
fn aplica_y_quita_sin_dejar_rastro() {
    let c = Casa::nueva();
    let p = preparar(&c);
    let j = c.d("amigo");
    assert_eq!(comprobar(&p.ficha, &j, NADA).unwrap().estado, Estado::Listo);
    // Eligió la carpeta de arriba o la de dentro: la encuentra.
    fs::create_dir_all(c.d("sola")).unwrap();
    fs::rename(&j, c.d("sola/amigo")).unwrap();
    assert_eq!(buscar(&p.ficha, &c.d("sola")), c.d("sola/amigo"));
    assert_eq!(buscar(&p.ficha, &c.d("sola/amigo/www/data")), c.d("sola/amigo"));
    fs::rename(c.d("sola/amigo"), &j).unwrap();
    assert_eq!(aplicar(&p, &j, false, NADA).unwrap(), 3);
    assert_eq!(c.lee("amigo/www/data/Map001.json"), c.lee("traducido/www/data/Map001.json"));
    assert_eq!(c.lee("amigo/www/fuentes/es/letra.ttf"), "ñ");
    assert_eq!(plugin::lista(&c.lee("amigo/www/js/plugins.js")).unwrap().2.len(), 2);
    assert!(!c.hay("amigo/REX_parche/nuevo"));
    let r = comprobar(&p.ficha, &j, NADA).unwrap();
    assert_eq!((r.estado, r.puesto.unwrap().autor.as_str()), (Estado::Puesto, "Qol"));
    // Ponerlo otra vez encima no mezcla nada.
    aplicar(&p, &j, false, NADA).unwrap();
    c.pon("amigo/www/cache_rex/x", "creado al jugar");
    assert!(quitar(&j).unwrap().is_empty());
    for f in ["www/data/Map001.json", "www/data/Map002.json", "www/js/plugins.js"] { assert_eq!(c.lee(&format!("amigo/{f}")), c.lee(&format!("original/{f}"))); }
    assert!(!c.hay("amigo/www/fuentes") && !c.hay("amigo/REX_parche") && !c.hay("amigo/www/cache_rex"));
    assert_eq!(c.lee("amigo/www/save/file1.rpgsave"), "amigo", "la partida no se toca");
    assert_eq!(quitar(&j).unwrap_err().clave, "sin_parche");
}

#[test]
fn otra_version_no_se_toca_salvo_lo_que_encaja() {
    let c = Casa::nueva();
    let p = preparar(&c);
    let j = c.d("amigo");
    c.pon("amigo/www/data/Map002.json", "{\"t\":\"Bye v2\"}");
    let r = comprobar(&p.ficha, &j, NADA).unwrap();
    assert_eq!((r.estado, r.encajan, r.total), (Estado::Parcial, 2, 3));
    assert_eq!(aplicar(&p, &j, false, NADA).unwrap_err().clave, "version");
    assert!(!c.hay("amigo/REX_parche"));
    assert_eq!(aplicar(&p, &j, true, NADA).unwrap(), 2);
    assert_eq!(c.lee("amigo/www/data/Map002.json"), "{\"t\":\"Bye v2\"}");
    quitar(&j).unwrap();
    // Otro juego distinto.
    c.pon("otro/algo.txt", "x");
    assert_eq!(comprobar(&p.ficha, &c.d("otro"), NADA).unwrap().estado, Estado::NoEs);
    // Traducido directamente con REX en este PC.
    c.pon("amigo/www/data/Map001.json", "otra cosa");
    fs::create_dir_all(c.d("amigo/www/data_original_REX")).unwrap();
    assert_eq!(comprobar(&p.ficha, &j, NADA).unwrap().estado, Estado::TraducidoRex);
}

#[test]
fn si_falla_a_mitad_queda_como_estaba() {
    let c = Casa::nueva();
    let p = preparar(&c);
    let j = c.d("amigo");
    // Una carpeta donde iba un archivo nuevo: falla al cambiar, cuando ya hay otros puestos.
    fs::create_dir_all(c.d("amigo/www/fuentes/es/letra.ttf/x")).unwrap();
    assert!(aplicar(&p, &j, false, NADA).is_err());
    assert_eq!(c.lee("amigo/www/data/Map001.json"), c.lee("original/www/data/Map001.json"));
    assert_eq!(c.lee("amigo/www/js/plugins.js"), PLUGINS);
    assert!(!c.hay("amigo/REX_parche"));
    fs::remove_dir_all(c.d("amigo/www/fuentes")).unwrap();
    // Corte de luz: quedó anotado como incompleto.
    aplicar(&p, &j, false, NADA).unwrap();
    let mut i = instalado(&j).unwrap();
    i.completo = false;
    anotar(&j, &i).unwrap();
    assert!(recuperar(&j).unwrap());
    assert_eq!(c.lee("amigo/www/data/Map001.json"), c.lee("original/www/data/Map001.json"));
    assert!(!c.hay("amigo/REX_parche") && !c.hay("amigo/www/fuentes"));
}

#[test]
fn una_actualizacion_o_un_mod_posterior_se_respetan() {
    let c = Casa::nueva();
    let p = preparar(&c);
    let j = c.d("amigo");
    aplicar(&p, &j, false, NADA).unwrap();
    c.pon("amigo/www/data/Map001.json", "actualizado");
    let otro = c.lee("amigo/www/js/plugins.js").replace("\"A\"", "\"B\"");
    c.pon("amigo/www/js/plugins.js", otro);
    assert_eq!(quitar(&j).unwrap().len(), 2);
    assert_eq!(c.lee("amigo/www/data/Map001.json"), "actualizado");
    let l = plugin::lista(&c.lee("amigo/www/js/plugins.js")).unwrap().2;
    assert_eq!((l.len(), l[0]["name"].as_str()), (1, Some("B")), "sale el plugin de REX y queda lo del mod");
}

#[test]
fn va_dentro_de_un_programa_y_detecta_danos() {
    let c = Casa::nueva();
    preparar(&c);
    c.pon("generico.exe", vec![77u8; 5000]);
    let r = Receta { cambios: entre_carpetas(&c.d("original"), &c.d("traducido")).unwrap(), ..Default::default() };
    crear(r, Some(&c.d("generico.exe")), &c.d("p.exe"), NADA).unwrap();
    let p = abrir(&c.d("p.exe")).unwrap();
    aplicar(&p, &c.d("amigo"), false, NADA).unwrap();
    assert_eq!(c.lee("amigo/www/data/Map002.json"), "{\"t\":\"Adiós\"}");
    assert_eq!(abrir(&c.d("generico.exe")).err().unwrap().clave, "no_parche");
    let bueno = fs::read(c.d("p.rexparche")).unwrap();
    for i in [9, 40, bueno.len() / 2, bueno.len() - 60] {
        let mut b = bueno.clone();
        b[i] ^= 1;
        c.pon("malo", b);
        assert_eq!(abrir(&c.d("malo")).err().unwrap().clave, "danado");
    }
    c.pon("malo", &bueno[..bueno.len() - 30]);
    assert_eq!(abrir(&c.d("malo")).err().unwrap().clave, "danado");
    c.pon("malo", b"");
    assert_eq!(abrir(&c.d("malo")).err().unwrap().clave, "no_parche");
}

#[test]
fn las_rutas_peligrosas_no_pasan() {
    for r in ["../x", "a/../b", "/etc/x", "C:/x", "a\\b", "a//b", "", "nul", "a/CON.txt", "a/COM1", "x ", "x.", "REX_parche/x", "a:b"] { assert!(!crate::segura(r), "{r}"); }
    for r in ["www/data/Map001.json", "game/ñandú.rpy", "日本語/シナリオ.ks", "a/console.txt", ".doorstop_version"] { assert!(crate::segura(r), "{r}"); }
    let c = Casa::nueva();
    let p = preparar(&c);
    let mut f = p.ficha.clone();
    f.archivos[0].ruta = "../../fuera.txt".into();
    c.pon("vacio", "");
    escribir(&c.d("m.rexparche"), None, &f, &c.d("vacio")).unwrap();
    assert_eq!(abrir(&c.d("m.rexparche")).err().unwrap().clave, "ruta");
    #[cfg(unix)]
    {
        fs::remove_dir_all(c.d("amigo/www/data")).unwrap();
        c.pon("fuera/Map001.json", "");
        std::os::unix::fs::symlink(c.d("fuera"), c.d("amigo/www/data")).unwrap();
        assert_eq!(comprobar(&p.ficha, &c.d("amigo"), NADA).unwrap_err().clave, "ruta");
    }
}

#[test]
fn archivos_sacados_de_otro_y_wolf_empacado() {
    let c = Casa::nueva();
    // app.asar: el parche no puede llevar los dibujos del juego, solo decir de dónde salen.
    let grande: Vec<u8> = (0..200_000u32).flat_map(|x| x.wrapping_mul(2_654_435_761).to_le_bytes()).collect();
    for d in ["o", "a"] { c.pon(&format!("{d}/resources/app.asar"), &grande); }
    c.pon("t/dibujo.png", &grande[4_000..700_000]);
    let base = Some(("resources/app.asar".to_string(), c.d("o/resources/app.asar")));
    let r = Receta { cambios: vec![Cambio { ruta: "resources/app/dibujo.png".into(), nuevo: c.d("t/dibujo.png"), original: None, base }], ..Default::default() };
    let (_, tam) = crear(r, None, &c.d("asar"), NADA).unwrap();
    assert!(tam < 2_000, "{tam}");
    aplicar(&abrir(&c.d("asar")).unwrap(), &c.d("a"), false, NADA).unwrap();
    assert_eq!(fs::read(c.d("a/resources/app/dibujo.png")).unwrap(), &grande[4_000..700_000]);
    quitar(&c.d("a")).unwrap();
    assert!(!c.hay("a/resources/app"));

    // Wolf: con un UberWolf de mentira que «desempaca».
    c.pon("w/Data.wolf", "paquete");
    c.pon("w/Game.exe", "MZ");
    c.pon("orig.mps", "hello wolf");
    c.pon("trad.mps", "hola lobo");
    c.pon("uw.exe", "uberwolf");
    let r = || Receta {
        cambios: vec![Cambio { ruta: "Data/MapData/a.mps".into(), nuevo: c.d("trad.mps"), original: Some(c.d("orig.mps")), base: None }],
        wolf: Some((vec![("Data.wolf".into(), c.d("w/Data.wolf"))], vec!["Data".into()], c.d("uw.exe"))),
        ..Default::default()
    };
    crear(r(), None, &c.d("wolf"), NADA).unwrap();
    let p = abrir(&c.d("wolf")).unwrap();
    let sha = huella(&c.d("uw.exe")).unwrap().sha;
    let j = c.d("w");
    let bien = |_: &Path, j: &Path| -> R<()> { fs::create_dir_all(j.join("Data/MapData")).unwrap(); fs::write(j.join("Data/MapData/a.mps"), "hello wolf").unwrap(); Ok(()) };
    assert_eq!(aplicar_con(&p, &j, false, NADA, &bien, crate::UBERWOLF_SHA).unwrap_err().clave, "danado", "otro programa no se ejecuta");
    assert_eq!(aplicar_con(&p, &j, false, NADA, &|_, _| Ok(()), &sha).unwrap_err().clave, "wolf");
    assert!(c.hay("w/Data.wolf") && !c.hay("w/Data") && !c.hay("w/REX_parche"));
    aplicar_con(&p, &j, false, NADA, &bien, &sha).unwrap();
    assert_eq!(c.lee("w/Data/MapData/a.mps"), "hola lobo");
    assert!(!c.hay("w/Data.wolf") && !c.hay("w/REX_parche/UberWolfCli.exe"));
    assert_eq!(comprobar(&p.ficha, &j, NADA).unwrap().estado, Estado::Puesto);
    quitar(&j).unwrap();
    assert!(c.hay("w/Data.wolf") && !c.hay("w/Data") && !c.hay("w/REX_parche"));
}

#[test]
fn textos_de_plugins() {
    let js = "var $plugins =\n[\n{\"name\":\"A\",\"status\":true,\"parameters\":{\"Help Text\":\"Open the door\",\"Otro\":\"Open the door\"}}\n];\n";
    let pl = Plugin {
        ruta: "js/plugins.js".into(), nombre: "REX_Ajuste".into(), entrada: serde_json::json!({"name":"REX_Ajuste"}),
        textos: vec![crate::TextoPlugin { plugin: "A".into(), ruta: "/Help Text".into(), original: "Open the door".into(), nuevo: "Abre la puerta".into() }],
    };
    let t = plugin::poner(js, &pl).unwrap();
    assert!(t.contains("\"Help Text\":\"Abre la puerta\",\"Otro\":\"Open the door\"") && t.contains("REX_Ajuste"));
    // Alguien sumó un mod después: se quita solo lo nuestro.
    let con_mod = t.replace("\n];", ",\n{\"name\":\"Mod\"}\n];");
    let q = plugin::quitar(&con_mod, &pl).unwrap();
    assert!(q.contains("Mod") && !q.contains("REX_Ajuste") && !q.contains("Abre"));
    // Otro juego u otra versión: solo se suma el ajuste.
    let otro = js.replace("Open the door", "Close it");
    assert!(plugin::poner(&otro, &pl).unwrap().contains("Close it"));
}

#[test]
fn juego_dentro_de_un_paquete() {
    let c = Casa::nueva();
    let paq = crate::empaquetado::pruebas::armar(3, &[("Data\\System.rvdata2", b"\x04\x08hello system"), ("Data\\Map001.rvdata2", b"\x04\x08hello map")]);
    fs::create_dir_all(c.d("j")).unwrap();
    fs::write(c.d("j/Game.rgss3a"), &paq).unwrap();
    fs::write(c.d("orig.rvdata2"), b"\x04\x08hello map").unwrap();
    fs::write(c.d("nuevo.rvdata2"), b"\x04\x08hola mapa").unwrap();
    fs::write(c.d("copia.rgss3a"), &paq).unwrap();
    let r = Receta {
        cambios: vec![Cambio { ruta: "Data/Map001.rvdata2".into(), nuevo: c.d("nuevo.rvdata2"), original: Some(c.d("orig.rvdata2")), base: None }],
        paquete: Some(("Game.rgss3a".into(), c.d("copia.rgss3a"))),
        ..Default::default()
    };
    crear(r, None, &c.d("p"), NADA).unwrap();
    let p = abrir(&c.d("p")).unwrap();
    let j = c.d("j");
    assert_eq!(comprobar(&p.ficha, &j, NADA).unwrap().estado, Estado::Listo);
    aplicar(&p, &j, false, NADA).unwrap();
    assert_eq!(fs::read(j.join("Data/Map001.rvdata2")).unwrap(), b"\x04\x08hola mapa");
    assert!(!c.hay("j/Game.rgss3a") && c.hay("j/Data/System.rvdata2"));
    assert_eq!(comprobar(&p.ficha, &j, NADA).unwrap().estado, Estado::Puesto);
    // Poner el parche otra vez parte del paquete original.
    aplicar(&p, &j, false, NADA).unwrap();
    quitar(&j).unwrap();
    assert_eq!(fs::read(j.join("Game.rgss3a")).unwrap(), paq);
    assert_eq!(fs::read_dir(&j).unwrap().count(), 1);
    // Otra versión del juego: ni se abre.
    fs::write(j.join("Game.rgss3a"), [&paq[..], b"x"].concat()).unwrap();
    assert!(aplicar(&p, &j, false, NADA).is_err() && fs::read_dir(&j).unwrap().count() == 1);
}
