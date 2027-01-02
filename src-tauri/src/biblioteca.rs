//! Biblioteca de juegos: guarda la lista en biblioteca.json (carpeta de datos de REX),
//! busca el .exe, una portada y el motor de cada juego, y lleva el tiempo jugado.

use crate::motores;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Juego {
    pub id: String,
    pub nombre: String,
    pub carpeta: String,
    pub exe: Option<String>,
    pub motor: Option<String>,
    pub sigla: Option<String>,
    /// Portada como imagen incrustada (data:image/png;base64,...).
    pub portada: Option<String>,
    pub agregado: u64,
    pub ultima_vez: Option<u64>,
    pub minutos_jugados: u64,
    pub favorito: bool,
    /// normal | equilibrado | maximo | extremo | potencia (v0.39, Potencia máxima)
    pub acelerador: String,
    /// Tecnologías que el jugador quiere usar con este juego (ver TECNOLOGIAS).
    #[serde(default)]
    pub tecnologias: Vec<String>,
    /// true si la portada la eligió el jugador (no se cambia sola).
    #[serde(default)]
    pub portada_propia: bool,
    /// De qué tienda vino (v0.38): "steam:<appid>", "gog:<id>", "epic:<AppName>" o "rockstar:<título>".
    #[serde(default)]
    pub tienda: Option<String>,
    /// Qué juego es según su tienda (nombre real, español oficial): ver identificar.rs.
    #[serde(default)]
    pub ficha: Option<crate::identificar::Ficha>,
    /// Cómo va el jugador: "" (sin marcar) o uno de PROGRESOS.
    #[serde(default)]
    pub progreso: String,
}

pub const PROGRESOS: &[&str] = &["", "porjugar", "jugando", "pausa", "terminado"];

/// Tecnologías que se pueden marcar por juego.
pub const TECNOLOGIAS: &[&str] = &["magpie", "lossless", "optiscaler", "rsr", "afmf", "hypr", "antilag", "chill", "unity_900", "unity_720", "dx11_unity", "dx11_unreal", crate::herramientas::japones::MARCA];

/// Candado para que dos acciones no escriban el archivo a la vez.
pub struct Estado(pub Mutex<()>);

pub fn ahora() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn archivo(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| format!("No pude crear {}: {e}", dir.display()))?;
    Ok(dir.join("biblioteca.json"))
}

