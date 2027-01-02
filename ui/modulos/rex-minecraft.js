// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Pantalla «Minecraft»: mods, texturas y shaders desde Modrinth (Java), trucos en tus mundos y paquetes de Bedrock.
(() => {
  "use strict";
  const tr = s => (window.RexIdioma?.t ? RexIdioma.t(s) : s);
  const E = s => esc(tr(s));
  const caja = $("#mcPanel"), puerta = $("#bibMinecraft");
  const CLASES = [["mod", "Mods"], ["textura", "Texturas"], ["shader", "Shaders"]];
  const MODOS = ["Supervivencia", "Creativo", "Aventura", "Espectador"], DIFS = ["Pacífico", "Fácil", "Normal", "Difícil"];
  let est = null, ver = "", tab = "mods", clase = "mod", texto = "", hallado = null, lista = [], ocupado = "", turno = 0;
  let mundos = null, ficha = null, cambios = null, busca = "", grupo = "";

  const ico = u => (u ? `<img src="${esc(u)}" alt="" loading="lazy">` : `<span class="mc-sin" aria-hidden="true">▦</span>`);
  const sw = (on, que, k) => `<button class="switch ${on ? "on" : ""}" role="switch" aria-checked="${on}" aria-label="${esc(que)}" ${k} ${ocupado ? "disabled" : ""}></button>`;
  const dis = () => (ocupado ? "disabled" : "");
  const cuantos = n => (n >= 1e6 ? `${(n / 1e6).toFixed(1).replace(".", ",")} ${tr("millones")}` : n >= 1e3 ? `${Math.round(n / 1e3)} ${tr("mil")}` : String(n || 0));
  const malo = e => aviso(String(e?.message || e), "var(--bad)");

  /* ---------- entrar ---------- */
  const hay = () => !!(est && (est.java || est.bedrock));
  async function mirar() {
    est = await invoke("mc_estado");
    if (!est.versiones.includes(ver)) ver = est.recomendada || "";
    if (!est.java && tab !== "bedrock") tab = "trucos";
    pintarPuerta();
  }
  // Apartado en «Juegos»: solo si hay Minecraft en este equipo.
  function pintarPuerta() {
    puerta.hidden = !hay();
    if (puerta.hidden) return;
    puerta.innerHTML = `<span class="mc-cubo" aria-hidden="true"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round"><path d="M12 2l9 5v10l-9 5-9-5V7z"/><path d="M3 7l9 5 9-5M12 12v10"/></svg></span>
      <div><b>Minecraft</b><small>${E(est.java ? "Mods, texturas y trucos para tus mundos" : "Paquetes y trucos para tus mundos")}</small></div>
      <button class="boton sec mini2" data-ver>${E(est.java ? "Mods y trucos" : "Trucos")}</button><button class="boton mini2" data-jugar>▶ ${E("Jugar")}</button>`;
    puerta.querySelector("[data-ver]").onclick = () => ir("minecraft");
    puerta.querySelector("[data-jugar]").onclick = jugar;
  }
  // Sin Java abre Bedrock.
  const jugar = () => invoke("mc_jugar", { version: est.java ? ver : "" }).then(() => aviso(tr("Abriendo Minecraft…"))).catch(malo);
  $("#mcAtras").onclick = () => ir("biblioteca");

  async function entrar() {
    if (!est) caja.innerHTML = `<div class="tarjeta"><p class="ayuda">${E("Buscando tu Minecraft…")}</p></div>`;
    try { await mirar(); } catch (e) { caja.innerHTML = `<div class="tarjeta"><p class="ayuda">${esc(String(e))}</p></div>`; return; }
    ficha = null; mundos = null; pintar(); cargarTab();
  }
  function cargarTab() {
    if (tab === "mods") { cargarLista(); if (!hallado) buscar(); }
    else cargarMundos();
  }

  /* ---------- mods ---------- */
  async function cargarLista() {
    if (!ver) return;
    try { lista = await invoke("mc_lista", { version: ver }); } catch (e) { lista = []; malo(e); }
    pintarPuestos(); if (hallado) pintarHallados();
  }
  async function buscar(mas) {
    if (!ver) return;
    const yo = ++turno;
    if (!mas) { hallado = null; pintarHallados(); }
    try {
      const r = await invoke("mc_buscar", { version: ver, tipo: clase, texto, desde: mas ? hallado.lista.length : 0 });
      if (yo !== turno) return;
      hallado = mas ? { ...r, lista: hallado.lista.concat(r.lista) } : r;
    } catch (e) { if (yo !== turno) return; hallado = { lista: hallado?.lista || [], total: 0, error: String(e) }; }
    pintarHallados();
  }
  // Todo lo que cambia archivos pasa por aquí: una cosa a la vez y la lista al día al terminar.
  async function hacer(que, fn) {
    if (ocupado) return;
    ocupado = que; pintar();
    try { await fn(); } catch (e) { malo(e); }
    finally { ocupado = ""; await mirar().catch(() => {}); pintar(); cargarLista(); }
  }
  const avisos = r => { if (r.avisos.length) aviso(r.avisos.join(" "), "var(--warn)"); };
  const instalar = (h) => hacer(tr("Instalando…"), async () => {
    const r = await invoke("mc_instalar", { version: ver, proyecto: h.proyecto, tipo: clase });
    avisos(r);
    if (r.puestos.length) aviso(`${tr("Listo:")} ${r.puestos.join(", ")}${clase === "textura" ? ". " + tr("Enciéndela abajo, en «Lo que tienes puesto».") : clase === "shader" ? ". " + tr("Dentro del juego pulsa la tecla O para elegirlo.") : ""}`);
  });
  const masFps = () => hacer(tr("Poniendo los mods para más FPS…"), async () => { const r = await invoke("mc_fps", { version: ver }); avisos(r); aviso(r.puestos.length ? `${tr("Listo:")} ${r.puestos.join(", ")}` : tr("Ya los tenías puestos.")); });
  const actualizar = () => hacer(tr("Buscando versiones nuevas…"), async () => { const r = await invoke("mc_actualizar", { version: ver }); avisos(r); aviso(r.puestos.length ? `${tr("Actualizado:")} ${r.puestos.join(", ")}` : tr("Ya estaba todo al día.")); });
  async function encender(p, si) {
    if (!si && p.lo_usan.length && !await RexDialogo.preguntar({ titulo: `${tr("¿Apagar")} «${p.titulo}»?`, texto: `${tr("Lo necesitan:")} ${p.lo_usan.join(", ")}. ${tr("Sin él, Minecraft no va a abrir: apágalos también.")}`, si: tr("Apagar"), no: tr("Cancelar") })) return;
    hacer(tr("Cambiando…"), async () => { const m = await invoke("mc_encender", { version: ver, proyecto: p.proyecto, si }); if (m) aviso(m, "var(--warn)"); });
  }
  async function quitar(p) {
    const texto = [p.lo_usan.length ? `${tr("Lo necesitan:")} ${p.lo_usan.join(", ")}. ${tr("Sin él, Minecraft no va a abrir.")}` : "", p.sobran.length ? `${tr("También se puede quitar lo que solo usaba esto:")} ${p.sobran.join(", ")}.` : ""].filter(Boolean).join("\n\n");
    const o = { titulo: `${tr("¿Quitar")} «${p.titulo}»?`, texto, si: tr(p.sobran.length ? "Quitar todo" : "Quitar"), otro: p.sobran.length ? tr("Solo este") : null, no: tr("Cancelar"), peligro: true };
    const r = await RexDialogo.preguntar(o);
    if (r) hacer(tr("Quitando…"), () => invoke("mc_quitar", { version: ver, proyecto: p.proyecto, dependencias: r === true }));
  }
  async function agregar() {
    const r = await TAURI.dialog.open({ title: tr("Elige el archivo que descargaste"), filters: [{ name: "Minecraft", extensions: ["jar", "zip"] }] });
    if (r) hacer(tr("Poniendo…"), async () => aviso(`${tr("Listo:")} ${await invoke("mc_archivo", { version: ver, ruta: r })}`));
  }

  /* ---------- trucos ---------- */
  async function cargarMundos() {
    try { mundos = await invoke("mc_mundos"); } catch (e) { mundos = []; malo(e); }
    pintar();
  }
  async function abrirMundo(ruta) {
    try {
      ficha = await invoke("mc_mundo_ver", { ruta });
      cambios = { reglas: {}, poderes: {}, objetos: [] }; busca = ""; grupo = "";
    } catch (e) { ficha = null; malo(e); }
    pintar(); $(".contenido").scrollTop = 0;
  }
  const pendientes = () => Object.keys(cambios).reduce((n, k) => n + (k === "objetos" ? cambios.objetos.length : k === "reglas" || k === "poderes" ? Object.keys(cambios[k]).length : 1), 0);
  // Un valor igual al que ya tiene el mundo no cuenta como cambio.
  function poner(k, v, antes, dentro) {
    const o = dentro ? cambios[dentro] : cambios;
    if (v === antes) delete o[k]; else o[k] = v;
    pintar();
  }
  async function guardar() {
    if (ocupado || !pendientes()) return;
    ocupado = tr("Guardando…"); pintar();
    const ruta = ficha.ruta;
    try {
      const h = await invoke("mc_mundo_cambiar", { ruta, cambios });
      aviso(h.length ? `${tr("Hecho:")} ${h.join(", ")}. ${tr("Puedes deshacerlo en Actividad.")}` : tr("No había nada que cambiar."));
      ocupado = ""; await abrirMundo(ruta);
    } catch (e) { ocupado = ""; malo(e); await abrirMundo(ruta); }
  }
  async function bedrock() {
    const r = await TAURI.dialog.open({ title: tr("Elige el paquete o mundo"), filters: [{ name: "Minecraft Bedrock", extensions: ["mcpack", "mcaddon", "mcworld", "mctemplate"] }] });
    if (r) invoke("mc_bedrock_abrir", { ruta: r }).then(() => aviso(tr("Minecraft lo está importando."))).catch(malo);
  }

  /* ---------- pantalla ---------- */
  function pintar() {
    if (!est) return;
    const foco = caja.contains(document.activeElement) ? document.activeElement.id : "";
    const tabs = [est.java && ["mods", "Mods y texturas"], ["trucos", "Trucos"], est.bedrock && ["bedrock", "Bedrock"]].filter(Boolean);
    caja.innerHTML = `<div class="mc-tabs" role="tablist">${tabs.map(([id, n]) => `<button role="tab" aria-selected="${tab === id}" class="${tab === id ? "on" : ""}" data-tab="${id}">${E(n)}</button>`).join("")}</div>
      ${tab === "mods" ? pMods() : tab === "trucos" ? pTrucos() : pBedrock()}`;
    const c = (s, fn) => caja.querySelectorAll(s).forEach(b => (b.onclick = () => fn(b.dataset, b)));
    c("[data-tab]", d => { tab = d.tab; ficha = null; pintar(); cargarTab(); });
    if (tab === "mods") enlazarMods(c); else if (tab === "trucos") enlazarTrucos(c); else { c("[data-paquete]", bedrock); c("[data-mundo]", d => { tab = "trucos"; abrirMundo(d.mundo); }); }
    if (foco) $("#" + foco)?.focus();
  }

  function pMods() {
    if (!ver) return `<div class="tarjeta"><h2>${E("Abre Minecraft una vez")}</h2><p class="ayuda">${E("Juega una vez desde el lanzador oficial y vuelve aquí para ponerle mods.")}</p></div>`;
    return `<div class="tarjeta">
        <div class="mc-cab">
          <label>${E("Tu Minecraft")} <select id="mcVer" ${dis()}>${est.versiones.map(v => `<option ${v === ver ? "selected" : ""}>${esc(v)}</option>`).join("")}</select></label>
          <button class="boton mc-fps" data-fps ${dis()}>⚡ ${E("Más FPS")}</button>
          <div class="mc-jugar"><button class="boton" data-jugar ${dis()}>▶ ${E("Jugar")}</button><small>${E("En el lanzador elige")} «REX ${esc(ver)} ${E("con mods")}»</small></div>
        </div>
        ${ocupado ? `<p class="mc-ocupado" role="status">${esc(ocupado)}</p>` : ""}
        ${est.lanzador_abierto ? `<p class="mods-aviso">${E("Tienes el lanzador de Minecraft abierto. Ciérralo antes de poner mods por primera vez.")}</p>` : ""}
        ${est.ajenos.length ? `<p class="mods-aviso">${E("También hay mods puestos a mano; Minecraft los va a cargar junto con los de REX:")} ${est.ajenos.slice(0, 6).map(esc).join(", ")}</p>` : ""}
      </div>
      <div class="tarjeta"><h2>${E("Lo que tienes puesto")}</h2><div id="mcPuestos"></div></div>
      <div class="tarjeta"><h2>${E("Agregar más")}</h2>
        <div class="mc-buscar"><div class="mc-clases">${CLASES.map(([id, n]) => `<button class="chip ${clase === id ? "on" : ""}" data-clase="${id}" aria-pressed="${clase === id}">${E(n)}</button>`).join("")}</div>
          <input id="mcTexto" class="entrada" type="search" placeholder="${E("Escribe lo que buscas…")}" value="${esc(texto)}">
          <button class="boton sec" data-archivo ${dis()}>${E("Ya lo descargué")}</button></div>
        <div id="mcHallados"></div></div>`;
  }
  function pintarPuestos() {
    const c = $("#mcPuestos"); if (!c) return;
    c.innerHTML = !lista.length ? `<p class="ayuda">${E("Todavía nada. Empieza con «Más FPS» o busca abajo.")}</p>`
      : `<ul class="mc-puestos">${lista.map((p, i) => `<li class="${p.activo === false ? "mc-off" : ""}">${ico(p.icono)}
          <div><b>${esc(p.titulo)}</b><small>${E(p.tipo === "textura" ? "Textura" : p.tipo === "shader" ? "Shader" : "Mod")}${p.numero ? " · " + esc(p.numero) : ""}${p.propio ? "" : " · " + E("lo necesita otro")}${p.tipo === "shader" ? " · " + E("elígelo en el juego con la tecla O") : ""}</small>
          ${p.falta ? `<small class="prep-ojo">${E("El archivo ya no está. Quítalo y vuelve a instalarlo.")}</small>` : ""}</div>
          <button class="boton sec mini2" data-quitar="${i}" ${dis()}>${E("Quitar")}</button>
          ${p.activo === null || p.falta ? "<span></span>" : sw(p.activo, p.titulo, `data-si="${i}"`)}</li>`).join("")}</ul>
        ${lista.some(p => p.de_internet) ? `<div class="botones"><button class="boton sec" data-actualizar ${dis()}>${E("Actualizar todo")}</button></div>` : ""}`;
    c.querySelectorAll("[data-quitar]").forEach(b => (b.onclick = () => quitar(lista[b.dataset.quitar])));
    c.querySelectorAll("[data-si]").forEach(b => (b.onclick = () => { const p = lista[b.dataset.si]; encender(p, !p.activo); }));
    c.querySelector("[data-actualizar]")?.addEventListener("click", actualizar);
  }
  function pintarHallados() {
    const c = $("#mcHallados"); if (!c) return;
    if (!hallado) { c.innerHTML = `<p class="ayuda">${E("Buscando…")}</p>`; return; }
    const ya = new Set(lista.map(p => p.proyecto));
    c.innerHTML = `${hallado.error ? `<p class="mods-aviso">${esc(hallado.error)}</p>` : ""}
      ${!hallado.lista.length && !hallado.error ? `<p class="ayuda">${E("No encontré nada para tu versión. Prueba con otras palabras (en inglés suele salir más).")}</p>` : ""}
      <div class="mc-rejilla">${hallado.lista.map((h, i) => `<article>${ico(h.icono)}<div><b>${esc(h.titulo)}</b><p>${esc(h.texto)}</p><small>${cuantos(h.descargas)} ${E("descargas")}</small></div>
        ${ya.has(h.proyecto) ? `<strong class="etiqueta e-ok">${E("Puesto")}</strong>` : `<button class="boton mini2" data-instalar="${i}" ${dis()}>${E("Instalar")}</button>`}</article>`).join("")}</div>
      ${hallado.lista.length < hallado.total ? `<div class="botones"><button class="boton sec" data-mas>${E("Ver más")}</button></div>` : ""}`;
    c.querySelectorAll("[data-instalar]").forEach(b => (b.onclick = () => instalar(hallado.lista[b.dataset.instalar])));
    c.querySelector("[data-mas]")?.addEventListener("click", () => buscar(true));
  }
  function enlazarMods(c) {
    const s = $("#mcVer"); if (!s) return;
    s.onchange = () => { ver = s.value; hallado = null; lista = []; pintar(); cargarLista(); buscar(); };
    const i = $("#mcTexto"); let espera;
    i.oninput = () => { texto = i.value; clearTimeout(espera); espera = setTimeout(() => buscar(), 450); };
    c("[data-fps]", masFps); c("[data-jugar]", jugar); c("[data-archivo]", agregar);
    c("[data-clase]", d => { clase = d.clase; hallado = null; pintar(); buscar(); });
    pintarPuestos(); pintarHallados();
  }

  function pTrucos() {
    const nota = `<p class="mc-nota">${E("Solo para tus mundos. En servidores REX no hace nada: ahí los trucos pueden costarte un baneo.")}</p>`;
    if (!ficha) {
      if (!mundos) return `${nota}<div class="tarjeta"><p class="ayuda">${E("Buscando tus mundos…")}</p></div>`;
      if (!mundos.length) return `${nota}<div class="tarjeta"><h2>${E("Aún no hay mundos")}</h2><p class="ayuda">${E("Crea un mundo en Minecraft, sal y vuelve aquí.")}</p></div>`;
      return `<p class="ayuda">${E("Elige el mundo que quieres cambiar.")}</p>${nota}<div class="mc-mundos">${mundos.map(mundo).join("")}</div>`;
    }
    const f = ficha, j = f.jugador, k = cambios;
    const val = (x, d) => (x === undefined ? d : x);
    const op = (id, nombres, actual) => `<div class="mc-op">${nombres.map((n, i) => `<button class="chip ${val(k[id], actual) === i ? "on" : ""}" aria-pressed="${val(k[id], actual) === i}" data-op="${id}" data-v="${i}">${E(n)}</button>`).join("")}</div>`;
    const fila = (t, que, extra = "") => `<div class="mc-fila"><span>${E(t)}${extra}</span>${que}</div>`;
    const marca = (id, t) => `<button class="boton ${k[id] ? "" : "sec"} mini2" data-marca="${id}" aria-pressed="${!!k[id]}">${k[id] ? "✓ " : ""}${E(t)}</button>`;
    return `<div class="mc-volver"><button class="boton sec mini2" data-volver>← ${E("Mis mundos")}</button><h2>${esc(f.nombre)}</h2></div>${nota}
      ${f.abierto ? `<div class="mods-aviso mods-act"><span>${E("Este mundo está abierto en Minecraft. Sal al menú principal y avísame.")}</span><button class="boton mini2" data-cerrado>${E("Ya lo cerré")}</button></div>` : ""}
      ${f.avisos.map(a => `<p class="mods-aviso">${E(a)}</p>`).join("")}
      <div class="tarjeta"><h2>${E("El mundo")}</h2>
        ${fila("Trucos con comandos", sw(val(k.trucos, f.trucos), tr("Trucos con comandos"), "data-trucos"))}
        ${f.modo !== null ? fila("Modo", op("modo", f.edicion === "bedrock" ? MODOS.slice(0, 3) : MODOS, f.modo)) : ""}
        ${f.dificultad !== null ? fila("Dificultad", op("dificultad", DIFS, f.dificultad)) : ""}
        ${fila("Extremo (una sola vida)", sw(val(k.extremo, f.extremo), tr("Extremo"), "data-extremo"))}
        ${f.hora || f.clima ? `<div class="botones">${f.hora ? `<button class="boton ${k.hora === "dia" ? "" : "sec"} mini2" data-hora="dia">${E("De día")}</button><button class="boton ${k.hora === "noche" ? "" : "sec"} mini2" data-hora="noche">${E("De noche")}</button>` : ""}${f.clima ? marca("sol", "Quitar la lluvia") : ""}</div>` : ""}
      </div>
      ${f.reglas.length ? `<div class="tarjeta"><h2>${E("Reglas")}</h2><div class="mc-dos">${f.reglas.map(r => fila(r.nombre, sw(val(k.reglas[r.id], r.valor), tr(r.nombre), `data-regla="${esc(r.id)}"`))).join("")}</div></div>` : ""}
      ${j ? `<div class="tarjeta"><h2>${E("Tu jugador")}</h2>
        ${fila("Nivel", `<input id="mcNivel" class="entrada mc-num" type="number" min="0" max="10000" value="${val(k.nivel, j.nivel)}">`)}
        <div class="botones">${marca("curar", "Curarme")}</div>
        <h3>${E("Poderes")}</h3><p class="ayuda">${E("Beber leche los quita.")}</p>
        <div class="mc-dos">${j.poderes.map(p => fila(p.nombre, sw(val(k.poderes[p.id], p.puesto), tr(p.nombre), `data-poder="${esc(p.id)}"`))).join("")}</div></div>
        ${j.huecos ? `<div class="tarjeta"><h2>${E("Dar objetos")}</h2><p class="ayuda">${E("Casillas libres:")} ${j.huecos}</p>
          <div class="mc-buscar"><input id="mcObj" class="entrada" type="search" placeholder="${E("Nombre del objeto…")}" value="${esc(busca)}">
            <select id="mcGrupo"><option value="">${E("Todos los grupos")}</option>${[...new Set(j.objetos.map(o => o.grupo))].map(g => `<option value="${esc(g)}" ${g === grupo ? "selected" : ""}>${E(g)}</option>`).join("")}</select></div>
          <div id="mcObjetos" class="mc-objetos"></div>
          ${k.objetos.length ? `<ul class="mc-pedidos">${k.objetos.map((p, i) => { const o = j.objetos.find(x => x.id === p.id); return `<li><b>${esc(tr(o.nombre))}</b>
            <input class="entrada mc-num" type="number" min="1" max="${o.junta * 36}" value="${p.cantidad}" data-cant="${i}" aria-label="${E("Cantidad")}">
            ${o.encantable ? `<label><input type="checkbox" data-enc="${i}" ${p.encantado ? "checked" : ""}> ${E("Encantado")}</label>` : "<span></span>"}
            <button class="boton sec mini2" data-fuera="${i}">${E("Quitar")}</button></li>`; }).join("")}</ul>` : ""}</div>` : ""}` : ""}
      <div class="mc-guardar"><span role="status">${ocupado ? esc(ocupado) : pendientes() ? `${pendientes()} ${E("cambios sin guardar")}` : E("Cambia lo que quieras y guarda.")}</span>
        <button class="boton" data-guardar ${!pendientes() || f.abierto || ocupado ? "disabled" : ""}>${E("Guardar cambios")}</button></div>`;
  }
  const mundo = m => `<button class="mc-mundo" data-mundo="${esc(m.ruta)}">${ico(m.icono)}<span><b>${esc(m.nombre)}</b><small>${m.edicion === "bedrock" ? "Bedrock" : "Java"} ${esc(m.version)}${m.modo !== null ? " · " + E(MODOS[m.modo] || "") : ""}</small></span></button>`;
  function pintarObjetos() {
    const c = $("#mcObjetos"); if (!c) return;
    const q = busca.trim().toLowerCase(), todos = ficha.jugador.objetos.filter(o => (!grupo || o.grupo === grupo) && (!q || tr(o.nombre).toLowerCase().includes(q) || o.id.includes(q.replace(/ /g, "_"))));
    c.innerHTML = todos.slice(0, 40).map(o => `<button class="chip ${cambios.objetos.some(p => p.id === o.id) ? "on" : ""}" data-obj="${esc(o.id)}">${esc(tr(o.nombre))}</button>`).join("")
      + (todos.length > 40 ? `<small>${E("Escribe para ver más.")}</small>` : todos.length ? "" : `<small>${E("No hay ninguno con ese nombre.")}</small>`);
    c.querySelectorAll("[data-obj]").forEach(b => (b.onclick = () => {
      const o = ficha.jugador.objetos.find(x => x.id === b.dataset.obj), i = cambios.objetos.findIndex(p => p.id === o.id);
      if (i >= 0) cambios.objetos.splice(i, 1); else cambios.objetos.push({ id: o.id, cantidad: o.junta, encantado: false });
      pintar();
    }));
  }
  function enlazarTrucos(c) {
    c("[data-mundo]", d => abrirMundo(d.mundo));
    if (!ficha) return;
    const f = ficha, j = f.jugador, k = cambios, ahora = (x, d) => (x === undefined ? d : x);
    c("[data-volver]", () => { ficha = null; pintar(); });
    c("[data-cerrado]", () => abrirMundo(f.ruta));
    c("[data-trucos]", () => poner("trucos", !ahora(k.trucos, f.trucos), f.trucos));
    c("[data-extremo]", () => poner("extremo", !ahora(k.extremo, f.extremo), f.extremo));
    c("[data-op]", d => poner(d.op, +d.v, f[d.op]));
    c("[data-hora]", d => poner("hora", k.hora === d.hora ? undefined : d.hora));
    c("[data-marca]", d => poner(d.marca, k[d.marca] ? undefined : true));
    c("[data-regla]", d => { const r = f.reglas.find(x => x.id === d.regla); poner(r.id, !ahora(k.reglas[r.id], r.valor), r.valor, "reglas"); });
    c("[data-poder]", d => { const p = j.poderes.find(x => x.id === d.poder); poner(p.id, !ahora(k.poderes[p.id], p.puesto), p.puesto, "poderes"); });
    c("[data-fuera]", d => { k.objetos.splice(+d.fuera, 1); pintar(); });
    c("[data-guardar]", guardar);
    const n = $("#mcNivel"); if (n) n.onchange = () => poner("nivel", n.value === "" ? undefined : Math.max(0, Math.min(10000, Math.round(+n.value))), j.nivel);
    caja.querySelectorAll("[data-cant]").forEach(x => (x.onchange = () => { x.value = k.objetos[x.dataset.cant].cantidad = Math.max(1, Math.min(+x.max, Math.round(+x.value) || 1)); }));
    caja.querySelectorAll("[data-enc]").forEach(x => (x.onchange = () => { k.objetos[x.dataset.enc].encantado = x.checked; }));
    const b = $("#mcObj"), g = $("#mcGrupo");
    if (b) { b.oninput = () => { busca = b.value; pintarObjetos(); }; g.onchange = () => { grupo = g.value; pintarObjetos(); }; pintarObjetos(); }
  }

  function pBedrock() {
    const m = (mundos || []).filter(x => x.edicion === "bedrock");
    return `<div class="tarjeta"><h2>${E("Agregar un paquete o un mundo")}</h2><p class="ayuda">${E("Baja el archivo (.mcpack, .mcaddon, .mcworld o .mctemplate) y elígelo aquí: Minecraft lo importa solo.")}</p>
        <div class="botones"><button class="boton" data-paquete>＋ ${E("Elegir archivo")}</button></div></div>
      ${m.length ? `<h2>${E("Tus mundos de Bedrock")}</h2><div class="mc-mundos">${m.map(mundo).join("")}</div>` : ""}`;
  }

  // Abrir directo en una pestaña (lo usa el buscador).
  function en(t) { tab = t; if (est) { ficha = null; pintar(); cargarTab(); } }
  window.RexMinecraft = { entrar, hay, en };
  if (TAURI) setTimeout(() => mirar().catch(() => {}), 2500);
})();
