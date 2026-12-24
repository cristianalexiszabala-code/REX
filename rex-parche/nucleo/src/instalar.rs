//! Poner y quitar un parche. Reglas:
//! 1. Primero se comprueba y se prepara TODO en REX_parche/nuevo; el juego no se toca hasta que está listo.
//! 2. Los originales no se borran: pasan a REX_parche/original.
//! 3. Lo que se va a hacer se anota antes: si se va la luz a mitad, al abrir otra vez se deja como estaba.
use crate::contenedor::Parche;
use crate::{coincide, delta, disco, empaquetado, fallo, huella, plugin, sitio, Datos, Fallo, Ficha, Huella, Plugin, CARPETA, R};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{BufWriter, Read, Write};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug)]
struct Puesto { ruta: String, antes: bool, despues: Huella }

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Instalado {
    /// false = se quedó a mitad (hay que volver atrás).
    pub completo: bool,
    pub datos: Datos,
    puestos: Vec<Puesto>,
    carpetas: Vec<String>,
    restos: Vec<String>,
    plugin: Option<Plugin>,
    /// Paquetes de Wolf apartados y carpetas que salieron de ellos.
    apartados: Vec<String>,
    creadas: Vec<String>,
    /// El parche abrió el paquete del juego: al quitarlo se cierra otra vez.
    empacado: bool,
}

#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    /// Encaja: se puede aplicar.
    Listo,
    /// Ya hay un parche puesto (se puede cambiar por este o quitar).
    Puesto,
    /// Otra versión del juego, pero una parte encaja y se puede poner sola.
    Parcial,
    OtraVersion,
    /// El juego ya fue traducido con REX en este PC: primero hay que deshacer eso.
    TraducidoRex,
    NoEs,
}

#[derive(Serialize, Clone, Debug)]
pub struct Revision {
    pub carpeta: String,
    pub estado: Estado,
    pub encajan: usize,
    pub total: usize,
    /// El .exe del juego no es el mismo, pero este parche no depende de eso.
    pub exe_distinto: bool,
    /// Qué parche está puesto ahora.
    pub puesto: Option<Datos>,
}

fn dir(j: &Path) -> PathBuf { j.join(CARPETA) }

pub fn instalado(juego: &Path) -> Option<Instalado> {
    serde_json::from_slice(&fs::read(dir(juego).join("instalado.json")).ok()?).ok()
}
fn anotar(juego: &Path, i: &Instalado) -> R<()> {
    let (p, tmp) = (dir(juego).join("instalado.json"), dir(juego).join("instalado.json.tmp"));
    let n = p.display().to_string();
    let hacer = || -> std::io::Result<()> {
        let mut f = File::create(&tmp)?;
        f.write_all(&serde_json::to_vec(i)?)?;
        f.sync_all()?;
        fs::rename(&tmp, &p)
    };
    hacer().map_err(disco(&n))
}

/// Mueve sin copiar; entre discos distintos (carpetas enlazadas) copia y borra.
fn mover(de: &Path, a: &Path) -> std::io::Result<()> {
    if let Some(p) = a.parent() { fs::create_dir_all(p)?; }
    match fs::rename(de, a) {
        Err(e) if e.raw_os_error() == Some(if cfg!(windows) { 17 } else { 18 }) => fs::copy(de, a).and_then(|_| fs::remove_file(de)),
        r => r,
    }
}

/// El archivo del juego SIN el parche que hubiera puesto.
fn original_de(juego: &Path, ins: Option<&Instalado>, ruta: &str) -> R<Option<PathBuf>> {
    let p = sitio(juego, ruta)?;
    if let Some(x) = ins.and_then(|i| i.puestos.iter().find(|x| x.ruta.eq_ignore_ascii_case(ruta))) {
        if coincide(&p, &x.despues) {
            let o = dir(juego).join("original").join(&x.ruta);
            return Ok((x.antes && o.is_file()).then_some(o));
        }
    }
    Ok(p.is_file().then_some(p))
}

