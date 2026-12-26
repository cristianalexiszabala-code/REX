//! Emuladores externos (v0.37) — CAZU — GPL-3.0-or-later
//! PSP (PPSSPP), PS2 (PCSX2), PS3 (RPCS3) y PS4 (shadPS4): programas libres y gratuitos que REX baja de su
//! GitHub oficial (última versión estable) y abre con el juego del usuario. REX no trae BIOS,
//! firmware ni juegos. PS5: Kyty (InoriRus/Kyty, MIT) es muy experimental (solo homebrew de PS5 y
//! juegos simples de PS4); v0.38: se baja de su GitHub (v0.2.0, solo Windows) o se elige su carpeta.
//! shadPS4 (SDL) no tiene ventana propia: se abre siempre con un juego (eboot.bin).
//! Cuidado: casi todos los "emuladores de PS5" de internet son estafas o virus.
use serde::Serialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

pub struct Externo {
    pub id: &'static str,
    pub consola: &'static str,
    pub nombre: &'static str,
    repo_win: &'static str,
    repo_linux: &'static str,
    /// Descarga fija para Windows (versión, dirección) cuando las Releases no traen el .zip.
    fija_win: Option<(&'static str, &'static str)>,
    /// Palabras que debe tener el archivo de la versión (todas) en Windows / Linux.
    pide_win: &'static [&'static str],
    pide_linux: &'static [&'static str],
    /// Programa a buscar dentro de lo descomprimido (sin .exe).
    programas: &'static [&'static str],
    /// Argumentos antes de la ruta del juego.
    args: &'static [&'static str],
    pub necesita: &'static str,
    pub juegos: &'static [&'static str],
    /// Aviso que la interfaz muestra y hace aceptar antes de instalar/jugar ("" = estable).
    pub experimental: &'static str,
    /// false = el programa no abre nada sin un juego (shadPS4 SDL).
    pub abre_solo: bool,
}

