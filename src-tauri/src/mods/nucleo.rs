//! Gestor de mods: guarda cada mod aparte y lo pone o lo quita del juego (v0.40) — CAZU — GPL-3.0-or-later
//!
//! - Cada mod vive en la carpeta de datos de REX; en el juego solo hay copias. Encender, apagar u ordenar
//!   es comparar lo que debería haber con lo que hay y cambiar solo la diferencia.
//! - Antes de pisar un archivo del juego se guarda el original; al quitar el mod vuelve a su sitio.
//! - Lo que se va a hacer se anota ANTES de hacerlo: si se va la luz a mitad, REX sabe cómo volver.
use super::reglas::{buscar, segura, Familia, Plan};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

type R<T> = Result<T, String>;
const TOPE_ARCHIVOS: usize = 200_000;
const TOPE_BYTES: u64 = 100 << 30;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Mod {
    pub id: String,
    pub nombre: String,
    pub activo: bool,
    pub agregado: u64,
    pub bytes: u64,
    pub plan: Plan,
}

/// Un archivo que REX puso en el juego.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Puesto {
    rel: String,
    id: String,
    origen: String,
    tam: u64,
    /// 0 = anotado pero aún sin escribir.
    fecha: u64,
    /// Había un archivo del juego en ese sitio (su copia está en originales/).
    antes: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Estado {
    pub carpeta: String,
    /// Interruptor general: false = el juego está limpio, sin perder la lista.
    pub puestos: bool,
    /// El primero es el que gana.
    pub mods: Vec<Mod>,
    #[serde(default)]
    pub archivos: BTreeMap<String, Puesto>,
    /// Entradas que REX añadió a plugins.js.
    #[serde(default)]
    pub plugins: Vec<String>,
    /// Carpetas que REX creó en el juego (se quitan si quedan vacías).
    #[serde(default)]
    pub carpetas: Vec<String>,
}

/// Encendidos y su orden: lo necesario para deshacer.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Foto { pub puestos: bool, pub mods: Vec<(String, bool)> }

impl Estado {
    pub fn foto(&self) -> Foto { Foto { puestos: self.puestos, mods: self.mods.iter().map(|m| (m.id.clone(), m.activo)).collect() } }
    /// Vuelve a una foto. Los mods que ya no existen se ignoran; los nuevos quedan al final y apagados.
    pub fn volver(&mut self, f: &Foto) {
        self.puestos = f.puestos;
        for m in &mut self.mods { m.activo = f.mods.iter().any(|(i, a)| *i == m.id && *a); }
        self.mods.sort_by_key(|m| f.mods.iter().position(|(i, _)| *i == m.id).unwrap_or(usize::MAX));
    }
}

pub fn leer(dir: &Path, juego: &str) -> R<Estado> {
    let nuevo = || Estado { carpeta: juego.into(), puestos: true, mods: vec![], archivos: Default::default(), plugins: vec![], carpetas: vec![] };
    match fs::read(dir.join("mods.json")) {
        Ok(b) => serde_json::from_slice(&b).or_else(|_| fs::read(dir.join("mods.json.bak")).map_err(|e| e.to_string()).and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string())))
            .map_err(|e| format!("La lista de mods está dañada: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(nuevo()),
        Err(e) => Err(format!("No pude leer la lista de mods: {e}")),
    }
}

pub fn guardar(dir: &Path, e: &Estado) -> R<()> {
    let err = |x: std::io::Error| format!("No pude guardar la lista de mods: {x}");
    fs::create_dir_all(dir).map_err(err)?;
    let (p, tmp) = (dir.join("mods.json"), dir.join("mods.json.tmp"));
    fs::write(&tmp, serde_json::to_vec(e).map_err(|x| x.to_string())?).map_err(err)?;
    if p.is_file() { let _ = fs::copy(&p, dir.join("mods.json.bak")); }
    fs::rename(&tmp, &p).map_err(err)
}

/* ---------- traer un mod ---------- */