/// Guarda qué originales coinciden, para no leer dos veces el mismo archivo grande.
#[derive(Default)]
struct Vistos(HashMap<String, bool>);
impl Vistos {
    fn encaja(&mut self, juego: &Path, ins: Option<&Instalado>, ruta: &str, h: &Huella) -> R<bool> {
        if let Some(b) = self.0.get(ruta) { return Ok(*b); }
        let b = original_de(juego, ins, ruta)?.is_some_and(|p| coincide(&p, h));
        self.0.insert(ruta.into(), b);
        Ok(b)
    }
}

fn wolf_empacado(juego: &Path, f: &Ficha) -> bool {
    f.wolf.as_ref().is_some_and(|w| w.paquetes.iter().any(|(r, _)| sitio(juego, r).is_ok_and(|p| p.is_file())))
}

/// El juego sigue dentro de su paquete.
fn en_paquete(juego: &Path, f: &Ficha) -> Option<bool> {
    let (r, h) = f.paquete.as_ref()?;
    let p = sitio(juego, r).ok().filter(|p| p.is_file())?;
    // Con todo en un solo .exe, el .exe ya abierto se llama igual: si ya no lleva nada dentro, está abierto.
    empaquetado::buscar(juego).filter(|q| q.archivo == p).map(|_| coincide(&p, h))
}

/// ¿Está este juego en la carpeta? No cambia nada.
pub fn comprobar(f: &Ficha, juego: &Path, avance: &dyn Fn(usize, usize)) -> R<Revision> {
    if !juego.is_dir() { return fallo("carpeta", juego.display()); }
    let ins = instalado(juego);
    let mut rev = Revision { carpeta: juego.to_string_lossy().into_owned(), estado: Estado::NoEs, encajan: 0, total: f.archivos.len(), exe_distinto: false, puesto: ins.as_ref().map(|i| i.datos.clone()) };
    let hay = |r: &str| original_de(juego, ins.as_ref(), r).ok().flatten();
    let ancla = f.anclas.iter().filter_map(|(r, h)| hay(r).map(|p| (p, h))).next();
    rev.exe_distinto = ancla.as_ref().is_some_and(|(p, h)| !coincide(p, h));
    let mut alguno = ancla.is_some();
    if let Some(bien) = en_paquete(juego, f) {
        rev.encajan = if bien { rev.total } else { 0 };
        rev.exe_distinto = !bien;
        alguno = true;
    } else if wolf_empacado(juego, f) {
        let w = f.wolf.as_ref().unwrap();
        let bien = w.paquetes.iter().all(|(r, h)| sitio(juego, r).is_ok_and(|p| coincide(&p, h)));
        rev.encajan = if bien { rev.total } else { 0 };
        alguno = true;
    } else {
        let mut v = Vistos::default();
        for (i, a) in f.archivos.iter().enumerate() {
            avance(i, rev.total);
            match a.fuente() {
                Some((r, h)) => {
                    alguno |= hay(r).is_some();
                    if v.encaja(juego, ins.as_ref(), r, h)? { rev.encajan += 1; }
                }
                // Kirikiri carga patch.xp3, patch2.xp3…: si ya hay otro con ese nombre es del juego, no se pisa.
                None if a.ruta.to_lowercase().ends_with(".xp3") && hay(&a.ruta).is_some_and(|p| !coincide(&p, &a.despues)) => {}
                None => rev.encajan += 1,
            }
        }
        avance(rev.total, rev.total);
    }
    let con_fuente = f.archivos.iter().filter(|a| a.antes.is_some() || a.base.is_some()).count();
    let encajan_reales = rev.encajan.saturating_sub(rev.total - con_fuente);
    rev.estado = if !alguno { Estado::NoEs }
        else if ins.is_some() && rev.encajan == rev.total { Estado::Puesto }
        else if rev.encajan == rev.total { Estado::Listo }
        else if traducido_rex(juego) { Estado::TraducidoRex }
        else if ins.is_some() { Estado::Puesto }
        else if f.parcial && encajan_reales > 0 { Estado::Parcial }
        else { Estado::OtraVersion };
    Ok(rev)
}

/// Copias que deja REX al traducir directamente.
fn traducido_rex(juego: &Path) -> bool {
    juego.join("REX_original").is_dir() || juego.join("data_original_REX").is_dir() || juego.join("www").join("data_original_REX").is_dir()
}