pub const EXTERNOS: &[Externo] = &[
    Externo {
        id: "pcsx2", consola: "PlayStation 2", nombre: "PCSX2",
        repo_win: "PCSX2/pcsx2", repo_linux: "PCSX2/pcsx2",
        fija_win: None,
        pide_win: &["windows", "x64", ".7z"], pide_linux: &["linux", ".appimage"],
        programas: &["pcsx2-qt", "pcsx2"], args: &["--"],
        necesita: "BIOS de tu PS2 (se pone en la carpeta bios de PCSX2 la primera vez que lo abres).",
        juegos: &["iso", "chd", "cso", "bin", "cue", "gz"],
        experimental: "", abre_solo: true,
    },
    Externo {
        id: "rpcs3", consola: "PlayStation 3", nombre: "RPCS3",
        repo_win: "RPCS3/rpcs3-binaries-win", repo_linux: "RPCS3/rpcs3-binaries-linux",
        fija_win: None,
        pide_win: &["win64", ".7z"], pide_linux: &["x86_64", ".appimage"],
        programas: &["rpcs3"], args: &["--no-gui"],
        necesita: "Firmware oficial de PS3 (PS3UPDAT.PUP, gratis en la web de PlayStation): instálalo una vez desde RPCS3.",
        juegos: &["bin", "iso", "pkg"],
        experimental: "", abre_solo: true,
    },
    Externo {
        id: "shadps4", consola: "PlayStation 4", nombre: "shadPS4 (experimental)",
        repo_win: "shadps4-emu/shadPS4", repo_linux: "shadps4-emu/shadPS4",
        fija_win: None,
        pide_win: &["win64", ".zip"], pide_linux: &["linux", ".zip"],
        programas: &["shadps4", "shadPS4"], args: &["-g"],
        necesita: "Juegos de tu PS4 ya volcados (carpeta con eboot.bin): en «Jugar…» elige el eboot.bin. Necesita una tarjeta gráfica con Vulkan.",
        juegos: &["bin"],
        experimental: "EXPERIMENTAL: shadPS4 está en desarrollo. Muchos juegos de PS4 no arrancan, se cierran o van lentos, y puede cambiar mucho entre versiones. Úsalo bajo tu propio riesgo; tus juegos no se tocan.",
        abre_solo: false,
    },
    Externo {
        id: "kyty", consola: "PlayStation 5", nombre: "Kyty (muy experimental)",
        repo_win: "InoriRus/Kyty", repo_linux: "",
        fija_win: None,
        pide_win: &["kyty", ".zip"], pide_linux: &[],
        programas: &["launcher"], args: &[],
        necesita: "Solo Windows. Se abre su propia ventana: allí agregas la carpeta del juego y le das a Run. Ojo: otros \"emuladores de PS5\" que circulan por internet son estafas o virus.",
        juegos: &[],
        experimental: "MUY EXPERIMENTAL: Kyty solo corre homebrew de PS5 y algunos juegos simples de PS4, sin sonido ni videos, y no se actualiza desde 2022. Ningún juego comercial de PS5 funciona. Úsalo bajo tu propio riesgo.",
        abre_solo: true,
    },
    Externo {
        id: "ppsspp", consola: "PSP", nombre: "PPSSPP",
        repo_win: "hrydgard/ppsspp", repo_linux: "hrydgard/ppsspp",
        fija_win: Some(("v2.0.2", "https://www.ppsspp.org/files/2_0_2/ppsspp_win.zip")),
        pide_win: &[], pide_linux: &["x86_64", ".appimage"],
        programas: &["PPSSPPWindows64", "PPSSPP"], args: &[],
        necesita: "Nada: PPSSPP no pide BIOS. Solo tus juegos de PSP.",
        juegos: &["iso", "cso", "chd", "pbp"],
        experimental: "", abre_solo: true,
    },
    // No es un emulador: muestra y controla el celular Android por cable (apk_pc.rs). La interfaz lo pinta aparte.
    Externo {
        id: "scrcpy", consola: "Android", nombre: "scrcpy",
        repo_win: "Genymobile/scrcpy", repo_linux: "Genymobile/scrcpy",
        fija_win: None,
        pide_win: &["scrcpy-win64", ".zip"], pide_linux: &["scrcpy-linux-x86_64", ".tar.gz"],
        programas: &["scrcpy"], args: &[],
        necesita: "Cable USB y la «Depuración USB» encendida en el celular.",
        juegos: &[], experimental: "", abre_solo: true,
    },
];

/// Programa instalado de un emulador o herramienta de la lista.
pub(crate) fn ruta_programa(app: &AppHandle, id: &str) -> Option<PathBuf> {
    let e = EXTERNOS.iter().find(|x| x.id == id)?;
    programa(&carpeta(&base(app).ok()?, e), e)
}

#[derive(Serialize)]
pub struct EstadoExterno {
    id: &'static str, consola: &'static str, nombre: &'static str,
    necesita: &'static str, juegos: &'static [&'static str],
    experimental: &'static str, abre_solo: bool,
    instalado: bool, version: Option<String>, carpeta: String, manual: bool,
    /// true = es el que el usuario ya tenía (carpeta suya, REX no la toca).
    propio: bool,
}

/// Repositorio de descargas para este sistema ("" = no hay).
fn repo(e: &Externo) -> &'static str { if cfg!(windows) { e.repo_win } else { e.repo_linux } }

fn base(app: &AppHandle) -> Result<PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?.join("emuladores");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

/// Carpeta del emulador: la que eligió el usuario (rex_ruta.txt) o la que REX instaló.
fn carpeta(b: &Path, e: &Externo) -> PathBuf {
    let d = b.join(e.id);
    std::fs::read_to_string(d.join("rex_ruta.txt")).ok().map(|r| PathBuf::from(r.trim()))
        .filter(|r| r.is_dir()).unwrap_or(d)
}

/// Busca el programa del emulador dentro de su carpeta (hasta 3 niveles).
pub(crate) fn programa(dir: &Path, e: &Externo) -> Option<PathBuf> {
    let mut pila = vec![(dir.to_path_buf(), 0)];
    while let Some((d, n)) = pila.pop() {
        // Una carpeta que no se puede leer no impide mirar las demás.
        for f in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = f.path();
            if p.is_dir() { if n < 3 { pila.push((p, n + 1)); } continue; }
            let nombre = f.file_name().to_string_lossy().to_lowercase();
            let ok = e.programas.iter().any(|x| {
                let x = x.to_lowercase();
                if cfg!(windows) { nombre == format!("{x}.exe") } else { nombre == x || (nombre.starts_with(&x) && nombre.ends_with(".appimage")) }
            });
            if ok { return Some(p); }
        }
    }
    None
}

