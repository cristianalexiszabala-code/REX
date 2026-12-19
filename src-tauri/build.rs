//! Permisos por ventana (seguridad 2.3).
//! Lee la lista de comandos de `src/lib.rs` (generate_handler!) y:
//! - los declara, para que Tauri exija un permiso explícito para cada uno;
//! - escribe `capabilities/main.json`: la ventana principal puede usarlos todos;
//! - la ventana flotante `trucos` (capabilities/trucos.json, a mano) solo usa los del menú de memoria.
use std::fs;

fn main() {
    println!("cargo:rerun-if-changed=src/lib.rs");
    let lib = fs::read_to_string("src/lib.rs").expect("src/lib.rs");
    let ini = lib.find("generate_handler![").expect("generate_handler!") + "generate_handler![".len();
    let fin = ini + lib[ini..].find(']').expect("]");
    let comandos: Vec<&'static str> = lib[ini..fin]
        .split(',')
        .map(|c| c.trim())
        .filter(|c| !c.is_empty() && !c.starts_with("//"))
        .map(|c| &*Box::leak(c.rsplit("::").next().unwrap().trim().to_string().into_boxed_str()))
        .collect();

    let mut permisos: Vec<String> = [
        "core:default",
        "dialog:default",
        "store:default",
        "core:window:allow-hide",
        "core:window:allow-minimize",
        "core:window:allow-start-dragging",
        // Mini monitor encima del juego (rex-escritorio.js) y aviso al irse a la bandeja.
        "core:window:allow-destroy",
        "core:webview:allow-create-webview-window",
        "notification:default",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    permisos.extend(comandos.iter().map(|c| format!("allow-{}", c.replace('_', "-"))));
    let main = serde_json::json!({
        "$schema": "../gen/schemas/desktop-schema.json",
        "identifier": "main",
        "description": "Ventana principal de REX (lo genera build.rs: no editar a mano)",
        "windows": ["main"],
        "permissions": permisos,
    });
    let texto = serde_json::to_string_pretty(&main).unwrap() + "\n";
    if fs::read_to_string("capabilities/main.json").ok().as_deref() != Some(texto.as_str()) {
        fs::write("capabilities/main.json", texto).expect("capabilities/main.json");
    }

    let manifiesto = tauri_build::AppManifest::new().commands(Box::leak(comandos.into_boxed_slice()));
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifiesto)).expect("tauri-build");
}
