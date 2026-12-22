//! REX para Android. La interfaz es la carpeta ../movil (la misma que sirve el PC).
//! - Control remoto de REX del PC (por la red de casa).
//! - Juegos dentro del teléfono: RPG Maker MV/MZ, TyranoBuilder y HTML (juegos.rs).
//! - Traducir y parchar esos juegos con el mismo traductor de REX (traduccion/).
//! Firmado: CAZU

mod abrir;
mod apk;
mod capa;
pub mod easyrpg;
pub mod juegos;
mod red;
pub mod renpy;
pub mod rgss;
mod traduccion;
mod unity;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let b = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init());
    #[cfg(mobile)]
    let b = b.plugin(tauri_plugin_barcode_scanner::init());
    b.manage(juegos::Abierto::default())
        .manage(traduccion::Control::default())
        // Sirve los archivos del juego abierto (sin copiarlos a ningún lado).
        .register_asynchronous_uri_scheme_protocol("rexjuego", |ctx, req, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                use tauri::Manager;
                let estado = app.state::<juegos::Abierto>();
                responder.respond(juegos::atender(&estado, &req));
            });
        })
        .invoke_handler(tauri::generate_handler![
            red::buscar_pc,
            abrir::abrir_app,
            apk::apk_lista,
            apk::apk_abrir,
            apk::apk_instalar,
            apk::apk_estado,
            apk::apk_empacar,
            capa::capa_permiso,
            capa::capa_pedir_permiso,
            capa::capa_abrir,
            capa::capa_cerrar,
            easyrpg::modulo_estado,
            easyrpg::modulo_bajar,
            rgss::juego_preparar_xp,
            rgss::rtp_importar,
            rgss::rtp_lista,
            renpy::juego_preparar_renpy,
            juegos::juegos_lista,
            juegos::juego_importar,
            juegos::juego_borrar,
            juegos::juego_renombrar,
            juegos::juego_portada,
            juegos::juego_icono,
            juegos::imagen_leer,
            juegos::juego_abrir,
            juegos::juego_cerrar,
            juegos::juego_guardar,
            unity::unity_telefono,
            traduccion::traduccion_analizar,
            traduccion::traduccion_probar,
            traduccion::traduccion_iniciar,
            traduccion::traduccion_pausar,
            traduccion::traduccion_cancelar,
            traduccion::traduccion_aplicar,
            traduccion::traduccion_deshacer,
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar REX");
}