/// Dónde está el programa de un emulador ya instalado (o ubicado por la persona).
pub(crate) fn carpeta_programa(app: &AppHandle, id: &str) -> Option<PathBuf> {
    let e = EXTERNOS.iter().find(|e| e.id == id)?;
    programa(&carpeta(&base(app).ok()?, e), e)?.parent().map(Path::to_path_buf)
}

/// Elige el archivo de la versión: tiene todas las palabras pedidas, termina en la extensión
/// pedida (la última) y no es de símbolos/depuración ni una huella .sha256.
pub fn elegir<'a>(nombres: &'a [String], pide: &[&str]) -> Option<&'a String> {
    nombres.iter().find(|n| {
        let n = n.to_lowercase();
        pide.iter().all(|p| n.contains(p)) && pide.last().is_some_and(|x| n.ends_with(x)) && !["symbols", "debug", "pdb", "arm64", "aarch64"].iter().any(|x| n.contains(x))
    })
}

#[tauri::command(async)] // recorre carpetas: fuera del hilo de la ventana
pub fn emuladores_lista(app: AppHandle) -> Result<Vec<EstadoExterno>, String> {
    let b = base(&app)?;
    Ok(EXTERNOS.iter().map(|e| {
        let d = carpeta(&b, e);
        EstadoExterno {
            id: e.id, consola: e.consola, nombre: e.nombre, necesita: e.necesita, juegos: e.juegos,
            experimental: e.experimental, abre_solo: e.abre_solo,
            instalado: programa(&d, e).is_some(),
            version: std::fs::read_to_string(b.join(e.id).join("rex_version.txt")).ok(),
            manual: repo(e).is_empty(),
            propio: d != b.join(e.id),
            carpeta: d.to_string_lossy().into_owned(),
        }
    }).collect())
}

/// Pasa a `a` todo lo de `de` que `a` no tiene (nunca pisa nada). Así, al actualizar, siguen las
/// partidas, el firmware y los ajustes de los emuladores que lo guardan en su propia carpeta (RPCS3).
fn conservar(de: &Path, a: &Path) -> std::io::Result<()> {
    for f in std::fs::read_dir(de)?.flatten() {
        if f.file_name() == "rex_ruta.txt" || f.file_name() == "rex_version.txt" { continue; }
        let destino = a.join(f.file_name());
        // Sin seguir enlaces: uno a una carpeta se mueve tal cual.
        if !destino.exists() { std::fs::rename(f.path(), &destino)?; }
        else if f.file_type()?.is_dir() && destino.is_dir() { conservar(&f.path(), &destino)?; }
    }
    Ok(())
}

/// Renombra. En Windows el antivirus tiene abierto un momento lo recién descomprimido y el cambio se niega
/// («Acceso denegado») aunque nadie lo use: se insiste unos 4 segundos antes de rendirse.
fn mover(de: &Path, a: &Path) -> std::io::Result<()> {
    let mut quedan = if cfg!(windows) { 20 } else { 0 };
    loop {
        match std::fs::rename(de, a) {
            Err(e) if quedan > 0 && e.kind() == std::io::ErrorKind::PermissionDenied => { quedan -= 1; std::thread::sleep(std::time::Duration::from_millis(200)); }
            r => return r,
        }
    }
}

