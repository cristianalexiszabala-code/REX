// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Diseño «menú al lado»: 9 secciones y una página por juego con pestañas (Resumen, Traducir, Trucos y partidas, Mods, Rendimiento, Herramientas).
// app.js avisa: ir() llama a destino() y alCambiar(); abrirDetalle() llama a abierto(); elegirProv() llama a modo().
// Otro módulo puede sumar una pestaña: RexLateral.pestana({ pag, nombre }) con su <div class="pagina" id="pag-…">.
(() => {
  "use strict";
  const tr = s => (window.RexIdioma?.t ? RexIdioma.t(s) : s);
  const PEST = [
    { pag: "juego", nombre: "Resumen" }, { pag: "traducir", nombre: "Traducir" },
    { pag: "guardados", nombre: "Trucos y partidas" }, { pag: "mods", nombre: "Mods" }, { pag: "rendimiento", nombre: "Rendimiento" },
  ];
  const deJuego = pag => PEST.some(p => p.pag === pag);
  const juego = () => JUEGOS.find(j => j.id === abierto);
  let ahora = "inicio", callado = false;

  /* ---------- pestañas ---------- */
  function abrirPestana(pag) {
    const j = juego(); if (!j) return ir("biblioteca");
    if (pag === "traducir") {
      if (trCorriendo && trCarpeta !== j.carpeta) return aviso(tr("REX está traduciendo otro juego. Espera a que termine o cancélalo."), "var(--warn)");
      if (trCarpeta !== j.carpeta) return traducirJuego(j.carpeta);
    }
    if (pag === "guardados" && chCarpeta !== j.carpeta) return cheatsJuego(j.carpeta);
    ir(pag);
  }
  function pintarPestanas() {
    const c = $("#cjPest");
    c.innerHTML = PEST.map(p => `<button role="tab" data-pest="${p.pag}" aria-selected="${p.pag === ahora}">${esc(tr(p.nombre))}</button>`).join("");
    c.querySelectorAll("[data-pest]").forEach(b => (b.onclick = () => abrirPestana(b.dataset.pest)));
  }
  function pestana(p) { if (!deJuego(p.pag)) { PEST.push(p); pintarPestanas(); } }

  /* ---------- resumen ---------- */
  const IC = {
    traducir: "M4 5h9M8 3v2m3 0c-1 5-4 8-7 9m2-5c1 2 3 4 6 5M13 20l4-9 4 9m-7-2h6", guardados: "M5 3h11l3 3v15H5zM8 3v5h7V3M8 21v-7h8v7",
    mods: "M10 4h4v3a2 2 0 1 0 4 0h3v5h-3a2 2 0 1 0 0 4h3v5H4v-5h2a2 2 0 1 0 0-4H4V7h6z",
    rendimiento: "M13 2L4 14h7l-1 8 9-12h-7z", celular: "M8 2h8a2 2 0 0 1 2 2v16a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2zM11 18h2", historial: "M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5M12 7v5l3 2",
  };
  const MODO = { normal: "Normal", equilibrado: "Equilibrado", maximo: "Máximo", extremo: "Extremo", potencia: "Potencia máxima" };
  function resumen() {
    const j = juego(), c = $("#cjResumen"); if (!j || !c) return;
    window.RexPreparar?.pintar(j);
    const trad = trCorriendo && trCarpeta === j.carpeta ? `${tr("Traduciendo")}: ${$("#pct").textContent}` : PERDIDAS[j.carpeta] ? tr("Una actualización del juego la quitó") : tr("Pasa sus textos a tu idioma");
    const filas = [
      ["traducir", "Traducción", trad, "Abrir"],
      ["guardados", "Trucos y partidas", tr("Dinero, vida, objetos y más"), "Abrir"],
      ["mods", "Mods", tr("Agrégalos, ordénalos y quítalos sin perder nada"), "Abrir"],
      ["rendimiento", "Rendimiento", `${tr("Modo")} ${tr(MODO[j.acelerador] || "Normal")}`, "Cambiar"],
      ["celular", "Celular", tr("Juega o usa los trucos desde el teléfono"), "Abrir"],
      ["historial", "Lo que REX cambió aquí", tr("Todo se puede deshacer"), "Ver"],
    ];
    c.innerHTML = filas.map(([k, t, d, b]) => `<div class="cj-fila"><span><svg viewBox="0 0 24 24"><path d="${IC[k]}"/></svg></span><div><b>${esc(tr(t))}</b><small data-d="${k}">${esc(d)}</small></div><button class="boton sec" data-r="${k}">${esc(tr(b))}</button></div>`).join("");
    c.querySelectorAll("[data-r]").forEach(b => (b.onclick = () => {
      const k = b.dataset.r;
      if (k === "celular") return ir("celular");
      if (k === "historial") return window.RexHistorial?.op ? RexHistorial.abrir({ ...RexHistorial.op, carpeta: j.carpeta }) : null;
      abrirPestana(k);
    }));
  }

  /* ---------- cambio de pantalla ---------- */
  function destino(pag) { return ["juego", "rendimiento", "mods", "herramientas"].includes(pag) && !juego() ? "biblioteca" : pag; }
  function alCambiar(pag) {
    const antes = ahora; ahora = pag;
    $("#bibMas").open = false;
    if (deJuego(pag)) {
      const carpeta = pag === "traducir" ? trCarpeta : pag === "guardados" ? chCarpeta : null;
      const j = carpeta == null ? juego() : JUEGOS.find(x => x.carpeta === carpeta);
      if (j && abierto !== j.id) { callado = true; try { window.abrirDetalle(j.id); } finally { callado = false; } }
      if (!j && abierto) cerrarDetalle();
    } else if (abierto) cerrarDetalle();
    document.body.classList.toggle("con-juego", deJuego(pag) && !!abierto);
    document.body.classList.toggle("juego-corto", deJuego(pag) && pag !== "juego");
    if (deJuego(pag) || pag === "motores") $('.nav-item[data-pag="biblioteca"]').classList.add("activo");
    pintarPestanas();
    if (pag === "juego") resumen();
    if (pag === "mods") window.RexMods?.abrir(juego());
    if (pag === "celular") celular();
    if (pag === "actividad") actividad();
    if (pag === "sala") window.RexSala?.pintar();
    if (pag === "herramientas") window.RexHerramientas?.pintar(juego());
    if (pag === "monitor") { window.RexHerramientas?.montarPC(); window.RexHerramientas?.limite(); }
    if (pag === "ajustes") secciones();
    if (antes !== pag) $(".contenido").scrollTop = 0;
  }
  // abrirDetalle() también se usa para repintar: solo cambia de pantalla si el juego no estaba a la vista.
  function abiertoJuego(j) {
    $("#cjLuz").style.cssText = tapa(j);
    if (callado) return;
    if (!deJuego(ahora) || !document.body.classList.contains("con-juego")) ir("juego"); else if (ahora === "juego") resumen(); else if (ahora === "mods") window.RexMods?.abrir(j);
  }
  new MutationObserver(() => {
    if (!$("#detalle").hidden) return;
    document.body.classList.remove("con-juego");
    if (["juego", "rendimiento", "mods", "herramientas"].includes(ahora)) ir("biblioteca");
  }).observe($("#detalle"), { attributes: true, attributeFilter: ["hidden"] });
  $("#detCerrar").onclick = () => ir("biblioteca");

  /* ---------- celular y actividad: se montan al entrar ---------- */
  function celular() {
    const c = $("#celPanel"); if (c.dataset.listo) return; c.dataset.listo = 1;
    if (window.RexTelefono?.montar) RexTelefono.montar(c); else c.textContent = tr("Esta función no está disponible en esta copia de REX.");
  }
  let hist = null;
  function actividad() {
    if (hist) hist.recargar();
    else if (window.RexHistorial?.op) hist = RexHistorial.abrir({ ...RexHistorial.op, en: $("#actCambios") });
  }
  $$("#actSeg button").forEach(b => (b.onclick = () => {
    $$("#actSeg button").forEach(x => x.classList.toggle("activo", x === b)); moverSegmento();
    const v = b.dataset.v === "versiones"; $("#actCambios").hidden = v; $("#actVersiones").hidden = !v;
    if (v && window.RexActualizaciones) {
      const c = $("#actVersiones"); c.innerHTML = ""; RexActualizaciones.abrir(c); // se vuelve a pedir: puede haber salido una versión
      const cuerpo = c.querySelector(".rxa-cuerpo"); if (cuerpo && window.RexCrecimiento) { RexCrecimiento.montar(cuerpo); const h = cuerpo.querySelector(".rxh"), l = cuerpo.querySelector(".rxa-lista"); if (h && l) l.before(h); }
    }
  }));

  /* ---------- ajustes: una sección a la vez ---------- */
  let seccion = 0;
  // Deja lista la sección de Ajustes que tiene esa tarjeta; se ve al entrar en la página.
  function verAjuste(t) { const i = $$("#pag-ajustes > .tarjeta").filter(x => x.querySelector("h2")).indexOf(t); if (i >= 0) { seccion = i; secciones(); } }
  function secciones() {
    const pag = $("#pag-ajustes"), ts = [...pag.children].filter(x => x.matches(".tarjeta") && x.querySelector("h2"));
    let c = $("#ajSecc"); if (!c) { c = document.createElement("div"); c.id = "ajSecc"; c.className = "cj-pest"; ts[0].before(c); }
    if (seccion >= ts.length) seccion = 0;
    c.innerHTML = ts.map((t, i) => `<button data-s="${i}" aria-selected="${i === seccion}">${esc(t.querySelector("h2").firstChild.textContent.trim())}</button>`).join("");
    ts.forEach((t, i) => t.classList.toggle("fuera", i !== seccion));
    c.querySelectorAll("button").forEach(b => (b.onclick = () => { seccion = +b.dataset.s; secciones(); moverSegmento(); }));
  }

  /* ---------- traducir: tres formas en vez de una lista de servicios ---------- */
  let nube = "gemini";
  function modo(p) {
    const m = p === "ollama" || p === "local" ? p : "nube"; if (m === "nube") nube = p;
    $$("#trModos button").forEach(b => b.setAttribute("aria-pressed", String(b.dataset.m === m)));
    $("#proveedores").hidden = m !== "nube";
    requestAnimationFrame(moverSegmento);
  }
  $$("#trModos button").forEach(b => (b.onclick = () => elegirProv(b.dataset.m === "nube" ? nube : b.dataset.m)));
  modo(prov);

  /* ---------- «haciendo ahora» en Inicio ---------- */
  const h = document.createElement("div"); h.id = "iniHaciendo"; h.className = "tarjeta"; h.hidden = true; $("#rexInicio").after(h);
  h.innerHTML = `<div class="cj-fila"><span><svg viewBox="0 0 24 24"><path d="${IC.traducir}"/></svg></span><div><b></b><small></small></div><button class="boton sec">${esc(tr("Ver"))}</button></div><div class="barra"><i></i></div>`;
  h.querySelector("button").onclick = () => ir("traducir");
  new MutationObserver(() => {
    h.hidden = !trCorriendo; if (!trCorriendo) return;
    const j = JUEGOS.find(x => x.carpeta === trCarpeta), falta = $("#mEta").textContent;
    h.querySelector("b").textContent = `${tr("Traduciendo")} ${j?.nombre || trCarpeta.split(/[\\/]/).pop()}`;
    h.querySelector("small").textContent = $("#pct").textContent + (falta && falta !== "—" ? ` · ${tr("falta")} ${falta}` : "");
    h.querySelector("i").style.width = $("#pct").textContent.replace(/\s/g, "").replace(",", ".");
  }).observe($("#pct"), { childList: true, characterData: true, subtree: true });
  new MutationObserver(() => { if (!trCorriendo) h.hidden = true; }).observe($("#btnIniciar"), { attributes: true });

  document.addEventListener("click", e => { const m = $("#bibMas"); if (m.open && !e.target.closest("#bibMas > summary")) m.open = false; });
  window.RexLateral = { destino, alCambiar, abierto: abiertoJuego, modo, pestana, abrirPestana, verAjuste };
  pintarPestanas();
})();
