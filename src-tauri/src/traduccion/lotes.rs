//! Bucle de traducción por lotes, compartido por REX para PC y REX del celular
//! (android/rex-movil lo usa con #[path]). Usa la memoria, glosario, contexto,
//! revisor de calidad, modo híbrido y traductores de respaldo. · CAZU
//! Cada mod.rs que lo use debe tener: Control (con `prueba`), Progreso, consola, corto,
//! cliente_para, dormir y hasta_cancelar.

use super::memoria::Memoria;
use super::proveedores::{self, Config, Fallo};
use super::{calidad, cliente_para, consola, corto, dormir, hasta_cancelar, pistas, proteccion, Control, Progreso};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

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
    let mut cola: std::collections::VecDeque<(String, u32)> =
        pendientes.into_iter().map(|t| (t, 0)).collect();
    let mut lote_actual = cfg.lote.clamp(1, 150);
    let mut buenos_seguidos = 0;
    let mut leves: u32 = 0;
    // Modo híbrido: lo dudoso (ya falló una vez el revisor) va al proveedor de la nube.
    let mut nube_ok = cfg.nube.is_some();
    if let Some(n) = &cfg.nube {
        consola(format!("Modo híbrido: lo dudoso se revisa con {}", n.nombre()));
    }

    while !cola.is_empty() {
        if control.cancelar.load(Ordering::SeqCst) {
            p.mensaje = "Cancelado. Lo traducido ya quedó guardado en la memoria.".into(); p.cancelado = true;
            break;
        }
        while control.pausa.load(Ordering::SeqCst) && !control.cancelar.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(300)).await;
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
            lote.iter().map(|(t, _)| proteccion::proteger(t)).collect();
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
        let t_lote = Instant::now();
        consola(format!(
            "→ Lote {n_lote}: {} frase(s). «{}»",
            lote.len(),
            corto(&lote[0].0)
        ));
        let mut espera = 2;
        let respuesta = loop {
            let r = tokio::select! {
                r = proveedores::traducir_con(&cliente, usar, origen, destino, &pedido, &extra) => r,
                _ = hasta_cancelar(control) => Err(Fallo::Grave("cancelado".into())),
            };
            match r {
                // Más de 2 minutos de espera = cuota del día agotada: no tiene sentido esperar horas.
                Err(Fallo::Esperar(s)) if espera <= 16 && s <= 120 => {
                    let seg = if s > 0 { s.min(60) } else { espera };
                    p.mensaje = format!("Límite de peticiones: espero {seg} s…");
                    consola(format!("⏳ El proveedor pide esperar: {seg} s"));
                    p.muestras.clear();
                    emitir(p.clone());
                    if dormir(control, seg).await {
                        break Err(Fallo::Grave("cancelado".into()));
                    }
                    espera *= 2;
                }
                otro => break otro,
            }
        };
        if control.cancelar.load(Ordering::SeqCst) {
            p.mensaje = "Cancelado. Lo traducido ya quedó guardado en la memoria.".into(); p.cancelado = true;
            for (t, _) in lote {
                cola.push_front((t, 0));
            }
            break;
        }
        let respuesta = match respuesta {
            Ok(r) => {
                leves = 0;
                r
            }
            Err(Fallo::Esperar(_)) if a_nube => {
                consola(format!("⚠ La nube sigue limitando las peticiones; sigo solo con {}", cfg.nombre()));
                nube_ok = false;
                for x in lote {
                    cola.push_back(x);
                }
                continue;
            }
            Err(Fallo::Grave(e)) if a_nube => {
                // La nube falló (clave, cuota…): se sigue solo con el traductor principal.
                consola(format!("⚠ La nube falló ({e}); sigo solo con {}", cfg.nombre()));
                nube_ok = false;
                for x in lote {
                    cola.push_back(x);
                }
                continue;
            }
            Err(Fallo::Leve(e)) if leves < 5 || n_cfg + 1 >= cfgs.len() => {
                // Fallo pasajero: esperar 1, 2, 4… s antes de seguir.
                leves += 1;
                p.mensaje = format!("Traduciendo… (reintento: {e})");
                consola(format!(
                    "↻ Fallo pasajero ({e}); reintento en {} s",
                    1 << (leves - 1).min(4)
                ));
                if dormir(control, 1 << (leves - 1).min(4)).await {
                    continue;
                }
                BTreeMap::new()
            }
            // Error grave, cuota agotada o muchos fallos seguidos con respaldo disponible.
            Err(f) => {
                let e = match &f {
                    Fallo::Grave(e) | Fallo::Leve(e) => e.clone(),
                    Fallo::Esperar(_) => "sigue limitando las peticiones (¿cuota diaria agotada?)".into(),
                };
                consola(format!("✗ Error de {}: {e}", cfg.nombre()));
                // Respaldo (v0.36): seguir con el siguiente traductor, sin perder el lote.
                if n_cfg + 1 < cfgs.len() {
                    n_cfg += 1;
                    cfg = &cfgs[n_cfg];
                    cliente = cliente_para(cfg)?;
                    lote_actual = cfg.lote.clamp(1, 150);
                    leves = 0;
                    consola(format!("⇄ Sigo con el traductor de respaldo: {}", cfg.nombre()));
                    p.mensaje = format!("{e}. Sigo con {}…", cfg.nombre());
                    emitir(p.clone());
                    for x in lote.into_iter().rev() {
                        cola.push_front(x);
                    }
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
        // v0.36: las buenas se guardan juntas al final del lote (una sola escritura).
        let mut buenas: Vec<(String, String)> = Vec::new();
        p.muestras.clear();
        for (i, ((original, intentos), pr)) in lote.into_iter().zip(&protegidos).enumerate() {
            let ok = respuesta
                .get(&(i + 1).to_string())
                .filter(|t| !t.trim().is_empty())
                .ok_or("faltó en la respuesta".to_string())
                .and_then(|t| proteccion::restaurar(t, &pr.codigos))
                .and_then(|t| match calidad::revisar(&original, &t, origen, destino) {
                    // Si ya es el último intento, se guarda igual pero se avisa.
                    Some(m) if intentos >= 3 => {
                        consola(format!("⚠ Revisa esta línea ({m}): «{}»", corto(&t)));
                        Ok(t)
                    }
                    Some(m) => Err(m),
                    None => Ok(t),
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
        mem.guardar_muchos(origen, destino, &buenas, &usar.nombre())?;
        if nuevo_termino {
            glosario = armar(&glos_auto);
        }
        consola(if fallos_lote == 0 {
            format!(
                "✓ Lote {n_lote} listo en {:.1} s",
                t_lote.elapsed().as_secs_f64()
            )
        } else {
            format!("✓ Lote {n_lote} en {:.1} s · {fallos_lote} frase(s) vuelven a intentarse (faltó texto o un código, o el revisor de calidad la marcó)", t_lote.elapsed().as_secs_f64())
        });
        // Lote adaptable: baja si hubo fallos, sube un poco tras 5 lotes perfectos.
        if fallos_lote > 0 {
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
        if fallos_lote == 0 {
            p.mensaje = format!("Traduciendo… {} de {}", p.hechas, p.total);
        }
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
