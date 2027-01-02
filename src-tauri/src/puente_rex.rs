//! Une el puente del teléfono (puente.rs) con REX: qué hace cada comando,
//! qué avisos en vivo se reenvían y los botones de Ajustes › Teléfono.
//! Firmado: CAZU

use crate::puente::{Despacho, Dispositivo, Puente, PUERTO};
use crate::{acelerador, biblioteca, cheats, memoria, modmenu, monitor, streaming, traduccion};
use serde::Serialize;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Listener, Manager};

#[derive(Default)]
pub struct EstadoPuente(pub Mutex<Option<Arc<Puente>>>);

fn a<T: serde::de::DeserializeOwned>(v: &Value, k: &str) -> Result<T, String> {
    serde_json::from_value(v.get(k).cloned().unwrap_or(Value::Null))
        .map_err(|_| format!("Falta «{k}»"))
}
fn j<T: Serialize>(x: T) -> Result<Value, String> {
    serde_json::to_value(x).map_err(|e| e.to_string())
}

/* ---------- límites del teléfono (revisión v6) ---------- */

/// Cómo se ve REX en el PC, para que el celular pueda copiarlo. Lo manda la interfaz al cambiar.
static ASPECTO: Mutex<Value> = Mutex::new(Value::Null);

#[tauri::command]
pub fn movil_aspecto(idioma: String, acento: String, fondo: String, mascota: String) {
    *ASPECTO.lock().unwrap_or_else(|e| e.into_inner()) = json!({ "idioma": idioma, "acento": acento, "fondo": fondo, "mascota": mascota });
}

/// Carpetas de los juegos de la biblioteca (ya resueltas). Se ignoran carpetas demasiado
/// generales (una unidad entera o C:\Users) para que nadie "agregue" medio disco.
fn raices_biblioteca(app: &AppHandle) -> Vec<(String, String, std::path::PathBuf)> {
    biblioteca::leer(app)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|g| {
            let r = std::path::Path::new(&g.carpeta).canonicalize().ok()?;
            (r.components().count() >= 3).then_some((g.id, g.carpeta, r))
        })
        .collect()
}

/// P1: ¿el proceso es un juego de la biblioteca? (su .exe está dentro de la carpeta de un juego).
fn pid_es_juego(raices: &[(String, String, std::path::PathBuf)], pid: u32) -> bool {
    let Ok(mut s) = sysinfo::System::new() else { return false };
    let id = sysinfo::Pid::from_u32(pid);
    s.refresh_processes(sysinfo::ProcessesToUpdate::Some(&[id]), true);
    let Some(exe) = s.process(id).and_then(|p| p.exe()).and_then(|e| e.canonicalize().ok()) else { return false };
    raices.iter().any(|(_, _, r)| exe.starts_with(r))
}

fn sesion_es_juego(app: &AppHandle) -> Result<(), String> {
    let e = memoria::mem_estado(app.state());
    if e.conectado && !pid_es_juego(&raices_biblioteca(app), e.pid) {
        return Err("Desde el teléfono solo se pueden tocar juegos de tu biblioteca de REX.".into());
    }
    Ok(())
}

/// P6: la carpeta de un juego de la biblioteca (por id, o una carpeta que esté dentro de uno).
fn carpeta_de_juego(app: &AppHandle, v: &Value) -> Result<String, String> {
    let raices = raices_biblioteca(app);
    if let Ok(id) = a::<String>(v, "id") {
        if let Some((_, original, _)) = raices.iter().find(|(i, _, _)| *i == id) {
            return Ok(original.clone());
        }
    }
    let c: String = a(v, "carpeta")?;
    let r = std::path::Path::new(&c).canonicalize().map_err(|_| "No encontré esa carpeta".to_string())?;
    if raices.iter().any(|(_, _, raiz)| r.starts_with(raiz)) {
        Ok(c)
    } else {
        Err("Desde el teléfono solo se pueden editar juegos de tu biblioteca de REX.".into())
    }
}

/// P2: el teléfono PIDE emparejar Moonlight; el PC pregunta y decide.
static MOONLIGHT_PENDIENTE: Mutex<Option<(String, String, std::time::Instant)>> = Mutex::new(None);

