// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
//! Núcleo de REX. Cada módulo es una parte de la app:
//! - motores: detecta el motor de un juego por sus archivos.
//! - conexiones: comprueba Ollama y otros servicios.
//! - biblioteca: lista de juegos, portadas y tiempo jugado.
//! - acelerador: abre juegos y optimiza el PC mientras juegas.
//! - cheats: editores de guardados por motor, con copia de seguridad.
//! - traduccion: traduce juegos con memoria, validación y copia original.


mod acelerador;
#[cfg(windows)]
mod admin;
mod apk_pc;
mod apk_teclas;
mod controles;
mod teclas_pc;
mod teclas_nucleo;
mod ayuda;
mod biblioteca;
mod webview_ram;
mod unity_resolucion;
mod ventana_juego;
mod cheats;
mod cofre;
mod conexiones;
mod desinstalar;
mod descargas;
mod consola;
mod emuladores;
mod emu_juego;
mod emu_abrir;
#[path = "emu_play.rs"]
mod play;
/// Compartidos con la app del celular: trucos en vivo, partidas guardadas y juegos comprimidos.
#[path = "../../android/rex-movil/src-tauri/src/play_guardadas.rs"]
mod play_guardadas;
#[path = "../../android/rex-movil/src-tauri/src/play_comprimido.rs"]
mod play_comprimido;
#[path = "../../android/rex-movil/src-tauri/src/play_texturas.rs"]
mod play_texturas;
#[path = "../../android/rex-movil/src-tauri/src/rar.rs"]
mod rar;
use juegos_consola::play_disco;
#[path = "../../android/rex-movil/src-tauri/src/vivo.rs"]
#[allow(dead_code)]
mod vivo;
mod juegos_consola;
mod arte_pc;
#[path = "../../android/rex-movil/src-tauri/src/arte_titulo.rs"]
mod arte_titulo;
#[path = "../../android/rex-movil/src-tauri/src/rpa.rs"]
mod rpa;
#[path = "../../android/rex-movil/src-tauri/src/sinopsis_red.rs"]
mod sinopsis_red;
mod limpieza;
mod tiendas;
mod escritorio;
mod fondo_escritorio;
mod monitor;
mod motores;
mod optimizar;
mod pantalla;
mod potencia;
mod foco;
mod modo_juego;
mod herramientas;
mod historial;
mod identificar;
mod imagenes;
mod intercambio;
mod intercambio_pc;
mod intercambio_psp;
mod intercambio_consola;
mod consola_partidas;
mod psp_partidas;
mod que_falta;
mod modmenu;
mod mods;
mod plugins_js;
mod memoria;
mod minecraft;
mod actualizador;
mod seguridad;
mod mando;
mod puente;
mod puente_rex;
mod red_pc;
mod reescalado;
mod registro;
mod rendimiento;
mod rockstar;
mod streaming;
mod texturas;
mod traduccion;
mod trucos_enlace;
mod version_juego;
mod voz;
mod voces;
mod voces_doblar;
mod voces_quien;

/// CAZU v0.35: si REX se abrió como ayudante de administrador (o desde el desinstalador), hace su trabajo y devuelve el código de salida.
#[cfg(windows)]
pub fn ayudante_admin() -> Option<i32> {
    desinstalar::desde_args().or_else(admin::desde_args)
}

