//! «Abrir un juego»: cualquier archivo que la persona tenga. Se mira lo que hay DENTRO: un disco
//! suelto se abre tal cual; un .zip, .7z o .rar con un juego de PlayStation se descomprime en su carpeta
//! de juegos; lo demás sigue por los caminos que REX ya tenía. No pregunta de dónde salió.
//! Todo por trozos (los discos pesan de 1 a 50 GB). Firmado: CAZU
use crate::play::{aparte, fd, orden, ruta_de, uri_de, Archivo};
use serde_json::{json, Value};
use std::io::{Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering::SeqCst;
use tauri::{AppHandle, Emitter, Manager};

pub(crate) use crate::play_comprimido::*;
/// Las partes de un .rar que se marcaron juntas en «Agregar juego», en orden.
static MARCADAS: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

/// Marcar varios archivos solo sirve si son partes del mismo .rar.
pub(crate) fn marcar(uris: Vec<String>) -> R<()> {
    let con_nombre = uris.into_iter().map(|u| {
        let info = if u.starts_with("content://") { orden(json!({ "que": "info", "uri": u }))? } else { Value::Null };
        Ok((info["nombre"].as_str().unwrap_or(u.rsplit('/').next().unwrap_or("")).to_string(), u))
    }).collect::<R<Vec<_>>>()?;
    *MARCADAS.lock().unwrap_or_else(|e| e.into_inner()) = en_orden(con_nombre)?;
    Ok(())
}
fn en_orden(l: Vec<(String, String)>) -> R<Vec<String>> {
    let mut r = l.into_iter().map(|(n, u)| crate::rar::parte(&n).map(|p| (p, u))).collect::<Option<Vec<_>>>().unwrap_or_default();
    r.sort();
    if r.is_empty() || r.iter().any(|x| x.0 .0 != r[0].0 .0) {
        return Err("Marca un solo juego, o todas las partes de un mismo .rar.".into());
    }
    Ok(r.into_iter().map(|x| x.1).collect())
}

/// Con las demás partes, si están en la carpeta de juegos o se marcaron juntas. `cual` elige el archivo tocado (`ruta`).
pub(crate) fn con_partes(f: std::fs::File, ruta: &str, cual: impl Fn(&str, &str) -> bool) -> R<Abierto> {
    let mut uris = MARCADAS.lock().unwrap_or_else(|e| e.into_inner()).clone();
    if !uris.iter().any(|u| u == ruta) { uris = crate::play::juntos(cual) }
    if uris.len() < 2 { return Ok(f.into()) }
    let mut fs = uris.iter().map(|u| crate::play::abrir_uri(u)).collect::<R<Vec<_>>>()?;
    Ok(Abierto { f: fs.remove(0), partes: fs, clave: None })
}

/* ---------------- la carpeta de juegos (Android) ---------------- */

fn listar(ruta: &str) -> R<Vec<Value>> {
    Ok(orden(json!({ "que": "listar", "para": "juegos", "ruta": ruta }))?.as_array().cloned().unwrap_or_default())
}

struct Carpeta { sub: String }
impl Destino for Carpeta {
    fn crear(&mut self, ruta: &str, faltan: u64, _: u64) -> R<Option<Box<dyn Write + Send>>> {
        let ruta = format!("{}/{ruta}", self.sub);
        let f = fd(json!({ "que": "crear", "para": "juegos", "ruta": ruta, "bytes": faltan })).map_err(mal)?;
        Ok(Some(Box::new(f)))
    }
}

/// ¿Ya se descomprimió antes? Mismos archivos con el mismo tamaño.
fn ya_esta(sub: &str, p: &Plan) -> R<bool> {
    let mut vistas = std::collections::HashMap::<String, Vec<Value>>::new();
    for (_, ruta, t) in &p.archivos {
        let ruta = format!("{sub}/{ruta}");
        let (dir, n) = ruta.rsplit_once('/').unwrap_or(("", ruta.as_str()));
        if !vistas.contains_key(dir) {
            vistas.insert(dir.to_string(), listar(dir)?);
        }
        if !vistas[dir].iter().any(|x| x["nombre"] == n && x["bytes"].as_u64() == Some(*t)) {
            return Ok(false);
        }
    }
    Ok(true)
}

/* ---------------- la carpeta propia de REX ---------------- */

/// (…/Android/data/<app>/files/juegos, bytes libres).
fn propia() -> R<(PathBuf, u64)> {
    let v = orden(json!({ "que": "propia" }))?;
    let base: PathBuf = v["ruta"].as_str().ok_or("No encuentro la carpeta de REX")?.into();
    // Solo la primera vez desde que abrió REX: aún no hay ninguna descompresión en marcha.
    static LIMPIO: std::sync::Once = std::sync::Once::new();
    LIMPIO.call_once(|| limpiar_parciales(&base));
    Ok((base, v["libre"].as_u64().unwrap_or(u64::MAX)))
}

/// Los archivos que REX tiene guardados, para la lista.
pub fn propios() -> Vec<Archivo> {
    let mut r = Vec::new();
    if let Ok((base, _)) = propia() { recorrer(&base, 0, &mut r) }
    r
}

fn recorrer(d: &Path, nivel: u8, r: &mut Vec<Archivo>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let (p, nombre) = (e.path(), e.file_name().to_string_lossy().into_owned());
        if p.is_dir() {
            if nivel < 4 && !nombre.ends_with(PARCIAL) && !nombre.eq_ignore_ascii_case("PS3_GAME") { recorrer(&p, nivel + 1, r) }
        } else {
            r.push(Archivo::nuevo(nombre, uri_de(&p), e.metadata().map_or(0, |m| m.len()), d.to_string_lossy().into_owned()));
        }
    }
}

