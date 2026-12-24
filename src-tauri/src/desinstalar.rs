// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Lo que REX habla con su instalador de Windows (instalador.nsh):
//! - `REX.exe --rex-desinstalar`: sin ventana, devuelve Windows a como estaba antes de REX (ajustes
//!   de «Optimizar», plan de energía, Radeon, regla del Firewall). No toca juegos ni datos.
//! - el idioma que se eligió al instalar, para no preguntarlo otra vez al abrir REX.
//! Firmado: CAZU

#[cfg(windows)]
pub fn desde_args() -> Option<i32> {
    if std::env::args().nth(1).as_deref() != Some("--rex-desinstalar") {
        return None;
    }
    if let Some(d) = std::env::var_os("APPDATA").map(|a| std::path::Path::new(&a).join("com.cazu.rex")) {
        let _ = crate::optimizar::deshacer_en(&d.join("optimizar_antes.json"));
        crate::acelerador::recuperar_en(&d);
    }
    crate::foco::recuperar();
    crate::admin::al_desinstalar(); // lo último: solo si hace falta, Windows pide permiso
    Some(0)
}

/// Idioma elegido a mano en el instalador («es», «en»…). `None` = no se eligió.
#[tauri::command(async)]
pub fn idioma_instalador() -> Option<String> {
    #[cfg(windows)]
    {
        let s = crate::optimizar::reg_leer(r"HKCU\Software\CAZU\REX", "Idioma")?;
        return codigo(&s).map(String::from);
    }
    #[cfg(not(windows))]
    None
}

/// Número de idioma de NSIS (LANG_*) → código de REX.
#[cfg_attr(not(windows), allow(dead_code))]
fn codigo(lang: &str) -> Option<&'static str> {
    Some(match lang.trim() {
        "1034" => "es",
        "1033" => "en",
        "1046" => "pt",
        "1036" => "fr",
        "1031" => "de",
        _ => return None,
    })
}

#[cfg(test)]
mod pruebas {
    #[test]
    fn idiomas_del_instalador() {
        assert_eq!(super::codigo("1034"), Some("es"));
        assert_eq!(super::codigo(" 1046 "), Some("pt"));
        assert_eq!(super::codigo("9999"), None);
    }
}
