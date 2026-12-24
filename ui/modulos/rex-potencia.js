// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// v0.39: perfil «Potencia máxima». Antes de jugar, REX dice qué extras sirven en este equipo
// (y por qué no los demás) y el usuario marca cuáles quiere: REX avisa, el usuario decide.
// Se recuerda por juego. window.elegirPotencia(id) → [ids] o null (cancelado).
// window.volverFabrica() = botón «Volver a fábrica ahora».
(function () {
  const T = window.__TAURI__;
  const invoke = (c, a) => T ? T.core.invoke(c, a) : Promise.reject("Modo demostración");
  const esc = s => String(s).replace(/[&<>"]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" }[c]));
  const clave = id => "rex-potencia-" + (id || "general");
  const avisar = (t, c) => (window.aviso ? window.aviso(t, c) : console.log(t));

  async function volverFabrica() {
    try { avisar(await invoke("potencia_volver_fabrica")); }
    catch (e) { avisar(String(e), "var(--bad)"); }
  }

  function ventana(extras, guardado) {
    return new Promise(listo => {
      // La primera vez nada va marcado: el usuario elige.
      const fila = x => `<label style="display:flex;gap:.6em;align-items:flex-start;padding:.45em .2em;${x.disponible ? "cursor:pointer" : "opacity:.6"}">
        <input type="checkbox" data-x="${esc(x.id)}" ${x.disponible ? "" : "disabled"} ${x.disponible && guardado.includes(x.id) ? "checked" : ""} style="margin-top:.25em">
        <span><b>${esc(x.nombre)}</b><br><small>${esc(x.que_hace)}</small><br>
        <small style="color:${x.disponible ? "var(--ok,#7c7)" : "var(--warn,#fc6)"}">${esc(x.detalle)}</small></span></label>`;
      const capa = document.createElement("div");
      capa.setAttribute("role", "dialog"); capa.setAttribute("aria-modal", "true");
      capa.style.cssText = "position:fixed;inset:0;z-index:9999;display:grid;place-items:center;background:rgba(0,0,0,.55)";
      capa.innerHTML = `<div style="background:var(--panel-solid,#222);color:inherit;border:1px solid var(--line,#444);border-radius:14px;padding:1.2em 1.4em;max-width:32em;width:92vw;max-height:84vh;overflow:auto">
        <h3 style="margin:0 0 .5em">Potencia máxima</h3>
        <p style="margin:0 0 .6em;opacity:.85">Todo lo de Extremo y, además, lo que marques aquí. Solo dura mientras juegas.</p>
        ${extras.map(fila).join("")}
        <p style="font-size:.85em;opacity:.75;margin:.7em 0">Si REX o el PC se cierran a mitad de partida, REX te avisa al abrirlo para devolver todo, o hazlo ya con «Volver a fábrica».</p>
        <div style="display:flex;gap:.6em;justify-content:flex-end;flex-wrap:wrap">
          <button class="boton sec" data-r="fabrica" title="Quita ahora el overclock y lo demás si quedó puesto">Volver a fábrica</button>
          <button class="boton sec" data-r="no">Cancelar</button>
          <button class="boton" data-r="si">Jugar</button>
        </div></div>`;
      const fin = r => { capa.remove(); document.removeEventListener("keydown", tecla); listo(r); };
      const tecla = e => { if (e.key === "Escape") fin(null); };
      document.addEventListener("keydown", tecla);
      capa.addEventListener("click", e => {
        const b = e.target.closest("button[data-r]");
        if (!b) return;
        if (b.dataset.r === "fabrica") return volverFabrica();
        if (b.dataset.r === "no") return fin(null);
        fin([...capa.querySelectorAll("input[data-x]:checked")].map(i => i.dataset.x));
      });
      document.body.appendChild(capa);
      capa.querySelector('button[data-r="si"]').focus();
    });
  }

  async function elegirPotencia(juegoId) {
    let extras = [];
    try { extras = (await invoke("potencia_revisar")) || []; } catch (e) { avisar(String(e), "var(--bad)"); return null; }
    let guardado = [];
    try { guardado = JSON.parse(localStorage.getItem(clave(juegoId)) || "[]"); } catch { }
    const r = await ventana(extras, Array.isArray(guardado) ? guardado : []);
    if (r) localStorage.setItem(clave(juegoId), JSON.stringify(r));
    return r;
  }

  // Si el PC se apagó a mitad de partida, la energía o los servicios pudieron quedar cambiados.
  setTimeout(async () => {
    try {
      if (!T || !window.RexPreguntar || !(await invoke("potencia_pendiente"))) return;
      if (await window.RexPreguntar("Quedaron ajustes de tu última partida", "<p>El PC se apagó o REX se cerró antes de devolverlos: energía al máximo o servicios de Windows en pausa. Windows te pedirá permiso para dejarlos como estaban.</p>", "Devolverlos ahora", "Después")) volverFabrica();
    } catch { }
  }, 12000);

  window.elegirPotencia = elegirPotencia;
  window.volverFabrica = volverFabrica;
})();
