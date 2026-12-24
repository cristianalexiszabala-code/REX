// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Lo que no hace falta para mostrar REX se carga después: los demás idiomas, el árbol de
// crecimiento y el tutorial. El idioma en uso sí se carga aquí mismo, antes de pintar nada.
(function () {
  "use strict";
  const IDIOMAS = { en: "ajustes.en", pt: "pt", fr: "fr", de: "de", it: "it", ja: "ja", ko: "ko", zh: "zh" };
  const hoy = window.RexIdioma?.actual || localStorage.getItem("rex-idioma") || "es";
  if (IDIOMAS[hoy]) document.write(`<script src="idiomas/${IDIOMAS[hoy]}.js"><\/script>`);
  if (hoy === "en") document.write(`<script src="idiomas/textos.en.js"><\/script>`);
  const luego = Object.keys(IDIOMAS).filter(l => l !== hoy).map(l => `idiomas/${IDIOMAS[l]}.js`).concat(hoy === "en" ? [] : "idiomas/textos.en.js", "modulos/rex-tutorial.js", "modulos/rex-crecimiento.js");
  const poner = () => luego.splice(0).forEach(src => { const s = document.createElement("script"); s.src = src; s.async = false; document.head.append(s); });
  // Al primer respiro después de cargar la página, y como mucho a los 3 s.
  addEventListener("load", () => (window.requestIdleCallback ? requestIdleCallback(poner, { timeout: 3000 }) : setTimeout(poner, 500)));
})();
