//! Cheats por motor. REX detecta el motor y usa el paquete de ese motor.
//! Por ahora: guardados de RPG Maker MV y MZ. Siempre con copia de seguridad antes de escribir.

pub mod copia;
pub mod facil;
pub mod avance;
pub mod perfiles;
pub mod misiones;
pub mod rpgmaker;
pub mod rpg_viejos;
pub mod unity;
pub mod otros;
pub mod renpy;
pub mod binario;
pub mod gvas;
pub mod godot_var;
pub mod nrbf;
pub mod gtav;

use rpgmaker::{Cambios, Estado};
use serde::Serialize;
use std::fs;
use std::path::Path;

#[derive(Serialize)]
pub struct Guardado {
    archivo: String,
    titulo: String,
    fecha: u64,
    tam: u64,
    copias: bool,
}

#[derive(Serialize)]
pub struct ListaGuardados {
    /// "rpgmaker" (editor completo) o "ficha" (perfil de un juego concreto)
    tipo: String,
    motor: String,
    /// "unity" si el juego es Unity: la interfaz ofrece también el menú de trucos en vivo.
    familia: String,
    carpeta: String,
    guardados: Vec<Guardado>,
}

fn save_de(carpeta: &str) -> Result<(std::path::PathBuf, rpgmaker::Version), String> {
    rpgmaker::carpeta_save(Path::new(carpeta)).ok_or_else(|| {
        let motor = crate::motores::detectar(Path::new(carpeta))
            .ok()
            .and_then(|d| d.resultados.into_iter().next())
            .map(|r| r.motor);
        match motor {
            Some(m) if !m.starts_with("RPG Maker") => format!(
                "Este juego es {m}. REX no encontró partidas que sepa editar. Para cambiar dinero o vida mientras juegas, usa el menú de trucos en vivo."
            ),
            _ => "No encontré guardados de RPG Maker MV/MZ en este juego. Juega y guarda al menos una vez.".to_string(),
        }
    })
}

/// Como ruta_guardado, pero la carpeta es la del juego: solo deja tocar SaveNN.*.
fn ruta_vieja(dir: &Path, archivo: &str) -> Result<std::path::PathBuf, String> {
    if !rpg_viejos::es_partida(archivo) {
        return Err("Nombre de guardado no válido".into());
    }
    ruta_guardado(dir, archivo)
}

fn ruta_guardado(save: &Path, archivo: &str) -> Result<std::path::PathBuf, String> {
    // Solo un nombre de archivo, nunca rutas: así no se puede salir de la carpeta save.
    // «:» también: en Windows «C:x» cambia de unidad y «x:flujo» escribe en un flujo oculto.
    if archivo.contains(['/', '\\', ':']) || archivo.contains("..") {
        return Err("Nombre de guardado no válido".into());
    }
    Ok(save.join(archivo))
}

/// Dónde guarda la partida y qué paquete usar.
enum Paquete {
    RpgMaker(std::path::PathBuf, rpgmaker::Version),
    Perfil(std::path::PathBuf, perfiles::Perfil),
    Unity(unity::Juego),
    /// RPG Maker 2000/2003, XP, VX y VX Ace: SaveNN.* junto al juego (carpeta y motor).
    Viejo(std::path::PathBuf, String),
    Renpy(std::path::PathBuf),
}

fn paquete(carpeta: &str) -> Result<Paquete, String> {
    if let Some((p, dir)) = perfiles::detectar(Path::new(carpeta)) {
        if !dir.is_dir() {
            return Err(format!(
                "Reconozco {}, pero aún no hay partidas en {}. Juega y guarda una vez.",
                p.nombre(),
                dir.display()
            ));
        }
        return Ok(Paquete::Perfil(dir, p));
    }
    if let Some(j) = unity::detectar(Path::new(carpeta)) {
        return Ok(Paquete::Unity(j));
    }
    match save_de(carpeta) {
        Ok((s, v)) => Ok(Paquete::RpgMaker(s, v)),
        Err(_) if !partidas_viejas(Path::new(carpeta)).is_empty() => {
            let motor = crate::motores::detectar(Path::new(carpeta)).ok().and_then(|d| d.resultados.into_iter().next());
            Ok(Paquete::Viejo(carpeta.into(), motor.map_or("RPG Maker".into(), |r| r.motor)))
        }
        Err(_) if renpy::carpeta(Path::new(carpeta)).is_some() => Ok(Paquete::Renpy(renpy::carpeta(Path::new(carpeta)).unwrap_or_default())),
        // Otros motores (Godot, GameMaker, Tyrano, Unreal…): mismo editor genérico que Unity.
        Err(e) => match otros::detectar(Path::new(carpeta)) {
            Some(j) if !j.raices.is_empty() => Ok(Paquete::Unity(j)),
            Some(j) => Err(format!(
                "Reconozco {}, pero no encuentro sus partidas (miré la carpeta del juego, AppData y Mis juegos). Juega y guarda una vez, o usa el menú de trucos en vivo.",
                j.motor
            )),
            None => Err(e),
        },
    }
}

