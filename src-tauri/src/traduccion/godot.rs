//! Juegos de Godot 3 y 4 (con .pck aparte o dentro del .exe, también cifrado).
//! REX no toca el .pck: pone al lado del juego un override.cfg (Godot lo lee siempre) que carga
//! rex_traductor.gd. Ese guion añade un idioma con la traducción, así que los menús y diálogos
//! cambian por el camino normal del motor, y pide a REX lo que falte (como XUnity en Unity).
//! Para leer los textos, el mismo juego se abre un momento sin ventana con REX_LEER: él sabe abrir
//! sus propias escenas aunque estén cifradas o compiladas. «Deshacer» quita los archivos. CAZU

use std::collections::BTreeMap;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use rex_parche_nucleo::crear::Cambio;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
// Las texturas mejoradas ponen su propia línea en el mismo override.cfg: ninguno borra la del otro.
use rex_texturas::godot::{con_linea, sin_linea, LINEA as TEXTURAS};

use super::{escribir_juego, rpgmaker, unity};

type R<T> = Result<T, String>;

const GUION4: &str = include_str!("../../recursos/rex_godot4.gd");
const GUION3: &str = include_str!("../../recursos/rex_godot3.gd");
const GUION: &str = "rex_traductor.gd";
const OVERRIDE: &str = "override.cfg";
const TRADUCCION: &str = "rex_traduccion.json";
pub const TEXTOS: &str = "rex_textos.json";
const RESPALDO: &str = "REX_original/godot";
const NOTA: &str = "REX_original/godot/instalado.json";
/// Un juego grande tarda en abrir todas sus escenas; pasado esto se usa lo que alcanzó a leer.
const ESPERA: Duration = Duration::from_secs(300);

pub struct Juego {
    pub raiz: PathBuf,
    /// Versión mayor de Godot: 3 o 4.
    pub version: u32,
    /// El .pck, o el .exe si lo lleva dentro.
    paquete: PathBuf,
    /// El programa del juego, si este sistema lo puede abrir.
    programa: Option<PathBuf>,
}

#[derive(Serialize, Deserialize, Default)]
struct Nota {
    /// El juego ya traía su override.cfg (la copia está en RESPALDO).
    tenia_override: bool,
    /// Con qué idioma y qué archivo del juego se leyeron los textos.
    leido: String,
}

/// Versión mayor del motor según la cabecera del .pck que empieza en `ini`.
fn version_en(f: &mut fs::File, ini: u64) -> Option<u32> {
    let mut b = [0u8; 12];
    f.seek(SeekFrom::Start(ini)).ok()?;
    f.read_exact(&mut b).ok()?;
    let n = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    (&b[..4] == b"GDPC" && (3..=4).contains(&n(8))).then(|| n(8))
}

/// Un .pck, o un ejecutable con el .pck al final (los últimos 12 bytes: tamaño y «GDPC»).
fn version_de(p: &Path) -> Option<u32> {
    let mut f = fs::File::open(p).ok()?;
    if let Some(v) = version_en(&mut f, 0) {
        return Some(v);
    }
    let fin = f.metadata().ok()?.len();
    let mut b = [0u8; 12];
    f.seek(SeekFrom::Start(fin.checked_sub(12)?)).ok()?;
    f.read_exact(&mut b).ok()?;
    if &b[8..] != b"GDPC" {
        return None;
    }
    let largo = u64::from_le_bytes(b[..8].try_into().ok()?);
    version_en(&mut f, (fin - 12).checked_sub(largo)?)
}

fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn se_abre(p: &Path) -> bool {
    if cfg!(windows) {
        return ext(p) == "exe";
    }
    let mut b = [0u8; 4];
    fs::File::open(p).and_then(|mut f| f.read_exact(&mut b)).is_ok() && &b == b"\x7fELF"
}

