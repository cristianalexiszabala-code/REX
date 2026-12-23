// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Tu avance en cada juego: tarjeta en su página y barra en la portada.
// El porcentaje sale solo de datos reales (logros de Steam, misiones o cofres de la partida);
// sin ellos se muestra lo que sí se sabe: nivel, lugar, tiempo y última partida.
// integracion.js llama a iniciar() antes de rex-fluido.js y a evento() con los eventos de la app.
(function (root) {
  "use strict";
  const T = root.__TAURI__, inv = (c, a) => (root.rexInvoke || T.core.invoke)(c, a);
  const $ = s => document.querySelector(s), CLAVE = "rex.avance";
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const juegos = () => (typeof JUEGOS !== "undefined" ? JUEGOS : []); // eslint-disable-line no-undef
  const QUE = { logros: ["Logros de Steam", "logros"], misiones: ["Misiones", "misiones"], cofres: ["Cofres y tesoros", "cofres"] };
  let datos = {}; try { datos = JSON.parse(localStorage.getItem(CLAVE) || "{}") || {}; } catch (e) {}

  const st = document.createElement("style"); st.textContent = `
.rav{margin-bottom:18px}.rav-m{margin:12px 0}
.rav-m div{display:flex;justify-content:space-between;gap:12px;font-size:14px}.rav-m span{color:var(--muted,#a99cc4)}
.rav-m i,.rav-p i{display:block;overflow:hidden;border-radius:9px;background:rgba(127,127,127,.28)}
.rav-m i{height:8px;margin-top:6px}.rav-p i{height:4px;width:calc(100% - 54px);margin-top:4px;background:rgba(255,255,255,.28)}
.rav-m i::after,.rav-p i::after{content:"";display:block;height:100%;width:var(--p);border-radius:9px;background:var(--accent,#9b6dff)}
.rav-d{display:grid;grid-template-columns:repeat(auto-fit,minmax(140px,1fr));gap:14px;margin:14px 0 0}
.rav-d dt{font-size:12.5px;color:var(--muted,#a99cc4)}.rav-d dd{margin:2px 0 0;font-weight:600;overflow-wrap:anywhere}
.juego .pie .rav-p{display:block;font-size:11.5px;opacity:.92}`;
  document.head.append(st);

  // Hacia abajo: 99,6 % no es 100 % hasta que lo sea.
  const pct = m => Math.floor(m.hechas / m.total * 100);
  const idioma = () => root.RexIdioma?.actual || "es";
  const duracion = s => { const h = Math.floor(s / 3600), m = Math.floor(s % 3600 / 60); return h ? `${h} h ${m} min` : `${m} min`; };
  const fecha = s => new Date(s * 1000).toLocaleDateString(idioma(), { day: "numeric", month: "long", year: "numeric" });

  function pintar(id) {
    const j = juegos().find(x => x.id === id), pag = $("#pag-juego"); if (!j || !pag) return;
    let c = $("#ravTarjeta");
    if (!c) { c = document.createElement("div"); c.id = "ravTarjeta"; c.className = "tarjeta rav"; $("#cjResumen").closest(".tarjeta").before(c); }
    const a = datos[id] || {}, l = [];
    if (a.nivel) l.push(["Nivel", `<span data-no-traducir>${a.nivel[1]}${a.nivel[0] ? ` · ${esc(a.nivel[0])}` : ""}</span>`]);
    if (a.lugar) l.push(["Vas por", `<span data-no-traducir>${esc(a.lugar)}</span>`]);
    if (a.segundos) l.push(["Tiempo en tu partida", duracion(a.segundos)]);
    if (j.minutos_jugados) l.push(["Jugado desde REX", duracion(j.minutos_jugados * 60)]);
    if (a.partida) l.push(["Última partida guardada", fecha(a.partida)]);
    else if (j.ultima_vez) l.push(["Lo abriste", fecha(j.ultima_vez)]);
    const ms = a.medidas || [];
    c.innerHTML = `<h2>Tu avance</h2>${ms.map(m => `<div class="rav-m"><div><b>${QUE[m.que][0]}</b><span>${m.hechas} de ${m.total} · ${pct(m)} %</span></div><i role="progressbar" aria-label="${QUE[m.que][0]}" aria-valuemin="0" aria-valuemax="100" aria-valuenow="${pct(m)}" style="--p:${pct(m)}%"></i></div>`).join("")}
      ${l.length ? `<dl class="rav-d">${l.map(([t, d]) => `<div><dt>${t}</dt><dd>${d}</dd></div>`).join("")}</dl>` : ""}
      ${ms.length ? "" : `<p class="ayuda">${l.length ? "Este juego no guarda un total que REX pueda leer, así que no hay porcentaje." : "Todavía no hay nada que contar. Juega y guarda una partida."}</p>`}`;
  }
  function vestir() {
    document.querySelectorAll("#juegos .juego").forEach(c => {
      const a = datos[c.dataset.id], pie = c.querySelector(".pie"), m = a?.medidas?.[0]; if (!pie) return;
      const h = m ? `<span class="rav-p">${pct(m)} % <span>de ${QUE[m.que][1]}</span><i style="--p:${pct(m)}%"></i></span>` : a?.nivel ? `<span class="rav-p"><span>Nivel</span> ${a.nivel[1]}</span>` : "";
      pie.insertAdjacentHTML("beforeend", h);
    });
  }

  async function leer(id) {
    const j = juegos().find(x => x.id === id); if (!T || !j) return false;
    try {
      const r = await inv("juego_avance", { carpeta: j.carpeta, visto: datos[id]?.sello || null });
      if (r.igual || JSON.stringify(r) === JSON.stringify(datos[id])) return false;
      datos[id] = r; return true;
    } catch (e) { console.warn("avance", e); return false; }
  }
  function guardar() {
    const hay = new Set(juegos().map(j => j.id)); for (const k in datos) if (!hay.has(k)) delete datos[k];
    try { localStorage.setItem(CLAVE, JSON.stringify(datos)); } catch (e) {}
  }
  const abiertoAhora = () => (typeof abierto !== "undefined" ? abierto : null); // eslint-disable-line no-undef
  async function poner(id) {
    if (!(await leer(id))) return;
    guardar(); root.pintarBiblioteca(); if (abiertoAhora() === id) pintar(id);
  }
  // Todos, de a uno y con pausas, para no competir con lo que estés haciendo.
  async function todos() {
    let cambio = false;
    for (const { id } of juegos().slice()) {
      while (typeof jugando !== "undefined" && jugando.size) await new Promise(r => setTimeout(r, 30000)); // eslint-disable-line no-undef
      if (await leer(id)) { cambio = true; if (abiertoAhora() === id) pintar(id); }
      await new Promise(r => setTimeout(r, 150));
    }
    if (cambio) { guardar(); root.pintarBiblioteca(); }
  }
  function evento(que, d) { if (que === "juego-cerrado" && d.juego) { if (abiertoAhora() === d.juego.id) pintar(d.juego.id); setTimeout(() => poner(d.juego.id), 1500); } } // el juego termina de escribir la partida
  function iniciar() {
    const pb = root.pintarBiblioteca; root.pintarBiblioteca = (...a) => { pb(...a); vestir(); };
    const ad = root.abrirDetalle; root.abrirDetalle = id => { ad(id); pintar(id); poner(id); };
    vestir(); setTimeout(todos, 6000);
  }
  root.RexAvance = { de: id => datos[id], iniciar, evento, pintar, leer: poner };
})(window);
