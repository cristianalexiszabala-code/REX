// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Botón «Algo no funciona»: arma un informe para pedir ayuda. No envía nada solo:
//! el usuario lo ve completo (y lo puede editar) antes de copiarlo o abrir GitHub.
//! Se quitan nombres de usuario y del PC, rutas personales, correos, IP y todo lo que
//! parezca una clave.

use regex::Regex;
use std::sync::LazyLock;
use tauri::AppHandle;

const REPO_POR_DEFECTO: &str = "cristianalexiszabala-code/REX";

/// Datos del sistema + lo que manda la interfaz (página, juego, últimos errores), ya limpio.
#[tauri::command(async)]
pub fn ayuda_informe(extra: String, registro: Option<bool>) -> String {
    let mut s = String::from("## Informe de REX («Algo no funciona»)\n\n");
    s += &format!("- REX: {}\n", env!("CARGO_PKG_VERSION"));
    s += &format!(
        "- Sistema: {} ({})\n",
        sysinfo::System::long_os_version().unwrap_or_else(|_| std::env::consts::OS.into()),
        std::env::consts::ARCH
    );
    if let Ok(mut sys) = sysinfo::System::new() {
        sys.refresh_memory();
        s += &format!("- RAM: {:.1} GB\n", sys.total_memory() as f64 / 1_073_741_824.0);
    }
    s += "\n";
    s += extra.trim();
    s += "\n";
    // Últimas líneas de rex.log (errores de Rust, de la interfaz y cierres de golpe).
    if registro.unwrap_or(true) {
        let r = crate::registro::ultimas(60);
        if !r.trim().is_empty() {
            s += &format!("\n### Registro de REX (últimas líneas)\n```\n{}\n```\n", r.trim());
        }
    }
    limpiar(&s)
}

/// Abre en el navegador un «issue» nuevo con el informe escrito. El usuario decide si lo envía.
#[tauri::command]
/// Devuelve true si el informe no cupo entero (la interfaz copia el completo al portapapeles).
pub fn ayuda_abrir_github(app: AppHandle, texto: String) -> Result<bool, String> {
    let repo = crate::actualizador::repo(&app).unwrap_or_else(|| REPO_POR_DEFECTO.into());
    let (cuerpo, cortado) = cuerpo_que_cabe(&limpiar(&texto), TOPE_URL);
    let url = format!(
        "https://github.com/{repo}/issues/new?title={}&body={}",
        codificar("Algo no funciona"),
        cuerpo
    );
    abrir_navegador(&url).map(|_| cortado)
}

fn abrir_navegador(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    let programa = "explorer";
    #[cfg(target_os = "macos")]
    let programa = "open";
    #[cfg(not(any(windows, target_os = "macos")))]
    let programa = "xdg-open";
    std::process::Command::new(programa).arg(url).spawn().map(|_| ()).map_err(|e| format!("No pude abrir el navegador: {e}"))
}

/// Página de la web de REX donde la gente manda fallos, ideas y opiniones.
const PAGINA_OPINAR: &str = "https://cristianalexiszabala-code.github.io/REX/opinar.html";

/// Abre esa página con el tipo, la versión, el sistema y (si hay) el informe ya escritos.
/// No envía nada: la persona lo manda desde la página. Devuelve true si el informe no cupo entero.
#[tauri::command]
pub fn ayuda_abrir_opinar(tipo: String, texto: Option<String>) -> Result<bool, String> {
    let so = match std::env::consts::OS {
        "macos" => "mac",
        s => s,
    };
    let (url, cortado) = url_opinar(&tipo, env!("CARGO_PKG_VERSION"), so, texto.as_deref());
    abrir_navegador(&url).map(|_| cortado)
}

/// El informe va detrás de «#»: esa parte de la dirección no viaja al servidor.
fn url_opinar(tipo: &str, version: &str, so: &str, texto: Option<&str>) -> (String, bool) {
    let tipo = if ["falla", "idea", "consejo", "opinion"].contains(&tipo) { tipo } else { "opinion" };
    let mut url = format!("{PAGINA_OPINAR}?tipo={tipo}&v={}&so={}", codificar(version), codificar(so));
    let mut cortado = false;
    if let Some(t) = texto.filter(|t| !t.trim().is_empty()) {
        let (cuerpo, c) = cuerpo_que_cabe(&limpiar(t), TOPE_URL);
        url.push_str("#informe=");
        url.push_str(&cuerpo);
        cortado = c;
    }
    (url, cortado)
}

/// GitHub rechaza direcciones de más de ~8 KB. Se mide el texto YA codificado (una tilde
/// ocupa 6 letras: %C3%A1) y se corta por letras enteras.
const TOPE_URL: usize = 6000;

