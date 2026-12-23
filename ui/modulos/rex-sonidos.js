/*! REX Sonidos v1.0 · sonidos de interfaz sintetizados (sin archivos)
 *  RexSonidos.clic() .hover() .ok() .error() .logro() .abrir() .cerrar()
 *  RexSonidos.enlazar(document)  -> clic suave en todos los botones
 *  RexSonidos.volumen = 0.5; RexSonidos.activo = true;
 */
(function (root) {
'use strict';
let ac = null;
const S = { activo: true, volumen: .5 };
function ctx() {
  if (!ac) { const C = root.AudioContext || root.webkitAudioContext; if (!C) return null; ac = new C(); }
  if (ac.state === 'suspended') ac.resume();
  return ac;
}
function tono(f, dur, { tipo = 'sine', vol = .2, a = .004, f2 = null, cuando = 0 } = {}) {
  if (!S.activo || !S.volumen) return; const c = ctx(); if (!c) return;
  const t = c.currentTime + cuando, o = c.createOscillator(), g = c.createGain();
  o.type = tipo; o.frequency.setValueAtTime(f, t); if (f2) o.frequency.exponentialRampToValueAtTime(f2, t + dur);
  g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(vol * S.volumen, t + a); g.gain.exponentialRampToValueAtTime(.0001, t + dur);
  o.connect(g); g.connect(c.destination); o.start(t); o.stop(t + dur + .02);
}
Object.assign(S, {
  clic: () => tono(1800, .045, { tipo: 'triangle', vol: .12, f2: 900 }),
  hover: () => tono(2600, .025, { vol: .035 }),
  abrir: () => { tono(520, .12, { vol: .1, f2: 780 }); tono(780, .14, { vol: .07, cuando: .05, f2: 1040 }); },
  cerrar: () => tono(700, .12, { vol: .08, f2: 420 }),
  ok: () => { tono(660, .12, { vol: .12 }); tono(990, .2, { vol: .1, cuando: .08 }); },
  error: () => { tono(220, .16, { tipo: 'square', vol: .05 }); tono(180, .22, { tipo: 'square', vol: .05, cuando: .12 }); },
  aviso: () => tono(880, .14, { vol: .06, f2: 1175 }),
  tocar(n) { if (typeof S[n] === 'function') S[n](); },
  logro: () => [523.25, 659.25, 783.99, 1046.5].forEach((f, i) => tono(f, .35, { tipo: 'triangle', vol: .11, cuando: i * .09 })),
  enlazar(raiz) {
    (raiz || document).addEventListener('pointerdown', e => { if (e.target.closest('button,[role=button],a,.rxp-chip')) S.clic(); }, true);
  }
});
root.RexSonidos = S;
if (typeof module === 'object' && module.exports) module.exports = S;
})(typeof window !== 'undefined' ? window : this);
