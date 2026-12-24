// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Cofre de partidas: copias muy comprimidas de las partidas, por si se borra un juego sin querer.
// Pregunta una vez si se quiere usar; en Ajustes se activa, se apaga y se borra cuando sea.
// Lo pesado está en src-tauri/src/cofre.rs. RexCofre.ofrecer() busca juegos que volvieron sin partidas.
(function (root) {
  "use strict";
  const { $, esc, tr, inv, juegos, juego, lengua } = root.RexSala.u, pag = $("#pag-ajustes");
  if (!pag) return;
  const mal = e => root.aviso(String(e), "var(--bad)"), bien = m => root.aviso(m, "var(--ok)");
  const n1 = (n, d) => n.toLocaleString(lengua(), { maximumFractionDigits: d });
  const peso = b => b < 1024 ? `${b} B` : b < 1048576 ? `${n1(b / 1024, 0)} KB` : `${n1(b / 1048576, 1)} MB`;
  const fecha = id => new Date(id).toLocaleString(lengua(), { dateStyle: "medium", timeStyle: "short" });
  const preguntar = o => root.RexDialogo.preguntar(Object.fromEntries(Object.entries(o).map(([k, v]) => [k, typeof v === "string" && k !== "foco" ? tr(v) : v])));

  /* ---------- Ajustes ---------- */
  const t = document.createElement("div"); t.className = "tarjeta"; t.id = "ajCofre"; t.style.marginBottom = "18px";
  t.innerHTML = `<h2>Cofre de partidas</h2>
    <div class="interruptor"><div>Guardar una copia de mis partidas<small>REX guarda tus partidas muy comprimidas en este PC. Si borras un juego sin querer, al instalarlo otra vez te las devuelve.</small></div><button class="switch" role="switch" aria-checked="false" aria-label="Guardar una copia de mis partidas" data-c="activar"></button></div>
    <div data-lista aria-live="polite"></div>`;
  pag.append(t);
  root.RexAjustes?.sumarModulo({ id: "cheats", tarjetas: ["ajCofre"] });
  let v = null;
  const fila = j => `<div class="rh-fila" data-k="${j.clave}"><div><b data-no-traducir>${esc(j.nombre)}</b>${j.aviso ? `<small>${esc(j.aviso)}</small>` : ""}${j.copias.length ? `<small><span data-no-traducir>${esc(fecha(j.copias[0].id))} · ${peso(j.ocupa)}</span>${j.falta ? " · <span>El juego ya no está en su carpeta</span>" : ""}</small>` : ""}</div>
    ${j.copias.length ? `<select class="entrada" style="width:auto;max-width:220px" aria-label="${esc(tr("Copia"))}" data-no-traducir>${j.copias.map(c => `<option value="${c.id}">${esc(fecha(c.id))}${c.protegida ? " ★" : ""}</option>`).join("")}</select><button class="boton sec mini2" data-c="devolver">Devolver</button>` : ""}<button class="boton sec mini2" data-c="borrar" aria-label="Borrar">✕</button></div>`;
  async function pintar() {
    if (!root.__TAURI__) return;
    try { v = await inv("cofre_ver"); } catch (e) { $("[data-lista]", t).innerHTML = `<p class="ayuda">${esc(e)}</p>`; return; }
    const s = $(".switch", t); s.classList.toggle("on", v.activo); s.setAttribute("aria-checked", v.activo);
    const hay = v.juegos.length;
    $("[data-lista]", t).innerHTML = (hay ? `<p class="ayuda" style="margin:12px 0"><span>Todas las copias ocupan</span> <b data-no-traducir>${peso(v.ocupa)}</b></p>${v.juegos.map(fila).join("")}${v.juegos.some(j => j.copias.some(c => c.protegida)) ? `<p class="ayuda" style="margin-top:10px">★ Copia protegida: es de antes de reinstalar el juego o de perder partidas.</p>` : ""}`
      : v.activo ? `<p class="ayuda" style="margin-top:12px">Todavía no hay copias. REX las hace solo cuando cierras un juego.</p>` : "")
      + (hay || v.activo ? `<div class="botones" style="margin-top:14px">${v.activo ? `<button class="boton sec" data-c="ahora">Guardar ahora</button>` : ""}${hay ? `<button class="boton sec" data-c="todo">Borrar todas las copias</button>` : ""}</div>` : "");
  }

  // A qué juego de la biblioteca van: el de esa carpeta o, si se instaló en otra, el que elija el usuario.
  function destino(j) {
    const igual = juegos().find(x => x.carpeta.toLowerCase() === j.carpeta.toLowerCase());
    if (igual && !j.falta) return Promise.resolve(igual.id);
    const l = juegos().filter(x => x.id !== igual?.id);
    if (!l.length) { root.aviso(tr("Instala el juego otra vez y agrégalo a REX primero."), "var(--warn)"); return Promise.resolve(null); }
    const mismo = l.find(x => x.nombre.toLowerCase() === j.nombre.toLowerCase());
    return new Promise(listo => {
      const f = $(`[data-k="${j.clave}"]`, t); f.querySelector(".rco-a")?.remove();
      const d = document.createElement("div"); d.className = "rh-form rco-a"; d.style.flex = "1 1 100%";
      d.innerHTML = `<label>Poner en <select class="entrada" data-no-traducir>${mismo ? "" : `<option value="">${esc(tr("Elige el juego"))}</option>`}${l.map(x => `<option value="${esc(x.id)}" ${x === mismo ? "selected" : ""}>${esc(x.nombre)}</option>`).join("")}</select></label><button class="boton mini2">Seguir</button>`;
      f.style.flexWrap = "wrap"; f.append(d); $("button", d).onclick = () => { const x = $("select", d).value; if (!x) return $("select", d).focus(); listo(x); d.remove(); }; $("select", d).focus();
    });
  }
  async function devolver(clave, id, idJuego) {
    try { bien(await inv("cofre_devolver", { clave, id, juego: idJuego })); return true; } catch (e) { mal(e); return false; }
  }

  t.addEventListener("click", async ev => {
    const b = ev.target.closest("[data-c]"); if (!b || !v) return;
    const que = b.dataset.c, f = b.closest("[data-k]"), j = f && v.juegos.find(x => x.clave === f.dataset.k);
    try {
      if (que === "activar") {
        const si = !v.activo; await inv("cofre_activar", { si });
        if (si) setTimeout(pintar, 4000);
        else if (v.juegos.length) root.aviso(tr("Apagado. Las copias que ya tenías siguen ahí hasta que las borres."));
      } else if (que === "ahora") { b.disabled = true; bien(await inv("cofre_guardar")); }
      else if (que === "todo") {
        if (!await preguntar({ titulo: "¿Borrar todas las copias?", texto: "Se borran solo las copias del cofre. Las partidas que tienes en tus juegos siguen igual. No se puede deshacer.", si: "Borrar", no: "Cancelar", peligro: true })) return;
        await inv("cofre_borrar", { clave: null }); bien(tr("Copias borradas"));
      } else if (que === "borrar") {
        if (!await preguntar({ titulo: `${tr("¿Borrar las copias de este juego?")} ${j.nombre}`, texto: j.falta ? "El juego ya no está en su carpeta: esta puede ser la única copia de tus partidas. No se puede deshacer." : "Las partidas que tienes en el juego siguen igual. No se puede deshacer.", si: "Borrar", no: "Cancelar", peligro: true, foco: "no" })) return;
        await inv("cofre_borrar", { clave: j.clave }); bien(tr("Copias borradas"));
      } else if (que === "devolver") {
        const id = +$("select", f).value, a = await destino(j); if (!a) return;
        if (!await preguntar({ titulo: `${tr("¿Devolver las partidas?")} ${juego(a)?.nombre || j.nombre}`, texto: `${fecha(id)}\n${tr("Si el juego ya tiene partidas, REX las guarda antes en el cofre, por si quieres regresar.")}`, si: "Devolver", no: "Cancelar" })) return;
        await devolver(j.clave, id, a);
      }
    } catch (e) { mal(e); }
    pintar();
  });

  /* ---------- preguntas: una sola a la vez y sin tapar nada ---------- */
  const libre = () => !document.hidden && !document.querySelector(".rxd-fondo") && !root.RexVivos?.jugando?.() && !!document.elementFromPoint(innerWidth / 2, innerHeight / 2)?.closest(".app");
  const esperar = async () => { while (!libre()) await new Promise(ok => setTimeout(ok, 1500)); };
  const NO = "rex.cofre.no", vistas = () => { try { return JSON.parse(localStorage.getItem(NO)) || []; } catch (e) { return []; } };
  let ocupado = false;

  async function ofrecer() {
    if (ocupado || !root.__TAURI__) return; ocupado = true;
    try {
      for (const o of await inv("cofre_ofrecer")) {
        const marca = `${o.juego}|${o.clave}|${o.id}`; if (vistas().includes(marca)) continue;
        await esperar();
        const si = await preguntar({ titulo: `${tr("¿Devolver tus partidas?")} ${o.nombre}`, texto: `${tr("Este juego está sin partidas y REX tiene guardada una copia:")}\n${fecha(o.id)}`, si: "Devolver", no: "Ahora no" });
        if (si) await devolver(o.clave, o.id, o.juego);
        else { localStorage.setItem(NO, JSON.stringify([...vistas(), marca].slice(-200))); root.aviso(tr("Siguen guardadas en Ajustes, «Cofre de partidas».")); }
        pintar();
      }
    } catch (e) { console.warn("cofre", e); }
    ocupado = false;
  }

  async function primeraVez() {
    await pintar(); if (!v || v.preguntado) return;
    await esperar(); await new Promise(ok => setTimeout(ok, 1500)); await esperar();
    await pintar(); if (!v || v.preguntado) return; // lo eligió en el comienzo o en Ajustes mientras tanto
    const si = await preguntar({ titulo: "¿Guardar una copia de tus partidas?", texto: "Si algún día borras un juego sin querer, REX te devuelve tu progreso. Las copias van muy comprimidas y se quedan en este PC.\nPuedes activarlo, apagarlo o borrar las copias cuando quieras en Ajustes, «Cofre de partidas».", si: "Sí, guardarlas", no: "Ahora no" });
    try { await inv("cofre_activar", { si }); if (si) { bien(tr("Listo: REX cuidará tus partidas.")); setTimeout(pintar, 4000); } } catch (e) { mal(e); }
    pintar();
  }

  // Lo marcado en el comienzo de 3 pasos: así no se vuelve a preguntar.
  async function elegir(si) {
    if (!root.__TAURI__) return;
    try { await inv("cofre_activar", { si }); } catch (e) { console.warn("cofre", e); }
    await pintar();
  }

  root.RexCofre = { ofrecer, elegir, abrir() { root.RexLateral?.verAjuste(t); root.ir?.("ajustes"); pintar(); } };
  document.addEventListener("click", e => { if (e.target.closest('[data-pag="ajustes"]')) pintar(); });
  if (typeof COMANDOS !== "undefined") COMANDOS.push(["Cofre de partidas", root.RexCofre.abrir]);
  if (root.__TAURI__) setTimeout(primeraVez, 6000);
})(window);