/// Todos los archivos de una carpeta, con «/». No sigue enlaces.
pub fn listar(base: &Path) -> R<Vec<(String, u64)>> {
    let (mut v, mut pila) = (Vec::new(), vec![(base.to_path_buf(), String::new())]);
    while let Some((d, rel)) = pila.pop() {
        for e in fs::read_dir(&d).map_err(|e| format!("No pude leer {}: {e}", d.display()))?.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            let r = if rel.is_empty() { n } else { format!("{rel}/{n}") };
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() { pila.push((e.path(), r)); }
            else if t.is_file() { v.push((r, e.metadata().map(|m| m.len()).unwrap_or(0))); }
            if v.len() > TOPE_ARCHIVOS { return Err("Son demasiados archivos para un mod. ¿Elegiste la carpeta correcta?".into()); }
        }
    }
    v.sort();
    if v.iter().map(|x| x.1).sum::<u64>() > TOPE_BYTES { return Err("Ese mod es demasiado grande (más de 100 GB).".into()); }
    Ok(v)
}

fn extraer_zip(p: &Path, a: &Path) -> R<()> {
    let mut z = zip::ZipArchive::new(fs::File::open(p).map_err(|e| e.to_string())?).map_err(|e| format!("El .zip está dañado: {e}"))?;
    if z.len() > TOPE_ARCHIVOS { return Err("Ese .zip trae demasiados archivos.".into()); }
    let mut total = 0u64;
    for i in 0..z.len() {
        let mut f = z.by_index(i).map_err(|e| if e.to_string().to_lowercase().contains("password") { "Ese .zip tiene contraseña. Extráelo tú y elige la carpeta.".to_string() } else { format!("El .zip está dañado o usa una compresión que REX no lee: {e}. Extráelo tú y elige la carpeta.") })?;
        if f.is_dir() || f.is_symlink() { continue; }
        let n = f.name().replace('\\', "/");
        if !segura(&n) { return Err(format!("El .zip trae una ruta no válida ({n}). No lo abrí.")); }
        let d = a.join(&n);
        if let Some(c) = d.parent() { fs::create_dir_all(c).map_err(|e| e.to_string())?; }
        let mut s = fs::File::create(&d).map_err(|e| format!("No pude extraer {n}: {e}"))?;
        // El tamaño que dice el .zip puede mentir: se cuenta lo que de verdad sale.
        total += std::io::copy(&mut f.by_ref().take(TOPE_BYTES - total + 1), &mut s).map_err(|e| format!("No pude extraer {n}: {e}"))?;
        if total > TOPE_BYTES { return Err("Ese .zip es demasiado grande.".into()); }
    }
    Ok(())
}

/// .7z y .rar: los abre el tar que trae Windows (o bsdtar/7z en Linux). Nunca sale de `a`.
fn extraer_otro(p: &Path, a: &Path) -> R<()> {
    let mut intentos: Vec<std::process::Command> = Vec::new();
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let win = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let mut c = std::process::Command::new(PathBuf::from(win).join("System32").join("tar.exe"));
        c.arg("-xf").arg(p).arg("-C").arg(a).creation_flags(0x0800_0000);
        intentos.push(c);
        for v in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(z) = std::env::var_os(v).map(|d| PathBuf::from(d).join("7-Zip").join("7z.exe")).filter(|z| z.is_file()) {
                let mut c = std::process::Command::new(z);
                c.arg("x").arg("-y").arg("-p").arg(format!("-o{}", a.display())).arg(p).creation_flags(0x0800_0000);
                intentos.push(c);
            }
        }
    }
    #[cfg(not(windows))]
    {
        let mut c = std::process::Command::new("bsdtar"); c.arg("-xf").arg(p).arg("-C").arg(a); intentos.push(c);
        for z in ["7z", "7zz"] { let mut c = std::process::Command::new(z); c.arg("x").arg("-y").arg("-p").arg(format!("-o{}", a.display())).arg(p); intentos.push(c); }
    }
    for mut c in intentos {
        // Cada intento empieza con la carpeta vacía: uno que falla a mitad no deja restos.
        let _ = fs::remove_dir_all(a);
        fs::create_dir_all(a).map_err(|e| e.to_string())?;
        c.stdin(std::process::Stdio::null());
        if c.output().is_ok_and(|o| o.status.success()) && listar(a).is_ok_and(|l| !l.is_empty()) { return Ok(()); }
    }
    Err("No pude abrir ese archivo comprimido en este PC. Extráelo con 7-Zip o WinRAR y elige la carpeta.".into())
}