pub fn leer(app: &AppHandle) -> Result<Vec<Juego>, String> {
    let ruta = archivo(app)?;
    match fs::read_to_string(&ruta) {
        Ok(t) => serde_json::from_str(&t).or_else(|e| {
            // Si está dañado, probar con la copia anterior antes de rendirse.
            fs::read_to_string(ruta.with_extension("json.bak"))
                .ok()
                .and_then(|b| serde_json::from_str(&b).ok())
                .ok_or(format!("biblioteca.json está dañado ({e}) y la copia .bak tampoco sirve"))
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        // Cualquier otro error (antivirus, OneDrive, permisos): no fingir que está vacía.
        Err(e) => Err(format!("No pude leer biblioteca.json: {e}. Cierra lo que lo esté usando y vuelve a intentarlo.")),
    }
}

/// Escribe primero en .tmp y luego reemplaza, con copia .bak del anterior.
pub fn escribir(app: &AppHandle, juegos: &[Juego]) -> Result<(), String> {
    let ruta = archivo(app)?;
    let tmp = ruta.with_extension("json.tmp");
    let texto = serde_json::to_string_pretty(juegos).map_err(|e| e.to_string())?;
    fs::write(&tmp, texto).map_err(|e| e.to_string())?;
    // Solo copiar a .bak si el archivo actual está sano.
    if fs::read_to_string(&ruta)
        .ok()
        .is_some_and(|t| serde_json::from_str::<Vec<Juego>>(&t).is_ok())
    {
        let _ = fs::copy(&ruta, ruta.with_extension("json.bak"));
    }
    fs::rename(&tmp, &ruta).map_err(|e| e.to_string())
}

/// .exe que no son el juego (desinstaladores, reportes de error, etc.).
const NO_JUEGO: &[&str] = &[
    "unins",
    "unitycrashhandler",
    "notification_helper",
    "vc_redist",
    "dxsetup",
    "dxwebsetup",
    "launcherpatcher",
    "zsync",
];

/// Nombres exactos (sin .exe) que no son el juego. Exactos para no perder «CrashBandicoot.exe»
/// o «SetupWizardRPG.exe»: antes se descartaba todo lo que empezara por «crash»/«setup»/«config».
const NO_JUEGO_EXACTO: &[&str] = &[
    "crashreporter", "crashpad_handler", "crashhandler", "crashhandler64", "crashsender", "crashreportclient",
    "setup", "config", "configtool", "python", "pythonw",
];

fn no_es_juego(nombre: &str) -> bool {
    let raiz = nombre.rsplit_once('.').map_or(nombre, |(r, _)| r);
    NO_JUEGO.iter().any(|n| nombre.starts_with(n)) || NO_JUEGO_EXACTO.contains(&raiz)
}

/// En Windows solo .exe. CAZU (Linux): también juegos nativos de Linux
/// (.x86_64, .x86, .sh, .AppImage); los .exe se abren con Wine.
fn es_ejecutable(nombre: &str) -> bool {
    if nombre.ends_with(".exe") {
        return true;
    }
    cfg!(target_os = "linux")
        && [".x86_64", ".x86", ".sh", ".appimage"].iter().any(|e| nombre.ends_with(e))
}

fn exes_de(dir: &Path, candidatos: &mut Vec<(u64, PathBuf)>) {
    if let Ok(rd) = fs::read_dir(dir) {
        for e in rd.flatten() {
            let p = e.path();
            let nombre = p
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if es_ejecutable(&nombre) && !no_es_juego(&nombre) {
                let tam = e.metadata().map(|m| m.len()).unwrap_or(0);
                candidatos.push((tam, p));
            }
        }
    }
}

pub(crate) fn buscar_exe(carpeta: &Path) -> Option<String> {
    if let Some(p) = crate::rockstar::exe_de(carpeta) {
        return Some(p.to_string_lossy().into_owned());
    }
    let mut candidatos: Vec<(u64, PathBuf)> = Vec::new();
    exes_de(carpeta, &mut candidatos);
    if candidatos.is_empty() {
        // a veces el juego viene dentro de una subcarpeta al descomprimir
        if let Ok(rd) = fs::read_dir(carpeta) {
            for e in rd.flatten().filter(|e| e.path().is_dir()) {
                exes_de(&e.path(), &mut candidatos);
            }
        }
    }
    // Game.exe / nombre de la carpeta primero; si no, el más grande.
    let carpeta_nombre = carpeta
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    candidatos.sort_by_key(|(tam, p)| {
        let n = p
            .file_stem()
            .map(|n| n.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        let preferido =
            n == "game" || carpeta_nombre.starts_with(&n) || n.starts_with(&carpeta_nombre);
        // En Linux, lo que corre solo (.sh, .x86_64) va antes que el .exe, que pide Wine.
        let ajeno = cfg!(target_os = "linux") && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("exe"));
        (!preferido, ajeno, u64::MAX - tam)
    });
    candidatos
        .first()
        .map(|(_, p)| p.to_string_lossy().into_owned())
}

/// Busca una imagen que sirva de portada (título de RPG Maker, icono, etc.).
pub(crate) fn buscar_portada(carpeta: &Path) -> Option<String> {
    const RUTAS: &[&str] = &[
        "cover.png",
        "cover.jpg",
        "www/img/titles1",
        "img/titles1",
        "game/gui/main_menu.png",
        "game/gui/title.png",
        "www/icon/icon.png",
        "icon/icon.png",
        "game/gui/window_icon.png",
        "icon.png",
    ];
    let bases: Vec<PathBuf> = std::iter::once(carpeta.to_path_buf())
        .chain(
            fs::read_dir(carpeta)
                .into_iter()
                .flatten()
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.is_dir()),
        )
        .collect();
    for base in &bases {
        for r in RUTAS {
            let p = base.join(r);
            let archivo = if p.is_dir() {
                fs::read_dir(&p)
                    .ok()?
                    .flatten()
                    .map(|e| e.path())
                    .find(|f| {
                        matches!(
                            f.extension()
                                .and_then(|x| x.to_str())
                                .map(str::to_lowercase)
                                .as_deref(),
                            Some("png" | "jpg")
                        )
                    })
            } else if p.is_file() {
                Some(p)
            } else {
                None
            };
            if let Some(f) = archivo {
                if let Ok(datos) = fs::read(&f) {
                    if datos.len() < 3_000_000 && !datos.is_empty() {
                        let tipo = if f.extension().map(|e| e == "jpg").unwrap_or(false) {
                            "jpeg"
                        } else {
                            "png"
                        };
                        return Some(format!(
                            "data:image/{tipo};base64,{}",
                            base64::engine::general_purpose::STANDARD.encode(&datos)
                        ));
                    }
                }
            }
        }
    }
    None
}

pub(crate) fn crear_juego(carpeta: &Path) -> Result<Juego, String> {
    let deteccion = motores::detectar(carpeta)?;
    let principal = deteccion.resultados.into_iter().next();
    let exe = buscar_exe(carpeta);
    if principal.is_none() && exe.is_none() {
        return Err(format!(
            "{} no parece la carpeta de un juego (no hay .exe ni motor conocido)",
            carpeta.display()
        ));
    }
    let nombre = carpeta
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Juego".into());
    Ok(Juego {
        id: format!(
            "{:x}",
            ahora()
                ^ (nombre.len() as u64) << 20
                ^ carpeta
                    .to_string_lossy()
                    .bytes()
                    .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64))
        ),
        nombre: limpiar_nombre(&nombre),
        carpeta: carpeta.to_string_lossy().into_owned(),
        exe,
        motor: principal.as_ref().map(|r| r.motor.clone()),
        sigla: principal.as_ref().map(|r| r.sigla.clone()),
        portada: buscar_portada(carpeta),
        agregado: ahora(),
        ultima_vez: None,
        minutos_jugados: 0,
        favorito: false,
        acelerador: "equilibrado".into(),
        tecnologias: vec![],
        portada_propia: false,
        tienda: None,
        ficha: None,
        progreso: String::new(),
    })
}