fn pedir_pin_moonlight(app: &AppHandle, v: &Value) -> Result<String, String> {
    use tauri::Emitter;
    let pin: String = a(v, "pin")?;
    if pin.len() != 4 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err("El PIN de Moonlight tiene 4 números.".into());
    }
    let nombre: String = a::<String>(v, "nombre").unwrap_or_else(|_| "Teléfono".into()).chars().filter(|c| !c.is_control()).take(40).collect();
    *MOONLIGHT_PENDIENTE.lock().unwrap() = Some((pin, nombre.clone(), std::time::Instant::now()));
    let _ = app.emit("puente-pide-moonlight", json!({ "nombre": nombre }));
    Ok("Ahora confirma en el PC: REX te pregunta si dejas que este teléfono vea y controle el PC.".into())
}

/// Ejecuta en el PC lo que pide el teléfono (solo lo de puente::PERMITIDOS llega aquí).
async fn ejecutar(app: AppHandle, cmd: String, v: Value) -> Result<Value, String> {
    if cmd.starts_with("inter_") {
        return crate::intercambio_pc::ejecutar(&app, &cmd, &v).await.unwrap_or_else(|| Err("Comando desconocido".into()));
    }
    match cmd.as_str() {
        "biblioteca_listar" => {
            let lista = biblioteca::biblioteca_listar(app.clone(), app.state())?;
            // Sin portadas: el teléfono las pide una a una (con caché) y la lista pesa KB, no MB.
            let ligeros: Vec<Value> = lista
                .into_iter()
                .map(|g| {
                    let tiene = g.portada.is_some();
                    let mut x = serde_json::to_value(g).unwrap_or_default();
                    x["portada"] = Value::Null;
                    x["tiene_portada"] = json!(tiene);
                    x
                })
                .collect();
            j(ligeros)
        }
        "portada" => {
            let id: String = a(&v, "id")?;
            let g = biblioteca::leer(&app)?
                .into_iter()
                .find(|g| g.id == id)
                .ok_or("No está")?;
            j(g.portada)
        }
        // CAZU v0.35: desde el teléfono nunca se pide administrador (el perfil «extremo» va como «máximo»).
        "juego_lanzar" => j(acelerador::juego_lanzar_movil(app.clone(), a(&v, "id")?).await?),
        "mando_abrir" => {
            let ip = v["__ip"].as_str().and_then(|s| s.parse().ok()).ok_or("Sin IP")?;
            crate::mando::abrir(ip, &v, app.path().app_data_dir().ok())
        }
        "mando_modo" => crate::mando::modo(&v),
        // «Igual que en el PC»: idioma, color, fondo y mascota.
        "aspecto_pc" => Ok(ASPECTO.lock().unwrap_or_else(|e| e.into_inner()).clone()),
        "ui_traducir" => {
            let textos: Vec<String> = a(&v, "textos")?;
            if textos.len() > 60 || textos.iter().any(|t| t.len() > 1600) {
                return Err("Demasiado texto de una vez".into());
            }
            j(crate::traduccion::ui_traducir(textos, a(&v, "destino")?, v["origen"].as_str().map(Into::into)).await?)
        }
        "mando_cerrar" => Ok(crate::mando::cerrar()),
        "biblioteca_editar" if matches!(v["acelerador"].as_str(), Some("extremo" | "potencia")) => {
            return Err("Los perfiles Extremo y Potencia máxima (administrador) solo se eligen desde el PC".into())
        }
        "biblioteca_editar" => j(biblioteca::biblioteca_editar(
            app.clone(),
            app.state(),
            a(&v, "id")?,
            a(&v, "favorito")?,
            a(&v, "acelerador")?,
            a(&v, "tecnologias")?,
            a(&v, "portada")?,
            a(&v, "nombre")?,
            None,
            a(&v, "progreso")?,
        )?),

        // Del teléfono solo se ven y se abren juegos de la biblioteca (P1).
        "mem_procesos" => {
            let raices = raices_biblioteca(&app);
            j(memoria::mem_procesos().into_iter().filter(|p| pid_es_juego(&raices, p.pid)).collect::<Vec<_>>())
        }
        "mem_abrir" => {
            let pid: u32 = a(&v, "pid")?;
            if !pid_es_juego(&raices_biblioteca(&app), pid) {
                return Err("Desde el teléfono solo se pueden abrir juegos de tu biblioteca de REX.".into());
            }
            j(memoria::mem_abrir(
            app.clone(),
            app.state(),
            pid,
            a(&v, "nombre")?,
        )?)
        }
        "mem_estado" => j(memoria::mem_estado(app.state())),
        "mem_buscar" => {
            sesion_es_juego(&app)?;
            j(
                memoria::mem_buscar(app.clone(), a(&v, "valorBuscado")?, a(&v, "tipoValor")?)
                    .await?,
            )
        }
        "mem_siguiente" => {
            sesion_es_juego(&app)?;
            j(
                memoria::mem_siguiente(app.clone(), a(&v, "filtro")?, a(&v, "valorBuscado")?)
                    .await?,
            )
        }
        "mem_poner" => j({
            sesion_es_juego(&app)?;
            memoria::mem_poner(
            app.clone(),
            a(&v, "dir")?,
            a(&v, "valorNuevo")?,
            a(&v, "tipoValor")?,
            a(&v, "congelar")?,
        )
        .await?
        }),
        "mem_leer" => j({
            sesion_es_juego(&app)?;
            memoria::mem_leer(app.state(), a(&v, "dir")?, a(&v, "tipoValor")?)?
        }),
        "mem_cerrar" => j(memoria::mem_cerrar(app.state())),
        "mem_trucos" => j(memoria::mem_trucos(app.clone(), a(&v, "juego")?)),
        "mem_trucos_guardar" => j(memoria::mem_trucos_guardar(
            app.clone(),
            a(&v, "juego")?,
            a(&v, "trucos")?,
        )?),

        "cheats_listar" => j(cheats::cheats_listar(carpeta_de_juego(&app, &v)?)?),
        "cheats_leer" => j(cheats::cheats_leer(carpeta_de_juego(&app, &v)?, a(&v, "archivo")?).await?),
        "cheats_guardar" => j(cheats::cheats_guardar(
            app.clone(),
            carpeta_de_juego(&app, &v)?,
            a(&v, "archivo")?,
            a(&v, "cambios")?,
        ).await?),
        "cheats_deshacer" => j(cheats::cheats_deshacer(
            app.clone(),
            carpeta_de_juego(&app, &v)?,
            a(&v, "archivo")?,
        )?),
        "cheats_ficha" => j(cheats::cheats_ficha(carpeta_de_juego(&app, &v)?, a(&v, "archivo")?).await?),
        "cheats_ficha_guardar" => j(cheats::cheats_ficha_guardar(
            app.clone(),
            carpeta_de_juego(&app, &v)?,
            a(&v, "archivo")?,
            a(&v, "cambios")?,
            // Los teléfonos con la versión anterior no lo mandan.
            a(&v, "vistos").ok(),
        )
        .await?),

        "traduccion_analizar" => Err("Abre la traducción desde el PC".into()),
        "traduccion_pausar" => j(traduccion::traduccion_pausar(app.state(), a(&v, "pausa")?)),
        "traduccion_cancelar" => j(traduccion::traduccion_cancelar(app.state())),

        "modmenu_estado" => j(modmenu::modmenu_estado(a(&v, "carpeta")?)),
        "monitor_visible" => j(monitor::visible_telefono(&app, a(&v, "si")?)),
        "streaming_estado" => j(streaming::estado().await),
        "streaming_revisar" => Ok(revisar_streaming().await),
        // Solo abren una ventana en el PC: allí el usuario decide y Windows pide sus permisos.
        "streaming_pedir_preparar" => {
            mostrar_ventana(&app);
            j(tauri::Emitter::emit(&app, "puente-pide-preparar", json!({})).map_err(|e| e.to_string())?)
        }
        "streaming_espera_pin" => {
            mostrar_ventana(&app);
            j(tauri::Emitter::emit(&app, "puente-espera-pin", json!({})).map_err(|e| e.to_string())?)
        }
        "wifi_medido" => {
            // Solo números: lo que mande el teléfono se muestra en la pantalla del PC.
            let n = |k: &str| v.get(k).and_then(|x| x.as_f64()).filter(|x| x.is_finite() && *x >= 0.0).unwrap_or(0.0);
            let d = json!({ "mbps": n("mbps"), "ms": n("ms"), "temblor": n("temblor"), "perdidos": n("perdidos") });
            j(tauri::Emitter::emit(&app, "wifi-medido", d).map_err(|e| e.to_string())?)
        }
        "streaming_pedir_pin" => j(pedir_pin_moonlight(&app, &v)?),
        _ => Err("Comando desconocido".into()),
    }
}

