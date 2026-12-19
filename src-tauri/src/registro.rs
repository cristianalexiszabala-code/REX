// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Registro de errores: un archivo de texto en la carpeta de registros de REX
//! (Windows: %LOCALAPPDATA%\<id>\logs\rex.log). Guarda errores de Rust y de la interfaz,
//! los «panic» con dónde pasaron y si la vez anterior REX se cerró de golpe.
//! Rota solo: al pasar de 1 MB pasa a rex.1.log y guarda como mucho 3 viejos.
//! Nunca sale del PC: «Algo no funciona» muestra las últimas líneas, ya limpias.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

const TOPE: u64 = 1024 * 1024;
const VIEJOS: u32 = 3;
const MARCA: &str = "sesion.abierta";

static CARPETA: OnceLock<PathBuf> = OnceLock::new();
static CANDADO: Mutex<()> = Mutex::new(());
/// Qué pasó la vez anterior, si REX no se cerró bien (para avisar al abrir).
static CIERRE_ANTERIOR: OnceLock<String> = OnceLock::new();

fn archivo(n: u32) -> Option<PathBuf> {
    let c = CARPETA.get()?;
    Some(if n == 0 { c.join("rex.log") } else { c.join(format!("rex.{n}.log")) })
}

/// Fecha y hora en UTC sin dependencias (AAAA-MM-DD HH:MM:SS).
fn hora() -> String {
    let s = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let (dias, seg) = (s.div_euclid(86_400), s.rem_euclid(86_400));
    // Algoritmo de días civiles (Howard Hinnant).
    let z = dias + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let a = yoe + era * 400 + i64::from(m <= 2);
    format!("{a:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", seg / 3600, seg / 60 % 60, seg % 60)
}

fn rotar() {
    let Some(actual) = archivo(0) else { return };
    if fs::metadata(&actual).map(|m| m.len() < TOPE).unwrap_or(true) {
        return;
    }
    for n in (1..VIEJOS).rev() {
        if let (Some(a), Some(b)) = (archivo(n), archivo(n + 1)) {
            let _ = fs::rename(a, b);
        }
    }
    if let Some(uno) = archivo(1) {
        let _ = fs::rename(actual, uno);
    }
}

/// Escribe una línea. Si no hay carpeta (aún no arrancó) no hace nada.
pub fn anotar(nivel: &str, texto: &str) {
    let Some(ruta) = archivo(0) else { return };
    let _g = CANDADO.lock().unwrap_or_else(|e| e.into_inner());
    rotar();
    let texto: String = texto.chars().take(4000).collect::<String>().replace('\n', "\n    ");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(ruta) {
        let _ = writeln!(f, "[{} UTC] {nivel:<5} {texto}", hora());
    }
}

/// Arranca el registro: carpeta, aviso de cierre de golpe y captura de «panic».
pub fn iniciar(carpeta: PathBuf) {
    if fs::create_dir_all(&carpeta).is_err() || CARPETA.set(carpeta.clone()).is_err() {
        return;
    }
    let marca = carpeta.join(MARCA);
    if let Ok(antes) = fs::read_to_string(&marca) {
        let t = if antes.trim().is_empty() {
            "La vez anterior REX se cerró de golpe (sin cerrar normal).".to_string()
        } else {
            format!("La vez anterior REX se cerró por un error: {}", antes.trim())
        };
        anotar("AVISO", &t);
        let _ = CIERRE_ANTERIOR.set(t);
    }
    let _ = fs::write(&marca, "");
    anotar(
        "INFO",
        &format!("REX {} abierto ({} {})", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH),
    );
    let previo = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let donde = info.location().map(|l| format!(" en {}:{}", l.file(), l.line())).unwrap_or_default();
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_else(|| "(sin mensaje)".into());
        let hilo = std::thread::current().name().unwrap_or("?").to_string();
        let resumen = format!("{msg}{donde} (hilo {hilo})");
        anotar("PANIC", &format!("{resumen}\n{}", std::backtrace::Backtrace::force_capture()));
        // Si este panic tumba a REX, la próxima vez se avisa con el motivo.
        if let Some(c) = CARPETA.get() {
            let _ = fs::write(c.join(MARCA), &resumen);
        }
        previo(info);
    }));
}

/// REX se cierra bien: borra la marca para no avisar la próxima vez.
pub fn cerrar_bien() {
    anotar("INFO", "REX cerrado");
    if let Some(c) = CARPETA.get() {
        let _ = fs::remove_file(c.join(MARCA));
    }
}

/// Últimas `n` líneas (del actual y, si hace falta, del anterior), ya sin datos personales.
pub fn ultimas(n: usize) -> String {
    let _g = CANDADO.lock().unwrap_or_else(|e| e.into_inner());
    let mut lineas: Vec<String> = Vec::new();
    for i in 0..=1 {
        let Some(t) = archivo(i).and_then(|r| fs::read_to_string(r).ok()) else { continue };
        let mut estas: Vec<String> = t.lines().map(str::to_string).collect();
        estas.append(&mut lineas);
        lineas = estas;
        if lineas.len() >= n {
            break;
        }
    }
    let desde = lineas.len().saturating_sub(n);
    crate::ayuda::limpiar(&lineas[desde..].join("\n"))
}

/// La interfaz anota sus errores aquí (errores JS, comandos que fallaron, avisos rojos).
#[tauri::command]
pub fn registro_anotar(nivel: String, texto: String) {
    let nivel = match nivel.as_str() {
        "ERROR" | "AVISO" | "INFO" => nivel,
        _ => "UI".into(),
    };
    anotar(&nivel, &format!("[UI] {texto}"));
}

/// Si la vez anterior REX no se cerró bien, el motivo (una vez por arranque).
#[tauri::command]
pub fn registro_cierre_anterior() -> Option<String> {
    CIERRE_ANTERIOR.get().cloned()
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn hora_bien_formada() {
        let h = hora();
        assert_eq!(h.len(), 19);
        assert!(h.starts_with("20"));
    }

    #[test]
    fn anota_rota_y_lee() {
        let dir = std::env::temp_dir().join(format!("rex_registro_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        iniciar(dir.clone());
        anotar("ERROR", "algo falló en C:\\Users\\Pepito\\juego");
        let t = ultimas(5);
        assert!(t.contains("algo falló"));
        assert!(!t.contains("Pepito"));
        // Rotación: llenar más de 1 MB.
        let grande = "x".repeat(3900);
        for _ in 0..300 {
            anotar("INFO", &grande);
        }
        assert!(dir.join("rex.1.log").exists());
        assert!(fs::metadata(dir.join("rex.log")).unwrap().len() < TOPE);
        cerrar_bien();
        assert!(!dir.join(MARCA).exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
