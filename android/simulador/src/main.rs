//! Simulador de REX del PC: sirve la app del teléfono con juegos y trucos de mentira.
//! Sirve para probar la app en el teléfono sin tocar REX ni ningún juego.
//!
//!   cargo run --release            (desde esta carpeta)
//!
//! Luego escanea el QR que sale en la terminal con la cámara del teléfono.
//! Firmado: CAZU

#[path = "../../../src-tauri/src/puente.rs"]
mod puente;
/// puente.rs anota en el registro de REX; aquí basta con la terminal.
mod registro {
    pub fn anotar(nivel: &str, texto: &str) {
        println!("[{nivel}] {texto}");
    }
}

use base64::Engine;
use puente::{Despacho, Puente, PUERTO};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct Juego {
    oro: i64,
    vida: i64,
    abierto: bool,
    candidatos: Vec<(String, f64)>,
}

fn portada(color: &str, letra: &str) -> String {
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 300 400"><defs><linearGradient id="g" x2="1" y2="1"><stop offset="0" stop-color="{color}"/><stop offset="1" stop-color="#120a1c"/></linearGradient></defs><rect width="300" height="400" fill="url(#g)"/><text x="150" y="230" font-size="140" font-family="sans-serif" font-weight="800" fill="#fff" text-anchor="middle" opacity=".9">{letra}</text></svg>"##
    );
    format!("data:image/svg+xml;base64,{}", base64::engine::general_purpose::STANDARD.encode(svg))
}

fn juegos() -> Value {
    json!([
        {"id":"1","nombre":"Aventura del Rayo","carpeta":"C:/Juegos/Rayo","motor":"RPG Maker MZ","sigla":"AR","favorito":true,"ultima_vez":1765800000,"minutos_jugados":620,"tiene_portada":true},
        {"id":"2","nombre":"Ciudad Neón","carpeta":"C:/Juegos/Neon","motor":"Ren'Py","sigla":"CN","favorito":false,"ultima_vez":1765700000,"minutos_jugados":140,"tiene_portada":true},
        {"id":"3","nombre":"Mochi y el Bosque","carpeta":"C:/Juegos/Mochi","motor":"RPG Maker MV","sigla":"MB","favorito":false,"ultima_vez":1765600000,"minutos_jugados":75,"tiene_portada":true},
        {"id":"4","nombre":"Price of Stars","carpeta":"C:/Juegos/Stars","motor":"Unity","sigla":"PS","favorito":false,"ultima_vez":null,"minutos_jugados":0,"tiene_portada":false}
    ])
}

async fn ejecutar(e: Arc<Mutex<Juego>>, p: Arc<Mutex<Option<Arc<Puente>>>>, cmd: String, v: Value) -> Result<Value, String> {
    let mut g = e.lock().unwrap();
    Ok(match cmd.as_str() {
        "biblioteca_listar" => juegos(),
        "portada" => {
            let (c, l) = match v["id"].as_str() { Some("1") => ("#9b6dff", "AR"), Some("2") => ("#ff5fd2", "CN"), _ => ("#59d99d", "MB") };
            json!(portada(c, l))
        }
        "juego_lanzar" => { g.abierto = true; json!([]) }
        "biblioteca_editar" => json!({}),
        "mem_procesos" => json!([{"pid":4242,"nombre":"Rayo.exe","ram_mb":812},{"pid":99,"nombre":"Game.exe","ram_mb":420}]),
        "mem_abrir" => { g.abierto = true; json!("Conectado a Rayo.exe") }
        "mem_estado" => json!({"conectado": g.abierto, "pid": 4242, "nombre": if g.abierto {"Rayo.exe"} else {""}, "resultados": g.candidatos.len(), "congelados": 0}),
        "mem_cerrar" => { g.abierto = false; Value::Null }
        "mem_buscar" => {
            let x = v["valorBuscado"].as_f64().unwrap_or(0.0);
            g.candidatos = (0..37).map(|i| (format!("0x{:X}", 0x1A2B0000u64 + i * 0x40), x)).collect();
            if let Some(p) = p.lock().unwrap().as_ref() {
                p.avisar("mem-avance", json!({"hechos": 1, "total": 1}));
            }
            json!({"total": g.candidatos.len(), "muestra": g.candidatos.iter().take(60).map(|(d, v)| json!([d, v])).collect::<Vec<_>>()})
        }
        "mem_siguiente" => {
            let n = (g.candidatos.len() / 6).max(1);
            g.candidatos.truncate(n);
            json!({"total": n, "muestra": g.candidatos.iter().map(|(d, v)| json!([d, v])).collect::<Vec<_>>()})
        }
        "mem_poner" => json!(format!("Puesto en {}", v["valorNuevo"])),
        "mem_trucos" => json!([{"nombre":"Oro infinito","tipo":"i32","valor":999999,"congelar":true}]),
        "mem_trucos_guardar" => Value::Null,
        "cheats_listar" => json!({"tipo":"rpgmaker","motor":"RPG Maker MZ","carpeta":v["carpeta"],"guardados":[{"archivo":"file1.rmmzsave","titulo":"Capítulo 3 · Bosque","fecha":1765800000,"tam":20000,"copias":true}]}),
        "cheats_leer" => json!({
            "oro": g.oro, "habilidades_bd": [], "relaciones": [12],
            "objetos": [{"tipo":"objeto","id":1,"nombre":"Poción","cantidad":3},{"tipo":"objeto","id":2,"nombre":"Éter","cantidad":1},{"tipo":"arma","id":5,"nombre":"Espada de rayo","cantidad":1}],
            "personajes": [{"indice":0,"nombre":"Aria","nivel":12,"hp":g.vida,"mp":80},{"indice":1,"nombre":"Mochi","nivel":10,"hp":240,"mp":120}],
            "variables": [{"id":12,"nombre":"Amistad con Mochi","valor":35}], "interruptores": []
        }),
        "cheats_guardar" => {
            if let Some(o) = v["cambios"]["oro"].as_i64() { g.oro = o; }
            json!({"cambios":["listo"],"copia":"file1.rmmzsave.rex1.bak"})
        }
        "cheats_deshacer" => json!("Volví a la copia anterior"),
        "traduccion_pausar" | "traduccion_cancelar" | "monitor_visible" => Value::Null,
        "streaming_estado" => json!({"instalado": true, "corriendo": true, "cuenta": true, "telefonos": [], "mensaje": "Listo para jugar desde el teléfono."}),
        // Como el PC de verdad: el teléfono pide y el PC confirma (aquí se "acepta" solo a los 2 s).
        "streaming_pedir_pin" => {
            let bueno = v["pin"].as_str() == Some("1234");
            if let Some(p) = p.lock().unwrap().clone() {
                std::thread::spawn(move || {
                    std::thread::sleep(Duration::from_secs(2));
                    p.avisar("moonlight-resultado", if bueno { json!({"ok": true, "texto": "¡Emparejado! Ya puedes jugar desde Moonlight."}) } else { json!({"ok": false, "texto": "Sunshine no aceptó el PIN. (En el simulador el PIN bueno es 1234.)"}) });
                });
            }
            json!("Ahora confirma en el PC: REX te pregunta si dejas que este teléfono vea y controle el PC.")
        }
        "modmenu_estado" => json!({"motor":"rpgmaker","instalado":false,"explica":""}),
        _ => return Err("El simulador no tiene eso".into()),
    })
}