/// La gente elige la carpeta de al lado: prueba esa, las de dentro y las de arriba, y se queda con la que encaja.
pub fn buscar(f: &Ficha, elegida: &Path) -> PathBuf {
    let puntos = |c: &Path| -> usize {
        let hay = |r: &str| sitio(c, r).is_ok_and(|p| p.is_file());
        f.anclas.iter().filter(|a| hay(&a.0)).count() * 2
            + f.archivos.iter().filter_map(|a| a.fuente()).take(40).filter(|(r, _)| hay(r)).count()
            + f.wolf.iter().flat_map(|w| &w.paquetes).filter(|p| hay(&p.0)).count()
            + f.paquete.iter().filter(|p| hay(&p.0)).count()
    };
    let mut v = vec![elegida.to_path_buf()];
    let dentro = |d: &Path| -> Vec<PathBuf> { fs::read_dir(d).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir()) && !e.file_name().eq_ignore_ascii_case(CARPETA)).map(|e| e.path()).take(200).collect() };
    let hijas = dentro(elegida);
    v.extend(hijas.iter().flat_map(|h| dentro(h)).take(400).collect::<Vec<_>>().into_iter().rev());
    v.extend(hijas);
    v.extend(elegida.ancestors().skip(1).take(2).map(Path::to_path_buf));
    // En empate gana la primera (la que eligió).
    let mejor = v.iter().map(|c| (puntos(c), c)).fold((0, elegida), |m, (n, c)| if n > m.0 { (n, c) } else { m });
    mejor.1.to_path_buf()
}

fn quitar_vacias(juego: &Path, carpetas: &[String]) {
    let mut c: Vec<&String> = carpetas.iter().collect();
    c.sort_by_key(|x| std::cmp::Reverse(x.len()));
    for r in c { if let Ok(p) = sitio(juego, r) { let _ = fs::remove_dir(p); } }
}

/// Deja el juego como estaba. Devuelve los archivos que no tocó porque el juego los cambió después.
fn volver(juego: &Path, i: &Instalado) -> R<Vec<String>> {
    let mut dejados = Vec::new();
    for x in i.puestos.iter().rev() {
        let (p, o) = (sitio(juego, &x.ruta)?, dir(juego).join("original").join(&x.ruta));
        let nuestro = coincide(&p, &x.despues);
        if !x.antes {
            // Lo añadió el parche: fuera, aunque el juego escribiera en él (XUnity suma textos al suyo).
            // A mitad de instalación solo se borra si de verdad es el nuestro.
            if p.is_file() && (i.completo || nuestro) { fs::remove_file(&p).map_err(disco(&x.ruta))?; }
        } else if !o.is_file() {
            // No llegó a apartarse: el que hay es el original.
        } else if nuestro || !p.exists() || !i.completo {
            if p.is_file() { fs::remove_file(&p).map_err(disco(&x.ruta))?; }
            mover(&o, &p).map_err(disco(&x.ruta))?;
        } else {
            // Una actualización o un mod lo cambió después: devolver el viejo lo rompería.
            if let Some(pl) = i.plugin.as_ref().filter(|pl| pl.ruta == x.ruta) {
                if let Some(t) = fs::read_to_string(&p).ok().and_then(|t| plugin::quitar(&t, pl)) { fs::write(&p, t).map_err(disco(&x.ruta))?; }
            }
            dejados.push(x.ruta.clone());
        }
    }
    for r in &i.restos {
        let p = sitio(juego, r.trim_end_matches('/'))?;
        let q = if r.ends_with('/') && p.is_dir() { fs::remove_dir_all(&p) } else if p.is_file() { fs::remove_file(&p) } else { Ok(()) };
        q.map_err(disco(r))?;
    }
    if !i.apartados.is_empty() || !i.creadas.is_empty() {
        for c in &i.creadas { let p = sitio(juego, c)?; if p.is_dir() { fs::remove_dir_all(&p).map_err(disco(c))?; } }
        for a in &i.apartados {
            let o = dir(juego).join("original").join(a);
            if o.is_file() { mover(&o, &sitio(juego, a)?).map_err(disco(a))?; }
        }
    }
    if i.empacado { empaquetado::cerrar(juego).map_err(|e| Fallo { clave: "disco", dato: e })?; }
    quitar_vacias(juego, &i.carpetas);
    let _ = fs::remove_dir_all(dir(juego));
    Ok(dejados)
}