fn avisar<'a>(app: &'a AppHandle, nombre: &'a str) -> impl FnMut(u64, u64) + 'a {
    let mut ultimo = std::time::Instant::now();
    move |hechos, total| {
        if ultimo.elapsed().as_millis() > 200 {
            ultimo = std::time::Instant::now();
            let _ = app.emit("importar-avance", json!({ "hechos": hechos, "total": total.max(1), "fase": "descomprimiendo", "nombre": nombre }));
        }
    }
}

fn listo(app: &AppHandle) {
    let _ = app.emit("importar-avance", json!({ "hechos": 1, "total": 1, "fase": "listo" }));
}

/// {tipo: "juego", uri, juego}: con lo que la ficha necesita, sin volver a mirar toda la carpeta.
fn juego(archivos: Vec<Archivo>, uri: String) -> Value {
    let juego = crate::play::juegos_de(&archivos).into_iter().find(|j| j.tiene(&uri));
    json!({ "tipo": "juego", "uri": uri, "juego": juego })
}

/// Comprimido ya revisado → a la carpeta de REX. Un juego de PS3 va a la carpeta elegida.
fn instalar(app: &AppHandle, f: &mut Abierto, es: Es, p: &Plan, nombre: &str) -> R<Value> {
    let titulo = nombre_limpio(nombre);
    if p.ps3 {
        puede_escribir()?;
        return a_la_carpeta(app, f, es, p, nombre);
    }
    let (base, libre) = propia()?;
    let r = en_propia(&base, libre, nombre, p, |d| sacar(f, es, p, d, &mut avisar(app, &titulo)));
    listo(app);
    let dir = r?;
    let principal = principal(p).ok_or("No hay juego")?;
    let mut suyos = Vec::new();
    recorrer(&dir, 0, &mut suyos);
    Ok(juego(suyos, uri_de(&dir.join(principal))))
}

/// Un disco suelto cuyo permiso Android no deja guardar: se copia a la carpeta de REX.
fn copiar_suelto(app: &AppHandle, f: &mut std::fs::File, nombre: &str, bytes: u64) -> R<Value> {
    let titulo = nombre_limpio(nombre);
    let archivo = titulo.clone() + &nombre.rsplit_once('.').map_or(String::new(), |x| format!(".{}", x.1));
    let p = Plan { archivos: vec![(0, archivo.clone(), bytes)], ps3: false };
    let (base, libre) = propia()?;
    let mut avisa = avisar(app, &titulo);
    let r = en_propia(&base, libre, nombre, &p, |d| {
        let mut hechos = 0;
        let Some(mut w) = d.crear(&archivo, bytes, bytes)? else { return Ok(()) };
        copiar(f, &mut w, bytes, &mut |n| { hechos += n; avisa(hechos, bytes) })
    });
    listo(app);
    let ruta = r?.join(&archivo);
    let uri = uri_de(&ruta);
    Ok(juego(vec![Archivo::nuevo(archivo, uri.clone(), bytes, String::new())], uri))
}

/// «Borrar juego»: solo lo que está en la carpeta de REX. El .zip original no se toca.
#[tauri::command]
pub async fn play_borrar_juego(uri: String) -> R<()> {
    aparte(move || {
        let (base, _) = propia()?;
        let ruta = ruta_de(&uri).ok_or("Ese juego no está en la carpeta de REX")?;
        let arriba = carpeta_de(&base, &ruta)?;
        let mut todos = Vec::new();
        recorrer(&arriba, 0, &mut todos);
        borrar_en(&base, &ruta, &crate::play::juegos_de(&todos).iter().map(|j| j.rutas()).collect::<Vec<_>>())
    })
    .await
}