/// Carpeta del juego a partir de su .exe: la primera, subiendo, de la que REX sabe abrir las
/// partidas (Unreal pone el .exe en Binaries/Win64). Si ninguna, la del motor o la del .exe.
pub fn carpeta_de_exe(exe: &Path) -> std::path::PathBuf {
    let suya = exe.parent().unwrap_or(exe).to_path_buf();
    let mut con_motor = None;
    for (i, d) in exe.ancestors().skip(1).take(4).enumerate() {
        // Las carpetas que juntan juegos (Steam) o la raíz del disco ya no son «el juego».
        if d.parent().is_none() || d.file_name().is_some_and(|n| n.eq_ignore_ascii_case("common")) {
            break;
        }
        let motor = crate::motores::detectar(d).is_ok_and(|x| !x.resultados.is_empty());
        if (i == 0 || motor) && paquete(&d.display().to_string()).is_ok() {
            return d.to_path_buf();
        }
        if motor && con_motor.is_none() {
            con_motor = Some(d.to_path_buf());
        }
    }
    con_motor.unwrap_or(suya)
}

/// Partidas de RPG Maker 2000/2003, XP, VX y VX Ace: SaveNN.* en la carpeta del juego.
fn partidas_viejas(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| rpg_viejos::es_partida(n))
        .collect()
}

