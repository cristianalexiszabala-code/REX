// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Biblioteca de traducciones compartidas: alguien traduce un juego y los demás bajan la traducción.
//! No viajan parches ni archivos del juego, solo DATOS: la huella de cada texto original y su
//! traducción. El que la baja usa su propio REX para ponerla, así que:
//! - sirve aunque el juego sea de otra versión (encaja texto por texto);
//! - nadie puede colar un programa, y lo que un motor entendería como orden se descarta (`segura`);
//! - el guion original del juego no se publica.
//! Se publica con un «issue» de GitHub; .github/workflows/traducciones.yml lo revisa y lo deja en la
//! rama `traducciones` (indice.json y t/<número>.json.gz). REX baja el índice entero y busca aquí
//! mismo: nadie se entera de qué juegos tienes.
use super::{juego_de, memoria::Memoria, parche::{aparte, bonito, libre, motor}, reaplicar, ruta_huellas, ruta_memoria, textos_unicos};
use rex_parche_nucleo::Datos;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tauri::{AppHandle, Manager};

type R<T> = Result<T, String>;
const FORMATO: u32 = 1;
const RAMA: &str = "traducciones";
/// Huellas de muestra con las que se reconoce un juego aunque se llame distinto.
const MUESTRA: usize = 48;
/// GitHub no deja adjuntar más de 25 MB.
const TOPE_GZ: usize = 24 << 20;
const TOPE_JSON: u64 = 200 << 20;
const TOPE_INDICE: usize = 40 << 20;
const MINIMO: usize = 20;
/// Proveedor con el que queda en la memoria: «compartida:<autor>».
const QUIEN: &str = "compartida";

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Archivo {
    pub formato: u32,
    pub datos: Datos,
    /// Textos distintos que tiene el juego (traducidos o no).
    pub total: usize,
    pub muestra: Vec<String>,
    /// huella del texto original → traducción
    pub textos: BTreeMap<String, String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Indice { formato: u32, entradas: Vec<Entrada> }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Entrada {
    /// Número del issue: también es el nombre del archivo.
    pub id: u64,
    pub sha: String,
    pub bytes: u64,
    pub publicado_por: String,
    pub datos: Datos,
    pub total: usize,
    #[serde(skip_serializing)]
    pub muestra: Vec<String>,
    /// Cuánto se parece al juego elegido (0-100). None = no se miró.
    #[serde(skip_deserializing)]
    pub encaje: Option<u8>,
}

/// Huella corta de un texto original.
pub fn clave(t: &str) -> String { Sha256::digest(t.as_bytes()).iter().take(8).map(|b| format!("{b:02x}")).collect() }

fn especiales(t: &str) -> Vec<&str> {
    use std::sync::LazyLock;
    static S: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"\[[^\]]*\]?|\{[^}]*\}?|<[^>]*>?|\\[A-Za-z]+|\\.|[\]}>]|%\([^)]*\)?").unwrap());
    S.find_iter(t).map(|m| m.as_str()).collect()
}