/// Copia o extrae `origen` dentro de `a` (vacía).
pub fn traer(origen: &Path, a: &Path, juego: &Path) -> R<()> {
    fs::create_dir_all(a).map_err(|e| format!("No pude crear la carpeta del mod: {e}"))?;
    if origen.is_dir() {
        let (o, j) = (fs::canonicalize(origen).map_err(|e| e.to_string())?, fs::canonicalize(juego).map_err(|e| e.to_string())?);
        if j.starts_with(&o) { return Err("Elegiste la carpeta del juego. Elige la carpeta del mod que descargaste.".into()); }
        for (r, _) in listar(origen)? {
            if !segura(&r) { return Err(format!("El mod trae un nombre no válido ({r}).")); }
            let d = a.join(&r);
            fs::create_dir_all(d.parent().unwrap()).map_err(|e| e.to_string())?;
            fs::copy(origen.join(&r), &d).map_err(|e| format!("No pude copiar {r}: {e}"))?;
        }
        return Ok(());
    }
    let mut cab = [0u8; 6];
    let n = fs::File::open(origen).and_then(|mut f| f.read(&mut cab)).map_err(|e| format!("No pude abrir el mod: {e}"))?;
    let nombre = origen.file_name().ok_or("Archivo no válido")?.to_string_lossy().into_owned();
    // Los .oiv, .jar y similares también son zip por dentro, pero no se abren: solo .zip.
    let es = |e: &str| nombre.to_lowercase().ends_with(e);
    if es(".zip") && cab[..n].starts_with(b"PK") { return extraer_zip(origen, a); }
    if es(".zip") || es(".7z") || es(".rar") { return extraer_otro(origen, a); }
    fs::copy(origen, a.join(&nombre)).map(|_| ()).map_err(|e| format!("No pude copiar el mod: {e}"))
}

/// «Better Cars-1234-1-2-1690000000.zip» (así los nombra Nexus) → «Better Cars».
pub fn nombre_bonito(p: &Path) -> String {
    let n = p.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let b = n.to_lowercase();
    let mut s = if p.is_dir() { n.as_str() } else { [".zip", ".7z", ".rar"].iter().find(|e| b.ends_with(*e)).map(|e| &n[..n.len() - e.len()]).unwrap_or_else(|| n.rsplit_once('.').map_or(&n, |x| x.0)) };
    if let Some(i) = s.char_indices().filter(|(_, c)| *c == '-').map(|(i, _)| i).find(|&i| {
        let r: Vec<&str> = s[i + 1..].split('-').collect();
        r.len() >= 3 && r[0].len() >= 1 && r[0].bytes().all(|c| c.is_ascii_digit()) && r[r.len() - 1].len() >= 9 && r[r.len() - 1].bytes().all(|c| c.is_ascii_digit())
    }) { s = &s[..i]; }
    let s = s.replace('_', " ");
    let s = s.trim();
    if s.is_empty() { "Mod".into() } else { s.chars().take(80).collect() }
}

pub fn agregar(dir: &Path, juego: &Path, f: Familia, origen: &Path, destino: Option<&str>, ahora: u64) -> R<String> {
    let mut e = leer(dir, &juego.to_string_lossy())?;
    let mut id = format!("{:x}", std::time::SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_micros()).unwrap_or(0));
    while dir.join(&id).exists() { id.push('0'); }
    let casa = dir.join(&id);
    let hacer = || -> R<Mod> {
        traer(origen, &casa, juego)?;
        let l = listar(&casa)?;
        let nombres: Vec<String> = l.iter().map(|x| x.0.clone()).collect();
        let mut nombre = nombre_bonito(origen);
        let base = nombre.clone();
        for n in 2.. { if e.mods.iter().any(|m| m.nombre == nombre) { nombre = format!("{base} ({n})"); } else { break; } }
        let plan = super::reglas::planear(f, juego, &nombre, &nombres, destino, &|r| fs::read(casa.join(r)).unwrap_or_default())?;
        Ok(Mod { id: id.clone(), nombre, activo: false, agregado: ahora, bytes: l.iter().map(|x| x.1).sum(), plan })
    };
    match hacer() {
        Ok(m) => { e.mods.insert(0, m); if let Err(x) = guardar(dir, &e) { let _ = fs::remove_dir_all(&casa); return Err(x); } Ok(id) }
        Err(x) => { let _ = fs::remove_dir_all(&casa); Err(x) }
    }
}

