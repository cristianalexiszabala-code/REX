/*! REX Idioma · puente v1.0
 *  Cárgalo justo DESPUÉS de rex-idioma.js y de los archivos de idiomas (pt.js, fr.js…).
 *  - Añade japonés, coreano y chino a la lista de RexIdioma (la ventana para elegir idioma los muestra).
 *  - Avisa con el evento 'rex:idioma' cada vez que cambia el idioma, para volver a pintar el inicio.
 *  - Los módulos de pantallas (inicio, ajustes, portadas, vacíos) ya traen sus textos hechos a mano
 *    y llevan data-no-traducir, así RexIdioma no los traduce dos veces con el traductor local.
 */
(function (root) {
  'use strict';
  const RI = root.RexIdioma; if (!RI) return;
  const extra = [['ja', '日本語', '🇯🇵'], ['ko', '한국어', '🇰🇷'], ['zh', '中文', '🇨🇳']];
  extra.forEach(x => { if (!RI.IDIOMAS.some(y => y[0] === x[0])) RI.IDIOMAS.push(x); });
  const poner = RI.poner;
  RI.poner = function (l, elegido) {
    const antes = RI.actual; poner(l, elegido);
    if (RI.actual !== antes) root.dispatchEvent(new CustomEvent('rex:idioma', { detail: { idioma: RI.actual, antes } }));
  };
  // Si la app arrancó en un idioma de los nuevos, RexIdioma lo habría cambiado a 'es' antes de conocerlo.
  try { const g = localStorage.getItem('rex-idioma'); if (g && g !== RI.actual && RI.IDIOMAS.some(y => y[0] === g)) RI.poner(g); } catch (e) {}
})(window);
