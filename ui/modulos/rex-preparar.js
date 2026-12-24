// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// «Preparar este juego»: REX mira el juego y propone todo junto (copia de la partida, trucos,
// rendimiento y traducción). Mirar no cambia nada; solo se hace lo que el jugador deja marcado y acepta.
// Otro módulo puede sumar su opción:
//   RexPreparar.sumar({ id, nombre, icono (path de un SVG de 24x24), orden, toca: true si escribe en el juego,
//     revisar: async (j, info) => ({ estado: "propone" | "listo" | "no", texto, ojo, marcado, ir, irTexto, ... }),
//     aplicar: async (j, r) => "qué quedó hecho" (o { sigue: true, texto } si continúa solo) });   // r = lo que devolvió revisar
//   info = { motor, soporte, antitrampas: [], graficos (juego_reescalado o null) }. Orden: copia 10, trucos 20, rendimiento 30, traducción 90.
(() => {
  "use strict";
  const tr = s => (window.RexIdioma?.t ? RexIdioma.t(s) : s);
  const num = n => n.toLocaleString("es");
  const OPC = [];
  const EST = new Map(); // id del juego → { fase: mirando | propuesta | aplicando | hecho, info, filas }
  let traduciendo = null; // lo que hay que poner en el juego cuando acabe la traducción

  /* ---------- opciones ---------- */
  function sumar(o) { OPC.push(o); OPC.sort((a, b) => (a.orden ?? 50) - (b.orden ?? 50)); }

  sumar({
    id: "copia", nombre: "Copia de tu partida", orden: 10, icono: "M5 3h11l3 3v15H5zM8 3v5h7V3M8 21v-7h8v7",
    async revisar(j) {
      const p = await invoke("partidas_ver", { carpeta: j.carpeta });
      if (!p.cuantas && !p.registro) return { estado: "no", texto: tr("No encontré partidas. Si guardas dentro del juego, vuelve a preparar y la copio.") };
      const que = [p.cuantas ? (p.cuantas === 1 ? tr("1 archivo") : `${num(p.cuantas)} ${tr("archivos")}`) + ` (${mb(p.bytes)})` : "", p.registro ? tr("lo guardado en el registro de Windows") : ""].filter(Boolean).join(" + ");
      return { estado: "propone", marcado: p.bytes < 300 * 1048576, texto: `${que}. ${tr("Si algo sale mal, vuelves a esta copia.")}` };
    },
    aplicar: j => invoke("partidas_copiar", { carpeta: j.carpeta }),
  });

  const tecla = () => window.RexEscritorio?.tecla("at.modMenu") || "Insert";
  sumar({
    id: "trucos", nombre: "Menú de trucos", orden: 20, toca: true, icono: "M6 9h12a4 4 0 0 1 4 4v1a3 3 0 0 1-5.5 1.7L15.5 14h-7l-1 1.7A3 3 0 0 1 2 14v-1a4 4 0 0 1 4-4zM7 11v2M6 12h2M16 12h.01",
    async revisar(j, info) {
      const e = await invoke("modmenu_estado", { carpeta: j.carpeta });
      if (!e.motor) return { estado: "no", texto: tr("Este motor no admite el menú dentro del juego. Mira qué puedes cambiar en su partida."), ir: "guardados", irTexto: "Abrir trucos" };
      if (e.instalado) return { estado: "listo", texto: tr("Ya está puesto: ábrelo dentro del juego con la tecla") + ` ${tecla()}.` };
      return { estado: "propone", marcado: !info.antitrampas.length, ojo: antitrampas(info), texto: tr("Dinero, vida, objetos y más. Es un archivo aparte que se quita con un botón. Tecla:") + ` ${tecla()}.` };
    },
    aplicar: async j => { await invoke("modmenu_instalar", { carpeta: j.carpeta }); return tr("Puesto. Dentro del juego pulsa") + ` ${tecla()}.`; },
  });

  const MODOS = { normal: "Normal", equilibrado: "Equilibrado", maximo: "Máximo", extremo: "Extremo" };
  sumar({
    id: "rendimiento", nombre: "Rendimiento", orden: 30, icono: "M13 2L4 14h7l-1 8 9-12h-7z",
    async revisar(j, info) {
      if (j.acelerador && j.acelerador !== "normal") return { estado: "listo", texto: `${tr("Ya usa el modo")} ${tr(MODOS[j.acelerador] || j.acelerador)}.` };
      const g = info.graficos;
      const pesado = /unreal|rage|cryengine|frostbite|redengine|decima|creation/i.test(info.motor) || !!g?.trae?.length || !!g?.api?.includes("DirectX 12");
      return { estado: "propone", marcado: true, modo: pesado ? "maximo" : "equilibrado",
        texto: pesado ? tr("Modo Máximo: parece un juego pesado. Prioridad alta, gráfica libre y plan de energía alto solo mientras juegas.")
          : tr("Modo Equilibrado: es un juego ligero. Prioridad alta y gráfica libre solo mientras juegas.") };
    },
    async aplicar(j, r) {
      const n = await invoke("biblioteca_editar", { id: j.id, acelerador: r.modo });
      JUEGOS = JUEGOS.map(x => (x.id === j.id ? n : x));
      if (abierto === j.id) window.abrirDetalle(j.id);
      return `${tr("Modo")} ${tr(MODOS[r.modo])}. ${tr("Al cerrar el juego todo vuelve a como estaba.")}`;
    },
  });

  // El traductor que ya tiene elegido el jugador; si no está listo, «Sin IA», que es gratis y no necesita nada.
  function traductor() {
    const nombre = p => $(`#proveedores [data-p="${p}"]`)?.textContent.trim() || p;
    const hibrido = prov === "ollama" && $("#trNube").value;
    const sinClave = [prov, hibrido].find(p => p && PROV[p]?.clave && !CLAVES[p]);
    if (sinClave) return { usa: "local", falta: `${tr("Falta la clave de")} ${nombre(sinClave)}` };
    if (prov === "ollama" && !OLLAMA_MODELOS.length) return { usa: "local", falta: tr("Ollama no está listo") };
    return { usa: prov, nombre: nombre(prov) };
  }
  sumar({
    id: "traduccion", nombre: "Traducción", orden: 90, toca: true, icono: "M4 5h9M8 3v2m3 0c-1 5-4 8-7 9m2-5c1 2 3 4 6 5M13 20l4-9 4 9m-7-2h6",
    // Si el jugador cambia el traductor o los idiomas y vuelve, la propuesta se rehace.
    firma: () => JSON.stringify([traductor(), idiomas()]),
    async revisar(j, info) {
      const irT = { ir: "traducir", irTexto: "Abrir" };
      if (trCorriendo) return { estado: "no", texto: trCarpeta === j.carpeta ? tr("Ya se está traduciendo.") : tr("REX está traduciendo otro juego. Cuando termine, vuelve a preparar este."), ...irT };
      if (PERDIDAS[j.carpeta]) return { estado: "propone", marcado: true, reponer: true, texto: tr("Una actualización del juego quitó la traducción. La vuelvo a poner gratis desde la memoria.") };
      if (info.soporte === false) return { estado: "no", texto: `${tr("REX todavía no traduce este motor:")} ${info.motor}.` };
      const a = await invoke("traduccion_analizar", { carpeta: j.carpeta, ...idiomas(), instalar: false });
      const t = traductor(), destino = $("#trDestino").value;
      const oficial = !!j.ficha?.espanol && destino.startsWith("es");
      const con = t.falta ? `${t.falta}: ${tr("uso «Sin IA», gratis en tu PC (la primera vez baja 30 a 60 MB).")}` : `${tr("Traductor:")} ${t.nombre}.`;
      const r = { estado: "propone", marcado: !oficial, usa: t.usa, idiomas: idiomas(), ...irT, irTexto: "Cambiar traductor" };
      const ojo = [oficial ? tr("La tienda dice que ya viene en español: mira primero sus opciones.") : ""];
      if (a.unity) return { ...r, vivo: true, marcado: r.marcado && !a.unity.antitrampas.length, ojo: [...ojo, antitrampas({ antitrampas: a.unity.antitrampas })].filter(Boolean).join(" "), instalar: true,
        texto: `${tr("Pone BepInEx y XUnity en el juego y traduce en vivo mientras juegas con REX abierto. «Deshacer» los quita.")} ${con}` };
      if (a.permiso) return { ...r, ojo: ojo.join(""), instalar: true, texto: `${a.permiso.texto} ${con}` };
      if (a.motor === "Unity") return { estado: "listo", texto: tr("El traductor en vivo ya está puesto: funciona con REX abierto."), ...irT };
      if (!a.unicas) return { estado: "no", texto: tr("No encontré textos para traducir."), ...irT };
      if (a.respaldo && a.ya_traducidas >= a.unicas) return { estado: "listo", texto: tr("Ya está traducido."), ...irT };
      const faltan = a.unicas - a.ya_traducidas;
      return { ...r, ojo: ojo.join(""), texto: `${faltan ? `${num(faltan)} ${tr("textos por traducir")}` : tr("Todos los textos ya están en la memoria")} (${$("#trOrigen").value} → ${destino}). ${faltan ? con + " " : ""}${tr("Al terminar REX la pone en el juego, con copia del original.")}` };
    },
    async aplicar(j, r) {
      if (r.reponer) { const m = await invoke("traduccion_reaplicar", { carpeta: j.carpeta }); delete PERDIDAS[j.carpeta]; pintarBiblioteca(); if (abierto === j.id) window.abrirDetalle(j.id); return m; }
      if (trCorriendo) throw tr("REX empezó otra traducción. Cuando termine, vuelve a preparar este juego.");
      if (r.instalar) {
        const a = await invoke("traduccion_analizar", { carpeta: j.carpeta, ...r.idiomas, instalar: true });
        if (r.vivo && !a.unicas) return tr("Puesto. Abre el juego con REX abierto y los textos se traducen solos.");
        if (a.permiso || !a.unicas) return tr("Listo. Abre el juego, avanza un rato y vuelve a preparar para traducir lo que salga.");
      }
      const antes = prov, idi = idiomas();
      if (r.usa !== prov) elegirProv(r.usa);
      $("#trOrigen").value = r.idiomas.origen; $("#trDestino").value = r.idiomas.destino;
      const resp = $("#trRespaldo"); if (resp.value && PROV[resp.value].clave && !CLAVES[resp.value]) resp.value = ""; // respaldo sin clave: se sigue sin él
      trCarpeta = j.carpeta; TR_PREF.ultimo = j.carpeta; llenarJuegosTr();
      traduciendo = { id: j.id, carpeta: j.carpeta, idiomas: r.idiomas };
      try { await iniciarTraduccion(); }
      finally {
        $("#trOrigen").value = idi.origen; $("#trDestino").value = idi.destino;
        if (antes !== prov) elegirProv(antes); else { llenarRespaldo(); guardarTrPref(); } // el traductor que eligió el jugador no cambia
      }
      if (!trCorriendo && traduciendo) { traduciendo = null; throw tr("No pudo empezar. Ábrela en la pestaña Traducir."); }
      return { sigue: true, texto: tr("Puedes seguir usando REX; al terminar la pongo en el juego.") };
    },
  });
  const antitrampas = info => (info.antitrampas.length ? `${tr("Trae antitrampas")} (${info.antitrampas.join(", ")}): ${tr("en línea te pueden banear. Úsalo solo sin conexión.")}` : "");

  // Terminó de traducir lo que el jugador aceptó: se pone en el juego (si se canceló o falló, no).
  async function alTerminar(p) {
    const t = traduciendo; traduciendo = null; if (!t) return;
    const f = EST.get(t.id)?.filas.find(x => x.o.id === "traduccion"), fin = (r, m) => { if (f) { f.hecho = r; f.mensaje = m; } repintar(t.id); };
    if (!p.total || !p.hechas || p.hechas + p.fallidas < p.total) return fin("mal", `${p.mensaje || tr("Se detuvo.")} ${tr("Lo traducido quedó guardado: sigue desde Traducir.")}`);
    if (!await RexDialogo.juegoCerrado(t.carpeta)) return fin("mal", tr("Traducido, pero sin poner en el juego. Ciérralo y pulsa «Aplicar» en Traducir."));
    try { const m = await invoke("traduccion_aplicar", { carpeta: t.carpeta, ...t.idiomas }); aviso(m); fin("bien", m); if (trCarpeta === t.carpeta) analizarTraduccion(); window.REX_EVENTO?.("traduccion-aplicada", { carpeta: t.carpeta }); }
    catch (e) { aviso(String(e), "var(--bad)"); fin("mal", String(e)); }
  }
  if (TAURI) TAURI.event.listen("traduccion-progreso", e => { if (e.payload.terminado) alTerminar(e.payload); });

  /* ---------- mirar, proponer y aplicar ---------- */
  async function mirar(j) {
    const s = { fase: "mirando", info: null, filas: OPC.map(o => ({ o, r: null })) };
    EST.set(j.id, s); repintar(j.id);
    const [d, g] = await Promise.all([invoke("detectar_motor", { carpeta: j.carpeta }).catch(() => null), j.exe ? invoke("juego_reescalado", { exe: j.exe }).catch(() => null) : null]);
    const m = d?.resultados?.[0];
    s.info = { motor: m?.motor || j.motor || "", soporte: m?.soporte, antitrampas: d?.antitrampas || [], graficos: g };
    await Promise.all(s.filas.map(f => revisarFila(j, s, f)));
    s.fase = "propuesta"; repintar(j.id);
  }
  async function revisarFila(j, s, f) {
    f.firma = f.o.firma?.();
    try { f.r = await f.o.revisar(j, s.info); } catch (e) { f.r = { estado: "no", texto: String(e?.message || e) }; }
    f.si = f.r.estado === "propone" && f.r.marcado !== false;
    repintar(j.id);
  }
  async function aplicar(j, s) {
    const van = s.filas.filter(f => f.si); if (!van.length || s.fase !== "propuesta") return;
    s.fase = "aplicando"; repintar(j.id);
    if (van.some(f => f.o.toca) && !await RexDialogo.juegoCerrado(j.carpeta)) { s.fase = "propuesta"; return repintar(j.id); }
    for (const f of van) {
      f.hecho = "va"; repintar(j.id);
      try {
        const m = await f.o.aplicar(JUEGOS.find(x => x.id === j.id) || j, f.r);
        if (f.hecho === "va") { f.mensaje = m?.texto ?? m; f.hecho = m?.sigue ? "sigue" : "bien"; }
      } catch (e) { f.mensaje = String(e?.message || e); f.hecho = "mal"; }
      // Sin copia de la partida no se toca nada más: era la red de seguridad.
      if (f.o.id === "copia" && f.hecho === "mal") { van.filter(x => !x.hecho).forEach(x => { x.hecho = "mal"; x.mensaje = tr("No lo hice porque la copia de tu partida falló."); }); break; }
    }
    s.fase = "hecho"; repintar(j.id);
  }

  /* ---------- tarjeta ---------- */
  const caja = $("#prepCaja");
  const repintar = id => { if (abierto === id) { const j = JUEGOS.find(x => x.id === id); if (j) pintar(j); } };
  const ETI = { listo: ["e-ok", "Listo"], bien: ["e-ok", "✓ Hecho"], mal: ["e-warn", "No se hizo"], va: ["", "Haciendo…"], sigue: ["", "En marcha"], sin: ["", "Sin cambios"] };
  const etiqueta = k => `<strong class="etiqueta ${ETI[k][0]}">${esc(tr(ETI[k][1]))}</strong>`;
  function fila(f, s) {
    const r = f.r, i = s.filas.indexOf(f);
    let lado = "", texto = f.mensaje || r?.texto || tr("Mirando…");
    if (f.hecho) lado = etiqueta(f.hecho);
    else if (r?.estado === "listo") lado = etiqueta("listo");
    else if (r?.estado === "propone" && s.fase === "hecho") lado = etiqueta("sin");
    else if (r?.estado === "propone") lado = `<button class="switch ${f.si ? "on" : ""}" role="switch" aria-checked="${!!f.si}" aria-label="${esc(tr(f.o.nombre))}" data-si="${i}" ${s.fase === "aplicando" ? "disabled" : ""}></button>`;
    const enlace = r?.ir && !f.hecho && s.fase !== "aplicando" ? ` <button class="prep-ir" data-ir="${r.ir}">${esc(tr(r.irTexto || "Abrir"))}</button>` : "";
    return `<div class="cj-fila ${r?.estado === "no" ? "prep-no" : ""}"><span><svg viewBox="0 0 24 24" aria-hidden="true"><path d="${f.o.icono}"/></svg></span>
      <div><b>${esc(tr(f.o.nombre))}</b><small>${esc(texto)}${enlace}</small>${r?.ojo && !f.hecho ? `<small class="prep-ojo">⚠ ${esc(r.ojo)}</small>` : ""}</div>${lado}</div>`;
  }
  function pintar(j) {
    const s = EST.get(j.id), foco = caja.contains(document.activeElement) ? document.activeElement.dataset : null;
    if (s?.fase === "propuesta") for (const f of s.filas) if (f.o.firma && f.firma !== f.o.firma()) { f.r = null; f.si = false; revisarFila(j, s, f); }
    const clave = foco && (foco.si != null ? `[data-si="${foco.si}"]` : foco.b ? `[data-b="${foco.b}"]` : null);
    if (!s) {
      caja.innerHTML = `<div class="prep-cab"><div><h2>${esc(tr("Preparar este juego"))}</h2><p class="ayuda">${esc(tr("REX lo mira y te propone copia de tu partida, trucos, rendimiento y traducción. No cambia nada hasta que aceptes."))}</p></div>
        <button class="boton sec" data-b="mirar">${esc(tr("Preparar este juego"))}</button></div>`;
    } else {
      const n = s.filas.filter(f => f.si).length, propone = s.filas.some(f => f.r?.estado === "propone");
      const mal = s.filas.some(f => f.hecho === "mal"), sigue = s.filas.some(f => f.hecho === "sigue");
      const [titulo, sub] = {
        mirando: ["Mirando el juego…", s.info?.motor || "Solo leo sus archivos, no cambio nada."],
        propuesta: propone ? ["Esto te propongo", "Quita lo que no quieras y acepta."] : ["No hay nada que cambiar", "Este juego ya está como puede estar."],
        aplicando: ["Preparando el juego…", "No lo abras todavía."],
        hecho: mal ? ["Quedó a medias", "Abajo ves qué faltó y por qué."] : sigue ? ["Casi listo", "Ya puedes usar REX; la traducción sigue sola."] : ["El juego está listo", "Todo se puede deshacer desde Actividad; el modo se cambia en Rendimiento."],
      }[s.fase];
      const motor = s.fase === "propuesta" && s.info.motor ? `${s.info.motor}. ` : "";
      const bot = s.fase === "propuesta" ? (propone ? `<button class="boton" data-b="aplicar" ${n ? "" : "disabled"}>${esc(tr("Aceptar y preparar"))}${n ? ` (${n})` : ""}</button>` : "") + `<button class="boton sec" data-b="cerrar">${esc(tr(propone ? "Ahora no" : "Cerrar"))}</button>`
        : s.fase === "hecho" ? `${sigue ? "" : `<button class="boton" data-b="jugar">▶ ${esc(tr("Jugar"))}</button>`}<button class="boton sec" data-b="cambios">${esc(tr("Ver lo que cambió"))}</button><button class="boton sec" data-b="cerrar">${esc(tr("Cerrar"))}</button>` : "";
      caja.innerHTML = `<h2>${esc(tr(titulo))}</h2><p class="ayuda">${esc(motor + tr(sub))}</p>${s.filas.map(f => fila(f, s)).join("")}${bot ? `<div class="botones">${bot}</div>` : ""}`;
    }
    const b = (k, fn) => { const x = caja.querySelector(`[data-b="${k}"]`); if (x) x.onclick = fn; };
    b("mirar", () => (TAURI ? mirar(j) : aviso("Modo demostración: abre REX con «npm run dev».", "var(--warn)")));
    b("aplicar", () => aplicar(j, s));
    b("cerrar", () => { EST.delete(j.id); pintar(j); caja.querySelector("[data-b]")?.focus(); });
    b("jugar", () => jugar(j.id));
    b("cambios", () => window.RexHistorial?.op && RexHistorial.abrir({ ...RexHistorial.op, carpeta: j.carpeta }));
    caja.querySelectorAll("[data-si]").forEach(x => (x.onclick = () => { const f = s.filas[x.dataset.si]; f.si = !f.si; pintar(j); }));
    caja.querySelectorAll("[data-ir]").forEach(x => (x.onclick = () => RexLateral.abrirPestana(x.dataset.ir)));
    if (clave) caja.querySelector(clave)?.focus();
  }
  window.RexPreparar = { sumar, pintar, aplica: carpeta => traduciendo?.carpeta === carpeta };
})();
