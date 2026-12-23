//! Juegos de Rockstar y su Launcher (v0.40) — CAZU — GPL-3.0-or-later
//! Solo LEE el registro de Windows: qué juegos dejó instalados el Rockstar Games Launcher y dónde.
//! El Launcher anota cada juego en «Desinstalar programas» con `…\Launcher.exe" -uninstall=<título>`.
use crate::tiendas::{reg_bloques, Instalado};
use std::path::{Path, PathBuf};

struct Titulo {
    id: &'static str,
    nombre: &'static str,
    /// Con qué .exe se abre; el primero que exista en la carpeta.
    exes: &'static [&'static str],
    /// Su número en Steam: de ahí REX saca el nombre y la portada.
    steam: &'static str,
}

const TITULOS: &[Titulo] = &[
    Titulo { id: "gta5", nombre: "Grand Theft Auto V", exes: &["PlayGTAV.exe", "GTA5.exe"], steam: "271590" },
    Titulo { id: "gta5_gen9", nombre: "Grand Theft Auto V Enhanced", exes: &["PlayGTAV.exe", "GTA5_Enhanced.exe"], steam: "3240220" },
    Titulo { id: "rdr2", nombre: "Red Dead Redemption 2", exes: &["RDR2.exe"], steam: "1174180" },
    Titulo { id: "rdr", nombre: "Red Dead Redemption", exes: &["PlayRDR.exe", "RDR.exe"], steam: "2668510" },
    Titulo { id: "gta4", nombre: "Grand Theft Auto IV", exes: &["PlayGTAIV.exe", "GTAIV.exe"], steam: "12210" },
    Titulo { id: "mp3", nombre: "Max Payne 3", exes: &["PlayMaxPayne3.exe", "MaxPayne3.exe"], steam: "204100" },
    Titulo { id: "lanoire", nombre: "L.A. Noire", exes: &["LANoire.exe"], steam: "110800" },
    Titulo { id: "bully", nombre: "Bully: Scholarship Edition", exes: &["Bully.exe"], steam: "12200" },
    Titulo { id: "gta3", nombre: "Grand Theft Auto III", exes: &["gta3.exe"], steam: "12100" },
    Titulo { id: "gtavc", nombre: "Grand Theft Auto: Vice City", exes: &["gta-vc.exe"], steam: "12110" },
    Titulo { id: "gtasa", nombre: "Grand Theft Auto: San Andreas", exes: &["gta_sa.exe", "gta-sa.exe"], steam: "12120" },
    Titulo { id: "gta3unreal", nombre: "GTA III: The Definitive Edition", exes: &["Gameface/Binaries/Win64/LibertyCity.exe"], steam: "1546970" },
    Titulo { id: "gtavcunreal", nombre: "GTA Vice City: The Definitive Edition", exes: &["Gameface/Binaries/Win64/ViceCity.exe"], steam: "1546990" },
    Titulo { id: "gtasaunreal", nombre: "GTA San Andreas: The Definitive Edition", exes: &["Gameface/Binaries/Win64/SanAndreas.exe"], steam: "1547000" },
];

fn exe_en(t: &Titulo, carpeta: &Path) -> Option<PathBuf> {
    t.exes.iter().map(|e| carpeta.join(e)).find(|p| p.is_file())
}

/// El .exe correcto si la carpeta es de un juego de Rockstar (venga de Steam, Epic o su Launcher).
/// Sin esto REX elegiría el más grande (GTA5.exe), que se salta el arranque normal.
pub fn exe_de(carpeta: &Path) -> Option<PathBuf> {
    // Lo que distingue a cada juego es su .exe propio, no el «Play…» que comparten las dos ediciones de GTA V.
    TITULOS.iter().find(|t| t.exes.last().is_some_and(|e| carpeta.join(e).is_file())).and_then(|t| exe_en(t, carpeta))
}

/// Número de Steam de un título del Launcher ("gta5" → "271590").
pub fn steam_de(id: &str) -> Option<&'static str> {
    TITULOS.iter().find(|t| t.id == id).map(|t| t.steam)
}

/// `"C:\…\Launcher.exe" -enableFullMode -uninstall=gta5` → "gta5".
fn titulo_de(orden: &str) -> Option<&'static Titulo> {
    let b = orden.to_lowercase();
    if !b.contains("launcher.exe") && !b.contains("uninstall.exe") {
        return None;
    }
    let id: String = b.split("uninstall=").last().filter(|_| b.contains("uninstall="))?
        .trim_start_matches('"').chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    TITULOS.iter().find(|t| t.id == id)
}

