//! Bucle de traducción por lotes, compartido por REX para PC y REX del celular
//! (android/rex-movil lo usa con #[path]). Usa la memoria, glosario, contexto,
//! revisor de calidad, modo híbrido y traductores de respaldo. · CAZU
//! Cada mod.rs que lo use debe tener: Control (con `prueba`), Progreso, consola, corto,
//! cliente_para.

use super::memoria::Memoria;
use super::proveedores::{self, Config, Fallo};
use super::{calidad, cliente_para, consola, corto, pistas, proteccion, Control, Progreso};
use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use tokio::task::JoinSet;

type Resultado = Result<BTreeMap<String, String>, Fallo>;

/// Un lote que ya se mandó y espera respuesta.
struct Envio {
    lote: Vec<(String, u32)>,
    protegidos: Vec<proteccion::Protegido>,
    numero: usize,
    a_nube: bool,
    /// Con qué traductor de la lista se mandó (por si luego se cambió al de respaldo).
    n_cfg: usize,
    /// Lleva nombres del juego (glosario automático).
    nombres: bool,
    inicio: Instant,
    proveedor: String,
}

fn lote_inicial(cfg: &Config) -> usize {
    if cfg.tipo == "local" { 128 } else { cfg.lote.clamp(1, 150) }
}

/// El corazón de la traducción, sin depender de la ventana (así se puede probar).
#[allow(clippy::too_many_arguments)]
pub(super) async fn traducir_textos(
    mut unicas: Vec<String>,
    mem: &Memoria,
    cfgs: &[Config],
    ayuda: &pistas::DelJuego,
    origen: &str,
    destino: &str,
    control: &Control,
    emitir: impl Fn(Progreso),
) -> Result<(), String> {
    // Traductor actual: si falla sin remedio, se pasa al siguiente de la lista (respaldo).
    let mut n_cfg = 0;
    let mut cfg = cfgs.first().ok_or("Falta el traductor")?;
    let prueba = control.prueba.load(Ordering::SeqCst);
    let es_prueba = prueba > 0 && unicas.len() > prueba;
    if es_prueba {
        unicas.truncate(prueba);
        consola(format!("Traducción de prueba: solo los primeros {prueba} textos del juego. Aplica y mira cómo queda; luego «Traducir» sigue con el resto sin repetir lo hecho."));
    }
    let mut p = Progreso {
        total: unicas.len(),
        prueba: es_prueba,
        ..Default::default()
    };
    let pendientes: Vec<String> = unicas
        .into_iter()
        .filter(|t| mem.buscar(origen, destino, t).is_none())
        .collect();
    // Glosario (v0.36): lo que fijó el usuario se guarda directo; los nombres del juego van primero
    // y, ya traducidos, se respetan en el resto de líneas.
    let fijo = pistas::Glosario::nuevo(ayuda.usuario.iter().cloned());
    let (directas, pendientes): (Vec<String>, Vec<String>) =
        pendientes.into_iter().partition(|t| fijo.exacto(t).is_some());
    for t in &directas {
        mem.guardar(origen, destino, t, fijo.exacto(t).unwrap_or(t.as_str()), "glosario")?;
    }
    let es_termino: std::collections::HashSet<&str> =
        ayuda.terminos.iter().map(String::as_str).collect();
    let (mut pendientes, resto): (Vec<String>, Vec<String>) =
        pendientes.into_iter().partition(|t| es_termino.contains(t.trim()));
    pendientes.extend(resto);
    let mut glos_auto: Vec<(String, String)> = ayuda
        .terminos
        .iter()
        .filter_map(|t| mem.buscar(origen, destino, t).map(|d| (t.clone(), d)))
        .collect();
    let armar = |auto: &[(String, String)]| {
        pistas::Glosario::nuevo(ayuda.usuario.iter().cloned().chain(auto.iter().cloned()))
    };
    let mut glosario = armar(&glos_auto);
    p.desde_memoria = p.total - pendientes.len();
    p.hechas = p.desde_memoria;
    p.mensaje = format!(
        "{} textos ya estaban en la memoria; faltan {}",
        p.desde_memoria,
        pendientes.len()
    );
    consola(format!(
        "Leí {} textos distintos del juego. {} ya estaban traducidos en la memoria; faltan {}.",
        p.total,
        p.desde_memoria,
        pendientes.len()
    ));
    consola(format!(
        "Traductor: {} · lotes de {} frases",
        cfg.nombre(),
        cfg.lote
    ));
    if cfgs.len() > 1 {
        let r: Vec<String> = cfgs[1..].iter().map(|c| c.nombre()).collect();
        consola(format!("Respaldo si falla: {}", r.join(" → ")));
    }
    if !ayuda.terminos.is_empty() || !ayuda.usuario.is_empty() {
        consola(format!(
            "Glosario: {} nombres del juego y {} tuyos (rex_glosario.txt) se traducen siempre igual.",
            ayuda.terminos.len(),
            ayuda.usuario.len()
        ));
    }
    let mut n_lote = 0;
    // Velocidad con media móvil de los últimos ~30 s (más estable que la media total).
    let mut historial: std::collections::VecDeque<(Instant, usize)> =
        std::collections::VecDeque::new();
    emitir(p.clone());

    let mut cliente = cliente_para(cfg)?;
    let inicio = Instant::now();
    let mut traducidas_ahora = 0usize;
    // cola: (texto original, intentos)
    let mut cola: VecDeque<(String, u32)> = pendientes.into_iter().map(|t| (t, 0)).collect();
    let mut lote_actual = lote_inicial(cfg);
    let mut buenos_seguidos = 0;
    let mut leves: u32 = 0;
    // Modo híbrido: lo dudoso (ya falló una vez el revisor) va al proveedor de la nube.
    let mut nube_ok = cfg.nube.is_some();
    if let Some(n) = &cfg.nube {
        consola(format!("Modo híbrido: lo dudoso se revisa con {}", n.nombre()));
    }
    // Varios pedidos a la vez: mientras uno espera respuesta, los demás ya van en camino.
    // Empieza con 2 y sube de a uno; si el proveedor pide calma (429), baja a la mitad.
    let mut vuelo: JoinSet<(Envio, Resultado)> = JoinSet::new();
    let mut a_la_vez = cfg.paralelo().min(2);
    // Lo máximo que aguantó el proveedor; se vuelve a probar uno más cada 20 lotes buenos.
    let mut techo = cfg.paralelo();
    let mut sin_limite = 0;
    let mut no_antes = Instant::now();
    let mut espera = 2;
    let mut nombres_en_vuelo = 0usize;
    if cfg.paralelo() > 1 {
        consola(format!("Mando hasta {} lotes a la vez.", cfg.paralelo()));
        if cfg.tipo == "ollama" {
            consola("Consejo: si tu gráfica tiene memoria de sobra, pon la variable de Windows OLLAMA_NUM_PARALLEL en 3 y reinicia Ollama: así atiende varios lotes de verdad a la vez.");
        }
    }

    loop {
        if control.cancelar.load(Ordering::SeqCst) {
            p.mensaje = "Cancelado. Lo traducido ya quedó guardado en la memoria.".into(); p.cancelado = true;
            break;
        }
        let quieto = control.pausa.load(Ordering::SeqCst) || Instant::now() < no_antes;
        while !quieto && vuelo.len() < a_la_vez && !cola.is_empty() {
            // Los nombres del juego van primero: el resto espera para usarlos siempre igual.
            if nombres_en_vuelo > 0 && !cola.front().is_some_and(|(t, _)| es_termino.contains(t.trim())) {
                break;
            }
            // Armar el lote respetando el tope de caracteres.
            let a_nube = nube_ok && cfg.nube.is_some() && cola.front().map(|(_, n)| *n >= 1).unwrap_or(false);
            let usar: &Config = if a_nube { cfg.nube.as_deref().unwrap() } else { cfg };
            let mut lote: Vec<(String, u32)> = Vec::new();
            let mut caracteres = 0;
            while let Some((t, n)) = cola.front() {
                if a_nube {
                    // Las dudosas van juntas a la nube (las reintentadas están al final de la cola).
                    let tam = t.len() + 12;
                    if *n == 0 || (!lote.is_empty() && (lote.len() >= usar.lote.clamp(1, 128) || caracteres + tam > usar.tope_caracteres())) {
                        break;
                    }
                    caracteres += tam;
                    lote.push(cola.pop_front().unwrap());
                    continue;
                }
                // Último intento: la línea va sola, sin otras que la confundan.
                if *n >= 2 && !lote.is_empty() {
                    break;
                }
                if *n >= 2 {
                    lote.push(cola.pop_front().unwrap());
                    break;
                }
                let tam = t.len()
                    + 12
                    + if cfg.es_ia() {
                        ayuda.contexto.get(t).map_or(0, |c| c.len())
                    } else {
                        0
                    };
                if !lote.is_empty()
                    && (lote.len() >= lote_actual || caracteres + tam > cfg.tope_caracteres())
                {
                    break;
                }
                caracteres += tam;
                lote.push((t.clone(), *n));
                cola.pop_front();
            }
            let mut protegidos: Vec<proteccion::Protegido> =
                lote.iter().map(|(t, _)| proteccion::proteger_bordes(t)).collect();
            // Los modelos del PC se enredan con gritos y risas largas; los de la nube, casi nunca.
            let en_pc = matches!(usar.tipo.as_str(), "local" | "ollama" | "libre");
            for ((_, n), pr) in lote.iter().zip(protegidos.iter_mut()) {
                if en_pc || *n >= 1 {
                    pr.texto = calidad::acortar(&pr.texto);
                }
            }
            // Glosario y contexto: a la IA se le dan en el mensaje; a los demás, el glosario va como marcas.
            let mut extra = proveedores::Pistas::default();
            for (i, ((t, _), pr)) in lote.iter().zip(protegidos.iter_mut()).enumerate() {
                if usar.es_ia() {
                    for (o, d) in glosario.para(t) {
                        extra.glosario.insert(o.into(), d.into());
                    }
                    if let Some(c) = ayuda.contexto.get(t) {
                        extra.contexto.insert((i + 1).to_string(), c.clone());
                    }
                } else {
                    glosario.marcar(pr);
                }
            }
            let pedido: BTreeMap<String, String> = protegidos
                .iter()
                .enumerate()
                .map(|(i, pr)| ((i + 1).to_string(), pr.texto.clone()))
                .collect();

            n_lote += 1;
            consola(format!(
                "→ Lote {n_lote}: {} frase(s). «{}»",
                lote.len(),
                corto(&lote[0].0)
            ));
            let nombres = lote.iter().any(|(t, _)| es_termino.contains(t.trim()));
            nombres_en_vuelo += nombres as usize;
            let envio = Envio { lote, protegidos, numero: n_lote, a_nube, n_cfg, nombres, inicio: Instant::now(), proveedor: usar.nombre() };
            let (cl, us, o, d) = (cliente.clone(), usar.clone(), origen.to_string(), destino.to_string());
            vuelo.spawn(async move {
                let r = proveedores::traducir_con(&cl, &us, &o, &d, &pedido, &extra).await;
                (envio, r)
            });
        }
        if vuelo.is_empty() {
            if cola.is_empty() {
                break;
            }
            // En pausa o esperando al proveedor.
            tokio::time::sleep(Duration::from_millis(100)).await;
            continue;
        }
        let llegada = tokio::select! {
            r = vuelo.join_next() => r,
            _ = tokio::time::sleep(Duration::from_millis(250)) => continue,
        };
        let (Envio { lote, protegidos, numero, a_nube, n_cfg: con_cfg, nombres, inicio: t_lote, proveedor }, respuesta) = match llegada {
            Some(Ok(x)) => x,
            Some(Err(e)) => return Err(format!("Falló un lote: {e}. Lo ya traducido quedó guardado.")),
            None => continue,
        };
        nombres_en_vuelo -= nombres as usize;
        // Vuelve al principio de la cola, en su orden.
        let devolver = |cola: &mut VecDeque<(String, u32)>, lote: Vec<(String, u32)>| {
            for x in lote.into_iter().rev() {
                cola.push_front(x);
            }
        };
        let respuesta = match respuesta {
            // Respondió algo inservible: cada línea gasta un intento y el lote se achica.
            Err(Fallo::Rota(e)) => {
                consola(format!("↻ Lote {numero}: {e}; lo repito en trozos más pequeños"));
                if e == proveedores::TARDO {
                    leves += 1;
                    if leves > 30 {
                        p.mensaje = format!("Se detuvo: {e} muchas veces seguidas. Lo ya traducido quedó guardado.");
                        break;
                    }
                }
                BTreeMap::new()
            }
            Ok(r) => {
                leves = 0;
                if Instant::now() >= no_antes {
                    espera = 2;
                    if con_cfg == n_cfg {
                        sin_limite += 1;
                        if sin_limite % 20 == 0 {
                            techo = (techo + 1).min(cfg.paralelo());
                        }
                        a_la_vez = (a_la_vez + 1).min(techo);
                    }
                }
                r
            }
            // Falló un traductor que ya se cambió por el de respaldo: solo se repite el lote.
            Err(_) if con_cfg != n_cfg => {
                devolver(&mut cola, lote);
                continue;
            }
            // Más de 2 minutos de espera = cuota del día agotada: no tiene sentido esperar horas.
            Err(Fallo::Esperar(s)) if espera <= 16 && s <= 120 => {
                devolver(&mut cola, lote);
                // Si varios lotes chocan con el límite a la vez, cuenta como uno solo.
                if Instant::now() >= no_antes {
                    let seg = if s > 0 { s.min(60) } else { espera };
                    no_antes = Instant::now() + Duration::from_secs(seg);
                    espera *= 2;
                    techo = (a_la_vez - 1).max(1);
                    a_la_vez = (a_la_vez / 2).max(1);
                    sin_limite = 0;
                    p.mensaje = format!("Límite de peticiones: espero {seg} s…");
                    consola(format!("⏳ El proveedor pide esperar: {seg} s. Sigo con {a_la_vez} lote(s) a la vez."));
                    p.muestras.clear();
                    emitir(p.clone());
                }
                continue;
            }
            Err(Fallo::Esperar(_)) if a_nube => {
                consola(format!("⚠ La nube sigue limitando las peticiones; sigo solo con {}", cfg.nombre()));
                nube_ok = false;
                cola.extend(lote);
                continue;
            }
            Err(Fallo::Grave(e)) if a_nube => {
                // La nube falló (clave, cuota…): se sigue solo con el traductor principal.
                if nube_ok {
                    consola(format!("⚠ La nube falló ({e}); sigo solo con {}", cfg.nombre()));
                }
                nube_ok = false;
                cola.extend(lote);
                continue;
            }
            Err(Fallo::Leve(e)) if leves < 5 || n_cfg + 1 >= cfgs.len() => {
                // Si varios lotes se caen a la vez (se fue la red), cuenta como un solo fallo.
                if Instant::now() < no_antes {
                    devolver(&mut cola, lote);
                    continue;
                }
                // Fallo pasajero: esperar 1, 2, 4… s antes de seguir.
                leves += 1;
                let seg = 1 << (leves - 1).min(4);
                p.mensaje = format!("Traduciendo… (reintento: {e})");
                consola(format!("↻ Fallo pasajero ({e}); reintento en {seg} s"));
                no_antes = Instant::now() + Duration::from_secs(seg);
                emitir(p.clone());
                if leves > 30 {
                    p.mensaje = format!("Se detuvo: {e}. Lo ya traducido quedó guardado.");
                    break;
                }
                devolver(&mut cola, lote);
                continue;
            }
            // Error grave, cuota agotada o muchos fallos seguidos con respaldo disponible.
            Err(f) => {
                let e = match &f {
                    Fallo::Grave(e) | Fallo::Leve(e) | Fallo::Rota(e) => e.clone(),
                    Fallo::Esperar(_) => "sigue limitando las peticiones (¿cuota diaria agotada?)".into(),
                };
                consola(format!("✗ Error de {}: {e}", cfg.nombre()));
                // Respaldo (v0.36): seguir con el siguiente traductor, sin perder el lote.
                if n_cfg + 1 < cfgs.len() {
                    n_cfg += 1;
                    cfg = &cfgs[n_cfg];
                    cliente = cliente_para(cfg)?;
                    lote_actual = lote_inicial(cfg);
                    leves = 0;
                    espera = 2;
                    no_antes = Instant::now();
                    a_la_vez = cfg.paralelo().min(2);
                    techo = cfg.paralelo();
                    sin_limite = 0;
                    nube_ok = cfg.nube.is_some();
                    consola(format!("⇄ Sigo con el traductor de respaldo: {}", cfg.nombre()));
                    p.mensaje = format!("{e}. Sigo con {}…", cfg.nombre());
                    emitir(p.clone());
                    devolver(&mut cola, lote);
                    continue;
                }
                p.mensaje = if matches!(f, Fallo::Esperar(_)) {
                    "El proveedor sigue limitando las peticiones (¿cuota diaria agotada?). Pausé; lo traducido quedó guardado.".into()
                } else {
                    format!("Se detuvo: {e}. Lo ya traducido quedó guardado.")
                };
                break;
            }
        };

        let mut fallos_lote = 0;
        let mut nuevo_termino = false;
        let cuantas = lote.len();
        // v0.36: las buenas se guardan juntas al final del lote (una sola escritura).
        let mut buenas: Vec<(String, String)> = Vec::new();
        p.muestras.clear();
        // El traductor sin IA responde siempre lo mismo: repetir una línea solo congela el avance.
        // Solo vale la pena si hay una nube que la revise (modo híbrido).
        let sin_repetir = proveedor == "local" && !nube_ok;
        for (i, ((original, intentos), pr)) in lote.into_iter().zip(&protegidos).enumerate() {
            let intentos = if sin_repetir { 3 } else { intentos };
            let ok = respuesta
                .get(&(i + 1).to_string())
                .filter(|t| !t.trim().is_empty())
                .ok_or("faltó en la respuesta".to_string())
                .and_then(|t| pr.restaurar(t))
                .and_then(|t| match calidad::revisar(&calidad::acortar(&original), &t, origen, destino)
                    .filter(|_| calidad::revisar(&original, &t, origen, destino).is_some())
                {
                    // Si ya es el último intento, se guarda igual pero se avisa. Las repeticiones
                    // sin fin y lo que quedó sin traducir no se guardan nunca.
                    Some(m) if intentos >= 3 && m != calidad::SIGUE_IGUAL && !calidad::en_bucle(&original, &t) => {
                        consola(format!("⚠ Revisa esta línea ({m}): «{}»", corto(&t)));
                        Ok(t)
                    }
                    Some(m) => Err(m),
                    None => Ok(t),
                })
                .or_else(|e| match calidad::sonido(&original, destino) {
                    Some(s) if intentos >= 3 => Ok(s),
                    _ => Err(e),
                });
            match ok {
                Ok(t) => {
                    buenas.push((original.clone(), t.clone()));
                    if es_termino.contains(original.trim()) {
                        glos_auto.push((original.trim().to_string(), t.trim().to_string()));
                        nuevo_termino = true;
                    }
                    p.hechas += 1;
                    traducidas_ahora += 1;
                    if p.muestras.len() < 6 {
                        p.muestras.push((original, t));
                    }
                }
                Err(_) if intentos < 3 => {
                    fallos_lote += 1;
                    p.reintentos += 1;
                    cola.push_back((original, intentos + 1));
                }
                Err(_) => {
                    fallos_lote += 1;
                    p.fallidas += 1;
                }
            }
        }
        mem.guardar_muchos(origen, destino, &buenas, &proveedor)?;
        if nuevo_termino {
            glosario = armar(&glos_auto);
        }
        consola(if fallos_lote == 0 {
            format!(
                "✓ Lote {numero} listo en {:.1} s",
                t_lote.elapsed().as_secs_f64()
            )
        } else if sin_repetir {
            format!("✓ Lote {numero} en {:.1} s · {fallos_lote} frase(s) se quedan en el idioma original", t_lote.elapsed().as_secs_f64())
        } else {
            format!("✓ Lote {numero} en {:.1} s · {fallos_lote} frase(s) vuelven a intentarse (faltó texto o un código, o el revisor de calidad la marcó)", t_lote.elapsed().as_secs_f64())
        });
        // Lote adaptable: baja si hubo fallos, sube un poco tras 5 lotes perfectos.
        // El traductor sin IA no se confunde con lotes grandes: apunta a unos 2 s por lote.
        if proveedor == "local" {
            let ritmo = cuantas as f64 / t_lote.elapsed().as_secs_f64().max(0.05);
            lote_actual = ((ritmo * 2.0) as usize).clamp(48, 1500);
        } else if fallos_lote > 0 {
            lote_actual = (lote_actual / 2).max(1);
            buenos_seguidos = 0;
        } else {
            buenos_seguidos += 1;
            if buenos_seguidos >= 5 && lote_actual < cfg.lote.clamp(1, 150) * 2 {
                lote_actual += 2;
                buenos_seguidos = 0;
            }
        }
        let ahora = Instant::now();
        historial.push_back((ahora, traducidas_ahora));
        while historial.len() > 2 && ahora.duration_since(historial[0].0).as_secs() > 30 {
            historial.pop_front();
        }
        let (t0, n0) = if historial.len() > 1 {
            historial[0]
        } else {
            (inicio, 0)
        };
        let seg = ahora.duration_since(t0).as_secs_f64().max(0.1);
        p.frases_por_segundo = (traducidas_ahora - n0) as f64 / seg;
        let faltan = p.total.saturating_sub(p.hechas + p.fallidas);
        // El estimado solo se muestra cuando ya hay datos suficientes.
        p.segundos_restantes = (traducidas_ahora >= 20 && p.frases_por_segundo > 0.0)
            .then(|| (faltan as f64 / p.frases_por_segundo) as u64);
        p.mensaje = format!("Traduciendo… {} de {}", p.hechas + p.fallidas, p.total);
        emitir(p.clone());
    }
    p.terminado = true;
    p.muestras.clear();
    if p.mensaje.is_empty()
        || p.mensaje.starts_with("Traduciendo")
        || p.mensaje.starts_with("Límite")
    {
        p.mensaje = if p.fallidas > 0 {
            format!("Terminado. {} líneas no se pudieron traducir bien y se quedan en el idioma original.", p.fallidas)
        } else {
            if p.prueba { "¡Prueba lista! Pulsa «Aplicar al juego» y mira cómo queda.".into() } else { "¡Traducción terminada! Revisa y pulsa «Aplicar al juego».".into() }
        };
    }
    consola(p.mensaje.clone());
    emitir(p);
    Ok(())
}
