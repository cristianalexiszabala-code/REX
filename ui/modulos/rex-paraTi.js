// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Biblioteca con vida (v0.39): estado de cada juego (jugando, terminado…), fila «Para ti» y resumen de la
// semana en Inicio, soltar varias carpetas a la vez y «Jugar ahora» al terminar una traducción.
// integracion.js llama a RexParaTi.iniciar({ hayPerfil }) al final. Usa JUEGOS, PERDIDAS y QUE_HACER de app.js.
/* global JUEGOS, PERDIDAS, QUE_HACER, trCarpeta, jugando, idiomas */
(function (root) {
  "use strict";
  const T = root.__TAURI__, $ = s => document.querySelector(s);
  const inv = (c, a) => T ? (root.rexInvoke || T.core.invoke)(c, a) : Promise.reject("Modo demostración: abre REX en el PC.");
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const aj = (k, d) => { const v = root.RexAjustes?.v; return v && k in v ? v[k] : d; };
  const ESTADOS = [["porjugar", "Por jugar", "◷"], ["jugando", "Jugando", "▶"], ["pausa", "En pausa", "⏸"], ["terminado", "Terminado", "✓"]];
  const juegos = () => (typeof JUEGOS !== "undefined" ? JUEGOS : []);

  const css = document.createElement("style");
  css.textContent = `
.rpt-ins{display:block;width:max-content;margin-bottom:5px;font-size:11px;font-weight:700;padding:3px 8px;border-radius:99px;background:rgba(0,0,0,.62);color:#fff}
.juego[data-progreso=terminado] .rpt-ins{background:var(--ok,#34d399);color:#04210f}[data-theme=suave] .juego[data-progreso=terminado] .rpt-ins{color:#fff}
.rpt-estado{display:flex;flex-wrap:wrap;gap:6px;margin-top:10px}.rpt-estado button,.rpt-filtro button{cursor:pointer;font:inherit;font-size:12px;padding:5px 11px;background:var(--panel-solid,#1d1530)}.rpt-estado .on,.rpt-filtro .on{background:var(--accent,#9b6dff);color:var(--on-accent,#fff)}
.rpt-filtro{margin:8px 0 14px}
.rpt{display:grid;gap:18px;margin-top:18px}.rpt h3{margin:0 0 10px;font-size:15px}
.rpt-fila{display:grid;gap:12px;grid-template-columns:repeat(auto-fit,minmax(260px,1fr))}
.rpt-c{display:grid;grid-template-columns:54px minmax(0,1fr);gap:12px;align-items:center;padding:12px;border-radius:var(--radius,16px);border:1px solid var(--line,rgba(255,255,255,.12));background:var(--rx-panel,var(--panel,rgba(16,11,26,.55)))}
.rpt-c i{width:54px;height:72px;border-radius:10px;background-size:cover;background-position:center;display:grid;place-items:center;font-style:normal;font-weight:800;color:#fff}
.rpt-c b,.rpt-c small{display:block;overflow:hidden;text-overflow:ellipsis}.rpt-c b{white-space:nowrap}.rpt-c small{opacity:.75;margin:2px 0 8px;line-height:1.35}
.rpt-sem{padding:16px;border-radius:var(--radius,16px);border:1px solid var(--line,rgba(255,255,255,.12));background:var(--rx-panel,var(--panel,rgba(16,11,26,.55)))}
.rpt-sem p{margin:0 0 12px;opacity:.85}.rpt-dias{display:grid;grid-template-columns:repeat(7,1fr);gap:8px;align-items:end;height:96px}
.rpt-dias div{display:grid;grid-template-rows:1fr auto;gap:6px;height:100%;text-align:center;font-size:11px}
.rpt-dias span{display:flex;align-items:flex-end}.rpt-dias span i{display:block;width:100%;min-height:3px;border-radius:6px 6px 2px 2px;background:var(--rx-acento,var(--accent,#9b6dff))}
.rpt-listo{position:fixed;right:24px;top:24px;z-index:86;width:min(340px,calc(100vw - 48px));animation:rptE .3s cubic-bezier(.2,.8,.2,1)}
.rpt-listo .rpt-c{background:rgba(20,14,34,.96);color:#f5f1ff;box-shadow:0 20px 50px rgba(0,0,0,.45)}.rpt-listo .botones{display:flex;gap:8px;flex-wrap:wrap}
@keyframes rptE{from{opacity:0;transform:translateY(-10px)}}@media (prefers-reduced-motion:reduce){.rpt-listo{animation:none}}`;
  document.head.append(css);

  const cara = j => `<i style="${esc(root.tapa(j))}">${j.portada ? "" : esc(j.nombre.slice(0, 2).toUpperCase())}</i>`;

  /* ---------- estado de cada juego ---------- */
  let filtro = "";
  async function ponerEstado(j, e) {
    try {
      Object.assign(j, await inv("biblioteca_editar", { id: j.id, progreso: j.progreso === e ? "" : e }));
      root.pintarBiblioteca(); pintarDetalle(j.id); pintar();
      if (j.progreso === "terminado") { root.RexVivos?.confeti(); root.RexSala?.evento("juego-terminado", { juego: j }); }
    } catch (x) { root.aviso(String(x), "var(--bad)"); }
  }
  function pintarDetalle(id) {
    const j = juegos().find(x => x.id === id), donde = $("#detChips"); if (!j || !donde) return;
    $("#rptEstado")?.remove();
    const d = document.createElement("div"); d.id = "rptEstado"; d.className = "rpt-estado"; d.setAttribute("role", "group"); d.setAttribute("aria-label", "Estado del juego");
    d.innerHTML = ESTADOS.map(([k, n, s]) => `<button class="chip ${j.progreso === k ? "on" : ""}" aria-pressed="${j.progreso === k}" data-e="${k}">${s} ${n}</button>`).join("");
    d.onclick = e => { const b = e.target.closest("[data-e]"); if (b) ponerEstado(j, b.dataset.e); };
    donde.after(d);
  }
  function vestirBiblioteca() {
    const con = juegos().filter(j => j.progreso);
    if (filtro && !con.some(j => j.progreso === filtro)) filtro = "";
    let f = $("#rptFiltro");
    if (!f) { f = document.createElement("div"); f.id = "rptFiltro"; f.className = "chips rpt-filtro"; $("#bibMotores").after(f);
      f.onclick = e => { const b = e.target.closest("[data-f]"); if (b) { filtro = b.dataset.f === filtro ? "" : b.dataset.f; root.pintarBiblioteca(); } }; }
    f.hidden = !con.length;
    f.innerHTML = ESTADOS.map(([k, n, s]) => [k, n, s, con.filter(j => j.progreso === k).length]).filter(x => x[3]).map(([k, n, s, c]) => `<button class="chip ${k === filtro ? "on" : ""}" aria-pressed="${k === filtro}" data-f="${k}">${s} ${n} <small>${c}</small></button>`).join("");
    document.querySelectorAll("#juegos .juego").forEach(c => {
      const j = juegos().find(x => x.id === c.dataset.id), e = ESTADOS.find(x => x[0] === j?.progreso);
      c.dataset.progreso = j?.progreso || ""; c.hidden = !!filtro && j?.progreso !== filtro; c.style.display = c.hidden ? "none" : "";
      if (e) c.querySelector(".pie").insertAdjacentHTML("afterbegin", `<span class="rpt-ins">${e[2]} ${e[1]}</span>`);
    });
  }

  /* ---------- lo jugado por día ---------- */
  const dia = (d = new Date()) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  // Cada perfil lleva su cuenta. Lo anotado antes de la v0.40 era de todos: se lo queda el primero que entra.
  const claveDias = () => { const id = root.REX_APP?.perfil?.id; return id ? "rex.dias." + id : "rex.dias"; };
  const leerDias = () => {
    try {
      const k = claveDias(), viejo = k !== "rex.dias" && localStorage.getItem("rex.dias");
      if (viejo) { if (!localStorage.getItem(k)) localStorage.setItem(k, viejo); localStorage.removeItem("rex.dias"); }
      return JSON.parse(localStorage.getItem(k) || "{}") || {};
    } catch (e) { return {}; }
  };
  function anotar(minutos, textos, j) {
    if (!aj("dt.estadisticas", true)) return;
    const t = leerDias(), de = d => (t[dia(d)] = t[dia(d)] || { m: 0, t: 0, j: {} });
    de(new Date()).t += textos || 0;
    // Una sesión que pasa la medianoche se reparte entre sus días.
    for (let queda = minutos || 0, fin = new Date(new Date().setSeconds(0, 0)); queda > 0;) {
      const m = Math.min(queda, fin.getHours() * 60 + fin.getMinutes() || 1440), h = de(new Date(fin - 1));
      h.m += m; if (j) h.j[j.id] = (h.j[j.id] || 0) + m;
      queda -= m; fin = new Date(fin - m * 60000);
    }
    for (const k of Object.keys(t).sort().slice(0, -60)) delete t[k]; // solo los últimos 60 días
    try { localStorage.setItem(claveDias(), JSON.stringify(t)); } catch (e) {}
  }
  const horas = m => m < 60 ? `${m} min` : `${Math.floor(m / 60)} h${m % 60 ? ` ${m % 60} min` : ""}`;
  function semana() {
    if (!aj("ini.estadisticas", true)) return "";
    const t = leerDias(), hoy = new Date();
    const d = Array.from({ length: 7 }, (_, i) => { const x = new Date(hoy.getFullYear(), hoy.getMonth(), hoy.getDate() - 6 + i); return { x, ...(t[dia(x)] || { m: 0, t: 0, j: {} }) }; });
    const m = d.reduce((a, b) => a + b.m, 0), txt = d.reduce((a, b) => a + b.t, 0); if (!m && !txt) return "";
    const por = {}; d.forEach(x => Object.entries(x.j).forEach(([k, v]) => (por[k] = (por[k] || 0) + v)));
    const mas = juegos().find(j => j.id === Object.keys(por).sort((a, b) => por[b] - por[a])[0]), max = Math.max(1, ...d.map(x => x.m));
    const l = document.documentElement.lang || "es";
    return `<section class="rpt-sem"><h3>Tu semana</h3><p>Jugaste ${horas(m)}${mas ? `. Lo que más: <b data-no-traducir>${esc(mas.nombre)}</b>` : ""}${txt ? `. Traduciste ${txt.toLocaleString(l)} textos` : ""}.</p>
      <div class="rpt-dias" data-no-traducir>${d.map(x => `<div title="${horas(x.m)}"><span><i style="height:${Math.round(x.m / max * 100)}%"></i></span>${x.x.toLocaleDateString(l, { weekday: "short" })}</div>`).join("")}</div></section>`;
  }

  /* ---------- «Para ti» ---------- */
  let traducidas = null; // carpetas con traducción de REX; null = aún no se sabe
  function ideas() {
    const l = [], ya = Date.now() / 1000, usados = new Set();
    const pon = (j, texto, boton, hacer) => { if (l.length < 3 && !usados.has(j.id)) { usados.add(j.id); l.push({ j, texto, boton, hacer }); } };
    const vivos = juegos().filter(j => j.progreso !== "terminado" && !jugando.has(j.id));
    for (const j of vivos) if (typeof PERDIDAS !== "undefined" && PERDIDAS[j.carpeta]) pon(j, "Una actualización quitó la traducción.", "Volver a ponerla", () => root.abrirDetalle(j.id));
    for (const j of vivos) if (j.progreso === "jugando" && j.ultima_vez && ya - j.ultima_vez > 14 * 86400) pon(j, "Hace más de dos semanas que no lo abres.", "Retomarlo", () => root.jugar(j.id));
    const sig = root.RexSala?.siguiente(); if (sig && vivos.includes(sig)) pon(sig, "Es el siguiente de tu plan.", "Jugar", () => root.jugar(sig.id));
    const nuevos = vivos.filter(j => !j.ultima_vez).sort((a, b) => b.agregado - a.agregado);
    if (traducidas) for (const j of nuevos) if (!j.ficha?.espanol && typeof QUE_HACER !== "undefined" && QUE_HACER[j.motor] && !traducidas.has(j.carpeta)) { pon(j, "Es nuevo y REX puede traducirlo.", "Traducir", () => root.traducirJuego(j.carpeta)); break; }
    for (const j of nuevos) pon(j, traducidas?.has(j.carpeta) ? "Ya está traducido y no lo has estrenado." : "Todavía no lo has estrenado.", "Jugar", () => root.jugar(j.id));
    return l;
  }
  function pintar() {
    const ini = $("#rexInicio"); if (!ini) return;
    let c = $("#rptInicio"); if (!c) { c = document.createElement("div"); c.id = "rptInicio"; c.className = "rpt"; ini.after(c); }
    const l = aj("ini.paraTi", true) ? ideas() : [];
    c.innerHTML = (l.length ? `<section><h3>Para ti</h3><div class="rpt-fila">${l.map((x, i) => `<div class="rpt-c">${cara(x.j)}<div><b data-no-traducir>${esc(x.j.nombre)}</b><small>${x.texto}</small><button class="boton sec mini" data-i="${i}">${x.boton}</button></div></div>`).join("")}</div></section>` : "") + semana();
    c.hidden = !c.innerHTML;
    c.querySelectorAll("[data-i]").forEach(b => (b.onclick = () => l[+b.dataset.i].hacer()));
  }
  async function buscarTraducidas() {
    if (!T) return;
    try { traducidas = new Set(await inv("traduccion_anotadas", { carpetas: juegos().map(j => j.carpeta) })); pintar(); } catch (e) { console.warn("para ti", e); }
  }

  /* ---------- «Jugar ahora» al terminar de traducir ---------- */
  let enCurso = null; // { carpeta, idiomas } de lo que se está traduciendo (el selector puede cambiar mientras tanto)
  function traduccionLista() {
    const t = enCurso; enCurso = null;
    if (!t || root.RexPreparar?.aplica?.(t.carpeta)) return; // «Preparar este juego» la pone solo
    tarjetaLista(t.carpeta, "Traducción lista. Falta ponerla en el juego.", "Ponerla en el juego", async () => {
      if (!await root.RexDialogo.juegoCerrado(t.carpeta)) return;
      try { root.aviso(await inv("traduccion_aplicar", { carpeta: t.carpeta, ...t.idiomas })); root.REX_EVENTO?.("traduccion-aplicada", { carpeta: t.carpeta }); }
      catch (e) { root.aviso(String(e), "var(--bad)"); }
    });
  }
  function tarjetaLista(carpeta, texto, boton, hacer) {
    const j = juegos().find(x => x.carpeta === carpeta); $("#rptListo")?.remove();
    if (!j || jugando.size) return;
    const d = document.createElement("div"); d.id = "rptListo"; d.className = "rpt-listo"; d.setAttribute("role", "status");
    d.innerHTML = `<div class="rpt-c">${cara(j)}<div><b data-no-traducir>${esc(j.nombre)}</b><small>${texto}</small><div class="botones"><button class="boton mini" data-a="si">${boton}</button><button class="boton sec mini" data-a="no">Luego</button></div></div></div>`;
    d.onclick = e => { const b = e.target.closest("[data-a]"); if (!b) return; d.remove(); if (b.dataset.a === "si") hacer(j); };
    document.body.append(d);
  }

  /* ---------- soltar varias carpetas ---------- */
  async function soltar(rutas) {
    const nombre = r => r.split(/[\\/]/).filter(Boolean).pop();
    const lista = rutas.slice(0, 30);
    const ok = await root.RexDialogo.preguntar({ titulo: `¿Agregar ${lista.length} juegos?`, texto: lista.map(r => "• " + nombre(r)).join("\n") + (rutas.length > lista.length ? `\n\nSolo tomo los primeros ${lista.length}.` : ""), si: "Agregar" });
    if (!ok) return;
    root.ir("biblioteca"); let bien = 0; const mal = [];
    for (const carpeta of lista) try { await inv("biblioteca_agregar", { carpeta }); bien++; } catch (e) { mal.push(`${nombre(carpeta)}: ${e}`); }
    await root.cargarBiblioteca();
    if (bien) root.aviso(`✓ ${bien} de ${lista.length} agregados a tu biblioteca`);
    if (mal.length) root.alert(`No pude agregar ${mal.length}:\n\n` + mal.join("\n"));
  }

  function evento(que, d) {
    if (que === "juego-cerrado" && d.minutos) anotar(d.minutos, 0, d.juego);
    if (que === "traduccion-terminada") {
      anotar(0, Math.max(0, d.hechas - (d.desde_memoria || 0)));
      if (!d.cancelado && !d.prueba && d.total && d.hechas + d.fallidas >= d.total) traduccionLista(); else enCurso = null;
    }
    if (que === "traduccion-aplicada") { tarjetaLista(d.carpeta, "Ya está traducido.", "▶ Jugar ahora", j => root.jugar(j.id)); buscarTraducidas(); }
    pintar();
  }
  function iniciar() {
    const pb = root.pintarBiblioteca; root.pintarBiblioteca = (...a) => { pb(...a); vestirBiblioteca(); };
    const pi = root.pintarInicio; root.pintarInicio = (...a) => { pi(...a); pintar(); };
    const ad = root.abrirDetalle; root.abrirDetalle = id => { ad(id); pintarDetalle(id); };
    T?.event?.listen("traduccion-progreso", e => { if (!e.payload.terminado && !enCurso && typeof trCarpeta !== "undefined") enCurso = { carpeta: trCarpeta, idiomas: idiomas() }; });
    root.pintarBiblioteca(); pintar(); setTimeout(buscarTraducidas, 2500);
  }
  root.RexParaTi = { ideas, iniciar, evento, soltar, pintar, _enCurso: c => (enCurso = c) };
})(window);