/// Quita el parche.
pub fn quitar(juego: &Path) -> R<Vec<String>> {
    match instalado(juego) {
        Some(i) => volver(juego, &i),
        None => fallo("sin_parche", ""),
    }
}

/// Si la última vez se quedó a mitad (corte de luz), lo deshace. true = había algo.
pub fn recuperar(juego: &Path) -> R<bool> {
    match instalado(juego) {
        Some(i) if !i.completo => volver(juego, &i).map(|_| true),
        None if dir(juego).join("nuevo").is_dir() => { let _ = fs::remove_dir_all(dir(juego)); Ok(true) }
        _ => Ok(false),
    }
}

/// Desempaca Wolf RPG con el UberWolfCli del parche (solo si es exactamente el conocido).
fn wolf_abrir(p: &Parche, juego: &Path, i: &mut Instalado, correr: &dyn Fn(&Path, &Path) -> R<()>, sha: &str) -> R<()> {
    let w = p.ficha.wolf.as_ref().unwrap();
    for (r, h) in &w.paquetes { if !coincide(&sitio(juego, r)?, h) { return fallo("version", ""); } }
    let exe = dir(juego).join("UberWolfCli.exe");
    let mut b = Vec::new();
    p.trozo(w.desde, w.largo).and_then(|mut t| t.read_to_end(&mut b)).map_err(disco("UberWolfCli.exe"))?;
    fs::write(&exe, &b).map_err(disco("UberWolfCli.exe"))?;
    if huella(&exe).map_err(disco("UberWolfCli.exe"))?.sha != sha { return fallo("danado", ""); }
    for c in &w.creadas { if !sitio(juego, c)?.exists() { i.creadas.push(c.clone()); } }
    anotar(juego, i)?;
    correr(&exe, juego)?;
    let _ = fs::remove_file(&exe);
    for (r, _) in &w.paquetes {
        i.apartados.push(r.clone());
        anotar(juego, i)?;
        mover(&sitio(juego, r)?, &dir(juego).join("original").join(r)).map_err(disco(r))?;
    }
    Ok(())
}

fn correr_uberwolf(exe: &Path, juego: &Path) -> R<()> {
    if !cfg!(windows) { return fallo("wolf_windows", ""); }
    let objetivo = ["Game.exe", "GamePro.exe"].iter().map(|n| juego.join(n)).find(|p| p.is_file()).unwrap_or_else(|| {
        let d = juego.join("Data");
        if d.is_dir() { d } else { juego.join("Data.wolf") }
    });
    let mut c = std::process::Command::new(exe);
    c.arg("-u").arg("-x").arg(objetivo).current_dir(juego);
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; c.creation_flags(0x0800_0000); }
    c.output().map(|_| ()).map_err(|_| Fallo { clave: "wolf", dato: String::new() })
}

/// Aplica el parche. Si algo falla, el juego queda como estaba. `parcial`: pone solo los archivos que encajan.
/// Devuelve cuántos archivos puso.
pub fn aplicar(p: &Parche, juego: &Path, parcial: bool, avance: &dyn Fn(usize, usize)) -> R<usize> {
    aplicar_con(p, juego, parcial, avance, &correr_uberwolf, crate::UBERWOLF_SHA)
}

