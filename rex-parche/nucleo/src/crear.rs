//! Hacer un parche a partir del original y el traducido.
use crate::delta::{self, Indice};
use crate::{contenedor, disco, fallo, huella, segura, Archivo, Datos, Ficha, Huella, Plugin, Wolf, R};
use memmap2::Mmap;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Un archivo de la traducción.
pub struct Cambio {
    /// Su sitio en el juego, con «/».
    pub ruta: String,
    /// El archivo ya traducido.
    pub nuevo: PathBuf,
    /// El original que reemplaza (None = lo añade la traducción).
    pub original: Option<PathBuf>,
    /// Para archivos añadidos que en realidad salen de otro del juego (p. ej. de app.asar).
    pub base: Option<(String, PathBuf)>,
}

#[derive(Default)]
pub struct Receta {
    pub datos: Datos,
    pub cambios: Vec<Cambio>,
    pub anclas: Vec<(String, PathBuf)>,
    pub restos: Vec<String>,
    pub parcial: bool,
    pub plugin: Option<Plugin>,
    /// Paquetes originales, carpetas que salen de ellos y el UberWolfCli.exe.
    pub wolf: Option<(Vec<(String, PathBuf)>, Vec<String>, PathBuf)>,
    /// Paquete original que REX abrió (ver empaquetado.rs).
    pub paquete: Option<(String, PathBuf)>,
}

fn mapa(p: &Path) -> R<Option<Mmap>> {
    let n = p.display().to_string();
    let f = File::open(p).map_err(disco(&n))?;
    if f.metadata().map_err(disco(&n))?.len() == 0 { return Ok(None); }
    // SAFETY: solo lectura; REX no deja crear el parche mientras se está traduciendo.
    unsafe { Mmap::map(&f) }.map(Some).map_err(disco(&n))
}

/// Crea el parche. `generico`: el programa que va delante (None = .rexparche). Devuelve la ficha y su tamaño.
pub fn crear(r: Receta, generico: Option<&Path>, salida: &Path, avance: &dyn Fn(usize, usize)) -> R<(Ficha, u64)> {
    let mut nombre = salida.as_os_str().to_owned();
    nombre.push(".trozos");
    let trozos = PathBuf::from(nombre);
    let hecho = (|| {
        let nt = trozos.display().to_string();
        let mut s = std::io::BufWriter::new(File::create(&trozos).map_err(disco(&nt))?);
        let (mut archivos, mut desde) = (Vec::new(), 0u64);
        // Un mismo original puede servir a miles de archivos (app.asar): se lee una vez.
        let mut bases: HashMap<PathBuf, (Huella, Option<Mmap>)> = HashMap::new();
        for c in &r.cambios {
            if let Some((_, p)) = c.base.as_ref().filter(|(_, p)| !bases.contains_key(p)) {
                bases.insert(p.clone(), (huella(p).map_err(disco(&p.display().to_string()))?, mapa(p)?));
            }
        }
        let indices: HashMap<&PathBuf, Indice> = bases.iter().map(|(p, (_, m))| (p, Indice::nuevo(m.as_deref().unwrap_or(&[])))).collect();
        let total = r.cambios.len();
        for (i, c) in r.cambios.iter().enumerate() {
            avance(i, total);
            if !segura(&c.ruta) { return fallo("ruta", &c.ruta); }
            let nuevo = mapa(&c.nuevo)?;
            let nuevo = nuevo.as_deref().unwrap_or(&[]);
            let despues = huella(&c.nuevo).map_err(disco(&c.ruta))?;
            let antes = c.original.as_ref().map(|p| huella(p).map_err(disco(&c.ruta))).transpose()?;
            if antes.as_ref() == Some(&despues) { continue; }
            let base = c.base.as_ref().map(|(ruta, p)| (ruta.clone(), bases[p].0.clone()));
            let largo = match (&c.base, &c.original) {
                (Some((_, p)), _) => delta::crear(&indices[p], nuevo, &mut s),
                (None, Some(o)) => { let m = mapa(o)?; delta::crear(&Indice::nuevo(m.as_deref().unwrap_or(&[])), nuevo, &mut s) }
                _ => delta::crear(&Indice::nuevo(&[]), nuevo, &mut s),
            }.map_err(disco(&nt))?;
            archivos.push(Archivo { ruta: c.ruta.clone(), antes, despues, base, desde, largo });
            desde += largo;
        }
        if archivos.is_empty() { return fallo("vacio", ""); }
        let wolf = r.wolf.as_ref().map(|(paquetes, creadas, exe)| -> R<Wolf> {
            let b = fs::read(exe).map_err(disco("UberWolfCli.exe"))?;
            s.write_all(&b).map_err(disco(&nt))?;
            let paquetes = paquetes.iter().map(|(n, p)| Ok((n.clone(), huella(p).map_err(disco(n))?))).collect::<R<_>>()?;
            Ok(Wolf { paquetes, creadas: creadas.clone(), desde, largo: b.len() as u64 })
        }).transpose()?;
        s.into_inner().map_err(|e| disco(&nt)(e.into_error()))?;
        let anclas = r.anclas.iter().map(|(n, p)| Ok((n.clone(), huella(p).map_err(disco(n))?))).collect::<R<_>>()?;
        let paquete = r.paquete.as_ref().map(|(n, p)| Ok((n.clone(), huella(p).map_err(disco(n))?))).transpose()?;
        let ficha = Ficha { formato: contenedor::FORMATO, datos: r.datos.clone(), archivos, anclas, restos: r.restos.clone(), parcial: r.parcial, plugin: r.plugin.clone(), wolf, paquete };
        ficha.revisar()?;
        contenedor::escribir(salida, generico, &ficha, &trozos)?;
        avance(total, total);
        Ok(ficha)
    })();
    let _ = fs::remove_file(&trozos);
    let ficha = hecho?;
    // Se vuelve a leer entero: nunca se entrega un parche que no abre.
    contenedor::abrir(salida)?;
    Ok((ficha, fs::metadata(salida).map(|m| m.len()).unwrap_or(0)))
}