/// `--jugar <id>` (lo pone REX en las apps de Moonlight): abre el juego con su perfil del
/// acelerador, como «Abrir en el PC» del celular (sin pedir administrador). true si lo había.
fn jugar_desde_args(app: &tauri::AppHandle, args: &[String]) -> bool {
    let Some(id) = args.iter().position(|a| a == "--jugar").and_then(|i| args.get(i + 1)).cloned() else {
        return false;
    };
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = acelerador::juego_lanzar_movil(app, id).await {
            registro::anotar("aviso", &format!("--jugar: {e}"));
        }
    });
    true
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Versión portable recién actualizada: espera a que la vieja termine de cerrarse,
    // si no, el candado de «un solo REX» la tomaría por un segundo REX.
    if std::env::args().any(|a| a == "--rex-actualizado") {
        std::thread::sleep(std::time::Duration::from_secs(3));
    }
    // Debe ser el primer plugin. Un segundo REX no arranca: muestra la ventana del primero.
    let b = tauri::Builder::default().plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
        // CAZU v0.38.3: Moonlight abre «REX --jugar <id>»: el juego pasa por el acelerador.
        webview_ram::despertar(app);
        if jugar_desde_args(app, &args) {
            return;
        }
        escritorio::mostrar(app);
    }));
    // CAZU (Linux): plugin para la tecla Insert global del menú de trucos.
    #[cfg(target_os = "linux")]
    let b = b.plugin(tauri_plugin_global_shortcut::Builder::new().build());
    b.plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .manage(biblioteca::Estado(std::sync::Mutex::new(())))
        .manage(traduccion::Control::default())
        .manage(memoria::EstadoMemoria::default())
        .manage(puente_rex::EstadoPuente::default())
        // La ventana nace oculta (tauri.conf.json "visible": false) y se muestra cuando la página
        // ya pintó: así no hay destello blanco al abrir REX.
        .on_page_load(|w, p| {
            if p.event() == tauri::webview::PageLoadEvent::Finished && !escritorio::escondido() {
                let _ = w.window().show();
            }
        })
        .on_window_event(|w, e| {
            if let (tauri::WindowEvent::CloseRequested { .. }, "main") = (e, w.label()) {
                escritorio::cierre_pedido(tauri::Manager::app_handle(w));
            }
            if let (tauri::WindowEvent::Focused(true), "main") = (e, w.label()) {
                webview_ram::al_frente(tauri::Manager::app_handle(w));
            }
        })
        .setup(|app| {
            play::iniciar(app.handle());
            // Registro de errores (rex.log) y captura de cierres; lo primero, para anotar todo lo demás.
            if let Ok(d) = tauri::Manager::path(app).app_log_dir() {
                registro::iniciar(d);
            }
            mando::cargar(app.handle());
            teclas_pc::recargar(app.handle());
            let args: Vec<String> = std::env::args().collect();
            jugar_desde_args(app.handle(), &args);
            escritorio::esconder_si_toca(app.handle(), &args);
            if let Ok(d) = tauri::Manager::path(app).app_data_dir() {
                ventana_juego::iniciar(d.clone());
                reescalado::iniciar(d);
            }
            // Seguro: si la página tardara o fallara, la ventana se muestra igual a los 4 s.
            if let Some(v) = tauri::Manager::get_webview_window(app, "main") {
                std::thread::spawn(move || {
                    std::thread::sleep(std::time::Duration::from_secs(4));
                    if !escritorio::escondido() {
                        let _ = v.show();
                    }
                });
            }
            acelerador::recuperar(app.handle());
            // Juego a pantalla completa (aunque no lo abra REX): la interfaz pausa los fondos animados.
            webview_ram::cuidar(app.handle());
            monitor::vigilar_pantalla_completa(app.handle());
            foco::recuperar(); // v0.39: modo eficiencia que quedó puesto si REX se cerró de golpe
            descargas::usar_app(app.handle());
            if let Ok(d) = tauri::Manager::path(app).app_data_dir() {
                motores::usar_carpeta(d);
            }
            // La voz (~480 MB) ya no se carga al abrir: se carga la primera vez que habla.
            memoria::iniciar_congelador(app.handle());
            trucos_enlace::iniciar(app.handle());
            // Traductor en vivo para juegos de Unity (XUnity → 127.0.0.1:47917).
            traduccion::unity::arrancar_servidor(app.handle());
            cofre::iniciar(app.handle());
            voces::al_abrir(app.handle());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            puente_rex::movil_aspecto,
            puente_rex::puente_encender,
            puente_rex::puente_apagar,
            puente_rex::puente_estado,
            puente_rex::puente_diagnostico,
            puente_rex::puente_permitir_firewall,
            puente_rex::streaming_clientes,
            puente_rex::streaming_quitar_cliente,
            puente_rex::puente_nuevo_pin,
            intercambio_pc::puente_juego_responder,
            intercambio_pc::puente_ofrecer_juego,
            puente_rex::puente_olvidar,
            puente_rex::puente_olvidar_todos,
            puente_rex::streaming_aprobar_pin,
            puente_rex::streaming_estado,
            puente_rex::streaming_arrancar,
            puente_rex::puente_red_privada,
            puente_rex::streaming_instalar,
            puente_rex::streaming_instalar_mandos,
            puente_rex::streaming_crear_cuenta,
            puente_rex::streaming_usar_cuenta,
            puente_rex::streaming_sincronizar,
            mando::mando_permitir,
            mando::mando_permitido,
            puente_rex::streaming_pendientes,
            puente_rex::streaming_pin_pc,
            puente_rex::streaming_cancelar_pin,
            traduccion::ui_traducir,
            seguridad::seguridad_analizar,
            seguridad::seguridad_defender,
            seguridad::seguridad_antitrampas,
            seguridad::seguridad_mostrar,
            actualizador::actualizacion_buscar,
            actualizador::actualizacion_instalar,
            actualizador::actualizacion_pagina,
            actualizador::actualizacion_lista,
            memoria::mem_procesos,
            memoria::mem_abrir,
            memoria::mem_buscar,
            memoria::mem_siguiente,
            memoria::mem_poner,
            memoria::mem_leer,
            memoria::mem_estado,
            memoria::mem_cerrar,
            memoria::mem_trucos,
            memoria::mem_trucos_guardar,
            memoria::menu_flotante,
            memoria::unity_explorar,
            memoria::mem_motor,
            memoria::mem_carpeta,
            trucos_enlace::trucos_pedido,
            memoria::mem_guiada_buscar,
            memoria::mem_guiada_filtrar,
            memoria::mem_guiada_poner,
            memoria::mem_guiada_sin_numero,
            memoria::mem_guiada_atras,
            memoria::mem_guiada_volver,
            motores::detectar_motor,
            motores::motores_actualizar_reglas,
            conexiones::estado_ollama,
            biblioteca::biblioteca_listar,
            identificar::biblioteca_identificar,
            version_juego::juego_version,
            traduccion::parche::parche_preparar,
            traduccion::parche::parche_crear,
            traduccion::parche::parche_abrir,
            traduccion::parche::parche_aplicar,
            traduccion::parche::parche_quitar,
            traduccion::compartidas::compartidas_preparar,
            traduccion::compartidas::compartidas_guardar,
            traduccion::compartidas::compartidas_publicar,
            traduccion::compartidas::compartidas_ver,
            traduccion::compartidas::compartidas_lista,
            traduccion::compartidas::compartidas_bajar,
            traduccion::compartidas::compartidas_olvidar,
            identificar::biblioteca_tienda_abrir,
            traduccion::traduccion_revisar,
            traduccion::traduccion_anotadas,
            traduccion::traduccion_reaplicar,
            biblioteca::biblioteca_agregar,
            biblioteca::biblioteca_escanear,
            biblioteca::biblioteca_quitar,
            arte_pc::arte_lista,
            arte_pc::arte_leer,
            arte_pc::arte_auto,
            arte_pc::arte_opciones,
            arte_pc::arte_poner,
            biblioteca::biblioteca_editar,
            acelerador::juego_lanzar,
            traduccion::traduccion_analizar,
            traduccion::traduccion_probar,
            traduccion::traduccion_iniciar,
            traduccion::traduccion_pausar,
            traduccion::traduccion_cancelar,
            traduccion::traduccion_aplicar,
            traduccion::traduccion_deshacer,
            traduccion::traduccion_importar_catalogo,
            cheats::cheats_listar,
            cheats::cheats_leer,
            cheats::cheats_guardar,
            cheats::cheats_deshacer,
            cheats::copia::partidas_ver,
            cheats::copia::partidas_copiar,
            herramientas::imagen_guardar,
            traduccion::gustos::gustos_frases,
            traduccion::gustos::gustos_otra,
            traduccion::gustos::gustos_elegir,
            herramientas::crono::crono_abrir,
            herramientas::crono::crono_accion,
            herramientas::crono::crono_cerrar,
            herramientas::limite::limite_poner,
            herramientas::japones::japones_estado,
            herramientas::japones::japones_preparar,
            herramientas::espacio::espacio_juegos,
            herramientas::mudanza::juego_mover,
            herramientas::mudanza::mudanza_cancelar,
            herramientas::mudanza::mudanza_lista,
            herramientas::mudanza::mudanza_borrar_vieja,
            herramientas::mudanza::mudanza_volver,
            herramientas::ranuras::ranuras_ver,
            herramientas::ranuras::ranuras_guardar,
            herramientas::ranuras::ranuras_volver,
            herramientas::ranuras::ranuras_borrar,
            cofre::cofre_ver,
            cofre::cofre_activar,
            cofre::cofre_guardar,
            cofre::cofre_borrar,
            cofre::cofre_devolver,
            cofre::cofre_ofrecer,
            herramientas::diagnostico::diagnostico_juego,
            herramientas::diagnostico::diagnostico_boton,
            monitor::medidor_empezar,
            monitor::medidor_cancelar,
            cheats::juego_abierto_en,
            escritorio::bandeja,
            escritorio::bandeja_menu,
            escritorio::arranque_oculto,
            desinstalar::idioma_instalador,
            escritorio::cierre_visto,
            escritorio::rex_salir,
            escritorio::abrir_clave,
            escritorio::inicio_sistema,
            escritorio::ajustes_nucleo,
            escritorio::abrir_datos,
            cheats::cheats_ficha,
            cheats::cheats_ficha_guardar,
            cheats::cheats_misiones,
            monitor::monitor_visible,
            monitor::monitor_mini,
            monitor::monitor_fps_estado,
            monitor::monitor_fps_preparar,
            monitor::monitor_fps_permiso,
            optimizar::pc_analizar,
            potencia::potencia_revisar,
            potencia::potencia_volver_fabrica,
            potencia::potencia_pendiente,
            potencia::mantener::potencia_panel,
            potencia::mantener::potencia_mantener,
            potencia::mantener::potencia_soltar,
            optimizar::pc_optimizar,
            optimizar::equipo_energia,
            modo_juego::ram_liberar,
            modo_juego::apps_abiertas,
            modo_juego::apps_cerrar,
            optimizar::pc_deshacer,
            optimizar::abrir_ajuste,
            optimizar::juego_reescalado,
            optimizar::optiscaler_instalar,
            optimizar::optiscaler_quitar,
            optimizar::herramientas_estado,
            optimizar::herramienta_abrir,
            reescalado::reescalado_herramientas,
            reescalado::reescalado_pagina,
            reescalado::reescalado_instalar,
            reescalado::reescalado_ubicar,
            ventana_juego::ventana_general,
            modmenu::modmenu_ajustes,
            modmenu::modmenu_estado,
            modmenu::modmenu_instalar,
            modmenu::modmenu_quitar,
            modmenu::modmenu_recordar,
            minecraft::mc_mundos,
            minecraft::mc_mundo_ver,
            minecraft::mc_mundo_cambiar,
            minecraft::mc_estado,
            minecraft::mc_buscar,
            minecraft::mc_instalar,
            minecraft::mc_fps,
            minecraft::mc_actualizar,
            minecraft::mc_lista,
            minecraft::mc_encender,
            minecraft::mc_quitar,
            minecraft::mc_archivo,
            minecraft::mc_jugar,
            minecraft::mc_bedrock_abrir,
            mods::mods_ver,
            mods::mods_agregar,
            mods::mods_activar,
            mods::mods_todos,
            mods::mods_ordenar,
            mods::mods_reponer,
            mods::mods_borrar,
            mods::mods_pagina,
            texturas::texturas_ver,
            texturas::texturas_mejorar,
            texturas::texturas_parar,
            texturas::texturas_usar,
            texturas::rayos_ver,
            texturas::rayos_poner,
            texturas::texturas_borrar,
            texturas::texturas_para_celular,
            imagenes::imagenes_ver,
            imagenes::imagenes_buscar,
            imagenes::imagenes_parar,
            imagenes::imagenes_lista,
            imagenes::imagenes_muestra,
            imagenes::imagenes_cambiar,
            imagenes::imagenes_poner,
            imagenes::imagenes_quitar,
            ayuda::ayuda_informe,
            ayuda::ayuda_abrir_github,
            registro::registro_anotar,
            registro::registro_cierre_anterior,
            voz::voz_estado,
            voz::voz_descargar,
            voz::voz_decir,
            historial::historial_listar,
            historial::historial_deshacer,
            que_falta::que_falta,
            cheats::avance::juego_avance,
            consola::consola_nucleos,
            consola::consola_bajar,
            consola::consola_bios,
            consola::consola_jugar,
            fondo_escritorio::fondo_escritorio_poner,
            fondo_escritorio::fondo_escritorio_quitar,
            fondo_escritorio::fondo_escritorio_estado,
            emuladores::emuladores_lista,
            emuladores::emulador_instalar,
            emuladores::emulador_jugar,
            emu_juego::emu_motor,
            emu_juego::emu_motor_bajar,
            emu_juego::emu_recuerdo,
            emu_juego::emu_jugar,
            emu_juego::emu_abierto,
            emu_juego::emu_orden,
            emu_juego::emu_panel,
            emu_juego::emu_texturas,
            emu_juego::emu_texturas_poner,
            emu_juego::emu_texturas_quitar,
            emu_abrir::emu_sacar,
            emu_abrir::emu_sacar_cancelar,
            play_guardadas::guardadas_lista,
            play_guardadas::guardadas_buscar,
            play_guardadas::guardadas_ficha,
            play_guardadas::guardadas_cambiar,
            play_guardadas::guardadas_copias,
            play_guardadas::guardadas_volver,
            play_guardadas::guardadas_borrar,
            play_guardadas::guardadas_traer,
            tiendas::tiendas_importar,
            limpieza::limpieza_medir,
            rendimiento::rendimiento_pc,
            rendimiento::rendimiento_biblioteca,
            rendimiento::rendimiento_buscar,
            rendimiento::rendimiento_sugerencias,
            limpieza::limpieza_borrar,
            emuladores::emulador_ubicar,
            juegos_consola::emu_biblioteca,
            juegos_consola::emu_buscar,
            juegos_consola::emu_carpeta,
            juegos_consola::emu_agregar,
            juegos_consola::emu_editar,
            juegos_consola::emu_arte,
            juegos_consola::emu_detectar,
            juegos_consola::emu_sinopsis,
            juegos_consola::emu_sinopsis_guardar,
            apk_pc::apk_pc_estado,
            apk_pc::apk_pc_agregar,
            apk_pc::apk_pc_quitar,
            apk_pc::apk_pc_jugar,
            apk_pc::apk_pc_revisar,
            apk_teclas::apk_teclas_ahora,
            apk_teclas::apk_teclas_leer,
            apk_teclas::apk_teclas_plantilla,
            apk_teclas::apk_teclas_foto,
            apk_teclas::apk_teclas_guardar,
            controles::controles_leer,
            controles::controles_guardar,
            apk_pc::apk_pc_ubicar,
            apk_pc::apk_pc_web,
            apk_pc::apk_pc_cable,
            descargas::descarga_cancelar,
            descargas::descargas_en_curso,
            pantalla::pantalla_estado,
            pantalla::pantalla_encender,
            pantalla::pantalla_apagar,
            pantalla::pantalla_instalar_idioma,
            voces::voces_estado,
            voces::voces_descargar,
            voces::voces_borrar,
            voces::voces_encender,
            voces::voces_apagar,
            voces::voces_probar,
            voces::voces_repartir,
        ])
        .build(tauri::generate_context!())
        .expect("no se pudo iniciar REX")
        .run(|app, e| {
            if let tauri::RunEvent::ExitRequested { api, code: None, .. } = &e {
                if webview_ram::renaciendo() {
                    api.prevent_exit();
                }
            }
            if let tauri::RunEvent::Exit = e {
                apk_teclas::terminar();
                teclas_pc::terminar();
                potencia::mantener::al_salir(app);
                ventana_juego::soltar();
                texturas::al_salir();
                imagenes::al_salir();
                registro::cerrar_bien();
            }
        });
}