/// Trae la ventana de REX al frente: el usuario acaba de pedir algo desde su celular y se contesta aquí.
pub fn mostrar_ventana(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// Todo lo que hace falta para jugar en el celular, en una sola respuesta (para «Comprobar y arreglar»).
async fn revisar_streaming() -> Value {
    let red = tauri::async_runtime::spawn_blocking(crate::red_pc::diagnostico);
    let (estado, uuid, escritorio, red) = tokio::join!(streaming::estado(), streaming::identidad(), streaming::escritorio(), red);
    let red = red.unwrap_or_default();
    let mut v = json!(estado);
    v["uuid"] = json!(uuid);
    v["escritorio"] = json!(escritorio);
    v["red_publica"] = json!(red.red_publica);
    v["firewall"] = json!(red.firewall);
    v["mac"] = json!(red.mac);
    v
}

/// Reenvía al teléfono los mismos avisos en vivo que ve la app del PC.
fn reenviar(app: &AppHandle, p: &Arc<Puente>) {
    for ev in [
        "traduccion-progreso",
        "mem-avance",
        "mem-cerrado",
        "juego-abierto",
        "juego-cerrado",
        "partidas-cambiaron",
    ] {
        let p = p.clone();
        app.listen_any(ev, move |e| {
            p.avisar(ev, serde_json::from_str(e.payload()).unwrap_or(Value::Null));
        });
    }
    // El monitor manda mucho detalle: al teléfono solo lo que muestra (menos datos, menos batería).
    let p2 = p.clone();
    app.listen_any("rex://monitor", move |e| {
        let Ok(s) = serde_json::from_str::<Value>(e.payload()) else { return };
        let tot = s["ram_total_bytes"].as_f64().unwrap_or(0.0);
        let temp = s["temperatures"].as_array().and_then(|t| {
            t.iter().filter_map(|x| x["celsius"].as_f64()).reduce(f64::max)
        });
        p2.avisar(
            "rex://monitor",
            json!({
                "cpu": s["cpu_percent"],
                "gpu": s["gpu_percent"],
                "ram": if tot > 0.0 { json!(s["ram_used_bytes"].as_f64().unwrap_or(0.0) / tot * 100.0) } else { Value::Null },
                "temp": temp,
            }),
        );
    });
}

/// IPs de este PC en la red de casa (para el QR y para escribir en Moonlight), la mejor primero.
/// Antes se tomaba la de la ruta por defecto: con VPN, WSL/Hyper-V, VirtualBox o Radmin
/// salía la IP de ese adaptador virtual y el teléfono no llegaba (solo servía la IP de Sunshine).
fn ips_locales() -> Vec<String> {
    let mut v: Vec<(u8, std::net::Ipv4Addr)> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|i| !i.is_loopback() && i.is_oper_up())
        .filter_map(|i| match i.addr {
            if_addrs::IfAddr::V4(ref a) if a.ip.is_private() => Some((rango_ip(&i.name, i.is_p2p(), a.ip), a.ip)),
            _ => None,
        })
        .collect();
    v.sort();
    v.dedup_by_key(|x| x.1);
    v.into_iter().map(|(_, ip)| ip.to_string()).collect()
}

