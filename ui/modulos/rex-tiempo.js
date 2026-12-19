// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Tiempo restante de una descarga: RexTiempo.falta("voz", hechos, total) → " · faltan unos 2 min" (o "").
// Suaviza la velocidad para que el número no salte y no dice nada los primeros 2 segundos.
(function (root) {
  "use strict";
  const est = {};
  const texto = s => s < 10 ? "unos segundos" : s < 60 ? `unos ${Math.round(s / 5) * 5} s` : s < 3600 ? `unos ${Math.round(s / 60)} min` : `unas ${(s / 3600).toFixed(1).replace(".", ",")} h`;
  function falta(clave, hechos, total) {
    const ahora = performance.now(), e = est[clave];
    if (!e || hechos < e.h) { est[clave] = { t0: ahora, t: ahora, h: hechos, v: 0 }; return ""; }
    const dt = (ahora - e.t) / 1000;
    if (dt >= 0.5) { const v = (hechos - e.h) / dt; e.v = e.v ? e.v * 0.8 + v * 0.2 : v; e.t = ahora; e.h = hechos; }
    if (!total || !e.v || (ahora - e.t0) < 2000 || hechos >= total) return "";
    return " · faltan " + texto((total - hechos) / e.v);
  }
  const olvidar = clave => { delete est[clave]; };
  root.RexTiempo = { falta, olvidar, texto };
})(window);
