//! Emuladores externos (v0.37) — CAZU — GPL-3.0-or-later
//! PS2 (PCSX2), PS3 (RPCS3) y PS4 (shadPS4): programas libres y gratuitos que REX baja de su
//! GitHub oficial (última versión estable) y abre con el juego del usuario. REX no trae BIOS,
//! firmware ni juegos. PS5: Kyty (InoriRus/Kyty, MIT) es muy experimental (solo homebrew de PS5 y
//! juegos simples de PS4) y no publica descargas: el usuario elige la carpeta donde lo tiene.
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
    /// Palabras que debe tener el archivo de la versión (todas) en Windows / Linux.
    pide_win: &'static [&'static str],
    pide_linux: &'static [&'static str],
    /// Programa a buscar dentro de lo descomprimido (sin .exe).
    programas: &'static [&'static str],
    /// Argumentos antes de la ruta del juego.
    args: &'static [&'static str],
    pub necesita: &'static str,
    pub juegos: &'static [&'static str],
}

pub const EXTERNOS: &[Externo] = &[
    Externo {
        id: "pcsx2", consola: "PlayStation 2", nombre: "PCSX2",
        repo_win: "PCSX2/pcsx2", repo_linux: "PCSX2/pcsx2",
        pide_win: &["windows", "x64", ".7z"], pide_linux: &["linux", ".appimage"],
        programas: &["pcsx2-qt", "pcsx2"], args: &["--"],
        necesita: "BIOS de tu PS2 (se pone en la carpeta bios de PCSX2 la primera vez que lo abres).",
        juegos: &["iso", "chd", "cso", "bin", "cue", "gz"],
    },
    Externo {
        id: "rpcs3", consola: "PlayStation 3", nombre: "RPCS3",
        repo_win: "RPCS3/rpcs3-binaries-win", repo_linux: "RPCS3/rpcs3-binaries-linux",
        pide_win: &["win64", ".7z"], pide_linux: &["x86_64", ".appimage"],
        programas: &["rpcs3"], args: &["--no-gui"],
        necesita: "Firmware oficial de PS3 (PS3UPDAT.PUP, gratis en la web de PlayStation): instálalo una vez desde RPCS3.",
        juegos: &["bin", "iso", "pkg"],
    },
    Externo {
        id: "shadps4", consola: "PlayStation 4", nombre: "shadPS4 (experimental)",
        repo_win: "shadps4-emu/shadPS4", repo_linux: "shadps4-emu/shadPS4",
        pide_win: &["win64", ".zip"], pide_linux: &["linux", ".zip"],
        programas: &["shadps4", "shadPS4"], args: &["-g"],
        necesita: "Juegos de tu PS4 ya volcados (carpeta con eboot.bin). Pocos juegos funcionan bien todavía.",
        juegos: &["bin"],
    },
    Externo {
        id: "kyty", consola: "PlayStation 5", nombre: "Kyty (muy experimental)",
        repo_win: "", repo_linux: "",
        pide_win: &[], pide_linux: &[],
        programas: &["fc_script"], args: &[],
        necesita: "Kyty no publica descargas: bájalo o compílalo desde github.com/InoriRus/Kyty y elige su carpeta. Solo corre homebrew de PS5. Ojo: otros \"emuladores de PS5\" son estafas o virus.",
        juegos: &["lua"],
    },
];

