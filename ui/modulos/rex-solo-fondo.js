// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Ver solo el fondo: esconde toda la interfaz (tecla at.fondo, F9 de fábrica; botón en Ajustes › Fondo y Ctrl+K).
// Se sale con la misma tecla, Esc o el botón «Volver a REX», que aparece al mover el ratón.
(function (root) {
  "use strict";
  const t = x => (root.RexIdioma?.t ? RexIdioma.t(x) : x);
  const html = document.documentElement;
  let barra = null, reloj = 0, antes = null;
  const activo = () => html.classList.contains("solo-fondo");
  const tecla = () => root.RexEscritorio?.tecla("at.fondo") || "F9";
  function asoma() {
    if (!barra) return;
    barra.classList.add("ver"); html.classList.remove("solo-fondo-quieto");
    clearTimeout(reloj); reloj = setTimeout(() => { barra?.classList.remove("ver"); html.classList.add("solo-fondo-quieto"); }, 2500);
  }
  function entrar() {
    if (activo()) return;
    antes = document.activeElement; antes?.blur?.();
    barra = document.createElement("div"); barra.className = "sf-barra"; barra.setAttribute("role", "status");
    const s = document.createElement("span"); s.textContent = t("Pulsa") + " " + tecla() + " " + t("o Esc para volver");
    const b = document.createElement("button"); b.className = "boton"; b.textContent = t("Volver a REX"); b.onclick = salir;
    barra.append(s, b); document.body.append(barra);
    html.classList.add("solo-fondo");
    addEventListener("pointermove", asoma, { passive: true }); asoma();
  }
  function salir() {
    if (!activo()) return;
    clearTimeout(reloj); removeEventListener("pointermove", asoma);
    html.classList.remove("solo-fondo", "solo-fondo-quieto"); barra?.remove(); barra = null;
    antes?.isConnected && antes.focus?.({ preventScroll: true }); antes = null;
  }
  const alternar = () => (activo() ? salir() : entrar());
  // En captura: con la interfaz escondida, ninguna otra tecla debe tocar botones que no se ven.
  addEventListener("keydown", e => {
    const es = root.RexEscritorio ? RexEscritorio.es(e, "at.fondo") : e.key === "F9";
    if (es) { e.preventDefault(); e.stopImmediatePropagation(); if (!e.repeat) alternar(); return; }
    if (!activo()) return;
    if (e.key === "Escape") { e.preventDefault(); salir(); }
    else if (e.altKey || e.key === "Tab" || e.target.closest?.(".sf-barra")) return; // Alt+F4 y el botón siguen vivos
    e.stopImmediatePropagation();
  }, true);
  document.getElementById("verSoloFondo")?.addEventListener("click", entrar);
  root.RexSoloFondo = { entrar, salir, alternar, activo };
})(window);