pub fn detectar(carpeta: &Path) -> Option<Juego> {
    let mut v: Vec<PathBuf> = fs::read_dir(carpeta).ok()?.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect();
    v.sort();
    let es_programa = |p: &Path| matches!(ext(p).as_str(), "exe" | "" | "x86_64" | "x86_32" | "x86" | "64");
    let con_paquete = v
        .iter()
        .filter(|p| ext(p) == "pck")
        .chain(v.iter().filter(|p| es_programa(p)))
        .find_map(|p| version_de(p).map(|n| (p.clone(), n)));
    let (paquete, version) = con_paquete?;
    let programa = if ext(&paquete) == "pck" {
        // Godot busca el .pck con el nombre de su programa.
        let base = paquete.file_stem()?.to_os_string();
        v.iter().find(|p| es_programa(p) && p.file_stem() == Some(&base) && se_abre(p)).cloned()
    } else {
        Some(paquete.clone()).filter(|p| se_abre(p))
    };
    Some(Juego { raiz: carpeta.to_path_buf(), version, paquete, programa })
}

/// Código de idioma de REX → el de Godot.
fn idioma(c: &str) -> &str {
    match c {
        "zh-Hans" | "zh" => "zh_CN",
        "zh-Hant" => "zh_TW",
        c => c,
    }
}

/// El override.cfg del juego (o uno nuevo) con la línea que carga el guion.
fn con_autoload(viejo: &str, ruta: &str) -> String {
    con_linea(viejo, &format!("REXTraductor=\"*{ruta}\""))
}

/// ¿Se ve en pantalla? Quita claves sueltas («MENU_START»), rutas y nombres internos.
fn sirve(t: &str) -> bool {
    rpgmaker::traducible(t) && !t.contains("res://") && !t.contains("user://")
}