/// Cambia la versión vieja por la nueva sin perder lo del usuario. Si algo falla, todo queda como estaba.
fn cambiar(dir: &Path, nuevo: &Path, nombre: &str) -> Result<(), String> {
    let bak = dir.with_extension("bak");
    let ocupado = |e: std::io::Error| format!("No pude cambiar {nombre} por la versión nueva: ciérralo si está abierto y prueba otra vez. ({e})");
    if bak.exists() {
        // Hasta la v0.41 las partidas de RPCS3 se quedaban en la copia vieja: se rescatan antes de quitarla.
        if dir.is_dir() { conservar(&bak, dir).map_err(ocupado)?; } else { mover(&bak, dir).map_err(ocupado)?; }
        let _ = std::fs::remove_dir_all(&bak);
    }
    if dir.exists() { mover(dir, &bak).map_err(ocupado)?; }
    if let Err(e) = mover(nuevo, dir) {
        let _ = mover(&bak, dir);
        return Err(ocupado(e));
    }
    if bak.exists() {
        conservar(&bak, dir).map_err(|e| format!("{nombre} quedó actualizado, pero no pude pasar todas tus partidas y ajustes. Siguen en {} ({e})", bak.display()))?;
    }
    Ok(())
}

/// Última versión estable en GitHub: (etiqueta, archivo, dirección, huella).
async fn ultima(repo: &str, pide: &[&str]) -> Result<(String, String, String, Option<String>), String> {
    let c = reqwest::Client::builder().user_agent("REX").build().map_err(|e| e.to_string())?;
    let v: serde_json::Value = c.get(format!("https://api.github.com/repos/{repo}/releases/latest"))
        .send().await.map_err(|e| e.to_string())?
        .error_for_status().map_err(|e| format!("GitHub no respondió: {e}"))?
        .json().await.map_err(|e| e.to_string())?;
    let etiqueta = v["tag_name"].as_str().unwrap_or("?").to_string();
    let activos = v["assets"].as_array().cloned().unwrap_or_default();
    let nombres: Vec<String> = activos.iter().filter_map(|a| a["name"].as_str().map(String::from)).collect();
    let nombre = elegir(&nombres, pide).ok_or("No encontré la versión para tu sistema en GitHub")?.clone();
    let activo = activos.iter().find(|a| a["name"] == nombre.as_str()).ok_or("Falta el enlace de descarga")?;
    let url = activo["browser_download_url"].as_str().ok_or("Falta el enlace de descarga")?;
    // Huella que publica GitHub para cada archivo: si no coincide, la descarga se tira.
    let huella = activo["digest"].as_str().and_then(|d| d.strip_prefix("sha256:")).map(str::to_ascii_lowercase);
    if !url.starts_with("https://github.com/") { return Err("Enlace de descarga raro; no lo bajo".into()); }
    Ok((etiqueta, nombre, url.to_string(), huella))
}