fn fecha_de(m: &fs::Metadata) -> u64 {
    m.modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn cheats_listar(carpeta: String) -> Result<ListaGuardados, String> {
    let (save, v) = match paquete(&carpeta)? {
        Paquete::RpgMaker(s, v) => (s, v),
        Paquete::Unity(j) => {
            return Ok(ListaGuardados {
                tipo: "ficha".into(),
                motor: format!("{} · {}", j.motor, j.producto),
                familia: j.familia.into(),
                carpeta: j.donde(),
                guardados: unity::listar(&j),
            });
        }
        Paquete::Viejo(dir, motor) => {
            let mut guardados: Vec<Guardado> = partidas_viejas(&dir)
                .into_iter()
                .filter_map(|n| {
                    let m = dir.join(&n).metadata().ok()?;
                    let num = n.split('.').next()?[4..].trim_start_matches('0').to_string();
                    Some(Guardado { titulo: format!("Partida {num}"), copias: rpgmaker::ultima_copia(&dir, &n).is_some(), fecha: fecha_de(&m), tam: m.len(), archivo: n })
                })
                .collect();
            guardados.sort_by(|a, b| b.fecha.cmp(&a.fecha));
            return Ok(ListaGuardados { tipo: "ficha".into(), motor, familia: "rpgvx".into(), carpeta: dir.display().to_string(), guardados });
        }
        Paquete::Renpy(dir) => {
            let mut guardados: Vec<Guardado> = fs::read_dir(&dir)
                .map_err(|e| e.to_string())?
                .flatten()
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().into_owned();
                    let m = e.metadata().ok().filter(|_| renpy::es_partida(&n))?;
                    Some(Guardado { titulo: renpy::titulo(&n), copias: rpgmaker::ultima_copia(&dir, &n).is_some(), fecha: fecha_de(&m), tam: m.len(), archivo: n })
                })
                .collect();
            guardados.sort_by(|a, b| b.fecha.cmp(&a.fecha));
            return Ok(ListaGuardados { tipo: "ficha".into(), motor: "Ren'Py".into(), familia: "renpy".into(), carpeta: dir.display().to_string(), guardados });
        }
        Paquete::Perfil(dir, p) => {
            let mut guardados: Vec<Guardado> = fs::read_dir(&dir)
                .map_err(|e| e.to_string())?
                .flatten()
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().into_owned();
                    if !p.es_partida(&n) {
                        return None;
                    }
                    let m = e.metadata().ok()?;
                    let titulo = n
                        .rsplit_once('.')
                        .map(|x| x.0)
                        .unwrap_or(&n)
                        .replace('_', " ");
                    let titulo = if p.es_gtav() { gtav::titulo(&e.path()).unwrap_or(titulo) } else { titulo };
                    Some(Guardado {
                        titulo,
                        copias: rpgmaker::ultima_copia(&dir, &n).is_some(),
                        fecha: fecha_de(&m),
                        tam: m.len(),
                        archivo: n,
                    })
                })
                .collect();
            guardados.sort_by(|a, b| b.fecha.cmp(&a.fecha));
            return Ok(ListaGuardados {
                tipo: "ficha".into(),
                motor: p.nombre().into(),
                familia: if p == perfiles::Perfil::PriceForFreedom { "unity" } else { "otro" }.into(),
                carpeta: dir.display().to_string(),
                guardados,
            });
        }
    };
    let ext = if v == rpgmaker::Version::Mz {
        ".rmmzsave"
    } else {
        ".rpgsave"
    };
    let mut guardados: Vec<Guardado> = fs::read_dir(&save)
        .map_err(|e| e.to_string())?
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            let num = n
                .strip_prefix("file")?
                .strip_suffix(ext)?
                .parse::<u32>()
                .ok()?;
            let m = e.metadata().ok()?;
            let fecha = m
                .modified()
                .ok()?
                .duration_since(std::time::UNIX_EPOCH)
                .ok()?
                .as_secs();
            Some(Guardado {
                titulo: format!("Partida {num}"),
                copias: rpgmaker::ultima_copia(&save, &n).is_some(),
                archivo: n,
                fecha,
                tam: m.len(),
            })
        })
        .collect();
    guardados.sort_by(|a, b| b.fecha.cmp(&a.fecha));
    Ok(ListaGuardados {
        tipo: "rpgmaker".into(),
        familia: "rpgmaker".into(),
        motor: format!(
            "RPG Maker {}",
            if v == rpgmaker::Version::Mz {
                "MZ"
            } else {
                "MV"
            }
        ),
        carpeta: save.display().to_string(),
        guardados,
    })
}

/// Los comandos que leen o escriben guardados van en un hilo aparte: un comando
/// síncrono de Tauri corre en el hilo de la ventana y la congelaba con guardados grandes.
#[tauri::command]
pub async fn cheats_leer(carpeta: String, archivo: String) -> Result<Estado, String> {
    tauri::async_runtime::spawn_blocking(move || cheats_leer_sync(carpeta, archivo))
        .await
        .map_err(|e| format!("Fallo interno: {e}"))?
}

#[tauri::command]
pub async fn cheats_guardar(app: tauri::AppHandle, carpeta: String, archivo: String, cambios: Cambios) -> Result<Resultado, String> {
    tauri::async_runtime::spawn_blocking(move || cheats_guardar_sync(app, carpeta, archivo, cambios))
        .await
        .map_err(|e| format!("Fallo interno: {e}"))?
}

pub fn cheats_leer_sync(carpeta: String, archivo: String) -> Result<Estado, String> {
    let (save, v) = save_de(&carpeta)?;
    let ruta = ruta_guardado(&save, &archivo)?;
    let g = rpgmaker::decodificar(&fs::read(&ruta).map_err(|e| e.to_string())?, v)?;
    Ok(rpgmaker::leer_estado(&g, &rpgmaker::nombres(&save)))
}

#[derive(Serialize)]
pub struct Resultado {
    cambios: Vec<String>,
    copia: String,
    /// Aviso para mostrar al usuario (por ejemplo, que el juego sigue abierto).
    #[serde(skip_serializing_if = "Option::is_none")]
    aviso: Option<String>,
}