impl Juego {
    fn nota(&self) -> Nota {
        fs::read_to_string(self.raiz.join(NOTA)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    fn guardar_nota(&self, n: &Nota) -> R<()> {
        escribir_juego(&self.raiz.join(NOTA), serde_json::to_vec_pretty(n).map_err(|e| e.to_string())?)
    }

    pub fn instalado(&self) -> bool {
        self.raiz.join(NOTA).is_file() && self.raiz.join(GUION).is_file()
    }

    fn json(&self, n: &str) -> Value {
        fs::read_to_string(self.raiz.join(n)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    /// ¿Ya se le puso una traducción? (no basta con haberlo preparado)
    pub fn traducido(&self) -> bool {
        self.instalado()
    }

    fn escribir_traduccion(&self, origen: &str, destino: &str, textos: &Value) -> R<()> {
        let url = format!("http://127.0.0.1:{}/xunity/{}?from={origen}&to={destino}&text=", unity::PUERTO, unity::clave());
        let v = json!({
            "origen": idioma(origen).split('_').next(),
            "destino": idioma(destino),
            "url": url,
            "claves": self.json(TEXTOS)["claves"].as_object().cloned().unwrap_or_default(),
            "textos": textos.as_object().cloned().unwrap_or_default(),
        });
        escribir_juego(&self.raiz.join(TRADUCCION), v.to_string())
    }

    /// Pone el guion y, si hace falta, lee los textos del juego.
    pub fn preparar(&self, origen: &str, destino: &str) -> R<()> {
        let cfg = self.raiz.join(OVERRIDE);
        let mut nota = self.nota();
        if !self.raiz.join(NOTA).is_file() {
            fs::create_dir_all(self.raiz.join(RESPALDO)).map_err(|e| format!("No pude escribir en la carpeta del juego: {e}"))?;
            // La copia es la del juego, sin la línea de las texturas.
            let mut suyo = cfg.is_file().then(|| fs::read_to_string(&cfg)).transpose().map_err(|e| e.to_string())?;
            if suyo.as_ref().is_some_and(|t| t.contains(TEXTURAS)) {
                suyo = sin_linea(&suyo.unwrap_or_default(), TEXTURAS);
            }
            nota.tenia_override = suyo.is_some();
            if let Some(t) = suyo {
                fs::write(self.raiz.join(RESPALDO).join(OVERRIDE), t).map_err(|e| e.to_string())?;
            }
            self.guardar_nota(&nota)?;
        }
        escribir_juego(&self.raiz.join(GUION), if self.version == 3 { GUION3 } else { GUION4 })?;
        // Con la ruta completa funciona aunque el juego se abra desde otra carpeta.
        let raiz = std::path::absolute(&self.raiz).unwrap_or_else(|_| self.raiz.clone());
        let ruta = raiz.join(GUION).to_string_lossy().replace('\\', "/");
        escribir_juego(&cfg, con_autoload(&fs::read_to_string(&cfg).unwrap_or_default(), &ruta))?;

        let m = fs::metadata(&self.paquete).map_err(|e| e.to_string())?;
        let fecha = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).unwrap_or(0);
        let leido = format!("{origen} {} {fecha}", m.len());
        let otro_idioma = !nota.leido.is_empty() && !nota.leido.starts_with(&format!("{origen} "));
        if otro_idioma {
            let _ = fs::remove_file(self.raiz.join(TEXTOS));
        }
        let previos = self.json(TRADUCCION);
        let mismos = previos["destino"] == idioma(destino) && !otro_idioma;
        self.escribir_traduccion(origen, destino, if mismos { &previos["textos"] } else { &Value::Null })?;
        if nota.leido != leido {
            match self.leer() {
                Ok(()) => {
                    nota.leido = leido;
                    self.guardar_nota(&nota)?;
                }
                Err(e) => super::consola(format!("⚠ {e}")),
            }
        }
        Ok(())
    }

    /// Abre el juego sin ventana para que anote sus textos y se cierre solo.
    fn leer(&self) -> R<()> {
        const JUGANDO: &str = "Ábrelo y juega un rato: REX anota lo que sale en pantalla. Luego vuelve a Analizar.";
        let Some(p) = &self.programa else {
            return Err(format!("No pude abrir el juego desde aquí para leer sus textos. {JUGANDO}"));
        };
        super::consola("Leyendo los textos del juego (se abre sin ventana, puede tardar un poco)…");
        let textos = self.raiz.join(TEXTOS);
        let antes = fs::metadata(&textos).and_then(|m| m.modified()).ok();
        let mut c = Command::new(p);
        c.current_dir(&self.raiz).env("REX_LEER", "1").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        if self.version == 3 {
            c.args(["--no-window", "--audio-driver", "Dummy"]);
        } else {
            c.arg("--headless");
        }
        let mut h = c.spawn().map_err(|e| format!("No pude abrir el juego para leer sus textos: {e}. {JUGANDO}"))?;
        let inicio = Instant::now();
        while h.try_wait().map_err(|e| e.to_string())?.is_none() {
            if inicio.elapsed() > ESPERA {
                let _ = h.kill();
                let _ = h.wait();
                break;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        let ahora = fs::metadata(&textos).and_then(|m| m.modified()).ok();
        if ahora.is_none() || ahora == antes {
            return Err(format!("El juego no dejó leer sus textos de una vez. {JUGANDO}"));
        }
        Ok(())
    }

    pub fn textos(&self) -> R<Vec<String>> {
        let v: Vec<String> = self.json(TEXTOS)["textos"].as_array().into_iter().flatten().filter_map(|t| t.as_str()).filter(|t| sirve(t)).map(String::from).collect();
        if v.is_empty() {
            return Err("Todavía no hay textos de este juego. Ábrelo, juega un rato (REX anota lo que sale en pantalla) y vuelve a Analizar.".into());
        }
        Ok(v)
    }

    pub fn aplicar(&self, buscar: &dyn Fn(&str) -> Option<String>, origen: &str, destino: &str) -> R<usize> {
        if !self.instalado() {
            return Err("Primero pulsa «Analizar» y prepara el juego.".into());
        }
        let v: BTreeMap<String, String> = self.textos()?.into_iter().filter_map(|t| buscar(&t).map(|r| (t, r))).collect();
        self.escribir_traduccion(origen, destino, &json!(v))?;
        Ok(v.len())
    }

    pub fn deshacer(&self) -> R<()> {
        if !self.raiz.join(NOTA).is_file() {
            return Err("No hay nada que deshacer: este juego nunca se tradujo con REX.".into());
        }
        let cfg = self.raiz.join(OVERRIDE);
        let texturas = fs::read_to_string(&cfg).ok().and_then(|t| t.lines().find(|l| l.starts_with(TEXTURAS)).map(String::from));
        let suyo = self.raiz.join(RESPALDO).join(OVERRIDE);
        if let Some(l) = texturas {
            let base = if self.nota().tenia_override { fs::read_to_string(&suyo).map_err(|e| format!("No pude devolver {OVERRIDE}: {e}"))? } else { String::new() };
            fs::write(&cfg, con_linea(&base, &l)).map_err(|e| format!("No pude devolver {OVERRIDE}: {e}"))?;
        } else if self.nota().tenia_override {
            fs::copy(&suyo, &cfg).map_err(|e| format!("No pude devolver {OVERRIDE}: {e}"))?;
        } else if cfg.is_file() {
            fs::remove_file(&cfg).map_err(|e| format!("No pude quitar {OVERRIDE}: {e}. Cierra el juego e inténtalo de nuevo."))?;
        }
        for n in [GUION, TRADUCCION, TEXTOS] {
            let _ = fs::remove_file(self.raiz.join(n));
        }
        fs::remove_dir_all(self.raiz.join(RESPALDO)).map_err(|e| e.to_string())?;
        // Solo si no guarda copias de otra cosa.
        let _ = fs::remove_dir(self.raiz.join("REX_original"));
        Ok(())
    }

    /// Los archivos para un parche: sin la dirección de este REX ni la ruta de este PC.
    pub fn para_parche(&self, tmp: &Path) -> R<Vec<Cambio>> {
        let mut t = self.json(TRADUCCION);
        if !self.instalado() || t["textos"].as_object().is_none_or(|o| o.is_empty()) {
            return Ok(Vec::new());
        }
        t["url"] = json!("");
        let copia = self.raiz.join(RESPALDO).join(OVERRIDE);
        let original = self.nota().tenia_override.then_some(copia);
        let base = original.as_ref().and_then(|p| fs::read_to_string(p).ok()).unwrap_or_default();
        let (cfg, trad) = (tmp.join(OVERRIDE), tmp.join(TRADUCCION));
        fs::write(&cfg, con_autoload(&base, &format!("res://{GUION}"))).map_err(|e| e.to_string())?;
        fs::write(&trad, t.to_string()).map_err(|e| e.to_string())?;
        Ok(vec![
            Cambio { ruta: OVERRIDE.into(), nuevo: cfg, original, base: None },
            Cambio { ruta: TRADUCCION.into(), nuevo: trad, original: None, base: None },
            Cambio { ruta: GUION.into(), nuevo: self.raiz.join(GUION), original: None, base: None },
        ])
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn pck(v: u32) -> Vec<u8> {
        let mut b = b"GDPC".to_vec();
        for n in [2, v, 4, 1] {
            b.extend_from_slice(&u32::to_le_bytes(n));
        }
        b
    }

    fn carpeta(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_godot_{n}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn detecta_suelto_y_dentro_del_exe() {
        let d = carpeta("detecta");
        fs::write(d.join("Juego.pck"), pck(3)).unwrap();
        assert_eq!(detectar(&d).unwrap().version, 3);
        fs::remove_file(d.join("Juego.pck")).unwrap();
        let p = pck(4);
        let mut exe = b"MZ relleno".to_vec();
        exe.extend_from_slice(&p);
        exe.extend_from_slice(&(p.len() as u64).to_le_bytes());
        exe.extend_from_slice(b"GDPC");
        fs::write(d.join("Juego.exe"), exe).unwrap();
        assert_eq!(detectar(&d).unwrap().version, 4);
        // Siglus también usa .pck.
        fs::write(d.join("Juego.exe"), b"MZ").unwrap();
        fs::write(d.join("Scene.pck"), [0u8; 64]).unwrap();
        assert!(detectar(&d).is_none());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn respeta_el_override_del_juego() {
        let d = carpeta("override");
        fs::write(d.join("Juego.pck"), pck(4)).unwrap();
        let suyo = "[display]\nwindow/size/mode=3\n[autoload]\nOtro=\"*res://otro.gd\"\n";
        fs::write(d.join(OVERRIDE), suyo).unwrap();
        let j = detectar(&d).unwrap();
        j.preparar("en", "es").unwrap();
        j.preparar("en", "es").unwrap();
        let c = fs::read_to_string(d.join(OVERRIDE)).unwrap();
        assert_eq!(c.matches("REXTraductor=").count(), 1, "{c}");
        assert_eq!(c.matches("[autoload]").count(), 1);
        assert!(c.contains("window/size/mode=3") && c.contains("Otro="));
        // Sin programa que abrir: se llena jugando.
        assert!(j.textos().is_err());
        fs::write(d.join(TEXTOS), json!({"textos": ["Start", "MENU_START", "res://a b.png", "Good morning!"], "claves": {"MENU_START": "Start"}}).to_string()).unwrap();
        assert_eq!(j.textos().unwrap(), ["Start", "Good morning!"]);
        assert_eq!(j.aplicar(&|t| (t == "Start").then(|| "Empezar".into()), "en", "es").unwrap(), 1);
        let t = j.json(TRADUCCION);
        assert_eq!((&t["textos"]["Start"], &t["claves"]["MENU_START"]), (&json!("Empezar"), &json!("Start")));
        let tmp = carpeta("override_tmp");
        let p = j.para_parche(&tmp).unwrap();
        assert!(p[0].original.is_some() && fs::read_to_string(&p[0].nuevo).unwrap().contains("*res://rex_traductor.gd"));
        assert!(!fs::read_to_string(&p[1].nuevo).unwrap().contains("127.0.0.1"));
        j.deshacer().unwrap();
        assert_eq!(fs::read_to_string(d.join(OVERRIDE)).unwrap(), suyo);
        assert_eq!(fs::read_dir(&d).unwrap().count(), 2);
        let _ = fs::remove_dir_all(&d);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn no_se_lleva_la_linea_de_las_texturas() {
        let mia = "REXTexturas=\"*t.gd\"";
        for suyo in [None, Some("[display]\nwindow/size/mode=3\n")] {
            // Texturas puestas antes de traducir.
            let d = carpeta("texturas");
            fs::write(d.join("Juego.pck"), pck(4)).unwrap();
            fs::write(d.join(OVERRIDE), con_linea(suyo.unwrap_or(""), mia)).unwrap();
            let j = detectar(&d).unwrap();
            j.preparar("en", "es").unwrap();
            j.deshacer().unwrap();
            let c = fs::read_to_string(d.join(OVERRIDE)).unwrap();
            assert!(c.contains(mia) && !c.contains("REXTraductor"), "{c}");
            // Quitadas las texturas mientras estaba traducido: deshacer no las revive.
            j.preparar("en", "es").unwrap();
            let c = fs::read_to_string(d.join(OVERRIDE)).unwrap();
            fs::write(d.join(OVERRIDE), sin_linea(&c, TEXTURAS).unwrap()).unwrap();
            j.deshacer().unwrap();
            assert!(!fs::read_to_string(d.join(OVERRIDE)).unwrap_or_default().contains("REXTexturas"));
            assert_eq!(d.join(OVERRIDE).exists(), suyo.is_some());
            let _ = fs::remove_dir_all(&d);
        }
    }

    /// Con un juego exportado de verdad: REX_GODOT=<carpeta> cargo test godot_real -- --ignored
    #[test]
    #[ignore]
    fn godot_real() {
        let d = PathBuf::from(std::env::var("REX_GODOT").unwrap());
        let j = detectar(&d).unwrap();
        j.preparar("en", "es").unwrap();
        let t = j.textos().unwrap();
        println!("Godot {}: {t:?}", j.version);
        assert!(t.iter().any(|x| x == "The door is locked.") && t.iter().any(|x| x == "Leave the game" || x == "Start the adventure"));
        assert_eq!(j.aplicar(&|t| Some(format!("ES {t}")), "en", "es").unwrap(), t.len());
        let salida = Command::new(j.programa.as_ref().unwrap()).args(if j.version == 3 { vec!["--no-window", "--audio-driver", "Dummy"] } else { vec!["--headless"] }).current_dir("/").output().unwrap();
        let s = String::from_utf8_lossy(&salida.stdout);
        println!("{s}");
        assert!(s.contains("ES Start the adventure") && s.contains("ES The door is locked."));
        j.deshacer().unwrap();
        assert!(!d.join(OVERRIDE).exists() && !d.join("REX_original").exists());
    }
}
