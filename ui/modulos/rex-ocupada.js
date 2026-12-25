/*! REX · ¿la página tiene algo a medias? Lo pregunta REX antes de suspenderla mientras juegas
 *  (webview_ram.rs). Suspendida no corren scripts ni temporizadores. Se carga justo después de
 *  rex-seguridad.js (usa rexEnvolver) y antes de app.js.
 */
(function (root) {
  "use strict";
  let pendientes = 0;
  const sonando = new Set();
  root.rexEnvolver?.((c, a, o, sig) => {
    pendientes++;
    return Promise.resolve(sig(c, a, o)).finally(() => { pendientes--; });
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
    return pendientes > 0 || suena || !!root.speechSynthesis?.speaking;
  };
})(window);