/// Menor = mejor. Wi-Fi/Ethernet de verdad primero; adaptadores virtuales y VPN al final.
fn rango_ip(nombre: &str, p2p: bool, ip: std::net::Ipv4Addr) -> u8 {
    let n = nombre.to_lowercase();
    const VIRTUAL: [&str; 16] = ["vethernet", "virtualbox", "vmware", "vmnet", "wsl", "hyper-v", "docker", "vpn", "radmin", "hamachi", "zerotier", "tailscale", "wireguard", "tap", "tun", "loopback"];
    let tipo = if p2p || VIRTUAL.iter().any(|x| n.contains(x)) {
        2
    } else if ["wlan", "eth", "en"].iter().any(|x| n.starts_with(x))
        || ["wi-fi", "wifi", "ethernet", "inalámbrica", "área local", "local area"].iter().any(|x| n.contains(x))
    {
        0
    } else {
        1
    };
    let [a, b, ..] = ip.octets();
    let red = match (a, b) {
        (192, 168) => 0,
        (10, _) => 1,
        _ => 2,
    };
    tipo * 3 + red
}

#[derive(Serialize)]
pub struct InfoPuente {
    encendido: bool,
    pin: String,
    /// Lo que va en el QR: abre la app del teléfono ya con el PIN puesto.
    enlace: Option<String>,
    /// El mismo enlace como QR (SVG listo para poner en la página).
    qr_svg: Option<String>,
    ips: Vec<String>,
    puerto: u16,
    dispositivos: Vec<Dispositivo>,
}