/* ---------- ponerlos en el juego ---------- */

fn firma(p: &Path) -> Option<(u64, u64)> {
    let m = fs::metadata(p).ok().filter(|m| m.is_file())?;
    Some((m.len(), m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_millis() as u64))
}

/// Sitio real en el juego, respetando las mayúsculas que ya haya y sin salirse por un enlace.
fn sitio(juego: &Path, rel: &str) -> R<PathBuf> {
    if !segura(rel) { return Err(format!("Ruta no válida: {rel}")); }
    let raiz = fs::canonicalize(juego).map_err(|_| "No encuentro la carpeta del juego")?;
    let mut p = juego.to_path_buf();
    for parte in rel.split('/') {
        p = buscar(&p, parte).unwrap_or_else(|| p.join(parte));
        if let Ok(c) = fs::canonicalize(&p) { if !c.starts_with(&raiz) { return Err(format!("«{rel}» lleva fuera de la carpeta del juego. No lo toco.")); } }
    }
    Ok(p)
}

fn error(rel: &str, e: std::io::Error) -> String {
    match e.raw_os_error() {
        // Compartido/bloqueado en Windows.
        Some(32 | 33) if cfg!(windows) => format!("«{rel}» está en uso. Cierra el juego y vuelve a intentar."),
        Some(112) if cfg!(windows) => "No queda espacio en el disco.".into(),
        _ if e.kind() == std::io::ErrorKind::PermissionDenied => format!("Windows no deja escribir «{rel}». Cierra el juego; si está en «Archivos de programa», abre REX como administrador solo para poner los mods."),
        _ => format!("No pude escribir «{rel}»: {e}"),
    }
}

/// Copia sin dejar nunca un archivo a medias.
fn copiar(de: Option<&Path>, a: &Path, rel: &str) -> R<()> {
    let tmp = a.with_file_name(format!("{}.rextmp", a.file_name().unwrap_or_default().to_string_lossy()));
    let r = match de { Some(d) => fs::copy(d, &tmp).map(|_| ()), None => fs::write(&tmp, b"") }.and_then(|_| {
        // El mod puede venir marcado «solo lectura» y así no se podría reemplazar luego.
        let mut p = fs::metadata(&tmp)?.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        if p.readonly() { p.set_readonly(false); fs::set_permissions(&tmp, p)?; }
        fs::rename(&tmp, a)
    });
    r.map_err(|e| { let _ = fs::remove_file(&tmp); error(rel, e) })
}

fn es_ajuste(rel: &str) -> bool {
    matches!(rel.rsplit('.').next().unwrap_or("").to_lowercase().as_str(), "ini" | "cfg" | "json" | "xml" | "txt" | "toml" | "lua" | "yaml" | "yml")
}

struct Obra<'a> { dir: &'a Path, juego: &'a Path, avisos: Vec<String> }