/// La carpeta (o el archivo suelto) de primer nivel donde está `ruta`, sin salirse de `base`.
fn carpeta_de(base: &Path, ruta: &Path) -> R<PathBuf> {
    let resto = ruta.strip_prefix(base).map_err(|_| "Ese juego no está en la carpeta de REX")?;
    match resto.components().next() {
        Some(std::path::Component::Normal(x)) if resto.components().all(|c| matches!(c, std::path::Component::Normal(_))) => Ok(base.join(x)),
        _ => Err("Ruta no válida".into()),
    }
}

/// `juegos` = los archivos de cada juego que hay en esa carpeta. Si vienen varios, solo se borra
/// el de `ruta` (un homebrew, con su subcarpeta); si era el único, la carpeta entera.
fn borrar_en(base: &Path, ruta: &Path, juegos: &[Vec<PathBuf>]) -> R<()> {
    let arriba = carpeta_de(base, ruta)?;
    let eboot = |p: &Path| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("EBOOT.PBP"));
    let mio = juegos.iter().find(|j| j.iter().any(|p| p == ruta));
    let solo = !juegos.iter().any(|j| !j.iter().any(|p| p == ruta));
    if !solo {
        match ruta.parent() {
            Some(d) if eboot(ruta) && d != arriba && d.starts_with(&arriba) => std::fs::remove_dir_all(d).map_err(mal)?,
            _ => for p in mio.ok_or("No encuentro ese juego")? {
                if p.starts_with(&arriba) { std::fs::remove_file(p).map_err(mal)? }
            },
        }
        return Ok(());
    }
    if arriba.is_dir() { std::fs::remove_dir_all(arriba) } else { std::fs::remove_file(arriba) }.map_err(mal)
}

/// Descomprime en una subcarpeta nueva (o reutiliza la igual). Si algo falla, borra solo lo creado.
fn a_la_carpeta(app: &AppHandle, f: &mut Abierto, es: Es, p: &Plan, nombre: &str) -> R<Value> {
    let base = nombre_limpio(nombre);
    let hay: Vec<String> = listar("")?.iter().filter_map(|x| x["nombre"].as_str().map(str::to_lowercase)).collect();
    let mut sub = base.clone();
    let mut hecho = false;
    for k in 2..50 {
        if !hay.contains(&sub.to_lowercase()) { break }
        if ya_esta(&sub, p)? { hecho = true; break }
        sub = format!("{base} ({k})");
    }
    if !hecho {
        let mut d = Carpeta { sub: sub.clone() };
        let r = sacar(f, es, p, &mut d, &mut avisar(app, &base));
        listo(app);
        if let Err(e) = r {
            let _ = orden(json!({ "que": "borrar", "para": "juegos", "ruta": sub }));
            return Err(e);
        }
    }
    Ok(json!({ "tipo": "ps3", "carpeta": sub }))
}

/// Puede que la carpeta elegida no exista o solo deje leer (versiones de antes).
fn puede_escribir() -> R<()> {
    if orden(json!({ "que": "escribible", "para": "juegos" }))?.as_bool() == Some(true) { Ok(()) } else { Err("ES_CARPETA".into()) }
}

/// Juegos sueltos abiertos con «Abrir un juego»: su permiso quedó guardado.
pub fn sueltos(app: &AppHandle) -> Vec<Value> {
    app.path().app_data_dir().ok().and_then(|d| std::fs::read(d.join("play_sueltos.json")).ok()).and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn recordar(app: &AppHandle, uri: &str, nombre: &str, bytes: u64) -> R<()> {
    let mut l = sueltos(app);
    l.retain(|x| x["uri"] != uri);
    l.push(json!({ "nombre": nombre, "uri": uri, "bytes": bytes, "carpeta": "suelto" }));
    // Android deja guardar pocos permisos: se quedan los 60 últimos.
    let sobran = l.len().saturating_sub(60);
    l.drain(..sobran);
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?;
    rex_ps1::partidas::escribir(&d.join("play_sueltos.json"), &serde_json::to_vec(&l).map_err(|e| e.to_string())?)
}

/* ---------------- «Abrir con REX» ---------------- */
/// Lo que mandó otra app, hasta que la página lo pida (puede llegar antes de que exista).
static ABRIR_CON: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

/// La primera dirección `content://` que no sea de REX.
fn de_fuera<'a>(urls: impl IntoIterator<Item = &'a str>) -> Option<String> {
    urls.into_iter().find(|u| u.strip_prefix("content://").is_some_and(|r| !r.starts_with("com.cazu.rex.movil"))).map(String::from)
}

