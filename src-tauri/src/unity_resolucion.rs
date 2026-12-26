//! Juegos Unity a menor resolución (tecnologías «unity_900» y «unity_720»). Se abren con los
//! argumentos oficiales `-screen-width` y `-screen-height`. En Windows Unity recuerda la última
//! resolución en el registro: antes de abrir se guardan los valores y al cerrar el juego se
//! devuelven, solo si siguen siendo los que puso REX (si la cambiaste dentro del juego, se respeta).

use std::collections::BTreeMap;
use std::path::Path;

/// Valores de Unity que se guardan (les sigue un sufijo «_h123…»).
const VALORES: [&str; 3] = ["Screenmanager Resolution Width", "Screenmanager Resolution Height", "Screenmanager Resolution Use Native"];

#[derive(serde::Serialize, serde::Deserialize, Clone, Default)]
struct Guardado {
    puesto: (u32, u32),
    /// Los de antes. Vacío = el juego aún no tenía ninguno (se borran los que deje).
    antes: BTreeMap<String, u32>,
}

/// Resolución que pidió el jugador para este juego, solo si es de Unity.
pub fn pedida(motor: Option<&str>, tecnologias: &[String]) -> Option<(u32, u32)> {
    if !motor.is_some_and(|m| m.starts_with("Unity")) {
        return None;
    }
    tecnologias.iter().find_map(|t| match t.as_str() {
        "unity_900" => Some((1600, 900)),
        "unity_720" => Some((1280, 720)),
        _ => None,
    })
}

/// La pantalla es más grande que lo pedido.
pub fn cabe(pantalla: (u32, u32), pedida: (u32, u32)) -> bool {
    pantalla.0 >= pedida.0 && pantalla.1 >= pedida.1 && pantalla != pedida
}

pub fn argumentos((w, h): (u32, u32)) -> [String; 4] {
    ["-screen-width".into(), w.to_string(), "-screen-height".into(), h.to_string()]
}

/// Clave del registro a partir de app.info (línea 1 = empresa, línea 2 = producto).
fn clave_de(app_info: &str) -> Option<String> {
    let mut l = app_info.trim_start_matches('\u{feff}').lines().map(str::trim);
    let (empresa, producto) = (l.next()?, l.next()?);
    let bien = |s: &str| !s.is_empty() && !s.contains(['\\', '"']);
    (bien(empresa) && bien(producto)).then(|| format!(r"HKCU\Software\{empresa}\{producto}"))
}

/// Los valores que interesan de la salida de `reg query`.
fn leer_valores(salida: &str) -> BTreeMap<String, u32> {
    salida
        .lines()
        .filter_map(|l| {
            let (nombre, valor) = l.split_once("REG_DWORD")?;
            let nombre = nombre.trim();
            let valor = u32::from_str_radix(valor.trim().trim_start_matches("0x"), 16).ok()?;
            VALORES.iter().any(|v| nombre.starts_with(v)).then(|| (nombre.to_string(), valor))
        })
        .collect()
}

/// ¿Siguen el ancho y el alto como los puso REX?
fn sigue_igual(ahora: &BTreeMap<String, u32>, puesto: (u32, u32)) -> bool {
    let de = |prefijo: &str| ahora.iter().find(|(n, _)| n.starts_with(prefijo)).map(|(_, v)| *v);
    de(VALORES[0]) == Some(puesto.0) && de(VALORES[1]) == Some(puesto.1)
}

#[cfg(windows)]
fn reg(args: &[&str]) -> Option<String> {
    use std::os::windows::process::CommandExt;
    let o = std::process::Command::new("reg").args(args).creation_flags(0x0800_0000).output().ok()?;
    o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
}
#[cfg(not(windows))]
fn reg(_: &[&str]) -> Option<String> {
    None
}