/// ¿Hay un proceso abierto cuyo .exe está dentro de la carpeta del juego?
/// Si el juego está abierto, puede guardar encima de los cambios (autoguardado)
/// o seguir usando la partida vieja que ya tiene cargada en memoria.
pub fn juego_abierto(carpeta: &Path) -> bool {
    let Ok(raiz) = carpeta.canonicalize() else { return false };
    let Ok(mut s) = sysinfo::System::new() else { return false };
    s.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    let propio = std::process::id();
    s.processes().iter().any(|(pid, p)| {
        pid.as_u32() != propio
            && p.exe().and_then(|e| e.canonicalize().ok()).is_some_and(|e| e.starts_with(&raiz))
    })
}

/// Para la interfaz: ¿hay un programa abierto desde la carpeta del juego? (si es www/data/…, mira la de arriba)
#[tauri::command(async)] // leer procesos fuera del hilo de la ventana
pub fn juego_abierto_en(carpeta: String) -> bool {
    let p = Path::new(&carpeta);
    let sub = p.file_name().and_then(|n| n.to_str()).map(|n| n.to_lowercase());
    let raiz = match (sub.as_deref(), p.parent()) {
        (Some("www" | "data" | "game" | "resources" | "app" | "save"), Some(arriba)) => arriba,
        _ => p,
    };
    juego_abierto(raiz)
}

fn aviso_juego(carpeta: &str) -> Option<String> {
    juego_abierto(Path::new(carpeta)).then(|| {
        "El juego está abierto: vuelve a la pantalla de título y carga la partida para ver los cambios. Si el juego guarda antes, los cambios se pierden (puedes repetirlos).".to_string()
    })
}

/// Escribe los cambios: copia de seguridad → cambiar → comprobar que se puede volver a leer → reemplazar.
pub fn cheats_guardar_sync(
    app: tauri::AppHandle,
    carpeta: String,
    archivo: String,
    cambios: Cambios,
) -> Result<Resultado, String> {
    let (save, v) = save_de(&carpeta)?;
    let ruta = ruta_guardado(&save, &archivo)?;
    let mut g = rpgmaker::decodificar(&fs::read(&ruta).map_err(|e| e.to_string())?, v)?;
    let copia = rpgmaker::copia(&save, &ruta)?;
    let hecho = rpgmaker::aplicar(&mut g, &cambios);
    rpgmaker::ajustar_exp(&mut g, &cambios, &save);
    if hecho.is_empty() {
        let _ = fs::remove_file(&copia);
        return Err("No hay cambios que guardar".into());
    }
    let bytes = rpgmaker::codificar(&g, v)?;
    if rpgmaker::decodificar(&bytes, v).ok().as_ref() != Some(&g) {
        let _ = fs::remove_file(&copia);
        return Err("La comprobación final falló; no se tocó el guardado".into());
    }
    let tmp = ruta.with_extension("rextmp");
    escribir_tmp(&tmp, &bytes)?;
    reemplazar(&tmp, &ruta)?;
    anotar_cheat(&app, &carpeta, &archivo, &ruta, &copia, &hecho);
    Ok(Resultado {
        cambios: hecho,
        copia: copia.file_name().unwrap().to_string_lossy().into_owned(),
        aviso: aviso_juego(&carpeta),
    })
}

/// Historial (idea 5.1): anota el cambio de una partida con su copia, para poder deshacerlo.
fn anotar_cheat(app: &tauri::AppHandle, carpeta: &str, archivo: &str, ruta: &Path, copia: &Path, hecho: &[String]) {
    crate::historial::anotar(
        app,
        crate::historial::Nueva {
            tipo: "cheat",
            carpeta: carpeta.to_string(),
            resumen: format!(
                "Cheats en {}: {} {}",
                archivo,
                hecho.len(),
                if hecho.len() == 1 { "cambio" } else { "cambios" }
            ),
            detalles: hecho.to_vec(),
            reversa: crate::historial::Reversa::Archivos {
                copias: vec![crate::historial::Copia {
                    archivo: ruta.display().to_string(),
                    copia: copia.display().to_string(),
                }],
            },
        },
    );
}

/// Escribe el temporal; si no se puede (disco lleno, carpeta protegida) no deja restos.
fn escribir_tmp(tmp: &Path, bytes: &[u8]) -> Result<(), String> {
    fs::write(tmp, bytes).map_err(|e| {
        let _ = fs::remove_file(tmp);
        format!("No pude escribir junto a la partida: puede faltar espacio o permiso en esa carpeta. Tu partida no se tocó. ({e})")
    })
}