#[cfg(target_os = "android")]
pub fn recibir(app: &AppHandle, urls: &[tauri::Url]) {
    let Some(u) = de_fuera(urls.iter().map(|u| u.as_str())) else { return };
    *ABRIR_CON.lock().unwrap() = Some(u);
    let _ = tauri::Emitter::emit(app, "abrir-con", ());
}

/// {uri, nombre, bytes} de lo que mandó otra app, una sola vez; null si no hay nada.
#[tauri::command]
pub async fn abrir_con() -> R<Value> {
    aparte(move || {
        let Some(uri) = ABRIR_CON.lock().unwrap().take() else { return Ok(Value::Null) };
        let info = orden(json!({ "que": "info", "uri": uri })).unwrap_or(Value::Null);
        Ok(json!({ "uri": uri, "nombre": info["nombre"], "bytes": info["bytes"] }))
    })
    .await
}

/// {tipo: "juego", uri} · {tipo: "importar"} · {tipo: "apk"} · {tipo: "ps3", carpeta}.
/// «ES_CARPETA» = primero hay que elegir la carpeta de juegos.
#[tauri::command]
pub async fn play_archivo(app: AppHandle, ruta: String, clave: Option<String>) -> R<Value> {
    aparte(move || {
        CANCELAR.store(false, SeqCst);
        let info = if ruta.starts_with("content://") { orden(json!({ "que": "info", "uri": ruta }))? } else { Value::Null };
        let nombre = info["nombre"].as_str().map(String::from).unwrap_or_else(|| ruta.rsplit('/').next().unwrap_or("Juego").to_string());
        let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        let mut f = crate::juegos::abrir_origen(&app, &ruta)?;
        // Algunos proveedores no dejan saltar dentro del archivo: se copia primero.
        if f.seek(std::io::SeekFrom::End(0)).is_err() || f.rewind().is_err() {
            let t = cache.join("play_copia");
            std::io::copy(&mut f, &mut std::fs::File::create(&t).map_err(mal)?).map_err(mal)?;
            f = std::fs::File::open(&t).map_err(mal)?;
            let _ = std::fs::remove_file(&t);
        }
        let es_rar = crate::rar::parte(&nombre).is_some();
        if es_parte(&nombre) && !es_rar {
            return Err("Es una parte de un comprimido partido. Junta todas y descomprímelo con ZArchiver (gratis); luego abre el juego aquí.".into());
        }
        match mirar(&mut f, &nombre) {
            Es::Disco => {
                let bytes = f.seek(std::io::SeekFrom::End(0)).map_err(mal)?;
                f.rewind().map_err(mal)?;
                if orden(json!({ "que": "fijar", "uri": ruta }))?.as_bool() == Some(true) {
                    recordar(&app, &ruta, &nombre, bytes)?;
                    return Ok(juego(vec![Archivo::nuevo(nombre.clone(), ruta.clone(), bytes, "suelto".into())], ruta.clone()));
                }
                copiar_suelto(&app, &mut f, &nombre, bytes).map(|mut r| { r["entero"] = true.into(); r })
            }
            Es::Cue => Err("Ese .cue no basta: falta su .bin. Pon los dos en tu carpeta de juegos y toca «Buscar juegos».".into()),
            es @ (Es::Zip | Es::SieteZ | Es::Rar) => {
                let mut f = Abierto::from(f).con_clave(clave.clone());
                let mut n = indice(&mut f, es);
                if es == Es::Rar && (es_parte(&nombre) || n.as_ref().is_err_and(|e| e == crate::rar::FALTAN)) {
                    f = con_partes(f.f, &ruta, |_, x| x == nombre)?.con_clave(clave.clone());
                    n = indice(&mut f, es);
                }
                let n = n?;
                let nombre = crate::rar::sin_parte(&nombre);
                let hay = |x: &str| n.iter().any(|e| e.0.eq_ignore_ascii_case(x));
                if hay("AndroidManifest.xml") || (hay("manifest.json") && n.iter().any(|e| e.0.ends_with(".apk"))) || n.iter().any(|e| e.0 == "base.apk") {
                    return Ok(json!({ "tipo": "apk" }));
                }
                match preparar(f, es, &cache.join("play_dentro"))? {
                    Some((mut f, es, p)) => {
                        // Entero = se sacó todo lo que traía: solo así la página dice que ya se puede borrar.
                        let entero = plan(&n).is_some_and(|p| p.archivos.len() == n.iter().filter(|e| !e.0.ends_with('/')).count());
                        instalar(&app, &mut f, es, &p, &nombre).map(|mut r| { r["entero"] = entero.into(); r })
                    }
                    None => Ok(json!({ "tipo": "importar" })),
                }
            }
            Es::Exe => Ok(json!({ "tipo": "importar" })),
            Es::Otro => Err("No reconozco este juego. REX abre .iso, .cso, .chd, .pbp, .bin, .img, .elf, .zip, .7z, .rar, .exe y .apk.".into()),
        }
    })
    .await
}

