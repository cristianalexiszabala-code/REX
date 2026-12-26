// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// «Partidas guardadas» de PS1, PSP y PS2, con los mismos pasos y textos que la app del celular
// (android/movil/rex-play.js, editarPartida). Rust: play_guardadas.rs, el mismo en los dos.
"use strict";
(() => {
  const QUE = [["❤️", "Vida"], ["💰", "Dinero"], ["🔫", "Balas"], ["👤", "Jugador"], ["🔢", "Otro"]];
  const TIPOS = [[0, "Automático"], [1, "Chico (hasta 255)"], [2, "Mediano (hasta 65535)"], [4, "Grande"], [5, "Con decimales"]];
  const dia = s => (s ? new Date(s * 1000).toLocaleString(window.RexIdioma?.actual || "es", { dateStyle: "medium", timeStyle: "short" }) : "");

  function abrir(j) {
    const c = j.consola, juego = { consola: c, id: j.id, serie: j.serie || "" };
    const d = document.createElement("dialog");
    d.className = "emuHoja emuPartidas";
    d.dataset.c = c;
    d.setAttribute("aria-label", "Partidas guardadas");
    document.body.append(d);
    d.onclose = () => d.remove();
    const E = { vista: "lista", todas: false, lista: null, mal: "", bien: "", p: null, que: 1, valor: "", tipo: 0, ficha: "", antes: "", copia: "", copias: [], res: null, nuevos: {}, ocupado: false };
    const de = () => ({ ...juego, cual: E.p?.cual ?? "" });
    const b = (texto, datos, cls = "boton sec") => `<button type="button" class="${cls}" ${datos}>${texto}</button>`;

    async function hacer(f) {
      if (E.ocupado) return;
      E.ocupado = true; E.mal = E.bien = ""; dibujar();
      try { await f(); } catch (e) { E.mal = String(e); }
      E.ocupado = false;
      if (d.open) dibujar();
    }
    const listar = async () => { E.lista = await invoke("guardadas_lista", { juego, todas: E.todas }); };
    const cargar = () => hacer(async () => { E.lista = null; await listar(); });
    const copias = async () => { E.copias = await invoke("guardadas_copias", { juego: de() }); };

    function cuerpo() {
      if (E.vista === "lista") return `<h3>1. Elige la partida</h3>
        ${E.lista ? E.lista.map((p, i) => `<button type="button" class="boton sec emuPartida" data-p="${i}"><b data-no-traducir>${p.protegida ? "🔒 " : ""}${esc(p.titulo)}</b><small>${p.borrada ? "<span>Borrada · volver a la copia</span> · " : ""}<span data-no-traducir>${esc(p.nombre)} · ${Math.ceil(p.bytes / 1024)} KB${p.fecha ? " · " + dia(p.fecha) : ""}</span></small></button>`).join("") || '<p class="ayuda">No veo partidas de este juego. Guarda una vez dentro del juego.</p>' : ""}
        ${c === "ps1" ? "" : b(E.todas ? "Ver solo las de este juego" : "Ver todas", 'data-g="todas"')}
        ${c === "psp" ? b("Traer mis partidas de PPSSPP", 'data-g="traer"') : ""}`;
      if (E.vista === "copias") return `<h3>Volver a una copia</h3><p class="ayuda">${c === "ps2" && !E.p?.cual.startsWith("rex:") ? "Vuelve la tarjeta de memoria entera, con todos sus juegos." : "Vuelve como estaba ese día."}</p>
        ${E.copias.map((x, i) => b(`↶ <span data-no-traducir>${dia(x.fecha)}</span>`, `data-v="${i}"`)).join("") || '<p class="ayuda">Todavía no hay copias.</p>'}
        ${b("← Atrás", `data-g="${E.p.borrada ? "lista" : "buscar"}"`)}`;
      const cabeza = `<p class="ayuda" data-no-traducir><b>${esc(E.p.titulo)}</b> · ${esc(E.p.nombre)}</p>`;
      if (E.p.protegida) return `${cabeza}<div class="emuPaso"><b>🔒 Esta partida está protegida</b><p class="ayuda">Ábrelo desde REX con «Partida que se puede cambiar» en «Sí», guarda una vez dentro del juego y vuelve aquí. También puedes cambiarlo con los trucos del panel del juego y guardar: queda para siempre.</p></div>${b("← Otra partida", 'data-g="lista"')}`;
      const jugador = E.que === 3;
      return `${cabeza}<h3>2. ¿Qué quieres cambiar?</h3>
        <div class="emuBts">${QUE.map(([i, t], n) => b(`${i} <span>${t}</span>`, `data-q="${n}" aria-pressed="${E.que === n}"`, E.que === n ? "boton" : "boton sec")).join("")}</div>
        ${jugador ? `<label><span>Escribe 3 o más números de su ficha, en el orden en que se ven</span><input data-e="ficha" inputmode="numeric" placeholder="78 82 65 90" value="${esc(E.ficha)}"></label>`
          : `<label><span>Escribe el número que ves</span><input data-e="valor" inputmode="decimal" placeholder="500" value="${esc(E.valor)}"></label>
          <label><span>Tipo de número</span><select data-e="tipo">${TIPOS.map(([v, t]) => `<option value="${v}"${E.tipo === v ? " selected" : ""}>${t}</option>`).join("")}</select></label>
          ${E.copias.length ? `<label><span>¿Salen muchos? Compara con una copia</span><select data-e="copia"><option value="">No comparar</option>${E.copias.map(x => `<option value="${esc(x.copia)}"${E.copia === x.copia ? " selected" : ""} data-no-traducir>${dia(x.fecha)}</option>`).join("")}</select></label>
          ${E.copia ? `<label><span>En esa copia tenías</span><input data-e="antes" inputmode="decimal" value="${esc(E.antes)}"></label>` : ""}` : ""}`}
        ${b("🔍 Buscar en la partida", 'data-g="ver"', "boton")}
        ${resultados()}
        <div class="emuBts">${b("↶ Volver a una copia", 'data-g="copias"')}${b("← Otra partida", 'data-g="lista"')}</div>
        <p class="ayuda">Algunos juegos revisan la partida y la rechazan si alguien la cambió. Si pasa, vuelve a la copia y hazlo con los trucos del panel del juego, guardando dentro del juego.</p>`;
    }

    function resultados() {
      const r = E.res;
      if (!r) return "";
      if (!r.lista.length) return '<p class="ayuda">No lo encontré. Revisa el número o prueba otro tipo.</p>';
      const entrada = (k, hoy) => `<input data-n="${k}" inputmode="decimal" placeholder="${esc(hoy)}" value="${esc(E.nuevos[k] ?? "")}" aria-label="Número nuevo">`;
      const donde = r.cuantos === 1 ? "<span>Salió en un sitio.</span>"
        : `<span>Sitios donde salió:</span> <span data-no-traducir>${r.cuantos}${r.cuantos > r.lista.length ? ` (${r.lista.length})` : ""}.</span> <span>Si son muchos, juega, haz que cambie, guarda y compara con la copia.</span>`;
      return `<h3>3. Cambia y guarda</h3><p class="ayuda">${donde} <span>Escribe el número nuevo.</span></p>
        ${r.ficha ? r.lista.map((x, i) => `<div class="emuSitios"><small><span>Ficha</span> <span data-no-traducir>${i + 1}</span></small>${r.ficha.map((v, n) => entrada(`${x.d + n * x.sep}:${x.tipo}`, v)).join("")}</div>`).join("")
          : `${r.lista.length > 1 ? `<label><span>Poner este número en todos los de la lista</span><input data-e="todos" inputmode="decimal"></label>` : ""}
          <div class="emuSitios">${r.lista.map((x, i) => `<label><span><span>Sitio</span> <span data-no-traducir>${i + 1}: ${x.valor}</span></span>${entrada(`${x.d}:${x.tipo}`, x.valor)}</label>`).join("")}</div>`}
        ${b("💾 Cambiar y guardar", 'data-g="guardar"', "boton")}`;
    }

    const CLAVES = ["data-g", "data-p", "data-q", "data-v", "data-e", "data-n"];
    const clave = e => CLAVES.map(k => e.getAttribute(k)).join();
    function dibujar() {
      const antes = d.scrollTop, foco = d.contains(document.activeElement) ? clave(document.activeElement) : null;
      d.innerHTML = `<div class="emuHojaCuerpo"><h2>💾 Partidas guardadas</h2><p class="ayuda" data-no-traducir>${esc(j.nombre)}</p><p class="emuNota">REX guarda una copia antes. Cierra el juego primero.</p>
        ${cuerpo()}
        ${E.ocupado ? '<p class="ayuda" role="status">Un momento…</p>' : ""}${E.mal ? `<p class="emuFallo" role="alert">${esc(E.mal)}</p>` : ""}${E.bien ? `<p class="emuBien" role="status">${esc(E.bien)}</p>` : ""}
        ${b("Cerrar", 'data-g="cerrar"')}</div>`;
      d.scrollTop = antes;
      // El foco vuelve a donde estaba; si eso ya no existe, al primero (así siguen sirviendo Tab y Esc).
      const todos = [...d.querySelectorAll("button, input, select")];
      if (foco !== null) (todos.find(e => clave(e) === foco) || todos[0])?.focus({ preventScroll: true });
    }

    const numero = t => { const n = Number(String(t).trim().replace(",", ".")); return String(t).trim() && Number.isFinite(n) ? n : null; };
    async function ver() {
      E.res = null; E.nuevos = {};
      if (E.que === 3) {
        const valores = E.ficha.split(/\D+/).filter(Boolean).map(Number);
        const lista = await invoke("guardadas_ficha", { juego: de(), valores });
        E.res = { cuantos: lista.length, lista, ficha: valores };
        return;
      }
      const valor = numero(E.valor);
      if (valor === null) throw "Escribe el número que ves en el juego";
      let antes = null;
      if (E.copia) {
        if (numero(E.antes) === null) throw "Escribe cuánto tenías en esa copia";
        antes = { copia: E.copia, valor: numero(E.antes) };
      }
      E.res = await invoke("guardadas_buscar", { juego: de(), valor, tipo: E.tipo, antes });
    }

    d.oninput = e => {
      const { e: campo, n } = e.target.dataset;
      if (n) E.nuevos[n] = e.target.value;
      if (campo === "todos") d.querySelectorAll("[data-n]").forEach(i => { i.value = e.target.value; E.nuevos[i.dataset.n] = e.target.value; });
      else if (campo === "tipo") E.tipo = +e.target.value;
      else if (campo === "copia") { if (E.copia !== e.target.value) { E.copia = e.target.value; dibujar(); } }
      else if (campo) E[campo] = e.target.value;
    };
    d.onclick = e => {
      if (e.target === d) return d.close();
      const boton = e.target.closest("button");
      if (!boton) return;
      const { g, p, q, v } = boton.dataset;
      if (g === "cerrar") return d.close();
      if (E.ocupado) return;
      if (g === "todas") { E.todas = !E.todas; return cargar(); }
      if (g === "traer") return hacer(async () => {
        const r = await invoke("guardadas_traer");
        await listar();
        E.bien = `Partidas que traje: ${r.traidas}.${r.saltadas ? ` No toqué ${r.saltadas}: en REX ya hay una igual o más nueva.` : ""}`;
      });
      if (g === "lista") { E.vista = "lista"; E.res = null; return cargar(); }
      if (g === "buscar") { E.vista = "buscar"; E.res = null; E.mal = E.bien = ""; return dibujar(); }
      if (p !== undefined) { E.p = E.lista[p]; E.vista = E.p.borrada ? "copias" : "buscar"; E.res = null; E.copia = ""; return hacer(copias); }
      if (q !== undefined) { E.que = +q; E.res = null; return dibujar(); }
      if (g === "ver") return hacer(ver);
      if (g === "copias") { E.vista = "copias"; return hacer(copias); }
      if (v !== undefined) return hacer(async () => {
        await invoke("guardadas_volver", { juego: de(), copia: E.copias[v].copia });
        E.res = null; E.bien = "✓ Listo: volvió esa copia";
        if (E.p.borrada) { E.vista = "lista"; await listar(); }
        else { await copias(); E.vista = "buscar"; }
      });
      if (g === "guardar") return hacer(async () => {
        const cambios = Object.entries(E.nuevos).filter(([, t]) => String(t).trim()).map(([k, t]) => {
          const [dir, tipo] = k.split(":").map(Number), valor = numero(t);
          if (valor === null) throw `«${t}» no es un número`;
          return { d: dir, tipo, valor };
        });
        if (!cambios.length) throw "Escribe al menos un número nuevo";
        await invoke("guardadas_cambiar", { juego: de(), cambios });
        window.RexContar?.("guardado");
        E.res = null; E.valor = ""; E.copia = ""; await copias();
        E.bien = "✓ Guardado. Abre el juego y carga tu partida.";
      });
    };
    d.showModal();
    cargar();
  }

  window.RexEmuPartidas = { abrir };
})();