/// Cambia el archivo temporal por el guardado. En Windows falla si el juego tiene el
/// archivo abierto en ese instante: se reintenta un poco y, si no, se borra el temporal
/// y se explica (antes quedaba un .rextmp suelto y un error en inglés).
fn reemplazar(tmp: &Path, ruta: &Path) -> Result<(), String> {
    let mut ultimo = String::new();
    for _ in 0..5 {
        match fs::rename(tmp, ruta) {
            Ok(()) => return Ok(()),
            Err(e) => ultimo = e.to_string(),
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let _ = fs::remove_file(tmp);
    Err(format!("No pude escribir el guardado porque otro programa (seguramente el juego) lo está usando. Cierra el juego y prueba otra vez. ({ultimo})"))
}

fn perfil_de(carpeta: &str) -> Result<(std::path::PathBuf, perfiles::Perfil), String> {
    match paquete(carpeta)? {
        Paquete::Perfil(d, p) => Ok((d, p)),
        _ => Err("Este juego no tiene un perfil propio en REX".into()),
    }
}

/// Carpeta del juego para el perfil: casi todos guardan dentro de ella; GTA V guarda en Documentos.
fn carpeta_para<'a>(p: perfiles::Perfil, carpeta: &'a str, dir: &'a Path) -> Option<&'a Path> {
    if p.es_gtav() { Some(Path::new(carpeta)) } else { dir.parent() }
}

/// El valor que el jugador veía en cada dato que va a cambiar tiene que seguir ahí
/// (XML e INI se identifican por su número de orden: si no, se cambiaría OTRO dato).
fn comprobar_vistos(
    f: &perfiles::Ficha,
    cambios: &std::collections::HashMap<String, f64>,
    vistos: &std::collections::HashMap<String, f64>,
) -> Result<(), String> {
    for k in cambios.keys() {
        let Some(visto) = vistos.get(k) else { continue };
        let ahora = f.secciones.iter().flat_map(|s| &s.campos).find(|c| &c.clave == k).map(|c| c.valor);
        if ahora.is_none_or(|a| (a - visto).abs() > (visto.abs() * 1e-9).max(1e-6)) {
            return Err("El juego volvió a guardar y los datos cambiaron: vuelvo a leerla. No toqué nada.".into());
        }
    }
    Ok(())
}

/// Ficha del perfil de un juego concreto (Planet Lust, Price for Freedom…).
pub fn cheats_ficha_sync(carpeta: String, archivo: String) -> Result<perfiles::Ficha, String> {
    if let Paquete::Unity(j) = paquete(&carpeta)? {
        return unity::ficha(&j, &archivo);
    }
    if let Paquete::Viejo(dir, _) = paquete(&carpeta)? {
        let v = rpg_viejos::ficha(&fs::read(ruta_vieja(&dir, &archivo)?).map_err(|e| e.to_string())?, &dir)?;
        let t = |v: &serde_json::Value| v.as_str().unwrap_or("").to_string();
        let secciones = v["secciones"].as_array().into_iter().flatten().map(|s| perfiles::Seccion {
            titulo: t(&s["titulo"]),
            explica: t(&s["explica"]),
            campos: s["campos"].as_array().into_iter().flatten().map(|c| perfiles::Campo {
                clave: t(&c["clave"]),
                nombre: t(&c["nombre"]),
                valor: c["valor"].as_f64().unwrap_or(0.0),
                min: c["min"].as_f64().unwrap_or(0.0),
                max: c["max"].as_f64().unwrap_or(0.0),
                entero: c["entero"].as_bool().unwrap_or(true),
            }).collect(),
        }).collect();
        return Ok(perfiles::Ficha { perfil: "rpgviejo".into(), secciones: unity::con_comunes(secciones) });
    }
    if let Paquete::Renpy(dir) = paquete(&carpeta)? {
        return renpy::ficha(&fs::read(ruta_guardado(&dir, &archivo)?).map_err(|e| e.to_string())?);
    }
    if let Paquete::RpgMaker(..) = paquete(&carpeta)? {
        return Ok(facil::ficha(&cheats_leer_sync(carpeta, archivo)?));
    }
    let (dir, p) = perfil_de(&carpeta)?;
    let ruta = ruta_guardado(&dir, &archivo)?;
    perfiles::leer(p, &fs::read(&ruta).map_err(|e| e.to_string())?, carpeta_para(p, &carpeta, &dir))
}

pub fn cheats_ficha_guardar_sync(
    app: tauri::AppHandle,
    carpeta: String,
    archivo: String,
    cambios: std::collections::HashMap<String, f64>,
    vistos: Option<std::collections::HashMap<String, f64>>,
) -> Result<Resultado, String> {
    // Antes de escribir se relee la partida: si el juego guardó mientras tanto, no se toca.
    if let Some(vistos) = &vistos {
        comprobar_vistos(&cheats_ficha_sync(carpeta.clone(), archivo.clone())?, &cambios, vistos)?;
    }
    if let Paquete::Unity(j) = paquete(&carpeta)? {
        let firma = unity::aviso_firma(&j, &archivo);
        let (hecho, copia, ruta) = unity::guardar(&j, &archivo, &cambios)?;
        if let Some(r) = &ruta {
            anotar_cheat(&app, &carpeta, &archivo, r, &copia, &hecho);
        }
        return Ok(Resultado {
            cambios: hecho,
            copia: copia.file_name().unwrap().to_string_lossy().into_owned(),
            aviso: firma.into_iter().chain(aviso_juego(&carpeta)).reduce(|a, b| format!("{a} {b}")),
        });
    }
    if let Paquete::RpgMaker(..) = paquete(&carpeta)? {
        let cambios = facil::cambios(&cheats_leer_sync(carpeta.clone(), archivo.clone())?, &cambios);
        return cheats_guardar_sync(app, carpeta, archivo, cambios);
    }
    let (dir, ruta, nuevo, hecho) = if let Paquete::Viejo(dir, _) = paquete(&carpeta)? {
        let ruta = ruta_vieja(&dir, &archivo)?;
        let (nuevo, hecho) = rpg_viejos::aplicar(&fs::read(&ruta).map_err(|e| e.to_string())?, &cambios, &dir)?;
        (dir, ruta, nuevo, hecho)
    } else if let Paquete::Renpy(dir) = paquete(&carpeta)? {
        let ruta = ruta_guardado(&dir, &archivo)?;
        let (nuevo, hecho) = renpy::aplicar(&fs::read(&ruta).map_err(|e| e.to_string())?, &cambios)?;
        (dir, ruta, nuevo, hecho)
    } else {
        let (dir, p) = perfil_de(&carpeta)?;
        let ruta = ruta_guardado(&dir, &archivo)?;
        let bytes = fs::read(&ruta).map_err(|e| e.to_string())?;
        let (nuevo, hecho) = perfiles::aplicar(p, &bytes, &cambios, carpeta_para(p, &carpeta, &dir))?;
        (dir, ruta, nuevo, hecho)
    };
    if hecho.is_empty() {
        return Err("No hay cambios que guardar".into());
    }
    let copia = rpgmaker::copia(&dir, &ruta)?;
    let tmp = ruta.with_extension("rextmp");
    escribir_tmp(&tmp, &nuevo)?;
    reemplazar(&tmp, &ruta)?;
    anotar_cheat(&app, &carpeta, &archivo, &ruta, &copia, &hecho);
    Ok(Resultado {
        cambios: hecho,
        copia: copia.file_name().unwrap().to_string_lossy().into_owned(),
        aviso: match (aviso_juego(&carpeta), renpy::firmada(&nuevo)) {
            (a, true) => Some(format!("{}Este juego firma sus partidas: al cargarla puede preguntar si confías en ella. Di que sí.", a.map(|a| a + " ").unwrap_or_default())),
            (a, _) => a,
        },
    })
}

/// Pone la copia en su sitio y la quita de la lista. Igual que al guardar: primero al lado y
/// luego se cambia, así nunca queda una partida a medias.
fn volver_a_copia(copia: &Path, ruta: &Path) -> Result<(), String> {
    let tmp = ruta.with_extension("rextmp");
    escribir_tmp(&tmp, &fs::read(copia).map_err(|e| e.to_string())?)?;
    reemplazar(&tmp, ruta)?;
    fs::remove_file(copia).map_err(|e| e.to_string())
}

/// Vuelve a poner la copia más reciente del guardado.
#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn cheats_deshacer(app: tauri::AppHandle, carpeta: String, archivo: String) -> Result<String, String> {
    let save = match paquete(&carpeta)? {
        Paquete::RpgMaker(s, _) => s,
        Paquete::Perfil(d, _) | Paquete::Renpy(d) => d,
        Paquete::Viejo(d, _) => ruta_vieja(&d, &archivo).map(|_| d)?,
        Paquete::Unity(j) if archivo == unity::PREFS => return unity::deshacer_prefs(&j),
        Paquete::Unity(j) => unity::ruta(&j, &archivo)?.parent().ok_or("Ruta no válida")?.to_path_buf(),
    };
    // En Unity y otros motores el nombre trae su carpeta («ll/partidas/uno.json»).
    let nombre = archivo.rsplit('/').next().unwrap_or(&archivo);
    let ruta = ruta_guardado(&save, nombre)?;
    let c = rpgmaker::ultima_copia(&save, nombre).ok_or("No hay copias de este guardado")?;
    // Historial: copia de lo actual en rex_copias/historial (no afecta a «Deshacer último»).
    if let Ok(actual) = crate::historial::nucleo::copiar(&ruta) {
        crate::historial::anotar(
            &app,
            crate::historial::Nueva {
                tipo: "cheat",
                carpeta: carpeta.clone(),
                resumen: format!("{archivo}: vuelta al guardado anterior (Deshacer último)"),
                detalles: vec![],
                reversa: crate::historial::Reversa::Archivos {
                    copias: vec![crate::historial::Copia {
                        archivo: ruta.display().to_string(),
                        copia: actual.display().to_string(),
                    }],
                },
            },
        );
    }
    volver_a_copia(&c, &ruta)?;
    Ok("El guardado volvió a como estaba antes del último cambio.".into())
}

#[tauri::command]
pub async fn cheats_ficha(carpeta: String, archivo: String) -> Result<perfiles::Ficha, String> {
    tauri::async_runtime::spawn_blocking(move || cheats_ficha_sync(carpeta, archivo))
        .await
        .map_err(|e| format!("Fallo interno: {e}"))?
}

/// Misiones de la partida (de momento Price for Freedom): hechas, en curso y qué falta.
#[tauri::command]
pub async fn cheats_misiones(carpeta: String, archivo: String) -> Result<misiones::Informe, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let (dir, p) = perfil_de(&carpeta)?;
        if p != perfiles::Perfil::PriceForFreedom {
            return Err("Las misiones de momento solo funcionan con Price for Freedom".into());
        }
        let ruta = ruta_guardado(&dir, &archivo)?;
        let estado = perfiles::estado_pff(&fs::read(&ruta).map_err(|e| e.to_string())?)?;
        Ok(misiones::informe(&estado))
    })
    .await
    .map_err(|e| format!("Fallo interno: {e}"))?
}

