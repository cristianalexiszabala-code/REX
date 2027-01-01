//! Traducción de juegos.
//! 1) Saca los textos del juego.  2) Busca cada uno en la memoria de traducción.
//! 3) Envía los que faltan por lotes, valida LÍNEA POR LÍNEA y guarda las buenas al instante.
//! 4) Reintenta solo las que fallan (máx. 2 veces, luego una por una).
//! 5) "Aplicar" escribe el juego con copia de seguridad; "Deshacer" la restaura.

pub mod ajuste;
pub mod alicesoft;
pub mod alicesoft_fuente;
pub mod calidad;
pub mod compartidas;
pub mod corregir;
pub mod filtro;
pub mod godot;
pub mod gustos;
pub mod guiones;
pub mod kag;
pub mod literales;
pub mod lotes;
pub mod memoria;
pub mod parche;
pub mod pistas;
pub mod plugins_texto;
pub mod reaplicar;
pub mod novelas;
pub mod proteccion;
pub mod proveedores;
pub mod renpy;
pub mod rpgmaker;
pub mod rpgviejo;
pub mod xp3;
pub mod unity;
pub mod wolf;
#[cfg(test)]
mod pruebas_lotes;

use memoria::Memoria;
use proveedores::{Config, Fallo};
use serde::Serialize;
use std::collections::BTreeMap;
use rex_parche_nucleo::empaquetado;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex as StdMutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager};

/// Escritura segura de archivos del juego: escribe «<nombre>.rex-tmp» y luego lo renombra encima.
/// Si REX se cierra o se va la luz a mitad, el archivo original queda entero.
pub(crate) fn escribir_seguro(destino: &Path, datos: impl AsRef<[u8]>) -> std::io::Result<()> {
    let mut nombre = destino.file_name().unwrap_or_default().to_os_string();
    nombre.push(".rex-tmp");
    let tmp = destino.with_file_name(nombre);
    fs::write(&tmp, datos)?;
    fs::rename(&tmp, destino).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// Igual que `escribir_seguro`, pero con un mensaje que dice la causa real si falla.
pub(crate) fn escribir_juego(destino: &Path, datos: impl AsRef<[u8]>) -> Result<(), String> {
    escribir_seguro(destino, datos).map_err(|e| format!("No pude escribir {}: {}", destino.display(), por_que(&e)))
}

/// Explica en palabras simples por qué Windows no dejó escribir.
pub(crate) fn por_que(e: &std::io::Error) -> String {
    match e.kind() {
        std::io::ErrorKind::PermissionDenied => format!(
            "Windows no dejó escribir ({e}). Puede ser: el juego está en «Archivos de programa» (abre REX como administrador), \
             la protección «Acceso controlado a carpetas» de Windows (permite REX en Seguridad de Windows), \
             archivos de solo lectura, o el juego abierto (ciérralo)."
        ),
        std::io::ErrorKind::StorageFull => format!("El disco está lleno ({e})."),
        _ => format!("{e}. ¿El juego está abierto? Ciérralo y prueba otra vez."),
    }
}

pub struct Control {
    pub cancelar: AtomicBool,
    pub pausa: AtomicBool,
    pub corriendo: AtomicBool,
    /// Traducción de prueba: solo los primeros N textos del juego (0 = todos).
    pub prueba: std::sync::atomic::AtomicUsize,
}
impl Default for Control {
    fn default() -> Self {
        Control {
            cancelar: AtomicBool::new(false),
            pausa: AtomicBool::new(false),
            corriendo: AtomicBool::new(false),
            prueba: std::sync::atomic::AtomicUsize::new(0),
        }
    }
}

#[derive(Serialize, Clone, Default)]
pub struct Progreso {
    total: usize,
    hechas: usize,
    desde_memoria: usize,
    fallidas: usize,
    reintentos: usize,
    frases_por_segundo: f64,
    segundos_restantes: Option<u64>,
    /// Algunas líneas recién traducidas para mostrarlas en pantalla.
    muestras: Vec<(String, String)>,
    mensaje: String,
    terminado: bool,
    /// El usuario la canceló: no está completa.
    cancelado: bool,
    /// Fue una prueba con el comienzo del juego.
    prueba: bool,
}

/// "Consola" en vivo: líneas de lo que va pasando y avance de descargas.
/// Sin ventana (en las pruebas) se imprime en la terminal.
type Salida = Arc<dyn Fn(&str, serde_json::Value) + Send + Sync>;
static SALIDA: LazyLock<StdMutex<Option<Salida>>> = LazyLock::new(Default::default);

fn conectar_consola(app: &AppHandle) {
    let app = app.clone();
    *SALIDA.lock().unwrap() = Some(Arc::new(move |ev, v| {
        let _ = app.emit(ev, v);
    }));
}

pub fn consola(texto: impl Into<String>) {
    let texto = texto.into();
    match SALIDA.lock().unwrap().clone() {
        Some(f) => f("traduccion-consola", serde_json::json!({ "texto": texto })),
        None => println!("[consola] {texto}"),
    }
}

/// Avance de la descarga de un modelo (traductor sin IA).
pub fn descarga(que: &str, hechos: u64, total: Option<u64>, listo: bool) {
    if let Some(f) = SALIDA.lock().unwrap().clone() {
        f(
            "traduccion-descarga",
            serde_json::json!({ "que": que, "hechos": hechos, "total": total, "listo": listo }),
        );
    }
}

fn corto(t: &str) -> String {
    let t = t.replace('\n', " ");
    if t.chars().count() > 60 {
        format!("{}…", t.chars().take(60).collect::<String>())
    } else {
        t
    }
}

pub(crate) fn ruta_memoria(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.join("memoria_traduccion.sqlite"))
}

/// Dónde se anotan los archivos que escribió cada traducción (ver reaplicar.rs).
fn ruta_huellas(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(ruta_memoria(app)?.with_file_name("traduccion_huellas.json"))
}

/// Un juego que REX sabe traducir.
pub enum Juego {
    /// RPG Maker MV/MZ: la carpeta data.
    Rpg(PathBuf),
    /// AliceSoft System 4 (Evenicle y su saga, Rance…): el .ain y sus fuentes.
    Alice(alicesoft::Juego),
    /// RPG Maker XP, VX, VX Ace, 2000 y 2003 (con rvpacker-txt-rs-lib).
    Viejo(rpgviejo::Juego),
    /// Ren'Py: la carpeta game/ (la traducción va aparte, sin tocar el juego).
    RenPy(renpy::Juego),
    /// Novelas con guiones KAG: TyranoScript (carpeta, package.nw o app.asar) y Kirikiri (.xp3).
    Novela(novelas::Juego),
    /// Wolf RPG Editor: Data/ desempacada (mapas .mps y CommonEvent.dat).
    Wolf(wolf::Juego),
    /// Unity (Mono o IL2CPP): traducción en vivo con BepInEx + XUnity.AutoTranslator.
    Unity(unity::Juego),
    /// Godot 3 y 4: override.cfg + un guion al lado del juego; el .pck no se toca.
    Godot(godot::Juego),
}

/// El juego viene en un paquete que REX sabe abrir (.rgss3a, package.nw, un solo .exe).
/// RPG Maker XP/VX/Ace lee antes el paquete que Data/; los demás solo cuentan si no hay datos sueltos.
fn en_paquete(carpeta: &Path) -> Option<empaquetado::Paquete> {
    empaquetado::buscar(carpeta).filter(|p| p.clase == empaquetado::Clase::Rgss || suelto(&carpeta.to_string_lossy()).is_none())
}