fn cuerpo_que_cabe(texto: &str, tope: usize) -> (String, bool) {
    let mut out = String::new();
    for c in texto.chars() {
        let mut b = [0u8; 4];
        let trozo = codificar(c.encode_utf8(&mut b));
        if out.len() + trozo.len() > tope {
            out.push_str(&codificar("\n…(informe recortado: el completo está copiado, pégalo aquí)"));
            return (out, true);
        }
        out.push_str(&trozo);
    }
    (out, false)
}

fn codificar(t: &str) -> String {
    t.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

static REGLAS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    [
        // Rutas con el nombre de usuario (también con barras dobles, como salen en JSON).
        (r#"(?i)[a-z]:(?:\\\\|\\|/)users(?:\\\\|\\|/)[^\\/\s"'<>]+"#, "%USERPROFILE%"),
        (r#"/(?:home|Users)/[^/\s"'<>]+"#, "~"),
        // Claves y contraseñas escritas como «clave = valor».
        (r#"(?i)\b(api[_-]?key|token|clave|password|contrase(?:ñ|n)a|secret|authorization|pin)\b(\s*[:=]\s*)"?[^\s",}]+"#, "$1$2<oculto>"),
        (r"(?i)\bbearer\s+\S+", "Bearer <oculto>"),
        (r"\bsk-[A-Za-z0-9_\-]{12,}", "<clave oculta>"),
        (r"\bAIza[0-9A-Za-z_\-]{20,}", "<clave oculta>"),
        // Cualquier cosa larga que parezca una clave (DeepL, tokens, etc.).
        (r"\b[A-Za-z0-9_\-:]{32,}\b", "<oculto>"),
        (r"[\w.+\-]+@[\w\-]+\.[\w.\-]+", "<correo>"),
        (r"\b(?:\d{1,3}\.){3}\d{1,3}\b", "<ip>"),
    ]
    .into_iter()
    .map(|(r, c)| (Regex::new(r).expect("regla de limpieza"), c))
    .collect()
});

/// Quita datos personales y claves del informe.
pub fn limpiar(texto: &str) -> String {
    let mut t = texto.to_string();
    // El nombre de usuario y el del PC, estén donde estén.
    for (var, cambio) in [("USERNAME", "<usuario>"), ("USER", "<usuario>"), ("COMPUTERNAME", "<pc>")] {
        if let Ok(n) = std::env::var(var) {
            if n.chars().count() >= 3 {
                t = Regex::new(&format!(r"(?i)\b{}\b", regex::escape(&n)))
                    .map(|r| r.replace_all(&t, cambio).into_owned())
                    .unwrap_or(t);
            }
        }
    }
    for (r, c) in REGLAS.iter() {
        t = r.replace_all(&t, *c).into_owned();
    }
    t
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn quita_datos_personales() {
        let t = limpiar(
            "Error en C:\\Users\\Cristian Z\\Desktop\\juego y C:\\\\Users\\\\cris\\\\x \
             apiKey: abc123 token=\"xyz\" sk-ABCDEFGHIJKLMNOPQRST correo yo@mail.com \
             ip 192.168.1.20 deepl 1a2b3c4d-1a2b-1a2b-1a2b-1a2b3c4d5e6f:fx /home/qol/rex",
        );
        for malo in ["Cristian", "cris\\", "abc123", "xyz", "sk-ABC", "yo@mail", "192.168", "1a2b3c4d", "qol"] {
            assert!(!t.contains(malo), "quedó «{malo}» en: {t}");
        }
        assert!(t.contains("%USERPROFILE%") && t.contains("~/rex"), "{t}");
    }

    #[test]
    fn deja_lo_util() {
        let t = limpiar("REX 0.35.0 · RPG Maker MV · Traducción terminada: 120 de 130 textos");
        assert!(t.contains("0.35.0") && t.contains("RPG Maker MV") && t.contains("120 de 130"));
    }

    #[test]
    fn direccion_de_opinar() {
        let (u, cortado) = url_opinar("falla", "0.48.0", "windows", Some("no abre & correo yo@mail.com"));
        assert_eq!(u, format!("{PAGINA_OPINAR}?tipo=falla&v=0.48.0&so=windows#informe=no%20abre%20%26%20correo%20%3Ccorreo%3E"));
        assert!(!cortado);
        let (u, cortado) = url_opinar("<raro>&x=1", "0.48.0", "linux", None);
        assert_eq!(u, format!("{PAGINA_OPINAR}?tipo=opinion&v=0.48.0&so=linux"));
        assert!(!cortado);
        assert!(url_opinar("falla", "0.48.0", "mac", Some(&"á ".repeat(4000))).1);
    }

    #[test]
    fn codifica_url() {
        assert_eq!(codificar("a b/ñ"), "a%20b%2F%C3%B1");
    }
}
