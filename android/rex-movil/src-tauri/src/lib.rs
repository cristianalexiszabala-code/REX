//! REX para Android. La interfaz es la carpeta ../movil (la misma que sirve el PC).
//! - Control remoto de REX del PC (por la red de casa).
//! - Juegos dentro del teléfono: RPG Maker MV/MZ, TyranoBuilder y HTML (juegos.rs).
//! - Traducir y parchar esos juegos con el mismo traductor de REX (traduccion/).
//! Firmado: CAZU

mod abrir;
mod apk;
mod arte;
mod arte_titulo;
mod rpa;
mod capa;
mod carpeta;
pub mod celular;
mod descargado;
pub mod easyrpg;
pub mod enlace;
pub mod fondo;
#[path = "../../../../src-tauri/src/intercambio.rs"]
pub mod intercambio;
#[path = "../../../../src-tauri/src/intercambio_psp.rs"]
pub mod intercambio_psp;
#[path = "../../../../src-tauri/src/intercambio_consola.rs"]
pub mod intercambio_consola;
mod consola_pc;
pub mod al_dia;
pub mod juegos;
mod actualizar;
mod sinopsis;
mod sinopsis_red;
mod red;
pub mod partidas_web;
pub mod play;
pub mod play_ajustes;
mod play_disco;
mod play_guardadas;
mod play_abrir;
mod play_comprimido;
mod play_texturas;
mod play_cso;
pub mod alicesoft;
pub mod kirikiri;
mod logros;
mod pagina;
#[path = "../../../../src-tauri/src/plugins_js.rs"]
mod plugins_js;
mod ps1;
mod vivo;
mod rar;
pub mod renpy;
pub mod rgss;
mod traduccion;
pub mod unity;
pub mod trucos;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let b = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(pagina::Pagina::default());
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
            red::camino_al_pc,
            red::despertar_pc,
            abrir::app_instalada,
            abrir::moonlight_directo,
            actualizar::actualizacion_releases,
            actualizar::es_demo,
            abrir::abrir_app,
            apk::apk_lista,
            apk::apk_abrir,
            apk::apk_instalar,
            apk::apk_estado,
            apk::apk_enviar,
            capa::capa_permiso,
            capa::capa_pedir_permiso,
            capa::capa_abrir,
            capa::capa_cerrar,
            capa::pantalla_girar,
            capa::barras_medir,
            capa::pantalla_completa,
            easyrpg::modulo_estado,
            easyrpg::modulo_bajar,
            rgss::juego_preparar_xp,
            rgss::rtp_importar,
            rgss::rtp_lista,
            renpy::juego_preparar_renpy,
            juegos::juegos_lista,
            juegos::juego_importar,
            juegos::juego_borrar,
            juegos::juego_partidas,
            juegos::juego_devolver,
            juegos::juego_renombrar,
            juegos::juego_portada,
            juegos::juego_icono,
            arte::juego_titulo,
            arte::juego_fondo,
            arte::grande_leer,
            arte::grande_guardar,
            sinopsis::sinopsis_leer,
            sinopsis::sinopsis_buscar,
            sinopsis::sinopsis_guardar,
            sinopsis::sinopsis_trozos,
            sinopsis::sinopsis_traducida,
            arte::play_arte,
            arte::play_arte_lista,
            arte::play_arte_guardar,
            juegos::imagen_leer,
            juegos::juego_abrir,
            juegos::juego_cerrar,
            juegos::juego_guardar,
            unity::unity_veredicto,
            unity::unity_permiso,
            unity::unity_abrir,
            ps1::ps1_estado,
            ps1::ps1_opciones,
            ps1::ps1_ajustes,
            ps1::ps1_bajar,
            ps1::ps1_jugar,
            ps1::ps1_caida,
            ps1::psp_texturas,
            ps1::psp_texturas_poner,
            ps1::psp_texturas_quitar,
            ps1::amigos_ip,
            ps1::amigos_buscar,
            consola_pc::consola_comparar,
            consola_pc::consola_pasar,
            al_dia::al_dia_config,
            al_dia::al_dia_estado,
            al_dia::al_dia_ronda,
            al_dia::al_dia_resolver,
            ps1::ps3_puede,
            vivo::vivo_abrir,
            vivo::vivo_cerrar,
            celular::celular_evaluar,
            logros::logros_leer,
            logros::logros_listo,
            play::play_opciones,
            play::play_elegir_carpeta,
            play::play_estado,
            play::play_lista,
            play::play_guardada,
            play_abrir::play_borrar_juego,
            play_cso::play_cso_hacer,
            play_cso::play_cso_cancelar,
            play::play_abrir,
            play::play_aplicar,
            play::play_deshacer,
            play::play_telefono,
            play::play_liberar,
            play::play_apartar,
            play::play_instalado,
            play::play_lanzar,
            play::play_cerrar_rex,
            play_abrir::play_archivo,
            play_abrir::abrir_con,
            play_abrir::play_descomprimir,
            play_abrir::play_cancelar,
            play_abrir::play_borrar_zip,
            play_abrir::play_borrar_archivos,
            play_guardadas::guardadas_lista,
            play_guardadas::guardadas_traer,
            play_guardadas::guardadas_buscar,
            play_guardadas::guardadas_ficha,
            play_guardadas::guardadas_cambiar,
            play_guardadas::guardadas_copias,
            play_guardadas::guardadas_volver,
            play_guardadas::guardadas_borrar,
            enlace::juego_traer,
            enlace::juego_llevar,
            enlace::juego_enlazar,
            enlace::partidas_comparar,
            enlace::partidas_al_dia,
            enlace::transferencia_cancelar,
            enlace::transferencia_limpiar,
            carpeta::carpeta_analizar,
            carpeta::carpeta_listar,
            carpeta::archivo_leer,
            carpeta::archivo_guardar,
            carpeta::archivo_imagen,
            carpeta::archivo_original,
            carpeta::ajustes_leer,
            carpeta::ajustes_poner,
            trucos::trucos_ficha,
            trucos::trucos_ficha_guardar,
            trucos::trucos_listar,
            trucos::trucos_leer,
            trucos::trucos_guardar,
            trucos::trucos_deshacer,
            traduccion::traduccion_analizar,
            traduccion::traduccion_probar,
            traduccion::traduccion_iniciar,
            traduccion::traduccion_pausar,
            traduccion::traduccion_cancelar,
            traduccion::traduccion_aplicar,
            traduccion::traduccion_deshacer,
        ])
        .build(tauri::generate_context!())
        .expect("no se pudo iniciar REX")
        .run(|_app, _ev| {
            #[cfg(target_os = "android")]
            if let tauri::RunEvent::Opened { urls } = &_ev {
                play_abrir::recibir(_app, urls);
            }
        });
}
