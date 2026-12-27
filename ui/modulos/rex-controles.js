// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Controles a gusto: la pantalla para elegir con qué se juega, un estilo y cada tecla (consolas), y qué tecla
// recibe cada juego de PC. La usan la app (ventana) y el panel encima del juego (dentro de una pestaña).
// Rust: controles_leer / controles_guardar. Datos y plantillas: rex-controles-datos.js.
(function (root) {
  "use strict";
  const D = root.RexControlesDatos;
  const T = () => root.__TAURI__;
  const invoke = (c, a) => (root.rexInvoke || T().core.invoke)(c, a);
  const tr = s => root.RexIdioma?.t?.(s) ?? s;
  /** Texto con huecos: se traduce la frase y después se llenan. */
  const con = (s, v) => tr(s).replace(/\{(\w+)\}/g, (_, k) => v[k]);
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const igual = (a, b) => JSON.stringify(a) === JSON.stringify(b);
  const copia = x => JSON.parse(JSON.stringify(x));
  const tecla = e => `<kbd data-no-traducir>${esc(tr(D.nombre(e)))}</kbd>`;
  const esWindows = () => /Windows/i.test(navigator.userAgent);
  const avisarApp = t => (root.aviso ? root.aviso(t) : undefined);

  const leerClave = clave => invoke("controles_leer", { clave });
  const guardarClave = (clave, perfil) => invoke("controles_guardar", { clave, perfil });
  /** El perfil que manda para ese juego (el suyo o el de la consola), o null. */
  async function leer(consola, id) {
    try { return (id ? await leerClave("juego:" + id) : null) || (await leerClave("consola:" + consola)) || null; } catch { return null; }
  }

  /* ---------------- dibujos ---------------- */
  const DIBUJO = {
    teclado: '<svg viewBox="0 0 96 56" aria-hidden="true"><rect x="3" y="8" width="90" height="40" rx="7"/><path d="M14 19h6M28 19h6M42 19h6M56 19h6M70 19h12M14 29h10M32 29h6M46 29h6M60 29h6M74 29h8M24 39h48"/></svg>',
    raton: '<svg viewBox="0 0 96 56" aria-hidden="true"><rect x="3" y="14" width="56" height="30" rx="6"/><path d="M12 23h5M25 23h5M38 23h5M12 35h38"/><rect x="66" y="6" width="26" height="44" rx="13"/><path d="M79 6v18M66 24h26M79 12v6"/></svg>',
    mando: '<svg viewBox="0 0 96 56" aria-hidden="true"><path d="M24 10h48c14 0 24 36 13 39-8 2-12-11-20-11H31c-8 0-12 13-20 11C0 46 10 10 24 10z"/><path d="M24 24h14M31 17v14"/><circle cx="66" cy="19" r="2.5"/><circle cx="73" cy="26" r="2.5"/><circle cx="59" cy="26" r="2.5"/></svg>',
  };
  const CON = [["teclado", "Teclado", "Solo las teclas."], ["raton", "Teclado y ratón", "Los clics también son botones."], ["mando", "Mando", "USB o Bluetooth."]];

  /* ---------------- la pantalla abierta ---------------- */
  let abierta = null; // { capa, ed }
  let capturando = null; // { acepta(entrada), mando }
  const callarMando = si => root.RexMando?.callar(si);

  /** Espera la próxima tecla, clic, rueda o botón del mando. */
  function capturar(donde, { mando, texto, escVale }) {
    soltarCaptura();
    const c = document.createElement("div");
    c.className = "rxc-captura";
    c.innerHTML = `<div role="alertdialog" aria-modal="true" aria-label="${esc(tr("Esperando"))}" tabindex="-1">
      <b>${esc(texto)}</b><p>${esc(tr(mando ? "Aprieta el botón del mando que quieras." : "Aprieta la tecla, el clic o la rueda que quieras."))}</p>
      <p class="rxc-mal" role="status"></p><button type="button" class="boton sec">${esc(tr("Cancelar"))}${escVale ? "" : " (Esc)"}</button></div>`;
    donde.append(c);
    c.querySelector("[tabindex]").focus();
    return new Promise(res => {
      const fin = v => { capturando = null; clearInterval(reloj); callarMando(false); c.remove(); res(v); };
      c.querySelector("button").onclick = () => fin(null);
      const antes = new Set(apretadosMando());
      const reloj = setInterval(() => {
        const ahora = apretadosMando();
        for (const b of antes) if (!ahora.includes(b)) antes.delete(b);
        const n = ahora.find(b => !antes.has(b));
        if (n !== undefined && mando) fin("Pad" + n);
      }, 40);
      callarMando(true);
      capturando = { mando, escVale, fin, decir: t => { c.querySelector(".rxc-mal").textContent = tr(t); }, capa: c };
    });
  }
  const soltarCaptura = () => capturando?.fin(null);
  const apretadosMando = () => [...(navigator.getGamepads?.() || [])].filter(Boolean).flatMap(g => g.buttons.map((b, i) => (b.pressed ? i : -1)).filter(i => i >= 0));
  function llega(e) {
    if (capturando.mando) return capturando.decir("Para esto usa un botón del mando.");
    capturando.fin(e);
  }
  let tragar = 0;
  const enBoton = e => capturando && e.target.closest?.(".rxc-captura button");

  addEventListener("keydown", e => {
    if (capturando) {
      e.preventDefault(); e.stopImmediatePropagation();
      if (e.code === "Escape" && !capturando.escVale) return capturando.fin(null);
      if (!e.repeat) llega(e.code);
      return;
    }
    if (e.key === "Escape" && abierta) { e.preventDefault(); e.stopImmediatePropagation(); abierta.ed.cerrar(); }
  }, true);
  for (const t of ["mousedown", "mouseup", "click", "auxclick", "contextmenu"]) addEventListener(t, e => {
    if (enBoton(e)) return;
    if (!capturando) {
      // El clic que se usó para elegir no debe además pulsar lo que había debajo.
      if (t === "mousedown") tragar = 0; else if (Date.now() < tragar) { e.preventDefault(); e.stopImmediatePropagation(); }
      return;
    }
    e.preventDefault(); e.stopImmediatePropagation();
    if (t === "mousedown" && e.button <= 2) { tragar = Date.now() + 700; llega("Raton" + e.button); }
  }, true);
  addEventListener("wheel", e => { if (capturando) { e.preventDefault(); if (e.deltaY) llega(e.deltaY < 0 ? "RuedaArriba" : "RuedaAbajo"); } }, { capture: true, passive: false });

  /* ---------------- «Pruébalo»: lo que se aprieta se enciende ---------------- */
  function probador(sitio) {
    const teclas = new Set(), raton = new Map();
    const zona = () => sitio.querySelector(".rxc-prueba");
    const pintar = () => {
      const ya = new Set([...teclas, ...raton.keys(), ...apretadosMando().map(n => "Pad" + n)]);
      for (const el of sitio.querySelectorAll("[data-e]")) el.classList.toggle("on", el.dataset.e.split(" ").some(x => x && ya.has(x)));
      const t = zona()?.querySelector("span");
      if (t) { const s = [...ya].map(x => tr(D.nombre(x))).join(" + "); if (t.textContent !== s) t.textContent = s; }
    };
    const toque = (e, ms = 250) => { clearTimeout(raton.get(e)); raton.set(e, ms ? setTimeout(() => { raton.delete(e); pintar(); }, ms) : 0); pintar(); };
    const abajo = e => { if (!capturando) { teclas.add(e.code); pintar(); } };
    const arriba = e => { teclas.delete(e.code); pintar(); };
    const fuera = () => { teclas.clear(); raton.clear(); pintar(); };
    // El ratón solo dentro de la zona de prueba: fuera de ella los clics son de la pantalla.
    const clic = e => { if (e.target.closest?.(".rxc-prueba") && e.button <= 2) { e.preventDefault(); toque("Raton" + e.button, e.type === "mousedown" ? 0 : 250); } };
    const rueda = e => { if (e.target.closest?.(".rxc-prueba") && e.deltaY) { e.preventDefault(); toque(e.deltaY < 0 ? "RuedaArriba" : "RuedaAbajo"); } };
    addEventListener("keydown", abajo, true); addEventListener("keyup", arriba, true); addEventListener("blur", fuera);
    sitio.addEventListener("mousedown", clic); sitio.addEventListener("mouseup", clic);
    sitio.addEventListener("contextmenu", e => { if (e.target.closest(".rxc-prueba")) e.preventDefault(); });
    sitio.addEventListener("wheel", rueda, { passive: false });
    let antes = "", callado = false;
    const reloj = setInterval(() => {
      const b = apretadosMando(), s = b.join();
      if (s !== antes) { antes = s; pintar(); }
      // Con la zona de prueba elegida, el mando no mueve la pantalla; Select y Start la sueltan.
      const enZona = !!document.activeElement?.closest?.(".rxc-prueba");
      if (enZona && b.includes(8) && b.includes(9)) document.activeElement.blur();
      if (!capturando && enZona !== callado) { callado = enZona; callarMando(enZona); }
    }, 60);
    return () => { clearInterval(reloj); if (callado) callarMando(false); removeEventListener("keydown", abajo, true); removeEventListener("keyup", arriba, true); removeEventListener("blur", fuera); };
  }

  /* ---------------- editor de consola ---------------- */
  /** `sitio`: dónde se dibuja. `op`: {consola, id, nombre, elegir, directo (se guarda solo), alCerrar}. */
  function editorConsola(sitio, op) {
    let c = op.consola, p, base, hay = {}, solo = false, nota = "", saliendo = false, listo = false, fallo = "", turno = 0;

    async function cargar() {
      const mio = ++turno;
      let juego = null, consola = null;
      try {
        [juego, consola] = await Promise.all([op.id ? leerClave("juego:" + op.id) : null, leerClave("consola:" + c)]);
        fallo = "";
      } catch (e) { fallo = String(e); }
      if (mio !== turno) return;
      hay = { juego: !!juego, consola: !!consola };
      solo = !!juego;
      p = D.completo(c, juego || consola);
      base = copia(p);
      listo = true;
      pintar();
    }
    const sucio = () => listo && !igual(p, base);
    const donde = () => (solo && op.id ? "juego:" + op.id : "consola:" + c);

    async function guardar() {
      try {
        await guardarClave(donde(), p);
        // «Para todos»: el perfil propio de este juego ya no debe mandar.
        if (!solo && op.id && hay.juego) await guardarClave("juego:" + op.id, null);
      } catch (e) { nota = String(e); pintar(); return false; }
      hay = { juego: solo || (hay.juego && !op.id), consola: solo ? hay.consola : true };
      base = copia(p);
      nota = tr("✓ Guardado");
      root.dispatchEvent(new CustomEvent("rex:controles"));
      pintar();
      return true;
    }
    async function deSiempre() {
      try {
        await guardarClave(donde(), null);
        if (!solo && op.id && hay.juego) await guardarClave("juego:" + op.id, null);
      } catch (e) { nota = String(e); return pintar(); }
      await cargar();
      nota = tr("✓ Volvieron los de siempre");
      root.dispatchEvent(new CustomEvent("rex:controles"));
      pintar();
    }
    function cambiar(n) { p = n; nota = ""; pintar(); if (op.directo) guardar(); }

    function usar(id) { cambiar(D.plantilla(c, id, p)); }
    function elegirCon(x) {
      if (x === p.con) return;
      const n = D.plantilla(c, { teclado: "futbol", raton: "accion", mando: "mando" }[x], p);
      cambiar(n);
    }

    /** Pone `e` en la acción `a`, hueco `i`. Lo que ya usaba `e` se queda con la tecla de antes. */
    function asignar(a, i, e, mapa) {
      const t = copia(p[mapa]);
      const antes = (t[a] || [])[i];
      if (e === antes) return;
      const mia = t[a] || [];
      if (mia.includes(e)) { nota = con("«{t}» ya estaba en este botón", { t: tr(D.nombre(e)) }); return pintar(); }
      // PS1: si la cruz y la palanca van juntas (WASD), se cambian juntas.
      const juntas = [a];
      const hermana = D.CRUZ.includes(a) ? "li_" + a : null;
      if (hermana && t[hermana] && igual(t[hermana], mia)) juntas.push(hermana);
      let quitada = "";
      for (const [otra, lista] of Object.entries(t)) {
        const k = lista.indexOf(e);
        if (juntas.includes(otra) || k < 0) continue;
        if (antes && !lista.includes(antes)) lista[k] = antes; else lista.splice(k, 1);
        quitada ||= otra;
      }
      for (const j of juntas) { const l = [...(t[j] || [])]; l[Math.min(i, l.length)] = e; t[j] = l; }
      cambiar({ ...p, plantilla: "propia", [mapa]: t });
      if (quitada) {
        const v = { t: tr(D.nombre(e)), o: tr(D.nombreAccion(c, quitada)), a: antes ? tr(D.nombre(antes)) : "" };
        nota = antes ? con("«{t}» estaba en {o}: se cambiaron, ahora {o} es «{a}»", v) : con("«{t}» estaba en {o}: se la quité", v);
        pintar();
      }
    }
    async function pedir(a, i) {
      const mando = p.con === "mando";
      for (;;) {
        const promesa = capturar(sitio, { mando, texto: tr(D.nombreAccion(c, a)) });
        const cap = capturando;
        const e = await promesa;
        if (!e || !cap) return;
        if (mando) return asignar(a, i, e, "mando");
        if (D.RESERVADAS.includes(e)) { nota = con("«{t}» es de REX mientras juegas: elige otra", { t: D.nombre(e) }); pintar(); return; }
        if (!D.conocida(e)) { nota = tr("Esa tecla no se puede usar"); pintar(); return; }
        if (/^R(aton|ueda)/.test(e) && c === "nds") { nota = tr("En DS el ratón es el lápiz"); pintar(); return; }
        if (/^R(aton|ueda)/.test(e) && p.con !== "raton") p = { ...p, con: "raton" };
        return asignar(a, i, e, "teclas");
      }
    }
    function quitar(a, i) {
      const mapa = p.con === "mando" ? "mando" : "teclas", t = copia(p[mapa]);
      t[a].splice(i, 1);
      cambiar({ ...p, plantilla: "propia", [mapa]: t });
    }

    /* ---- pintar ---- */
    const boton = (a, extra = "") => {
      const mapa = p.con === "mando" ? p.mando : p.teclas, l = mapa[a] || [];
      const fijo = p.con === "mando" && /^l[id]_/.test(a);
      const e = fijo ? "" : l.join(" ");
      const nombre = tr(D.nombreAccion(c, a));
      return `<div class="rxc-b ${extra}" data-e="${esc(e)}" data-acc="${a}">
        <button type="button" class="rxc-poner" data-x="pedir" data-a="${a}" data-i="0" data-f="p-${a}" ${fijo ? "disabled" : ""} title="${esc(nombre)}" aria-label="${esc(nombre)}: ${esc(l.map(x => tr(D.nombre(x))).join(", ") || tr("sin tecla"))}">
          <i data-no-traducir>${esc(D.simbolo(c, a))}</i>${fijo ? tecla("🕹") : l.length ? tecla(l[0]) : `<kbd class="vacia">${esc(tr("sin tecla"))}</kbd>`}</button>
        ${fijo ? "" : `<span class="rxc-mas">${l.length > 1 ? `<button type="button" data-x="pedir" data-a="${a}" data-i="1" data-f="s-${a}" aria-label="${esc(con("Cambiar la segunda de {a}", { a: nombre }))}">${tecla(l[1])}</button>` : ""}
          ${l.length === 1 ? `<button type="button" data-x="pedir" data-a="${a}" data-i="1" data-f="s-${a}" title="${esc(tr("Otra más"))}" aria-label="${esc(con("Otra tecla para {a}", { a: nombre }))}">＋</button>` : ""}
          ${l.length ? `<button type="button" data-x="quitar" data-a="${a}" data-i="${l.length - 1}" data-f="q-${a}" title="${esc(tr("Quitar"))}" aria-label="${esc(con("Quitar de {a}", { a: nombre }))}">✕</button>` : ""}</span>`}
      </div>`;
    };
    const rombo = (titulo, [arr, aba, izq, der]) => `<div class="rxc-rombo"><span class="n">${boton(arr)}</span><span class="o">${boton(izq)}</span><small>${esc(tr(titulo))}</small><span class="e">${boton(der)}</span><span class="s">${boton(aba)}</span></div>`;
    function mando() {
      const b = D.BOTONES[c], tiene = x => b.includes(x), ps = D.PS.includes(c);
      const hombros = l => `<div class="rxc-hombros">${l.filter(tiene).map(x => boton(x)).join("")}</div>`;
      const cara = ps || ["snes", "nds"].includes(c) ? rombo("Botones", ["triangulo", "equis", "cuadrado", "circulo"])
        : c === "md" ? `<div class="rxc-fila">${["l1", "triangulo", "r1", "cuadrado", "equis", "circulo"].map(x => boton(x)).join("")}</div>`
          : `<div class="rxc-fila">${["equis", "circulo"].map(x => boton(x)).join("")}</div>`;
      const izquierda = c === "md" ? "" : hombros(c === "ps1" || c === "ps2" ? ["l2", "l1", "l3"] : ["l1"]);
      const derecha = c === "md" ? "" : hombros(c === "ps1" || c === "ps2" ? ["r3", "r1", "r2"] : ["r1"]);
      const palL = D.palancas(c).includes("li_arriba") ? rombo("Palanca izq.", D.LI) : "";
      const palR = D.palancas(c).includes("ld_arriba") ? rombo("Palanca der.", D.LD) : "";
      return `<div class="rxc-mando" data-c="${c}">
        <svg class="rxc-silueta" viewBox="0 0 100 60" preserveAspectRatio="none" aria-hidden="true"><path d="M20 3h60c14 0 19 26 19 40 0 18-13 18-22 2-3-5-6-7-11-7H34c-5 0-8 2-11 7C14 61 1 61 1 43 1 29 6 3 20 3z"/></svg>
        <div class="rxc-lado">${izquierda}${rombo("Cruz", D.CRUZ)}${palL}</div>
        <div class="rxc-medio"><b data-no-traducir>${esc(D.NOMBRES[c])}</b><div class="rxc-fila">${boton("select")}${boton("start")}</div>${p.con === "mando" ? "" : boton("rapido")}</div>
        <div class="rxc-lado">${derecha}${cara}${palR}</div></div>`;
    }

    function pintar() {
      if (!sitio.isConnected) return;
      const foco = sitio.contains(document.activeElement) ? document.activeElement.dataset.f : "";
      if (!listo) { sitio.innerHTML = `<p class="rxc-gris">${esc(tr("Cargando…"))}</p>`; return; }
      const cons = D.NOMBRES[c];
      const cabeza = op.elegir ? `<div class="rxc-chips" role="group" aria-label="${esc(tr("Consola"))}">${op.elegir.map(x => `<button type="button" class="chip${x === c ? " on" : ""}" data-x="consola" data-c="${x}" data-f="c-${x}" aria-pressed="${x === c}" data-no-traducir>${D.NOMBRES[x]}</button>`).join("")}</div>` : "";
      const usos = CON.filter(x => !(c === "nds" && x[0] === "raton"));
      sitio.innerHTML = `${cabeza}${fallo ? `<p class="rxc-mal">${esc(fallo)}</p>` : ""}
        <h4>${esc(tr("¿Con qué vas a jugar?"))}</h4>
        <div class="rxc-tarjetas">${usos.map(([id, n, f]) => `<button type="button" class="rxc-con" data-x="con" data-con="${id}" data-f="con-${id}" aria-pressed="${p.con === id}">${DIBUJO[id]}<b>${esc(tr(n))}</b><small>${esc(tr(f))}</small></button>`).join("")}</div>
        <h4>${esc(tr("Elige un estilo"))}</h4>
        <div class="rxc-tarjetas">${D.estilosDe(c, p.con).map(id => { const e = D.ESTILOS[id]; return `<button type="button" class="rxc-estilo" data-x="estilo" data-id="${id}" data-f="t-${id}" aria-pressed="${p.plantilla === id}"><b>${esc(tr(e.nombre))}</b><span>${e.ver.map(tecla).join("")}</span><small>${esc(tr(e.frase))}</small></button>`; }).join("")}</div>
        <h4>${esc(tr("Cámbialo a tu gusto"))}${p.plantilla === "propia" ? ` <small>· ${esc(tr("A tu manera"))}</small>` : ""}</h4>
        <p class="rxc-gris">${esc(tr(p.con === "mando" ? "Toca un botón del dibujo y aprieta el del mando. Las palancas van siempre como son." : "Toca un botón del dibujo y aprieta la tecla. Caben dos por botón."))}</p>
        <p class="rxc-nota" role="status">${esc(nota)}</p>
        ${mando()}
        ${p.con === "raton" ? `<h4>${esc(tr("Ratón"))}</h4><div class="rxc-raton">
          <label>${esc(tr("Al moverlo, mueve"))}<select data-r="mueve" data-f="mueve">${[["", "Nada (queda el cursor)"], ...(D.palancas(c).includes("ld_arriba") ? [["der", "La palanca derecha"]] : []), ...(D.palancas(c).length ? [["izq", "La palanca izquierda"]] : []), ["cruz", "La cruz"]].map(([v, n]) => `<option value="${v}" ${p.raton.mueve === v ? "selected" : ""}>${esc(tr(n))}</option>`).join("")}</select></label>
          <label>${esc(tr("Velocidad"))} <output data-no-traducir>${p.raton.fuerza}</output><input type="range" min="1" max="10" step="1" value="${p.raton.fuerza}" data-r="fuerza" data-f="fuerza"></label>
          <label class="rxc-marca"><input type="checkbox" data-r="invertir" data-f="invertir" ${p.raton.invertir ? "checked" : ""}> ${esc(tr("Invertir arriba y abajo"))}</label></div>` : ""}
        <h4>${esc(tr("Pruébalo"))}</h4>
        <div class="rxc-prueba" tabindex="0" data-f="prueba">${esc(tr(p.con === "mando" ? "Aprieta botones del mando: se encienden en el dibujo." : "Aprieta teclas (y aquí dentro, clics o la rueda): se encienden en el dibujo."))} <span data-no-traducir></span></div>
        <div class="rxc-pie">
          ${op.id ? `<div class="rxc-chips" role="group" aria-label="${esc(tr("Para qué juegos"))}">
            <button type="button" class="chip${solo ? " on" : ""}" data-x="solo" data-v="1" data-f="solo1" aria-pressed="${solo}">${esc(tr("Solo para este juego"))}</button>
            <button type="button" class="chip${solo ? "" : " on"}" data-x="solo" data-v="" data-f="solo0" aria-pressed="${!solo}">${esc(con("Para todos los de {c}", { c: cons }))}</button></div>` : `<span class="rxc-gris">${esc(con("Para todos los de {c}", { c: cons }))}</span>`}
          <span class="rxc-hueco"></span>
          <button type="button" class="boton sec" data-x="siempre" data-f="siempre">${esc(tr("Volver a lo de siempre"))}</button>
          ${op.directo ? "" : `<button type="button" class="boton" data-x="guardar" data-f="guardar">${esc(tr("Guardar"))}</button>`}
        </div>
        ${saliendo ? `<div class="rxc-salir" role="alertdialog" aria-label="${esc(tr("Cambios sin guardar"))}"><b>${esc(tr("Tienes cambios sin guardar"))}</b>
          <button type="button" class="boton" data-x="guardar-salir" data-f="gs">${esc(tr("Guardar"))}</button>
          <button type="button" class="boton sec" data-x="salir" data-f="salir">${esc(tr("Salir sin guardar"))}</button>
          <button type="button" class="boton sec" data-x="seguir" data-f="seguir">${esc(tr("Seguir aquí"))}</button></div>` : ""}`;
      if (foco) sitio.querySelector(`[data-f="${foco}"]`)?.focus({ preventScroll: true });
    }

    sitio.addEventListener("click", async e => {
      const b = e.target.closest("[data-x]");
      if (!b || !listo) return;
      const d = b.dataset;
      if (d.x === "con") elegirCon(d.con);
      else if (d.x === "estilo") usar(d.id);
      else if (d.x === "pedir") pedir(d.a, +d.i);
      else if (d.x === "quitar") quitar(d.a, +d.i);
      else if (d.x === "solo") { solo = !!d.v; nota = ""; pintar(); if (op.directo) guardar(); }
      else if (d.x === "consola") { if (sucio()) { nota = tr("Guarda o vuelve a lo de siempre antes de cambiar de consola"); pintar(); } else { c = d.c; listo = false; nota = ""; cargar(); } }
      else if (d.x === "guardar") guardar();
      else if (d.x === "siempre") deSiempre();
      else if (d.x === "guardar-salir") { if (await guardar()) op.alCerrar?.(); }
      else if (d.x === "salir") op.alCerrar?.();
      else if (d.x === "seguir") { saliendo = false; pintar(); }
    });
    sitio.addEventListener("change", e => {
      const k = e.target.dataset.r;
      if (k) cambiar({ ...p, raton: { ...p.raton, [k]: k === "invertir" ? e.target.checked : k === "fuerza" ? +e.target.value : e.target.value } });
    });
    cargar();
    pintar();
    return { sucio, cerrar() { if (saliendo) { saliendo = false; pintar(); } else if (sucio()) { saliendo = true; pintar(); sitio.querySelector('[data-f="gs"]')?.focus(); } else op.alCerrar?.(); } };
  }

  /* ---------------- editor de juegos de PC ---------------- */
  const FILAS = [["Escape", "Digit1", "Digit2", "Digit3", "Digit4", "Digit5", "Digit6", "Digit7", "Digit8", "Digit9", "Digit0", "Backspace"],
    ["Tab", "KeyQ", "KeyW", "KeyE", "KeyR", "KeyT", "KeyY", "KeyU", "KeyI", "KeyO", "KeyP"],
    ["CapsLock", "KeyA", "KeyS", "KeyD", "KeyF", "KeyG", "KeyH", "KeyJ", "KeyK", "KeyL", "Enter"],
    ["ShiftLeft", "KeyZ", "KeyX", "KeyC", "KeyV", "KeyB", "KeyN", "KeyM", "ShiftRight", "ArrowUp"],
    ["ControlLeft", "AltLeft", "Space", "ControlRight", "ArrowLeft", "ArrowDown", "ArrowRight"]];
  const RATON = ["Raton0", "Raton1", "Raton2", "RuedaArriba", "RuedaAbajo"];

  function editorPc(sitio, op) {
    let p, base, nota = "", saliendo = false, listo = false, fallo = "";
    const orden = Object.entries(D.PC).sort((a, b) => !!b[1].motores?.test(op.motor || "") - !!a[1].motores?.test(op.motor || ""));
    const clave = "pc:" + op.id;
    const limpio = v => ({ activo: v ? v.activo !== false : false, plantilla: v?.plantilla || "", reglas: Object.fromEntries(Object.entries(v?.reglas || {}).filter(([a, b]) => typeof b === "string" && D.conocidaPc(a) && D.conocidaPc(b))) });
    async function cargar() {
      let v = null;
      try { v = await leerClave(clave); fallo = ""; } catch (e) { fallo = String(e); }
      p = limpio(v); base = copia(p); listo = true; pintar();
    }
    const sucio = () => listo && !igual(p, base);
    async function guardar() {
      try { await guardarClave(clave, p); } catch (e) { nota = String(e); pintar(); return false; }
      base = copia(p); nota = tr("✓ Guardado"); pintar(); return true;
    }
    async function deSiempre() {
      try { await guardarClave(clave, null); } catch (e) { nota = String(e); return pintar(); }
      await cargar(); nota = tr("✓ Volvieron los de siempre"); pintar();
    }
    const cambiar = n => { p = n; nota = ""; pintar(); };

    async function pedir(texto, escVale) {
      const e = await capturar(sitio, { texto: tr(texto), escVale });
      if (e && !D.conocidaPc(e)) { nota = tr(e === "F9" ? "F9 pausa las teclas: elige otra" : "Esa tecla no se puede usar"); pintar(); return null; }
      return e;
    }
    /** Cambia la regla `de` → `a`; `viejo` es la entrada que tenía antes, si se está cambiando ese lado. */
    function regla(de, a, viejo) {
      const lista = Object.entries(p.reglas), i = lista.findIndex(x => x[0] === (viejo ?? de));
      const choca = viejo !== undefined && de !== viejo && de in p.reglas;
      const otra = choca ? p.reglas[de] : null;
      if (i < 0) lista.push([de, a]); else lista[i] = [de, a];
      let reglas = Object.fromEntries(lista.filter((x, k) => !(choca && x[0] === de && k !== i)));
      if (choca) reglas = { ...reglas, [viejo]: otra };
      cambiar({ ...p, activo: true, plantilla: "propia", reglas });
      if (choca) { nota = con("«{t}» ya tenía una regla: se cambiaron", { t: tr(D.nombre(de)) }); pintar(); }
    }
    async function nueva(de) {
      de ||= await pedir("Qué vas a apretar");
      if (!de) return;
      const a = await pedir("Qué recibe el juego", true);
      if (a) regla(de, a);
    }
    async function lado(de, cual) {
      const e = await pedir(cual === "de" ? "Qué vas a apretar" : "Qué recibe el juego", cual === "a");
      if (!e) return;
      if (cual === "a") regla(de, e); else if (e !== de) regla(e, p.reglas[de], de);
    }

    function pintar() {
      if (!sitio.isConnected) return;
      const foco = sitio.contains(document.activeElement) ? document.activeElement.dataset.f : "";
      if (!listo) { sitio.innerHTML = `<p class="rxc-gris">${esc(tr("Cargando…"))}</p>`; return; }
      const k = e => `<button type="button" class="rxc-tecla${e in p.reglas ? " puesta" : ""}${e === "Space" ? " ancha" : ""}" data-x="dibujo" data-k="${e}" data-e="${e}" data-f="k-${e}" aria-label="${esc(tr(D.nombre(e)) + (e in p.reglas ? " → " + tr(D.nombre(p.reglas[e])) : ""))}">
        <b data-no-traducir>${esc(tr(D.nombre(e)))}</b>${e in p.reglas ? `<small data-no-traducir>→ ${esc(tr(D.nombre(p.reglas[e])))}</small>` : ""}</button>`;
      sitio.innerHTML = `${fallo ? `<p class="rxc-mal">${esc(fallo)}</p>` : ""}
        ${esWindows() ? "" : `<p class="rxc-ojo">${esc(tr("Por ahora las teclas de los juegos de PC son solo de Windows."))}</p>`}
        <label class="rxc-marca rxc-activo"><input type="checkbox" data-r="activo" data-f="activo" ${p.activo ? "checked" : ""}> <b>${esc(tr("Usar estas teclas en este juego"))}</b></label>
        <p class="rxc-gris">${esc(tr("Funciona mientras REX está abierto. F9 pausa y devuelve las teclas para escribir."))}</p>
        <p class="rxc-ojo">${esc(tr("Los juegos con anti-trampas pueden tomarlo a mal. Tú decides."))}</p>
        <h4>${esc(tr("Elige un estilo"))}</h4>
        <div class="rxc-tarjetas">${orden.map(([id, e]) => `<button type="button" class="rxc-estilo" data-x="estilo" data-id="${id}" data-f="t-${id}" aria-pressed="${p.plantilla === id}"><b>${esc(tr(e.nombre))}</b>${e.motores?.test(op.motor || "") ? `<em>${esc(tr("Para este juego"))}</em>` : ""}<span>${Object.keys(e.reglas).slice(0, 7).map(tecla).join("")}</span><small>${esc(tr(e.frase))}</small></button>`).join("")}</div>
        <h4>${esc(tr("Cámbialo a tu gusto"))}</h4>
        <p class="rxc-gris">${esc(tr("Toca una tecla del dibujo para decir qué recibe el juego."))}</p>
        <p class="rxc-nota" role="status">${esc(nota)}</p>
        <div class="rxc-pc"><div class="rxc-teclado">${FILAS.map(f => `<div>${f.map(k).join("")}</div>`).join("")}</div>
          <div class="rxc-rat"><svg viewBox="0 0 60 90" aria-hidden="true"><rect x="4" y="4" width="52" height="82" rx="26"/><path d="M30 4v34M4 38h52M30 12v16"/></svg>${RATON.map(k).join("")}</div></div>
        <div class="rxc-reglas">${Object.entries(p.reglas).map(([de, a]) => `<div class="rxc-regla" data-de="${de}"><span>${esc(tr("aprietas"))}</span>
          <button type="button" data-x="de" data-k="${de}" data-f="de-${de}">${tecla(de)}</button><span>→ ${esc(tr("el juego recibe"))}</span>
          <button type="button" data-x="a" data-k="${de}" data-f="a-${de}">${tecla(a)}</button>
          <button type="button" data-x="quitar" data-k="${de}" data-f="q-${de}" aria-label="${esc(con("Quitar de {a}", { a: tr(D.nombre(de)) }))}">✕</button></div>`).join("") || `<p class="rxc-gris">${esc(tr("Todavía no hay ninguna: elige un estilo o agrega una."))}</p>`}</div>
        <button type="button" class="boton sec" data-x="agregar" data-f="agregar">＋ ${esc(tr("Agregar una tecla"))}</button>
        <h4>${esc(tr("Pruébalo"))}</h4>
        <div class="rxc-prueba" tabindex="0" data-f="prueba">${esc(tr("Aprieta teclas (y aquí dentro, clics o la rueda): se encienden en el dibujo."))} <span data-no-traducir></span></div>
        <div class="rxc-pie"><span class="rxc-hueco"></span>
          <button type="button" class="boton sec" data-x="siempre" data-f="siempre">${esc(tr("Volver a lo de siempre"))}</button>
          <button type="button" class="boton" data-x="guardar" data-f="guardar">${esc(tr("Guardar"))}</button></div>
        ${saliendo ? `<div class="rxc-salir" role="alertdialog" aria-label="${esc(tr("Cambios sin guardar"))}"><b>${esc(tr("Tienes cambios sin guardar"))}</b>
          <button type="button" class="boton" data-x="guardar-salir" data-f="gs">${esc(tr("Guardar"))}</button>
          <button type="button" class="boton sec" data-x="salir" data-f="salir">${esc(tr("Salir sin guardar"))}</button>
          <button type="button" class="boton sec" data-x="seguir" data-f="seguir">${esc(tr("Seguir aquí"))}</button></div>` : ""}`;
      if (foco) sitio.querySelector(`[data-f="${foco}"]`)?.focus({ preventScroll: true });
    }
    sitio.addEventListener("click", async e => {
      const b = e.target.closest("[data-x]");
      if (!b || !listo) return;
      const { x, k, id } = b.dataset;
      if (x === "estilo") cambiar({ activo: true, plantilla: id, reglas: { ...D.PC[id].reglas } });
      else if (x === "dibujo") { if (k in p.reglas) lado(k, "a"); else nueva(k); }
      else if (x === "de" || x === "a") lado(k, x);
      else if (x === "quitar") { const reglas = { ...p.reglas }; delete reglas[k]; cambiar({ ...p, plantilla: "propia", reglas }); }
      else if (x === "agregar") nueva();
      else if (x === "guardar") guardar();
      else if (x === "siempre") deSiempre();
      else if (x === "guardar-salir") { if (await guardar()) op.alCerrar?.(); }
      else if (x === "salir") op.alCerrar?.();
      else if (x === "seguir") { saliendo = false; pintar(); }
    });
    sitio.addEventListener("change", e => { if (e.target.dataset.r === "activo") cambiar({ ...p, activo: e.target.checked }); });
    cargar();
    pintar();
    return { sucio, cerrar() { if (saliendo) { saliendo = false; pintar(); } else if (sucio()) { saliendo = true; pintar(); sitio.querySelector('[data-f="gs"]')?.focus(); } else op.alCerrar?.(); } };
  }

  /* ---------------- ventana, panel y primera vez ---------------- */
  /** Dentro de una pestaña (panel del juego). Devuelve el elemento; al quitarlo se apaga solo. */
  function montar(op) {
    estilo();
    const sitio = document.createElement("div");
    sitio.className = "rxc rxc-dentro";
    // Se dibuja cuando ya está en la página.
    setTimeout(() => {
      if (!sitio.isConnected) return;
      editorConsola(sitio, { ...op, directo: true });
      const soltar = probador(sitio);
      const ver = new MutationObserver(() => { if (!sitio.isConnected) { soltarCaptura(); soltar(); ver.disconnect(); } });
      ver.observe(document.body, { childList: true, subtree: true });
    });
    return sitio;
  }

  /** La ficha de consolas es un diálogo modal: lo demás tiene que ir dentro. */
  const raizCapa = () => document.querySelector(".emuFicha[open]") || document.body;

  function abrir(op) {
    estilo();
    if (abierta) return;
    const antes = document.activeElement;
    const capa = document.createElement("div");
    capa.className = "rxs-capa rxc-capa";
    const titulo = op.nombre || (op.consola ? D.NOMBRES[op.consola] : "");
    capa.innerHTML = `<div class="rxs-caja rxc-caja" role="dialog" aria-modal="true" aria-label="${esc(tr("Controles"))}">
      <div class="rxc-cab"><h3>🎮 ${esc(tr("Controles"))} <small data-no-traducir>${esc(titulo)}</small></h3><button type="button" class="boton sec" data-r="0" aria-label="${esc(tr("Cerrar"))}">✕</button></div>
      <div class="rxc"></div></div>`;
    raizCapa().append(capa);
    const sitio = capa.querySelector(".rxc");
    let soltar;
    const fin = () => { soltarCaptura(); soltar(); capa.remove(); abierta = null; if (antes?.isConnected) antes.focus({ preventScroll: true }); };
    const ed = (op.tipo === "pc" ? editorPc : editorConsola)(sitio, { ...op, alCerrar: fin });
    soltar = probador(sitio);
    capa.querySelector('[data-r="0"]').onclick = () => ed.cerrar();
    abierta = { capa, ed };
    capa.querySelector('[data-r="0"]').focus();
  }

  /** La primera vez que se abre un juego de esa consola sin nada elegido: una pregunta corta. */
  async function primeraVez(j) {
    const c = j.consola, marca = "rex.controles.preguntado." + c;
    if (!(c === "ps1" || c === "psp" || c in D.CLASICAS) || localStorage.getItem(marca)) return;
    try { if ((await leerClave("juego:" + j.id)) || (await leerClave("consola:" + c))) return; } catch { return; }
    estilo();
    localStorage.setItem(marca, "1");
    const capa = document.createElement("div");
    capa.className = "rxs-capa rxc-capa";
    capa.innerHTML = `<div class="rxs-caja rxc-caja rxc-primera" role="dialog" aria-modal="true" aria-label="${esc(tr("¿Con qué vas a jugar?"))}">
      <h3>${esc(tr("¿Con qué vas a jugar?"))}</h3>
      <div class="rxc-tarjetas">${CON.filter(x => !(c === "nds" && x[0] === "raton")).map(([id, n, f]) => `<button type="button" class="rxc-con" data-v="${id}">${DIBUJO[id]}<b>${esc(tr(n))}</b><small>${esc(tr(f))}</small></button>`).join("")}</div>
      <button type="button" class="boton sec" data-r="0">${esc(tr("Como siempre"))}</button>
      <p class="rxc-gris">${esc(tr("Puedes cambiarlo cuando quieras en «Controles»."))}</p></div>`;
    raizCapa().append(capa);
    capa.querySelector("button").focus();
    const v = await new Promise(res => {
      capa.addEventListener("click", e => { const b = e.target.closest("button"); if (b) res(b.dataset.v); });
      capa.addEventListener("keydown", e => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); res(); } });
    });
    capa.remove();
    if (v) await guardarClave("consola:" + c, D.plantilla(c, { teclado: "futbol", raton: "accion", mando: "mando" }[v])).catch(e => avisarApp(String(e)));
  }

  /* ---------------- decir las teclas de verdad ---------------- */
  /** [[entradas], nombre] de un perfil, para la ayuda del panel y la franja. */
  function filas(consola, v) {
    const p = D.completo(consola, v), mapa = p.con === "mando" ? p.mando : p.teclas, r = [];
    const grupo = (acc, nombre) => { const l = acc.filter(a => D.acciones(consola).includes(a)).flatMap(a => (mapa[a] || []).slice(0, 1)); if (l.length) r.push([l, tr(nombre)]); };
    grupo(D.CRUZ, "Cruz");
    if (p.con !== "mando") { grupo(D.LI, "Palanca izquierda"); grupo(D.LD, "Palanca derecha"); }
    for (const a of [...D.BOTONES[consola], "rapido"]) if (mapa[a]?.length) r.push([mapa[a], tr(D.nombreAccion(consola, a))]);
    if (p.con === "raton" && p.raton.mueve) r.push([["Ratón"], tr({ der: "La palanca derecha", izq: "La palanca izquierda", cruz: "La cruz" }[p.raton.mueve] || "")]);
    return r;
  }
  const frase = (consola, v) => filas(consola, v).map(([t, n]) => `${n}: ${t.map(x => tr(D.nombre(x))).join(" ")}`).join(" · ");

  /** La frase de teclas de cada franja (`[data-teclas]`) dice las del perfil, si hay uno. */
  async function ponerFrases(raiz) {
    for (const el of raiz.querySelectorAll("[data-teclas]")) {
      const c = el.dataset.teclas;
      if (!c) continue;
      el.dataset.base ??= el.textContent;
      const v = await leer(c);
      el.textContent = v ? `${frase(c, v)}. ${tr("F5 guardar, F9 cargar, Esc = salir o panel.")}` : el.dataset.base;
      el.toggleAttribute("data-no-traducir", !!v);
    }
  }
  root.addEventListener("rex:controles", () => ponerFrases(document));

  /* ---------------- aspecto ---------------- */
  let puesto = false;
  function estilo() {
    if (puesto) return;
    puesto = true;
    const s = document.createElement("style");
    s.textContent = `
.rxc-capa{position:fixed;inset:0;z-index:80;display:grid;place-items:center;grid-template:minmax(0,1fr)/minmax(0,1fr);background:rgba(6,4,12,.66);backdrop-filter:blur(8px)}
.rxc-caja.rxc-caja{width:min(1060px,96%);max-height:94%;box-sizing:border-box;overflow:hidden auto;padding:0;border-radius:18px;background:var(--panel-solido,#1b1428);color:var(--text,#f5f1ff);border:1px solid var(--line,rgba(255,255,255,.16));box-shadow:0 30px 80px rgba(0,0,0,.55);display:block}
.rxc-caja>.rxc{padding:4px 22px 0}
.rxc-cab{position:sticky;top:0;z-index:3;display:flex;justify-content:space-between;align-items:center;gap:12px;padding:14px 22px;background:var(--panel-solido,#1b1428);border-bottom:1px solid rgba(255,255,255,.1)}
.rxc-cab h3{margin:0;font-size:20px}.rxc-cab small{font-weight:500;opacity:.75;font-size:15px;margin-left:8px}
.rxc{display:flex;flex-direction:column;gap:10px;position:relative;text-align:left;font-size:14px;line-height:1.4;--rxc-acento:var(--accent,var(--acento,#9b6dff))}
.rxc h4{margin:10px 0 0;font-size:16px}.rxc h4 small{font-weight:500;opacity:.7}.rxc p{margin:0}
.rxc button,.rxc-primera button{font:inherit;color:inherit;cursor:pointer}
.rxc :focus-visible,.rxc-primera :focus-visible{outline:3px solid #ffd76a;outline-offset:2px}
.rxc-gris{opacity:.75}.rxc-mal{color:#ffb4bd}.rxc-nota{min-height:1.4em;color:#ffd76a;font-weight:600}.rxc-ojo{color:#ffcf87}
.rxc-tarjetas{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:10px}
.rxc-con,.rxc-estilo{display:flex;flex-direction:column;align-items:center;gap:6px;text-align:center;padding:12px;border-radius:14px;background:rgba(255,255,255,.05);border:2px solid rgba(255,255,255,.12)}
.rxc-con:hover,.rxc-estilo:hover{border-color:var(--rxc-acento,#9b6dff)}
.rxc-con[aria-pressed=true],.rxc-estilo[aria-pressed=true]{border-color:#c9b6ff;background:rgba(122,82,235,.34)}
.rxc-con svg,.rxc-primera svg{width:96px;height:56px;fill:none;stroke:currentColor;stroke-width:2.5;stroke-linecap:round;stroke-linejoin:round}
.rxc-con b{font-size:16px}.rxc-con small,.rxc-estilo small{opacity:.75}.rxc-estilo span{display:flex;flex-wrap:wrap;gap:4px;justify-content:center}
.rxc-estilo em{font-style:normal;font-size:12px;padding:0 8px;border-radius:99px;background:#2f7d55;color:#fff}
.rxc kbd{display:inline-block;min-width:26px;text-align:center;font:700 12.5px/1.5 ui-monospace,Consolas,monospace;padding:2px 6px;border-radius:6px;border:1px solid rgba(255,255,255,.35);border-bottom-width:3px;background:#120d22;color:#fff}
.rxc kbd.vacia{opacity:.6;border-style:dashed;font-weight:500}
.rxc-mando{position:relative;display:grid;grid-template-columns:minmax(0,1fr) minmax(130px,.6fr) minmax(0,1fr);gap:10px;padding:18px 16px 26px;container-type:inline-size}
.rxc-silueta{position:absolute;inset:0;width:100%;height:100%;fill:rgba(255,255,255,.05);stroke:rgba(201,182,255,.35);stroke-width:2;vector-effect:non-scaling-stroke;pointer-events:none}
.rxc-silueta path{vector-effect:non-scaling-stroke}
.rxc-lado,.rxc-medio{position:relative;display:flex;flex-direction:column;align-items:center;gap:14px;min-width:0}
.rxc-medio{justify-content:center}.rxc-medio>b{font-size:18px;letter-spacing:.08em;opacity:.7}
.rxc-hombros,.rxc-fila{display:flex;flex-wrap:wrap;gap:8px;justify-content:center}
.rxc-rombo{display:grid;grid-template-columns:repeat(3,minmax(0,auto));grid-template-areas:". n ." "o c e" ". s .";gap:4px 6px;align-items:center;justify-items:center}
.rxc-rombo .n{grid-area:n}.rxc-rombo .s{grid-area:s}.rxc-rombo .o{grid-area:o}.rxc-rombo .e{grid-area:e}.rxc-rombo small{grid-area:c;font-size:12px;opacity:.7;text-align:center}
.rxc-b{display:flex;flex-direction:column;align-items:center;gap:2px}
.rxc-poner{display:flex;align-items:center;gap:5px;min-height:36px;padding:3px 7px;border-radius:11px;background:#2a1f47;border:1px solid rgba(201,182,255,.34);white-space:nowrap}
.rxc-poner:disabled{cursor:default;opacity:.75}.rxc-poner i{font-style:normal;font-weight:800;min-width:14px}
.rxc-mas{display:flex;gap:3px;min-height:22px}.rxc-mas button{min-width:24px;min-height:22px;padding:0 4px;border-radius:6px;border:0;background:rgba(255,255,255,.08);font-size:12px}
.rxc-mas kbd{border:0;background:none;padding:0;font-size:12px}
.rxc .on>.rxc-poner,.rxc-tecla.on{background:#2fbf71!important;border-color:#c9ffe0!important;color:#06210f}
@container (max-width:700px){.rxc-lado,.rxc-medio{grid-column:1/-1}.rxc-silueta{display:none}}
.rxc-raton{display:flex;flex-wrap:wrap;gap:16px;align-items:flex-end}.rxc-raton label{display:flex;flex-direction:column;gap:4px}
.rxc select{min-height:36px;padding:4px 8px;border-radius:9px;background:#120d22;color:inherit;border:1px solid rgba(255,255,255,.25)}
.rxc .rxc-marca{display:flex;flex-direction:row;align-items:center;gap:8px}.rxc .rxc-marca input{width:20px;height:20px;accent-color:#9b6dff;flex:none}
.rxc-prueba{padding:14px;border-radius:12px;border:2px dashed rgba(201,182,255,.4);text-align:center;user-select:none}.rxc-prueba span{display:block;min-height:1.6em;font-weight:800;font-size:17px;color:#7ce3a5}
.rxc-chips{display:flex;flex-wrap:wrap;gap:6px}.rxc .rxc-chips .chip{cursor:pointer;min-height:34px;padding:4px 14px;border-radius:99px;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.2);color:inherit}.rxc .rxc-chips .chip.on{background:#6f42d9;border-color:#c9b6ff;color:#fff}
.rxc-pie{position:sticky;bottom:0;z-index:2;display:flex;flex-wrap:wrap;gap:8px;align-items:center;padding:12px 0;background:var(--panel-solido,#1b1428);border-top:1px solid rgba(255,255,255,.1)}.rxc-hueco{flex:1}
.rxc-salir{position:sticky;bottom:0;z-index:4;display:flex;flex-wrap:wrap;gap:8px;align-items:center;justify-content:center;padding:16px;border-radius:14px;background:#3b2d10;border:1px solid #ffc15e}
.rxc-captura{position:fixed;inset:0;z-index:95;display:grid;place-items:center;background:rgba(6,4,12,.8)}
.rxc-captura>div{display:flex;flex-direction:column;gap:12px;align-items:center;width:min(420px,88vw);padding:26px;border-radius:18px;text-align:center;background:#241a3d;border:2px solid #c9b6ff}.rxc-captura b{font-size:22px}
.rxc-pc{display:flex;flex-wrap:wrap;gap:16px;justify-content:center;align-items:flex-start;container-type:inline-size}
.rxc-teclado{display:flex;flex-direction:column;gap:5px;flex:1 1 560px;min-width:0}.rxc-teclado>div{display:flex;gap:5px}
.rxc-tecla{flex:1 1 0;min-width:0;display:flex;flex-direction:column;align-items:center;justify-content:center;min-height:46px;padding:2px;border-radius:8px;background:#1d1533;border:1px solid rgba(255,255,255,.18);border-bottom-width:3px}
.rxc-tecla b{font-size:12px;line-height:1.15;text-align:center;overflow-wrap:anywhere}.rxc-tecla small{font-size:11px;line-height:1.15;color:#ffd76a;text-align:center;overflow-wrap:anywhere}
.rxc-tecla.puesta{background:#4a32a0;border-color:#c9b6ff}.rxc-tecla.ancha{flex-grow:4}.rxc-tecla.on small{color:#06210f}
.rxc-rat{display:grid;grid-template-columns:repeat(3,minmax(68px,auto));gap:5px;justify-items:stretch}.rxc-rat svg{grid-column:1/-1;justify-self:center;width:60px;height:90px;fill:none;stroke:rgba(201,182,255,.6);stroke-width:2}
.rxc-reglas{display:grid;grid-template-columns:repeat(auto-fill,minmax(390px,1fr));gap:6px}
.rxc-regla{display:flex;flex-wrap:wrap;align-items:center;gap:6px;padding:6px 8px;border-radius:10px;background:rgba(255,255,255,.05)}.rxc-regla button{min-height:32px;padding:2px 6px;border-radius:8px;background:none;border:1px solid rgba(255,255,255,.18)}.rxc-regla>button:last-child{margin-left:auto}
.rxc-dentro .rxc-tarjetas{grid-template-columns:repeat(auto-fit,minmax(120px,1fr))}.rxc-dentro .rxc-pie{position:static;background:none}.rxc-dentro .rxc-con svg{width:64px;height:38px}
.rxc-primera{width:min(640px,94%)!important;padding:22px!important;display:flex!important;flex-direction:column;gap:14px;align-items:center;text-align:center}.rxc-primera .rxc-tarjetas{align-self:stretch}.rxc-primera h3{margin:0}.rxc-primera p{margin:0;font-size:13px}`;
    document.head.append(s);
  }

  /* ---------------- la app ---------------- */
  if (document.getElementById("detControles")) document.addEventListener("click", e => {
    if (!e.target.closest?.("#detControles")) return;
    const j = typeof JUEGOS !== "undefined" && JUEGOS.find(x => x.id === abierto);
    if (j) abrir({ tipo: "pc", id: j.id, nombre: j.nombre, motor: j.motor || "" });
  });
  const AVISOS = { puestas: "Tus teclas están puestas en el juego. F9 las pausa.", pausa: "Teclas en pausa: ya puedes escribir. F9 las vuelve a poner.", sigue: "Tus teclas volvieron.", fuera: "Se quitaron tus teclas del juego." };
  if (document.getElementById("avisos")) T()?.event?.listen("teclas-pc", ({ payload }) => { if (AVISOS[payload?.que]) avisarApp(tr(AVISOS[payload.que])); });
  if (root.RexBuscar && root.RexBuscarDatos) {
    root.RexBuscarDatos.syn.controles = ["controles|cambiar teclas|wasd|mis teclas|jugar con ratón|jugar con mando|botones", "controls|change keys|wasd|key bindings", "controles|mudar teclas|wasd", "contrôles|changer les touches|zqsd", "steuerung|tasten ändern|wasd", "controlli|cambiare tasti|wasd", "操作設定|キー変更|WASD", "조작 설정|키 변경|WASD", "操作设置|改键|WASD"];
    root.RexBuscar.sumar({ id: "controles", t: "Cambiar teclas y controles", d: ["Consolas"], f: () => { root.ir("emuladores"); root.RexBuscar.destacar('#emuLista [data-a="controles"]'); } });
  }

  root.RexControles = { abrir, montar, primeraVez, leer, filas, frase, ponerFrases };
})(window);