/// ¿Se puede meter esta traducción de un desconocido en el juego? Ren'Py ejecuta lo que va entre
/// [ ], y RPG Maker tiene plugins con códigos que corren programas: todo código de la traducción
/// tiene que estar ya, igual, en el texto original (y no más veces). Tampoco se cuelan enlaces.
pub fn segura(original: &str, t: &str) -> bool {
    if t.trim().is_empty() || t.chars().count() > original.chars().count() * 8 + 200 { return false; }
    if t.chars().any(|c| (c.is_control() && !original.contains(c) && c != '\n') || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')) { return false; }
    let mut hay: HashMap<&str, usize> = HashMap::new();
    for e in super::proteccion::CODIGOS.find_iter(original).map(|m| m.as_str()).chain(especiales(original)) { *hay.entry(e).or_default() += 1; }
    let mut van: HashMap<&str, usize> = HashMap::new();
    for e in super::proteccion::CODIGOS.find_iter(t).map(|m| m.as_str()).chain(especiales(t)) { *van.entry(e).or_default() += 1; }
    if van.iter().any(|(e, n)| hay.get(e).is_none_or(|h| h < n)) { return false; }
    let (o, b) = (original.to_lowercase(), t.to_lowercase());
    !["://", "www.", "discord.g", "t.me/", ".com/", "javascript:"].iter().any(|x| b.contains(x) && !o.contains(x))
}

/// Las huellas más bajas: de dos versiones del mismo juego salen casi las mismas.
fn muestra(claves: &HashSet<String>) -> Vec<String> {
    let mut v: Vec<String> = claves.iter().cloned().collect();
    v.sort_unstable();
    v.truncate(MUESTRA);
    v
}

fn encaje(muestra: &[String], claves: &HashSet<String>) -> u8 {
    if muestra.is_empty() { return 0; }
    (muestra.iter().filter(|m| claves.contains(*m)).count() * 100 / muestra.len()) as u8
}

fn empaquetar(a: &Archivo) -> R<Vec<u8>> {
    let mut g = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::best());
    g.write_all(&serde_json::to_vec(a).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let v = g.finish().map_err(|e| e.to_string())?;
    if v.len() > TOPE_GZ { return Err("Esta traducción es demasiado grande para la biblioteca. Compártela con «Crear parche».".into()); }
    Ok(v)
}

fn desempaquetar(b: &[u8]) -> R<Archivo> {
    let mut v = Vec::new();
    let malo = |_| "La traducción está dañada. Vuelve a bajarla.".to_string();
    flate2::read::GzDecoder::new(b).take(TOPE_JSON + 1).read_to_end(&mut v).map_err(malo)?;
    if v.len() as u64 > TOPE_JSON { return Err("La traducción es demasiado grande.".into()); }
    let a: Archivo = serde_json::from_slice(&v).map_err(|_| malo(std::io::Error::other("")))?;
    if a.formato > FORMATO { return Err("Esta traducción se hizo con un REX más nuevo. Actualiza REX para usarla.".into()); }
    idioma(&a.datos.origen)?;
    idioma(&a.datos.destino)?;
    Ok(a)
}

fn idioma(c: &str) -> R<()> {
    if (2..=12).contains(&c.len()) && c.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') { Ok(()) } else { Err("La traducción no dice bien de qué idioma a cuál es.".into()) }
}

/// Lo que se publica de un juego, y cuánto de eso ya venía de la biblioteca.
fn reunir(textos: &[String], m: &Memoria, o: &str, d: &str) -> (Archivo, usize, Vec<(String, usize)>) {
    let claves: HashSet<String> = textos.iter().map(|t| clave(t)).collect();
    let mut a = Archivo { formato: FORMATO, total: claves.len(), muestra: muestra(&claves), ..Default::default() };
    let (mut ajenos, mut quien): (usize, BTreeMap<String, usize>) = Default::default();
    for t in textos {
        let Some(x) = m.buscar(o, d, t).filter(|x| x != t && segura(t, x)) else { continue };
        let p = m.quien(o, d, t).unwrap_or_default();
        if p.starts_with(QUIEN) { ajenos += 1; }
        if let Some(b) = bonito(&p) { *quien.entry(b).or_default() += 1; }
        a.textos.insert(clave(t), x);
    }
    let mut quien: Vec<_> = quien.into_iter().collect();
    quien.sort_by_key(|x| std::cmp::Reverse(x.1));
    (a, ajenos, quien)
}

#[derive(Serialize, Debug, PartialEq, Default)]
pub struct Bajada {
    /// Frases nuevas que entraron.
    puestas: usize,
    /// Ya estaban traducidas en este PC: no se tocan.
    ya: usize,
    /// El juego las tiene y la traducción no.
    faltan: usize,
    /// Descartadas por traer códigos que el original no tiene.
    descartadas: usize,
    origen: String,
    destino: String,
}

/// Empareja la traducción con los textos de este juego. Lo que ya tradujo el usuario no se pisa.
fn emparejar(a: &Archivo, textos: &[String], m: &Memoria) -> (Vec<(String, String)>, Bajada) {
    let (o, d) = (a.datos.origen.as_str(), a.datos.destino.as_str());
    let mut b = Bajada { origen: o.into(), destino: d.into(), ..Default::default() };
    let mut pares = Vec::new();
    for t in textos {
        if m.buscar(o, d, t).is_some() { b.ya += 1; continue; }
        match a.textos.get(&clave(t)) {
            Some(x) if segura(t, x) => pares.push((t.clone(), x.clone())),
            Some(_) => b.descartadas += 1,
            None => b.faltan += 1,
        }
    }
    b.puestas = pares.len();
    (pares, b)
}

fn repo(app: &AppHandle) -> String { crate::actualizador::repo(app).unwrap_or_else(|| "cristianalexiszabala-code/REX".into()) }

fn limpio(t: &str, n: usize) -> String { t.trim().chars().filter(|c| *c == '\n' || !c.is_control()).take(n).collect::<String>() }

/// Con qué idiomas se aplicó a este juego (si no se aplicó, los elegidos).
fn idiomas(huellas: &Path, carpeta: &str, o: String, d: String) -> (String, String) {
    reaplicar::huella(huellas, carpeta).map(|h| (h.origen, h.destino)).unwrap_or((o, d))
}

#[derive(Serialize)]
pub struct Preparada { datos: Datos, total: usize }

fn revisar(a: &Archivo, ajenos: usize) -> R<()> {
    if a.textos.len() < MINIMO { return Err(format!("Este juego tiene muy pocos textos traducidos ({}). Tradúcelo primero y luego compártelo.", a.textos.len())); }
    if ajenos * 10 > a.textos.len() * 9 { return Err("Esta traducción ya salió de la biblioteca. Corrige o traduce más frases si quieres publicar la tuya.".into()); }
    Ok(())
}

/// Ficha ya rellena para que el usuario solo la revise antes de publicar.
#[tauri::command]
pub async fn compartidas_preparar(app: AppHandle, carpeta: String, origen: String, destino: String) -> R<Preparada> {
    libre(&app)?;
    let (mem, huellas) = (ruta_memoria(&app)?, ruta_huellas(&app)?);
    aparte(move || {
        let (origen, destino) = idiomas(&huellas, &carpeta, origen, destino);
        let j = juego_de(&carpeta)?;
        let m = Memoria::abrir(&mem)?;
        let (a, ajenos, quien) = reunir(&textos_unicos(&j, &origen)?, &m, &origen, &destino);
        revisar(&a, ajenos)?;
        Ok(Preparada {
            total: a.total,
            datos: Datos {
                version_juego: crate::version_juego::leer(Path::new(&carpeta)).map(|v| v.version).unwrap_or_default(),
                motor: motor(&j), origen, destino, textos: a.textos.len() as u64,
                herramienta: quien.into_iter().take(2).map(|x| x.0).collect::<Vec<_>>().join(" + "),
                ..Default::default()
            },
        })
    }).await
}

#[derive(Serialize)]
pub struct Publicada { ruta: String, bytes: usize, url: String }

/// Deja el archivo en Descargas. No envía nada: `url` es el issue de GitHub ya escrito, donde el
/// usuario arrastra el archivo y decide si publica (ver `compartidas_publicar`).
#[tauri::command]
pub async fn compartidas_guardar(app: AppHandle, carpeta: String, datos: Datos) -> R<Publicada> {
    libre(&app)?;
    let mem = ruta_memoria(&app)?;
    let dir = app.path().download_dir().or_else(|_| app.path().app_data_dir()).map_err(|e| e.to_string())?;
    let repo = repo(&app);
    aparte(move || {
        idioma(&datos.origen)?;
        idioma(&datos.destino)?;
        let m = Memoria::abrir(&mem)?;
        let (mut a, ajenos, _) = reunir(&textos_unicos(&juego_de(&carpeta)?, &datos.origen)?, &m, &datos.origen, &datos.destino);
        revisar(&a, ajenos)?;
        a.datos = Datos {
            juego: limpio(&datos.juego, 120).replace('\n', " "), version_juego: limpio(&datos.version_juego, 60), motor: limpio(&datos.motor, 60), herramienta: limpio(&datos.herramienta, 120),
            autor: limpio(&datos.autor, 60), notas: limpio(&datos.notas, 500), origen: datos.origen, destino: datos.destino,
            textos: a.textos.len() as u64, fecha: crate::biblioteca::ahora(), rex: env!("CARGO_PKG_VERSION").into(),
            ..Default::default()
        };
        if a.datos.juego.is_empty() { return Err("Escribe el nombre del juego.".into()); }
        let b = empaquetar(&a)?;
        let corto: String = a.datos.juego.to_lowercase().split(|c: char| !c.is_ascii_alphanumeric()).filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-").chars().take(40).collect();
        let ruta = dir.join(format!("traduccion-{}-{}.json.gz", if corto.is_empty() { "juego" } else { corto.trim_end_matches('-') }, a.datos.destino));
        super::escribir_seguro(&ruta, &b).map_err(|e| format!("No pude guardar el archivo en {}: {e}", dir.display()))?;
        Ok(Publicada { ruta: ruta.to_string_lossy().into_owned(), bytes: b.len(), url: direccion(&repo, &a.datos) })
    }).await
}

fn direccion(repo: &str, d: &Datos) -> String {
    let c = crate::ayuda::codificar;
    // El título empieza así porque con eso lo reconoce traducciones.yml.
    let titulo = format!("[Traducción] {} ({} → {})", d.juego, d.origen, d.destino);
    let cuerpo = "Arrastra aquí abajo el archivo «traduccion-….json.gz» que REX dejó en Descargas, espera a que termine de subir y pulsa el botón verde.\n\nDrag the file here, wait for the upload and press the green button.\n\n";
    format!("https://github.com/{repo}/issues/new?title={}&body={}", c(&titulo), c(cuerpo))
}

/// Abre la carpeta con el archivo señalado y el issue en el navegador.
#[tauri::command]
pub fn compartidas_publicar(app: AppHandle, ruta: String, datos: Datos) -> R<()> {
    let p = PathBuf::from(&ruta);
    let nombre = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    if !p.is_file() || !nombre.starts_with("traduccion-") || !nombre.ends_with(".json.gz") { return Err("No encuentro el archivo de la traducción. Vuelve a crearlo.".into()); }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display())).spawn();
    }
    #[cfg(not(windows))]
    if let Some(d) = p.parent() { let _ = std::process::Command::new("xdg-open").arg(d).spawn(); }
    crate::ayuda::abrir_navegador(&direccion(&repo(&app), &datos))
}

