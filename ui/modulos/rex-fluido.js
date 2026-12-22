// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Fluidez: la biblioteca se reacomoda deslizándose, y si REX va lento unos segundos
// baja solo los efectos (solo hasta cerrar REX; no cambia tus ajustes).
(function (root) {
  "use strict";
  const aj = (k, d) => (root.RexAjustes?.v && k in root.RexAjustes.v ? root.RexAjustes.v[k] : d);
  const H = document.documentElement;
  const conAnim = () => H.dataset.rxAnim !== "no" && aj("anim.reducir", "sistema") !== "si" && !(aj("anim.reducir", "sistema") === "sistema" && matchMedia("(prefers-reduced-motion: reduce)").matches);

  const st = document.createElement("style"); st.textContent = `
.juego.rfl-ya{animation:none!important}
:root[data-rx-lento] :is(.tarjeta,.juego,.boton,.rxa-tarj,.modal){box-shadow:none!important}
:root[data-rx-lento] *{backdrop-filter:none!important;-webkit-backdrop-filter:none!important}
:root[data-rx-lento]{--rx-panel:rgba(16,11,26,.92)!important}:root[data-rx-lento] body{--panel:var(--panel-solid)!important}`;
  document.head.append(st);

  /* ---------- biblioteca que se reacomoda ---------- */
  const MAX = 80; // con más portadas, medirlas y moverlas a todas ya se nota
  function reacomodar(pintar, args) {
    const caja = document.querySelector("#juegos"), ver = caja?.offsetParent && conAnim() && caja.children.length <= MAX;
    const antes = new Map(); if (ver) for (const c of caja.children) if (c.dataset.id && c.offsetParent) antes.set(c.dataset.id, c.getBoundingClientRect());
    pintar(...args);
    if (!antes.size || caja.children.length > MAX) return;
    const mover = [];
    for (const c of caja.children) { const a = antes.get(c.dataset.id); if (!a) continue; c.classList.add("rfl-ya"); mover.push([c, a, c.getBoundingClientRect()]); } // leer todo antes de animar
    for (const [c, a, b] of mover) {
      const x = a.left - b.left, y = a.top - b.top; if (!b.width || (Math.abs(x) < 2 && Math.abs(y) < 2)) continue;
      if (b.top > innerHeight && a.top > innerHeight) continue; // no se ve
      c.animate([{ transform: `translate(${x}px,${y}px)` }, { transform: "none" }], { duration: 320 * 100 / (aj("anim.velocidad", 100) || 100), easing: "cubic-bezier(.2,.8,.2,1)" });
    }
  }

  /* ---------- efectos que se bajan solos ---------- */
  let malas = 0, bajado = false, o = null;
  function medir() { // 2 s contando cuadros
    return new Promise(ok => { let n = 0, t0 = 0; const paso = t => { t0 = t0 || t; n++; t - t0 < 2000 ? requestAnimationFrame(paso) : ok((n - 1) / (t - t0) * 1000); }; requestAnimationFrame(paso); });
  }
  const sirve = () => document.visibilityState === "visible" && document.hasFocus() && !o.jugando() && aj("rend.autoBajar", true);
  async function vigilar() {
    if (bajado) return;
    if (sirve()) {
      const t = Date.now(), fps = await medir();
      // Si la ventana perdió el foco a mitad, esa medida no vale.
      if (sirve() && Date.now() - t < 6000) malas = fps < 24 ? malas + 1 : 0;
      if (malas >= 3) return bajar();
    } else malas = 0;
    setTimeout(vigilar, malas ? 1500 : 20000);
  }
  function bajar() {
    bajado = true; H.dataset.rxLento = ""; o.fondo?.calidad?.("baja");
    root.aviso("REX iba lento: quité desenfoques y sombras hasta que lo cierres. Para dejarlo así, elige el modo Liviano en Ajustes.");
  }
  function restaurar() { if (!bajado) return; bajado = false; malas = 0; delete H.dataset.rxLento; setTimeout(vigilar, 20000); }

  function iniciar(op) {
    o = op;
    const pb = root.pintarBiblioteca; root.pintarBiblioteca = (...a) => reacomodar(pb, a);
    setTimeout(vigilar, 15000); // al abrir hay trabajo de sobra: no contar esos segundos
  }
  // Si cambias algo de rendimiento a mano, mandas tú.
  function cambio(k) { if (k === "ui.modo" || k.startsWith("rend.")) restaurar(); }
  root.RexFluido = { iniciar, cambio, medir, bajar, bajado: () => bajado };
})(window);