impl Obra<'_> {
    fn original(&self, rel: &str) -> PathBuf { self.dir.join("originales").join(rel.to_lowercase()) }

    /// ¿Alguien cambió el archivo después de que REX lo puso?
    fn cambiado(&self, p: &Puesto, real: &Path) -> bool {
        p.fecha != 0 && firma(real).is_some_and(|(t, f)| t != p.tam || f.abs_diff(p.fecha) > 2000)
    }

    /// Lo pisó una actualización del juego (no es un ajuste que editó el jugador).
    fn pisado(&self, p: &Puesto, real: &Path) -> bool { p.antes && !es_ajuste(&p.rel) && self.cambiado(p, real) }

    /// Si el jugador o el juego editaron un archivo del mod (ajustes), la edición se guarda en el mod.
    fn guardar_edicion(&self, p: &Puesto, real: &Path) -> R<()> {
        if p.origen.is_empty() || !self.dir.join(&p.id).is_dir() { return Ok(()); }
        copiar(Some(real), &self.dir.join(&p.id).join(&p.origen), &p.rel)
    }

    /// Quita un archivo del mod y devuelve el del juego si lo había.
    fn quitar(&mut self, p: &Puesto) -> R<()> {
        let real = sitio(self.juego, &p.rel)?;
        let orig = self.original(&p.rel);
        if self.cambiado(p, &real) {
            if self.pisado(p, &real) {
                // Una actualización del juego ya puso uno nuevo: devolver el viejo lo rompería.
                self.avisos.push(format!("«{}» cambió desde que puse el mod (seguramente se actualizó el juego): dejé el de ahora.", p.rel));
                if orig.is_file() { let _ = fs::rename(&orig, orig.with_extension("anterior")); }
                return Ok(());
            }
            self.guardar_edicion(p, &real)?;
        }
        if p.antes {
            // Sin copia guardada = nunca se llegó a pisar: el que hay es el original.
            if orig.is_file() {
                if let Some(d) = real.parent() { fs::create_dir_all(d).map_err(|e| error(&p.rel, e))?; }
                copiar(Some(&orig), &real, &p.rel)?;
                let _ = fs::remove_file(&orig);
            }
        } else if real.is_file() {
            fs::remove_file(&real).map_err(|e| error(&p.rel, e))?;
        }
        Ok(())
    }

    fn poner(&mut self, p: &mut Puesto, carpetas: &mut Vec<String>) -> R<()> {
        // Carpetas nuevas: se apuntan para poder quitarlas después.
        let partes: Vec<&str> = p.rel.split('/').collect();
        for i in 1..partes.len() {
            let c = partes[..i].join("/");
            if buscar(self.juego, &c).is_none() && !carpetas.contains(&c) { carpetas.push(c); }
        }
        let real = sitio(self.juego, &p.rel)?;
        if let Some(d) = real.parent() { fs::create_dir_all(d).map_err(|e| error(&p.rel, e))?; }
        if real.is_dir() { return Err(format!("En el juego hay una carpeta donde va el archivo «{}».", p.rel)); }
        let orig = self.original(&p.rel);
        if p.antes && !orig.is_file() && real.is_file() {
            fs::create_dir_all(orig.parent().unwrap()).map_err(|e| format!("No pude guardar la copia del original: {e}"))?;
            copiar(Some(&real), &orig, &p.rel)?;
            // Sin una copia igual no se pisa nada.
            if fs::metadata(&orig).map(|m| m.len()).ok() != fs::metadata(&real).map(|m| m.len()).ok() { return Err(format!("La copia de «{}» no salió bien. No cambié nada más.", p.rel)); }
        }
        let de = (!p.origen.is_empty()).then(|| self.dir.join(&p.id).join(&p.origen));
        copiar(de.as_deref(), &real, &p.rel)?;
        (p.tam, p.fecha) = firma(&real).unwrap_or((0, 1));
        Ok(())
    }
}

/// Lo que debería haber en el juego: ruta en minúsculas → (ruta, mod, archivo del mod).
fn deseado(e: &Estado) -> BTreeMap<String, (String, String, String)> {
    let mut m = BTreeMap::new();
    if !e.puestos { return m; }
    // De abajo arriba: el de más arriba se escribe el último y gana.
    for (turno, x) in e.mods.iter().rev().enumerate().filter(|(_, x)| x.activo) {
        for (o, d) in &x.plan.archivos {
            let d = d.replace("{orden}", &format!("{:03}", turno + 1));
            m.insert(d.to_lowercase(), (d, x.id.clone(), o.clone()));
        }
    }
    m
}