#[tokio::main]
async fn main() {
    let estado = Arc::new(Mutex::new(Juego { oro: 1200, vida: 310, abierto: false, candidatos: vec![] }));
    let celda: Arc<Mutex<Option<Arc<Puente>>>> = Arc::default();
    let (e2, c2) = (estado.clone(), celda.clone());
    let despacho: Despacho = Arc::new(move |cmd, v| Box::pin(ejecutar(e2.clone(), c2.clone(), cmd, v)));
    let archivo = std::env::temp_dir().join("rex_simulador_telefonos.json");
    let p = Puente::nuevo("PC de prueba".into(), "0.31.0".into(), archivo, despacho);
    *celda.lock().unwrap() = Some(p.clone());

    let carpeta = std::env::args().nth(1).map(Into::into).unwrap_or_else(|| {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../movil")
    });
    p.encender(carpeta).await.expect("no pude abrir el puerto");

    let ip = std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| s.connect("192.168.1.1:9").map(|_| s))
        .and_then(|s| s.local_addr())
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "127.0.0.1".into());
    let enlace = format!("http://{ip}:{PUERTO}/#pin={}", p.pin());
    println!("\n  REX · simulador del PC (por CAZU)\n");
    if let Ok(q) = qrcode::QrCode::new(enlace.as_bytes()) {
        println!("{}", q.render::<char>().quiet_zone(true).module_dimensions(2, 1).dark_color('█').light_color(' ').build());
    }
    println!("  Abre en el teléfono: {enlace}");
    println!("  PIN: {}\n  (Ctrl+C para salir)\n", p.pin());

    // Una traducción de mentira para ver la barra moverse en el teléfono.
    let mut hechas = 0usize;
    loop {
        tokio::time::sleep(Duration::from_secs(1)).await;
        hechas = (hechas + 37) % 2400;
        p.avisar("traduccion-progreso", json!({
            "total": 2400, "hechas": hechas, "desde_memoria": 0, "fallidas": 0, "reintentos": 0,
            "frases_por_segundo": 37.0, "segundos_restantes": (2400 - hechas) / 37,
            "muestras": [["勇者よ、目覚めなさい。", "Héroe, despierta."], ["ポーションを手に入れた！", "¡Conseguiste una poción!"]],
            "mensaje": "Ollama · qwen3", "terminado": false
        }));
        p.avisar("rex://monitor", json!({"cpu": 20.0 + (hechas % 30) as f64, "ram": 61.0, "gpu": 48.0 + (hechas % 20) as f64, "temp": 67.0}));
    }
}