/// Página de la traducción en GitHub: comentar, dar las gracias o avisar de un problema.
#[tauri::command]
pub fn compartidas_ver(app: AppHandle, id: u64) -> R<()> {
    crate::ayuda::abrir_navegador(&format!("https://github.com/{}/issues/{id}", repo(&app)))
}

#[derive(Serialize)]
pub struct Lista {
    entradas: Vec<Entrada>,
    /// No hubo Internet: es la lista guardada de la última vez.
    vieja: bool,
}

async fn bajar_indice(app: &AppHandle, forzar: bool) -> R<(Indice, bool)> {
    let dir = app.path().app_cache_dir().map_err(|e| e.to_string())?;
    let guardado = dir.join("traducciones_indice.json");
    let leer = || fs::read(&guardado).ok().and_then(|b| serde_json::from_slice::<Indice>(&b).ok());
    let reciente = fs::metadata(&guardado).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t < Duration::from_secs(600));
    if reciente && !forzar { if let Some(i) = leer() { return Ok((i, false)); } }
    let url = format!("https://raw.githubusercontent.com/{}/{RAMA}/indice.json", repo(app));
    let pedir = async {
        let c = reqwest::Client::builder().user_agent("REX").connect_timeout(Duration::from_secs(15)).read_timeout(Duration::from_secs(30)).build().map_err(|e| e.to_string())?;
        let mut r = c.get(url).send().await.map_err(|e| e.to_string())?;
        // Nadie ha publicado todavía: la rama no existe.
        if r.status() == reqwest::StatusCode::NOT_FOUND { return Ok(br#"{"formato":1,"entradas":[]}"#.to_vec()); }
        r = r.error_for_status().map_err(|e| e.to_string())?;
        let mut v = Vec::new();
        while let Some(t) = r.chunk().await.map_err(|e| e.to_string())? {
            v.extend_from_slice(&t);
            if v.len() > TOPE_INDICE { return Err("la lista es demasiado grande".to_string()); }
        }
        Ok(v)
    }.await;
    let fallo = match pedir {
        Ok(v) => match serde_json::from_slice::<Indice>(&v) {
            Ok(i) if i.formato <= FORMATO => {
                let _ = fs::create_dir_all(&dir);
                let _ = super::escribir_seguro(&guardado, &v);
                return Ok((i, false));
            }
            Ok(_) => return Err("La biblioteca necesita un REX más nuevo. Actualiza REX para verla.".into()),
            Err(e) => e.to_string(),
        },
        Err(e) => e,
    };
    leer().map(|i| (i, true)).ok_or(format!("No pude abrir la biblioteca de traducciones. Revisa tu conexión. ({fallo})"))
}

/// La biblioteca. Con `carpeta`, dice cuánto encaja cada traducción con ese juego y pone primero las que más.
#[tauri::command]
pub async fn compartidas_lista(app: AppHandle, carpeta: Option<String>, forzar: bool) -> R<Lista> {
    let (i, vieja) = bajar_indice(&app, forzar).await?;
    aparte(move || {
        let mut entradas: Vec<Entrada> = i.entradas.into_iter().filter(|e| idioma(&e.datos.origen).is_ok() && idioma(&e.datos.destino).is_ok()).collect();
        if let Some(j) = carpeta.as_deref().and_then(|c| juego_de(c).ok()) {
            // Qué textos salen puede depender del idioma del juego (RPG Maker viejos).
            let mut por: HashMap<String, HashSet<String>> = HashMap::new();
            for e in &mut entradas {
                let c = por.entry(e.datos.origen.clone()).or_insert_with(|| textos_unicos(&j, &e.datos.origen).unwrap_or_default().iter().map(|t| clave(t)).collect());
                if !c.is_empty() { e.encaje = Some(encaje(&e.muestra, c)); }
            }
        }
        entradas.sort_by_key(|e| std::cmp::Reverse((e.encaje, e.datos.textos, e.datos.fecha)));
        Ok(Lista { entradas, vieja })
    }).await
}

/// Baja una traducción y la mete en la memoria de REX. Después la interfaz llama a `traduccion_aplicar`.
#[tauri::command]
pub async fn compartidas_bajar(app: AppHandle, carpeta: String, id: u64) -> R<Bajada> {
    libre(&app)?;
    let e = bajar_indice(&app, false).await?.0.entradas.into_iter().find(|e| e.id == id).ok_or("Esa traducción ya no está en la biblioteca.")?;
    let b = crate::descargas::a_memoria(&format!("compartida-{id}"), "la traducción", &format!("https://raw.githubusercontent.com/{}/{RAMA}/t/{id}.json.gz", repo(&app))).await?;
    if crate::actualizador::sha256_hex(&b) != e.sha { return Err("La traducción cambió mientras la bajabas. Actualiza la lista y vuelve a intentarlo.".into()); }
    let mem = ruta_memoria(&app)?;
    aparte(move || {
        let a = desempaquetar(&b)?;
        let m = Memoria::abrir(&mem)?;
        let (pares, r) = emparejar(&a, &textos_unicos(&juego_de(&carpeta)?, &a.datos.origen)?, &m);
        if r.puestas == 0 && r.ya == 0 { return Err("Esta traducción no es de este juego: no encajó ninguna frase.".into()); }
        let autor = limpio(&a.datos.autor, 60);
        m.guardar_muchos(&a.datos.origen, &a.datos.destino, &pares, &format!("{QUIEN}:{}", if autor.is_empty() { "alguien" } else { &autor }))?;
        Ok(r)
    }).await
}

/// Olvida lo que vino de la biblioteca para este juego (si no gustó), para traducirlo de otra forma.
#[tauri::command]
pub async fn compartidas_olvidar(app: AppHandle, carpeta: String, origen: String, destino: String) -> R<usize> {
    libre(&app)?;
    let (mem, huellas) = (ruta_memoria(&app)?, ruta_huellas(&app)?);
    aparte(move || {
        let (origen, destino) = idiomas(&huellas, &carpeta, origen, destino);
        Memoria::abrir(&mem)?.olvidar_de(&origen, &destino, &textos_unicos(&juego_de(&carpeta)?, &origen)?, QUIEN)
    }).await
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn memoria(n: &str) -> Memoria {
        let p = std::env::temp_dir().join(format!("rex_compartidas_{n}_{}.sqlite", std::process::id()));
        let _ = fs::remove_file(&p);
        Memoria::abrir(&p).unwrap()
    }

    #[test]
    fn nada_de_ordenes_ajenas() {
        for (o, t) in [
            ("Hi [name]!", "¡Hola [name]!"), ("\\C[3]Potion\\C[0]", "\\C[3]Poción\\C[0]"), ("{i}Run{/i} 50%", "{i}Corre{/i} 50 %"),
            ("He said no.", "Dijo: «no»."), ("Visit www.a.com", "Visita www.a.com"), ("a\nb", "a b\nc"), ("<b>Go</b>", "<b>Ve</b>"),
        ] { assert!(segura(o, t), "{t}"); }
        for (o, t) in [
            ("Hi", "[__import__('os').system('calc')]"), ("Hi", "[a b]"), ("Hi", "Hola [x"), ("Hi [name]!", "[name] [name]"), ("Hi [name]!", "Hola [name.evil()]"),
            ("Hi", "\\js<require('child_process')>"), ("Hi", "\\C[3]Hola"), ("Hi", "{a=http}x{/a}"), ("Hi", "<script>x"), ("Hi", "%(x)s"),
            ("Hi", "Entra a discord.gg/x"), ("Hi", "https://x"), ("Hi", ""), ("Hi", &"ja".repeat(300)), ("Hi", "a\u{202e}b"), ("\\V[1] gold", "\\V[2] oro"),
        ] { assert!(!segura(o, t), "{t}"); }
    }

    #[test]
    fn ida_y_vuelta_entre_dos_personas() {
        let textos: Vec<String> = (0..200).map(|i| format!("This is line number {i}.")).collect();
        let a = memoria("a");
        let pares: Vec<_> = textos.iter().take(150).enumerate().map(|(i, t)| (t.clone(), format!("Esta es la línea {i}."))).collect();
        a.guardar_muchos("en", "es", &pares, "gemini:x").unwrap();
        let (mut arch, ajenos, _) = reunir(&textos, &a, "en", "es");
        assert_eq!((arch.textos.len(), arch.total, ajenos, arch.muestra.len()), (150, 200, 0, MUESTRA));
        arch.datos.origen = "en".into(); arch.datos.destino = "es".into();
        // Alguien mete a mano una orden para una frase del juego.
        arch.textos.insert(clave(&textos[3]), "[evil()]".into());
        let b = empaquetar(&arch).unwrap();
        assert!(!String::from_utf8_lossy(&serde_json::to_vec(&arch).unwrap()).contains("This is line"));
        let arch = desempaquetar(&b).unwrap();
        // Otra versión del juego: faltan 20 líneas y hay 10 nuevas.
        let mut otros: Vec<String> = textos[20..].to_vec();
        otros.extend((0..10).map(|i| format!("New line {i}")));
        otros.push(textos[3].clone());
        let claves = otros.iter().map(|t| clave(t)).collect();
        assert!(encaje(&arch.muestra, &claves) > 60);
        assert_eq!(encaje(&arch.muestra, &HashSet::from([clave("Otro juego")])), 0);
        let m = memoria("b");
        m.guardar("en", "es", &textos[30], "Mi línea.", "manual").unwrap();
        let (pares, r) = emparejar(&arch, &otros, &m);
        assert_eq!((r.puestas, r.ya, r.faltan, r.descartadas), (129, 1, 60, 1));
        m.guardar_muchos("en", "es", &pares, "compartida:Ana").unwrap();
        assert_eq!(m.buscar("en", "es", &textos[30]).as_deref(), Some("Mi línea."));
        // Lo bajado no se puede volver a publicar como propio.
        let (c, ajenos, _) = reunir(&otros, &m, "en", "es");
        assert!(revisar(&c, ajenos).is_err());
        assert_eq!(m.olvidar_de("en", "es", &otros, QUIEN).unwrap(), 129);
        assert_eq!(m.buscar("en", "es", &textos[31]), None);
        assert_eq!(m.buscar("en", "es", &textos[30]).as_deref(), Some("Mi línea."));
    }

    /// Lo que escribe REX lo acepta el revisor de GitHub, y REX lee lo que el revisor publica. Necesita Node.
    #[test]
    #[ignore]
    fn ida_y_vuelta_con_github() {
        let textos: Vec<String> = (0..60).map(|i| format!("Hi [name], line {i}.")).collect();
        let m = memoria("gh");
        m.guardar_muchos("en", "es", &textos.iter().enumerate().map(|(i, t)| (t.clone(), format!("Hola [name], línea {i}."))).collect::<Vec<_>>(), "ollama:x").unwrap();
        let (mut a, _, _) = reunir(&textos, &m, "en", "es");
        a.datos = Datos { juego: "Juego ñ".into(), autor: "Ana".into(), notas: "dos\nlíneas".into(), origen: "en".into(), destino: "es".into(), textos: 60, fecha: 1, rex: "0.50.0".into(), ..Default::default() };
        let d = std::env::temp_dir().join(format!("rex_gh_{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("a.gz"), empaquetar(&a).unwrap()).unwrap();
        let guion = "import fs from 'node:fs'; const { revisar } = await import(process.argv[2]); const { gz, ...e } = revisar(fs.readFileSync(process.argv[1] + '/a.gz')); \
            fs.writeFileSync(process.argv[1] + '/b.gz', gz); fs.writeFileSync(process.argv[1] + '/i.json', JSON.stringify({ formato: 1, entradas: [{ id: 7, publicado_por: 'ana', ...e }] }));";
        let mjs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../.github/traducciones/revisar.mjs").canonicalize().unwrap();
        assert!(std::process::Command::new("node").args(["--input-type=module", "-e", guion]).arg(&d).arg(mjs).status().unwrap().success());
        let i: Indice = serde_json::from_slice(&fs::read(d.join("i.json")).unwrap()).unwrap();
        let (e, b) = (&i.entradas[0], fs::read(d.join("b.gz")).unwrap());
        assert_eq!((e.id, e.datos.juego.as_str(), e.total, e.sha.clone()), (7, "Juego ñ", 60, crate::actualizador::sha256_hex(&b)));
        assert_eq!(encaje(&e.muestra, &textos.iter().map(|t| clave(t)).collect()), 100);
        let (pares, r) = emparejar(&desempaquetar(&b).unwrap(), &textos, &memoria("gh2"));
        assert_eq!((r.puestas, pares[5].1.as_str()), (60, "Hola [name], línea 5."));
        let _ = fs::remove_dir_all(d);
    }

    #[test]
    fn archivo_roto_o_futuro() {
        assert!(desempaquetar(b"no").is_err());
        let f = Archivo { formato: 9, ..Default::default() };
        assert!(desempaquetar(&empaquetar(&f).unwrap()).unwrap_err().contains("más nuevo"));
    }
}
