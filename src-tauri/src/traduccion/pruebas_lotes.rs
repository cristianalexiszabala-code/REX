//! El bucle de lotes contra un servidor falso (compatible con OpenAI) en este mismo PC.
use super::*;
use serde_json::{json, Value};
use std::sync::atomic::AtomicUsize;
use std::time::Instant;

#[derive(Default)]
struct Falso {
    demora_ms: u64,
    /// Más pedidos a la vez que esto = 429.
    tope: usize,
    /// Los primeros N pedidos fallan con 500.
    caidas: AtomicUsize,
    dentro: AtomicUsize,
    maximo: AtomicUsize,
    /// Textos de cada pedido, en orden de llegada.
    pedidos: StdMutex<Vec<Vec<String>>>,
}

async fn responder(axum::extract::State(f): axum::extract::State<Arc<Falso>>, axum::Json(c): axum::Json<Value>) -> (axum::http::StatusCode, String) {
    let m: Value = serde_json::from_str(c["messages"][1]["content"].as_str().unwrap()).unwrap();
    let lineas = m["lines"].as_object().unwrap().clone();
    let n = f.dentro.fetch_add(1, Ordering::SeqCst) + 1;
    f.maximo.fetch_max(n, Ordering::SeqCst);
    let r = async {
        if f.tope > 0 && n > f.tope {
            return (axum::http::StatusCode::TOO_MANY_REQUESTS, String::new());
        }
        if f.caidas.fetch_update(Ordering::SeqCst, Ordering::SeqCst, |x| x.checked_sub(1)).is_ok() {
            return (axum::http::StatusCode::INTERNAL_SERVER_ERROR, String::new());
        }
        f.pedidos.lock().unwrap().push(lineas.values().map(|v| v.as_str().unwrap().to_string()).collect());
        tokio::time::sleep(Duration::from_millis(f.demora_ms)).await;
        if lineas.values().any(|v| v.as_str().unwrap().contains("VENENO")) {
            return (axum::http::StatusCode::OK, json!({"choices": [{"message": {"content": "lo siento, no"}}]}).to_string());
        }
        if lineas.values().any(|v| v.as_str().unwrap().contains("PROHIBIDO")) {
            return (axum::http::StatusCode::FORBIDDEN, r#"{"error":{"message":"Your input was flagged by moderation"}}"#.into());
        }
        if lineas.values().any(|v| v.as_str().unwrap().contains("BUCLE")) {
            let t: serde_json::Map<String, Value> = lineas.keys().map(|k| (k.clone(), json!("te amo, ".repeat(40)))).collect();
            return (axum::http::StatusCode::OK, json!({"choices": [{"message": {"content": json!({"translations": t}).to_string()}}]}).to_string());
        }
        let t: serde_json::Map<String, Value> = lineas.iter().map(|(k, v)| (k.clone(), json!(format!("ES {}", v.as_str().unwrap())))).collect();
        (axum::http::StatusCode::OK, json!({"choices": [{"message": {"content": json!({"translations": t}).to_string()}}]}).to_string())
    }
    .await;
    f.dentro.fetch_sub(1, Ordering::SeqCst);
    r
}

fn correr(f: Falso, textos: Vec<String>, ayuda: pistas::DelJuego) -> (Arc<Falso>, Progreso, Vec<Option<String>>, f64) {
    static N: AtomicUsize = AtomicUsize::new(0);
    let ruta = std::env::temp_dir().join(format!("rex_lotes_{}_{}.sqlite", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
    let _ = fs::remove_file(&ruta);
    let m = Memoria::abrir(&ruta).unwrap();
    let f = Arc::new(f);
    let ultimo = std::cell::RefCell::new(Progreso::default());
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    let t = rt.block_on(async {
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", l.local_addr().unwrap());
        let app = axum::Router::new().route("/chat/completions", axum::routing::post(responder)).with_state(f.clone());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let cfg = Config { tipo: "openai".into(), url, modelo: "falso".into(), clave: Some("x".into()), region: None, lote: 10, nube: None };
        let t = Instant::now();
        lotes::traducir_textos(textos.clone(), &m, &[cfg], &ayuda, "en", "es", &Control::default(), |p| *ultimo.borrow_mut() = p).await.unwrap();
        t.elapsed().as_secs_f64()
    });
    let r = textos.iter().map(|x| m.buscar("en", "es", x)).collect();
    let _ = fs::remove_file(&ruta);
    (f, ultimo.into_inner(), r, t)
}

fn textos(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("Line number {i} of the story")).collect()
}

/// Lo que hacen las IA de la nube: tardan, pero atienden varios pedidos a la vez.
#[test]
fn varios_lotes_a_la_vez() {
    let (f, p, r, t) = correr(Falso { demora_ms: 200, ..Default::default() }, textos(300), Default::default());
    println!("300 frases, lotes de 10, 200 ms por pedido: {t:.2} s · máximo a la vez {}", f.maximo.load(Ordering::SeqCst));
    assert!(p.terminado && p.hechas == 300 && p.fallidas == 0);
    assert_eq!(r[7].as_deref(), Some("ES Line number 7 of the story"));
    assert!(r.iter().all(Option::is_some));
}

#[test]
fn respeta_el_limite_del_proveedor() {
    let (_, p, r, _) = correr(Falso { demora_ms: 50, tope: 2, ..Default::default() }, textos(100), Default::default());
    assert!(p.hechas == 100 && p.fallidas == 0 && p.reintentos == 0, "{}", p.mensaje);
    assert!(r.iter().all(Option::is_some));
}

#[test]
fn caida_pasajera_no_gasta_intentos() {
    let (_, p, r, _) = correr(Falso { caidas: AtomicUsize::new(2), ..Default::default() }, textos(40), Default::default());
    assert!(p.hechas == 40 && p.reintentos == 0);
    assert!(r.iter().all(Option::is_some));
}

#[test]
fn una_linea_mala_no_frena_a_las_demas() {
    let mut t = textos(30);
    t[4] = "VENENO for everyone here".into();
    let (_, p, r, _) = correr(Falso::default(), t, Default::default());
    assert_eq!((p.hechas, p.fallidas), (29, 1));
    assert!(r[4].is_none() && r[5].is_some());
}

/// Una línea que hace repetir sin fin al modelo, u otra que el servicio rechaza, no se guarda ni frena el resto.
#[test]
fn repeticiones_y_rechazos_no_frenan() {
    let mut t = textos(60);
    t[4] = "BUCLE my dear friend".into();
    t[33] = "PROHIBIDO in this service".into();
    let (_, p, r, _) = correr(Falso::default(), t, Default::default());
    assert!(p.terminado);
    assert_eq!((p.hechas, p.fallidas), (58, 2), "{}", p.mensaje);
    assert!(r[4].is_none() && r[33].is_none() && r[5].is_some() && r[34].is_some());
}

#[test]
fn los_nombres_del_juego_van_primero() {
    let mut t = textos(60);
    t.push("Alice".into());
    let ayuda = pistas::DelJuego { terminos: vec!["Alice".into()], ..Default::default() };
    let (f, p, _, _) = correr(Falso { demora_ms: 100, ..Default::default() }, t, ayuda);
    assert_eq!(p.hechas, 61);
    // Mientras se traduce el nombre no hay otro pedido en marcha.
    assert_eq!(f.pedidos.lock().unwrap()[0][0], "Alice");
}

/// Velocidad real del traductor sin IA (baja el modelo la primera vez):
/// REX_TEXTOS=archivo.txt cargo test --lib medir_sin_ia -- --ignored --nocapture
#[cfg(feature = "local")]
#[test]
#[ignore]
fn medir_sin_ia() {
    let t: Vec<String> = fs::read_to_string(std::env::var("REX_TEXTOS").unwrap()).unwrap().lines().map(String::from).collect();
    let origen = std::env::var("REX_ORIGEN").unwrap_or("en".into());
    let ruta = std::env::temp_dir().join(format!("rex_medir_{}.sqlite", std::process::id()));
    let _ = fs::remove_file(&ruta);
    let m = Memoria::abrir(&ruta).unwrap();
    let cfg = Config { tipo: "local".into(), url: String::new(), modelo: String::new(), clave: None, region: None, lote: 100, nube: None };
    let ultimo = std::cell::RefCell::new(Progreso::default());
    let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().unwrap();
    // La primera pasada baja y carga el modelo; se mide la segunda, con textos nuevos.
    rt.block_on(lotes::traducir_textos(vec!["Hello there".into()], &m, &[cfg.clone()], &Default::default(), &origen, "es", &Control::default(), |_| {})).unwrap();
    let i = Instant::now();
    rt.block_on(lotes::traducir_textos(t.clone(), &m, &[cfg], &Default::default(), &origen, "es", &Control::default(), |p| *ultimo.borrow_mut() = p)).unwrap();
    let s = i.elapsed().as_secs_f64();
    let p = ultimo.into_inner();
    println!("MEDIDA {origen}→es: {} frases en {s:.1} s = {:.0} por segundo · fallidas {}", p.hechas, p.hechas as f64 / s, p.fallidas);
    for x in t.iter().skip(100).take(4) {
        println!("MUESTRA {x} => {}", m.buscar(&origen, "es", x).unwrap_or_default());
    }
    assert!(p.hechas > 0 && p.fallidas * 20 <= p.hechas);
    let _ = fs::remove_file(&ruta);
}
