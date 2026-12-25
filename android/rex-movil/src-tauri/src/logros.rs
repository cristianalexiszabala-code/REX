//! Logros del celular: entrega a la página lo que RexPs1.kt (otro proceso) anotó de cada rato jugado.
//! Las reglas y la pantalla están en movil/rex-logros.js. Firmado: CAZU
use serde_json::Value;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

const CONSOLAS: [&str; 3] = ["ps1", "psp", "ps2"];
fn raiz(app: &AppHandle) -> Result<PathBuf, String> { app.path().app_data_dir().map_err(|e| e.to_string()) }

/// Aparta lo anotado y lo lee. Lo apartado se queda hasta `borrar`: si REX se cierra antes, se entrega otra vez.
fn leer(raiz: &Path) -> Vec<Value> {
    let mut v = Vec::new();
    for c in CONSOLAS {
        let (nuevo, aparte) = (raiz.join(c).join("jugado.jsonl"), raiz.join(c).join("jugado.leido"));
        if !aparte.exists() { let _ = std::fs::rename(&nuevo, &aparte); }
        let Ok(t) = std::fs::read(&aparte) else { continue };
        v.extend(String::from_utf8_lossy(&t).lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()));
    }
    v
}
fn borrar(raiz: &Path) { for c in CONSOLAS { let _ = std::fs::remove_file(raiz.join(c).join("jugado.leido")); } }

/// Ratos jugados sin contar: `{id, titulo, consola, s, fin, truco, guardo}`.
#[tauri::command]
pub fn logros_leer(app: AppHandle) -> Result<Vec<Value>, String> { Ok(leer(&raiz(&app)?)) }
/// La página ya los sumó y los guardó.
#[tauri::command]
pub fn logros_listo(app: AppHandle) -> Result<(), String> { borrar(&raiz(&app)?); Ok(()) }

#[cfg(test)]
mod pruebas {
    #[test]
    fn no_se_pierde_ni_se_repite() {
        let d = std::env::temp_dir().join(format!("rex-logros-{}", std::process::id()));
        std::fs::create_dir_all(d.join("psp")).unwrap();
        let f = d.join("psp/jugado.jsonl");
        std::fs::write(&f, "{\"s\":60}\n{\"s\":5").unwrap(); // la segunda línea quedó a medias
        assert_eq!(super::leer(&d).len(), 1);
        std::fs::write(&f, "{\"s\":7}\n").unwrap(); // se jugó otra vez antes de confirmar
        assert_eq!(super::leer(&d)[0]["s"], 60);
        super::borrar(&d);
        assert_eq!(super::leer(&d)[0]["s"], 7);
        super::borrar(&d);
        assert!(super::leer(&d).is_empty());
        std::fs::remove_dir_all(d).unwrap();
    }
}