fn info(p: Option<&Arc<Puente>>) -> InfoPuente {
    let ips = ips_locales();
    match p {
        Some(p) => {
            let enlace = ips
                .first()
                .map(|ip| format!("http://{ip}:{PUERTO}/#pin={}", p.pin()));
            InfoPuente {
                encendido: p.encendido(),
                pin: p.pin(),
                qr_svg: enlace.as_deref().and_then(qr),
                enlace,
                ips,
                puerto: PUERTO,
                dispositivos: p.dispositivos(),
            }
        }
        None => InfoPuente {
            encendido: false,
            pin: String::new(),
            enlace: None,
            qr_svg: None,
            ips,
            puerto: PUERTO,
            dispositivos: vec![],
        },
    }
}

fn qr(texto: &str) -> Option<String> {
    let c = qrcode::QrCode::new(texto.as_bytes()).ok()?;
    Some(
        c.render::<qrcode::render::svg::Color>()
            .min_dimensions(220, 220)
            .dark_color(qrcode::render::svg::Color("#120a1c"))
            .light_color(qrcode::render::svg::Color("#ffffff"))
            .build(),
    )
}

fn crear(app: &AppHandle) -> Result<Arc<Puente>, String> {
    let datos = app.path().app_data_dir().map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&datos).map_err(|e| e.to_string())?;
    let h = app.clone();
    let despacho: Despacho = Arc::new(move |cmd, v| Box::pin(ejecutar(h.clone(), cmd, v)));
    let nombre = std::env::var("COMPUTERNAME").unwrap_or_else(|_| "Mi PC".into());
    let p = Puente::nuevo(
        nombre,
        app.package_info().version.to_string(),
        datos.join("telefonos.json"),
        despacho,
    );
    reenviar(app, &p);
    crate::intercambio_pc::limpiar_temporales();
    Ok(p)
}

#[tauri::command]
pub async fn puente_encender(
    app: AppHandle,
    estado: tauri::State<'_, EstadoPuente>,
) -> Result<InfoPuente, String> {
    let p = {
        let mut g = estado.0.lock().unwrap();
        if g.is_none() {
            *g = Some(crear(&app)?);
        }
        g.clone().unwrap()
    };
    if !p.encendido() {
        let carpeta = carpeta_movil(&app)?;
        p.encender(carpeta).await?;
    }
    Ok(info(Some(&p)))
}

#[tauri::command]
pub fn puente_apagar(estado: tauri::State<'_, EstadoPuente>) -> InfoPuente {
    let g = estado.0.lock().unwrap();
    if let Some(p) = g.as_ref() {
        p.apagar();
    }
    info(g.as_ref())
}

#[tauri::command]
pub fn puente_estado(estado: tauri::State<'_, EstadoPuente>) -> InfoPuente {
    info(estado.0.lock().unwrap().as_ref())
}

#[tauri::command]
pub fn puente_nuevo_pin(estado: tauri::State<'_, EstadoPuente>) -> InfoPuente {
    let g = estado.0.lock().unwrap();
    if let Some(p) = g.as_ref() {
        p.nuevo_pin();
    }
    info(g.as_ref())
}

#[tauri::command]
pub fn puente_olvidar_todos(estado: tauri::State<'_, EstadoPuente>) -> InfoPuente {
    let g = estado.0.lock().unwrap();
    if let Some(p) = g.as_ref() {
        p.olvidar_todos();
    }
    info(g.as_ref())
}

