// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// v10 #1: «¿Qué cierro para jugar?» con casillas. Discord, mensajería, música y torrents
// salen sin marcar. Se recuerda por juego. Primero se cierran por las buenas (como la X);
// a la fuerza solo si lo marcas. Opción de volver a abrirlas al cerrar el juego.
// Sustituye a window.cerrarOtrasApps (app.js) y devuelve { fondo: [exe…], forzar } o false.
(function () {
  const T = window.__TAURI__;
  const invoke = (c, a) => T ? T.core.invoke(c, a) : Promise.reject("Modo demostración");
  const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const clave = id => "rex-cerrar-" + (id || "general");
  const avisar = (t, c) => (window.aviso ? window.aviso(t, c) : console.log(t));

  function ventana(intro, apps, guardado, juegoId) {
    return new Promise(listo => {
      const marcado = a => guardado.marcadas ? guardado.marcadas.includes(a.nombre.toLowerCase()) : a.marcado;
      const fila = a => `<label style="display:flex;gap:.6em;align-items:center;padding:.35em .2em;cursor:pointer">
        <input type="checkbox" data-n="${esc(a.nombre.toLowerCase())}" ${marcado(a) ? "checked" : ""}>
        <span>${esc(a.fondo ? (a.titulo || a.nombre) : a.nombre)}</span>
        ${a.marcado ? "" : '<small style="color:var(--warn)">(llamadas, mensajes o descargas)</small>'}</label>`;
      const con = apps.filter(a => !a.fondo), sin = apps.filter(a => a.fondo);
      const capa = document.createElement("div");
      capa.setAttribute("role", "dialog"); capa.setAttribute("aria-modal", "true");
      capa.style.cssText = "position:fixed;inset:0;z-index:9999;display:grid;place-items:center;background:rgba(0,0,0,.55)";
      capa.innerHTML = `<div style="background:var(--panel-solid,#222);color:inherit;border:1px solid var(--line,#444);border-radius:14px;padding:1.2em 1.4em;max-width:30em;width:92vw;max-height:84vh;overflow:auto">
        <h3 style="margin:0 0 .5em">¿Qué cierro para jugar?</h3>
        <p style="margin:0 0 .8em;opacity:.85">${esc(intro)}</p>
        ${con.length ? `<b>Apps abiertas</b>${con.map(fila).join("")}` : ""}
        ${sin.length ? `<b style="display:block;margin-top:.6em">En segundo plano</b>${sin.map(fila).join("")}` : ""}
        <hr style="border:0;border-top:1px solid var(--line,#444);margin:.8em 0">
        <label style="display:${juegoId ? "flex" : "none"};gap:.6em;padding:.2em"><input type="checkbox" id="rcReabrir" ${guardado.reabrir !== false ? "checked" : ""}> Volver a abrirlas al cerrar el juego</label>
        <label style="display:flex;gap:.6em;padding:.2em"><input type="checkbox" id="rcForzar" ${guardado.forzar ? "checked" : ""}> Si alguna no se cierra, cerrarla a la fuerza (lo no guardado se pierde)</label>
        <p style="font-size:.85em;opacity:.7;margin:.6em 0">Guarda antes lo que estés haciendo. REX, el juego, Windows, Steam y los otros lanzadores no se cierran.</p>
        <div style="display:flex;gap:.6em;justify-content:flex-end;flex-wrap:wrap">
          <button class="boton" data-r="no">No cerrar nada</button>
          <button class="boton" data-r="si">Cerrar las marcadas</button>
        </div></div>`;
      const fin = r => { capa.remove(); document.removeEventListener("keydown", tecla); listo(r); };
      const tecla = e => { if (e.key === "Escape") fin(null); };
      document.addEventListener("keydown", tecla);
      capa.addEventListener("click", e => {
        const b = e.target.closest("button[data-r]");
        if (!b) return;
        if (b.dataset.r === "no") return fin(null);
        fin({
          marcadas: [...capa.querySelectorAll("input[data-n]:checked")].map(i => i.dataset.n),
          reabrir: capa.querySelector("#rcReabrir").checked,
          forzar: capa.querySelector("#rcForzar").checked,
        });
      });
      document.body.appendChild(capa);
      capa.querySelector('button[data-r="si"]').focus();
    });
  }

  async function cerrarOtrasApps(intro, silencioso, juegoId) {
    let apps = [];
    try { apps = (await invoke("apps_abiertas")) || []; } catch (e) { if (!silencioso) avisar(String(e), "var(--bad)"); return; }
    if (!apps.length) { if (!silencioso) avisar("No hay otras apps abiertas"); return; }
    let guardado = {};
    try { guardado = JSON.parse(localStorage.getItem(clave(juegoId)) || "{}"); } catch { }
    const r = await ventana(intro, apps, guardado, juegoId);
    if (!r) return false;
    try { localStorage.setItem(clave(juegoId), JSON.stringify(r)); } catch { }
    const elegidas = apps.filter(a => r.marcadas.includes(a.nombre.toLowerCase()));
    // Lo de segundo plano que marcaste también lo cierra el ayudante de administrador (Extremo).
    const fondo = [...new Set(apps.filter(a => a.fondo && r.marcadas.includes(a.nombre.toLowerCase())).map(a => a.nombre.toLowerCase() + ".exe"))];
    if (!elegidas.length) return { fondo, forzar: r.forzar };
    const pids = elegidas.flatMap(a => a.pids);
    if (!juegoId) r.reabrir = false; // fuera de «Jugar» no hay cuándo volver a abrirlas
    const c = await invoke("apps_cerrar", { pids, forzar: false, reabrir: r.reabrir }).catch(e => (avisar(String(e), "var(--bad)"), null));
    if (c?.cerradas.length) avisar("✓ Cerradas: " + c.cerradas.join(", "));
    if (c?.siguen.length) {
      if (r.forzar) {
        const f = await invoke("apps_cerrar", { pids: c.siguen.flatMap(a => a.pids), forzar: true, reabrir: r.reabrir }).catch(e => (avisar(String(e), "var(--bad)"), null));
        if (f?.cerradas.length) avisar("✓ Forzadas: " + f.cerradas.join(", "));
        if (f?.siguen.length) avisar("No pude cerrar: " + f.siguen.map(a => a.nombre).join(", "), "var(--warn)");
      } else {
        avisar("Siguen abiertas (quizá te preguntan si guardar o se fueron a la bandeja): " + c.siguen.map(a => a.nombre).join(", "), "var(--warn)");
      }
    }
    return { fondo, forzar: r.forzar };
  }
  window.cerrarOtrasApps = cerrarOtrasApps;
})();