#[derive(Serialize)]
pub struct EstadoExterno {
    id: &'static str, consola: &'static str, nombre: &'static str,
    necesita: &'static str, juegos: &'static [&'static str],
    instalado: bool, version: Option<String>, carpeta: String, manual: bool,
}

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
fn programa(dir: &Path, e: &Externo) -> Option<PathBuf> {
    let mut pila = vec![(dir.to_path_buf(), 0)];
    while let Some((d, n)) = pila.pop() {
        for f in std::fs::read_dir(&d).ok()?.flatten() {
            let p = f.path();
            if p.is_dir() { if n < 3 { pila.push((p, n + 1)); } continue; }
            let nombre = p.file_name()?.to_string_lossy().to_lowercase();
            let ok = e.programas.iter().any(|x| {
                let x = x.to_lowercase();
                if cfg!(windows) { nombre == format!("{x}.exe") } else { nombre == x || (nombre.starts_with(&x) && nombre.ends_with(".appimage")) }
            });
            if ok { return Some(p); }
        }
    }
    None
}

/// Elige el archivo de la versión: tiene todas las palabras pedidas, termina en la extensión
/// pedida (la última) y no es de símbolos/depuración ni una huella .sha256.
pub fn elegir<'a>(nombres: &'a [String], pide: &[&str]) -> Option<&'a String> {
    nombres.iter().find(|n| {
        let n = n.to_lowercase();
        pide.iter().all(|p| n.contains(p)) && pide.last().is_some_and(|x| n.ends_with(x)) && !["symbols", "debug", "pdb", "arm64", "aarch64"].iter().any(|x| n.contains(x))
    })
}

#[tauri::command]
pub fn emuladores_lista(app: AppHandle) -> Result<Vec<EstadoExterno>, String> {
    let b = base(&app)?;
    Ok(EXTERNOS.iter().map(|e| {
        let d = carpeta(&b, e);
        EstadoExterno {
            id: e.id, consola: e.consola, nombre: e.nombre, necesita: e.necesita, juegos: e.juegos,
            instalado: programa(&d, e).is_some(),
            version: std::fs::read_to_string(b.join(e.id).join("rex_version.txt")).ok(),
            manual: e.repo_win.is_empty(),
            carpeta: d.to_string_lossy().into_owned(),
        }
    }).collect())
}

/// Baja la última versión estable desde el GitHub oficial del emulador (o la actualiza).
#[tauri::command]
pub async fn emulador_instalar(app: AppHandle, id: String) -> Result<String, String> {
    let e = EXTERNOS.iter().find(|x| x.id == id).ok_or("Emulador desconocido")?;
    if e.repo_win.is_empty() { return Err(format!("{} no publica descargas: elige su carpeta", e.nombre)); }
    let (repo, pide) = if cfg!(windows) { (e.repo_win, e.pide_win) } else { (e.repo_linux, e.pide_linux) };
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

    let dir = base(&app)?.join(e.id);
    let nuevo = dir.with_extension("nuevo");
    let _ = std::fs::remove_dir_all(&nuevo);
    std::fs::create_dir_all(&nuevo).map_err(|e| e.to_string())?;
    // v10 #4: a disco por trozos, con barra de progreso y Cancelar (descargas.rs).
    let arch = nuevo.join(&nombre);
    let (_, hecha) = match crate::descargas::a_archivo(&format!("emulador-{}", e.id), e.nombre, url, &arch).await {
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
    // Cambio seguro: la versión vieja queda como .bak hasta que la nueva está lista.
    let bak = dir.with_extension("bak");
    let _ = std::fs::remove_dir_all(&bak);
    if dir.exists() { std::fs::rename(&dir, &bak).map_err(|e| e.to_string())?; }
    std::fs::rename(&nuevo, &dir).map_err(|e| e.to_string())?;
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
pub fn emulador_jugar(app: AppHandle, id: String, juego: Option<String>) -> Result<(), String> {
    let e = EXTERNOS.iter().find(|x| x.id == id).ok_or("Emulador desconocido")?;
    let exe = programa(&carpeta(&base(&app)?, e), e).ok_or("Primero instala el emulador")?;
    let mut c = std::process::Command::new(&exe);
    if let Some(dir) = exe.parent() { c.current_dir(dir); }
    if let Some(j) = juego.filter(|j| !j.is_empty()) {
        // v10 #8: un .pkg de PS3 no se arranca, se instala (luego el juego sale en la lista de RPCS3).
        if e.id == "rpcs3" && j.to_lowercase().ends_with(".pkg") { c.arg("--installpkg").arg(j); } else { c.args(e.args).arg(j); }
    }
    c.spawn().map_err(|e| format!("No pude abrir el emulador: {e}"))?;
    Ok(())
}

#[cfg(test)]
mod pruebas {
    use super::*;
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
    }
}