/// Baja la última versión estable desde el GitHub oficial del emulador (o la actualiza).
#[tauri::command]
pub async fn emulador_instalar(app: AppHandle, id: String) -> Result<String, String> {
    let e = EXTERNOS.iter().find(|x| x.id == id).ok_or("Emulador desconocido")?;
    if repo(e).is_empty() { return Err(format!("{} no publica descargas para tu sistema: elige su carpeta", e.nombre)); }
    let (repo, pide) = (repo(e), if cfg!(windows) { e.pide_win } else { e.pide_linux });
    // Con dirección fija (PPSSPP en Windows) no hay Releases que mirar ni huella que comparar.
    let (etiqueta, nombre, url, huella) = match e.fija_win.filter(|_| cfg!(windows)) {
        Some((v, url)) => (v.to_string(), url.rsplit('/').next().unwrap_or("emulador.zip").to_string(), url.to_string(), None),
        None => ultima(repo, pide).await?,
    };

    let dir = base(&app)?.join(e.id);
    let nuevo = dir.with_extension("nuevo");
    let _ = std::fs::remove_dir_all(&nuevo);
    std::fs::create_dir_all(&nuevo).map_err(|e| e.to_string())?;
    // v10 #4: a disco por trozos, con barra de progreso y Cancelar (descargas.rs).
    let arch = nuevo.join(&nombre);
    let (_, hecha) = match crate::descargas::a_archivo(&format!("emulador-{}", e.id), e.nombre, &url, &arch).await {
        Ok(x) => x,
        Err(m) => { let _ = std::fs::remove_dir_all(&nuevo); return Err(m); }
    };
    if let Some(h) = &huella {
        if hecha != *h {
            let _ = std::fs::remove_dir_all(&nuevo);
            return Err(format!("La descarga de {nombre} no coincide con la huella de GitHub (dañada o cambiada). No la instalé."));
        }
    }
    if nombre.to_lowercase().ends_with(".appimage") {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&arch, std::fs::Permissions::from_mode(0o755));
        }
    } else if nombre.to_lowercase().ends_with(".7z") {
        // El tar de Windows 10 no abre .7z (PCSX2 y RPCS3 vienen así): se abre dentro de REX.
        let (a, n) = (arch.clone(), nuevo.clone());
        let r = tauri::async_runtime::spawn_blocking(move || sevenz_rust2::decompress_file(&a, &n).map_err(|e| e.to_string()))
            .await.map_err(|e| e.to_string()).and_then(|r| r);
        let _ = std::fs::remove_file(&arch);
        if let Err(m) = r { let _ = std::fs::remove_dir_all(&nuevo); return Err(format!("No pude descomprimir {nombre}: {m}")); }
    } else {
        let mut t = std::process::Command::new("tar");
        t.arg("-xf").arg(&arch).arg("-C").arg(&nuevo);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            t.creation_flags(0x0800_0000);
        }
        let ok = t.status().map(|s| s.success()).unwrap_or(false);
        let _ = std::fs::remove_file(&arch);
        if !ok { let _ = std::fs::remove_dir_all(&nuevo); return Err(format!("No pude descomprimir {nombre}")); }
    }
    if programa(&nuevo, e).is_none() {
        let _ = std::fs::remove_dir_all(&nuevo);
        return Err(format!("Bajé {nombre} pero no encontré el programa dentro"));
    }
    if let Err(m) = cambiar(&dir, &nuevo, e.nombre) { let _ = std::fs::remove_dir_all(&nuevo); return Err(m); }
    let _ = std::fs::write(dir.join("rex_version.txt"), &etiqueta);
    Ok(if huella.is_some() { format!("{etiqueta} (huella comprobada)") } else { format!("{etiqueta} (GitHub no dio huella para comprobarla)") })
}

/// Usa un emulador que el usuario ya tiene (p. ej. Kyty o un PCSX2 propio).
#[tauri::command]
pub fn emulador_ubicar(app: AppHandle, id: String, carpeta_usuario: String) -> Result<(), String> {
    let e = EXTERNOS.iter().find(|x| x.id == id).ok_or("Emulador desconocido")?;
    if programa(Path::new(&carpeta_usuario), e).is_none() {
        return Err(format!("No encontré {} en esa carpeta", e.programas[0]));
    }
    let d = base(&app)?.join(e.id);
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    std::fs::write(d.join("rex_ruta.txt"), carpeta_usuario).map_err(|e| e.to_string())
}

/// Abre el emulador; con `juego` lo arranca directamente.
#[tauri::command]
pub fn emulador_jugar(app: AppHandle, id: String, juego: Option<String>) -> Result<(), String> { abrir(&app, &id, juego).map(|_| ()) }
pub(crate) fn abrir(app: &AppHandle, id: &str, juego: Option<String>) -> Result<std::process::Child, String> {
    let e = EXTERNOS.iter().find(|x| x.id == id).ok_or("Emulador desconocido")?;
    let exe = programa(&carpeta(&base(app)?, e), e).ok_or("Primero instala el emulador")?;
    let mut c = std::process::Command::new(&exe);
    if let Some(dir) = exe.parent() { c.current_dir(dir); }
    if let Some(j) = juego.filter(|j| !j.is_empty()) {
        // v10 #8: un .pkg de PS3 no se arranca, se instala (luego el juego sale en la lista de RPCS3).
        if e.id == "rpcs3" && j.to_lowercase().ends_with(".pkg") { c.arg("--installpkg").arg(j); } else { c.args(e.args).arg(j); }
    }
    c.spawn().map_err(|e| format!("No pude abrir el emulador: {e}"))
}