/// Deja el juego como dice `e`. `reponer`: vuelve a poner también lo que una actualización del juego pisó.
pub fn sincronizar(dir: &Path, juego: &Path, e: &mut Estado, reponer: bool) -> R<Vec<String>> {
    if !juego.is_dir() { return Err("No encuentro la carpeta del juego. ¿Lo moviste o quitaste el disco?".into()); }
    let quiero = deseado(e);
    let mut o = Obra { dir, juego, avisos: vec![] };
    let quitar: Vec<String> = e.archivos.keys().filter(|k| !quiero.contains_key(*k)).cloned().collect();
    let mut poner = Vec::new();
    for (k, (rel, id, origen)) in &quiero {
        match e.archivos.get(k) {
            Some(p) => {
                let real = sitio(juego, rel)?;
                let (cambiado, pisado) = (o.cambiado(p, &real), o.pisado(p, &real));
                if p.fecha != 0 && p.id == *id && p.origen == *origen && real.is_file() && !(reponer && pisado) { continue; }
                let mut n = Puesto { rel: rel.clone(), id: id.clone(), origen: origen.clone(), tam: 0, fecha: 0, antes: p.antes };
                if cambiado {
                    if reponer && pisado {
                        // El que hay ahora lo puso la actualización: pasa a ser el original que se guarda.
                        let orig = o.original(rel);
                        if orig.is_file() { let _ = fs::rename(&orig, orig.with_extension("anterior")); }
                    } else { o.guardar_edicion(p, &real)?; }
                }
                poner.push((k.clone(), n));
            }
            None => poner.push((k.clone(), Puesto { rel: rel.clone(), id: id.clone(), origen: origen.clone(), tam: 0, fecha: 0, antes: sitio(juego, rel)?.is_file() })),
        }
    }
    if quitar.is_empty() && poner.is_empty() { return Ok(o.avisos); }
    let prueba = juego.join(".rex_prueba.rextmp");
    fs::write(&prueba, b"").map_err(|x| error(&juego.to_string_lossy(), x))?;
    let _ = fs::remove_file(&prueba);
    // Primero se anota el plan; luego se toca el juego.
    for (k, p) in &poner { e.archivos.insert(k.clone(), p.clone()); }
    guardar(dir, e)?;
    let mut res = Ok(());
    for k in quitar {
        let p = e.archivos[&k].clone();
        if let Err(x) = o.quitar(&p) { res = Err(x); break; }
        e.archivos.remove(&k);
    }
    if res.is_ok() {
        for (k, mut p) in poner {
            if let Err(x) = o.poner(&mut p, &mut e.carpetas) { res = Err(x); break; }
            e.archivos.insert(k, p);
        }
    }
    // De la más profunda a la menos: remove_dir solo borra carpetas vacías.
    let mut c = std::mem::take(&mut e.carpetas);
    c.sort_by_key(|x| std::cmp::Reverse(x.matches('/').count()));
    e.carpetas = c.into_iter().filter(|x| buscar(juego, x).is_some_and(|p| fs::remove_dir(p).is_err())).collect();
    guardar(dir, e)?;
    res.map(|_| o.avisos)
}

/// Quita de plugins.js lo que REX puso y añade lo que toca ahora. No toca los demás plugins.
fn plugins(dir: &Path, juego: &Path, e: &mut Estado) -> R<()> {
    let quiero: Vec<serde_json::Value> = if e.puestos { e.mods.iter().rev().filter(|m| m.activo).flat_map(|m| m.plan.plugins.clone()).collect() } else { vec![] };
    if quiero.is_empty() && e.plugins.is_empty() { return Ok(()); }
    let p = [juego.join("js/plugins.js"), juego.join("www/js/plugins.js")].into_iter().find(|p| p.is_file()).ok_or("No encuentro js/plugins.js en el juego")?;
    let (a, mut lista, d) = crate::modmenu::leer_plugins(&p)?;
    let igual = lista.clone();
    let copia = dir.join("originales").join("plugins.js.primero");
    if !copia.is_file() { fs::create_dir_all(copia.parent().unwrap()).and_then(|_| fs::copy(&p, &copia)).map_err(|x| format!("No pude copiar plugins.js: {x}"))?; }
    // Las opciones que el jugador cambió en sus entradas se conservan mientras el mod siga puesto.
    let mut nuestras: Vec<serde_json::Value> = Vec::new();
    lista.retain(|v| { let mia = v["name"].as_str().is_some_and(|n| e.plugins.iter().any(|x| x == n)); if mia { nuestras.push(v.clone()); } !mia });
    let mut puestos = Vec::new();
    for v in quiero {
        let Some(n) = v["name"].as_str().map(str::to_string) else { continue };
        if puestos.contains(&n) || lista.iter().any(|x| x["name"] == v["name"]) { continue; }
        lista.push(nuestras.iter().find(|x| x["name"] == v["name"]).cloned().unwrap_or(v));
        puestos.push(n);
    }
    if lista != igual { crate::modmenu::escribir_plugins(&p, &a, &lista, &d)?; }
    e.plugins = puestos;
    guardar(dir, e)
}