/// Copias de lo que había antes de traducir: sobran cuando vuelve (o se renueva) el paquete entero.
fn borrar_copias(carpeta: &Path) {
    if let Some(d) = rpgmaker::carpeta_data(carpeta) {
        let _ = fs::remove_dir_all(respaldo_de(&d));
    }
    if rpgviejo::detectar(carpeta).is_some_and(|v| v.tiene_respaldo()) {
        let _ = fs::remove_dir_all(carpeta.join(rpgviejo::CARPETA_RESPALDO));
    }
}

fn juego_de(carpeta: &str) -> Result<Juego, String> {
    let c = Path::new(carpeta);
    if en_paquete(c).is_some() {
        return Err("Este juego trae sus datos empaquetados. Elígelo en Traducir y pulsa «Abrir el juego» para que REX pueda leerlo.".into());
    }
    if let Some(j) = suelto(carpeta) {
        return Ok(j);
    }
    if let Some(p) = rpgviejo::empaquetado(c) {
        return Err(format!("Este juego RPG Maker tiene sus datos en «{p}» con una protección que REX no conoce."));
    }
    // Si REX reconoce el motor, lo dice (así no parece un error de la carpeta).
    if let Some(m) = crate::motores::detectar(c).ok().and_then(|d| d.resultados.into_iter().next().filter(|r| !r.soporte)) {
        return Err(format!("Este juego es de {} ({}). REX ya reconoce ese motor, pero todavía no sabe traducirlo. Por ahora REX traduce RPG Maker (MV/MZ, VX Ace, VX, XP, 2000/2003), Ren'Py, TyranoScript, Kirikiri, Wolf RPG, Unity, Godot y AliceSoft.", m.motor, m.certeza));
    }
    Err("Por ahora REX traduce juegos RPG Maker (MV/MZ, VX Ace, VX, XP, 2000/2003), Ren'Py, TyranoScript, Kirikiri, Wolf RPG, Unity, Godot y AliceSoft (Evenicle, Rance…). No encontré los datos del juego en esa carpeta.".into())
}

/// El juego, si sus datos están a la vista en la carpeta.
fn suelto(carpeta: &str) -> Option<Juego> {
    let c = Path::new(carpeta);
    rpgmaker::carpeta_data(c).map(Juego::Rpg)
        .or_else(|| alicesoft::detectar(c).map(Juego::Alice))
        .or_else(|| rpgviejo::detectar(c).map(Juego::Viejo))
        .or_else(|| renpy::detectar(c).map(Juego::RenPy))
        .or_else(|| novelas::detectar(c).map(Juego::Novela))
        .or_else(|| wolf::detectar(c).map(Juego::Wolf))
        .or_else(|| unity::detectar(c).map(Juego::Unity))
        .or_else(|| godot::detectar(c).map(Juego::Godot))
}

/// Todas las líneas que se pueden traducir (con repetidas).
fn lineas(j: &Juego, origen: &str) -> Result<Vec<String>, String> {
    Ok(lineas_y_partes(j, origen)?.0)
}

/// Las líneas, cuántas hay de cada clase (RPG Maker) y los archivos que no se pudieron leer.
#[allow(clippy::type_complexity)]
fn lineas_y_partes(j: &Juego, origen: &str) -> Result<(Vec<String>, Vec<(String, usize)>, Vec<String>), String> {
    let mut secciones: Vec<&'static str> = Vec::new();
    let mut saltados = Vec::new();
    let textos = match j {
        Juego::Rpg(data) => {
            let (l, s) = rpgmaker::extraer_todo(data)?;
            saltados = s;
            secciones = l.iter().map(|l| l.seccion).collect();
            let mut v: Vec<String> = l.into_iter().map(|l| l.texto).collect();
            let plugins = plugins_texto::textos(data);
            secciones.resize(secciones.len() + plugins.len(), "Plugins");
            v.extend(plugins);
            v
        }
        Juego::Viejo(v) => {
            let l = v.lineas(origen)?;
            secciones = l.iter().map(|l| l.seccion).collect();
            l.into_iter().map(|l| l.texto).collect()
        }
        Juego::Alice(a) => a.textos()?.into_iter().filter(|t| alicesoft::traducible(t)).collect(),
        Juego::RenPy(r) => {
            let t = r.textos()?;
            if t.is_empty() {
                r.instalar()?;
                return Err("Este Ren'Py solo trae sus textos compilados. Ya le puse el lector de REX: abre el juego una vez hasta el menú principal, ciérralo y vuelve a elegirlo aquí.".into());
            }
            t
        }
        Juego::Novela(n) => n.textos()?,
        Juego::Wolf(w) => w.textos()?,
        Juego::Unity(u) => u.textos()?,
        Juego::Godot(g) => g.textos()?,
    };
    let partes = rpgmaker::SECCIONES
        .iter()
        .map(|s| (s.to_string(), secciones.iter().filter(|x| *x == s).count()))
        .filter(|x| x.1 > 0)
        .collect();
    Ok((textos, partes, saltados))
}

/// Textos únicos del juego, sin repetir.
fn textos_unicos(j: &Juego, origen: &str) -> Result<Vec<String>, String> {
    Ok(sin_repetir(lineas(j, origen)?))
}

fn sin_repetir(v: Vec<String>) -> Vec<String> {
    let mut vistos = std::collections::HashSet::new();
    v
        .into_iter()
        .filter(|t| vistos.insert(t.clone()))
        .collect()
}

/// Glosario y contexto del juego (en AliceSoft solo el glosario del usuario).
fn pistas_de(j: &Juego, carpeta: &Path, origen: &str) -> pistas::DelJuego {
    match j {
        Juego::Rpg(data) => rpgmaker::extraer(data)
            .map(|l| pistas::DelJuego::de_lineas(&l, carpeta))
            .unwrap_or_default(),
        Juego::Wolf(w) => pistas::DelJuego {
            terminos: w.nombres(),
            usuario: pistas::de_usuario(carpeta),
            ..Default::default()
        },
        Juego::Viejo(v) => v
            .lineas(origen)
            .map(|l| pistas::DelJuego::de_lineas(&l, carpeta))
            .unwrap_or_default(),
        Juego::Alice(_) | Juego::RenPy(_) | Juego::Novela(_) | Juego::Unity(_) | Juego::Godot(_) => pistas::DelJuego {
            usuario: pistas::de_usuario(carpeta),
            ..Default::default()
        },
    }
}

fn cliente_para(cfg: &Config) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(if cfg.tipo == "ollama" { 240 } else { 90 }))
        .build()
        .map_err(|e| e.to_string())
}

fn hay_respaldo(j: &Juego) -> bool {
    match j {
        Juego::Rpg(data) => respaldo_de(data).is_dir(),
        Juego::Alice(a) => a.tiene_respaldo(),
        Juego::Viejo(v) => v.tiene_respaldo(),
        Juego::RenPy(r) => r.traducido(),
        Juego::Novela(n) => n.traducido(),
        Juego::Wolf(w) => w.tiene_respaldo(),
        Juego::Unity(u) => u.tiene_respaldo(),
        Juego::Godot(g) => g.traducido(),
    }
}

