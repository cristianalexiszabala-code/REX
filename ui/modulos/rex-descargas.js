// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// v10 #4: barra de progreso con «Cancelar» para cualquier descarga grande (emuladores,
// núcleos, BepInEx). Escucha el evento «descarga» de descargas.rs; no toca otras páginas.
(function () {
  const T = window.__TAURI__;
  if (!T) return;
  const filas = new Map();
  let caja = null;
  const mb = n => (n / 1048576).toFixed(1) + " MB";
  function contenedor() {
    if (caja) return caja;
    caja = document.createElement("div");
    caja.setAttribute("aria-live", "polite");
    caja.style.cssText = "position:fixed;right:16px;bottom:16px;z-index:9000;display:flex;flex-direction:column;gap:8px;width:min(320px,90vw)";
    document.body.appendChild(caja);
    return caja;
  }
  function fila(id, nombre) {
    let f = filas.get(id);
    if (f && !f.dataset.fin) return f;
    f?.remove(); // la de antes ya terminó o se canceló: empieza una nueva
    f = document.createElement("div");
    f.style.cssText = "background:var(--panel-solid,#222);border:1px solid var(--line,#444);border-radius:12px;padding:10px 12px;font-size:.9em";
    f.innerHTML = `<div style="display:flex;justify-content:space-between;gap:8px"><b class="n"></b><button class="boton" style="padding:2px 10px">Cancelar</button></div>
      <div style="height:6px;background:rgba(255,255,255,.12);border-radius:3px;margin:6px 0;overflow:hidden"><div class="b" style="height:100%;width:0;background:var(--accent,#9b6dff);transition:width .3s"></div></div>
      <small class="t"></small>`;
    f.querySelector(".n").textContent = "Bajando " + nombre;
    f.querySelector("button").onclick = () => T.core.invoke("descarga_cancelar", { id }).catch(() => {});
    contenedor().appendChild(f);
    filas.set(id, f);
    return f;
  }
  function quitar(id, f, ms) {
    f.dataset.fin = "1";
    setTimeout(() => { f.remove(); if (filas.get(id) === f) filas.delete(id); }, ms);
  }
  T.event.listen("descarga", e => {
    const { id, nombre, hechos, total, fase } = e.payload || {};
    const f = fila(id, nombre);
    const b = f.querySelector(".b"), t = f.querySelector(".t");
    if (fase === "bajando") {
      const p = total ? Math.min(100, Math.round(hechos * 100 / total)) : null;
      b.style.width = (p ?? 50) + "%";
      t.textContent = p != null ? `${p} % · ${mb(hechos)} de ${mb(total)}` : mb(hechos);
    } else {
      f.querySelector("button").remove();
      b.style.width = fase === "lista" ? "100%" : b.style.width;
      if (fase !== "lista") b.style.background = "var(--bad,#f66)";
      t.textContent = fase === "lista" ? "✓ Descargado" : fase === "cancelada" ? "Cancelada" : "Falló (mira el aviso)";
      quitar(id, f, fase === "lista" ? 2500 : 5000);
    }
  });
})();