/// Partidas, registros y copias: no son parte de una traducción.
fn se_ignora(n: &str) -> bool {
    let n = n.to_lowercase();
    matches!(n.as_str(), "save" | "saves" | "savedata" | "savegames" | "userdata" | "cache" | "logs" | ".git" | "rex_original" | "rex_parche" | "rex_empacado" | "thumbs.db" | "desktop.ini" | "imgui.ini")
        || n.ends_with("_original_rex")
        || [".log", ".bak", ".tmp", ".rextmp", ".rpgsave", ".rmmzsave", ".rvdata2.sav", ".sav", ".save", ".lsd", ".rexparche"].iter().any(|e| n.ends_with(e))
}

fn todos(base: &Path) -> R<Vec<String>> {
    let (mut v, mut pila) = (Vec::new(), vec![(base.to_path_buf(), String::new())]);
    while let Some((d, rel)) = pila.pop() {
        for e in fs::read_dir(&d).map_err(disco(&d.display().to_string()))?.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let Ok(t) = e.file_type() else { continue };
            if se_ignora(&n) || t.is_symlink() { continue; }
            let r = if rel.is_empty() { n } else { format!("{rel}/{n}") };
            if t.is_dir() { pila.push((e.path(), r)); } else { v.push(r); }
        }
    }
    v.sort();
    Ok(v)
}

/// Cualquier traducción, aunque no la hiciera REX: compara el juego original con el traducido.
pub fn entre_carpetas(original: &Path, traducido: &Path) -> R<Vec<Cambio>> {
    let antes: HashMap<String, String> = todos(original)?.into_iter().map(|r| (r.to_lowercase(), r)).collect();
    let mut v = Vec::new();
    for r in todos(traducido)? {
        let nuevo = traducido.join(&r);
        match antes.get(&r.to_lowercase()) {
            Some(o) => {
                let p = original.join(o);
                let igual = fs::metadata(&p).ok().map(|m| m.len()) == fs::metadata(&nuevo).ok().map(|m| m.len())
                    && huella(&p).map_err(disco(o))? == huella(&nuevo).map_err(disco(&r))?;
                if !igual { v.push(Cambio { ruta: o.clone(), nuevo, original: Some(p), base: None }); }
            }
            None => v.push(Cambio { ruta: r, nuevo, original: None, base: None }),
        }
    }
    if v.is_empty() { return fallo("vacio", ""); }
    Ok(v)
}

/// Los .exe del juego, para reconocerlo en el PC de otra persona.
pub fn anclas(juego: &Path, propios: &HashSet<String>) -> Vec<(String, PathBuf)> {
    let mut v: Vec<(String, PathBuf)> = fs::read_dir(juego).into_iter().flatten().flatten().filter_map(|e| {
        let n = e.file_name().to_string_lossy().into_owned();
        let b = n.to_lowercase();
        let otro = ["unins", "crash", "setup", "config", "redist", "launcher", "uberwolf", "parche", "patch"].iter().any(|x| b.contains(x));
        (b.ends_with(".exe") && !otro && !propios.contains(&n) && segura(&n)).then(|| (n, e.path()))
    }).collect();
    v.sort();
    v.truncate(3);
    v
}