#[derive(Serialize)]
pub struct Analisis {
    /// "RPG Maker" o "AliceSoft" (para mostrarlo en pantalla).
    motor: &'static str,
    lineas: usize,
    unicas: usize,
    ya_traducidas: usize,
    respaldo: bool,
    muestras: Vec<String>,
    /// Unity sin el traductor puesto: REX no toca el juego hasta que el usuario lo acepte.
    unity: Option<UnityAviso>,
    /// Wolf empacado o Kirikiri cifrado: REX necesita una herramienta y pide permiso antes.
    permiso: Option<Permiso>,
    /// Corrector de frases: None = motor sin él; false = traducido sin corrector; true = puesto.
    corregir: Option<bool>,
    tecla_corregir: &'static str,
    /// Cuántos textos de cada clase (RPG Maker; vacío en los demás motores).
    partes: Vec<(String, usize)>,
    /// Archivos de datos que no se pudieron leer.
    saltados: Vec<String>,
}

#[derive(Serialize)]
pub struct Permiso {
    texto: &'static str,
    boton: &'static str,
    pregunta: &'static str,
}

/// Análisis que solo pide permiso (no se ha tocado nada).
fn pedir(motor: &'static str, p: Permiso) -> Analisis {
    Analisis { motor, lineas: 0, unicas: 0, ya_traducidas: 0, respaldo: false, muestras: vec![], unity: None, permiso: Some(p), corregir: None, tecla_corregir: "", partes: vec![], saltados: vec![] }
}

#[derive(Serialize)]
pub struct UnityAviso {
    il2cpp: bool,
    /// Antitrampas que trae el juego (reglas de SteamDB): REX solo avisa, el usuario decide.
    antitrampas: Vec<String>,
}