/// Un «📦» de la carpeta de juegos: se descomprime al lado.
#[tauri::command]
pub async fn play_descomprimir(app: AppHandle, uri: String, nombre: String, clave: Option<String>) -> R<Value> {
    aparte(move || {
        CANCELAR.store(false, SeqCst);
        let cache = app.path().app_cache_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&cache).map_err(|e| e.to_string())?;
        let mut f = fd(json!({ "que": "fd", "uri": uri }))?;
        let es = mirar(&mut f, &nombre);
        let f = if es == Es::Rar { con_partes(f, &uri, |u, _| u == uri)? } else { f.into() }.con_clave(clave);
        let nombre = crate::rar::sin_parte(&nombre);
        let (mut f, es, p) = preparar(f, es, &cache.join("play_dentro"))?.ok_or("Ahí dentro no hay un juego de PlayStation")?;
        instalar(&app, &mut f, es, &p, &nombre)
    })
    .await
}

#[tauri::command]
pub fn play_cancelar() {
    CANCELAR.store(true, SeqCst);
}

/// «Borrar el comprimido para ahorrar espacio» (solo si la persona lo toca). Un .rar partido se va entero.
#[tauri::command]
pub async fn play_borrar_zip(uri: String) -> R<()> {
    aparte(move || {
        let mut todos = crate::play::juntos(|u, _| u == uri);
        if todos.is_empty() { todos.push(uri) }
        todos.iter().try_for_each(|u| orden(json!({ "que": "borrar_uri", "uri": u })).map(|_| ()))
    })
    .await
}

