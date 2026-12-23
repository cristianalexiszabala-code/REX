// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Usar REX con mando: cruceta o palanca para moverse, A acepta, B vuelve, LB/RB cambia de
// pantalla, Start abre Ajustes y la palanca derecha desplaza. Solo con REX delante y sin juego abierto.
(function (root) {
  "use strict";
  const aj = (k, d) => (root.RexAjustes?.v && k in root.RexAjustes.v ? root.RexAjustes.v[k] : d);
  const H = document.documentElement;
  const SEL = 'button,a[href],select,input:not([type=hidden]):not([type=file]),textarea,summary,[tabindex="0"],[role=switch],[role=button]';
  let o = null, callado = false, raf = 0, previo = [], repetir = null;

  const st = document.createElement("style"); st.textContent = `
[data-rx-mando] :focus{outline:3px solid var(--rx-acento,var(--accent,#9b6dff))!important;outline-offset:3px!important}
[data-rx-mando] .contenido{font-size:1.08em}
.rxm-ayuda{position:fixed;left:50%;bottom:14px;transform:translateX(-50%);z-index:95;display:flex;gap:16px;padding:8px 18px;border-radius:99px;font-size:13px;background:rgba(12,8,20,.92);color:#f5f1ff;border:1px solid rgba(255,255,255,.16);pointer-events:none;transition:opacity var(--rx-t2,.25s)}
.rxm-ayuda b{display:inline-block;min-width:20px;padding:1px 6px;margin-right:5px;text-align:center;border-radius:99px;background:rgba(255,255,255,.16)}`;
  document.head.append(st);

  /* ---------- moverse ---------- */
  const zonaScroll = el => { for (let e = el; e && e !== document.body; e = e.parentElement) if (e.scrollHeight > e.clientHeight + 4 && /(auto|scroll)/.test(getComputedStyle(e).overflowY)) return e; return document.querySelector(".rxa-cont") || document.querySelector(".contenido"); };
  // Se puede tocar si está a la vista y nada lo tapa: así las ventanas abiertas mandan sin lista aparte.
  function alcance() {
    const l = [];
    for (const e of document.querySelectorAll(SEL)) {
      if (e.disabled || e.closest("[aria-hidden=true],[inert],.rexm-capa,#avisos")) continue;
      const r = e.getBoundingClientRect(); if (r.width < 4 || r.height < 4) continue;
      const x = Math.min(Math.max(r.left + r.width / 2, 1), innerWidth - 1), y = Math.min(Math.max(r.top + r.height / 2, 1), innerHeight - 1);
      if (y < r.top || y > r.bottom || x < r.left || x > r.right) continue;
      const enc = document.elementFromPoint(x, y); if (enc && (e.contains(enc) || enc.contains(e) && enc.closest(SEL) === e || e.labels && [...e.labels].some(q => q.contains(enc)))) l.push([e, r]);
    }
    return l;
  }
  function mover(dx, dy) {
    const l = alcance(), act = document.activeElement, yo = l.find(([e]) => e === act);
    if (yo && dx && (act.tagName === "SELECT" || act.type === "range")) return ajustar(act, dx);
    if (!yo) { const p = l.find(([e]) => e.closest(".pagina.visible,.rxa-cont,.rxd-caja,.modal")) || l[0]; return p && enfocar(p[0]); }
    const a = yo[1], ax = a.left + a.width / 2, ay = a.top + a.height / 2; let mejor = null, punt = Infinity;
    for (const [e, r] of l) {
      if (e === act || act.contains(e) && !dx && !dy) continue;
      const bx = r.left + r.width / 2, by = r.top + r.height / 2;
      const adelante = dx ? (dx > 0 ? r.left - a.right : a.left - r.right) : (dy > 0 ? r.top - a.bottom : a.top - r.bottom);
      if (adelante < -Math.min(dx ? a.width : a.height, dx ? r.width : r.height) * .5 || (dx ? (bx - ax) * dx : (by - ay) * dy) <= 2) continue;
      // Lo que se cruza en línea recta gana; lo que queda de lado pesa el triple.
      const lado = dx ? Math.max(0, r.top - a.bottom, a.top - r.bottom) + Math.abs(by - ay) * .1 : Math.max(0, r.left - a.right, a.left - r.right) + Math.abs(bx - ax) * .1;
      if (dy && lado > innerWidth * .3) continue; // bajar no es irse al otro lado de la pantalla
      const s = Math.max(0, adelante) + lado * 3; if (s < punt) { punt = s; mejor = e; }
    }
    const z = zonaScroll(act), queda = dy && z && (dy > 0 ? z.scrollTop + z.clientHeight < z.scrollHeight - 4 : z.scrollTop > 4);
    // Antes de saltar lejos (al menú o a la barra), mostrar lo que falta de esta lista.
    if (queda && z.contains(act) && (!mejor || !z.contains(mejor))) {
      z.scrollBy({ top: dy * z.clientHeight * .5, behavior: "instant" }); const l2 = alcance().filter(([e, r]) => e !== act && z.contains(e) && (dy > 0 ? r.top > act.getBoundingClientRect().bottom - 4 : r.bottom < act.getBoundingClientRect().top + 4));
      const cerca = l2.sort((p, q) => Math.abs(p[1].top - act.getBoundingClientRect().top) + Math.abs(p[1].left - a.left) * .5 - Math.abs(q[1].top - act.getBoundingClientRect().top) - Math.abs(q[1].left - a.left) * .5)[0];
      return cerca && enfocar(cerca[0]);
    }
    if (mejor) enfocar(mejor);
  }
  function enfocar(e) { e.focus({ preventScroll: true }); e.scrollIntoView({ block: "nearest", behavior: H.dataset.rxAnim === "no" ? "instant" : "smooth" }); }
  function ajustar(e, d) {
    if (e.tagName === "SELECT") { const n = e.selectedIndex + d; if (n < 0 || n >= e.options.length) return; e.selectedIndex = n; }
    else d > 0 ? e.stepUp() : e.stepDown();
    e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true }));
  }
  function aceptar() { const e = document.activeElement; if (e && e !== document.body && !/^(SELECT|TEXTAREA)$/.test(e.tagName)) e.click(); else mover(0, 1); }
  function volver() {
    const capa = document.querySelector(".rxa:not(.emb),.rxd-fondo,.rcm,#paleta.abierta"), pag = document.querySelector(".pagina.visible")?.id.slice(4);
    const e = new KeyboardEvent("keydown", { key: "Escape", bubbles: true, cancelable: true });
    (document.activeElement || document.body).dispatchEvent(e);
    // Una pestaña del juego no está en el menú de al lado: volver es ir a la biblioteca.
    if (!e.defaultPrevented && !capa && pag && !document.querySelector(`.nav-item[data-pag="${pag}"]`)) root.ir("biblioteca");
  }
  function pantalla(d) {
    if (document.querySelector(".rxa:not(.emb),.rxd-fondo")) return;
    const l = [...document.querySelectorAll(".nav-item")].filter(b => b.offsetParent), i = l.findIndex(b => b.classList.contains("activo"));
    const b = l[(i + d + l.length) % l.length]; if (b) { b.click(); b.focus({ preventScroll: true }); }
  }

  /* ---------- leer el mando ---------- */
  const ACC = { 0: aceptar, 1: volver, 4: () => pantalla(-1), 5: () => pantalla(1), 9: () => document.querySelector("#ajustesTodos")?.click() };
  function leer(g) {
    const x = g.axes[0] || 0, y = g.axes[1] || 0, p = i => !!g.buttons[i]?.pressed, b = g.buttons.map(q => q.pressed);
    const dir = p(12) || y < -.6 ? "0,-1" : p(13) || y > .6 ? "0,1" : p(14) || x < -.6 ? "-1,0" : p(15) || x > .6 ? "1,0" : "";
    if (dir || b.some(Boolean)) usar();
    for (const i in ACC) if (b[i] && !previo[i]) ACC[i]();
    previo = b;
    const t = performance.now();
    if (!dir) repetir = null;
    else if (!repetir || repetir.dir !== dir) { repetir = { dir, sig: t + 380 }; mover(...dir.split(",").map(Number)); }
    else if (t > repetir.sig) { repetir.sig = t + 110; mover(...dir.split(",").map(Number)); }
    const s = g.axes[3] || 0; if (Math.abs(s) > .25) zonaScroll(document.activeElement)?.scrollBy({ top: s * 18, behavior: "instant" });
  }
  let ayudaT = 0, avisado = false;
  function usar() {
    if ("rxMando" in H.dataset) return;
    H.dataset.rxMando = "";
    if (avisado) return; avisado = true;
    const d = document.createElement("div"); d.className = "rxm-ayuda"; d.innerHTML = "<span><b>A</b>Aceptar</span><span><b>B</b>Volver</span><span><b>LB</b><b>RB</b>Cambiar de pantalla</span><span><b>☰</b>Ajustes</span>";
    document.body.append(d); clearTimeout(ayudaT); ayudaT = setTimeout(() => { d.style.opacity = 0; setTimeout(() => d.remove(), 400); }, 7000);
  }
  // Con ratón o teclado se quita el marco del mando. Mover poquito el ratón no cuenta.
  addEventListener("pointerdown", e => { if (e.isTrusted) delete H.dataset.rxMando; });
  addEventListener("mousemove", e => { if (Math.abs(e.movementX) + Math.abs(e.movementY) > 12) delete H.dataset.rxMando; }, { passive: true });

  const conectados = () => [...(navigator.getGamepads?.() || [])].filter(g => g?.connected);
  function bucle() {
    raf = 0; const l = conectados(); if (!l.length) return;
    if (!callado && document.hasFocus() && !o.jugando() && aj("acc.mando", true)) leer(l.find(g => g.buttons.some(b => b.pressed)) || l.sort((a, b) => b.timestamp - a.timestamp)[0]);
    else previo = l[0].buttons.map(() => true); // al volver a REX, soltar antes de contar
    raf = requestAnimationFrame(bucle);
  }
  const arrancar = () => { if (!raf) raf = requestAnimationFrame(bucle); };
  function iniciar(op) { o = op; addEventListener("gamepadconnected", arrancar); arrancar(); }
  root.RexMando = { callar: si => (callado = si), iniciar, mover, aceptar, volver, pantalla };
})(window);
