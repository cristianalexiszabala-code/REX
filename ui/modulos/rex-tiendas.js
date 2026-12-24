// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// v0.38: «Importar de Steam, GOG, Epic y Rockstar» en la Biblioteca y «Limpieza de REX» en Ajustes.
"use strict";
(() => {
  const preguntar = (t, h, si) => window.RexPreguntar ? window.RexPreguntar(t, h, si, "Cancelar") : Promise.resolve(confirm(t));
  const mb = b => b >= 1e9 ? (b / 1e9).toFixed(1) + " GB" : b >= 1e6 ? Math.round(b / 1e6) + " MB" : Math.max(1, Math.round(b / 1e3)) + " KB";

  /* ---------- Biblioteca: importar de las tiendas ---------- */
  const bt = document.getElementById("bibTiendas");
  if (bt) bt.onclick = async () => {
    const txt = bt.textContent;
    bt.disabled = true; bt.textContent = "Buscando juegos…";
    try {
      const r = await invoke("tiendas_importar");
      const vistos = [r.steam && `Steam ${r.steam}`, r.gog && `GOG ${r.gog}`, r.epic && `Epic ${r.epic}`, r.rockstar && `Rockstar ${r.rockstar}`].filter(Boolean).join(", ");
      if (!vistos) aviso(r.launcher_rockstar ? "Tienes el Launcher de Rockstar, pero sin juegos instalados. Tampoco vi juegos de Steam, GOG ni Epic" : "No encontré juegos instalados de Steam, GOG, Epic ni Rockstar en este equipo");
      else aviso(r.agregados.length ? `${r.agregados.length} juego(s) nuevo(s) en tu biblioteca (${vistos})` : `Ya tenías todos (${vistos})`);
      if (r.saltados.length) console.warn("REX tiendas: no pude leer", r.saltados);
      if (typeof cargarBiblioteca === "function") await cargarBiblioteca();
    } catch (e) { aviso(String(e), "#f55"); }
    bt.disabled = false; bt.textContent = txt;
  };

  /* ---------- Ajustes: limpieza ---------- */
  const pag = document.getElementById("pag-ajustes");
  if (!pag) return;
  const t = document.createElement("div");
  t.className = "tarjeta"; t.id = "ajLimpieza"; t.style.marginBottom = "18px";
  window.RexAjustes?.sumarModulo({ id: "datos", tarjetas: ["ajLimpieza"] });
  t.innerHTML = `<h2>Limpieza de REX</h2><p class="ayuda" style="margin:-4px 0 12px">Mira cuánto ocupa lo que REX guarda y borra lo que no uses. Siempre te pregunta antes. Tus juegos y partidas actuales no se tocan.</p>
    <div id="limpiezaLista"><button class="boton sec" id="limpiezaMedir">🧹 Ver cuánto ocupa</button></div>`;
  pag.append(t);
  const lista = t.querySelector("#limpiezaLista");
  let cosas = [];

  window.RexLimpieza = { abrir() { window.RexLateral?.verAjuste(t); window.ir?.("ajustes"); medir(); } };
  async function medir() {
    lista.innerHTML = `<p class="ayuda">Midiendo…</p>`;
    try { cosas = await invoke("limpieza_medir"); } catch (e) { lista.innerHTML = `<p class="ayuda">${esc(e)}</p>`; return; }
    const total = cosas.reduce((a, c) => a + c.bytes, 0);
    const seguros = cosas.filter(c => c.seguro);
    lista.innerHTML = !cosas.length ? `<p class="ayuda">REX casi no ocupa nada. Nada que limpiar.</p>` :
      `<p class="ayuda">En total: <b>${mb(total)}</b></p>` +
      cosas.map(c => `<div style="display:flex;gap:10px;align-items:center;padding:6px 0;border-top:1px solid rgba(255,255,255,.08)">
        <div style="flex:1"><b>${esc(c.nombre)}</b> · ${mb(c.bytes)}${c.seguro ? " · <small>se puede borrar sin perder nada</small>" : ""}<br><small class="ayuda">${esc(c.detalle)}</small></div>
        <button class="boton mini ${c.seguro ? "" : "sec"}" data-borrar="${esc(c.id)}">Borrar</button></div>`).join("") +
      `<div style="display:flex;gap:8px;margin-top:10px">${seguros.length ? `<button class="boton" data-seguro>Limpiar lo que sobra (${mb(seguros.reduce((a, c) => a + c.bytes, 0))})</button>` : ""}<button class="boton sec" data-medir>Volver a medir</button></div>`;
  }

  async function borrar(ids) {
    let libre = 0, fallos = [];
    for (const id of ids) { try { libre += await invoke("limpieza_borrar", { id }); } catch (e) { fallos.push(String(e)); } }
    if (fallos.length) aviso(fallos[0], "#f55");
    if (libre) aviso(`Listo: liberé ${mb(libre)}`);
    medir();
  }

  lista.addEventListener("click", async ev => {
    const b = ev.target.closest("button"); if (!b) return;
    if (b.id === "limpiezaMedir" || b.dataset.medir !== undefined) return medir();
    if (b.dataset.seguro !== undefined) {
      const s = cosas.filter(c => c.seguro);
      if (await preguntar("¿Limpiar lo que sobra?", `<p>Se borra:</p><ul>${s.map(c => `<li>${esc(c.nombre)} (${mb(c.bytes)})</li>`).join("")}</ul><p>Nada de esto hace falta: REX lo vuelve a crear si lo necesita.</p>`, "Borrar")) borrar(s.map(c => c.id));
      return;
    }
    const c = cosas.find(x => x.id === b.dataset.borrar); if (!c) return;
    if (await preguntar(`¿Borrar «${c.nombre}»?`, `<p>${esc(c.detalle)}</p><p>Libera ${mb(c.bytes)}. ${c.seguro ? "" : "<b>No se puede deshacer.</b>"}</p>`, "Borrar")) borrar([c.id]);
  });
})();