/// «Borrar juego» de la carpeta de la persona o abierto suelto: todos sus archivos (.cue y .bin, discos…).
/// Si Android no deja, el error empieza por `ES_PERMISO` y la página ofrece quitarlo de la lista.
#[tauri::command]
pub async fn play_borrar_archivos(app: AppHandle, uris: Vec<String>) -> R<()> {
    aparte(move || {
        if uris.is_empty() || uris.iter().any(|u| !u.starts_with("content://")) {
            return Err("Ese juego no está en tus carpetas".into());
        }
        for u in &uris {
            match orden(json!({ "que": "borrar_uri", "uri": u })) {
                Ok(v) if v.as_bool() == Some(false) => return Err("ES_PERMISO".into()),
                Ok(_) => {}
                // Ya no estaba: queda borrado igual.
                Err(e) if e.contains("FileNotFound") => {}
                Err(e) if ["SecurityException", "Permission Denial", "UnsupportedOperation"].iter().any(|x| e.contains(x)) => return Err(format!("ES_PERMISO {e}")),
                Err(e) => return Err(e),
            }
        }
        let mut l = sueltos(&app);
        let antes = l.len();
        l.retain(|x| !uris.iter().any(|u| x["uri"] == u.as_str()));
        if l.len() < antes {
            let d = app.path().app_data_dir().map_err(|e| e.to_string())?;
            rex_ps1::partidas::escribir(&d.join("play_sueltos.json"), &serde_json::to_vec(&l).map_err(|e| e.to_string())?)?;
        }
        Ok(())
    })
    .await
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use crate::rar::{CLAVE_MALA, PIDE_CLAVE};

    #[test]
    fn partes_marcadas_juntas() {
        let l = |n: &[&str]| en_orden(n.iter().map(|x| (x.to_string(), format!("u:{x}"))).collect());
        assert_eq!(l(&["A.part2.rar", "a.part10.rar", "A.part1.rar"]).unwrap(), ["u:A.part1.rar", "u:A.part2.rar", "u:a.part10.rar"]);
        assert!(l(&["A.part1.rar", "B.part2.rar"]).is_err() && l(&["A.rar", "b.zip"]).is_err());
    }

    #[test]
    fn con_clave() {
        use zip::unstable::write::FileOptionsExt;
        let d = tmp("clave");
        let datos: &[u8] = &[7u8; 5000];
        let zip_con = |o: zip::write::SimpleFileOptions| {
            let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
            z.start_file("juego.iso", o).unwrap();
            z.write_all(datos).unwrap();
            z.finish().unwrap().into_inner()
        };
        let base = zip::write::SimpleFileOptions::default;
        let siete = |nombres_cifrados: bool| {
            use sevenz_rust2::{encoder_options::AesEncoderOptions, ArchiveEntry, ArchiveWriter, EncoderMethod, Password};
            let mut z = ArchiveWriter::new(std::io::Cursor::new(Vec::new())).unwrap();
            z.set_content_methods(vec![AesEncoderOptions::new(Password::from("mi clave")).into(), EncoderMethod::LZMA2.into()]);
            z.set_encrypt_header(nombres_cifrados);
            z.push_archive_entry(ArchiveEntry::new_file("juego.iso"), Some(datos)).unwrap();
            z.finish().unwrap().into_inner()
        };
        let casos = [
            ("zipcrypto", zip_con(base().with_deprecated_encryption(b"mi clave")), false),
            ("aes", zip_con(base().with_aes_encryption(zip::AesMode::Aes256, "mi clave")), false),
            ("7z", siete(false), false),
            ("7z nombres", siete(true), true),
        ];
        for (nombre, bytes, sin_nombres) in casos {
            std::fs::write(d.join("a"), bytes).unwrap();
            let probar = |clave: Option<&str>| -> R<()> {
                let mut f = std::fs::File::open(d.join("a")).unwrap();
                let es = mirar(&mut f, "");
                let a = Abierto::from(f).con_clave(clave.map(String::from));
                let (mut a, es, p) = preparar(a, es, &d.join("t"))?.ok_or("sin juego")?;
                sacar(&mut a, es, &p, &mut Dir { d: d.join("sal"), libre: u64::MAX, hechos: 0 }, &mut |_, _| {})?;
                assert_eq!(std::fs::read(d.join("sal/juego.iso")).unwrap(), datos);
                Ok(())
            };
            assert_eq!(probar(None).unwrap_err(), PIDE_CLAVE, "{nombre}");
            assert_eq!(probar(Some("otra")).unwrap_err(), CLAVE_MALA, "{nombre}");
            probar(Some("mi clave")).unwrap_or_else(|e| panic!("{nombre}: {e}"));
            // En la lista sale aunque no se puedan leer los nombres; «Agregar juego» no lo da por hecho.
            let mut f = std::fs::File::open(d.join("a")).unwrap();
            assert!(es_play_partido(f.try_clone().unwrap(), vec![]), "{nombre}");
            assert_eq!(es_play(&mut f, &[], None), !sin_nombres, "{nombre}");
            assert!(es_play(&mut f, &[], Some("mi clave")), "{nombre}");
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn solo_lo_de_otra_app() {
        assert_eq!(de_fuera(["file:///x", "content://com.cazu.rex.movil.fileprovider/a", "content://descargas/1"]).as_deref(), Some("content://descargas/1"));
        assert_eq!(de_fuera(["https://x"]), None);
    }

    struct Dir { d: PathBuf, libre: u64, hechos: usize }
    impl Destino for Dir {
        fn crear(&mut self, ruta: &str, faltan: u64, _: u64) -> R<Option<Box<dyn Write + Send>>> {
            if faltan > self.libre { return Err(mal("No space left")) }
            let p = self.d.join(ruta);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            self.hechos += 1;
            Ok(Some(Box::new(std::fs::File::create(p).unwrap())))
        }
    }

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("rex_abrir_{n}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn zip_de(archivos: &[(&str, &[u8])]) -> Vec<u8> {
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (n, d) in archivos {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(d).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    fn abrir(d: &std::path::Path, datos: &[u8], libre: u64) -> R<Option<(Vec<String>, bool)>> {
        std::fs::write(d.join("a"), datos).unwrap();
        let mut f = std::fs::File::open(d.join("a")).unwrap();
        let es = mirar(&mut f, "");
        let Some((mut f, es, p)) = preparar(f.into(), es, &d.join("t"))? else { return Ok(None) };
        let mut o = Dir { d: d.join("sal"), libre, hechos: 0 };
        sacar(&mut f, es, &p, &mut o, &mut |_, _| {})?;
        let mut r: Vec<String> = p.archivos.iter().map(|a| a.1.clone()).collect();
        r.sort();
        for a in &p.archivos { assert_eq!(std::fs::metadata(d.join("sal").join(&a.1)).unwrap().len(), a.2) }
        Ok(Some((r, p.ps3)))
    }

    #[test]
    fn que_saca_de_cada_comprimido() {
        let d = tmp("zip");
        let casos: [(&[(&str, &[u8])], Option<(&[&str], bool)>); 6] = [
            (&[("FIFA/juego.iso", b"1234"), ("FIFA/leeme.txt", b"x")], Some((&["juego.iso"], false))),
            (&[("a/j.cue", b"FILE"), ("a/j (1).bin", b"11"), ("a/j (2).bin", b"22")], Some((&["j (1).bin", "j (2).bin", "j.cue"], false))),
            (&[("X/PS3_GAME/PARAM.SFO", b"p"), ("X/PS3_GAME/USRDIR/EBOOT.BIN", b"e")], Some((&["PS3_GAME/PARAM.SFO", "PS3_GAME/USRDIR/EBOOT.BIN"], true))),
            (&[("J/www/index.html", b"h"), ("J/Game.exe", b"MZ"), ("J/snapshot_blob.bin", b"s")], None),
            (&[("../malo.iso", b"no"), ("bien.iso", b"si")], Some((&["bien.iso"], false))),
            (&[("leeme.txt", b"x")], None),
        ];
        for (dentro, espera) in casos {
            let r = abrir(&d, &zip_de(dentro), u64::MAX).unwrap();
            assert_eq!(r.as_ref().map(|x| (x.0.iter().map(String::as_str).collect::<Vec<_>>(), x.1)), espera.map(|x| (x.0.to_vec(), x.1)), "{:?}", dentro[0].0);
        }
        // Un zip dentro de un zip.
        let dentro = zip_de(&[("j.cso", b"CISO")]);
        assert_eq!(abrir(&d, &zip_de(&[("p/dentro.zip", &dentro)]), u64::MAX).unwrap().unwrap().0, ["j.cso"]);
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Un .rar 4 sin comprimir (los comprimidos de verdad se prueban en rar.rs).
    fn rar_de(archivos: &[(&str, &[u8])]) -> Vec<u8> {
        let crc = |b: &[u8]| { let mut c = flate2::Crc::new(); c.update(b); c.sum() };
        let bloque = |b: Vec<u8>| [&(crc(&b) as u16).to_le_bytes()[..], &b].concat();
        let mut r = b"Rar!\x1a\x07\0".to_vec();
        r.extend(bloque([&[0x73u8, 0, 0, 13, 0][..], &[0; 6]].concat()));
        for (n, d) in archivos {
            let t = (d.len() as u32).to_le_bytes();
            r.extend(bloque([&[0x74u8, 0, 0x80][..], &(32 + n.len() as u16).to_le_bytes(), &t, &t, &[2], &crc(d).to_le_bytes(), &[0, 0, 0x21, 0x50, 20, 0x30], &(n.len() as u16).to_le_bytes(), &[0x20, 0, 0, 0], n.as_bytes()].concat()));
            r.extend_from_slice(d);
        }
        r.extend(bloque(vec![0x7b, 0, 0x40, 7, 0]));
        r
    }

    #[test]
    fn rar_igual_que_zip() {
        let d = tmp("rar");
        let iso = vec![7u8; 3 << 20];
        let r = rar_de(&[("Juego/uno.iso", &iso), ("Juego/nota.txt", b"x"), ("../malo.iso", b"no")]);
        assert_eq!(abrir(&d, &r, u64::MAX).unwrap().unwrap().0, ["uno.iso"]);
        assert!(std::fs::read(d.join("sal/uno.iso")).unwrap() == iso);
        assert!(abrir(&d, &r, 100).unwrap_err().contains("espacio"));
        // Uno dentro de otro, y uno que no es de PlayStation.
        assert_eq!(abrir(&d, &zip_de(&[("p/x.rar", &r)]), u64::MAX).unwrap().unwrap().0, ["uno.iso"]);
        assert_eq!(abrir(&d, &rar_de(&[("leeme.txt", b"x")]), u64::MAX).unwrap(), None);
        // Descarga cortada.
        assert!(abrir(&d, &r[..2 << 20], u64::MAX).unwrap_err().contains("dañado"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn siete_z_sin_espacio_y_cancelar() {
        let d = tmp("7z");
        std::fs::create_dir_all(d.join("o/Juego")).unwrap();
        std::fs::write(d.join("o/Juego/uno.iso"), vec![7u8; 3 << 20]).unwrap();
        std::fs::write(d.join("o/Juego/nota.txt"), b"x").unwrap();
        sevenz_rust2::compress_to_path(d.join("o"), d.join("j.7z")).unwrap();
        let j = std::fs::read(d.join("j.7z")).unwrap();
        assert_eq!(abrir(&d, &j, u64::MAX).unwrap().unwrap().0, ["uno.iso"]);
        assert!(abrir(&d, &j, 100).unwrap_err().contains("espacio"));
        CANCELAR.store(true, SeqCst);
        assert_eq!(copiar(&mut &b"abc"[..], &mut Vec::new(), 9, &mut |_| {}).unwrap_err(), CANCELADO);
        CANCELAR.store(false, SeqCst);
        assert!(copiar(&mut &b"abc"[..], &mut Vec::new(), 2, &mut |_| {}).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn carpeta_propia_entera_o_nada_y_borrar() {
        let d = tmp("propia");
        let p = Plan { archivos: vec![(0, "j.iso".into(), 3)], ps3: false };
        let poner = |o: &mut dyn Destino| { o.crear("j.iso", 3, 3)?.unwrap().write_all(b"abc").map_err(mal) };
        assert!(en_propia(&d, u64::MAX, "FIFA.zip", &p, |_| Err(CANCELADO.into())).is_err());
        assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0);
        let dir = en_propia(&d, u64::MAX, "FIFA.zip", &p, poner).unwrap();
        // La segunda vez no se vuelve a sacar.
        assert_eq!(en_propia(&d, 0, "FIFA.zip", &p, |_| panic!()).unwrap(), dir);
        assert!(en_propia(&d, 0, "otro.zip", &p, poner).unwrap_err().contains("Faltan 101 MB"));
        assert_eq!(falta_espacio(1 << 30, 100), None);
        assert!(falta_espacio(0, 2 << 30).unwrap().starts_with("Faltan 2,1 GB"));
        assert!(borrar_en(&d, &d, &[]).is_err());
        assert!(borrar_en(&d, &d.join("../x"), &[]).is_err());
        // Dos juegos del mismo .zip: borrar uno deja el otro.
        std::fs::write(dir.join("otro.iso"), b"x").unwrap();
        borrar_en(&d, &dir.join("otro.iso"), &[vec![dir.join("j.iso")], vec![dir.join("otro.iso")]]).unwrap();
        assert!(dir.join("j.iso").exists() && !dir.join("otro.iso").exists());
        borrar_en(&d, &dir.join("j.iso"), &[vec![dir.join("j.iso")]]).unwrap();
        assert!(!dir.exists() && d.exists());
        let raro = d.join("FIFA #1 100% ?.iso");
        assert_eq!(ruta_de(&uri_de(&raro)), Some(raro));
        let _ = std::fs::remove_dir_all(&d);
    }

    /// Velocidad: `cargo test --release --lib velocidad -- --ignored --nocapture` con REX_BENCH=<carpeta con z.zip y s.7z>.
    #[test]
    #[ignore]
    fn velocidad() {
        let d = PathBuf::from(std::env::var("REX_BENCH").unwrap());
        for n in ["z.zip", "s.7z"] {
            let mut f = std::fs::File::open(d.join(n)).unwrap();
            let es = mirar(&mut f, n);
            let mut f = Abierto::from(f);
            let p = plan(&indice(&mut f, es).unwrap()).unwrap();
            let t = std::time::Instant::now();
            let dir = en_propia(&d.join("sal"), u64::MAX, n, &p, |o| sacar(&mut f, es, &p, o, &mut |_, _| {})).unwrap();
            println!("{n}: {:.0} MB/s", p.total() as f64 / 1e6 / t.elapsed().as_secs_f64());
            std::fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn hilos_principal_partes_y_restos() {
        // 2: con diccionario grande o poca RAM, un solo hilo.
        assert_eq!((diccionario(24), diccionario(28)), (16 << 20, 64 << 20));
        assert_eq!(hilos(64 << 20, 8 << 30, 8), 1);
        assert_eq!(hilos(16 << 20, 8 << 30, 8), 2);
        assert_eq!(hilos(4 << 20, 8 << 30, 8), 4);
        assert_eq!(hilos(4 << 20, 1 << 30, 8), 1);
        // 9: un homebrew con un archivo más pesado que su EBOOT.PBP.
        let p = Plan { archivos: vec![(0, "datos.pak".into(), 900), (1, "EBOOT.PBP".into(), 5)], ps3: false };
        assert_eq!(principal(&p), Some("EBOOT.PBP"));
        assert!(es_parte("juego.7z.001") && es_parte("juego.z01") && es_parte("juego.part1.rar") && !es_parte("juego.7z"));
        let d = tmp("restos");
        std::fs::create_dir_all(d.join("a.parcial")).unwrap();
        std::fs::create_dir_all(d.join("b")).unwrap();
        limpiar_parciales(&d);
        assert!(!d.join("a.parcial").exists() && d.join("b").exists());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn mira_el_contenido() {
        let ver = |d: &[u8], n: &str| mirar(&mut std::io::Cursor::new(d.to_vec()), n);
        assert_eq!(ver(b"PK\x03\x04..", "x.iso"), Es::Zip);
        assert_eq!(ver(b"CISO....", "x"), Es::Disco);
        assert_eq!(ver(b"MZ..", "x.zip"), Es::Exe);
        assert_eq!(ver(b"FILE \"a.bin\" BINARY", "a.cue"), Es::Cue);
        assert_eq!(ver(b"hola", "x.iso"), Es::Otro);
        assert_eq!(ver(&crate::play_disco::pruebas::disco(&[("SYSTEM.CNF", b"BOOT = cdrom:\\A.1")]), "raro"), Es::Disco);
    }
}