#[cfg(test)]
mod pruebas {
    use super::*;
    #[test]
    fn actualizar_no_pierde_partidas() {
        let b = std::env::temp_dir().join(format!("rex_emu_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&b);
        let poner = |p: &str, t: &str| { let p = b.join(p); std::fs::create_dir_all(p.parent().unwrap()).unwrap(); std::fs::write(p, t).unwrap(); };
        let leer = |p: &str| std::fs::read_to_string(b.join(p)).unwrap_or_default();
        poner("rpcs3/rpcs3.exe", "viejo"); poner("rpcs3/dev_hdd0/home/partida", "nivel 9"); poner("rpcs3/data/ajustes", "míos");
        poner("rpcs3.bak/dev_hdd0/home/otra", "perdida"); poner("rpcs3.bak/rpcs3.exe", "más viejo");
        poner("rpcs3.nuevo/rpcs3.exe", "nuevo"); poner("rpcs3.nuevo/data/base", "nueva");
        cambiar(&b.join("rpcs3"), &b.join("rpcs3.nuevo"), "RPCS3").unwrap();
        assert_eq!([leer("rpcs3/rpcs3.exe"), leer("rpcs3/dev_hdd0/home/partida"), leer("rpcs3/dev_hdd0/home/otra"), leer("rpcs3/data/ajustes"), leer("rpcs3/data/base")],
            ["nuevo", "nivel 9", "perdida", "míos", "nueva"]);
        let _ = std::fs::remove_dir_all(&b);
    }
    #[test]
    fn elige_bien() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let p = s(&["pcsx2-v2.6.3-linux-appimage-x64-Qt.AppImage", "pcsx2-v2.6.3-windows-x64-Qt-symbols.7z", "pcsx2-v2.6.3-windows-x64-Qt.7z", "pcsx2-v2.6.3-macos-Qt.tar.xz"]);
        assert_eq!(elegir(&p, EXTERNOS[0].pide_win).unwrap(), "pcsx2-v2.6.3-windows-x64-Qt.7z");
        assert_eq!(elegir(&p, EXTERNOS[0].pide_linux).unwrap(), "pcsx2-v2.6.3-linux-appimage-x64-Qt.AppImage");
        let r = s(&["rpcs3-v0.0.38_win64.7z.sha256", "rpcs3-v0.0.38-17950-a1b2c3d4_win64_msvc.7z"]);
        assert_eq!(elegir(&r, EXTERNOS[1].pide_win).unwrap(), "rpcs3-v0.0.38-17950-a1b2c3d4_win64_msvc.7z");
        let h = s(&["shadps4-macos-sdl-0.21.0.zip", "shadps4-win64-sdl-0.21.0.zip", "shadps4-linux-sdl-0.21.0.zip"]);
        assert_eq!(elegir(&h, EXTERNOS[2].pide_win).unwrap(), "shadps4-win64-sdl-0.21.0.zip");
        assert!(elegir(&s(&["algo.txt"]), EXTERNOS[2].pide_win).is_none());
        // Nombres reales comprobados el 2026-12-18 (v.0.21.0 y Kyty v0.2.0).
        assert_eq!(elegir(&s(&["Kyty-v0.2.0.zip"]), EXTERNOS[3].pide_win).unwrap(), "Kyty-v0.2.0.zip");
        assert!(EXTERNOS.iter().filter(|e| e.id == "shadps4" || e.id == "kyty").all(|e| !e.experimental.is_empty()));
    }
}