fn archivo(datos: &Path) -> std::path::PathBuf {
    datos.join("unity_resolucion.json")
}
fn leer(datos: &Path) -> BTreeMap<String, Guardado> {
    std::fs::read_to_string(archivo(datos)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}
fn escribir(datos: &Path, m: &BTreeMap<String, Guardado>) -> bool {
    if m.is_empty() {
        let _ = std::fs::remove_file(archivo(datos));
        return true;
    }
    let _ = std::fs::create_dir_all(datos);
    serde_json::to_string(m).is_ok_and(|t| std::fs::write(archivo(datos), t).is_ok())
}

/// Antes de abrir: apunta los valores de ahora. Devuelve la clave a devolver al cerrar
/// (None fuera de Windows o si no se sabe cuál es: entonces solo van los argumentos).
pub fn preparar(datos: &Path, exe: &Path, puesto: (u32, u32)) -> Option<String> {
    if !cfg!(windows) {
        return None;
    }
    let nombre = format!("{}_Data", exe.file_stem()?.to_string_lossy());
    let info = std::fs::read_to_string(exe.parent()?.join(nombre).join("app.info")).ok()?;
    let clave = clave_de(&info)?;
    let mut m = leer(datos);
    // Si quedó pendiente de otra vez, los de antes son aquellos y no los que dejó REX.
    let antes = match m.get(&clave) {
        Some(g) => g.antes.clone(),
        None => reg(&["query", &clave]).map(|s| leer_valores(&s)).unwrap_or_default(),
    };
    m.insert(clave.clone(), Guardado { puesto, antes });
    escribir(datos, &m).then_some(clave)
}

/// Al cerrar el juego. Si el registro no deja escribir, queda apuntado para el próximo arranque.
pub fn devolver(datos: &Path, clave: &str) {
    let mut m = leer(datos);
    let Some(g) = m.get(clave) else { return };
    let ahora = reg(&["query", clave]).map(|s| leer_valores(&s)).unwrap_or_default();
    let mut bien = true;
    if sigue_igual(&ahora, g.puesto) {
        for nombre in ahora.keys() {
            bien &= match g.antes.get(nombre) {
                Some(v) => reg(&["add", clave, "/v", nombre, "/t", "REG_DWORD", "/d", &v.to_string(), "/f"]),
                None => reg(&["delete", clave, "/v", nombre, "/f"]),
            }
            .is_some();
        }
    }
    if bien {
        m.remove(clave);
        escribir(datos, &m);
    }
}

/// Al abrir REX: lo que quedó sin devolver (REX se cerró con el juego abierto).
pub fn recuperar(datos: &Path) {
    for clave in leer(datos).keys() {
        devolver(datos, clave);
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn solo_unity_y_si_la_pantalla_es_mayor() {
        let t = vec!["unity_720".to_string()];
        assert_eq!(pedida(Some("Unity (IL2CPP)"), &t), Some((1280, 720)));
        assert_eq!(pedida(Some("Godot"), &t), None);
        assert!(cabe((1920, 1080), (1600, 900)));
        assert!(!cabe((1280, 720), (1280, 720)));
        assert!(!cabe((1366, 768), (1600, 900)));
    }

    #[test]
    fn lee_app_info() {
        assert_eq!(clave_de("\u{feff}Team Cherry\r\nHollow Knight\r\n").as_deref(), Some(r"HKCU\Software\Team Cherry\Hollow Knight"));
        assert_eq!(clave_de("solo\n"), None);
        assert_eq!(clave_de("a\\b\nc"), None);
    }

    #[test]
    fn decide_si_devolver() {
        let s = "\r\nHKEY_CURRENT_USER\\Software\\A\\B\r\n    Screenmanager Resolution Width_h182942802    REG_DWORD    0x500\r\n    Screenmanager Resolution Height_h2627697771    REG_DWORD    0x2d0\r\n    Screenmanager Resolution Window Width_h1    REG_DWORD    0x320\r\n    otro    REG_DWORD    0x1\r\n";
        let v = leer_valores(s);
        assert_eq!(v.len(), 2);
        assert!(sigue_igual(&v, (1280, 720)));
        assert!(!sigue_igual(&v, (1600, 900)));
        assert!(!sigue_igual(&BTreeMap::new(), (1280, 720)));
    }
}