/// Cambia la lista con `f` y la lleva al juego. Si algo falla, vuelve a como estaba y devuelve el error.
pub fn cambiar(dir: &Path, juego: &Path, reponer: bool, f: impl FnOnce(&mut Estado) -> R<()>) -> R<(Foto, Vec<String>)> {
    let mut e = leer(dir, &juego.to_string_lossy())?;
    let antes = e.foto();
    f(&mut e)?;
    let r = sincronizar(dir, juego, &mut e, reponer).and_then(|a| plugins(dir, juego, &mut e).map(|_| a));
    match r {
        Ok(a) => { guardar(dir, &e)?; Ok((antes, a)) }
        Err(x) => {
            e.volver(&antes);
            let otra = sincronizar(dir, juego, &mut e, false).and_then(|_| plugins(dir, juego, &mut e));
            let _ = guardar(dir, &e);
            Err(match otra { Ok(()) => format!("{x} Dejé todo como estaba."), Err(y) => format!("{x} Y tampoco pude dejarlo como estaba ({y}). Cierra el juego y pulsa «Volver a poner».") })
        }
    }
}

/// Borra un mod de REX (antes lo quita del juego).
pub fn borrar(dir: &Path, juego: &Path, id: &str) -> R<Vec<String>> {
    let (_, a) = cambiar(dir, juego, false, |e| { e.mods.iter_mut().find(|m| m.id == id).ok_or("Ese mod ya no está")?.activo = false; Ok(()) })?;
    let mut e = leer(dir, &juego.to_string_lossy())?;
    e.mods.retain(|m| m.id != id);
    guardar(dir, &e)?;
    let _ = fs::remove_dir_all(dir.join(id));
    Ok(a)
}

/* ---------- mirar ---------- */

#[derive(Serialize, Debug, PartialEq)]
pub struct Choque { pub gana: String, pub pierde: String, pub cuantos: usize, pub ejemplo: String }

/// Pares de mods encendidos que cambian los mismos archivos.
pub fn choques(e: &Estado) -> Vec<Choque> {
    let on: Vec<(&Mod, HashSet<String>)> = e.mods.iter().filter(|m| m.activo).map(|m| (m, m.plan.archivos.iter().map(|x| x.1.to_lowercase()).collect())).collect();
    let mut v = Vec::new();
    for (i, (a, x)) in on.iter().enumerate() {
        for (b, y) in &on[i + 1..] {
            let mut c: Vec<&String> = x.intersection(y).filter(|r| !r.contains("{orden}")).collect();
            c.sort();
            if let Some(p) = c.first() { v.push(Choque { gana: a.nombre.clone(), pierde: b.nombre.clone(), cuantos: c.len(), ejemplo: p.rsplit('/').next().unwrap_or(p).to_string() }); }
        }
    }
    v
}

/// Archivos de los mods que una actualización del juego borró o cambió.
pub fn perdidos(dir: &Path, juego: &Path, e: &Estado) -> usize {
    let o = Obra { dir, juego, avisos: vec![] };
    e.archivos.values().filter(|p| match sitio(juego, &p.rel) {
        Ok(r) => p.fecha == 0 || !r.is_file() || o.pisado(p, &r),
        Err(_) => true,
    }).count()
}