fn aplicar_con(p: &Parche, juego: &Path, parcial: bool, avance: &dyn Fn(usize, usize), correr: &dyn Fn(&Path, &Path) -> R<()>, wolf_sha: &str) -> R<usize> {
    recuperar(juego)?;
    let f = &p.ficha;
    let rev = comprobar(f, juego, &|_, _| {})?;
    let parcial = parcial && f.parcial;
    if rev.estado == Estado::NoEs { return fallo("no_es", ""); }
    if rev.encajan != rev.total && !(parcial && rev.encajan > 0) { return fallo("version", ""); }
    // Una versión nueva del parche reemplaza a la anterior: se parte siempre del original.
    if instalado(juego).is_some() { quitar(juego)?; }
    let d = dir(juego);
    fs::create_dir_all(d.join("nuevo")).map_err(disco(CARPETA))?;
    let mut i = Instalado { datos: f.datos.clone(), plugin: f.plugin.clone(), ..Default::default() };
    let r = (|| {
        anotar(juego, &i)?;
        for r in &f.restos { if !sitio(juego, r.trim_end_matches('/'))?.exists() { i.restos.push(r.clone()); } }
        if en_paquete(juego, f) == Some(true) {
            let q = empaquetado::buscar(juego).ok_or(Fallo { clave: "paquete", dato: String::new() })?;
            i.empacado = true;
            anotar(juego, &i)?;
            empaquetado::abrir(juego, &q, avance).map_err(|e| Fallo { clave: "paquete", dato: e })?;
        }
        if wolf_empacado(juego, f) { wolf_abrir(p, juego, &mut i, correr, wolf_sha)?; }
        // 1. Preparar todo aparte.
        let mut v = Vistos::default();
        let total = f.archivos.len();
        let mut listos: Vec<Puesto> = Vec::new();
        for (n, a) in f.archivos.iter().enumerate() {
            avance(n, total);
            let base = match a.fuente() {
                Some((r, h)) => {
                    if !v.encaja(juego, None, r, h)? {
                        if parcial { continue; }
                        return fallo(if f.wolf.is_some() { "wolf" } else { "version" }, "");
                    }
                    Some(File::open(sitio(juego, r)?).map_err(disco(r))?)
                }
                None => None,
            };
            let t = d.join("nuevo").join(&a.ruta);
            fs::create_dir_all(t.parent().unwrap()).map_err(disco(&a.ruta))?;
            let mut s = BufWriter::new(File::create(&t).map_err(disco(&a.ruta))?);
            p.trozo(a.desde, a.largo).and_then(|tr| delta::aplicar(base, tr, &mut s, &a.despues))
                .map_err(|e| if e.kind() == std::io::ErrorKind::InvalidData || e.kind() == std::io::ErrorKind::UnexpectedEof { Fallo { clave: "danado", dato: String::new() } } else { disco(&a.ruta)(e) })?;
            s.into_inner().map_err(|e| disco(&a.ruta)(e.into_error()))?.sync_all().map_err(disco(&a.ruta))?;
            listos.push(Puesto { ruta: a.ruta.clone(), antes: sitio(juego, &a.ruta)?.is_file(), despues: a.despues.clone() });
        }
        let puestos = listos.len();
        if let Some(pl) = &f.plugin {
            let real = sitio(juego, &pl.ruta)?;
            // Si no se entiende plugins.js no se toca: la traducción funciona igual, solo sin el ajuste fino.
            if let Some(t) = fs::read_to_string(&real).ok().and_then(|t| plugin::poner(&t, pl)) {
                let n = d.join("nuevo").join(&pl.ruta);
                fs::create_dir_all(n.parent().unwrap()).and_then(|_| fs::write(&n, t)).map_err(disco(&pl.ruta))?;
                listos.push(Puesto { ruta: pl.ruta.clone(), antes: true, despues: huella(&n).map_err(disco(&pl.ruta))? });
            }
        }
        // 2. Anotar lo que se va a hacer.
        for x in &listos {
            let partes: Vec<&str> = x.ruta.split('/').collect();
            for k in 1..partes.len() {
                let c = partes[..k].join("/");
                if !i.carpetas.contains(&c) && !sitio(juego, &c)?.exists() { i.carpetas.push(c); }
            }
        }
        i.puestos = listos;
        anotar(juego, &i)?;
        // 3. Cambiar.
        for x in i.puestos.iter() {
            let real = sitio(juego, &x.ruta)?;
            if x.antes { mover(&real, &d.join("original").join(&x.ruta)).map_err(disco(&x.ruta))?; }
            mover(&d.join("nuevo").join(&x.ruta), &real).map_err(disco(&x.ruta))?;
        }
        i.completo = true;
        anotar(juego, &i)?;
        let _ = fs::remove_dir_all(d.join("nuevo"));
        avance(total, total);
        Ok(puestos)
    })();
    if r.is_err() { i.completo = false; let _ = volver(juego, &i); }
    r
}

#[cfg(test)]
#[path = "pruebas.rs"]
mod pruebas;