#[tauri::command]
pub async fn traduccion_analizar(
    app: AppHandle,
    carpeta: String,
    origen: String,
    destino: String,
    // Unity: true = el usuario aceptó poner BepInEx + XUnity en el juego.
    instalar: Option<bool>,
) -> Result<Analisis, String> {
    let mem = ruta_memoria(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let raiz = Path::new(&carpeta);
        if let Some(p) = en_paquete(raiz) {
            if instalar != Some(true) {
                return Ok(pedir(empaquetado::motor(&p), Permiso {
                    texto: "Este juego guarda todos sus datos en un solo paquete. Para traducirlo (y usar trucos o mods), REX los saca a la carpeta del juego y aparta el paquete original en «REX_empacado». Ocupa más o menos lo mismo que el juego. «Deshacer» lo deja como estaba y no borra tus partidas.",
                    boton: "Abrir el juego",
                    pregunta: "¿Sacar los datos de este juego a su carpeta?\n\nCierra el juego antes. «Deshacer» lo deja como estaba.",
                }));
            }
            consola("Abriendo el paquete del juego…");
            // Tras una actualización, las copias de la versión vieja ya no valen.
            borrar_copias(raiz);
            let n = empaquetado::abrir(raiz, &p, &|n, t| if n % 100 == 0 { descarga("Abriendo el juego", n as u64, Some(t as u64), false) })?;
            descarga("Abriendo el juego", n as u64, Some(n as u64), true);
            consola(format!("Listo: saqué {n} archivos. El paquete original quedó en «{}».", empaquetado::CARPETA));
        }
        let juego = juego_de(&carpeta)?;
        if let Juego::Unity(u) = &juego {
            if !u.instalado() && instalar != Some(true) {
                // Analizar solo mira: no se descarga ni se pone nada sin permiso.
                let antitrampas = crate::motores::detectar(Path::new(&carpeta)).map(|d| d.antitrampas).unwrap_or_default();
                return Ok(Analisis {
                    motor: "Unity",
                    lineas: 0,
                    unicas: 0,
                    ya_traducidas: 0,
                    respaldo: false,
                    muestras: vec![],
                    unity: Some(UnityAviso { il2cpp: u.il2cpp, antitrampas }),
                    permiso: None,
                    corregir: None,
                    tecla_corregir: "",
                    partes: vec![],
                    saltados: vec![],
                });
            }
            // Pone (o reapunta) el traductor en vivo con los idiomas elegidos.
            u.preparar(&origen, &destino)?;
        }
        if let Juego::Godot(g) = &juego {
            if !g.instalado() && instalar != Some(true) {
                return Ok(pedir("Godot", Permiso {
                    texto: "Para traducir este juego, REX pone tres archivos pequeños junto a él y lo abre unos segundos sin ventana para leer todos sus textos. No cambia los archivos del juego y «Deshacer» los quita. Con REX abierto, lo que falte se traduce mientras juegas.",
                    boton: "Preparar el juego",
                    pregunta: "¿Preparar este juego para traducirlo?\n\nCierra el juego antes. REX lo abrirá un momento sin ventana para leer sus textos.",
                }));
            }
            g.preparar(&origen, &destino)?;
        }
        if let Juego::Wolf(w) = &juego {
            if w.empacado() {
                if instalar != Some(true) {
                    return Ok(pedir("Wolf RPG", Permiso {
                        texto: "Este juego trae sus datos empacados (Data.wolf). Para traducirlo, REX lo desempaca con UberWolf (programa libre, se baja de GitHub con huella comprobada) y aparta los .wolf en «REX_original». «Deshacer» los devuelve.",
                        boton: "Desempacar el juego",
                        pregunta: "¿Desempacar este juego con UberWolf?\n\nCierra el juego antes. «Deshacer» lo deja como estaba.",
                    }));
                }
                w.desempacar()?;
            }
        }
        if let Juego::Novela(novelas::Juego::Kirikiri(k)) = &juego {
            if let Some(extraer) = k.necesita_ayuda() {
                if instalar != Some(true) {
                    return Ok(pedir("Kirikiri", if extraer {
                        Permiso {
                            texto: "Los guiones de este juego están cifrados con su propia llave. REX puede poner version.dll de KirikiriTools (programa libre): al jugar, cada escena que veas se guarda descifrada en la carpeta «unencrypted» y REX la traduce. Así se traduce lo que ya jugaste; vuelve a Analizar después de avanzar.",
                            boton: "Poner KirikiriTools",
                            pregunta: "¿Poner version.dll de KirikiriTools en este juego?\n\nLuego abre el juego y avanza un rato. «Deshacer» la quita.",
                        }
                    } else {
                        Permiso {
                            texto: "REX pudo leer los guiones cifrados de este juego, pero para que el juego acepte la traducción hace falta version.dll de KirikiriTools (programa libre, se baja de GitHub con huella comprobada). «Deshacer» la quita.",
                            boton: "Poner KirikiriTools",
                            pregunta: "¿Poner version.dll de KirikiriTools en este juego?\n\nCierra el juego antes. «Deshacer» la quita.",
                        }
                    }));
                }
                k.poner_ayuda(extraer)?;
            }
        }
        let (todas, partes, saltados) = lineas_y_partes(&juego, &origen)?;
        let unicas = sin_repetir(todas.clone());
        let m = Memoria::abrir(&mem)?;
        // Por si corregiste jugando con REX cerrado.
        corregir::importar(Path::new(&carpeta), &m);
        let puesto = corregir::destino(&juego).filter(|_| hay_respaldo(&juego)).map(|d| d.puesto());
        let ya = unicas
            .iter()
            .filter(|t| m.buscar(&origen, &destino, t).is_some())
            .count();
        Ok(Analisis {
            corregir: puesto,
            tecla_corregir: corregir::tecla(),
            motor: match juego {
                Juego::Rpg(_) => "RPG Maker",
                Juego::Alice(_) => "AliceSoft",
                Juego::Viejo(ref v) => rpgviejo::nombre(v.motor),
                Juego::RenPy(_) => "Ren'Py",
                Juego::Novela(ref n) => n.motor(),
                Juego::Wolf(_) => "Wolf RPG",
                Juego::Unity(_) => "Unity",
                Juego::Godot(_) => "Godot",
            },
            lineas: todas.len(),
            unicas: unicas.len(),
            ya_traducidas: ya,
            respaldo: hay_respaldo(&juego) || empaquetado::abierto(raiz),
            muestras: unicas
                .iter()
                .filter(|t| t.len() > 12)
                .take(5)
                .cloned()
                .collect(),
            unity: None,
            permiso: None,
            partes,
            saltados,
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn traduccion_probar(
    app: AppHandle,
    cfg: Config,
    origen: String,
    destino: String,
) -> Result<String, String> {
    conectar_consola(&app);
    proveedores::probar(&cfg, &origen, &destino).await
}

#[tauri::command]
pub fn traduccion_pausar(control: tauri::State<Control>, pausa: bool) {
    control.pausa.store(pausa, Ordering::SeqCst);
}

#[tauri::command]
pub fn traduccion_cancelar(control: tauri::State<Control>) {
    control.cancelar.store(true, Ordering::SeqCst);
}

#[tauri::command]
pub async fn traduccion_iniciar(
    app: AppHandle,
    carpeta: String,
    cfg: Config,
    origen: String,
    destino: String,
    // v0.36: traductores de respaldo, en orden, si el principal falla.
    respaldo: Option<Vec<Config>>,
    // Traducción de prueba: solo los primeros N textos (el comienzo del juego).
    prueba: Option<usize>,
) -> Result<(), String> {
    let mut cfgs = vec![cfg];
    for r in respaldo.unwrap_or_default() {
        if !cfgs.iter().any(|c| c.nombre() == r.nombre()) {
            cfgs.push(r);
        }
    }
    if origen == destino {
        return Err("El idioma de origen y el de destino son el mismo".into());
    }
    let control = app.state::<Control>();
    if control.corriendo.swap(true, Ordering::SeqCst) {
        return Err("Ya hay una traducción en marcha".into());
    }
    control.cancelar.store(false, Ordering::SeqCst);
    control.pausa.store(false, Ordering::SeqCst);
    control.prueba.store(prueba.unwrap_or(0), Ordering::SeqCst);
    let app2 = app.clone();
    tauri::async_runtime::spawn(async move {
        // Pase lo que pase (incluso un fallo inesperado), "corriendo" vuelve a false.
        // Si se cae a mitad (sin avisar «terminado»), la pantalla no se queda en «traduciendo».
        struct Guardia(AppHandle, bool);
        impl Drop for Guardia {
            fn drop(&mut self) {
                if !self.1 {
                    let _ = self.0.emit("traduccion-progreso", Progreso {
                        mensaje: "Algo falló. Lo traducido ya quedó guardado.".into(),
                        terminado: true,
                        ..Default::default()
                    });
                }
                self.0
                    .state::<Control>()
                    .corriendo
                    .store(false, Ordering::SeqCst);
                limpiar_barra(&self.0);
                crate::actualizador::quizas_al_terminar(&self.0);
            }
        }
        let mut g = Guardia(app2.clone(), false);
        let r = trabajar(&app2, &carpeta, &cfgs, &origen, &destino).await;
        g.1 = true;
        if let Err(e) = r {
            let p = Progreso {
                mensaje: e,
                terminado: true,
                ..Default::default()
            };
            barra_tareas(&app2, &carpeta, &p);
            let _ = app2.emit("traduccion-progreso", p);
        }
    });
    Ok(())
}

/// Barra de tareas de Windows: el icono de REX se llena mientras traduce. Al terminar, si REX
/// no está delante (el usuario está jugando o en otra ventana), el icono parpadea y sale un
/// aviso de Windows. Todo es local: no se envía nada a ningún sitio.
fn barra_tareas(app: &AppHandle, carpeta: &str, p: &Progreso) {
    use tauri::window::{ProgressBarState, ProgressBarStatus};
    let Some(w) = app.get_webview_window("main") else { return };
    if !p.terminado {
        if p.total > 0 {
            let pausa = app.state::<Control>().pausa.load(Ordering::SeqCst);
            let _ = w.set_progress_bar(ProgressBarState {
                status: Some(if pausa { ProgressBarStatus::Paused } else { ProgressBarStatus::Normal }),
                progress: Some((p.hechas * 100 / p.total).min(100) as u64),
            });
        }
        return;
    }
    limpiar_barra(app);
    if p.cancelado || w.is_focused().unwrap_or(true) {
        return; // la canceló el usuario, o REX está delante: ya ve el aviso dentro de la app
    }
    let _ = w.request_user_attention(Some(tauri::UserAttentionType::Informational));
    let juego = Path::new(carpeta)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "El juego".into());
    let (titulo, cuerpo) = if p.total == 0 && p.hechas == 0 {
        (format!("REX: {juego}"), p.mensaje.clone())
    } else if p.fallidas > 0 {
        (
            format!("{juego} traducido con avisos"),
            format!("{} de {} textos. Abre REX para ver los que fallaron.", p.hechas, p.total),
        )
    } else {
        (format!("{juego}: {}", if p.prueba { "prueba lista" } else { "traducción lista" }), "Abre REX para ponerla en el juego.".to_string())
    };
    // No molestar mientras juegas: con un juego abierto solo parpadea el icono.
    if crate::acelerador::hay_juego_abierto() || !crate::escritorio::avisos_windows() {
        return;
    }
    use tauri_plugin_notification::NotificationExt;
    let _ = app.notification().builder().title(titulo).body(cuerpo).show();
}

fn limpiar_barra(app: &AppHandle) {
    use tauri::window::{ProgressBarState, ProgressBarStatus};
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_progress_bar(ProgressBarState {
            status: Some(ProgressBarStatus::None),
            progress: None,
        });
    }
}

async fn trabajar(
    app: &AppHandle,
    carpeta: &str,
    cfgs: &[Config],
    origen: &str,
    destino: &str,
) -> Result<(), String> {
    let juego = juego_de(carpeta)?;
    let mem = Memoria::abrir(&ruta_memoria(app)?)?;
    let control = app.state::<Control>();
    conectar_consola(app);
    let ayuda = pistas_de(&juego, Path::new(carpeta), origen);
    traducir_juego(&juego, &mem, cfgs, &ayuda, origen, destino, &control, |p| {
        barra_tareas(app, carpeta, &p);
        let _ = app.emit("traduccion-progreso", p);
    })
    .await
}

/// El corazón de la traducción (en lotes.rs, compartido con el celular).
#[allow(clippy::too_many_arguments)]
async fn traducir_juego(
    juego: &Juego,
    mem: &Memoria,
    cfgs: &[Config],
    ayuda: &pistas::DelJuego,
    origen: &str,
    destino: &str,
    control: &Control,
    emitir: impl Fn(Progreso),
) -> Result<(), String> {
    let unicas = textos_unicos(juego, origen)?;
    lotes::traducir_textos(unicas, mem, cfgs, ayuda, origen, destino, control, emitir).await
}

fn respaldo_de(data: &Path) -> PathBuf {
    data.with_file_name(format!(
        "{}_original_REX",
        data.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "data".into())
    ))
}

const LISTA: &str = "rex_respaldo.json";

/// Copia original del juego, hecha de forma segura: primero a una carpeta temporal,
/// se comprueba, y solo entonces toma su nombre definitivo. Lleva una lista de archivos y tamaños.
fn crear_respaldo(data: &Path) -> Result<(), String> {
    let respaldo = respaldo_de(data);
    if respaldo.is_dir() {
        return revisar_respaldo(&respaldo);
    }
    let tmp = respaldo.with_extension("tmp");
    let _ = fs::remove_dir_all(&tmp);
    copiar_carpeta(data, &tmp)?;
    let mut lista = serde_json::Map::new();
    for e in fs::read_dir(data).map_err(|e| e.to_string())?.flatten() {
        if e.path().is_file() {
            let n = e.file_name().to_string_lossy().into_owned();
            let tam = e.metadata().map(|m| m.len()).unwrap_or(0);
            if fs::metadata(tmp.join(&n)).map(|m| m.len()).ok() != Some(tam) {
                let _ = fs::remove_dir_all(&tmp);
                return Err(format!("La copia de seguridad de «{n}» salió incompleta. ¿Disco lleno o juego abierto? No se cambió nada."));
            }
            lista.insert(n, tam.into());
        }
    }
    fs::write(
        tmp.join(LISTA),
        serde_json::Value::Object(lista).to_string(),
    )
    .map_err(|e| e.to_string())?;
    fs::rename(&tmp, &respaldo).map_err(|e| format!("No pude terminar la copia de seguridad: {e}"))
}

/// Comprueba que la copia original está completa antes de usarla.
fn revisar_respaldo(respaldo: &Path) -> Result<(), String> {
    let Ok(texto) = fs::read_to_string(respaldo.join(LISTA)) else {
        // Copias hechas con REX 0.30 (sin lista): se aceptan si todos sus .json se leen bien,
        // y se crea la lista para la próxima vez.
        let mut lista = serde_json::Map::new();
        for e in fs::read_dir(respaldo).map_err(|e| e.to_string())?.flatten() {
            let p = e.path();
            if !p.is_file() {
                continue;
            }
            let n = e.file_name().to_string_lossy().into_owned();
            if n.to_lowercase().ends_with(".json") {
                let b = fs::read(&p).map_err(|e| format!("{n}: {e}"))?;
                let b = b.strip_prefix(b"\xEF\xBB\xBF".as_slice()).unwrap_or(&b);
                serde_json::from_slice::<serde_json::Value>(b)
                    .map_err(|_| format!("La copia original está dañada («{n}» no es JSON válido). No la uso."))?;
            }
            lista.insert(n, serde_json::Value::from(p.metadata().map(|m| m.len()).unwrap_or(0)));
        }
        if lista.is_empty() {
            return Err("La copia original está vacía; no la uso.".into());
        }
        let _ = fs::write(respaldo.join(LISTA), serde_json::Value::Object(lista).to_string());
        return Ok(());
    };
    let lista: serde_json::Map<String, serde_json::Value> =
        serde_json::from_str(&texto).map_err(|e| e.to_string())?;
    for (n, tam) in lista {
        if fs::metadata(respaldo.join(&n)).map(|m| m.len()).ok() != tam.as_u64() {
            return Err(format!("La copia original está dañada («{n}» no coincide). No la uso para no estropear el juego."));
        }
    }
    Ok(())
}

fn copiar_carpeta(de: &Path, a: &Path) -> Result<(), String> {
    fs::create_dir_all(a).map_err(|e| e.to_string())?;
    for e in fs::read_dir(de).map_err(|e| e.to_string())?.flatten() {
        let p = e.path();
        if p.is_file() && e.file_name() != LISTA {
            fs::copy(&p, a.join(e.file_name())).map_err(|e| format!("{}: {e}", p.display()))?;
        }
    }
    Ok(())
}

/// Escribe las traducciones en el juego. La primera vez copia data a data_original_REX.
#[tauri::command]
pub async fn traduccion_aplicar(
    app: AppHandle,
    carpeta: String,
    origen: String,
    destino: String,
) -> Result<String, String> {
    if app.state::<Control>().corriendo.load(Ordering::SeqCst) {
        return Err("Espera a que termine (o cancela) la traducción antes de aplicarla".into());
    }
    let mem = ruta_memoria(&app)?;
    let huellas = ruta_huellas(&app)?;
    let (c, o, d) = (carpeta.clone(), origen.clone(), destino.clone());
    let m = tauri::async_runtime::spawn_blocking(move || {
        let m = Memoria::abrir(&mem)?;
        // Lo corregido jugando entra a la memoria antes de escribir el juego.
        let corregidas = corregir::importar(Path::new(&carpeta), &m);
        let antes = reaplicar::foto(Path::new(&carpeta));
        let r: Result<String, String> = (|| match juego_de(&carpeta)? {
            Juego::Rpg(data) => aplicar_en(&data, &m, &origen, &destino),
            Juego::Alice(j) => aplicar_alicesoft(&j, &m, &origen, &destino),
            Juego::Viejo(j) => {
                let (n, aviso) = j.aplicar(&origen, &destino, &|t| m.buscar(&origen, &destino, t))?;
                let mut msg = format!(
                    "Listo: {n} textos escritos en el juego ({}). El original está guardado en «{}».",
                    rpgviejo::nombre(j.motor),
                    rpgviejo::CARPETA_RESPALDO
                );
                if let Some(a) = aviso {
                    msg.push(' ');
                    msg.push_str(&a);
                }
                consola(msg.clone());
                Ok(msg)
            }
            Juego::Novela(j) => {
                let a = corregir::Anotador::default();
                let n = j.aplicar(&|t| a.buscar(t, &|t| m.buscar(&origen, &destino, t)))?;
                let juego = Juego::Novela(j);
                if let Some(d) = corregir::destino(&juego) {
                    corregir::poner(&d, &origen, &destino, &a);
                }
                let Juego::Novela(j) = juego else { unreachable!() };
                let msg = format!("Listo: {n} textos traducidos en {}. Abre (o reinicia) el juego para verlos. «Deshacer» lo deja como estaba.", j.motor());
                consola(msg.clone());
                Ok(msg)
            }
            Juego::RenPy(j) => {
                let n = j.aplicar(&|t| m.buscar(&origen, &destino, t))?;
                corregir::poner(&corregir::Destino::RenPy(j.game.clone()), &origen, &destino, &Default::default());
                let msg = format!("Listo: {n} textos traducidos. Abre (o reinicia) el juego para verlos. El juego no se modificó: «Deshacer» quita la traducción.");
                consola(msg.clone());
                Ok(msg)
            }
            Juego::Wolf(j) => {
                let (n, malos) = j.aplicar(&|t| m.buscar(&origen, &destino, t))?;
                let mut msg = format!("Listo: {n} textos escritos en el juego. El original está guardado en «{}».", wolf::CARPETA_RESPALDO);
                if malos > 0 {
                    msg.push_str(&format!(" {malos} texto(s) quedaron en el original porque traían letras que el juego no puede mostrar."));
                }
                consola(msg.clone());
                Ok(msg)
            }
            Juego::Unity(j) => {
                let n = j.aplicar(&|t| m.buscar(&origen, &destino, t), &destino)?;
                let msg = format!("Listo: {n} textos traducidos. El juego ya sale traducido aunque REX esté cerrado; lo nuevo que aparezca se traduce en vivo si REX está abierto. «Deshacer» quita todo.");
                consola(msg.clone());
                Ok(msg)
            }
            Juego::Godot(j) => {
                let n = j.aplicar(&|t| m.buscar(&origen, &destino, t), &origen, &destino)?;
                let msg = format!("Listo: {n} textos traducidos. Abre (o reinicia) el juego para verlos. Lo nuevo que aparezca se traduce mientras juegas si REX está abierto. «Deshacer» quita todo.");
                consola(msg.clone());
                Ok(msg)
            }
        })();
        r.map(|mut msg| {
            reaplicar::anotar(&huellas, &carpeta, &origen, &destino, &antes);
            // Ya están en el juego y en la memoria.
            if let Some(c) = corregidas {
                c.borrar();
                if c.cuantas > 0 {
                    msg.push_str(&format!(" Guardé tus correcciones: {}.", c.cuantas));
                }
            }
            msg
        })
    })
    .await
    .map_err(|e| e.to_string())??;
    crate::historial::anotar(
        &app,
        crate::historial::Nueva {
            tipo: "traduccion",
            carpeta: c.clone(),
            resumen: format!("Traducción aplicada ({} → {})", o, d),
            detalles: vec![m.clone(), format!("idiomas:{o}>{d}")],
            reversa: crate::historial::Reversa::TraduccionQuitar { carpeta: c },
        },
    );
    Ok(m)
}

fn aplicar_alicesoft(j: &alicesoft::Juego, m: &Memoria, origen: &str, destino: &str) -> Result<String, String> {
    // Las letras con tilde se dibujan en la fuente del juego solo si el destino las usa.
    let acentos = matches!(destino, "es" | "pt" | "fr" | "it" | "ca" | "gl");
    let r = alicesoft::aplicar(j, &|t| m.buscar(origen, destino, t), acentos)?;
    let mut msg = format!(
        "Listo: {} líneas escritas en {}. El original está guardado en «{}».",
        r.escritos,
        j.ain,
        alicesoft::CARPETA_RESPALDO
    );
    if r.fuentes > 0 {
        msg.push_str(" También agregué á é í ó ú ñ ¿ ¡ a la letra del juego.");
    } else if acentos {
        msg.push_str(" No encontré la fuente (.fnl) del juego: los acentos se escribieron sin tilde.");
    }
    if r.no_caben > 0 {
        msg.push_str(&format!(
            " {} línea(s) quedaron en el idioma original porque traían caracteres que el juego no puede mostrar ({}).",
            r.no_caben,
            r.sin_cambio.join(", ")
        ));
    }
    consola(msg.clone());
    Ok(msg)
}

fn aplicar_en(data: &Path, m: &Memoria, origen: &str, destino: &str) -> Result<String, String> {
    let respaldo = respaldo_de(data);
    crear_respaldo(data)?;
    let mut total = 0;
    let anotador = corregir::Anotador::default();
    let buscar = |t: &str| anotador.buscar(t, &|t| m.buscar(origen, destino, t));
    // Siempre se traduce desde el ORIGINAL, así aplicar dos veces no mezcla idiomas.
    let comparados = rpgmaker::comparados(&respaldo);
    for e in fs::read_dir(&respaldo)
        .map_err(|e| e.to_string())?
        .flatten()
    {
        let nombre = e.file_name().to_string_lossy().into_owned();
        if !nombre.ends_with(".json") || nombre == LISTA {
            continue;
        }
        let destino_archivo = data.join(&nombre);
        fs::copy(e.path(), &destino_archivo).map_err(|e| e.to_string())?;
        total += rpgmaker::reescribir(&destino_archivo, &nombre, &comparados, &buscar)?;
    }
    // Lo de los plugins es un extra: si no se puede, el resto de la traducción queda bien.
    match plugins_texto::aplicar(data, &buscar) {
        Ok(n) => total += n,
        Err(e) => consola(format!("⚠ No pude traducir los textos de los plugins: {e}")),
    }
    let ajuste = match ajuste::poner_ajuste(data) {
        Ok(true) => " Puse el ajuste de texto: lo que no quepa en el cuadro pasa al renglón o a la caja siguiente.",
        _ => "",
    };
    corregir::poner(&corregir::Destino::Rpg(data.to_path_buf()), origen, destino, &anotador);
    Ok(format!(
        "Listo: {total} textos escritos en el juego. El original está guardado en «{}».{ajuste}",
        respaldo.file_name().unwrap().to_string_lossy()
    ))
}

fn deshacer_juego(juego: Juego) -> Result<String, String> {
    let data = match juego {
        Juego::Rpg(data) => data,
        Juego::Alice(j) => {
            alicesoft::deshacer(&j)?;
            return Ok("El juego volvió a su idioma original.".to_string());
        }
        Juego::Viejo(j) => {
            j.deshacer()?;
            return Ok("El juego volvió a su idioma original.".to_string());
        }
        Juego::RenPy(j) => {
            j.deshacer()?;
            return Ok("El juego volvió a su idioma original.".to_string());
        }
        Juego::Novela(j) => {
            j.deshacer()?;
            return Ok("El juego volvió a su idioma original.".to_string());
        }
        Juego::Wolf(j) => {
            j.deshacer()?;
            return Ok("El juego volvió a su idioma original.".to_string());
        }
        Juego::Unity(j) => {
            j.deshacer()?;
            return Ok("El juego volvió a como estaba: quité BepInEx, XUnity y la traducción.".to_string());
        }
        Juego::Godot(j) => {
            j.deshacer()?;
            return Ok("El juego volvió a su idioma original.".to_string());
        }
    };
    let respaldo = respaldo_de(&data);
    if !respaldo.is_dir() {
        return Err("No hay copia original: este juego nunca se tradujo con REX.".to_string());
    }
    revisar_respaldo(&respaldo)?;
    copiar_carpeta(&respaldo, &data)?;
    ajuste::quitar_ajuste(&data);
    plugins_texto::deshacer(&data)?;
    Ok("El juego volvió a su idioma original.".to_string())
}

/// Vuelve a poner los archivos originales del juego.
#[tauri::command]
pub async fn traduccion_deshacer(app: AppHandle, carpeta: String) -> Result<String, String> {
    if app.state::<Control>().corriendo.load(Ordering::SeqCst) {
        return Err("Espera a que termine (o cancela) la traducción".into());
    }
    let c = carpeta.clone();
    if let Ok(h) = ruta_huellas(&app) {
        reaplicar::olvidar(&h, &carpeta);
    }
    let mem = ruta_memoria(&app)?;
    let m = tauri::async_runtime::spawn_blocking(move || {
        let juego = juego_de(&carpeta)?;
        // Las correcciones hechas jugando se quedan en la memoria.
        let corregidas = corregir::importar(Path::new(&carpeta), &Memoria::abrir(&mem)?);
        let corrector = corregir::destino(&juego);
        let raiz = Path::new(&carpeta);
        let empacado = empaquetado::abierto(raiz);
        // Abierto pero sin traducir: solo hay que volver a cerrarlo.
        let mut r = if empacado && !hay_respaldo(&juego) { String::new() } else { deshacer_juego(juego)? };
        if let Some(d) = corrector {
            corregir::quitar(&d);
        }
        if empacado {
            borrar_copias(raiz);
            empaquetado::cerrar(raiz)?;
            r = "El juego volvió a su idioma original y sus datos están otra vez en su paquete.".into();
        }
        if let Some(c) = corregidas {
            c.borrar();
        }
        Ok::<_, String>(r)
    })
    .await
    .map_err(|e| e.to_string())??;
    crate::historial::anotar(
        &app,
        crate::historial::Nueva {
            tipo: "traduccion",
            carpeta: c.clone(),
            resumen: "Traducción quitada (idioma original)".into(),
            detalles: vec![m.clone()],
            reversa: crate::historial::Reversa::TraduccionPoner { carpeta: c, origen: None, destino: None },
        },
    );
    Ok(m)
}

/// Juegos (de la lista) cuya traducción fue pisada por una actualización.
#[tauri::command(async)]
pub fn traduccion_revisar(app: AppHandle, carpetas: Vec<String>) -> Result<Vec<reaplicar::Revision>, String> {
    // Red de seguridad al abrir REX: lo corregido jugando entra a la memoria.
    let mut memoria = None;
    for c in carpetas.iter().filter(|c| corregir::archivo(Path::new(c)).is_some()) {
        if memoria.is_none() {
            memoria = ruta_memoria(&app).and_then(|r| Memoria::abrir(&r)).ok();
        }
        if let Some(m) = &memoria {
            corregir::importar(Path::new(c), m);
        }
    }
    Ok(reaplicar::revisar(&ruta_huellas(&app)?, &carpetas))
}

/// De estas carpetas, cuáles tienen una traducción puesta por REX.
#[tauri::command(async)]
pub fn traduccion_anotadas(app: AppHandle, carpetas: Vec<String>) -> Result<Vec<String>, String> {
    let huellas = ruta_huellas(&app)?;
    Ok(carpetas.into_iter().filter(|c| reaplicar::huella(&huellas, c).is_some()).collect())
}

/// El juego se actualizó: renueva las copias originales con los archivos nuevos y vuelve a
/// aplicar la traducción con la memoria (gratis). Dice cuántos textos nuevos faltan.
#[tauri::command]
pub async fn traduccion_reaplicar(app: AppHandle, carpeta: String) -> Result<String, String> {
    if app.state::<Control>().corriendo.load(Ordering::SeqCst) {
        return Err("Espera a que termine (o cancela) la traducción".into());
    }
    let huellas = ruta_huellas(&app)?;
    let h = reaplicar::huella(&huellas, &carpeta).ok_or("Este juego no tiene una traducción de REX anotada.")?;
    let (c, h2) = (carpeta.clone(), h.clone());
    let (renovados, nuevos) = tauri::async_runtime::spawn_blocking(move || reaplicar::renovar_respaldos(&c, &h2))
        .await
        .map_err(|e| e.to_string())??;
    consola(format!("Actualización del juego: {renovados} archivo(s) original(es) renovado(s), {nuevos} nuevo(s)."));
    let mut msg = traduccion_aplicar(app.clone(), carpeta.clone(), h.origen.clone(), h.destino.clone()).await?;
    let mem = ruta_memoria(&app)?;
    let faltan = tauri::async_runtime::spawn_blocking(move || -> Result<usize, String> {
        let m = Memoria::abrir(&mem)?;
        let j = juego_de(&carpeta)?;
        Ok(textos_unicos(&j, &h.origen)?.iter().filter(|t| m.buscar(&h.origen, &h.destino, t).is_none()).count())
    })
    .await
    .map_err(|e| e.to_string())?
    .unwrap_or(0);
    if faltan > 0 {
        msg.push_str(&format!(" La actualización trajo {faltan} texto(s) nuevo(s) sin traducir: usa «Traducir» para completarlos (lo ya traducido no se vuelve a pagar)."));
    }
    Ok(msg)
}

/// Mete en la memoria las traducciones de un catálogo viejo (CAZU AliceSoft Translator /
/// RuneTranslate, formato «rt-units»). Así no hay que volver a traducir lo ya hecho.
#[tauri::command]
pub async fn traduccion_importar_catalogo(app: AppHandle, archivo: String) -> Result<String, String> {
    let mem = ruta_memoria(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let (o, d, pares) = alicesoft::leer_catalogo(Path::new(&archivo))?;
        let m = Memoria::abrir(&mem)?;
        let n = m.guardar_muchos(&o, &d, &pares, "catalogo")?;
        Ok(format!("Importé {n} traducciones ({o} → {d}) a la memoria. Ahora «Aplicar» las usa sin volver a traducir."))
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod pruebas {
    use super::*;

    /// Un MV metido en package.nw: se reconoce, se abre, se traduce y «Deshacer» lo deja igual.
    #[test]
    fn juego_en_paquete() {
        use std::io::Write as _;
        let d = std::env::temp_dir().join(format!("rex_en_paquete_{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        let mut z = zip::ZipWriter::new(fs::File::create(d.join("package.nw")).unwrap());
        for (n, t) in [("www/data/System.json", r#"{"gameTitle":"The lost castle"}"#), ("www/data/Items.json", r#"[null,{"name":"Potion","description":"Heals a little."}]"#), ("www/js/rpg_core.js", "")] {
            z.start_file(n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(t.as_bytes()).unwrap();
        }
        z.finish().unwrap();
        let original = fs::read(d.join("package.nw")).unwrap();
        let c = d.to_string_lossy().into_owned();
        let m = crate::motores::detectar(&d).unwrap().resultados;
        assert!(m[0].motor == "RPG Maker MV" && m[0].soporte, "{m:?}");
        assert!(juego_de(&c).err().unwrap().contains("Abrir el juego"));
        empaquetado::abrir(&d, &en_paquete(&d).unwrap(), &|_, _| {}).unwrap();
        assert!(en_paquete(&d).is_none());
        let j = juego_de(&c).unwrap();
        assert!(textos_unicos(&j, "en").unwrap().contains(&"Heals a little.".to_string()));
        let Juego::Rpg(data) = &j else { panic!() };
        crear_respaldo(data).unwrap();
        borrar_copias(&d);
        empaquetado::cerrar(&d).unwrap();
        assert_eq!(fs::read(d.join("package.nw")).unwrap(), original);
        assert_eq!(fs::read_dir(&d).unwrap().count(), 1);
        let _ = fs::remove_dir_all(&d);
    }
    use serde_json::json;

    fn juego_falso(raiz: &Path) -> PathBuf {
        let data = raiz.join("www").join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(
            data.join("System.json"),
            json!({"gameTitle": "The Lost Forest", "terms": {"commands": ["Fight", "Escape"]}})
                .to_string(),
        )
        .unwrap();
        fs::write(
            data.join("Map001.json"),
            json!({"displayName": "Dark Forest", "events": [null, {"pages": [{"list": [
                {"code": 401, "parameters": ["Welcome back, \\N[1]. The door is locked."]},
                {"code": 401, "parameters": ["You found \\C[3]5 potions\\C[0]!"]},
                {"code": 102, "parameters": [["Open it", "Leave"]]}
            ]}]}]})
            .to_string(),
        )
        .unwrap();
        raiz.to_path_buf()
    }

    #[test]
    fn aplicar_y_deshacer() {
        let raiz = std::env::temp_dir().join(format!("rex_prueba_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        let data = rpgmaker::carpeta_data(&juego_falso(&raiz)).unwrap();
        let m = Memoria::abrir(&raiz.join("m.sqlite")).unwrap();
        m.guardar("en", "es", "Dark Forest", "Bosque Oscuro", "x")
            .unwrap();
        m.guardar("en", "es", "Leave", "Salir", "x").unwrap();
        aplicar_en(&data, &m, "en", "es").unwrap();
        let mapa = fs::read_to_string(data.join("Map001.json")).unwrap();
        assert!(
            mapa.contains("Bosque Oscuro") && mapa.contains("Salir") && mapa.contains("Open it")
        );
        // Aplicar dos veces parte del original, no de lo ya traducido.
        aplicar_en(&data, &m, "en", "es").unwrap();
        assert!(respaldo_de(&data).join("Map001.json").exists());
        assert!(!respaldo_de(&data).with_extension("tmp").exists());
        revisar_respaldo(&respaldo_de(&data)).unwrap();
        copiar_carpeta(&respaldo_de(&data), &data).unwrap();
        assert!(!data.join(LISTA).exists());
        assert!(fs::read_to_string(data.join("Map001.json"))
            .unwrap()
            .contains("Dark Forest"));
        let _ = fs::remove_dir_all(&raiz);
    }

    /// Traducción real con Ollama: `cargo test -- --ignored con_ollama --nocapture`
    #[test]
    #[ignore]
    fn con_ollama() {
        let raiz = std::env::temp_dir().join(format!("rex_ollama_{}", std::process::id()));
        let _ = fs::remove_dir_all(&raiz);
        let data = rpgmaker::carpeta_data(&juego_falso(&raiz)).unwrap();
        let m = Memoria::abrir(&raiz.join("m.sqlite")).unwrap();
        let v = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
        let cfg = Config {
            tipo: v("REX_TIPO", "ollama"),
            url: v("REX_URL", "http://127.0.0.1:11434"),
            modelo: v("REX_MODELO", "qwen3.5:4b"),
            clave: std::env::var("REX_CLAVE").ok(),
            region: None,
            lote: 12,
            nube: None,
        };
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        let ultimo = std::cell::RefCell::new(Progreso::default());
        rt.block_on(traducir_juego(
            &Juego::Rpg(data.clone()),
            &m,
            &[cfg],
            &pistas::DelJuego::default(),
            "en",
            "es",
            &Control::default(),
            |p| {
                for (o, t) in &p.muestras {
                    println!("{o}  =>  {t}");
                }
                *ultimo.borrow_mut() = p;
            },
        ))
        .unwrap();
        let p = ultimo.into_inner();
        println!("{}", p.mensaje);
        assert_eq!(p.hechas + p.fallidas, p.total);
        aplicar_en(&data, &m, "en", "es").unwrap();
        println!("{}", fs::read_to_string(data.join("Map001.json")).unwrap());
        let _ = fs::remove_dir_all(&raiz);
    }

    /// Ollama falso: «hy-mt» deja sin traducir lo que lleva «魔王» (dudoso);
    /// cualquier otro modelo hace de nube y responde en JSON.
    fn ollama_falso() -> String {
        use std::io::{Read, Write};
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let dir = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let mut c = c;
                let mut buf = Vec::new();
                let mut tmp = [0u8; 4096];
                let cuerpo = loop {
                    let n = c.read(&mut tmp).unwrap();
                    buf.extend_from_slice(&tmp[..n]);
                    let t = String::from_utf8_lossy(&buf).to_string();
                    if let Some(i) = t.find("\r\n\r\n") {
                        let largo: usize = t.lines().find_map(|x| x.to_lowercase().strip_prefix("content-length:").map(|v| v.trim().parse().unwrap())).unwrap_or(0);
                        if buf.len() >= i + 4 + largo {
                            break String::from_utf8(buf[i + 4..i + 4 + largo].to_vec()).unwrap();
                        }
                    }
                };
                let v: serde_json::Value = serde_json::from_str(&cuerpo).unwrap();
                let pedido = v["messages"].as_array().unwrap().last().unwrap()["content"].as_str().unwrap().to_string();
                let contenido = if v["model"].as_str().unwrap().to_lowercase().contains("hy-mt") {
                    let texto = pedido.rsplit("\n\n").next().unwrap();
                    if texto.contains("魔王") { texto.to_string() } else { "Hola, héroe.".to_string() }
                } else {
                    let l: serde_json::Value = serde_json::from_str(&pedido).unwrap();
                    let t: serde_json::Map<String, serde_json::Value> = l["lines"].as_object().unwrap().iter()
                        .map(|(k, _)| (k.clone(), "¡Llegó el rey demonio!".into())).collect();
                    json!({"translations": t}).to_string()
                };
                let r = json!({"message": {"content": contenido}}).to_string();
                let _ = write!(c, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{r}", r.len());
            }
        });
        dir
    }

    #[test]
    fn modo_hibrido_manda_lo_dudoso_a_la_nube() {
        let raiz = std::env::temp_dir().join("rex_prueba_hibrido");
        let _ = fs::remove_dir_all(&raiz);
        let data = raiz.join("data");
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("System.json"), json!({"gameTitle": "勇者の旅"}).to_string()).unwrap();
        fs::write(data.join("Map001.json"), json!({"displayName": "", "events": [null, {"pages": [{"list": [
            {"code": 101, "parameters": ["", 0, 0, 2]},
            {"code": 401, "parameters": ["こんにちは、勇者よ。"]},
            {"code": 0, "parameters": []},
            {"code": 101, "parameters": ["", 0, 0, 2]},
            {"code": 401, "parameters": ["魔王が来たぞ！"]},
            {"code": 0, "parameters": []}
        ]}]}]}).to_string()).unwrap();
        let m = Memoria::abrir(&raiz.join("m.sqlite")).unwrap();
        let url = ollama_falso();
        let nube = Config { tipo: "ollama".into(), url: url.clone(), modelo: "nube-falsa".into(), clave: None, region: None, lote: 10, nube: None };
        let cfg = Config { tipo: "ollama".into(), url, modelo: "hf.co/tencent/Hy-MT3-1.8B-GGUF:Q4_K_M".into(), clave: None, region: None, lote: 10, nube: Some(Box::new(nube)) };
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(traducir_juego(&Juego::Rpg(data.clone()), &m, &[cfg], &pistas::DelJuego::default(), "ja", "es", &Control::default(), |_| {})).unwrap();
        assert_eq!(m.buscar("ja", "es", "こんにちは、勇者よ。").as_deref(), Some("Hola, héroe."));
        assert_eq!(m.buscar("ja", "es", "魔王が来たぞ！").as_deref(), Some("¡Llegó el rey demonio!"));
        let _ = fs::remove_dir_all(&raiz);
    }
}

/// Traduce textos de la propia interfaz de REX (para usarla en otros idiomas)
/// con el traductor local, sin IA ni claves. El modelo se baja una vez.
#[tauri::command]
pub async fn ui_traducir(textos: Vec<String>, destino: String, origen: Option<String>) -> Result<Vec<String>, String> {
    // Sin `origen`, los textos de REX (en español). El celular lo manda para las sinopsis en otro idioma.
    let origen = origen.unwrap_or_else(|| "es".into());
    let vale = |i: &str| ["es", "en", "pt", "fr", "de", "it", "ja", "ko", "zh"].contains(&i);
    if origen == destino || !vale(&origen) || !vale(&destino) {
        return Err("Idioma no disponible".into());
    }
    let cfg = Config { tipo: "local".into(), url: String::new(), modelo: String::new(), clave: None, region: None, lote: 64, nube: None };
    let mapa: BTreeMap<String, String> = textos.iter().enumerate().map(|(i, t)| (format!("{i:05}"), t.clone())).collect();
    let cliente = reqwest::Client::new();
    match proveedores::traducir(&cliente, &cfg, &origen, &destino, &mapa).await {
        Ok(r) => Ok((0..textos.len()).map(|i| r.get(&format!("{i:05}")).cloned().unwrap_or_else(|| textos[i].clone())).collect()),
        Err(Fallo::Grave(e) | Fallo::Leve(e) | Fallo::Rota(e)) => Err(e),
        Err(_) => Err("El traductor está ocupado; inténtalo en un momento".into()),
    }
}