/// "PriceForFreedom_39_8_Windows (1)" -> "Price For Freedom"
pub(crate) fn limpiar_nombre(n: &str) -> String {
    let base = n.split(['_', '-', '(']).next().unwrap_or(n).trim();
    let mut salida = String::new();
    let mut anterior_minuscula = false;
    for c in base.chars() {
        if c.is_uppercase() && anterior_minuscula {
            salida.push(' ');
        }
        anterior_minuscula = c.is_lowercase();
        salida.push(c);
    }
    if salida.is_empty() {
        n.to_string()
    } else {
        salida
    }
}

#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn biblioteca_listar(
    app: AppHandle,
    estado: tauri::State<Estado>,
) -> Result<Vec<Juego>, String> {
    let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
    leer(&app)
}

#[tauri::command]
pub async fn biblioteca_agregar(app: AppHandle, carpeta: String) -> Result<Juego, String> {
    let juego = tauri::async_runtime::spawn_blocking(move || crear_juego(Path::new(&carpeta)))
        .await
        .map_err(|e| e.to_string())??;
    let estado = app.state::<Estado>();
    let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
    let mut juegos = leer(&app)?;
    if let Some(j) = juegos
        .iter()
        .find(|j| j.carpeta.eq_ignore_ascii_case(&juego.carpeta))
    {
        return Err(format!("«{}» ya está en tu biblioteca", j.nombre));
    }
    juegos.push(juego.clone());
    escribir(&app, &juegos)?;
    Ok(juego)
}

/// Revisa cada subcarpeta de una carpeta (por ejemplo S:\jogos) y agrega los juegos nuevos.
#[tauri::command]
pub async fn biblioteca_escanear(app: AppHandle, carpeta: String) -> Result<Vec<Juego>, String> {
    let nuevos = tauri::async_runtime::spawn_blocking(move || {
        let mut v = Vec::new();
        for e in fs::read_dir(&carpeta).map_err(|e| e.to_string())?.flatten() {
            if e.path().is_dir() {
                if let Ok(j) = crear_juego(&e.path()) {
                    v.push(j);
                }
            }
        }
        Ok::<_, String>(v)
    })
    .await
    .map_err(|e| e.to_string())??;
    let estado = app.state::<Estado>();
    let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
    let mut juegos = leer(&app)?;
    let agregados: Vec<Juego> = nuevos
        .into_iter()
        .filter(|n| {
            !juegos
                .iter()
                .any(|j| j.carpeta.eq_ignore_ascii_case(&n.carpeta))
        })
        .collect();
    juegos.extend(agregados.iter().cloned());
    escribir(&app, &juegos)?;
    Ok(agregados)
}

#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn biblioteca_quitar(
    app: AppHandle,
    estado: tauri::State<Estado>,
    id: String,
) -> Result<(), String> {
    let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
    let mut juegos = leer(&app)?;
    juegos.retain(|j| j.id != id);
    escribir(&app, &juegos)?;
    crate::arte_pc::olvidar(&app, &id);
    Ok(())
}