/// El usuario respondió en el PC a «¿Dejar que este teléfono vea y controle tu PC?».
#[tauri::command]
pub async fn streaming_aprobar_pin(estado: tauri::State<'_, EstadoPuente>, si: bool) -> Result<String, String> {
    let pedido = MOONLIGHT_PENDIENTE.lock().unwrap().take();
    let p = estado.0.lock().unwrap().clone();
    let Some((pin, nombre, cuando)) = pedido.filter(|x| x.2.elapsed() < std::time::Duration::from_secs(280)) else {
        return Err("Ese pedido ya caducó. Pídelo otra vez desde el teléfono.".into());
    };
    let _ = cuando;
    let r = if si { streaming::pin(pin, nombre, None).await } else { Err("No aceptaste en el PC.".into()) };
    if let Some(p) = p {
        p.avisar("moonlight-resultado", match &r { Ok(t) => json!({ "ok": true, "texto": t }), Err(t) => json!({ "ok": false, "texto": t }) });
    }
    r
}

#[tauri::command]
pub fn puente_olvidar(estado: tauri::State<'_, EstadoPuente>, desde: u64) -> InfoPuente {
    let g = estado.0.lock().unwrap();
    if let Some(p) = g.as_ref() {
        p.olvidar(desde);
    }
    info(g.as_ref())
}

/* ---------- Jugar en el teléfono (Sunshine + Moonlight): botones del PC ---------- */

#[tauri::command]
pub async fn streaming_estado() -> streaming::Estado {
    streaming::estado().await
}

#[tauri::command]
pub async fn streaming_instalar() -> Result<String, String> {
    streaming::instalar().await
}

#[tauri::command]
pub async fn streaming_instalar_mandos() -> Result<String, String> {
    streaming::instalar_mandos().await
}

#[tauri::command]
pub async fn streaming_crear_cuenta() -> Result<String, String> {
    streaming::crear_cuenta().await
}

/// Moonlight que esperan PIN (pantalla Conectar del PC). `null` = Sunshine viejo, no los lista.
#[tauri::command]
pub async fn streaming_pendientes() -> Result<Option<Vec<streaming::Pendiente>>, String> {
    streaming::pendientes().await
}

/// Firewall y red «Pública» de Windows: lo que suele dejar al teléfono sin llegar al PC.
/// Se llama al abrir Ajustes › Teléfono (no en cada refresco: usa netsh y PowerShell).
#[tauri::command]
pub async fn puente_diagnostico() -> crate::red_pc::Diagnostico {
    tauri::async_runtime::spawn_blocking(crate::red_pc::diagnostico).await.unwrap_or_default()
}

/// Pone la regla del Firewall para el puerto del teléfono (Windows pide permiso).
#[tauri::command]
pub async fn puente_permitir_firewall() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(|| crate::red_pc::permitir_firewall(PUERTO)).await.map_err(|e| e.to_string())?
}

/// «Pública» → «Privada» (solo si el usuario dijo que es la red de su casa; Windows pide permiso).
#[tauri::command]
pub async fn puente_red_privada() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(crate::red_pc::red_privada).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn streaming_arrancar() -> Result<String, String> {
    streaming::arrancar().await
}

/// Celulares/teles emparejados en Sunshine (para quitar los rotos o repetidos).
#[tauri::command]
pub async fn streaming_clientes() -> Result<Vec<streaming::Cliente>, String> {
    streaming::clientes().await
}

#[tauri::command]
pub async fn streaming_quitar_cliente(uuid: String) -> Result<String, String> {
    streaming::quitar_cliente(uuid).await
}

/// PIN de Moonlight escrito en el PC: quien lo escribe está frente al PC, así que ya es el permiso.
#[tauri::command]
pub async fn streaming_pin_pc(estado: tauri::State<'_, EstadoPuente>, pin: String, pedido: Option<String>) -> Result<String, String> {
    let r = streaming::pin(pin, String::new(), pedido).await?;
    // El celular que espera en «Jugar aquí» sigue solo al paso siguiente.
    if let Some(p) = estado.0.lock().unwrap().clone() {
        p.avisar("moonlight-emparejado", json!({}));
    }
    Ok(r)
}

