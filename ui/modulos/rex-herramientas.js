// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Herramientas (v0.40). En la página de cada juego, pestaña «Herramientas»: ¿por qué no abre?, partidas con
// nombre, medidor antes y después, cronómetro, modo japonés y mover de disco. En «Mi PC»: límite de tiempo,
// espacio por juego y probador de mando. Lo pesado está en src-tauri/src/herramientas/ y monitor.rs.
/* global jugando */
(function (root) {
  "use strict";
  const T = root.__TAURI__, S = root.RexSala, { $, $$, esc, tr, inv, juegos, juego, cara, chips, horas, dia, lengua } = S.u;
  const mal = e => root.aviso(String(e), "var(--bad)");
  const oir = (n, f) => T?.event?.listen(n, e => f(e.payload));
  const peso = b => b >= 1 << 30 ? `${(b / (1 << 30)).toLocaleString(lengua(), { maximumFractionDigits: 1 })} GB` : `${Math.round(b / 1048576)} MB`;
  const guardado = (k, d) => { try { return JSON.parse(localStorage.getItem(k)) ?? d; } catch (e) { return d; } };
  const guardar = (k, v) => { try { localStorage.setItem(k, JSON.stringify(v)); } catch (e) { mal("No se pudo guardar: el espacio de REX está lleno."); } };
  const IC = {
    doctor: "M12 3l8 4v5c0 5-3.5 8-8 9-4.5-1-8-4-8-9V7zM12 8v5M12 16v.5", ranura: "M5 3h11l3 3v15H5zM9 13l2 2 4-4", medidor: "M4 18a8 8 0 1 1 16 0M12 18l4-6",
    crono: "M12 7a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM12 11v4M10 3h4", japon: "M4 5h16M6 5v14M18 5v14M6 10h12", mover: "M4 7h10M10 3l4 4-4 4M20 17H10M14 13l-4 4 4 4",
    limite: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2", espacio: "M4 6h16v5H4zM4 13h16v5H4zM8 8.5h.01M8 15.5h.01", mando: "M7 8h10a5 5 0 0 1 4.6 7l-.6 1.6a2 2 0 0 1-3.4.6L16 15H8l-1.6 2.2a2 2 0 0 1-3.4-.6L2.4 15A5 5 0 0 1 7 8zM8 10.5v3M6.5 12h3",
  };
  const tarjeta = (id, nombre, texto) => `<section class="tarjeta rh" id="rh-${id}"><header><span class="rs-ic"><svg viewBox="0 0 24 24"><path d="${IC[id]}"/></svg></span><div><h2>${nombre}</h2><p class="ayuda">${texto}</p></div></header><div class="rh-c"></div></section>`;

  /* ================= en cada juego ================= */
  let actual = null; // id del juego pintado
  let alMover = null; // se pidió «Mover» desde Espacio: al pintar ese juego, bajar hasta ahí
  function pintar(j) {
    const p = $("#pag-herramientas"); if (!j || !p) return;
    actual = j.id;
    p.innerHTML = tarjeta("doctor", "¿Por qué no abre?", "Revisa lo que el juego necesita y te dice qué falta. No cambia nada.")
      + tarjeta("ranura", "Partidas con nombre", "Guarda cómo vas con un nombre, por ejemplo «antes del jefe», y vuelve ahí cuando quieras.")
      + tarjeta("medidor", "Medidor antes y después", "Mide el juego un minuto en dos modos y te dice con cuál va mejor.")
      + tarjeta("crono", "Cronómetro por tramos", "Para jugar contra el reloj. Se ve encima del juego y guarda tu mejor marca.")
      + tarjeta("japon", "Modo japonés", "Para juegos japoneses viejos que salen con letras raras o no abren. No cambia tu Windows.")
      + tarjeta("mover", "Mover a otro disco", "REX copia el juego, comprueba cada archivo y deja un enlace, así no se pierde nada de lo configurado.");
    doctor(j); ranuras(j); medidor(j); crono(j); japones(j); mover(j);
    (root.RexSala.extras || []).forEach(f => f(p, j));
    if (alMover === j.id) setTimeout(() => $("#rh-mover")?.scrollIntoView({ block: "center" }), 350);
    alMover = null;
  }
  const donde = (id, j) => actual === j.id ? $(`#rh-${id} .rh-c`) : null; // si ya se cambió de juego, no pintar encima

  /* ---------- ¿por qué no abre? ---------- */
  function doctor(j) {
    const c = donde("doctor", j); c.innerHTML = `<div class="botones"><button class="boton" data-r>Revisar</button></div><div class="rh-lista" aria-live="polite"></div>`;
    $("[data-r]", c).onclick = async e => {
      const b = e.target, l = $(".rh-lista", c); b.disabled = true; l.innerHTML = "<p>Revisando…</p>";
      try {
        const v = await inv("diagnostico_juego", { carpeta: j.carpeta, exe: j.exe, motor: j.motor });
        l.innerHTML = v.map((x, i) => `<div class="rh-dx ${x.nivel}"><span>${{ mal: "✕", ojo: "!", bien: "✓" }[x.nivel]}</span><div><b>${esc(x.titulo)}</b><p>${esc(x.texto)}</p></div>${x.boton ? `<button class="boton sec mini2" data-i="${i}">${esc(x.boton[0])}</button>` : ""}</div>`).join("");
        $$("[data-i]", l).forEach(q => (q.onclick = async () => { try { const r = await inv("diagnostico_boton", { que: v[+q.dataset.i].boton[1], exe: j.exe }); if (r) { root.aviso(r, "var(--ok)"); q.remove(); } } catch (x) { mal(x); } }));
      } catch (x) { l.innerHTML = `<p>${esc(x)}</p>`; }
      b.disabled = false; b.textContent = "Revisar otra vez";
    };
  }

  /* ---------- partidas con nombre ---------- */
  async function ranuras(j) {
    let l = [], error = "";
    try { l = await inv("ranuras_ver", { carpeta: j.carpeta }); } catch (e) { error = String(e); }
    const c = donde("ranura", j); if (!c) return;
    const fila = f => `<div class="rh-fila" data-id="${f.id}"><div><b data-no-traducir>${esc(f.nombre)}</b><small data-no-traducir>${esc(new Date(f.id).toLocaleString(lengua(), { dateStyle: "medium", timeStyle: "short" }))} · ${f.bytes ? peso(Math.max(f.bytes, 1048576)).replace(/^1 MB$/, f.bytes < 1048576 ? "< 1 MB" : "1 MB") : ""}</small></div><button class="boton sec mini2" data-a="volver">Volver aquí</button><button class="boton sec mini2" data-a="borrar" aria-label="Borrar">✕</button></div>`;
    const mias = l.filter(f => !f.sola), solas = l.filter(f => f.sola);
    c.innerHTML = `<form class="rh-form"><input class="entrada" maxlength="80" placeholder="Nombre de esta partida" aria-label="Nombre de esta partida"><button class="boton">Guardar cómo voy</button></form>${error ? `<p class="ayuda">${esc(error)}</p>` : ""}
      <div class="rh-lista">${mias.map(fila).join("")}</div>${solas.length ? `<details class="avanz"><summary>Las que guardó REX antes de volver a otra</summary>${solas.map(fila).join("")}</details>` : ""}`;
    $("form", c).onsubmit = async e => {
      e.preventDefault(); const n = $("input", c).value.trim() || new Date().toLocaleString(lengua(), { dateStyle: "medium", timeStyle: "short" });
      try { await inv("ranuras_guardar", { carpeta: j.carpeta, nombre: n }); root.aviso("Partida guardada.", "var(--ok)"); ranuras(j); } catch (x) { mal(x); }
    };
    c.onclick = async e => {
      const b = e.target.closest("[data-a]"); if (!b) return;
      const f = l.find(x => String(x.id) === b.closest("[data-id]").dataset.id), v = b.dataset.a === "volver";
      if (!await root.RexDialogo.preguntar(v ? { titulo: `¿Volver a «${f.nombre}»?`, texto: "REX guarda primero cómo vas ahora, por si quieres regresar.", si: "Volver", no: "Cancelar" } : { titulo: `¿Borrar «${f.nombre}»?`, texto: "Se borra solo esta copia. Tu partida del juego sigue igual.", si: "Borrar", no: "Cancelar", peligro: true })) return;
      try { const r = await inv(v ? "ranuras_volver" : "ranuras_borrar", { carpeta: j.carpeta, id: f.id }); if (r) root.aviso(r, "var(--ok)"); ranuras(j); } catch (x) { mal(x); }
    };
  }

  /* ---------- medidor ---------- */
  const MODOS = [["normal", "Normal"], ["equilibrado", "Equilibrado"], ["maximo", "Máximo"], ["extremo", "Extremo"]];
  const claveM = id => "rex.medidor." + id;
  let midiendo = null; // { id, modo, antes } mientras se mide
  async function medidor(j) {
    const c = donde("medidor", j), m = guardado(claveM(j.id), {});
    c.innerHTML = `<div class="rh-dos">${["a", "b"].map((k, i) => { const r = m[k]; return `<div class="rh-med"><label>${i ? "Después" : "Antes"} <select class="entrada" data-modo="${k}">${MODOS.map(([v, n]) => `<option value="${v}" ${v === (r?.modo || (i ? "maximo" : "normal")) ? "selected" : ""}>${n}</option>`).join("")}</select></label>${r ? datos(r) : "<p class=\"ayuda\">Sin medir</p>"}<button class="boton ${r ? "sec" : ""}" data-medir="${k}">${r ? "Medir otra vez" : "Medir"}</button></div>`; }).join("")}</div>
      <div class="rh-veredicto" aria-live="polite">${m.a && m.b ? veredicto(m.a, m.b) : ""}</div><p class="ayuda" data-fps></p><p class="ayuda">REX abre el juego en ese modo, te da 45 segundos para llegar a una partida y mide 60. Mide las dos veces en el mismo lugar del juego.</p>`;
    $$("[data-medir]", c).forEach(b => (b.onclick = () => medir(j, b.dataset.medir, $(`[data-modo="${b.dataset.medir}"]`, c).value)));
    if (!T) return;
    try {
      const f = await inv("monitor_fps_estado"), p = donde("medidor", j)?.querySelector("[data-fps]"); if (!p) return;
      if (!f.listo) p.innerHTML = `Para medir los FPS hace falta PresentMon, de Intel. <button class="boton sec mini2" data-pm>Bajarlo</button>`;
      else if (f.estado === "sin_permiso") p.innerHTML = `Windows no deja medir los FPS sin un permiso. Se da una vez y hay que cerrar sesión después. <button class="boton sec mini2" data-per>Dar permiso</button>`;
      const pon = (s, cmd, listo) => { const b = $(s, p); if (b) b.onclick = async () => { b.disabled = true; try { await inv(cmd); root.aviso(listo, "var(--ok)"); medidor(j); } catch (e) { b.disabled = false; mal(e); } }; };
      pon("[data-pm]", "monitor_fps_preparar", "PresentMon listo."); pon("[data-per]", "monitor_fps_permiso", "Permiso dado. Cierra tu sesión de Windows y vuelve a entrar.");
    } catch (e) { /* sin FPS también sirve: mide uso y temperatura */ }
  }
  const datos = r => `<dl>${[["FPS", r.fps ? Math.round(r.fps) : "Sin permiso"], ["FPS en lo más lento", r.fps ? Math.round(r.bajo1) : "—"], ["Tirones", r.fps ? r.tirones : "—"], ["Temperatura", r.temp ? `${Math.round(r.temp)} °C` : "—"], ["Procesador", `${Math.round(r.cpu)} %`], ["Gráfica", `${Math.round(r.gpu)} %`]].map(([n, v]) => `<div><dt>${n}</dt><dd>${v}</dd></div>`).join("")}</dl>${r.completa ? "" : "<p class=\"ayuda\">El juego se cerró antes de terminar: estos datos son de menos tiempo.</p>"}`;
  function veredicto(a, b) {
    const N = m => (MODOS.find(x => x[0] === m) || [0, m])[1], grados = a.temp && b.temp ? Math.round(b.temp - a.temp) : 0;
    const calor = Math.abs(grados) >= 3 ? ` y ${Math.abs(grados)} °C ${grados > 0 ? "más caliente" : "más fresco"}` : "";
    if (!a.fps || !b.fps) return calor ? `<b>${N(b.modo)} va ${calor.slice(3)}.</b> Sin los FPS no puedo decir cuál va más fluido.` : "Sin los FPS no puedo decir cuál va más fluido.";
    const p = Math.round((b.fps / a.fps - 1) * 100), t = a.tirones - b.tirones;
    if (Math.abs(p) < 5 && Math.abs(t) < 3) return `<b>Van casi igual${calor ? `, pero ${N(b.modo)} va ${calor.slice(3)}` : ""}.</b> Quédate con el modo más suave de los dos.`;
    const mejor = p >= 5 || (Math.abs(p) < 5 && t > 0) ? b : a;
    return `<b>Va mejor en ${N(mejor.modo)}.</b> ${N(b.modo)} da ${p >= 0 ? `${p} % más` : `${-p} % menos`} de FPS${t ? `, ${Math.abs(t)} tirones ${t > 0 ? "menos" : "más"}` : ""}${calor}.`;
  }
  async function medir(j, k, modo) {
    if (midiendo) return root.aviso("Ya hay una medición en marcha.", "var(--warn)");
    if (jugando.size) return root.aviso("Cierra el juego primero: REX lo abre en el modo que elegiste.", "var(--warn)");
    midiendo = { id: j.id, k, modo, antes: j.acelerador };
    try {
      if (j.acelerador !== modo) Object.assign(j, await inv("biblioteca_editar", { id: j.id, acelerador: modo }));
      await inv("medidor_empezar", { etiqueta: `${j.id}|${k}`, espera: 45, segundos: 60 });
      await root.jugar(j.id);
      if (!jugando.has(j.id)) { await inv("medidor_cancelar"); await soltarModo(); }
    } catch (e) { mal(e); await soltarModo(); }
  }
  async function soltarModo() { // el juego vuelve al modo que tenía
    const m = midiendo; midiendo = null; if (!m) return;
    const j = juego(m.id); if (j && j.acelerador !== m.antes) try { Object.assign(j, await inv("biblioteca_editar", { id: j.id, acelerador: m.antes })); } catch (e) { mal(e); }
  }
  function medicionLista(r) {
    const [id, k] = (r?.etiqueta || "").split("|"); if (!k) return;
    const m = guardado(claveM(id), {});
    if (r.segundos >= 10) { m[k] = { ...r, modo: midiendo?.modo || m[k]?.modo || "normal", cuando: Date.now() }; guardar(claveM(id), m); S.premio("medidor", 10, "Mediste tu juego"); }
    else root.aviso("El juego se cerró antes de poder medir.", "var(--warn)");
    const j = juego(id); if (j && actual === id && $("#rh-medidor")) medidor(j);
  }

  /* ---------- cronómetro ---------- */
  const claveC = id => "rex.crono." + id, reloj = ms => { const s = Math.floor(ms / 1000), d = Math.floor(ms % 1000 / 100); return `${s >= 3600 ? Math.floor(s / 3600) + ":" : ""}${s >= 3600 ? String(Math.floor(s / 60) % 60).padStart(2, "0") : Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}.${d}`; };
  let cron = null; // { id, tramos, mejor, vista }
  function crono(j) {
    const c = donde("crono", j); if (!c) return;
    const g = guardado(claveC(j.id), { tramos: [], mejor: [], tecla: 7, intentos: 0 }), on = cron?.id === j.id;
    if (!on) {
      c.innerHTML = `<label class="rh-l">Tramos, uno por línea <textarea class="entrada" rows="4" placeholder="Bosque&#10;Castillo&#10;Jefe final">${esc(g.tramos.join("\n"))}</textarea></label>
        <div class="rh-form"><label>Tecla <select class="entrada" data-t>${Array.from({ length: 12 }, (_, i) => `<option value="${i + 1}" ${g.tecla === i + 1 ? "selected" : ""}>F${i + 1}</option>`).join("")}</select></label><button class="boton" data-abrir>Encender cronómetro</button>${g.mejor.length ? `<button class="boton sec" data-olvidar>Borrar mi marca</button>` : ""}</div>
        ${g.mejor.length ? `<p>Tu mejor marca: <b data-no-traducir>${reloj(g.mejor[g.mejor.length - 1])}</b>, en ${g.intentos} ${g.intentos === 1 ? "carrera" : "carreras"}.</p>` : ""}<p class="ayuda">Esa tecla empieza y marca cada tramo. Con Mayús deshace el último y con Ctrl vuelve a cero. Elige una que el juego no use.</p>`;
      $("[data-abrir]", c).onclick = async () => {
        const tramos = $("textarea", c).value.split("\n").map(s => s.trim()).filter(Boolean).slice(0, 50), tecla = +$("[data-t]", c).value; if (!tramos.length) tramos.push("Todo el juego");
        // Si cambiaron los tramos, la marca vieja ya no se puede comparar.
        const mejor = tramos.join("\n") === g.tramos.join("\n") ? g.mejor : [], intentos = mejor.length ? g.intentos : 0;
        try { await inv("crono_abrir", { tramos, mejor, tecla }); guardar(claveC(j.id), { tramos, mejor, tecla, intentos }); cron = { id: j.id, tramos, mejor, tecla, vista: { corre: false, listo: false, ms: 0, tiempos: [] } }; crono(j); } catch (e) { mal(e); }
      };
      const o = $("[data-olvidar]", c); if (o) o.onclick = async () => { if (await root.RexDialogo.preguntar({ titulo: "¿Borrar tu mejor marca?", texto: "Los tramos se quedan.", si: "Borrar", no: "Cancelar", peligro: true })) { guardar(claveC(j.id), { ...g, mejor: [], intentos: 0 }); crono(j); } };
      return;
    }
    c.innerHTML = `<div class="rh-reloj" data-no-traducir>0:00.0</div><ol class="rh-tramos">${cron.tramos.map(t => `<li><span data-no-traducir>${esc(t)}</span><em></em><b data-no-traducir>—</b></li>`).join("")}</ol>
      <div class="botones"><button class="boton" data-c="siguiente">Empezar</button><button class="boton sec" data-c="deshacer">Deshacer</button><button class="boton sec" data-c="reiniciar">Volver a cero</button><button class="boton sec" data-apagar>Apagar</button></div><p class="ayuda">Dentro del juego usa F${cron.tecla}. Si el juego está en pantalla completa exclusiva no se ve encima, pero sigue contando.</p>`;
    $$("[data-c]", c).forEach(b => (b.onclick = () => inv("crono_accion", { accion: b.dataset.c }).catch(mal)));
    $("[data-apagar]", c).onclick = async () => { cron = null; await inv("crono_cerrar").catch(mal); crono(j); };
    cronoVista(cron.vista);
  }
  function cronoVista(v) {
    if (!cron) return;
    const antes = cron.vista; cron.vista = v;
    if (v.listo && !antes.listo) {
      const g = guardado(claveC(cron.id), {}), t = v.tiempos[v.tiempos.length - 1], m = cron.mejor[cron.mejor.length - 1];
      g.intentos = (g.intentos || 0) + 1; if (!m || t < m) { g.mejor = v.tiempos; root.aviso(m ? `¡Nueva mejor marca! ${reloj(m - t)} menos.` : "Primera marca guardada.", "var(--ok)"); root.RexVivos?.confeti(); }
      guardar(claveC(cron.id), g);
    }
    // La comparación de esta carrera sigue siendo contra la marca de antes; la nueva cuenta desde la siguiente.
    if (!v.listo && antes.listo && !v.corre) { const g = guardado(claveC(cron.id), {}); cron.mejor = g.mejor || []; inv("crono_abrir", { tramos: cron.tramos, mejor: cron.mejor, tecla: cron.tecla }).catch(mal); }
    if (cron.id !== actual) return;
    const c = $("#rh-crono .rh-c"), r = c && $(".rh-reloj", c); if (!r) return;
    r.textContent = reloj(v.ms); $("[data-c=siguiente]", c).textContent = tr(v.corre ? "Siguiente tramo" : "Empezar"); $("[data-c=siguiente]", c).disabled = v.listo; $("[data-c=deshacer]", c).disabled = !v.tiempos.length;
    $$("li", c).forEach((li, i) => {
      const t = v.tiempos[i], m = cron.mejor[i], d = t != null && m ? t - m : null;
      li.classList.toggle("va", v.corre && i === v.tiempos.length); $("b", li).textContent = t != null ? reloj(t) : m ? reloj(m) : "—"; $("b", li).className = t != null ? "" : "tenue";
      const e = $("em", li); e.textContent = d == null ? "" : `${d <= 0 ? "−" : "+"}${reloj(Math.abs(d))}`; e.className = d == null ? "" : d <= 0 ? "bien" : "mal";
    });
  }

  /* ---------- modo japonés ---------- */
  async function japones(j) {
    let e; try { e = await inv("japones_estado", { exe: j.exe || "" }); } catch (x) { e = { sirve: false, texto: String(x), listo: false }; }
    const c = donde("japon", j); if (!c) return;
    const on = (j.tecnologias || []).includes("japones");
    c.innerHTML = `<div class="rh-form"><button class="switch ${on ? "on" : ""}" role="switch" aria-checked="${on}" aria-label="Abrir en modo japonés" ${e.sirve || on ? "" : "disabled"}></button><span>Abrir este juego en modo japonés</span></div><p class="ayuda">${esc(e.texto)}${e.sirve && !e.listo ? " La primera vez REX baja Locale Emulator de su autor (menos de 1 MB) y comprueba que sea el original." : ""}</p>`;
    $(".switch", c).onclick = async ev => {
      const b = ev.currentTarget; b.disabled = true;
      try {
        if (!on) await inv("japones_preparar");
        Object.assign(j, await inv("biblioteca_editar", { id: j.id, tecnologias: on ? j.tecnologias.filter(t => t !== "japones") : [...(j.tecnologias || []), "japones"] }));
        root.aviso(on ? "Modo japonés apagado." : "Modo japonés encendido. Abre el juego para probarlo.", "var(--ok)");
      } catch (x) { mal(x); }
      japones(j);
    };
  }

  /* ---------- mover de disco ---------- */
  let mudando = null; // id del juego que se está copiando
  async function mover(j) {
    let l = []; try { l = await inv("mudanza_lista"); } catch (e) { /* demostración */ }
    const c = donde("mover", j); if (!c) return;
    const m = l.find(x => x.id === j.id);
    if (mudando) { c.innerHTML = mudando === j.id ? `<p data-fase>Preparando…</p><div class="barra"><i></i></div><div class="botones"><button class="boton sec" data-parar>Cancelar</button></div>` : "<p>REX está moviendo otro juego. Espera a que termine.</p>"; const p = $("[data-parar]", c); if (p) p.onclick = () => inv("mudanza_cancelar"); return; }
    c.innerHTML = m
      ? `<p>Este juego ahora vive en <b data-no-traducir>${esc(m.nueva)}</b>. En su sitio de siempre quedó un enlace.</p>${m.queda_vieja ? `<p>La carpeta vieja sigue guardada y ocupa ${peso(m.bytes)}. Abre el juego, comprueba que va bien y bórrala.</p>` : ""}<div class="botones">${m.queda_vieja ? `<button class="boton" data-borra>Ya lo probé, borrar la vieja</button>` : ""}<button class="boton sec" data-vuelve>Traerlo de vuelta</button></div>`
      : `<p class="ayuda" data-no-traducir>${esc(j.carpeta)}</p><div class="botones"><button class="boton" data-mueve>Elegir a dónde</button></div>`;
    const de = (s, f) => { const b = $(s, c); if (b) b.onclick = f; };
    const copiando = async (cmd, args, listo) => { mudando = j.id; mover(j); try { const r = await inv(cmd, args); root.aviso(typeof r === "string" ? r : listo, "var(--ok)"); } catch (e) { mal(e); } mudando = null; const q = juego(j.id); if (q) mover(q); };
    de("[data-mueve]", async () => { const d = await root.elegirCarpeta("Elige la carpeta donde quieres el juego"); if (d) copiando("juego_mover", { id: j.id, destino: d }, "Juego movido. Pruébalo antes de borrar la carpeta vieja."); });
    de("[data-vuelve]", async () => { if (await root.RexDialogo.preguntar({ titulo: "¿Traer el juego de vuelta?", texto: "Vuelve a su carpeta de siempre, con lo que hayas jugado mientras tanto.", si: "Traerlo", no: "Cancelar" })) copiando("mudanza_volver", { id: j.id }); });
    de("[data-borra]", async () => { if (await root.RexDialogo.preguntar({ titulo: "¿Borrar la carpeta vieja?", texto: `Se liberan ${peso(m.bytes)}. El juego sigue en ${m.nueva}. Esto no se puede deshacer.`, si: "Borrar", no: "Cancelar", peligro: true })) try { await inv("mudanza_borrar_vieja", { id: j.id }); root.aviso("Espacio liberado.", "var(--ok)"); mover(j); } catch (e) { mal(e); } });
  }
  function avanceMudanza(p) {
    if (mudando !== actual) return; const c = $("#rh-mover .rh-c"), f = c && $("[data-fase]", c); if (!f) return;
    const n = p.total ? Math.round(p.hecho / p.total * 100) : 100; f.textContent = `${tr(p.fase === "copiando" ? "Copiando" : "Comprobando")}: ${n} %`; $(".barra i", c).style.width = n + "%";
  }

  /* ================= en Mi PC ================= */
  function montarPC() {
    const p = $("#pag-monitor"); if (!p || $("#rhPC")) return;
    const d = document.createElement("div"); d.id = "rhPC"; p.append(d);
    d.innerHTML = tarjeta("limite", "Límite de tiempo y descansos", "REX te avisa encima del juego. Nunca lo cierra.") + tarjeta("espacio", "Espacio por juego", "Cuánto ocupa cada uno, cuáles llevan meses sin abrirse y cuáles están repetidos.") + tarjeta("mando", "Probador de mando", "Mira si responden los botones y si las palancas se mueven solas.");
    limite(); espacio(); mando();
  }

  /* ---------- límite de tiempo ---------- */
  const LIM = { on: false, hora: "", maximo: 0, descanso: 0 };
  function limite() {
    const c = $("#rh-limite .rh-c"), g = { ...LIM, ...S.leer("limite", {}) };
    c.innerHTML = `<div class="rh-form"><button class="switch ${g.on ? "on" : ""}" role="switch" aria-checked="${g.on}" aria-label="Avisarme del tiempo"></button><span>Avisarme mientras juego</span></div>
      <div class="rh-tres" ${g.on ? "" : "hidden"}><label>Parar a las <input type="time" class="entrada" data-k="hora" value="${esc(g.hora)}"></label>
      <label>Máximo al día <select class="entrada" data-k="maximo">${[[0, "Sin máximo"], [30, "30 minutos"], [60, "1 hora"], [90, "1 hora y media"], [120, "2 horas"], [180, "3 horas"], [240, "4 horas"]].map(([v, n]) => `<option value="${v}" ${v === +g.maximo ? "selected" : ""}>${n}</option>`).join("")}</select></label>
      <label>Proponer un descanso <select class="entrada" data-k="descanso">${[[0, "Nunca"], [30, "Cada 30 minutos"], [45, "Cada 45 minutos"], [60, "Cada hora"], [90, "Cada hora y media"]].map(([v, n]) => `<option value="${v}" ${v === +g.descanso ? "selected" : ""}>${n}</option>`).join("")}</select></label></div>
      ${g.on ? `<p class="ayuda">Hoy llevas ${horas(hoyJugado())}. Se guarda en tu perfil.</p>` : ""}`;
    $(".switch", c).onclick = () => { S.poner("limite", { ...g, on: !g.on }); limite(); ponerLimite(); };
    c.onchange = e => { const k = e.target.dataset.k; if (k) { S.poner("limite", { ...LIM, ...S.leer("limite", {}), [k]: k === "hora" ? e.target.value : +e.target.value }); ponerLimite(); } };
  }
  const hoyJugado = () => guardado("rex.dias." + (root.REX_APP?.perfil?.id || ""), {})[dia()]?.m || 0;
  // Cuándo toca parar. Si la hora pasó hace menos de 5 h (jugar de madrugada), ya es hora.
  function cuandoParar(g, ya = new Date(), jugado = hoyJugado(), desde = ya.getTime()) {
    const l = [];
    if (/^\d\d:\d\d$/.test(g.hora || "")) { const [h, m] = g.hora.split(":").map(Number), t = new Date(ya); t.setHours(h, m, 0, 0); let x = t.getTime(); if (x < ya && ya - x > 5 * 36e5) x += 864e5; else if (x > ya && x - ya > 19 * 36e5) x -= 864e5; l.push(x); }
    if (+g.maximo) l.push(desde + Math.max(0, g.maximo - jugado) * 6e4);
    return l.length ? Math.min(...l) : null;
  }
  let abiertoDesde = 0;
  function ponerLimite() {
    if (!T) return; const g = { ...LIM, ...S.leer("limite", {}) };
    let c = g.on ? { hasta: cuandoParar(g, new Date(), hoyJugado(), abiertoDesde || Date.now()), descanso: +g.descanso || 0 } : null;
    const m = S.turno?.(); if (m && (!c?.hasta || m.hasta < c.hasta)) c = { descanso: c?.descanso || 0, ...m }; // el turno del maratón
    inv("limite_poner", { cfg: jugando.size ? c : null }).catch(e => console.warn("límite", e));
  }

  /* ---------- espacio ---------- */
  let esp = null, orden = "peso";
  function espacio() {
    const c = $("#rh-espacio .rh-c");
    if (!esp) { c.innerHTML = `<div class="botones"><button class="boton" data-m>Medir mis juegos</button></div>`; $("[data-m]", c).onclick = medirEspacio; return; }
    const ya = Date.now() / 1000, filas = esp.filas.map(f => ({ ...f, j: juego(f.id) })).filter(f => f.j && f.existe), total = filas.reduce((a, f) => a + f.bytes, 0), max = Math.max(1, ...filas.map(f => f.bytes));
    const meses = j => Math.floor((ya - (j.ultima_vez || j.agregado || ya)) / (30 * 86400)), rep = new Set(esp.repetidos.flat());
    const l = filas.filter(f => orden === "viejos" ? meses(f.j) >= 3 : orden === "repetidos" ? rep.has(f.id) : true).sort((a, b) => b.bytes - a.bytes);
    const dormidos = filas.filter(f => meses(f.j) >= 3);
    c.innerHTML = `<div class="rh-discos">${esp.discos.map(d => `<div><b data-no-traducir>${esc(d.donde)}</b><div class="barra"><i style="width:${Math.round((1 - d.libre / d.total) * 100)}%"></i></div><small>${peso(d.libre)} libres de ${peso(d.total)}</small></div>`).join("")}</div>
      <p>Tus juegos ocupan <b>${peso(total)}</b>.${dormidos.length ? ` ${dormidos.length === 1 ? "Uno lleva" : `${dormidos.length} llevan`} tres meses o más sin abrirse y ocupan ${peso(dormidos.reduce((a, f) => a + f.bytes, 0))}.` : ""}${esp.repetidos.length ? ` Hay ${esp.repetidos.length === 1 ? "1 juego que parece repetido" : `${esp.repetidos.length} juegos que parecen repetidos`}.` : ""}</p>
      <div class="chips rs-chips">${chips([["peso", "Todos"], ["viejos", "Sin abrir en meses"], ["repetidos", "Repetidos"]], orden, "o")}</div>
      <div class="rh-lista">${l.map(f => `<div class="rh-esp" data-id="${esc(f.id)}">${cara(f.j)}<div><b data-no-traducir>${esc(f.j.nombre)}</b><div class="barra"><i style="width:${Math.max(2, Math.round(f.bytes / max * 100))}%"></i></div><small>${f.j.ultima_vez ? meses(f.j) >= 1 ? `Sin abrir hace ${meses(f.j)} ${meses(f.j) === 1 ? "mes" : "meses"}` : "Abierto este mes" : "Sin estrenar"}</small></div><strong data-no-traducir>${peso(f.bytes)}</strong><button class="boton sec mini2" data-a="mover">Mover</button><button class="boton sec mini2" data-a="abrir">Ver carpeta</button></div>`).join("") || "<p>Nada por aquí.</p>"}</div>
      <div class="botones rs-arriba"><button class="boton sec" data-m>Medir otra vez</button></div><p class="ayuda">REX no borra juegos. Si quieres quitar uno, ábrele la carpeta y bórralo tú.</p>`;
    $("[data-m]", c).onclick = medirEspacio;
    c.onclick = e => {
      const o = e.target.closest("[data-o]"), a = e.target.closest("[data-a]"); if (o) { orden = o.dataset.o; espacio(); } if (!a) return;
      const j = juego(a.closest("[data-id]").dataset.id);
      if (a.dataset.a === "abrir") inv("seguridad_mostrar", { carpeta: j.carpeta, ruta: "." }).catch(mal); else { alMover = j.id; root.abrirDetalle(j.id); root.RexLateral.abrirPestana("herramientas"); }
    };
  }
  async function medirEspacio() {
    const c = $("#rh-espacio .rh-c"); c.innerHTML = `<p data-av>Midiendo…</p><div class="barra"><i></i></div>`;
    try { esp = await inv("espacio_juegos"); } catch (e) { mal(e); }
    espacio();
  }

  /* ---------- probador de mando ---------- */
  const BOT = ["A", "B", "X", "Y", "LB", "RB", "LT", "RT", "Select", "Start", "L3", "R3", "↑", "↓", "←", "→", "Guía"];
  let probando = false;
  function mando() {
    const c = $("#rh-mando .rh-c");
    if (!probando) { c.innerHTML = `<div class="botones"><button class="boton" data-p>Probar mando</button></div>`; $("[data-p]", c).onclick = () => { probando = true; root.RexMando?.callar?.(true); mando(); }; return; }
    c.innerHTML = `<p data-n>Conecta el mando y pulsa cualquier botón.</p><div class="rh-pad" hidden><div class="rh-bots" data-no-traducir>${BOT.map((b, i) => `<span data-b="${i}">${b}</span>`).join("")}</div><div class="rh-ejes">${["Palanca izquierda", "Palanca derecha"].map((n, i) => `<div><canvas width="180" height="180" data-e="${i}"></canvas><b>${n}</b><small></small></div>`).join("")}</div><div class="rh-veredicto" data-v aria-live="polite">Suelta las dos palancas y pulsa «Medir reposo».</div><div class="botones"><button class="boton" data-rep>Medir reposo</button><button class="boton sec" data-vib>Probar vibración</button></div></div><div class="botones rs-arriba"><button class="boton sec" data-fin>Terminar</button></div>`;
    const vistos = new Set(), huella = [[], []], reposo = [0, 0]; let midiendoR = null, idx = null;
    $("[data-fin]", c).onclick = () => { probando = false; root.RexMando?.callar?.(false); if (vistos.size >= 8) S.premio("mando", 5, "Probaste tu mando"); mando(); };
    $("[data-rep]", c).onclick = () => { midiendoR = { t: performance.now(), m: [0, 0] }; $("[data-v]", c).textContent = tr("No toques las palancas…"); };
    $("[data-vib]", c).onclick = async () => { const g = navigator.getGamepads()[idx]; try { if (!g?.vibrationActuator) throw 0; await g.vibrationActuator.playEffect("dual-rumble", { duration: 500, strongMagnitude: .9, weakMagnitude: .6 }); } catch (e) { root.aviso("Este mando no vibra desde aquí.", "var(--warn)"); } };
    const color = getComputedStyle(document.body).getPropertyValue("--accent").trim() || "#a27bff";
    const vuelta = () => {
      if (!probando || !c.isConnected) return; requestAnimationFrame(vuelta);
      if (!$("#pag-monitor").classList.contains("visible")) return $("[data-fin]", c).click(); // al salir de la página, el mando vuelve a mover REX
      const l = [...navigator.getGamepads()].filter(g => g?.connected), g = l.find(x => x.index === idx) || l.find(x => x.buttons.some(b => b.pressed)) || l[0], pad = $(".rh-pad", c);
      pad.hidden = !g; if (!g) return void ($("[data-n]", c).textContent = tr("Conecta el mando y pulsa cualquier botón."));
      idx = g.index; const nom = g.id.replace(/\s*\((?:STANDARD|Vendor).*$/i, "").trim() || "Mando"; if ($("[data-n]", c).textContent !== nom) $("[data-n]", c).textContent = nom;
      g.buttons.forEach((b, i) => { const s = $(`[data-b="${i}"]`, c); if (!s) return; if (b.pressed) vistos.add(i); s.classList.toggle("on", b.pressed); s.classList.toggle("ok", vistos.has(i)); s.style.setProperty("--v", b.value); });
      [0, 1].forEach(k => {
        const x = g.axes[k * 2] || 0, y = g.axes[k * 2 + 1] || 0, r = Math.hypot(x, y), cv = $(`[data-e="${k}"]`, c), q = cv.getContext("2d"), R = 80, m = 90;
        if (r > .5 && huella[k].length < 900) huella[k].push([x, y]);
        q.clearRect(0, 0, 180, 180); q.lineWidth = 2; q.strokeStyle = "rgba(150,140,170,.5)"; q.beginPath(); q.arc(m, m, R, 0, 7); q.moveTo(m - R, m); q.lineTo(m + R, m); q.moveTo(m, m - R); q.lineTo(m, m + R); q.stroke();
        q.fillStyle = color; q.globalAlpha = .28; huella[k].forEach(p => q.fillRect(m + p[0] * R - 1.5, m + p[1] * R - 1.5, 3, 3)); q.globalAlpha = 1;
        if (reposo[k]) { q.strokeStyle = "#ffb35c"; q.beginPath(); q.arc(m, m, reposo[k] * R, 0, 7); q.stroke(); }
        q.beginPath(); q.arc(m + x * R, m + y * R, 8, 0, 7); q.fill();
        $("small", cv.parentElement).textContent = `${Math.round(r * 100)} %`;
        if (midiendoR) midiendoR.m[k] = Math.max(midiendoR.m[k], r);
      });
      if (midiendoR && performance.now() - midiendoR.t > 2500) {
        const p = midiendoR.m.map(v => Math.ceil(v * 100)), peor = Math.max(...p); reposo[0] = midiendoR.m[0]; reposo[1] = midiendoR.m[1]; midiendoR = null;
        $("[data-v]", c).innerHTML = peor <= 8 ? `<b>Las palancas están bien.</b> En reposo se mueven un ${peor} %, que es normal.` : peor <= 20 ? `<b>Se mueven un poco solas: ${peor} %.</b> En el juego pon una zona muerta de ${Math.ceil((peor + 4) / 5) * 5} %.` : `<b>Hay deriva: ${peor} %.</b> El personaje caminará solo. Prueba con una zona muerta de ${Math.min(60, Math.ceil((peor + 4) / 5) * 5)} %; si no basta, la palanca necesita limpieza o cambio.`;
      }
    };
    requestAnimationFrame(vuelta);
  }

  /* ---------- eventos y arranque ---------- */
  function evento(que) {
    if (que === "juego-abierto") { abiertoDesde = Date.now(); ponerLimite(); }
    if (que === "juego-cerrado") { ponerLimite(); setTimeout(soltarModo, 1500); if ($("#rh-limite")) limite(); }
  }
  S.sumar({ id: "_herramientas", grupo: "", evento }); // sin tarjeta en la Sala: solo oye los eventos
  oir("medidor-listo", medicionLista); oir("crono", cronoVista); oir("mudanza-avance", avanceMudanza);
  oir("limite-aviso", p => { root.aviso(p.texto, "var(--warn)"); root.RexVivos?.avisoWindows?.(p.texto); });
  oir("espacio-avance", ([i, n]) => { const c = $("#rh-espacio .rh-c"), p = c && $("[data-av]", c); if (p) { p.textContent = `${tr("Midiendo")} ${i} / ${n}`; $(".barra i", c).style.width = `${i / n * 100}%`; } });
  root.RexLateral?.pestana({ pag: "herramientas", nombre: "Herramientas" });
  root.RexHerramientas = { pintar, montarPC, ponerLimite, limite: () => $("#rh-limite") && limite(), cuandoParar, veredicto };
})(window);