/// Cambia favorito o el perfil del acelerador de un juego.
#[tauri::command(async)] // fuera del hilo de la ventana: leer disco o procesos no la congela
pub fn biblioteca_editar(
    app: AppHandle,
    estado: tauri::State<Estado>,
    id: String,
    favorito: Option<bool>,
    acelerador: Option<String>,
    tecnologias: Option<Vec<String>>,
    portada: Option<String>,
    nombre: Option<String>,
    // true = es la misma portada, solo más pequeña (la interfaz achica las automáticas
    // gigantes): no la marca como elegida por el usuario.
    miniatura: Option<bool>,
    progreso: Option<String>,
) -> Result<Juego, String> {
    let _g = estado.0.lock().unwrap_or_else(|e| e.into_inner());
    let mut juegos = leer(&app)?;
    let j = juegos
        .iter_mut()
        .find(|j| j.id == id)
        .ok_or("Ese juego ya no está en la biblioteca")?;
    if let Some(f) = favorito {
        j.favorito = f;
    }
    // Renombrar (mejorador v0.36): solo el nombre que se ve en REX; no toca archivos.
    if let Some(n) = nombre {
        let n = n.trim();
        if n.is_empty() || n.chars().count() > 120 {
            return Err("El nombre debe tener entre 1 y 120 letras".into());
        }
        j.nombre = n.to_string();
    }
    if let Some(a) = acelerador {
        if !["normal", "equilibrado", "maximo", "extremo", "potencia"].contains(&a.as_str()) {
            return Err("Perfil de acelerador desconocido".into());
        }
        j.acelerador = a;
    }
    if let Some(p) = progreso {
        if !PROGRESOS.contains(&p.as_str()) {
            return Err("Estado del juego desconocido".into());
        }
        j.progreso = p;
    }
    if let Some(t) = tecnologias {
        if let Some(x) = t.iter().find(|x| !TECNOLOGIAS.contains(&x.as_str()) && !crate::ventana_juego::MARCAS.contains(&x.as_str())) {
            return Err(format!("Tecnología desconocida: {x}"));
        }
        j.tecnologias = t;
        j.tecnologias.dedup();
        crate::ventana_juego::cambiar(&id, &j.tecnologias);
    }
    if let Some(p) = portada {
        if p.is_empty() {
            // Volver a la portada automática del juego.
            j.portada = buscar_portada(Path::new(&j.carpeta));
            j.portada_propia = false;
        } else {
            if !p.starts_with("data:image/") || !p.get(..60).unwrap_or(&p).contains(";base64,") {
                return Err("La portada debe ser una imagen".into());
            }
            if p.len() > 12 * 1024 * 1024 {
                return Err("La imagen es muy grande (máximo unos 8 MB)".into());
            }
            j.portada = Some(p);
            if miniatura != Some(true) {
                j.portada_propia = true;
            }
        }
    }
    let copia = j.clone();
    escribir(&app, &juegos)?;
    Ok(copia)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn crash_bandicoot_si_es_juego() {
        assert!(!no_es_juego("crashbandicoot.exe") && !no_es_juego("setupwizardrpg.exe"));
        assert!(no_es_juego("crashreporter.exe") && no_es_juego("setup.exe") && no_es_juego("unins000.exe"));
    }

    #[test]
    fn nombres_legibles() {
        assert_eq!(
            limpiar_nombre("PriceForFreedom_39_8_Windows (1)"),
            "Price For Freedom"
        );
        assert_eq!(
            limpiar_nombre("WitchHunter-0.27exSopasCodearcT-pc"),
            "Witch Hunter"
        );
        assert_eq!(limpiar_nombre("Forestia"), "Forestia");
    }

    /// $env:REX_CARPETA="S:\jogos"; cargo test juegos_reales -- --ignored --nocapture
    #[test]
    #[ignore]
    fn juegos_reales() {
        let raiz = std::env::var("REX_CARPETA").expect("pon REX_CARPETA");
        for e in fs::read_dir(raiz).unwrap().flatten() {
            match crear_juego(&e.path()) {
                Ok(j) => println!(
                    "{} | {:?} | {:?} | portada: {}",
                    j.nombre,
                    j.motor,
                    j.exe,
                    j.portada.map(|p| p.len()).unwrap_or(0)
                ),
                Err(err) => println!("ERROR {err}"),
            }
        }
    }

    #[test]
    fn elige_el_exe_del_juego() {
        let base = std::env::temp_dir()
            .join("rex_pruebas_biblio")
            .join("MiJuego");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        fs::write(base.join("unins000.exe"), vec![0u8; 5000]).unwrap();
        fs::write(base.join("UnityCrashHandler64.exe"), vec![0u8; 9000]).unwrap();
        fs::write(base.join("MiJuego.exe"), vec![0u8; 100]).unwrap();
        assert!(buscar_exe(&base).unwrap().ends_with("MiJuego.exe"));
    }
}