#[tauri::command]
pub async fn streaming_cancelar_pin(pedido: String) -> Result<String, String> {
    streaming::cancelar(pedido).await
}

#[tauri::command]
pub async fn streaming_usar_cuenta(usuario: String, clave: String) -> Result<String, String> {
    streaming::usar_cuenta(usuario, clave).await
}

/// Pone los juegos de la biblioteca en Moonlight (portadas PNG guardadas en datos de REX).
#[tauri::command]
pub async fn streaming_sincronizar(app: AppHandle) -> Result<String, String> {
    use base64::Engine;
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?.join("portadas_moonlight");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut lista = vec![];
    for g in biblioteca::leer(&app)? {
        let Some(exe) = g.exe.clone() else { continue };
        let portada = g.portada.as_deref().and_then(|d| d.strip_prefix("data:image/png;base64,")).and_then(|b| {
            let bytes = base64::engine::general_purpose::STANDARD.decode(b).ok()?;
            let p = dir.join(format!("{}.png", g.id));
            std::fs::write(&p, bytes).ok()?;
            Some(p)
        });
        lista.push((g.id.clone(), g.nombre.clone(), exe, g.carpeta.clone(), portada));
    }
    streaming::sincronizar(lista).await
}

/// La web del teléfono va dentro del .exe: así funciona igual con el instalador que con el
/// REX.exe suelto (sin carpeta de recursos al lado). Se copia a la carpeta de datos de REX.
const MOVIL: &[(&str, &[u8])] = &[
    ("index.html", include_bytes!("../movil/index.html")),
    ("app.js", include_bytes!("../movil/app.js")),
    ("app.css", include_bytes!("../movil/app.css")),
    ("rex-ficha.js", include_bytes!("../movil/rex-ficha.js")),
    ("telefono.js", include_bytes!("../movil/telefono.js")),
    ("verpc.js", include_bytes!("../movil/verpc.js")),
    ("apps.js", include_bytes!("../movil/apps.js")),
    ("rex-play.js", include_bytes!("../movil/rex-play.js")),
    ("enlace.js", include_bytes!("../movil/enlace.js")),
    ("rex-celular.js", include_bytes!("../movil/rex-celular.js")),
    ("rex-logros.js", include_bytes!("../movil/rex-logros.js")),
    ("rex-tutorial.js", include_bytes!("../movil/rex-tutorial.js")),
    ("sw.js", include_bytes!("../movil/sw.js")),
    ("manifest.webmanifest", include_bytes!("../movil/manifest.webmanifest")),
    ("icono.png", include_bytes!("../movil/icono.png")),
    ("icono-512.png", include_bytes!("../movil/icono-512.png")),
    // Diseño v1.0 del móvil (fondos del PC como imágenes ligeras).
    ("rex-movil-diseno.css", include_bytes!("../movil/rex-movil-diseno.css")),
    ("rex-movil-diseno.js", include_bytes!("../movil/rex-movil-diseno.js")),
    ("rex-fondos.js", include_bytes!("../movil/rex-fondos.js")),
    // Ajustes, idiomas y mascota del celular. Las dos últimas son copias de ui/modulos (lo comprueba una prueba).
    ("rex-movil-ajustes.js", include_bytes!("../movil/rex-movil-ajustes.js")),
    ("rex-fiestas.js", include_bytes!("../movil/rex-fiestas.js")),
    ("rex-navidad.js", include_bytes!("../movil/rex-navidad.js")),
    ("rex-lanzamiento.js", include_bytes!("../movil/rex-lanzamiento.js")),
    ("rex-movil-idiomas.js", include_bytes!("../movil/rex-movil-idiomas.js")),
    ("rex-idioma.js", include_bytes!("../movil/rex-idioma.js")),
    ("rex-mascota.js", include_bytes!("../movil/rex-mascota.js")),
    ("rex-pase.js", include_bytes!("../movil/rex-pase.js")),
    ("fondos/agujero.jpg", include_bytes!("../movil/fondos/agujero.jpg")),
    ("fondos/aurora.jpg", include_bytes!("../movil/fondos/aurora.jpg")),
    ("fondos/despegue.jpg", include_bytes!("../movil/fondos/despegue.jpg")),
    ("fondos/galaxia.jpg", include_bytes!("../movil/fondos/galaxia.jpg")),
    ("fondos/neon.jpg", include_bytes!("../movil/fondos/neon.jpg")),
    ("fondos/oceano.jpg", include_bytes!("../movil/fondos/oceano.jpg")),
    ("fondos/ojo.jpg", include_bytes!("../movil/fondos/ojo.jpg")),
    ("fondos/pop.jpg", include_bytes!("../movil/fondos/pop.jpg")),
    ("fondos/quasar.jpg", include_bytes!("../movil/fondos/quasar.jpg")),
    ("fondos/retro.jpg", include_bytes!("../movil/fondos/retro.jpg")),
    ("fondos/suave.jpg", include_bytes!("../movil/fondos/suave.jpg")),
];

