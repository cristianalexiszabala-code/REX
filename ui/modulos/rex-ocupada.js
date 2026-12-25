/*! REX · ¿la página tiene algo a medias? Lo pregunta REX antes de suspenderla mientras juegas
 *  (webview_ram.rs). Suspendida no corren scripts ni temporizadores. Se carga justo después de
 *  rex-seguridad.js (usa rexEnvolver) y antes de app.js.
 */
(function (root) {
  "use strict";
  const pendientes = new Map(); // orden → cuántas esperan respuesta
  const sonando = new Set();
  root.rexEnvolver?.((c, a, o, sig) => {
    pendientes.set(c, (pendientes.get(c) || 0) + 1);
    return Promise.resolve(sig(c, a, o)).finally(() => { const n = pendientes.get(c) - 1; n ? pendientes.set(c, n) : pendientes.delete(c); });
  });
  const P = root.HTMLMediaElement?.prototype;
  if (P) {
    const play = P.play;
    P.play = function () { sonando.add(this); return play.apply(this, arguments); };
  }
  root.__rexOcupada = () => {
    for (const a of sonando) if (a.paused || a.ended) sonando.delete(a);
    // Un video en bucle y sin sonido es un fondo animado: no cuenta.
    const suena = [...sonando].some(a => !(a.muted && a.loop));
    // false = nada; si no, qué la ocupa (sale en el registro).
    return [...pendientes.keys(), suena && "sonido", root.speechSynthesis?.speaking && "voz"].filter(Boolean).join(", ") || false;
  };
})(window);
