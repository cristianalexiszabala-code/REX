// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Traducciones compartidas: buscar una ya hecha por otra persona y usarla, o publicar la tuya en GitHub.
// Usa de app.js: trCarpeta, JUEGOS, idiomas(), ir(), aviso(), elegirCarpeta(), analizarTraduccion(); y
// RexParche.ventana/campo. API: RexCompartidas.buscar(), .publicar(), .sugerir(carpeta, analisis, caja)
(function (root) {
  "use strict";
  const T = root.__TAURI__, RP = root.RexParche;
  const invoke = (c, a) => T ? (root.rexInvoke || T.core.invoke)(c, a) : Promise.reject("Modo demostración");
  const h = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const css = document.createElement("style");
  css.textContent = `
.rxd-caja.rpa:has(.rco){width:min(680px,calc(100vw - 40px))}
.rco .rco-filtros{display:flex;gap:10px;flex-wrap:wrap;margin:10px 0}.rco .rco-filtros .entrada{flex:1 1 180px;min-width:0}
.rco .rco-lista{display:grid;gap:8px;max-height:46vh;overflow:auto;padding-right:4px}
.rco .rco-lista h4{margin:6px 0 0;font-size:13.5px}
.rco .rco-fila{padding:10px 12px;border:1px solid var(--line);border-radius:var(--radius-sm,10px);overflow-wrap:anywhere}
.rco .rco-fila b{display:block}.rco .rco-fila small{display:block;color:var(--muted);margin-top:2px}
.rco .rco-fila .botones{margin-top:8px;gap:8px}
.rco .rco-encaja{display:inline-block;margin-top:6px;padding:2px 8px;border-radius:99px;font-size:12.5px;box-shadow:inset 0 0 0 1px var(--ok)}
.rco .rco-encaja.parte{box-shadow:inset 0 0 0 1px var(--warn)}
.rco .rco-paso{margin:14px 0 0}.rco .rco-paso button{margin-right:10px}.rco code{overflow-wrap:anywhere}
.rco-pista{margin-top:10px;display:flex;gap:10px;align-items:center;flex-wrap:wrap}`;
  document.head.appendChild(css);

  const uiIdioma = () => root.RexIdioma?.actual || "es";
  const nombreIdioma = c => { try { const n = new Intl.DisplayNames([uiIdioma()], { type: "language" }).of(c); return n[0].toUpperCase() + n.slice(1); } catch { return c; } };
  const num = n => Number(n || 0).toLocaleString("es", { useGrouping: "always" });
  const carpetaActual = () => typeof trCarpeta === "string" ? trCarpeta : "";
  const nombreJuego = c => (typeof JUEGOS !== "undefined" && JUEGOS.find(j => j.carpeta === c)?.nombre) || c.split(/[\\/]/).filter(Boolean).pop() || "";
  const plano = t => String(t || "").normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase().replace(/[^\p{L}\p{N}]+/gu, " ").trim();
  const autorDe = e => e.datos.autor || e.publicado_por || "";
  const propio = t => `<span data-no-traducir>${h(t)}</span>`; // texto de otra persona: nunca se traduce
  const destinoElegido = () => { try { return idiomas().destino; } catch { return ""; } };

  function cambiarJuego(c) {
    trCarpeta = c;
    try { llenarJuegosTr(); analizarTraduccion(); } catch { /* sin la pantalla de Traducir */ }
  }

  /* ---------- buscar ---------- */
  async function buscar() {
    let carpeta = carpetaActual(), entradas = null, vieja = false, turno = 0;
    const v = RP.ventana(`<div class="rco">
      <p>Las hacen otras personas. REX quita los códigos raros, pero no revisa lo que dicen.</p>
      <div class="rco-filtros"><input class="entrada" id="rcoNombre" placeholder="Nombre del juego" aria-label="Nombre del juego" autocomplete="off" spellcheck="false"><select class="entrada" id="rcoIdioma" aria-label="Idioma"></select><button class="boton sec" id="rcoOtra">Actualizar lista</button></div>
      <div class="rco-lista" id="rcoLista"></div></div>
      <p class="msg" role="status" hidden></p>
      <div class="rxd-bot"><button data-cerrar>Cerrar</button></div>`, "Buscar traducción lista");
    let idioma = destinoElegido();

    const fila = e => {
      const d = e.datos, x = e.encaje;
      const marca = x >= 80 ? '<span class="rco-encaja">Encaja con tu juego</span>' : x >= 30 ? '<span class="rco-encaja parte">Encaja en parte</span>' : "";
      return `<div class="rco-fila" data-id="${e.id}"><b data-no-traducir>${h(d.juego)}${d.version_juego ? " · " + h(d.version_juego) : ""}</b>
        <small>${propio(nombreIdioma(d.origen) + " → " + nombreIdioma(d.destino))} · <span>${num(d.textos)} de ${num(e.total)} textos</span>${d.motor ? " · " + propio(d.motor) : ""}${autorDe(e) ? " · " + propio(autorDe(e)) : ""}</small>
        ${d.notas ? `<small data-no-traducir>${h(d.notas)}</small>` : ""}${marca}
        <div class="botones"><button class="boton" data-usar>Usar esta traducción</button><button class="boton sec" data-ver>Ver comentarios</button></div></div>`;
    };
    function pintar() {
      const caja = v.q("#rcoLista");
      if (!entradas) return;
      const q = plano(v.q("#rcoNombre").value), juego = carpeta ? plano(nombreJuego(carpeta)) : "";
      const ven = entradas.filter(e => (!idioma || e.datos.destino === idioma) && (!q || plano(e.datos.juego).includes(q)));
      const mias = carpeta ? ven.filter(e => e.encaje >= 30 || plano(e.datos.juego) === juego) : [];
      const resto = ven.filter(e => !mias.includes(e));
      caja.innerHTML = !entradas.length ? '<p class="ayuda">Todavía no hay traducciones. Publica la primera.</p>'
        : !ven.length ? '<p class="ayuda">No hay ninguna con ese nombre e idioma.</p>'
        : (mias.length ? `<h4>Para este juego</h4>${mias.map(fila).join("")}${resto.length ? "<h4>Las demás</h4>" : ""}` : "") + resto.map(fila).join("");
    }
    function idiomasDeLista() {
      const l = [...new Set([idioma, ...(entradas || []).map(e => e.datos.destino)].filter(Boolean))];
      const s = v.q("#rcoIdioma");
      s.innerHTML = '<option value="">Todos los idiomas</option>' + l.map(c => `<option value="${h(c)}" data-no-traducir>${h(nombreIdioma(c))}</option>`).join("");
      s.value = idioma;
    }
    async function cargar(forzar) {
      const mio = ++turno;
      v.q("#rcoLista").innerHTML = '<p class="ayuda">Buscando traducciones…</p>'; v.decir("");
      try {
        const r = await invoke("compartidas_lista", { carpeta: carpeta || null, forzar });
        if (mio !== turno || !v.f.isConnected) return false;
        entradas = r.entradas; vieja = r.vieja;
        idiomasDeLista(); pintar();
        if (vieja) v.decir("Lista guardada: no hay Internet, puede que falten las más nuevas.", "ojo");
        return true;
      } catch (e) {
        if (mio !== turno || !v.f.isConnected) return false;
        entradas = null; v.q("#rcoLista").innerHTML = ""; v.decir(String(e), "mal"); return false;
      }
    }

    async function usar(id) {
      if (v.ocupado) return;
      if (!carpeta) {
        const c = await elegirCarpeta("Elige la carpeta del juego");
        if (!c) return;
        carpeta = c; cambiarJuego(c);
        if (!await cargar(false)) return; // otra vez, para saber cuánto encaja con este juego
      }
      const e = entradas?.find(x => x.id === id);
      if (!e) return v.decir("Esa traducción ya no está en la biblioteca.", "ojo");
      if (e.encaje != null && e.encaje < 30 && !await confirm("Esta traducción casi no encaja con tu juego. ¿La usas de todas formas?")) return;
      if (!await RexDialogo.juegoCerrado(carpeta)) return;
      let r, aplicada = false, fallo = "";
      await v.haciendo("Bajando la traducción…", async () => {
        r = await invoke("compartidas_bajar", { carpeta, id });
        try {
          await invoke("traduccion_aplicar", { carpeta, origen: r.origen, destino: r.destino });
          aplicada = true;
        } catch (err) { fallo = String(err); }
      });
      if (!r) return;
      // La pantalla de Traducir queda en los idiomas de lo que se bajó.
      for (const [sel, val] of [["#trOrigen", r.origen], ["#trDestino", r.destino]]) {
        const s = document.querySelector(sel);
        if (s && [...s.options].some(o => o.value === val)) s.value = val;
      }
      if (aplicada) root.REX_EVENTO?.("traduccion-aplicada", { carpeta });
      try { analizarTraduccion(); } catch { /* sin la pantalla */ }
      v.cerrar(); resultado(carpeta, r, fallo);
    }

    v.q("#rcoNombre").oninput = pintar;
    v.q("#rcoIdioma").onchange = e => { idioma = e.target.value; pintar(); };
    v.q("#rcoOtra").onclick = () => cargar(true);
    v.q("#rcoLista").onclick = e => {
      const b = e.target.closest("button"), id = +e.target.closest("[data-id]")?.dataset.id;
      if (!b || !id) return;
      if (b.hasAttribute("data-ver")) invoke("compartidas_ver", { id }).catch(x => v.decir(String(x), "mal"));
      else usar(id);
    };
    idiomasDeLista();
    await cargar(false);
    return v;
  }

  function resultado(carpeta, r, fallo) {
    const v = RP.ventana(`<div class="rco">
      <dl><div><dt>Frases que entraron</dt><dd>${num(r.puestas)}</dd></div><div><dt>Ya las tenías</dt><dd>${num(r.ya)}</dd></div><div><dt>Faltan</dt><dd>${num(r.faltan)}</dd></div></dl>
      ${r.descartadas ? `<p>${num(r.descartadas)} frases se dejaron fuera por traer códigos raros.</p>` : ""}
      ${fallo ? '<p>Las frases quedaron guardadas, pero no pude ponerlas en el juego. Pulsa «Aplicar al juego» en Traducir.</p>' : ""}</div>
      <p class="msg" role="status" hidden></p>
      <div class="rxd-bot"><button data-cerrar>Cerrar</button><button id="rcoQuitar">Quitar esta traducción</button><button class="si" id="rcoFalta">Traducir lo que falta</button></div>`,
      fallo ? "La traducción se bajó" : "La traducción está puesta");
    if (fallo) v.decir(fallo, "mal");
    v.q("#rcoFalta").hidden = !r.faltan;
    v.q("#rcoFalta").onclick = () => { v.cerrar(); ir("traducir"); };
    v.q("#rcoQuitar").onclick = async () => {
      if (!await confirm("¿Quitar esta traducción? El juego vuelve a su idioma original y REX olvida las frases que bajaste.") || !await RexDialogo.juegoCerrado(carpeta)) return;
      await v.haciendo("Quitando…", async () => {
        // Primero deshacer: así los textos del juego vuelven a ser los originales y se pueden reconocer.
        if (!fallo) await invoke("traduccion_deshacer", { carpeta });
        const n = await invoke("compartidas_olvidar", { carpeta, origen: r.origen, destino: r.destino });
        root.REX_EVENTO?.("traduccion-quitada", { carpeta });
        try { analizarTraduccion(); } catch { /* sin la pantalla */ }
        v.decir(`Traducción quitada: ${num(n)} frases olvidadas.`, "ok");
        v.q("#rcoQuitar").hidden = v.q("#rcoFalta").hidden = true;
      });
    };
    return v;
  }

  /* ---------- publicar ---------- */
  async function publicar() {
    const c = carpetaActual();
    if (!c) return aviso("Primero elige un juego en Traducir.", "var(--warn)");
    const v = RP.ventana(`<div class="rco">
      <p>Tu traducción queda <b>pública en GitHub, con tu usuario de GitHub</b>. Hace falta una cuenta gratis. No se sube el juego ni el texto original.</p>
      <div class="rejilla2">${RP.campo("rcoJuego", "Juego", 120)}${RP.campo("rcoVer", "Versión del juego", 60)}${RP.campo("rcoAutor", "Hecho por", 60)}</div>
      <label class="campo"><span>Notas para quien la use</span><textarea class="entrada" id="rcoNotas" maxlength="500"></textarea></label>
      <div class="rco-paso"><button class="boton" id="rcoCrear" disabled>1. Crear archivo</button></div>
      <div class="rco-paso"><button class="boton" id="rcoAbrir" disabled>2. Abrir GitHub</button><span>Arrastra el archivo a la página y pulsa el botón verde.</span></div>
      <p class="rco-paso" id="rcoArchivo" hidden><span>Archivo:</span> <code data-no-traducir></code></p></div>
      <p class="msg" role="status" hidden></p>
      <div class="rxd-bot"><button data-cerrar>Cerrar</button></div>`, "Publicar mi traducción");
    let base = null, hecho = null;
    const val = i => v.q(i).value.trim();
    // Si cambia la ficha, el archivo ya creado no sirve: hay que crearlo otra vez.
    const vencer = () => { hecho = null; v.q("#rcoAbrir").disabled = true; v.q("#rcoArchivo").hidden = true; };
    v.f.querySelectorAll("input,textarea").forEach(i => i.oninput = vencer);
    v.q("#rcoJuego").value = nombreJuego(c);
    // A propósito no se rellena con el nombre del perfil: esto es público.
    v.q("#rcoAutor").value = localStorage.getItem("rex-parche-autor") || "";
    v.q("#rcoCrear").onclick = async () => {
      if (!val("#rcoJuego")) { v.decir("Escribe el nombre del juego.", "ojo"); return v.q("#rcoJuego").focus(); }
      const datos = { ...base, juego: val("#rcoJuego"), version_juego: val("#rcoVer"), autor: val("#rcoAutor"), notas: val("#rcoNotas") };
      localStorage.setItem("rex-parche-autor", datos.autor);
      await v.haciendo("Creando el archivo…", async () => {
        const r = await invoke("compartidas_guardar", { carpeta: c, datos });
        hecho = { ruta: r.ruta, datos };
        v.q("#rcoArchivo code").textContent = r.ruta.split(/[\\/]/).pop();
        v.q("#rcoArchivo").hidden = false;
        v.decir("Archivo listo. Ahora abre GitHub.", "ok");
      });
      v.q("#rcoAbrir").disabled = !hecho;
    };
    v.q("#rcoAbrir").onclick = () => hecho && invoke("compartidas_publicar", hecho).catch(e => v.decir(String(e), "mal"));
    await v.haciendo("Revisando la traducción…", async () => {
      const p = await invoke("compartidas_preparar", { carpeta: c, ...idiomas() });
      base = p.datos;
      v.q("#rcoVer").value = p.datos.version_juego || "";
      v.decir(`${num(p.datos.textos)} de ${num(p.total)} textos traducidos.`);
    });
    v.q("#rcoCrear").disabled = !base;
    return v;
  }

  /* ---------- al analizar un juego sin traducir ---------- */
  async function sugerir(carpeta, a, caja) {
    if (!a?.unicas || a.ya_traducidas > a.unicas / 10) return;
    const destino = destinoElegido();
    const marca = caja.firstElementChild; // si el análisis se repinta, esta respuesta ya no vale
    const vigente = () => carpetaActual() === carpeta && destinoElegido() === destino && marca?.isConnected;
    try {
      // Primero sin juego (no lee sus archivos): si no hay nada en ese idioma, no se hace nada más.
      const todas = await invoke("compartidas_lista", { carpeta: null, forzar: false });
      if (!todas.entradas.some(e => e.datos.destino === destino) || !vigente()) return;
      const r = await invoke("compartidas_lista", { carpeta, forzar: false });
      const e = r.entradas.find(e => e.datos.destino === destino && e.encaje >= 60);
      if (!e || !vigente() || caja.querySelector(".rco-pista")) return;
      const p = document.createElement("p");
      p.className = "ayuda rco-pista";
      p.innerHTML = `<span>${autorDe(e) ? `<span>Ya hay una traducción de</span> <b data-no-traducir>${h(autorDe(e))}</b> <span>para este juego</span>` : "Ya hay una traducción lista para este juego"}</span><button class="boton sec">Verla</button>`;
      p.querySelector("button").onclick = buscar;
      caja.append(p);
    } catch { /* sin Internet: ni se nota */ }
  }

  /* ---------- en Traducir y en Ctrl+K ---------- */
  function poner() {
    const fila = document.querySelector("#rpaPanel .botones");
    if (!fila || document.getElementById("rcoBuscar")) return;
    fila.insertAdjacentHTML("afterbegin", '<button class="boton" id="rcoBuscar">Buscar traducción lista</button><button class="boton sec" id="rcoPublicar">Publicar la mía</button>');
    fila.querySelector("#rcoBuscar").onclick = buscar;
    fila.querySelector("#rcoPublicar").onclick = publicar;
  }
  poner();
  if (typeof COMANDOS !== "undefined" && Array.isArray(COMANDOS)) COMANDOS.push(["Buscar una traducción lista", buscar], ["Publicar mi traducción", publicar]);
  root.RexCompartidas = { buscar, publicar, sugerir };
})(window);