fn carpeta_movil(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    let d = app.path().app_data_dir().map_err(|e| e.to_string())?.join("movil");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    for (n, b) in MOVIL {
        let r = d.join(n);
        if let Some(padre) = r.parent() {
            let _ = std::fs::create_dir_all(padre);
        }
        if std::fs::read(&r).ok().as_deref() != Some(*b) {
            std::fs::write(&r, b).map_err(|e| e.to_string())?;
        }
    }
    Ok(d)
}

#[cfg(test)]
mod pruebas_ip {
    use super::{rango_ip, MOVIL};

    /// La web del celular está en dos carpetas y comparte dos módulos con la app del PC: si se
    /// cambia uno y no los otros, el celular se queda con la versión vieja sin que nadie lo note.
    #[test]
    fn las_copias_del_celular_son_iguales() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        // Git en Windows puede cambiar los finales de línea.
        let leer = |p: &str| std::fs::read(raiz.join(p)).unwrap_or_default().into_iter().filter(|b| *b != b'\r').collect::<Vec<u8>>();
        for (n, _) in MOVIL {
            assert!(leer(&format!("src-tauri/movil/{n}")) == leer(&format!("android/movil/{n}")), "distinto: movil/{n}");
        }
        for n in ["rex-idioma.js", "rex-mascota.js", "rex-navidad.js", "rex-fiestas.js", "rex-pase.js", "rex-lanzamiento.js"] {
            assert!(leer(&format!("ui/modulos/{n}")) == leer(&format!("android/movil/{n}")), "distinto: ui/modulos/{n}");
        }
    }
    /// Un archivo en index.html o en la caché de sw.js que no esté en MOVIL da 404 en la web que sirve el PC.
    #[test]
    fn el_pc_sirve_todo_lo_que_pide_la_web() {
        let texto = |n: &str| String::from_utf8_lossy(MOVIL.iter().find(|(m, _)| *m == n).unwrap().1).into_owned();
        let (index, sw) = (texto("index.html"), texto("sw.js"));
        let lista = sw.split("ARCH = [").nth(1).and_then(|t| t.split(']').next()).expect("sw.js sin lista ARCH");
        let pide: Vec<&str> = index.split("src=\"").skip(1).filter_map(|t| t.split('"').next()).chain(lista.split('"').skip(1).step_by(2)).collect();
        assert!(pide.len() > 10, "no encontré los archivos de la web");
        for n in pide.into_iter().filter(|n| *n != "./" && !n.is_empty() && !n.contains(':')) {
            assert!(MOVIL.iter().any(|(m, _)| *m == n), "falta en MOVIL: {n}");
        }
    }
    #[test]
    fn wifi_antes_que_adaptadores_virtuales() {
        let wifi = rango_ip("Wi-Fi", false, "192.168.0.15".parse().unwrap());
        assert!(wifi < rango_ip("vEthernet (WSL)", false, "172.20.48.1".parse().unwrap()));
        assert!(wifi < rango_ip("VirtualBox Host-Only Network", false, "192.168.56.1".parse().unwrap()));
        assert!(wifi < rango_ip("Radmin VPN", false, "10.0.0.5".parse().unwrap()));
        assert!(wifi < rango_ip("Algo", true, "10.8.0.2".parse().unwrap()));
        assert!(rango_ip("Ethernet", false, "10.0.0.20".parse().unwrap()) < rango_ip("vEthernet (Default Switch)", false, "192.168.1.9".parse().unwrap()));
    }
}