#[tauri::command]
pub async fn cheats_ficha_guardar(app: tauri::AppHandle, carpeta: String, archivo: String, cambios: std::collections::HashMap<String, f64>, vistos: Option<std::collections::HashMap<String, f64>>) -> Result<Resultado, String> {
    tauri::async_runtime::spawn_blocking(move || cheats_ficha_guardar_sync(app, carpeta, archivo, cambios, vistos))
        .await
        .map_err(|e| format!("Fallo interno: {e}"))?
}

#[cfg(test)]
mod pruebas_vistos {
    use super::*;

    #[test]
    fn si_el_valor_visto_cambio_no_se_toca() {
        let campo = perfiles::Campo { clave: "x:0".into(), nombre: "Gold".into(), valor: 100.0, min: 0.0, max: 9.0, entero: true };
        let f = perfiles::Ficha { perfil: "x".into(), secciones: vec![perfiles::Seccion { titulo: "a".into(), explica: String::new(), campos: vec![campo] }] };
        let m = |k: &str, v: f64| std::collections::HashMap::from([(k.to_string(), v)]);
        assert!(comprobar_vistos(&f, &m("x:0", 999.0), &m("x:0", 100.0)).is_ok());
        assert!(comprobar_vistos(&f, &m("x:0", 999.0), &m("x:0", 90.0)).is_err());
        assert!(comprobar_vistos(&f, &m("x:5", 999.0), &m("x:5", 100.0)).is_err());
    }
}