/// Juegos del Launcher a partir de la salida de `reg query …\Uninstall /s`.
pub fn de_registro(t: &str) -> Vec<Instalado> {
    let mut v: Vec<Instalado> = Vec::new();
    for (_, vals) in reg_bloques(t) {
        let get = |k: &str| vals.iter().find(|(n, _)| n.eq_ignore_ascii_case(k)).map(|x| x.1.as_str()).unwrap_or("");
        let Some(tit) = titulo_de(get("UninstallString")) else { continue };
        let dir = get("InstallLocation").trim().trim_matches('"').trim_end_matches('\\');
        if dir.is_empty() {
            continue;
        }
        let carpeta = PathBuf::from(dir);
        let id = format!("rockstar:{}", tit.id);
        if v.iter().any(|x| x.id.as_deref() == Some(&id)) {
            continue;
        }
        v.push(Instalado { tienda: "Rockstar", nombre: tit.nombre.into(), exe: exe_en(tit, &carpeta), carpeta, portada: None, id: Some(id) });
    }
    v
}

/// (juegos instalados, ¿está el Rockstar Games Launcher?)
pub fn instalados() -> (Vec<Instalado>, bool) {
    #[cfg(windows)]
    {
        use crate::tiendas::{reg, reg_valor};
        let mut t = String::new();
        for k in [
            r"HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            r"HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall",
        ] {
            t.push_str(&reg(&["query", k, "/s"]).unwrap_or_default());
            t.push('\n');
        }
        let v = de_registro(&t).into_iter().filter(|i| i.exe.is_some()).collect();
        let launcher = [r"HKLM\SOFTWARE\WOW6432Node\Rockstar Games\Launcher", r"HKLM\SOFTWARE\Rockstar Games\Launcher"]
            .iter()
            .filter_map(|k| reg_valor(k, "InstallFolder"))
            .chain([r"C:\Program Files\Rockstar Games\Launcher".to_string()])
            .any(|d| Path::new(&d).join("Launcher.exe").is_file());
        (v, launcher)
    }
    #[cfg(not(windows))]
    (Vec::new(), false)
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn lee_los_juegos_del_launcher() {
        let t = "HKEY_LOCAL_MACHINE\\SOFTWARE\\X\\Uninstall\\{5EFC6C07}\r\n    InstallLocation    REG_SZ    \"D:\\Juegos\\GTA V\\\"\r\n    UninstallString    REG_SZ    \"C:\\Program Files\\Rockstar Games\\Launcher\\Launcher.exe\" -enableFullMode -uninstall=gta5\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\X\\Uninstall\\Otro\r\n    InstallLocation    REG_SZ    C:\\Otro\r\n    UninstallString    REG_SZ    C:\\Otro\\unins000.exe\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\X\\Uninstall\\RDR2\r\n    InstallLocation    REG_SZ    D:\\RDR2\r\n    UninstallString    REG_SZ    \"C:\\Program Files\\Rockstar Games\\Launcher\\Launcher.exe\" -uninstall=rdr2\r\n\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\X\\Uninstall\\Rockstar Games Launcher\r\n    UninstallString    REG_SZ    \"C:\\Program Files\\Rockstar Games\\Launcher\\uninstall.exe\"\r\n";
        let v = de_registro(t);
        assert_eq!(v.iter().map(|i| i.id.clone().unwrap()).collect::<Vec<_>>(), ["rockstar:gta5", "rockstar:rdr2"]);
        assert_eq!(v[0].carpeta, PathBuf::from("D:\\Juegos\\GTA V"));
        assert_eq!(steam_de("gta5_gen9"), Some("3240220"));
    }

    #[test]
    fn elige_el_exe_que_abre_el_launcher() {
        let d = std::env::temp_dir().join(format!("rex_rockstar_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("GTA5_Enhanced.exe"), "").unwrap();
        assert!(exe_de(&d).unwrap().ends_with("GTA5_Enhanced.exe"));
        std::fs::write(d.join("PlayGTAV.exe"), "").unwrap();
        assert!(exe_de(&d).unwrap().ends_with("PlayGTAV.exe"));
        let _ = std::fs::remove_dir_all(&d);
    }
}
