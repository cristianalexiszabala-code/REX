/*!
 * REX · Mascota pixel "Mochi"
 * Gatito pixel art original, dibujado por código (sin imágenes externas).
 * Módulo autocontenido, sin dependencias. Funciona en Tauri/WebView2 y en cualquier navegador.
 *
 * Uso rápido:
 *   <script src="rex-mascota.js"></script>
 *   <script>const mochi = new RexMascota({ escala: 3 });</script>
 *
 * Ver README.md para la API completa.
 */
(function (global) {
  'use strict';

  // ───────────────────────── 1. SPRITES (pixel art por código) ─────────────────────────
  const W = 32, H = 28;      // tamaño lógico del sprite en "pixeles de arte"
  const PIE = 26;            // fila donde el gato toca el suelo (debajo del contorno de las patas)

  // Cabeza (16x14) vista de frente. Letras = color, '.' = vacío. El contorno se calcula solo.
  const CABEZA = [
    '.f............f.',
    '.ff..........ff.',
    '.fpf........fpf.',
    '.fppffffffffppf.',
    'ffffffsffsffffff',
    'fffffffssfffffff',
    'ffffffffffffffff',
    'ffffffffffffffff',
    'ffffffffffffffff',
    'ffbflllpplllfbff',
    'ffffllkllkllffff',
    '.ffflllkklllfff.',
    '..ffllllllllff..',
    '....ffffffff....',
  ];

  function lienzo(w = W, h = H) { const g = []; for (let y = 0; y < h; y++) g.push(new Array(w).fill(null)); return g; }
  function put(g, x, y, c) { x = Math.round(x); y = Math.round(y); if (y >= 0 && y < g.length && x >= 0 && x < g[0].length) g[y][x] = c; }
  function get(g, x, y) { return (y >= 0 && y < g.length && x >= 0 && x < g[0].length) ? g[y][x] : null; }

  function elipse(g, cx, cy, rx, ry, colorDe) {
    for (let y = Math.floor(cy - ry) - 1; y <= Math.ceil(cy + ry) + 1; y++)
      for (let x = Math.floor(cx - rx) - 1; x <= Math.ceil(cx + rx) + 1; x++) {
        const dx = (x - cx) / rx, dy = (y - cy) / ry;
        if (dx * dx + dy * dy <= 1) { const c = colorDe(x, y); if (c) put(g, x, y, c); }
      }
  }

  // Cuerpo con rayas de gato atigrado y panza clara
  function cuerpo(g, cx, cy, rx, ry) {
    elipse(g, cx, cy, rx, ry, (x, y) => {
      if (y >= cy + ry - 1.6) return (x > cx - 1 && x < cx + rx - 2) ? 'l' : 's';
      if (y <= cy - ry + 2.2 && (Math.round(x - cx) === -4 || Math.round(x - cx) === -1 || Math.round(x - cx) === 2)) return 's';
      return 'f';
    });
  }

  function pata(g, x, y0, largo, lejos) {
    for (let i = 0; i < largo; i++) {
      const c = i === largo - 1 ? 'l' : (lejos ? 's' : 'f');
      put(g, x, y0 + i, c); put(g, x + 1, y0 + i, c);
    }
  }

  // Cola: curva de Bézier cuadrática con punta oscura y una raya
  function cola(g, p0, p1, p2, grosor = 2, color = 'f') {
    const n = 40;
    for (let i = 0; i <= n; i++) {
      const t = i / n, u = 1 - t;
      const x = u * u * p0[0] + 2 * u * t * p1[0] + t * t * p2[0];
      const y = u * u * p0[1] + 2 * u * t * p1[1] + t * t * p2[1];
      const c = (t > 0.78 || (t > 0.42 && t < 0.52)) ? 's' : color;
      for (let a = 0; a < grosor; a++) for (let b = 0; b < grosor; b++) put(g, Math.round(x) + a, Math.round(y) + b, c);
    }
  }

  // Ojos: columnas base 3 (izq) y 11 (der) de la cabeza
  const OJOS = {
    abiertos: (e) => [[0, 5, 'k'], [1, 5, 'k'], [0, 6, 'k'], [1, 6, 'w'], [0, 7, 'e'], [1, 7, 'e'], [0, 8, 'k'], [1, 8, 'k']],
    parpadeo: () => [[-1, 7, 'k'], [0, 7, 'k'], [1, 7, 'k']],
    feliz: () => [[-1, 7, 'k'], [0, 6, 'k'], [1, 6, 'k'], [2, 7, 'k']],
    dormido: () => [[-1, 6, 'k'], [0, 7, 'k'], [1, 7, 'k'], [2, 6, 'k']],
    sorpresa: () => [[0, 6, 'k'], [1, 6, 'k'], [0, 7, 'k'], [1, 7, 'k'], [1, 5, 'w']],
    mareado: () => [[-1, 5, 'k'], [1, 5, 'k'], [0, 6, 'k'], [-1, 7, 'k'], [1, 7, 'k']],
    tranquilo: () => [[-1, 6, 'k'], [0, 6, 'k'], [1, 6, 'k'], [0, 7, 'k'], [1, 7, 'e']],
    enojado: (e) => [[e ? 2 : -1, 4, 'k'], [0, 5, 'k'], [1, 5, 'k'], [0, 6, 'k'], [1, 6, 'k'], [0, 7, 'k'], [1, 7, 'e']],
  };

  function cabeza(g, hx, hy, ojos = 'abiertos', boca = 'normal') {
    const mascara = new Set();
    CABEZA.forEach((fila, y) => {
      for (let x = 0; x < fila.length; x++) {
        let c = fila[x]; if (c === '.') continue;
        put(g, hx + x, hy + y, c); mascara.add((hx + x) + ',' + (hy + y));
      }
    });
    // Separación cabeza/cuerpo: línea de contorno bajo la barbilla y detrás de la nuca
    mascara.forEach((k) => {
      const [x, y] = k.split(',').map(Number);
      if (y - hy < 4) return;
      if (!mascara.has(x + ',' + (y + 1)) && get(g, x, y + 1)) put(g, x, y + 1, 'o');
      if (!mascara.has((x - 1) + ',' + y) && get(g, x - 1, y)) put(g, x - 1, y, 'o');
    });
    // Ojos
    [3, 11].forEach((ex, i) => {
      (OJOS[ojos] || OJOS.abiertos)(i === 1).forEach(([dx, dy, c]) => {
        let x = dx; if (ojos === 'enojado' && i === 1 && dy === 4) x = 2; // ceja espejada
        if (ojos === 'enojado' && i === 0 && dy === 4) x = -1;
        put(g, hx + ex + x, hy + dy, c);
      });
    });
    // Boca
    const B = (x, y, c) => put(g, hx + x, hy + y, c);
    if (boca === 'abierta') { B(7, 10, 'k'); B(8, 10, 'k'); B(7, 11, 'p'); B(8, 11, 'p'); B(6, 11, 'k'); B(9, 11, 'k'); B(7, 12, 'k'); B(8, 12, 'k'); }
    else if (boca === 'plana') { B(6, 10, 'l'); B(9, 10, 'l'); B(6, 11, 'k'); B(7, 11, 'k'); B(8, 11, 'k'); B(9, 11, 'k'); }
    else if (boca === 'ondulada') { B(6, 10, 'k'); B(9, 10, 'l'); B(7, 11, 'l'); B(8, 10, 'k'); B(7, 10, 'l'); B(9, 11, 'k'); B(8, 11, 'l'); }
  }

  // Bufanda con el color de acento de REX y un cascabel
  function bufanda(g, hx, hy, fase = 0) {
    for (let x = 3; x <= 12; x++) { put(g, hx + x, hy + 13, 'a'); put(g, hx + x, hy + 14, x === 3 || x === 12 ? 'a' : 'A'); }
    put(g, hx + 8, hy + 15, 'g'); put(g, hx + 7, hy + 15, 'g');
    const f = fase % 2;
    [[2, 13], [2, 14], [1, 14], [1, 15], [0 - f, 15], [0 - f, 16], [-1 - f, 16]].forEach(([x, y]) => put(g, hx + x, hy + y, y === 16 ? 'A' : 'a'));
  }

  function contorno(g) {
    const h = g.length, w = g[0].length, marcas = [];
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      if (g[y][x]) continue;
      if (get(g, x - 1, y) || get(g, x + 1, y) || get(g, x, y - 1) || get(g, x, y + 1)) marcas.push([x, y]);
    }
    marcas.forEach(([x, y]) => { g[y][x] = 'o'; });
    return g;
  }

  // ── Poses ── cada una devuelve una cuadrícula W x H
  const POSES = {
    quieto: { n: 4, fps: 3 },
    caminar: { n: 4, fps: 9 },
    sentado: { n: 4, fps: 2.5 },
    dormir: { n: 2, fps: 1.2 },
    colgando: { n: 2, fps: 4 },
    cayendo: { n: 2, fps: 10 },
    feliz: { n: 2, fps: 6 },
    mareado: { n: 4, fps: 6 },
    enojado: { n: 2, fps: 10 },
    ronronear: { n: 2, fps: 3 },
    sorpresa: { n: 1, fps: 1 },
    estirarse: { n: 3, fps: 3 },
  };

  function patasDePie(g, by, opts = {}) {
    const { dA = 0, dB = 0, liftA = 0, liftB = 0, largo = 5 } = opts;
    // A = trasera cercana + delantera lejana; B = trasera lejana + delantera cercana
    pata(g, 5 + dB, 20 + by, largo - liftB, true);
    pata(g, 15 + dA, 20 + by, largo - liftA, true);
    pata(g, 8 + dA, 20 + by, largo - liftA, false);
    pata(g, 18 + dB, 20 + by, largo - liftB, false);
  }

  function gatoDePie(g, f, { ojos = 'abiertos', boca = 'normal', by = 0, hx = 14, hy = 1, colaPts, colaGrosor = 2, patas = {} } = {}) {
    const sw = [0, 1, 0, -1][f % 4];
    patasDePie(g, by < 0 ? 0 : by, patas);
    const cp = colaPts || [[4, 16 + by], [-1 + sw, 12 + by], [1 + sw, 5 + by]];
    cola(g, cp[0], cp[1], cp[2], colaGrosor);
    cuerpo(g, 12, 17.5 + by, 9, 4.6);
    cabeza(g, hx, hy + by, ojos, boca);
    bufanda(g, hx, hy + by, f);
  }

  function pose(nombre, f = 0, ojosForzados) {
    const g = lienzo();
    const O = (o) => ojosForzados || o;
    switch (nombre) {
      case 'caminar': {
        const off = [[1, -1], [0, 0], [-1, 1], [0, 0]][f % 4];
        const by = f % 2 ? -1 : 0;
        gatoDePie(g, f, { ojos: O('abiertos'), by, patas: { dA: off[0], dB: off[1], liftA: f === 1 ? 1 : 0, liftB: f === 3 ? 1 : 0, largo: by ? 6 : 5 } });
        break;
      }
      case 'sentado': case 'ronronear': {
        const tw = (f % 4 === 1) ? 1 : 0;
        const tilt = nombre === 'ronronear' ? (f % 2) : 0;
        elipse(g, 8, 21, 6, 3.6, (x, y) => (y > 22.6 ? 's' : 'f'));               // muslo
        cola(g, [3, 19], [0, 25], [12 + tw, 23 - tw]);
        cuerpo(g, 11, 16.5, 6, 6);
        pata(g, 13, 17, 8, true); pata(g, 16, 17, 8, false);
        cabeza(g, 8 + tilt, 0, O(nombre === 'ronronear' ? 'feliz' : 'abiertos'), 'normal');
        bufanda(g, 8 + tilt, 0, f);
        break;
      }
      case 'dormir': {
        const b = f % 2;
        cuerpo(g, 13, 20.5 - b * 0.5, 10, 4 + b * 0.5);
        cola(g, [4, 20], [1, 26], [17, 23], 2, 's');
        cabeza(g, 14, 9 - b, 'dormido', 'normal');
        bufanda(g, 14, 9 - b, 0);
        break;
      }
      case 'colgando': {
        const w = f % 2;
        pata(g, 4 - w, 17, 8, true); pata(g, 19 + w, 17, 8, true);
        cola(g, [5, 16], [2, 21], [4 + w, 26]);
        cuerpo(g, 12, 14.5, 8, 5);
        pata(g, 7 + w, 17, 7, false); pata(g, 16 - w, 17, 7, false);
        cabeza(g, 14, 0, O('tranquilo'), 'normal');
        bufanda(g, 14, 0, f);
        break;
      }
      case 'cayendo': {
        const w = f % 2;
        pata(g, 1, 17 + w, 4, true); pata(g, 22, 17 + w, 4, true);
        cola(g, [4, 15], [2 + w, 9], [4 - w, 3]);
        cuerpo(g, 12, 16.5, 9, 4.6);
        pata(g, 4, 18 - w, 4, false); pata(g, 19, 18 - w, 4, false);
        cabeza(g, 14, 0, O('sorpresa'), 'abierta');
        bufanda(g, 14, 0, f + 1);
        break;
      }
      case 'feliz': {
        gatoDePie(g, f, { ojos: O('feliz'), boca: 'abierta', patas: { largo: 4 }, colaPts: [[4, 16], [-1, 6], [5 + f, 2]] });
        break;
      }
      case 'mareado': {
        const s = [0, 1, 0, -1][f % 4];
        gatoDePie(g, f, { ojos: 'mareado', boca: 'ondulada', hx: 14 + s });
        break;
      }
      case 'enojado': {
        gatoDePie(g, f, { ojos: 'enojado', boca: 'plana', by: -1, colaGrosor: 3, colaPts: [[4, 15], [1 + (f % 2), 9], [2, 2]] });
        break;
      }
      case 'sorpresa': {
        gatoDePie(g, 0, { ojos: 'sorpresa', boca: 'abierta', by: -1 });
        break;
      }
      case 'estirarse': {
        // estiramiento: delante abajo, trasero arriba
        const k = [0, 1, 1][f % 3];
        pata(g, 5, 19 - k, 6 + k, true); pata(g, 8, 19 - k, 6 + k, false);
        cola(g, [3, 14 - k], [0, 6], [4, 1]);
        elipse(g, 12, 17 - k * 0.5, 9, 4.4, (x, y) => (y > 19 ? 's' : 'f'));
        pata(g, 16, 21, 4, true); pata(g, 19, 21, 4, false);
        put(g, 21, 24, 'l'); put(g, 22, 24, 'l');
        cabeza(g, 14, 4 + k * 2, O(k ? 'feliz' : 'abiertos'), k ? 'abierta' : 'normal');
        bufanda(g, 14, 4 + k * 2, f);
        break;
      }
      default: { // quieto
        gatoDePie(g, f, { ojos: O('abiertos') });
      }
    }
    return contorno(g);
  }

  // Partículas pequeñas (corazón, zeta, estrella, exclamación, nota)
  const PARTICULAS = {
    corazon: ['.rr.rr.', 'rrrrrrr', 'rrwrrrr', '.rrrrr.', '..rrr..', '...r...'],
    zeta: ['zzzz', '..z.', '.z..', 'zzzz'],
    estrella: ['..g..', '.ggg.', 'ggggg', '.ggg.', '..g..'],
    exclamacion: ['r', 'r', 'r', '.', 'r'],
    nota: ['..qq', '..q.', '..q.', 'qqq.', 'qq..'],
    vapor: ['..ww..', '.wwwww', 'wwwwww', '.wwww.'],
    aura: ['..k..', '.kwk.', 'kwwwk', '.kwk.', '..k..'],
    brillo: ['.w.', 'www', '.w.'],
    sudor: ['.z.', 'zzz', 'zzz', '.z.'],
  };
  function particula(nombre) {
    const fil = PARTICULAS[nombre]; const g = lienzo(fil[0].length + 2, fil.length + 2);
    fil.forEach((f, y) => { for (let x = 0; x < f.length; x++) if (f[x] !== '.') g[y + 1][x + 1] = f[x]; });
    return contorno(g);
  }

  // ───────────────────────── 1b. CHICA ANIME (adulta, hoodie de REX, coleta con física) ─────────────────────────
  const CW = 32, CH = 44;
  const CHICA_CABEZA = [
    '....hhhhhh....',
    '..hhhhhhhhhh..',
    '.hhhhhhhhhhhh.',
    '.hhhhhhhhhhhhh',
    'hhhhhhHhhhhhhh',
    'hhhhchhhhhchhh',
    'hhhcccchhcccch',
    'hhhccccccccccH',
    'hhhccccccccccH',
    'hhhccccccccccH',
    'hhhcbcccccbcch',
    'hhhccccmmcccch',
    '.hhCccccccCchh',
    '.hh..CcccC..hh',
    '.hh.........hh',
    '.hh.........h.',
    '..h.........h.',
  ];
  const CHICA_TORSO = [
    '...aaccaa...',
    '..aaaccaaa..',
    '.aaaaAaaaaa.',
    '.aaaaAaaaaa.',
    '.aaaaAaaaaa.',
    '.aaaaAaaaaa.',
    '.aaAAAAAAaa.',
    '.AaaaaaaaaA.',
    '..AAAAAAAA..',
    '..nnnnnnnn..',
    '.nnNnnnnNnn.',
    '.nnNnnnnNnn.',
    'nnnNnnnnNnnn',
    'nnNnnnnnnNnn',
    'nNNnnNNnnNNn',
  ];
  const OJOS_CHICA = {
    abiertos: [[0, 7, 'k'], [1, 7, 'k'], [0, 8, 'k'], [1, 8, 'w'], [0, 9, 'e'], [1, 9, 'e']],
    parpadeo: [[-1, 9, 'k'], [0, 9, 'k'], [1, 9, 'k']],
    feliz: [[-1, 9, 'k'], [0, 8, 'k'], [1, 8, 'k'], [2, 9, 'k']],
    dormido: [[-1, 8, 'k'], [0, 9, 'k'], [1, 9, 'k'], [2, 8, 'k']],
    sorpresa: [[0, 8, 'k'], [1, 8, 'k'], [0, 9, 'k'], [1, 9, 'k']],
    mareado: [[-1, 7, 'k'], [1, 7, 'k'], [0, 8, 'k'], [-1, 9, 'k'], [1, 9, 'k']],
    tranquilo: [[-1, 8, 'k'], [0, 8, 'k'], [1, 8, 'k'], [0, 9, 'k'], [1, 9, 'e']],
    enojado: [[0, 8, 'k'], [1, 8, 'k'], [0, 9, 'k'], [1, 9, 'e']],
  };

  // Dibuja en una capa aparte y la pega encima con una línea de contorno que la separa de lo de atrás
  function encima(g, dibujar) {
    const t = lienzo(g[0].length, g.length); dibujar(t);
    for (let y = 0; y < t.length; y++) for (let x = 0; x < t[0].length; x++) {
      if (!t[y][x]) continue;
      [[1, 0], [-1, 0], [0, 1], [0, -1]].forEach(([dx, dy]) => { if (!get(t, x + dx, y + dy) && get(g, x + dx, y + dy)) put(g, x + dx, y + dy, 'o'); });
    }
    for (let y = 0; y < t.length; y++) for (let x = 0; x < t[0].length; x++) if (t[y][x]) g[y][x] = t[y][x];
  }
  function plantilla(g, filas, ox, oy) {
    filas.forEach((f, y) => { for (let x = 0; x < f.length; x++) if (f[x] !== '.') put(g, ox + x, oy + y, f[x]); });
  }
  function brazo(g, puntos) {
    // puntos: [[x,y],...] ; manga gruesa 2px, puño y mano al final
    const ruta = [];
    for (let i = 0; i < puntos.length - 1; i++) {
      const [x0, y0] = puntos[i], [x1, y1] = puntos[i + 1]; const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1);
      for (let s = (i ? 1 : 0); s <= n; s++) ruta.push([x0 + (x1 - x0) * s / n, y0 + (y1 - y0) * s / n]);
    }
    ruta.forEach(([x, y], i) => {
      const resto = ruta.length - 1 - i;
      const c = resto < 2 ? 'c' : resto < 3 ? 'A' : 'a';
      put(g, x, y, c); put(g, x + 1, y, c);
    });
  }
  function pierna(g, x, y0, y1, punta = 1) {
    for (let y = y0; y <= y1; y++) {
      const bota = y > y1 - 4;
      put(g, x, y, bota ? 'B' : 't'); put(g, x + 1, y, bota ? 'B' : 't');
      if (bota && y > y1 - 2) for (let k = 1; k <= punta; k++) put(g, x + 1 + k, y, 'B');
    }
  }
  function cabezaChica(g, hx, hy, ojos, boca) {
    plantilla(g, CHICA_CABEZA, hx, hy);
    (OJOS_CHICA[ojos] || OJOS_CHICA.abiertos).forEach(([dx, dy, c]) => {
      put(g, hx + 4 + dx, hy + dy, c);
      put(g, hx + 10 + dx, hy + dy, c);
    });
    if (ojos === 'abiertos' || ojos === 'enojado' || ojos === 'tranquilo') { /* ojos con brillo */ }
    if (ojos === 'enojado') { put(g, hx + 3, hy + 6, 'k'); put(g, hx + 4, hy + 7, 'k'); put(g, hx + 12, hy + 6, 'k'); put(g, hx + 11, hy + 7, 'k'); }
    if (ojos === 'guino') { // izquierdo abierto, derecho feliz
    }
    const B = (x, y, c) => put(g, hx + x, hy + y, c);
    if (boca === 'abierta') { B(7, 11, 'k'); B(8, 11, 'k'); B(7, 12, 'p'); B(8, 12, 'p'); }
    else if (boca === 'plana') { B(7, 11, 'k'); B(8, 11, 'k'); }
    else if (boca === 'ondulada') { B(6, 11, 'k'); B(7, 11, 'c'); B(8, 11, 'k'); B(9, 12, 'k'); }
    else if (boca === 'sonrisa') { B(6, 11, 'm'); B(9, 11, 'm'); B(7, 12, 'm'); B(8, 12, 'm'); B(7, 11, 'c'); B(8, 11, 'c'); }
  }
  function guino(g, hx, hy) { // ojo derecho cerrado feliz
    for (let y = 7; y <= 9; y++) for (let x = 9; x <= 12; x++) put(g, hx + x, hy + y, 'c');
    OJOS_CHICA.feliz.forEach(([dx, dy, c]) => put(g, hx + 10 + dx, hy + dy, c));
  }

  const POSES_CHICA = {
    quieto: { n: 4, fps: 2.5 }, caminar: { n: 4, fps: 8 }, sentado: { n: 2, fps: 1.5 }, dormir: { n: 2, fps: 1.2 },
    colgando: { n: 2, fps: 4 }, cayendo: { n: 2, fps: 10 }, feliz: { n: 2, fps: 6 }, mareado: { n: 4, fps: 6 },
    enojado: { n: 2, fps: 6 }, ronronear: { n: 2, fps: 3 }, sorpresa: { n: 1, fps: 1 }, estirarse: { n: 3, fps: 2.5 },
    consejo: { n: 4, fps: 5 },
  };

  function poseChica(nombre, f = 0, ojosF) {
    const g = lienzo(CW, CH);
    let by = 0, ojos = 'abiertos', boca = 'normal', brazos = 'abajo', piernas = 'pie', hdx = 0, hdy = 0, extraGuino = false;
    switch (nombre) {
      case 'quieto': by = (f % 4 === 2) ? 1 : 0; break; // respiración
      case 'caminar': by = f % 2 ? -1 : 0; brazos = 'caminar'; piernas = 'caminar'; break;
      case 'sentado': by = 8; piernas = 'sentada'; brazos = 'juntas'; hdy = f % 2 ? 1 : 0; break;
      case 'dormir': by = 8; piernas = 'sentada'; brazos = 'juntas'; ojos = 'dormido'; hdx = -1; hdy = 1 + (f % 2); break;
      case 'colgando': ojos = 'tranquilo'; brazos = 'arriba'; piernas = 'colgando'; break;
      case 'cayendo': ojos = 'sorpresa'; boca = 'abierta'; brazos = 'afuera'; piernas = 'abiertas'; break;
      case 'feliz': ojos = 'feliz'; boca = 'abierta'; brazos = 'arriba'; piernas = 'salto'; break;
      case 'mareado': ojos = 'mareado'; boca = 'ondulada'; hdx = [0, 1, 0, -1][f % 4]; break;
      case 'enojado': ojos = 'enojado'; boca = 'plana'; brazos = 'jarras'; by = f % 2 ? -1 : 0; break;
      case 'ronronear': ojos = 'feliz'; boca = 'sonrisa'; brazos = 'juntas'; hdx = f % 2; break;
      case 'sorpresa': ojos = 'sorpresa'; boca = 'abierta'; brazos = 'afuera'; by = -1; break;
      case 'estirarse': brazos = 'arriba'; ojos = f ? 'feliz' : 'abiertos'; boca = f ? 'abierta' : 'normal'; by = f === 1 ? -1 : 0; break;
      case 'consejo': brazos = 'saludar'; boca = 'sonrisa'; extraGuino = f >= 2; break;
    }
    if (ojosF) ojos = ojosF;
    const tx = 10, ty = 16 + by;
    // Piernas
    const suelo = 41;
    switch (piernas) {
      case 'caminar': {
        const L = [[-1, 0], [0, 2], [1, 0], [0, 0]][f % 4], R = [[1, 0], [0, 0], [-1, 0], [0, 2]][f % 4];
        pierna(g, 12 + L[0], ty + 14, suelo - L[1]); pierna(g, 17 + R[0], ty + 14, suelo - R[1]);
        break;
      }
      case 'colgando': pierna(g, 12, ty + 14, suelo - (f % 2), 0); pierna(g, 17, ty + 14, suelo - 1 + (f % 2), 0); break;
      case 'abiertas': pierna(g, 10, ty + 14, suelo - 3 + (f % 2)); pierna(g, 19, ty + 14, suelo - 2 - (f % 2)); break;
      case 'salto': pierna(g, 12, ty + 14, suelo - 3); pierna(g, 17, ty + 14, suelo - 1); break;
      case 'sentada': {
        // botas asomando bajo la falda, hacia los lados
        for (let x = 9; x <= 12; x++) { put(g, x, 39, 'B'); put(g, x, 40, 'B'); }
        for (let x = 19; x <= 22; x++) { put(g, x, 39, 'B'); put(g, x, 40, 'B'); }
        for (let x = 11; x <= 20; x++) { put(g, x, 38, 't'); }
        break;
      }
      default: pierna(g, 12, ty + 14, suelo); pierna(g, 17, ty + 14, suelo);
    }
    // Cuello y torso (hoodie + falda)
    put(g, 15, ty - 1, 'C'); put(g, 16, ty - 1, 'C'); put(g, 17, ty - 1, 'C');
    encima(g, (t) => plantilla(t, CHICA_TORSO, tx, ty));
    if (piernas === 'sentada') encima(g, (t) => { for (let x = tx - 1; x <= tx + 12; x++) { put(t, x, ty + 14, 'n'); put(t, x, ty + 13, x % 3 ? 'n' : 'N'); } });
    // Brazos
    const L0 = [tx, ty + 2], R0 = [tx + 11, ty + 2];
    const dibujaBrazos = (t) => {
      switch (brazos) {
        case 'caminar': { const s = [1, 0, -1, 0][f % 4]; brazo(t, [L0, [tx - 2 - s, ty + 10]]); brazo(t, [R0, [tx + 12 + s, ty + 10]]); break; }
        case 'arriba': brazo(t, [L0, [tx - 2, ty - 2], [tx - 4, ty - 9]]); brazo(t, [R0, [tx + 12, ty - 2], [tx + 14, ty - 9]]); break;
        case 'afuera': brazo(t, [L0, [tx - 6, ty - 2 + (f % 2)]]); brazo(t, [R0, [tx + 16, ty - 2 - (f % 2)]]); break;
        case 'jarras': brazo(t, [L0, [tx - 3, ty + 6], [tx, ty + 8]]); brazo(t, [R0, [tx + 13, ty + 6], [tx + 10, ty + 8]]); break;
        case 'juntas': brazo(t, [L0, [tx - 1, ty + 6], [tx + 4, ty + 9]]); brazo(t, [R0, [tx + 12, ty + 6], [tx + 6, ty + 9]]); break;
        case 'saludar': { const s = (f % 2); brazo(t, [L0, [tx - 2, ty + 10]]); brazo(t, [R0, [tx + 14, ty - 1], [tx + 14 + s, ty - 6]]); break; }
        default: brazo(t, [L0, [tx - 2, ty + 10]]); brazo(t, [R0, [tx + 12, ty + 10]]);
      }
    };
    encima(g, dibujaBrazos);
    // Cabeza
    const hx = 9 + hdx, hy = 1 + by + hdy;
    encima(g, (t) => { cabezaChica(t, hx, hy, ojos, boca); if (extraGuino) guino(t, hx, hy); });
    // Moño de la coleta (el pelo de la coleta se dibuja aparte, con física)
    put(g, hx + 1, hy + 2, 'a'); put(g, hx + 2, hy + 2, 'a'); put(g, hx + 1, hy + 3, 'A'); put(g, hx + 2, hy + 3, 'a');
    return contorno(g);
  }
  // Punto donde nace la coleta (en pixeles de arte) para cada pose/frame
  function anclaChica(nombre, f) {
    const by = { quieto: (f % 4 === 2) ? 1 : 0, caminar: f % 2 ? -1 : 0, sentado: 8, dormir: 8, enojado: f % 2 ? -1 : 0, sorpresa: -1, estirarse: f === 1 ? -1 : 0 }[nombre] || 0;
    const hdx = nombre === 'dormir' ? -1 : nombre === 'mareado' ? [0, 1, 0, -1][f % 4] : nombre === 'ronronear' ? f % 2 : 0;
    const hdy = nombre === 'dormir' ? 1 + (f % 2) : nombre === 'sentado' ? (f % 2) : 0;
    return [9 + hdx + 1, 1 + by + hdy + 3];
  }

  // ───────────────────────── 1c. CHIBI TÍMIDA "Nubi" (pelo blanco, audífonos, hoodie grande) ─────────────────────────
  const BW = 32, BH = 36, BCX = 15.5;
  function manga(g, puntos, puntas) {
    const ruta = [];
    for (let i = 0; i < puntos.length - 1; i++) {
      const [x0, y0] = puntos[i], [x1, y1] = puntos[i + 1]; const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1);
      for (let s = (i ? 1 : 0); s <= n; s++) ruta.push([x0 + (x1 - x0) * s / n, y0 + (y1 - y0) * s / n]);
    }
    ruta.forEach(([x, y], i) => {
      const resto = ruta.length - 1 - i, c = resto < 2 ? 'V' : 'v';
      for (let a = 0; a < 3; a++) put(g, x + a, y, c);
    });
    if (puntas) { const [x, y] = ruta[ruta.length - 1]; put(g, x + 1, y + 1, 'c'); }
  }
  const OJOS_CHIBI = {
    abiertos: [[0, 1, 'k'], [1, 1, 'k'], [2, 1, 'k'], [0, 2, 'e'], [1, 2, 'k'], [2, 2, 'w'], [0, 3, 'e'], [1, 3, 'e'], [2, 3, 'e']],
    grandes: [[0, 0, 'k'], [1, 0, 'k'], [2, 0, 'k'], [0, 1, 'k'], [1, 1, 'w'], [2, 1, 'e'], [0, 2, 'e'], [1, 2, 'k'], [2, 2, 'e'], [0, 3, 'e'], [1, 3, 'e'], [2, 3, 'e']],
    parpadeo: [[0, 3, 'k'], [1, 3, 'k'], [2, 3, 'k']],
    feliz: [[0, 3, 'k'], [1, 2, 'k'], [2, 3, 'k']],
    dormido: [[0, 2, 'k'], [1, 3, 'k'], [2, 2, 'k']],
    tranquilo: [[0, 2, 'k'], [1, 2, 'k'], [2, 2, 'k'], [0, 3, 'e'], [1, 3, 'e'], [2, 3, 'e']],
    mareado: [[0, 1, 'k'], [2, 1, 'k'], [1, 2, 'k'], [0, 3, 'k'], [2, 3, 'k']],
  };
  function cabezaChibi(g, hx, hy, ojos, boca, rubor) {
    const cx = hx + 9.5;
    // masa de pelo
    elipse(g, cx, hy + 8, 9.2, 8.6, (x, y) => (y > hy + 13 && (x < cx - 6 || x > cx + 6) ? 'H' : 'h'));
    // mechones sueltos (despeinada)
    [[-8, 15], [-7, 16], [8, 15], [9, 14], [-9, 12], [10, 11]].forEach(([dx, dy]) => put(g, cx + dx, hy + dy, 'H'));
    [[-3, 1], [2, 0], [4, 1], [-5, 2]].forEach(([dx, dy]) => put(g, cx + dx, hy + dy, 'H'));
    // cara
    elipse(g, cx, hy + 10.8, 6.6, 5.7, (x, y) => (y >= hy + 6 ? (y >= hy + 15.5 ? 'C' : 'c') : 'h'));
    // flequillo en picos
    for (let x = Math.round(cx - 6); x <= Math.round(cx + 5); x++) {
      put(g, x, hy + 6, 'h');
      if ((x - hx) % 3 !== 1) put(g, x, hy + 7, 'h');
      if ((x - hx) % 3 === 0) put(g, x, hy + 8, 'h');
    }
    for (let y = hy + 8; y <= hy + 13; y++) { put(g, hx + 3, y, 'h'); put(g, hx + 16, y, 'h'); }
    put(g, hx + 4, hy + 9, 'h'); put(g, hx + 15, hy + 9, 'h');
    // diadema de los audífonos
    for (let x = hx + 3; x <= hx + 16; x++) put(g, x, hy + 1 + Math.round(0.06 * (x - cx) * (x - cx)), 'd');
    // auriculares
    [[hx - 1, 1], [hx + 17, -1]].forEach(([x0]) => {
      for (let y = hy + 7; y <= hy + 12; y++) for (let x = x0; x <= x0 + 3; x++) {
        const esquina = (y === hy + 7 || y === hy + 12) && (x === x0 || x === x0 + 3);
        if (!esquina) put(g, x, y, 'd');
      }
      put(g, x0 + 1, hy + 9, 'q'); put(g, x0 + 2, hy + 9, 'q'); put(g, x0 + 1, hy + 10, 'q'); put(g, x0 + 2, hy + 10, 'q');
    });
    // ojos (3x4)
    const eo = OJOS_CHIBI[ojos];
    if (ojos === 'timida') { // >  <
      [[0, 1], [1, 2], [0, 3]].forEach(([dx, dy]) => put(g, hx + 6 + dx, hy + 9 + dy, 'k'));
      [[2, 1], [1, 2], [2, 3]].forEach(([dx, dy]) => put(g, hx + 11 + dx, hy + 9 + dy, 'k'));
    } else (eo || OJOS_CHIBI.abiertos).forEach(([dx, dy, c]) => { put(g, hx + 6 + dx, hy + 9 + dy, c); put(g, hx + 11 + dx, hy + 9 + dy, c); });
    // rubor (0 poco, 1 sonrojada, 2 muy roja)
    const B = (x, y, c) => put(g, hx + x, hy + y, c);
    if (rubor >= 2) {
      for (let x = 5; x <= 14; x++) if (x < 8 || x > 11) { B(x, 13, 'R'); B(x, 14, 'b'); }
      B(8, 13, 'b'); B(11, 13, 'b'); B(9, 13, 'b'); B(10, 13, 'b');
      [[6, 14], [8, 14], [12, 14], [14, 14]].forEach(([x, y]) => B(x - 1, y - 1, 'R'));
    } else if (rubor >= 1) { [5, 6, 7, 12, 13, 14].forEach((x) => B(x, 13, 'b')); B(6, 14, 'R'); B(13, 14, 'R'); B(5, 14, 'b'); B(14, 14, 'b'); }
    else { B(6, 13, 'b'); B(13, 13, 'b'); }
    // boca
    if (boca === 'abierta') { B(9, 14, 'k'); B(10, 14, 'k'); B(9, 15, 'p'); B(10, 15, 'p'); }
    else if (boca === 'temblorosa') { B(8, 15, 'k'); B(9, 14, 'k'); B(10, 15, 'k'); B(11, 14, 'k'); }
    else if (boca === 'plana') { B(9, 15, 'k'); B(10, 15, 'k'); B(11, 14, 'k'); }
    else if (boca === 'sonrisa') { B(8, 14, 'm'); B(9, 15, 'm'); B(10, 15, 'm'); B(11, 14, 'm'); }
    else if (boca === 'bostezo') { B(9, 14, 'k'); B(10, 14, 'k'); B(9, 15, 'k'); B(10, 15, 'p'); B(9, 16, 'k'); B(10, 16, 'k'); }
    else B(10, 15, 'm');
  }

  const POSES_CHIBI = {
    quieto: { n: 4, fps: 2.5 }, caminar: { n: 4, fps: 8 }, sentado: { n: 4, fps: 3 }, dormir: { n: 2, fps: 1.2 },
    colgando: { n: 2, fps: 4 }, cayendo: { n: 2, fps: 10 }, feliz: { n: 2, fps: 6 }, mareado: { n: 4, fps: 6 },
    enojado: { n: 2, fps: 3 }, ronronear: { n: 2, fps: 3 }, sorpresa: { n: 1, fps: 1 }, estirarse: { n: 3, fps: 2.5 },
    consejo: { n: 4, fps: 5 }, timida: { n: 2, fps: 10 },
  };
  function datosChibi(nombre, f) {
    const d = { by: 0, hdx: 0, hdy: 0, ojos: 'abiertos', boca: 'normal', brazos: 'abajo', piernas: 'pie', rubor: 0 };
    switch (nombre) {
      case 'quieto': d.hdy = f % 4 === 2 ? 1 : 0; d.hdx = f % 4 === 1 ? 1 : 0; break; // mueve la cabeza con la música
      case 'caminar': d.by = f % 2 ? -1 : 0; d.brazos = 'caminar'; d.piernas = 'caminar'; break;
      case 'sentado': d.by = 5; d.piernas = 'sentada'; d.brazos = 'consola'; d.ojos = 'tranquilo'; d.hdy = 1; break;
      case 'dormir': d.by = 5; d.piernas = 'sentada'; d.brazos = 'regazo'; d.ojos = 'dormido'; d.hdx = -1; d.hdy = 2 + (f % 2); d.rubor = 1; break;
      case 'colgando': d.ojos = 'timida'; d.boca = 'temblorosa'; d.brazos = 'arriba'; d.piernas = 'colgando'; d.rubor = 1; break;
      case 'cayendo': d.ojos = 'grandes'; d.boca = 'abierta'; d.brazos = 'afuera'; d.piernas = 'abiertas'; break;
      case 'feliz': d.ojos = 'feliz'; d.boca = 'abierta'; d.brazos = 'arriba'; d.piernas = 'salto'; d.rubor = 1; break;
      case 'mareado': d.ojos = 'mareado'; d.boca = 'temblorosa'; d.hdx = [0, 1, 0, -1][f % 4]; break;
      case 'enojado': d.ojos = 'tranquilo'; d.boca = 'plana'; d.brazos = 'cruzados'; d.rubor = 1; d.hdx = -1; break; // puchero
      case 'ronronear': d.ojos = 'feliz'; d.boca = 'sonrisa'; d.brazos = 'juntas'; d.hdx = f % 2; d.rubor = 1; break;
      case 'sorpresa': d.ojos = 'grandes'; d.boca = 'abierta'; d.brazos = 'afuera'; d.by = -1; break;
      case 'estirarse': d.brazos = 'arriba'; d.ojos = f ? 'dormido' : 'tranquilo'; d.boca = f ? 'bostezo' : 'normal'; d.by = f === 1 ? -1 : 0; break;
      case 'consejo': d.brazos = 'consejo'; d.boca = 'sonrisa'; d.hdx = f >= 2 ? 1 : 0; break;
      case 'timida': d.ojos = 'timida'; d.boca = 'temblorosa'; d.brazos = 'cara'; d.rubor = 2; d.hdx = f % 2 ? 1 : -1; d.hdy = 1; break;
    }
    return d;
  }
  function poseChibi(nombre, f = 0, ojosF, extra) {
    const g = lienzo(BW, BH), d = datosChibi(nombre, f);
    if (ojosF) d.ojos = ojosF;
    const rub = Math.max(d.rubor, (extra && extra.rubor) || 0);
    const ty = 18 + d.by, cx = BCX, suelo = 32;
    // piernas
    const leg = (x, y1, punta = 1) => {
      for (let y = ty + 8; y <= y1; y++) {
        const z = y > y1 - 2; put(g, x, y, z ? 'B' : 't'); put(g, x + 1, y, z ? 'B' : 't');
        if (z && y === y1) for (let k = 1; k <= punta; k++) put(g, x + 1 + k, y, 'B');
      }
    };
    switch (d.piernas) {
      case 'caminar': { const L = [0, 2, 0, 0][f % 4], R = [0, 0, 0, 2][f % 4], s = [-1, 0, 1, 0][f % 4]; leg(12 + s, suelo - L); leg(17 - s, suelo - R); break; }
      case 'colgando': leg(12, suelo - (f % 2), 0); leg(17, suelo - 1 + (f % 2), 0); break;
      case 'abiertas': leg(10, suelo - 2 + (f % 2)); leg(19, suelo - 1 - (f % 2)); break;
      case 'salto': leg(12, suelo - 2); leg(17, suelo - 1); break;
      case 'sentada': for (let x = 9; x <= 12; x++) { put(g, x, 31, 'B'); put(g, x, 32, 'B'); } for (let x = 19; x <= 22; x++) { put(g, x, 31, 'B'); put(g, x, 32, 'B'); } for (let x = 11; x <= 20; x++) put(g, x, 30, 't'); break;
      default: leg(12, suelo); leg(17, suelo);
    }
    // hoodie (grande)
    encima(g, (t) => {
      for (let y = 0; y <= 9; y++) {
        const hw = 5 + (y > 3 ? 1 : 0) + (y > 7 ? 0.5 : 0);
        for (let x = Math.round(cx - hw); x <= Math.round(cx + hw) - 1; x++) put(t, x, ty + y, (y === 9 || x === Math.round(cx - hw) || x === Math.round(cx + hw) - 1) ? 'V' : 'v');
      }
      for (let x = Math.round(cx - 3); x <= Math.round(cx + 2); x++) put(t, x, ty + 6, 'V'); // bolsillo
      put(t, cx - 3, ty + 7, 'V'); put(t, cx + 2, ty + 7, 'V');
      for (let x = Math.round(cx - 4); x <= Math.round(cx + 3); x++) put(t, x, ty, 'V'); // capucha detrás del cuello
    });
    // mangas
    const L0 = [cx - 7.5, ty + 1], R0 = [cx + 3.5, ty + 1];
    const brazos = (t) => {
      switch (d.brazos) {
        case 'caminar': { const s = [1, 0, -1, 0][f % 4]; manga(t, [L0, [cx - 9 - s, ty + 7]]); manga(t, [R0, [cx + 5 + s, ty + 7]]); break; }
        case 'arriba': manga(t, [L0, [cx - 10, ty - 5]]); manga(t, [R0, [cx + 7, ty - 5]]); break;
        case 'afuera': manga(t, [L0, [cx - 12, ty - 1 + (f % 2)]]); manga(t, [R0, [cx + 9, ty - 1 - (f % 2)]]); break;
        case 'cara': manga(t, [L0, [cx - 8, ty + 1], [cx - 4, ty - 3]]); manga(t, [R0, [cx + 5, ty + 1], [cx + 1, ty - 3]]); break;
        case 'juntas': manga(t, [L0, [cx - 3, ty + 5]]); manga(t, [R0, [cx, ty + 5]]); break;
        case 'regazo': manga(t, [L0, [cx - 4, ty + 7]]); manga(t, [R0, [cx + 1, ty + 7]]); break;
        case 'cruzados': manga(t, [R0, [cx - 4, ty + 4]]); manga(t, [L0, [cx + 1, ty + 4]]); break;
        case 'consejo': { const s = f % 2; manga(t, [L0, [cx - 9, ty + 7]]); manga(t, [R0, [cx + 6, ty - 1], [cx + 6 + s, ty - 5]], true); break; }
        case 'consola': {
          for (let y = ty + 3; y <= ty + 6; y++) for (let x = Math.round(cx - 4); x <= Math.round(cx + 3); x++) put(t, x, y, 'x');
          for (let y = ty + 4; y <= ty + 5; y++) for (let x = Math.round(cx - 2); x <= Math.round(cx + 1); x++) put(t, x, y, (x + y + f) % 4 ? 'X' : 'w');
          manga(t, [L0, [cx - 7, ty + 4]]); manga(t, [R0, [cx + 4, ty + 4]]);
          break;
        }
        default: manga(t, [L0, [cx - 9, ty + 7]]); manga(t, [R0, [cx + 6, ty + 7]]);
      }
    };
    const delante = ['arriba', 'cara'].includes(d.brazos);
    if (!delante) encima(g, brazos);
    const hx = 6 + d.hdx, hy = 2 + d.by + d.hdy;
    encima(g, (t) => cabezaChibi(t, hx, hy, d.ojos, d.boca, rub));
    if (delante) encima(g, brazos);
    return contorno(g);
  }
  const anclasChibi = (i) => (nombre, f) => {
    const d = datosChibi(nombre, f), hx = 6 + d.hdx, hy = 2 + d.by + d.hdy;
    return [[hx + 9, hy], [hx + 3, hy + 9], [hx + 15, hy + 9]][i];
  };

  // ───────────────────────── 1d. CHAD (aura y gimnasio) ─────────────────────────
  const DW = 32, DH = 46, DCX = 15.5;
  const CHAD_CABEZA = [
    '..hhhhhhh....',
    '.hhHHHHhhhh..',
    'hhhhhhhhhhhh.',
    'hhhssLLLLsss.',
    'hhSsshhhsshh.',
    'hSSssskssskss',
    'hSSsssssssssS',
    'hhSssssssSss.',
    'hhhhssshhhhhh',
    'hhhhhhhhhhhh.',
    '.hhhhhhhhhhh.',
    '.hhhhhhhhhhh.',
    '..hhhhhhhhh..',
    '....hhhhhh...',
  ];
  function cabezaChad(g, hx, hy, { ojos = 'normal', boca = 'sonrisa', espejo = false } = {}) {
    const w = CHAD_CABEZA[0].length;
    const P = (x, y, c) => put(g, espejo ? hx + w - 1 - x : hx + x, hy + y, c);
    CHAD_CABEZA.forEach((f, y) => { for (let x = 0; x < f.length; x++) if (f[x] !== '.') P(x, y, f[x]); });
    if (ojos === 'cerrados') { P(6, 5, 's'); P(10, 5, 's'); P(5, 5, 'k'); P(6, 6, 'k'); P(10, 6, 'k'); P(9, 6, 'k'); }
    else if (ojos === 'mareado') { P(6, 5, 'w'); P(10, 5, 'w'); P(5, 4, 'k'); P(7, 6, 'k'); P(9, 4, 'k'); P(11, 6, 'k'); }
    else if (ojos === 'serio') { P(5, 4, 'h'); P(9, 4, 'h'); P(8, 4, 'h'); P(7, 5, 'k'); }
    else if (ojos === 'ceja') { P(9, 3, 'h'); P(10, 3, 'h'); P(9, 4, 's'); P(10, 4, 's'); }
    else if (ojos === 'guino') { P(10, 5, 's'); P(9, 6, 'k'); P(10, 6, 'k'); P(11, 6, 'k'); }
    if (boca === 'sonrisa') { P(6, 9, 'k'); P(7, 9, 'w'); P(8, 9, 'w'); P(9, 9, 'w'); P(10, 9, 'k'); P(7, 10, 'k'); P(8, 10, 'k'); P(9, 10, 'k'); }
    else if (boca === 'grito') { P(7, 9, 'k'); P(8, 9, 'w'); P(9, 9, 'k'); P(7, 10, 'k'); P(8, 10, 'k'); P(9, 10, 'k'); P(8, 11, 'k'); }
    else { P(7, 9, 'k'); P(8, 9, 'k'); P(9, 9, 'k'); }
  }
  function torsoChad(g, ty) {
    const cx = DCX;
    for (let y = 0; y <= 13; y++) {
      const hw = y < 2 ? 8 + y : y < 6 ? 10 : 10 - (y - 5) * 0.55;
      for (let x = Math.round(cx - hw); x <= Math.round(cx + hw) - 1; x++) {
        const izq = x < cx - hw + 2;
        put(g, x, ty + y, izq ? 'S' : (x > cx + 2 && y < 5 ? 'L' : 's'));
      }
    }
    // pectorales, línea central y abdominales
    for (let x = Math.round(cx - 7); x <= Math.round(cx + 6); x++) if (Math.abs(x - cx) > 1) put(g, x, ty + 6 - (Math.abs(x - cx) > 5 ? 1 : 0), 'S');
    for (let y = 3; y <= 12; y++) put(g, Math.round(cx) - 1 + (y % 2 ? 0 : 0), ty + y, 'S');
    [8, 10, 12].forEach((y) => { for (let dx of [-4, -3, 2, 3]) put(g, Math.round(cx + dx) - 1, ty + y, 'S'); });
    // cinturón y pantalón
    for (let y = 14; y <= 20; y++) {
      const hw = y === 14 ? 6 : 6.5;
      for (let x = Math.round(cx - hw); x <= Math.round(cx + hw) - 1; x++) put(g, x, ty + y, y === 14 ? 'k' : (x < cx - 4 ? 'P' : 'p'));
    }
    put(g, Math.round(cx) - 1, ty + 14, 'w');
  }
  function brazoGrueso(g, puntos, grosor = 4, puno = true) {
    const ruta = [];
    for (let i = 0; i < puntos.length - 1; i++) {
      const [x0, y0] = puntos[i], [x1, y1] = puntos[i + 1]; const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1);
      for (let s = (i ? 1 : 0); s <= n; s++) ruta.push([x0 + (x1 - x0) * s / n, y0 + (y1 - y0) * s / n]);
    }
    ruta.forEach(([x, y], i) => { for (let a = 0; a < grosor; a++) for (let b = 0; b < grosor; b++) put(g, x + a - grosor / 2, y + b - grosor / 2, a === 0 ? 'S' : 's'); });
    if (puno) { const [x, y] = ruta[ruta.length - 1]; for (let a = -1; a <= 1; a++) for (let b = -1; b <= 1; b++) put(g, x + a, y + b, 's'); }
  }
  function mancuerna(g, x, y) { for (let a = -2; a <= 2; a++) put(g, x + a, y, 'k'); for (const a of [-3, 3]) for (let b = -2; b <= 2; b++) put(g, x + a, y + b, 'z'); }

  const POSES_CHAD = {
    quieto: { n: 4, fps: 2 }, caminar: { n: 4, fps: 7 }, sentado: { n: 4, fps: 3 }, dormir: { n: 2, fps: 1 },
    colgando: { n: 2, fps: 2 }, cayendo: { n: 2, fps: 4 }, feliz: { n: 2, fps: 4 }, mareado: { n: 4, fps: 6 },
    enojado: { n: 1, fps: 1 }, ronronear: { n: 2, fps: 2 }, sorpresa: { n: 1, fps: 1 }, estirarse: { n: 2, fps: 2 },
    consejo: { n: 2, fps: 3 }, flex: { n: 2, fps: 3 }, aura: { n: 4, fps: 2 }, pesas: { n: 4, fps: 3 }, lagartijas: { n: 2, fps: 2 },
  };
  function poseChad(nombre, f = 0) {
    const g = lienzo(DW, DH), cx = DCX, suelo = 43;
    if (nombre === 'lagartijas') {
      const up = f % 2 === 0, hy = up ? 26 : 31, sy = up ? 34 : 38;
      // piernas y cuerpo en plancha
      for (let x = 2; x <= 22; x++) {
        const y = Math.round(42 - (42 - sy) * (x - 2) / 20);
        for (let b = 0; b < (x < 11 ? 3 : 5); b++) put(g, x, y + b - (x < 11 ? 0 : 1), x < 11 ? (b === 0 ? 'p' : 'P') : (b === 0 ? 'L' : b > 3 ? 'S' : 's'));
      }
      put(g, 1, 42, 'z'); put(g, 1, 43, 'z'); put(g, 2, 43, 'z');
      brazoGrueso(g, [[21, sy + 1], [21, 42]], 3, false);
      for (let x = 19; x <= 23; x++) put(g, x, 43, 's');
      cabezaChad(g, 18, hy, { ojos: 'serio', boca: up ? 'serio' : 'grito' });
      return contorno(g);
    }
    const d = { by: 0, hdx: 0, brazos: 'abajo', piernas: 'pie', ojos: 'normal', boca: 'sonrisa', espejo: false };
    switch (nombre) {
      case 'quieto': d.brazos = 'cruzados'; d.by = f % 4 === 2 ? 1 : 0; break;
      case 'aura': d.brazos = 'cruzados'; d.espejo = true; d.ojos = 'normal'; d.hdx = -2; break;
      case 'caminar': d.brazos = 'caminar'; d.piernas = 'caminar'; d.by = f % 2 ? -1 : 0; break;
      case 'feliz': case 'flex': case 'estirarse': d.brazos = 'flex'; d.by = f % 2 ? -1 : 0; d.boca = f % 2 ? 'grito' : 'sonrisa'; break;
      case 'sentado': case 'pesas': d.brazos = 'pesas'; d.boca = f % 4 === 2 ? 'grito' : 'serio'; d.ojos = 'serio'; break;
      case 'dormir': d.brazos = 'cruzados'; d.ojos = 'cerrados'; d.boca = 'serio'; d.by = f % 2; break;
      case 'colgando': case 'cayendo': d.brazos = 'cruzados'; d.piernas = 'colgando'; d.ojos = 'serio'; d.boca = 'serio'; break;
      case 'mareado': d.brazos = 'abajo'; d.ojos = 'mareado'; d.boca = 'serio'; d.hdx = [0, 1, 0, -1][f % 4]; break;
      case 'enojado': d.brazos = 'cruzados'; d.ojos = 'serio'; d.boca = 'serio'; break;
      case 'ronronear': d.brazos = 'cruzados'; d.ojos = 'guino'; d.espejo = true; d.hdx = -2; break;
      case 'sorpresa': d.brazos = 'cruzados'; d.ojos = 'ceja'; d.boca = 'serio'; break;
      case 'consejo': d.brazos = 'senalar'; d.ojos = f ? 'guino' : 'normal'; break;
    }
    const ty = 15 + d.by;
    // piernas
    const pierna = (x, y1) => { for (let y = ty + 21; y <= y1; y++) for (let a = 0; a < 4; a++) put(g, x + a, y, y > y1 - 2 ? 'z' : (a === 0 ? 'P' : 'p')); put(g, x + 4, y1, 'z'); };
    if (d.piernas === 'caminar') { const s = [-1, 0, 1, 0][f % 4], L = [0, 2, 0, 0][f % 4], R = [0, 0, 0, 2][f % 4]; pierna(10 + s, suelo - L); pierna(17 - s, suelo - R); }
    else if (d.piernas === 'colgando') { pierna(10, suelo - 1); pierna(17, suelo); }
    else { pierna(10, suelo); pierna(17, suelo); }
    // cuello y torso
    for (let y = ty - 2; y <= ty; y++) for (let x = 12; x <= 19; x++) put(g, x, y, x < 14 ? 'S' : 's');
    encima(g, (t) => torsoChad(t, ty));
    const LS = [cx - 10, ty + 2], RS = [cx + 9, ty + 2];
    const brazos = (t) => {
      switch (d.brazos) {
        case 'cruzados':
          brazoGrueso(t, [LS, [cx - 10, ty + 9], [cx + 7, ty + 8]], 4); break;
        case 'flex':
          brazoGrueso(t, [LS, [cx - 14, ty + 1], [cx - 14, ty - 7]], 4); brazoGrueso(t, [RS, [cx + 13, ty + 1], [cx + 13, ty - 7]], 4);
          put(t, cx - 13, ty - 2, 'L'); put(t, cx + 12, ty - 2, 'L'); break;
        case 'pesas': {
          const ar = [12, 8, 3, 8][f % 4];
          brazoGrueso(t, [LS, [cx - 11, ty + 10]], 4); mancuerna(t, cx - 11, ty + 11);
          brazoGrueso(t, [RS, [cx + 10, ty + 8], [cx + (ar < 8 ? 7 : 10), ty + ar]], 4); mancuerna(t, cx + (ar < 8 ? 7 : 10), ty + ar);
          break;
        }
        case 'caminar': { const s = [2, 0, -2, 0][f % 4]; brazoGrueso(t, [LS, [cx - 11 - s, ty + 12]], 4); brazoGrueso(t, [RS, [cx + 10 + s, ty + 12]], 4); break; }
        case 'senalar': brazoGrueso(t, [LS, [cx - 11, ty + 12]], 4); brazoGrueso(t, [RS, [cx + 12, ty + 4], [cx + 15, ty + 1]], 4); put(t, cx + 16, ty - 1, 's'); put(t, cx + 17, ty - 2, 's'); break;
        default: brazoGrueso(t, [LS, [cx - 11, ty + 12]], 4); brazoGrueso(t, [RS, [cx + 10, ty + 12]], 4);
      }
    };
    encima(g, brazos);
    if (d.brazos === 'cruzados') encima(g, (t) => brazoGrueso(t, [RS, [cx + 9, ty + 11], [cx - 8, ty + 12]], 4));
    encima(g, (t) => cabezaChad(t, 10 + d.hdx, 1 + d.by, { ojos: d.ojos, boca: d.boca, espejo: d.espejo }));
    return contorno(g);
  }

  // ───────────────────────── 1e. FRIJOLITOS: "Pánico" (en shock) y "Sandío" (casco de sandía) ─────────────────────────
  const FW = 28, FH = 32;
  const POSES_FRIJOL = {
    quieto: { n: 4, fps: 2.5 }, caminar: { n: 4, fps: 8 }, sentado: { n: 2, fps: 1.5 }, dormir: { n: 2, fps: 1.2 },
    colgando: { n: 2, fps: 5 }, cayendo: { n: 2, fps: 10 }, feliz: { n: 2, fps: 6 }, mareado: { n: 4, fps: 6 },
    enojado: { n: 2, fps: 8 }, ronronear: { n: 2, fps: 3 }, sorpresa: { n: 2, fps: 12 }, estirarse: { n: 2, fps: 2 },
    consejo: { n: 2, fps: 4 }, shock: { n: 2, fps: 14 }, zoom: { n: 1, fps: 1 },
  };
  function frijol(nombre, f, sandia) {
    const g = lienzo(FW, FH), cx = 13.5;
    const d = { by: 0, ojos: 'normal', boca: 'normal', brazos: 'abajo', piernas: 'pie', dx: 0 };
    switch (nombre) {
      case 'quieto': d.by = f % 4 === 2 ? 1 : 0; d.ojos = sandia ? 'normal' : (f % 4 === 1 ? 'izq' : f % 4 === 3 ? 'der' : 'normal'); break;
      case 'caminar': d.by = f % 2 ? -1 : 0; d.piernas = 'caminar'; d.brazos = 'caminar'; break;
      case 'sentado': d.by = 3; d.piernas = 'sentado'; d.ojos = 'tranquilo'; break;
      case 'dormir': d.by = 3 + (f % 2); d.piernas = 'sentado'; d.ojos = 'dormido'; d.boca = 'dormido'; break;
      case 'colgando': d.ojos = 'shock'; d.boca = 'shock'; d.brazos = 'arriba'; d.piernas = 'colgando'; d.dx = f % 2; break;
      case 'cayendo': d.ojos = 'shock'; d.boca = 'shock'; d.brazos = 'arriba'; d.piernas = 'abiertas'; break;
      case 'feliz': d.ojos = 'feliz'; d.boca = 'sonrisa'; d.brazos = 'arriba'; d.by = -1; break;
      case 'mareado': d.ojos = 'mareado'; d.boca = 'ondulada'; d.dx = [0, 1, 0, -1][f % 4]; break;
      case 'enojado': case 'shock': case 'sorpresa': d.ojos = 'shock'; d.boca = 'shock'; d.brazos = 'cabeza'; d.dx = f % 2 ? 1 : -1; d.by = -1; break;
      case 'ronronear': d.ojos = 'feliz'; d.boca = 'sonrisa'; d.brazos = 'juntas'; d.dx = f % 2; break;
      case 'estirarse': d.ojos = 'dormido'; d.boca = 'shock'; d.brazos = 'arriba'; break;
      case 'consejo': d.brazos = 'senalar'; d.boca = 'sonrisa'; d.ojos = f ? 'shock' : 'normal'; break;
      case 'zoom': d.boca = 'sonrisa'; break;
    }
    if (sandia && d.boca === 'shock' && nombre !== 'cayendo' && nombre !== 'colgando') d.boca = 'sonrisa';
    const ox = d.dx, cy = 16 + d.by;
    // pies
    const pie = (x, y) => { for (let a = 0; a < 4; a++) { put(g, x + a, y, 'F'); put(g, x + a, y - 1, 'F'); } };
    if (d.piernas === 'caminar') { pie(7 + [0, 0, 1, 0][f % 4], 29 - (f % 4 === 1 ? 1 : 0)); pie(16 - [0, 0, 1, 0][f % 4], 29 - (f % 4 === 3 ? 1 : 0)); }
    else if (d.piernas === 'colgando') { pie(8, 30); pie(16, 29); }
    else if (d.piernas === 'abiertas') { pie(4, 27); pie(19, 27); }
    else if (d.piernas === 'sentado') { pie(4, 29); pie(19, 29); }
    else { pie(8, 29); pie(16, 29); }
    // cuerpo (frijol) con camiseta
    const cam = sandia ? 6 : 4;
    elipse(g, cx + ox, cy, 9, 11.5, (x, y) => {
      if (y >= cy + cam) return (x < cx + ox - 6 ? 'U' : 'T');
      return x < cx + ox - 6 ? 's' : 'f';
    });
    for (let x = Math.round(cx + ox - 3); x <= Math.round(cx + ox + 3); x++) put(g, x, cy + cam, x === Math.round(cx + ox - 3) || x === Math.round(cx + ox + 3) ? 'U' : 'f'); // cuello de la camiseta
    const E = (x, y, c) => put(g, Math.round(cx + ox + x), cy + y, c);
    if (sandia) {
      // casco de sandía (cubre los ojos)
      elipse(g, cx + ox, cy - 4, 10, 8, (x, y) => (y > cy - 2 ? null : y === cy - 2 ? 'l' : ((x + 100) % 3 === 0 ? 'G' : 'g')));
      for (let x = -9; x <= 9; x++) E(x, -1, 'r');
      // nariz y sonrisa engreída
      for (let x = -8; x <= 8; x++) E(x, 0, 's');
      E(-1, 1, 's'); E(0, 1, 's'); E(-2, 2, 's'); E(1, 2, 's'); E(-1, 2, 'S'); E(0, 2, 'S'); E(-3, 2, 's'); E(2, 2, 's');
      if (d.boca === 'shock') { E(-1, 4, 'k'); E(0, 4, 'k'); E(-1, 5, 'k'); E(0, 5, 'k'); }
      else if (d.boca === 'dormido') { E(-1, 4, 'S'); E(0, 4, 'S'); }
      else { for (let x = -3; x <= 2; x++) E(x, 5, 'S'); E(-4, 4, 'S'); E(3, 4, 'S'); }
      if (d.ojos === 'feliz' || d.ojos === 'mareado') { E(-6, 2, 'b'); E(5, 2, 'b'); }
    } else {
      // cejas y ojos
      const ojo = (x0) => {
        switch (d.ojos) {
          case 'shock': for (let y = -6; y <= -2; y++) for (let x = 0; x < 4; x++) if (!((y === -6 || y === -2) && (x === 0 || x === 3))) E(x0 + x, y, 'w'); E(x0 + 1.5, -4, 'k'); E(x0, -8, 'k'); E(x0 + 1, -9, 'k'); E(x0 + 2, -9, 'k'); E(x0 + 3, -8, 'k'); break;
          case 'feliz': E(x0, -3, 'k'); E(x0 + 1, -4, 'k'); E(x0 + 2, -4, 'k'); E(x0 + 3, -3, 'k'); break;
          case 'dormido': E(x0, -3, 'k'); E(x0 + 1, -2, 'k'); E(x0 + 2, -2, 'k'); E(x0 + 3, -3, 'k'); break;
          case 'tranquilo': E(x0, -3, 'k'); E(x0 + 1, -3, 'k'); E(x0 + 2, -3, 'k'); E(x0 + 1, -2, 'k'); break;
          case 'mareado': E(x0, -5, 'k'); E(x0 + 2, -5, 'k'); E(x0 + 1, -4, 'k'); E(x0, -3, 'k'); E(x0 + 2, -3, 'k'); break;
          case 'izq': E(x0, -4, 'k'); E(x0, -3, 'k'); E(x0 + 1, -4, 'w'); break;
          case 'der': E(x0 + 2, -4, 'k'); E(x0 + 2, -3, 'k'); E(x0 + 1, -4, 'w'); break;
          default: E(x0 + 1, -4, 'k'); E(x0 + 1, -3, 'k'); E(x0 + 2, -4, 'w');
        }
      };
      ojo(-6); ojo(2);
      if (d.ojos === 'shock') { E(-3, -11, 'S'); E(-1, -11, 'S'); E(1, -11, 'S'); E(-2, -12, 'S'); E(0, -12, 'S'); } // arrugas de la frente
      // boca
      if (d.boca === 'shock') { for (let y = 0; y <= 3; y++) for (let x = -2; x <= 1; x++) if (!((y === 0 || y === 3) && (x === -2 || x === 1))) E(x, y, y >= 2 ? 'R' : 'k'); }
      else if (d.boca === 'sonrisa') { E(-2, 0, 'k'); E(-1, 1, 'k'); E(0, 1, 'k'); E(1, 0, 'k'); }
      else if (d.boca === 'ondulada') { E(-2, 1, 'k'); E(-1, 0, 'k'); E(0, 1, 'k'); E(1, 0, 'k'); }
      else if (d.boca === 'dormido') { E(-1, 1, 'k'); E(0, 1, 'k'); }
      else { E(-1, 1, 'k'); E(0, 1, 'k'); }
      put(g, Math.round(cx + ox - 6), cy - 1, 'b'); put(g, Math.round(cx + ox + 5), cy - 1, 'b');
    }
    // brazos cortitos
    const br = (t, x0, y0, x1, y1) => {
      const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1);
      for (let i = 0; i <= n; i++) { const x = x0 + (x1 - x0) * i / n, y = y0 + (y1 - y0) * i / n, c = i < n * 0.4 ? 'T' : 'f'; put(t, x, y, c); put(t, x + 1, y, c); }
    };
    const L = cx + ox - 9, R = cx + ox + 8, y0 = cy + 5;
    encima(g, (t) => {
      const b = (a, b2, c, e) => br(t, a, b2, c, e);
      switch (d.brazos) {
        case 'cabeza': b(L, y0, L - 1, cy - 4); b(L - 1, cy - 4, L + 1, cy - 8); b(R, y0, R + 1, cy - 4); b(R + 1, cy - 4, R - 1, cy - 8); break;
        case 'arriba': b(L, y0, L - 3, cy - 7); b(R, y0, R + 3, cy - 7); break;
        case 'juntas': b(L, y0, cx + ox - 3, y0 + 3); b(R, y0, cx + ox + 1, y0 + 3); break;
        case 'caminar': { const s = [1, 0, -1, 0][f % 4]; b(L, y0, L - 2, y0 + 5 + s); b(R, y0, R + 2, y0 + 5 - s); break; }
        case 'senalar': b(L, y0, L - 2, y0 + 5); b(R, y0, R + 4, y0 - 4); break;
        default: b(L, y0, L - 2, y0 + 6); b(R, y0, R + 2, y0 + 6);
      }
    });
    return contorno(g);
  }
  const posePanico = (n, f) => frijol(n, f, false);
  const poseSandio = (n, f) => frijol(n, f, true);

  // ───────────────────────── 2. PALETAS ─────────────────────────
  const PELAJES = {
    naranja: { f: '#f4a259', s: '#cf7536', l: '#fff1dc', o: '#2a1b2e', k: '#2a1b2e', e: '#4cc9f0' },
    gris: { f: '#9aa5b8', s: '#6f7a8f', l: '#eef2f8', o: '#1c1f2b', k: '#1c1f2b', e: '#7ee787' },
    negro: { f: '#3a3348', s: '#26212f', l: '#6c6383', o: '#0e0b14', k: '#0e0b14', e: '#ffd166' },
    blanco: { f: '#f6f3ee', s: '#d4cdc4', l: '#ffffff', o: '#2b2633', k: '#2b2633', e: '#a78bfa' },
    crema: { f: '#f1d9b5', s: '#c9a77d', l: '#fff8ec', o: '#3a2a20', k: '#3a2a20', e: '#5b8def' },
  };
  const FIJOS = { q: '#ff8a3d', p: '#ff8fab', b: '#ffb3c1', w: '#ffffff', a: '#8b5cf6', A: '#5b3bb0', g: '#ffd166', r: '#ff5c8a', z: '#cfe6ff' };

  const CABELLOS = {
    rosa: { h: '#ff9ecb', H: '#d9659c', e: '#7c5cff' },
    negro: { h: '#3a3652', H: '#24213a', e: '#ff6b9a' },
    castano: { h: '#9a6440', H: '#6e4329', e: '#3fb6a8' },
    plateado: { h: '#e6e8f7', H: '#a8acd0', e: '#4cc9f0' },
    azul: { h: '#6fa8ff', H: '#4176d9', e: '#ffd166' },
    rojo: { h: '#e8505b', H: '#a8323d', e: '#ffd166' },
  };
  const FIJOS_CHICA = Object.assign({}, FIJOS, { c: '#ffe0cc', C: '#eab196', k: '#1d1828', o: '#1d1828', b: '#ffaabf', m: '#c2566f', t: '#3a3358', B: '#5a3a2e', n: '#2e2a48', N: '#1f1c33' });

  const PELOS_CHIBI = {
    nieve: { h: '#eeeaf5', H: '#bdb4d4', e: '#e0464e', v: '#a9c99f', V: '#7ea476' },
    carbon: { h: '#433f52', H: '#2a2736', e: '#ff9a3d', v: '#a3a8b5', V: '#747a89' },
    lila: { h: '#d3bfff', H: '#9f86dc', e: '#6b4bd6', v: '#ffd2e1', V: '#e3a2bc' },
    rosa: { h: '#ffc6de', H: '#e391b6', e: '#c2306b', v: '#c9e4ff', V: '#93b9e6' },
    menta: { h: '#c4f0e2', H: '#82c7b1', e: '#2f8f7a', v: '#fff0c2', V: '#ddc277' },
  };
  const FIJOS_CHIBI = Object.assign({}, FIJOS, { c: '#ffe6d8', C: '#f3c4ad', k: '#2a2130', o: '#2a2130', b: '#ffa3b6', R: '#ff5a7a', m: '#b8485e', d: '#2d2b38', t: '#3b3446', B: '#5b4a63', x: '#4a4858', X: '#7fe0ff' });
  const FRASES_CHIBI = {
    clic: ['¿E-eh…?', '¡Ah! H-hola…', '…¿sí?', 'N-no me mires tanto…', '¿Q-qué pasa?'],
    caricia: ['…eso no está mal ///', 'Mmm… ♥', 'E-está bien… un poquito más'],
    timida: ['¡N-no me toques tanto! ///', '¡Uwaaa! ///', 'Q-qué vergüenza…', '¡B-baka! ///'],
    enojo: ['¡N-no me toques tanto! ///', 'Hmph… ///'],
    mareo: ['Todo gira… @_@', 'M-mi cabeza…'],
    despertar: ['¿Mm…? Solo descansaba los ojos…', '*bosteza* …cinco minutos más', '¡No estaba dormida! …///'],
    agarrar: ['¡¿E-eh?! ¡Bájame…!', '¡Kyaa!', 'N-no tan alto…'],
  };
  const PIELES_CHAD = {
    byn: { s: '#c4c4c4', S: '#8a8a8a', L: '#ececec', h: '#2a2a2a', H: '#4a4a4a', p: '#3a3a3a', P: '#262626', z: '#161616', k: '#0e0e0e', o: '#0b0b0b' },
    color: { s: '#d9a27c', S: '#a8714f', L: '#f2c6a3', h: '#2a1d17', H: '#4a342a', p: '#2d3a55', P: '#1f2840', z: '#1a1a1a', k: '#1a1110', o: '#140d0b' },
    bronce: { s: '#b9825a', S: '#86563a', L: '#dba57c', h: '#151111', H: '#352a25', p: '#3a3a3a', P: '#222', z: '#111', k: '#120c0a', o: '#0d0908' },
  };
  const FIJOS_CHAD = Object.assign({}, FIJOS, { w: '#ffffff' });
  const FRASES_CHAD = {
    clic: ['*flexiona*', 'Sí.', 'Aura +1000', 'Ni lo dudes, rey.', 'Disciplina.'],
    caricia: ['Gracias, rey.', 'Respeto.', '*asiente con calma*'],
    enojo: ['Tranquilo, campeón.', 'El aura no se pierde.'],
    mareo: ['Ni el mareo me quita el aura.', 'Interesante.'],
    despertar: ['Solo estaba meditando.', 'El aura recarga sola.'],
    agarrar: ['Ok.', 'Interesante decisión.', '*sigue con los brazos cruzados*'],
  };
  const CONSEJOS_CHAD = ['Haz copia del guardado, rey. Los chads no pierden progreso.', 'Hidrátate, campeón.', 'Postura recta. Aura intacta.', 'Un descanso también es entrenar.'];
  const PIELES_FRIJOL = {
    celeste: { f: '#9fd3ff', s: '#6fa9dd', S: '#4f86b8', F: '#2f3a52', T: '#f5f5f5', U: '#c9cbd6' },
    lila: { f: '#cdb5ff', s: '#9f86dc', S: '#7b62b8', F: '#3a2f52', T: '#f5f5f5', U: '#c9cbd6' },
    menta: { f: '#aef0c8', s: '#7fc7a0', S: '#5a9f7c', F: '#2f4a3c', T: '#f5f5f5', U: '#c9cbd6' },
  };
  const PIELES_SANDIO = {
    amarillo: { f: '#ffd45c', s: '#e6b13a', S: '#c08a22', F: '#4a3a2a', T: '#f5f5f5', U: '#c9cbd6' },
    naranja: { f: '#ffb36b', s: '#e08a45', S: '#b96a2c', F: '#4a3a2a', T: '#f5f5f5', U: '#c9cbd6' },
    lila: { f: '#cdb5ff', s: '#9f86dc', S: '#7b62b8', F: '#3a2f52', T: '#f5f5f5', U: '#c9cbd6' },
  };
  const FIJOS_FRIJOL = Object.assign({}, FIJOS, { k: '#231a2a', o: '#231a2a', R: '#ff5a7a', b: '#ffa3b6', g: '#3fae4a', G: '#1f6b2c', l: '#d8f5c0', r: '#ff5a6e' });
  const FRASES_PANICO = {
    clic: ['¡¿QUÉ?!', '¡¿CÓMO?!', '¡NO PUEDE SER!', '¡¿EN SERIO?!', '¡¿QUÉ PASÓ?!'],
    caricia: ['…¿y eso?', 'Ok… me calmo… creo'],
    enojo: ['¡¿OTRA VEZ?!', '¡¿POR QUÉ ME HACES ESTO?!'],
    mareo: ['¡¿POR QUÉ GIRA TODO?!'],
    despertar: ['¡¿ME DORMÍ?!', '¡¿QUÉ HORA ES?!'],
    agarrar: ['¡¿QUÉ HACES?!', '¡AAAAH!', '¡BÁJAME!'],
  };
  const CONSEJOS_PANICO = ['¡¿TODAVÍA no has hecho copia del guardado?!', '¡¿Llevas horas jugando sin descanso?!', '¡¿Ya tomaste agua hoy?!'];
  const FRASES_SANDIO = {
    clic: ['…', '*sonríe*', 'hehe', '…sandía.'],
    caricia: ['…hehe', '…♥'],
    enojo: ['…', '…sandía seria.'],
    mareo: ['…sandía mareada.'],
    despertar: ['…', '…hm.'],
    agarrar: ['…wiii', '…'],
  };
  const CONSEJOS_SANDIO = ['…haz copia del guardado. hehe.', '…toma agua. o sandía.', '…descansa los ojos. hehe.'];
  const FRASES_GATO = {
    clic: ['¡Miau!', '¡Nya~!', '¿Mm?', '¡Hola!', 'Prrr…'],
    caricia: ['Prrrr… ♥', 'Ahí, justo ahí…', 'Prrr prrr'],
    enojo: ['¡Fsss! Ya, ya…', '¡Oye! Me mareas', '¡Miau! >:c'],
    mareo: ['Todo da vueltas…', '@_@', 'Otra vez no…'],
    despertar: ['¿Eh? ¡Estaba durmiendo!', '*bosteza*', 'Cinco minutitos más…'],
    agarrar: ['¡Ey!', 'Bájame…', '¡Wiii!'],
  };
  const FRASES_CHICA = {
    clic: ['¡Hola!', '¿Me necesitas?', 'Hehe~', '¡Aquí estoy!', '¿Sí?'],
    caricia: ['Hehe… eso da cosquillas', '¡Qué amable! ♪', 'Mmm~ ♥'],
    enojo: ['¡Oye! ¡Ya basta! >:c', '¡Que me vas a marear!', 'Hmph.'],
    mareo: ['Todo da vueltas…', '@_@ ¿Dónde estoy?', 'Uuuh… mi cabeza…'],
    despertar: ['¿Eh? ¡No estaba dormida!', '*bosteza* ¿Ya es de día?', '¡Ah! Me asustaste'],
    agarrar: ['¡Wah! ¡Bájame!', '¡Eeeh!', '¡Wiii~!', '¡Cuidado con el pelo!'],
  };
  const CONSEJOS = [
    'Consejo: haz una copia de tu guardado antes de editarlo.',
    'Puedes arrastrarme a donde quieras. ¡O lanzarme!',
    'Si una traducción suena rara, prueba con otro motor.',
    'Tómate un descanso de vez en cuando, ¿vale?',
    'Si te molesto, puedes ocultarme desde Ajustes.',
    'Suéltame encima de una ventana o tarjeta y me quedo ahí.',
  ];

  const PERSONAJES = {
    gato: {
      nombre: 'Mochi', W, H, PIE: 26, poses: POSES, pose, alias: { consejo: 'sentado' },
      variantes: PELAJES, porDefecto: 'naranja', fijos: FIJOS, frases: FRASES_GATO, cadenas: [],
      vars: { f: '--rex-mascota-pelaje', s: '--rex-mascota-sombra', l: '--rex-mascota-claro', o: '--rex-mascota-contorno', e: '--rex-mascota-ojos', p: '--rex-mascota-rosa', b: '--rex-mascota-mejillas', g: '--rex-mascota-cascabel' },
      kIgualO: true,
    },
    chad: {
      nombre: 'Chad', W: DW, H: DH, PIE: 45, poses: POSES_CHAD, pose: poseChad, alias: {},
      variantes: PIELES_CHAD, porDefecto: 'byn', fijos: FIJOS_CHAD, frases: FRASES_CHAD, consejos: CONSEJOS_CHAD, vars: {}, cadenas: [],
      clic: 'flex', extras: ['aura', 'pesas', 'lagartijas', 'aura'], aura: ['aura', 'dormir', 'flex'], sinEnojo: true,
    },
    panico: {
      nombre: 'Pánico', W: FW, H: FH, PIE: 32, poses: POSES_FRIJOL, pose: posePanico, alias: {},
      variantes: PIELES_FRIJOL, porDefecto: 'celeste', fijos: FIJOS_FRIJOL, frases: FRASES_PANICO, consejos: CONSEJOS_PANICO, vars: {}, cadenas: [],
      clic: 'shock',
    },
    sandio: {
      nombre: 'Sandío', W: FW, H: FH, PIE: 32, poses: POSES_FRIJOL, pose: poseSandio, alias: {},
      variantes: PIELES_SANDIO, porDefecto: 'amarillo', fijos: FIJOS_FRIJOL, frases: FRASES_SANDIO, consejos: CONSEJOS_SANDIO, vars: {}, cadenas: [],
      clic: 'zoom',
    },
    chibi: {
      nombre: 'Nubi', W: BW, H: BH, PIE: 34, poses: POSES_CHIBI, pose: poseChibi, alias: {}, timida: true,
      variantes: PELOS_CHIBI, porDefecto: 'nieve', fijos: FIJOS_CHIBI, frases: FRASES_CHIBI,
      vars: { h: '--rex-mascota-cabello', H: '--rex-mascota-cabello-sombra', e: '--rex-mascota-ojos', c: '--rex-mascota-piel', v: '--rex-mascota-hoodie', V: '--rex-mascota-hoodie-sombra' },
      cadenas: [
        { ancla: anclasChibi(1), n: 8, largo: 1.7, grosor: [5, 5, 4, 4, 3, 3, 2, 2], reposo: [-0.12, 1], rigidez: 0.05 },
        { ancla: anclasChibi(2), n: 8, largo: 1.7, grosor: [5, 5, 4, 4, 3, 3, 2, 2], reposo: [0.12, 1], rigidez: 0.05 },
        { ancla: anclasChibi(0), n: 5, largo: 1.6, grosor: [2, 2, 2, 1, 1], reposo: [0.7, -1], rigidez: 0.3, gravedad: 0.15, amort: 0.86 },
      ],
    },
    chica: {
      nombre: 'Rexi', W: CW, H: CH, PIE: 43, poses: POSES_CHICA, pose: poseChica, alias: {},
      variantes: CABELLOS, porDefecto: 'rosa', fijos: FIJOS_CHICA, frases: FRASES_CHICA,
      vars: { h: '--rex-mascota-cabello', H: '--rex-mascota-cabello-sombra', e: '--rex-mascota-ojos', c: '--rex-mascota-piel' },
      // coleta: cadena con física (péndulo) que nace detrás de la cabeza
      cadenas: [{ ancla: anclaChica, n: 9, largo: 1.6, grosor: [3, 4, 4, 4, 3, 3, 3, 2, 2], reposo: [-0.75, 1] }],
    },
  };

  // ───────────────────────── 2b. MASCOTAS HD (rex-mascota-hd.js) ─────────────────────────
  // Se cargan antes que este archivo. Las 6 clásicas heredan de aquí colores y frases; las nuevas traen todo.
  const HD = {}, VIVOS = global.REX_MASCOTAS_HD;
  if (VIVOS) for (const id in VIVOS.FICHAS) {
    const F = VIVOS.FICHAS[id], V = PERSONAJES[id] || {}, S = HD[id] = Object.assign({}, F);
    S.variantes = F.variantes || V.variantes; S.porDefecto = V.porDefecto || Object.keys(S.variantes)[0];
    S.fijos = Object.assign({ o: '#241a33', k: '#241a33' }, V.fijos || FIJOS, F.fijos);
    S.frases = F.frases || V.frases; S.consejos = F.consejos || V.consejos; S.vars = V.vars || {}; S.kIgualO = V.kIgualO;
  }
  // estilo 'hd' (por defecto), 'pixelhd' (pixel art detallado) o 'pixel' (los 6 dibujos clásicos; las demás usan el detallado)
  const ficha = (id, estilo) => (estilo === 'pixel' && PERSONAJES[id]) || HD[id] || PERSONAJES[id] || HD.gato || PERSONAJES.gato;
  const existe = (id) => !!(PERSONAJES[id] || HD[id]);

  function oscurecer(color, f) {
    const m = /^#?([0-9a-f]{6})$/i.exec((color || '').trim());
    if (!m) return color;
    const n = parseInt(m[1], 16);
    const c = (v) => Math.max(0, Math.min(255, Math.round(v * f))).toString(16).padStart(2, '0');
    return '#' + c(n >> 16) + c((n >> 8) & 255) + c(n & 255);
  }

  // ───────────────────────── 3. CONTROLADOR (DOM) ─────────────────────────
  const CSS = `
.rexm-capa{position:fixed;top:0;right:0;bottom:0;left:0;pointer-events:none;overflow:hidden;z-index:var(--rexm-z,9000);transition:opacity .35s ease}
.rexm-capa.rexm-oculta{opacity:0}
.rexm-gato{position:absolute;left:0;top:0;will-change:transform}
.rexm-cuerpo{position:absolute;left:0;top:0;transform-origin:50% 92%}
.rexm-cuerpo canvas{display:block;image-rendering:pixelated;image-rendering:crisp-edges}
.rexm-toque{position:absolute;pointer-events:auto;cursor:grab;touch-action:none;-webkit-user-select:none;user-select:none;-webkit-tap-highlight-color:transparent}
.rexm-capa.rexm-oculta .rexm-toque{pointer-events:none}
.rexm-gato{transition:opacity .25s ease}
.rexm-fantasma .rexm-gato{opacity:.45}
.rexm-arrastrando .rexm-toque{cursor:grabbing}
.rexm-sombra{position:absolute;height:6px;border-radius:50%;background:radial-gradient(closest-side,rgba(0,0,0,.35),rgba(0,0,0,0));pointer-events:none}
.rexm-burbuja{position:absolute;left:0;top:0;max-width:220px;padding:7px 10px;font:600 12px/1.35 var(--rex-mascota-fuente,system-ui,"Segoe UI",sans-serif);
  color:var(--rex-mascota-burbuja-texto,#f5f3ff);background:var(--rex-mascota-burbuja-fondo,rgba(24,18,40,.92));
  border:2px solid var(--rex-mascota-burbuja-borde,var(--rex-acento,#8b5cf6));border-radius:10px;box-shadow:0 6px 18px rgba(0,0,0,.35);
  opacity:0;transform:translate(-50%,-100%) scale(.85);transform-origin:50% 100%;transition:opacity .18s ease,transform .18s cubic-bezier(.3,1.6,.5,1);pointer-events:none;white-space:pre-line}
.rexm-burbuja.rexm-ver{opacity:1;transform:translate(-50%,-100%) scale(1)}
.rexm-burbuja::after{content:"";position:absolute;left:50%;bottom:-8px;margin-left:calc(var(--rexm-pico,0px) - 6px);border:6px solid transparent;border-top-color:var(--rex-mascota-burbuja-borde,var(--rex-acento,#8b5cf6))}
.rexm-p{position:absolute;image-rendering:pixelated;pointer-events:none;animation:rexm-sube 1.3s ease-out forwards}
.rexm-p.rexm-z{animation:rexm-zeta 2.2s ease-out forwards}
.rexm-p.rexm-est{animation:rexm-orbita .9s linear forwards}
@keyframes rexm-sube{0%{opacity:0;transform:translate(0,4px) scale(.6)}15%{opacity:1;transform:translate(0,0) scale(1.1)}100%{opacity:0;transform:translate(var(--dx,0px),-38px) scale(.9)}}
@keyframes rexm-zeta{0%{opacity:0;transform:translate(0,0) scale(.6)}20%{opacity:1}100%{opacity:0;transform:translate(22px,-34px) scale(1.1)}}
@keyframes rexm-orbita{0%{opacity:0;transform:translate(-12px,0)}20%{opacity:1}50%{transform:translate(0,-6px)}100%{opacity:0;transform:translate(12px,0)}}
@media (prefers-reduced-motion: reduce){.rexm-p{animation-duration:.01s}}
`;

  const azar = (a) => a[Math.floor(Math.random() * a.length)];
  const lim = (v, a, b) => Math.max(a, Math.min(b, v));
  const REACCIONES = {
    bien: ['¡Lo logramos!', '¡Quedó listo!', '¡Buen trabajo!'],
    mal: ['Uy, algo falló. Mira el aviso.', 'Eso no salió bien. Lee el aviso y prueba otra vez.'],
    adios: ['¡Que te diviertas!', '¡A jugar! Aquí te espero.', '¡Suerte!'],
    hola: ['¡Volviste! ¿Cómo te fue?', '¡Hola otra vez!', '¡Qué bueno verte!'],
  };
  // Cosas que la mascota no debe tapar
  const NO_TAPAR = 'button,a[href],input,select,textarea,summary,[role=button],[role=switch],[role=slider],[role=dialog],[aria-modal=true]';
  const SUELTAS = new Set(['celebrar', 'saludar', 'bailar', 'trabajar', 'preocupado']); // animaciones con reloj propio
  const RAPIDOS = new Set(['caminar', 'cayendo', 'feliz', 'agarrado', 'aterrizar', 'enojado', 'sorpresa', 'timida', 'zoom', 'shock']);

  const Base = (typeof EventTarget !== 'undefined') ? EventTarget : class {};

  class RexMascota extends Base {
    constructor(opciones = {}) {
      super();
      this.o = Object.assign({
        escala: 3, nombre: 'Mochi', pelaje: 'tema', plataformas: '[data-rex-plataforma]',
        zIndex: 50, guardar: true, claveGuardado: 'rex-mascota', visible: true,
        margenInferior: 0, hablar: true, dormirTras: 60, personaje: 'gato', estilo: 'hd', consejos: CONSEJOS, cadaConsejo: 240,
        fisica: true, reacciones: true, apartarse: true,
      }, opciones);
      this._cache = new Map();
      this._cargar();
      this.S = ficha(this.o.personaje, this.o.estilo);
      if (!opciones.nombre) this.o.nombre = this.S.nombre;
      this.verguenza = 0; this.cad = []; this._movCad = 0; this._orig = null; this._iConsejo = 0; this._ultConsejo = performance.now();
      this.esc = this.o.escala;
      this.x = 0; this.y = 0; this.vx = 0; this.vy = 0; this.dir = 1;
      this.estado = 'cayendo'; this.tEstado = 0; this.t = 0; this.timer = 0;
      this.ang = 0; this.angV = 0; this.sx = 1; this.sy = 1;
      this.soporte = null; this.parpadeo = 0; this.clics = []; this.caricia = 0;
      this.ultInteraccion = performance.now(); this._pt = []; this._pv = 0;
      this.cursor = null; this.activo = false; this._raf = 0; this._to = 0;
      this._reducido = global.matchMedia && global.matchMedia('(prefers-reduced-motion: reduce)').matches;
      this._crearDom();
      this.cad = (this.S.cadenas || []).map((c) => ({ c, pts: null }));
      this._leerTema();
      this._bucle = this._bucle.bind(this);
      this._enlazar();
      this._entrada();
      if (this.o.visible) this.mostrar(); else this.ocultar();
    }

    // ── API pública ──
    mostrar() { this.o.visible = true; this.capa.classList.remove('rexm-oculta'); this._guardar(); this._reanudar(); this._emitir('mostrar'); }
    ocultar() { this.o.visible = false; this.capa.classList.add('rexm-oculta'); this._guardar(); this._parar(); this._emitir('ocultar'); }
    alternar() { this.o.visible ? this.ocultar() : this.mostrar(); return this.o.visible; }
    get visible() { return this.o.visible; }
    pausar() { this._pausaManual = true; this._parar(); }
    reanudar() { this._pausaManual = false; this._reanudar(); }
    setPelaje(n) { this.o.pelaje = n; this._leerTema(); this._guardar(); }
    darConsejo(texto) {
      const lista = (this.o.consejos === CONSEJOS && this.S.consejos) ? this.S.consejos.concat(CONSEJOS) : (this.o.consejos || []);
      if (!texto && !lista.length) return;
      this._ultConsejo = performance.now();
      if (!texto) { texto = lista[this._iConsejo % lista.length]; this._iConsejo++; }
      if (['quieto', 'sentado', 'caminar', 'estirarse', 'ronronear'].includes(this.estado)) this._set('consejo', 3.2);
      this.decir(texto, Math.max(3500, texto.length * 70));
      this._emitir('consejo', { texto });
    }
    setPersonaje(nombre) {
      const S = ficha(nombre, this.o.estilo);
      if (!existe(nombre) || this.S === S) return;
      const pie = this._pieY();
      this.o.personaje = nombre; this.S = S; this.o.nombre = this.S.nombre;
      if (!this.S.variantes[this.o.pelaje]) this.o.pelaje = 'tema';
      this.cad = (this.S.cadenas || []).map((c) => ({ c, pts: null }));
      this._ajustarTam(); this._leerTema();
      this.y = pie - this.S.PIE * this.u; this.x = lim(this.x, 0, Math.max(0, global.innerWidth - this.cw));
      this.toque.title = this.o.nombre; this._guardar();
      this._set('sorpresa', 0.6); this._particula('estrella', 0, 4, 'rexm-est'); this._render(true);
      this._emitir('personaje', { personaje: nombre });
    }
    /** Pixeles de pantalla que ocupa cada pixel del estilo detallado. */
    _q() { return Math.max(this.p > 1 ? 2 : 1, Math.round(this.p / 1.5)); }
    /** 'hd', 'pixelhd' o 'pixel'. */
    setEstilo(e) {
      if (e === this.o.estilo) return;
      this.o.estilo = e; this._Sant = this.S; this.S = null; this.setPersonaje(this.o.personaje);
    }
    /** Hace una animación un rato: celebrar, saludar, bailar, trabajar, preocupado… Devuelve si pudo. */
    animar(nombre, seg = 2) {
      if (!this.o.visible || !this.S.poses[nombre] || this._reducido || ['agarrado', 'cayendo', 'mareado', 'feliz'].includes(this.estado)) return false;
      this._interaccion(); this._aDormir = false; this._set(nombre, seg); return true;
    }
    get personaje() { return this.o.personaje; }
    setEscala(e) {
      e = Math.max(1, e); if (e === this.esc) return;
      const pie = this._pieY();
      this.esc = this.o.escala = e; this._cache.clear(); this._pcache = {}; this._ajustarTam();
      this.y = pie - this.S.PIE * this.u; this.x = lim(this.x, 0, Math.max(0, global.innerWidth - this.cw)); // los pies quedan donde estaban
      this._guardar(); this._render(true);
    }
    /** Ajustes en vivo: { cadaConsejo (s), fisica, reacciones, apartarse }. */
    configurar(c) { Object.assign(this.o, c); if (!this.o.apartarse) this._fantasma(false); }
    /** Reacción a algo de la app: 'bien' | 'mal' | 'adios' | 'hola'. Con texto fijo si se pasa. */
    reaccionar(que, texto) {
      if (!this.o.reacciones || !this.o.visible || this._arrastre || !REACCIONES[que]) return;
      if (que === 'mal' && performance.now() - (this._ultMal || -1e9) < 8000) return; // varios errores seguidos = una sola reacción
      if (que === 'mal') this._ultMal = performance.now();
      this._interaccion(); this._aDormir = false; this._ultConsejo = performance.now();
      const enSuelo = !['cayendo', 'agarrado', 'mareado', 'feliz'].includes(this.estado);
      if (que === 'mal') {
        if (enSuelo && !this.animar('preocupado', 2.6)) this._set(this.S.poses.shock ? 'shock' : 'sorpresa', 1.4);
        this._particula('sudor', 10, 2); this._particula('exclamacion', -8, -2);
      } else {
        if (enSuelo && !this._reducido && !this.animar(que === 'bien' ? 'celebrar' : 'saludar', 2.6)) { this._set('feliz'); this.vy = -lim(420 * this.esc / 3, 260, 700); }
        this._particula('corazon', 8, 0);
        if (que === 'bien') { this._particula('brillo', -12, 8); this._particula('brillo', 14, 8); }
      }
      if (this.o.hablar) this.decir(texto || azar(REACCIONES[que]), 3600);
    }
    actualizarTema() { this._leerTema(); }
    dormir() { this._set('dormir'); }
    despertar() { if (this.estado === 'dormir') this._despertar(); }
    decir(texto, ms = 3200) {
      if (!this.o.visible) return;
      this.burbuja.textContent = texto; this.burbuja.classList.add('rexm-ver');
      this._ladoBurbuja(); clearTimeout(this._tb);
      this._tb = setTimeout(() => this.burbuja.classList.remove('rexm-ver'), ms);
      this._emitir('decir', { texto });
    }
    destruir() {
      this._parar(); this._desenlazar && this._desenlazar(); this.capa.remove();
    }

    // ── Persistencia ──
    _cargar() {
      if (!this.o.guardar) return;
      try {
        const d = JSON.parse(localStorage.getItem(this.o.claveGuardado) || 'null');
        if (d) { if (typeof d.visible === 'boolean') this.o.visible = d.visible; if (d.pelaje) this.o.pelaje = d.pelaje; if (d.escala) this.o.escala = d.escala; if (d.estilo) this.o.estilo = d.estilo; if (d.personaje && existe(d.personaje)) this.o.personaje = d.personaje; this._xGuardada = d.x; }
      } catch (e) { /* sin almacenamiento */ }
    }
    _guardar() {
      if (!this.o.guardar) return;
      try { localStorage.setItem(this.o.claveGuardado, JSON.stringify({ visible: this.o.visible, personaje: this.o.personaje, estilo: this.o.estilo, pelaje: this.o.pelaje, escala: this.o.escala, x: Math.round(this.x) })); } catch (e) { }
    }

    // ── DOM ──
    _crearDom() {
      if (!document.getElementById('rexm-estilos')) {
        const st = document.createElement('style'); st.id = 'rexm-estilos'; st.textContent = CSS; document.head.appendChild(st);
      }
      const capa = this.capa = document.createElement('div'); capa.className = 'rexm-capa';
      capa.style.setProperty('--rexm-z', this.o.zIndex);
      this.sombra = document.createElement('div'); this.sombra.className = 'rexm-sombra';
      this.gato = document.createElement('div'); this.gato.className = 'rexm-gato';
      this.cuerpoEl = document.createElement('div'); this.cuerpoEl.className = 'rexm-cuerpo';
      this.canvas = document.createElement('canvas'); this.ctx = this.canvas.getContext('2d');
      this.toque = document.createElement('div'); this.toque.className = 'rexm-toque';
      this.toque.setAttribute('role', 'img'); this.toque.setAttribute('aria-label', 'Mascota ' + this.o.nombre + ': puedes tocarla, acariciarla y arrastrarla');
      this.toque.title = this.o.nombre;
      this.cuerpoEl.append(this.canvas, this.toque); this.gato.append(this.cuerpoEl);
      this.burbuja = document.createElement('div'); this.burbuja.className = 'rexm-burbuja';
      capa.append(this.sombra, this.gato, this.burbuja);
      document.body.appendChild(capa);
      this._ajustarTam();
    }
    _ajustarTam() {
      const dpr = global.devicePixelRatio || 1;
      this.p = Math.max(1, Math.round(this.esc * dpr)); // tamaño real de cada pixel de arte
      const W = this.S.W, H = this.S.H;
      this.canvas.width = W * this.p; this.canvas.height = H * this.p;
      this.canvas.style.width = (W * this.p / dpr) + 'px'; this.canvas.style.height = (H * this.p / dpr) + 'px';
      this.cw = W * this.p / dpr; this.ch = H * this.p / dpr; this.u = this.p / dpr;
      this._ultClave = null;
    }
    _leerTema() {
      const cs = getComputedStyle(document.documentElement);
      const v = (n) => cs.getPropertyValue(n).trim();
      const S = this.S, V = S.variantes;
      const pal = Object.assign({}, S.fijos, V[this.o.pelaje] || V[S.porDefecto]);
      if (!V[this.o.pelaje]) {
        const m = S.vars;
        for (const k in m) { const c = v(m[k]); if (c) pal[k] = c; }
        if (S.kIgualO) pal.k = pal.o;
      }
      const ac = v('--rex-mascota-bufanda') || v('--rex-acento');
      if (ac) { pal.a = ac; pal.A = oscurecer(ac, 0.68); }
      Object.assign(pal, global.RexPremios?.colores(this.o.personaje, V[this.o.pelaje] || V[S.porDefecto])); // «Pinta tu mascota»
      this.pal = pal; this._cache.clear(); this._ultClave = null; this._pcache = {};
    }
    _frame(nombre, f, ojos, rubor = 0, mira = 0) {
      const clave = nombre + '|' + f + '|' + (ojos || '') + '|' + rubor + '|' + mira;
      let fr = this._cache.get(clave);
      if (!fr && this.S.hd) {
        const S = this.S, pinta = (cx) => VIVOS.dibujar(cx, S, nombre, f / S.poses[nombre].n, this.pal, { ojos, rubor, mira });
        let c, tope;
        if (this.o.estilo === 'hd') { c = document.createElement('canvas'); c.width = S.W * this.p; c.height = S.H * this.p; const cx = c.getContext('2d'); cx.scale(this.p, this.p); tope = pinta(cx); }
        else { c = VIVOS.pixelar(S.W, S.H, this.p / this._q(), pinta); tope = c.dato; }
        fr = { c, tope, minx: S.caja[0], miny: S.caja[1], maxx: S.caja[2], maxy: S.caja[3] };
        // tope de memoria (~12 MB): se tira el cuadro más viejo y se redibuja si vuelve a hacer falta
        if (this._cache.size >= Math.max(24, 12e6 / (c.width * c.height * 4))) this._cache.delete(this._cache.keys().next().value);
        this._cache.set(clave, fr);
      }
      if (!fr) {
        const W = this.S.W, H = this.S.H;
        const g = this.S.pose(nombre, f, ojos, { rubor });
        const c = document.createElement('canvas'); c.width = W; c.height = H;
        const cx = c.getContext('2d');
        // pintar con la paleta usando fillRect (soporta cualquier formato de color CSS)
        let minx = W, maxx = 0, miny = H, maxy = 0;
        for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
          const ch = g[y][x]; if (!ch) continue;
          cx.fillStyle = this.pal[ch] || '#f0f'; cx.fillRect(x, y, 1, 1);
          if (x < minx) minx = x; if (x > maxx) maxx = x; if (y < miny) miny = y; if (y > maxy) maxy = y;
        }
        fr = { c, minx, maxx, miny, maxy };
        this._cache.set(clave, fr);
      }
      return fr;
    }
    _imgParticula(nombre) {
      if (this._pcache[nombre]) return this._pcache[nombre];
      if (this.S.hd && this.o.estilo !== 'hd') return (this._pcache[nombre] = { url: VIVOS.pixelar(10, 10, this.p / this._q(), (cx) => VIVOS.particula(cx, nombre, this.pal)).toDataURL(), w: 10, h: 10 });
      if (this.S.hd) {
        const c = document.createElement('canvas'), k = this.p; c.width = c.height = 10 * k; const cx = c.getContext('2d'); cx.scale(k, k);
        if (VIVOS.particula(cx, nombre, this.pal)) return (this._pcache[nombre] = { url: c.toDataURL(), w: 10, h: 10 });
      }
      const g = particula(nombre), w = g[0].length, h = g.length;
      const c = document.createElement('canvas'); c.width = w; c.height = h; const cx = c.getContext('2d');
      for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) { const ch = g[y][x]; if (ch) { cx.fillStyle = this.pal[ch] || '#fff'; cx.fillRect(x, y, 1, 1); } }
      return (this._pcache[nombre] = { url: c.toDataURL(), w, h });
    }
    _particula(nombre, dx = 0, dy = 0, clase = '') {
      if (!this.o.visible || this._reducido && nombre !== 'exclamacion') return;
      const pi = this._imgParticula(nombre); const el = document.createElement('img');
      el.src = pi.url; el.className = 'rexm-p ' + clase; el.alt = '';
      el.style.width = (pi.w * this.u) + 'px'; el.style.height = (pi.h * this.u) + 'px';
      const cx = this.x + this.cw / 2 + dx * this.u, cy = this.y + (dy + this._cima()) * this.u;
      el.style.left = (cx - pi.w * this.u / 2) + 'px'; el.style.top = cy + 'px';
      el.style.setProperty('--dx', ((Math.random() * 16 - 8) | 0) + 'px');
      el.addEventListener('animationend', () => el.remove());
      this.capa.appendChild(el);
    }

    // ── Eventos ──
    _enlazar() {
      const t = this.toque;
      const abajo = (e) => {
        if (e.button > 0) return;
        e.preventDefault(); t.setPointerCapture && t.setPointerCapture(e.pointerId);
        this._presion = { x: e.clientX, y: e.clientY, ox: e.clientX - this.x, oy: e.clientY - this.y, t: performance.now() };
        this._interaccion();
      };
      const mover = (e) => {
        this.cursor = { x: e.clientX, y: e.clientY };
        const pr = this._presion;
        if (pr) {
          if (!this._arrastre && Math.hypot(e.clientX - pr.x, e.clientY - pr.y) > 5) this._empezarArrastre();
          if (this._arrastre) {
            const now = performance.now();
            this._pt.push({ x: e.clientX, y: e.clientY, t: now });
            while (this._pt.length > 2 && now - this._pt[0].t > 90) this._pt.shift();
            this.x = e.clientX - pr.ox; this.y = e.clientY - pr.oy;
          }
        } else if (e.pointerType === 'mouse') {
          this.caricia += Math.abs(e.movementX || 0) + Math.abs(e.movementY || 0);
        }
      };
      const arriba = (e) => {
        const pr = this._presion; this._presion = null;
        if (!pr) return;
        if (this._arrastre) this._soltar();
        else if (performance.now() - pr.t < 600 && !(this._esFantasma && this._pasarClic(e))) this._clic();
      };
      const sobre = () => { this._hover = true; };
      const fuera = () => { this._hover = false; };
      const glob = (e) => { this.cursor = { x: e.clientX, y: e.clientY }; };
      const vis = () => { document.hidden ? this._parar() : this._reanudar(); };
      const redim = () => { this._limitar(); this._render(true); };
      const salir = () => this._guardar();
      const tema = () => this._leerTema();
      t.addEventListener('pointerdown', abajo);
      t.addEventListener('pointermove', mover);
      t.addEventListener('pointerup', arriba);
      t.addEventListener('pointercancel', arriba);
      t.addEventListener('pointerenter', sobre);
      t.addEventListener('pointerleave', fuera);
      t.addEventListener('dblclick', (e) => e.preventDefault());
      global.addEventListener('pointermove', glob, { passive: true });
      document.addEventListener('visibilitychange', vis);
      global.addEventListener('resize', redim);
      global.addEventListener('pagehide', salir);
      document.addEventListener('rex-tema-cambiado', tema);
      this._desenlazar = () => {
        global.removeEventListener('pointermove', glob); document.removeEventListener('visibilitychange', vis);
        global.removeEventListener('resize', redim); global.removeEventListener('pagehide', salir);
        document.removeEventListener('rex-tema-cambiado', tema);
      };
    }
    _emitir(tipo, detalle) { try { this.dispatchEvent(new CustomEvent(tipo, { detail: detalle })); } catch (e) { } }
    _interaccion() { this.ultInteraccion = performance.now(); }

    _clic() {
      this._interaccion(); this._emitir('clic');
      if (this.estado === 'dormir') return this._despertar();
      if (['cayendo', 'agarrado', 'mareado'].includes(this.estado)) return;
      const now = performance.now();
      if (this.S.timida) {
        this.verguenza = Math.min(1.2, this.verguenza + 0.24);
        if (this.verguenza > 0.8) return this._ponerTimida();
      }
      this.clics = this.clics.filter((t) => now - t < 2200); this.clics.push(now);
      if (this.clics.length >= 6 && !this.S.clic) {
        if (this.S.timida) { this.clics = []; return this._ponerTimida(); }
        this.clics = []; this._set('enojado', 1.4);
        if (this.o.hablar) this.decir(azar(this.S.frases.enojo), 2000);
        this._particula('exclamacion', 6, -2);
        this._emitir('enojado'); return;
      }
      if (this.o.consejos && this.o.consejos.length && Math.random() < 0.15 && this.estado !== 'feliz') return this.darConsejo();
      if (this.S.clic) {
        const c = this.S.clic;
        this._set(c, c === 'zoom' ? 2.2 : c === 'shock' ? 1.3 : 1.8);
        if (c === 'flex') { this._particula('brillo', -12, 8); this._particula('brillo', 14, 8); }
        if (c === 'shock') { this._particula('sudor', 10, 2); this._particula('exclamacion', -8, -2); }
        if (this.o.hablar && (c !== 'zoom' || Math.random() < 0.4)) this.decir(azar(this.S.frases.clic), 1600);
        return;
      }
      this._set('feliz'); this.vy = -lim(420 * this.esc / 3, 260, 700); this._enAire = true; this.soporte = this.soporte;
      this._particula('corazon', 8, 0);
      if (this.o.hablar && Math.random() < 0.35) this.decir(azar(this.S.frases.clic), 1600);
    }
    _ponerTimida() {
      this.clics = []; this.verguenza = 1.2; this._set('timida', 2.4);
      if (this.o.hablar) this.decir(azar(this.S.frases.timida), 2200);
      this._particula('vapor', -9, 5); this._particula('vapor', 11, 5);
      this._emitir('timida');
    }
    _despertar() {
      this._set('sorpresa', 0.7); this._particula('exclamacion', 8, -2);
      if (this.o.hablar) this.decir(azar(this.S.frases.despertar), 2200);
      this._emitir('despertar');
    }
    _empezarArrastre() {
      this._arrastre = true; this._pt = []; this.soporte = null;
      this.capa.classList.add('rexm-arrastrando');
      const pr = this._presion;
      this.cuerpoEl.style.transformOrigin = pr.ox + 'px ' + pr.oy + 'px'; this._orig = [pr.ox, pr.oy];
      if (this.S.timida) this.verguenza = Math.min(1, this.verguenza + 0.3);
      this._set('agarrado'); this.ang = 0; this.angV = 0; this._pv = 0;
      if (this.o.hablar && Math.random() < 0.3) this.decir(azar(this.S.frases.agarrar), 1400);
      this._emitir('agarrar');
    }
    _soltar() {
      this._arrastre = false; this.capa.classList.remove('rexm-arrastrando'); this._ultHueco = this._tEstorbo = 0; // si cae sobre botones, se corre enseguida
      const p = this._pt; let vx = 0, vy = 0;
      if (p.length >= 2) { const a = p[0], b = p[p.length - 1]; const dt = Math.max(16, b.t - a.t) / 1000; vx = (b.x - a.x) / dt; vy = (b.y - a.y) / dt; }
      if (p.length && performance.now() - p[p.length - 1].t > 120) { vx = 0; vy = 0; }
      if (!this.o.fisica) vx = vy = 0; // sin física: se queda donde la sueltas y solo baja
      this.vx = lim(vx, -2600, 2600); this.vy = lim(vy, -2600, 2600);
      this._lanzado = Math.hypot(this.vx, this.vy) > 1300; this._recienSoltado = true;
      this._set('cayendo'); this._emitir('soltar', { vx: this.vx, vy: this.vy });
    }

    // ── Estados ──
    _set(e, dur) {
      if (e !== this.estado) { this.estado = e; this.tEstado = 0; }
      this.timer = dur != null ? dur : this.timer;
      if (e === 'aterrizar') { this.sx = 1.25; this.sy = 0.72; }
      if (e !== 'agarrado' && !this._arrastre && this._orig) { this._reanclar(); }
      this._despertarBucle();
    }
    _decidir() {
      const ocioso = (performance.now() - this.ultInteraccion) / 1000;
      if (ocioso > this.o.dormirTras && Math.random() < 0.6) return this._set('sentado', 3 + Math.random() * 3), this._aDormir = true;
      const r = Math.random();
      if (this._reducido) return this._set(r < 0.5 ? 'sentado' : 'quieto', 6 + Math.random() * 6);
      if (this.S.extras && Math.random() < 0.45) return this._set(azar(this.S.extras), 4 + Math.random() * 4);
      if (r < 0.52) {
        const [a, b] = this._rangoX();
        let dest = a + Math.random() * (b - a);
        for (let i = 0; i < 4 && this.o.apartarse && this._tapa(dest); i++) dest = a + Math.random() * (b - a);
        if (this.soporte && Math.random() < 0.18) dest = Math.random() < 0.5 ? a - 60 : b + 60; // a veces salta de la plataforma
        this.destino = dest; this.dir = dest > this.x ? 1 : -1;
        return this._set('caminar');
      }
      if (r < 0.75) return this._set('sentado', 4 + Math.random() * 6);
      if (r < 0.83) return this._set('estirarse', 1.6);
      return this._set('quieto', 2 + Math.random() * 3);
    }
    // ── No estorbar ──
    /** ¿Estando en x taparía un botón u otro control? */
    _tapa(x, pie = this._pieY()) {
      const t = this.toque, w = parseFloat(t.style.width) || this.cw * 0.6, h = parseFloat(t.style.height) || this.ch * 0.8;
      const izq = x + (this.cw - w) / 2, arr = pie - h;
      for (const fx of [0.15, 0.5, 0.85]) for (const fy of [0.15, 0.5, 0.9]) {
        const el = document.elementsFromPoint(izq + w * fx, arr + h * fy).find((e) => !this.capa.contains(e));
        if (el && el.closest(NO_TAPAR)) return true;
      }
      return false;
    }
    _fantasma(si) { if (this._esFantasma !== si) { this._esFantasma = si; this.capa.classList.toggle('rexm-fantasma', si); } }
    /** Cada segundo, si está encima de un control: camina al hueco más cercano; si en ese piso no hay, salta a otro. Siempre se puede agarrar. */
    _noEstorbar() {
      if (['agarrado', 'cayendo', 'feliz', 'aterrizar', 'mareado'].includes(this.estado)) return this._fantasma(false);
      if (!this._tapa(this.x)) return this._fantasma(false);
      this._fantasma(true);
      if (this.estado === 'caminar' || performance.now() - (this._ultHueco || -1e9) < 5000) return;
      this._ultHueco = performance.now();
      const [a, b] = this._rangoX(), paso = this.cw * 0.5;
      if (!this._reducido) for (let d = paso; d < Math.min(b - a, this.cw * 5); d += paso) for (const x of [this.x + d, this.x - d]) {
        if (x < a || x > b || this._tapa(x)) continue;
        this.destino = x; this.dir = x > this.x ? 1 : -1; this._aDormir = false; return this._set('caminar');
      }
      this._saltarAHueco();
    }
    /** Busca el sitio libre más cercano en el piso o sobre cualquier tarjeta y aparece ahí. */
    _saltarAHueco() {
      const alto = this.S.PIE * this.u, max = Math.max(0, global.innerWidth - this.cw), pisos = [[null, this._suelo(), 0, max]]; let mejor = null;
      if (this.o.plataformas) document.querySelectorAll(this.o.plataformas).forEach((el) => {
        const r = el.getBoundingClientRect(); if (r.width > this.cw && r.top > alto * 0.8 && r.top < this._suelo()) pisos.push([el, r.top, lim(r.left, 0, max), lim(r.right - this.cw, 0, max)]);
      });
      for (const [el, pie, a, b] of pisos) for (let x = a; x <= b; x += this.cw * 0.5) {
        const d = Math.hypot(x - this.x, pie - this._pieY()); if ((!mejor || d < mejor.d) && !this._tapa(x, pie)) mejor = { el, pie, x, d };
      }
      if (!mejor) return; // pantalla llena de botones: se queda transparente y el clic pasa al botón
      this.soporte = mejor.el; this.x = mejor.x; this.y = mejor.pie - alto; this.vx = this.vy = 0; this._aDormir = false;
      this._fantasma(false); this._set('aterrizar', 0.3); this._particula('estrella', 0, 4, 'rexm-est');
    }
    /** Clic sobre la mascota transparente: era para el botón de abajo. */
    _pasarClic(e) {
      const el = document.elementsFromPoint(e.clientX, e.clientY).find((q) => !this.capa.contains(q))?.closest(NO_TAPAR); if (!el) return false;
      el.focus?.({ preventScroll: true }); if (el.tagName === 'SELECT') { try { el.showPicker(); } catch (_) {} } else el.click(); return true;
    }
    _rangoX() {
      const ancho = global.innerWidth;
      if (this.soporte) { const r = this.soporte.getBoundingClientRect(); return [lim(r.left - this.cw / 2, 0, ancho - this.cw), lim(r.right - this.cw / 2, 0, ancho - this.cw)]; }
      return [0, Math.max(0, ancho - this.cw)];
    }
    _suelo() { return global.innerHeight - this.o.margenInferior; }
    _pieY() { return this.y + (this.S || this._Sant || PERSONAJES.gato).PIE * this.u; }
    _limitar() {
      this.x = lim(this.x, 0, Math.max(0, global.innerWidth - this.cw));
      if (!this._arrastre && this._pieY() > this._suelo()) this.y = this._suelo() - this.S.PIE * this.u;
    }
    _entrada() {
      const ancho = global.innerWidth;
      this.x = (typeof this._xGuardada === 'number') ? lim(this._xGuardada, 0, ancho - this.cw) : ancho * (0.3 + Math.random() * 0.3);
      this.y = -this.ch; this.vx = 0; this.vy = 0; this._lanzado = false;
      this.estado = 'cayendo';
    }

    _comprobarSoporte() {
      if (!this.soporte) return;
      const el = this.soporte;
      if (!el.isConnected) { this.soporte = null; return this._caer(); }
      const r = el.getBoundingClientRect(); const cx = this.x + this.cw / 2;
      const visible = r.width > 0 && r.top > 0 && r.top < this._suelo();
      if (!visible || cx < r.left - 4 || cx > r.right + 4) { this.soporte = null; return this._caer(); }
      this.y = r.top - this.S.PIE * this.u;
    }
    _caer() { if (!['agarrado', 'cayendo', 'feliz'].includes(this.estado)) { this.vx = this.estado === 'caminar' ? this.dir * 120 : 0; this.vy = 0; this._lanzado = false; this._set('cayendo'); } }

    _fisica(dt, rebotar) {
      const G = 2300;
      const pie0 = this._pieY();
      this.vy += G * dt; this.x += this.vx * dt; this.y += this.vy * dt;
      const maxX = Math.max(0, global.innerWidth - this.cw);
      if (this.x < 0) { this.x = 0; this.vx = Math.abs(this.vx) * 0.55; this.dir = 1; }
      if (this.x > maxX) { this.x = maxX; this.vx = -Math.abs(this.vx) * 0.55; this.dir = -1; }
      if (this.y < -this.ch * 0.4) { this.y = -this.ch * 0.4; this.vy = Math.abs(this.vy) * 0.4; }
      if (this.vy <= 0) return false;
      const pie1 = this._pieY(), cx = this.x + this.cw / 2;
      const tol = this._recienSoltado ? this.S.PIE * this.u * 0.8 : 2; this._recienSoltado = false;
      // plataformas
      if (this.o.plataformas) {
        const els = document.querySelectorAll(this.o.plataformas);
        for (const el of els) {
          if (this.capa.contains(el)) continue;
          const r = el.getBoundingClientRect();
          if (r.width && cx >= r.left && cx <= r.right && pie0 <= r.top + tol && pie1 >= r.top && r.top > 0) {
            this.y = r.top - this.S.PIE * this.u; this.soporte = el; return true;
          }
        }
      }
      if (pie1 >= this._suelo()) { this.y = this._suelo() - this.S.PIE * this.u; this.soporte = null; return true; }
      return false;
    }

    _tick(dt) {
      this.t += dt; this.tEstado += dt;
      const e = this.estado;
      // caricias (pasar el ratón por encima)
      this.caricia *= Math.pow(0.08, dt);
      if (this._hover && this.caricia > 260 && ['quieto', 'sentado', 'ronronear', 'caminar', 'estirarse', 'dormir'].includes(e)) {
        this._interaccion();
        if (e !== 'dormir' && e !== 'ronronear') { this._set('ronronear', 1.5); this._emitir('caricia'); if (this.o.hablar && Math.random() < 0.5) this.decir(azar(this.S.frases.caricia), 1800); }
        if (e === 'ronronear') this.timer = 1.5;
        if (!this._tCorazon || this.t - this._tCorazon > 0.55) { this._tCorazon = this.t; this._particula('corazon', 4 + Math.random() * 10, 0); }
      }
      // vergüenza (solo personajes tímidos): sube al tocarla/acariciarla, baja sola
      if (this.S.timida) {
        if (this._hover && this.caricia > 260) this.verguenza += dt * 0.35;
        else if (this.cursor && this.estado !== 'dormir' && Math.hypot(this.cursor.x - (this.x + this.cw / 2), this.cursor.y - (this.y + this.ch / 2)) < 70) this.verguenza = Math.max(this.verguenza, Math.min(0.45, this.verguenza + dt * 0.3));
        else this.verguenza = Math.max(0, this.verguenza - dt * (this.estado === 'timida' ? 0.12 : 0.07));
        if (this.verguenza > 1 && this.estado === 'ronronear') this._ponerTimida();
        if (this.estado === 'timida' && (!this._tV || this.t - this._tV > 0.7)) { this._tV = this.t; this._particula('vapor', (Math.random() < 0.5 ? -10 : 10) + Math.random() * 3, 5); }
      }
      // notas musicales de los audífonos
      if (this.o.personaje === 'chibi' && this.estado === 'quieto' && (!this._tN || this.t - this._tN > 2.2)) { this._tN = this.t; this._particula('nota', 12, 4); }
      if (this.S.aura && this.S.aura.includes(this.estado) && (!this._tA || this.t - this._tA > 0.45)) { this._tA = this.t; this._particula(Math.random() < 0.7 ? 'aura' : 'brillo', -16 + Math.random() * 32, 4 + Math.random() * 20); }
      if (this.S.extras && this.estado === 'pesas' && (!this._tS || this.t - this._tS > 1.6)) { this._tS = this.t; this._particula('sudor', 6, 2); }
      // parpadeo
      this.parpadeo -= dt;
      if (this.parpadeo < -0.13) this.parpadeo = 2 + Math.random() * 4;

      if (e !== 'agarrado' && e !== 'cayendo' && e !== 'feliz') this._comprobarSoporte();

      if (SUELTAS.has(this.estado) || (this.S.hd && (this.estado === this.S.clic || (this.S.extras || []).includes(this.estado)))) {
        this.timer -= dt; if (this.timer <= 0) this._set('quieto', 1.5 + Math.random() * 2);
      } else switch (this.estado) {
        case 'quieto': case 'sentado': case 'estirarse': {
          this.timer -= dt;
          if (this.cursor && this.estado !== 'estirarse') {
            const d = this.cursor.x - (this.x + this.cw / 2);
            if (Math.abs(d) < 260 && Math.abs(d) > 20 && Math.abs(this.cursor.y - this.y) < 300) this.dir = d > 0 ? 1 : -1;
          }
          if (this.timer <= 0) {
            if (this._aDormir && this.estado === 'sentado') { this._aDormir = false; this._set('dormir'); this._emitir('dormir'); }
            else this._decidir();
          }
          break;
        }
        case 'caminar': {
          const vel = 34 * this.u;
          this.x += this.dir * vel * dt;
          const [a, b] = this.soporte ? [-1e9, 1e9] : this._rangoX();
          if ((this.dir > 0 && this.x >= this.destino) || (this.dir < 0 && this.x <= this.destino) || this.x <= a || this.x >= b) {
            this.x = lim(this.x, 0, Math.max(0, global.innerWidth - this.cw));
            this._set('quieto', 1 + Math.random() * 2.5);
          }
          break;
        }
        case 'dormir': {
          if (!this._tZ || this.t - this._tZ > 1.7) { this._tZ = this.t; this._particula('zeta', 10, 4, 'rexm-z'); }
          break;
        }
        case 'ronronear': case 'enojado': case 'sorpresa': case 'consejo': case 'timida':
        case 'flex': case 'shock': case 'zoom': case 'aura': case 'pesas': case 'lagartijas': {
          this.timer -= dt; if (this.timer <= 0) this._set('quieto', 1.5 + Math.random() * 2);
          break;
        }
        case 'mareado': {
          this.timer -= dt;
          if (!this._tE || this.t - this._tE > 0.35) { this._tE = this.t; this._particula('estrella', -6 + Math.random() * 20, 1, 'rexm-est'); }
          if (this.timer <= 0) this._set('quieto', 1.5);
          break;
        }
        case 'feliz': {
          this.vx = 0;
          if (this._fisica(dt)) this._set('aterrizar', 0.18);
          break;
        }
        case 'agarrado': {
          // velocidad del puntero suavizada → balanceo tipo péndulo
          const p = this._pt; let v = 0;
          if (p.length >= 2) { const a = p[0], b = p[p.length - 1]; v = (b.x - a.x) / Math.max(0.016, (b.t - a.t) / 1000); if (performance.now() - b.t > 100) v = 0; }
          this._pv += (v - this._pv) * Math.min(1, dt * 12);
          const objetivo = lim(-this._pv * 0.03, -60, 60);
          this.angV += ((objetivo - this.ang) * 70 - this.angV * 6.5) * dt;
          this.ang += this.angV * dt;
          if (Math.abs(this._pv) > 30) this.dir = this._pv > 0 ? 1 : -1;
          break;
        }
        case 'cayendo': {
          if (this._fisica(dt)) {
            const fuerte = this._lanzado || this.vy > 2600; this._lanzado = false;
            this.vx = 0; this.vy = 0;
            if (fuerte) { this._set('mareado', 2.2); this.sx = 1.3; this.sy = 0.68; if (this.o.hablar) this.decir(azar(this.S.frases.mareo), 1800); this._emitir('mareado'); }
            else this._set('aterrizar', 0.2);
          }
          break;
        }
        case 'aterrizar': {
          this.timer -= dt; if (this.timer <= 0) this._set('quieto', 0.8 + Math.random() * 1.5);
          break;
        }
      }
      // muelles: rotación vuelve a 0, aplastamiento vuelve a 1
      if (this.estado !== 'agarrado') {
        this.angV += (-this.ang * 90 - this.angV * 9) * dt; this.ang += this.angV * dt;
        if (Math.abs(this.ang) < 0.05 && Math.abs(this.angV) < 0.05) { this.ang = 0; this.angV = 0; }
      }
      const k = Math.min(1, dt * 14); this.sx += (1 - this.sx) * k; this.sy += (1 - this.sy) * k;
      if (this.estado === 'zoom') { const z = 1 + Math.min(0.75, this.tEstado * 0.7) - Math.max(0, this.tEstado - 1.8) * 2; this.sx = this.sy = Math.max(1, z); }
      const borroso = this.estado === 'zoom' && this.tEstado > 0.4 ? 'blur(0.7px) saturate(1.3)' : '';
      if (this._filtro !== borroso) { this._filtro = borroso; this.canvas.style.filter = borroso; }
      if (this.estado === 'feliz' || this.estado === 'cayendo') { const st = lim(Math.abs(this.vy) / 2500, 0, 0.12); this.sy = Math.max(this.sy, 1 + st); this.sx = Math.min(this.sx, 1 - st * 0.6); }
      this._limitar();
      if (this.o.apartarse && this.t - (this._tEstorbo || 0) > 1) { this._tEstorbo = this.t; this._noEstorbar(); }
      this._movCad = this._simCadenas(dt);
      // consejos periódicos cuando está tranquila
      if (this.o.cadaConsejo > 0 && ['quieto', 'sentado'].includes(this.estado) && !this._aDormir &&
        performance.now() - this._ultConsejo > this.o.cadaConsejo * 1000) this.darConsejo();
    }

    // ── Física de cadenas (coleta) ──
    _origen() { return this._orig || [this.cw * 0.5, this.ch * 0.92]; }
    _reanclar() {
      // al soltar, mueve el origen de giro al centro de los pies sin que el dibujo salte
      const [ox, oy] = this._orig, nx = this.cw * 0.5, ny = this.ch * 0.92;
      const a = this.ang * Math.PI / 180, c = Math.cos(a), s = Math.sin(a);
      const dx = (nx - ox) * this.sx, dy = (ny - oy) * this.sy;
      this.x += ox + dx * c - dy * s - nx; this.y += oy + dx * s + dy * c - ny;
      this._orig = null; this.cuerpoEl.style.transformOrigin = '50% 92%';
    }
    _localAMundo(lx, ly) {
      if (this.dir < 0) lx = this.cw - lx;
      const [ox, oy] = this._origen(), a = this.ang * Math.PI / 180, c = Math.cos(a), s = Math.sin(a);
      const dx = (lx - ox) * this.sx, dy = (ly - oy) * this.sy;
      return [this.x + ox + dx * c - dy * s, this.y + oy + dx * s + dy * c];
    }
    _mundoALocal(wx, wy) {
      const [ox, oy] = this._origen(), a = -this.ang * Math.PI / 180, c = Math.cos(a), s = Math.sin(a);
      const dx = wx - this.x - ox, dy = wy - this.y - oy;
      let lx = (dx * c - dy * s) / this.sx + ox; const ly = (dx * s + dy * c) / this.sy + oy;
      if (this.dir < 0) lx = this.cw - lx;
      return [lx / this.u, ly / this.u];
    }
    _simCadenas(dt) {
      if (!this.cad.length) return 0;
      const h = 1 / 60; this._acum = Math.min((this._acum || 0) + dt, 0.25); let pasos = 0, mov = 0;
      const [nom, fr] = this._poseActual();
      while (this._acum >= h && pasos < 8) { this._acum -= h; pasos++; for (const k of this.cad) mov = Math.max(mov, this._pasoCadena(k, h, nom, fr)); }
      return pasos ? mov : this._movCad;
    }
    _pasoCadena(k, h, nom, fr) {
      const n = k.c.n, L = k.c.largo * this.u, [ax0, ay0] = k.c.ancla(nom, fr);
      const [ax, ay] = this._localAMundo((ax0 + 1) * this.u, (ay0 + 0.5) * this.u);
      const rx = k.c.reposo[0] * this.dir, ry = k.c.reposo[1], rl = Math.hypot(rx, ry);
      if (!k.pts) { k.pts = []; for (let i = 0; i <= n; i++) { const x = ax + rx / rl * L * i, y = ay + ry / rl * L * i; k.pts.push({ x, y, px: x, py: y }); } }
      const p = k.pts; p[0].x = p[0].px = ax; p[0].y = p[0].py = ay;
      const G = 1500 * this.u / 3 * (k.c.gravedad != null ? k.c.gravedad : 1), rigidez = k.c.rigidez || 0.035, am = k.c.amort || 0.92; let mov = 0;
      const ar = this.ang * Math.PI / 180, ca = Math.cos(ar), sa = Math.sin(ar);
      const fx = (rx * ca - ry * sa) / rl, fy = (rx * sa + ry * ca) / rl; // forma de reposo (gira con el cuerpo)
      for (let i = 1; i <= n; i++) {
        const q = p[i], vx = (q.x - q.px) * am, vy = (q.y - q.py) * am;
        q.px = q.x; q.py = q.y;
        q.x += vx + (ax + fx * L * i - q.x) * rigidez;
        q.y += vy + G * h * h + (ay + fy * L * i - q.y) * rigidez;
        mov = Math.max(mov, Math.abs(vx) + Math.abs(vy));
      }
      for (let it = 0; it < 5; it++) for (let i = 1; i <= n; i++) {
        const a = p[i - 1], b = p[i]; const dx = b.x - a.x, dy = b.y - a.y, d = Math.hypot(dx, dy) || 0.001, df = (d - L) / d;
        if (i === 1) { b.x -= dx * df; b.y -= dy * df; } else { a.x += dx * df * 0.5; a.y += dy * df * 0.5; b.x -= dx * df * 0.5; b.y -= dy * df * 0.5; }
      }
      return mov / this.u;
    }
    _dibujarCadenas(c) {
      const det = this.S.hd && this.o.estilo !== 'hd', P = det ? this._q() : this.p, z = this.p / P; // z = pixeles de dibujo por unidad
      for (const k of this.cad) {
        if (!k.pts) continue;
        const loc = k.pts.map((q) => this._mundoALocal(q.x, q.y));
        if (this.S.hd && !det) {
          c.lineCap = 'round';
          for (const pase of [0, 1, 2]) for (let i = 0; i < loc.length - 1; i++) {
            const g = k.c.grosor[i] || 2; c.lineWidth = (pase === 0 ? g + 1.5 : pase === 1 ? g : g * 0.3) * P;
            c.strokeStyle = pase === 0 ? this.pal.o : pase === 1 ? this.pal.h : this.pal.H;
            c.beginPath(); c.moveTo(loc[i][0] * P, loc[i][1] * P); c.lineTo(loc[i + 1][0] * P, loc[i + 1][1] * P); c.stroke();
          }
          continue;
        }
        for (const pase of [0, 1]) for (let i = 0; i < loc.length - 1; i++) {
          const [x0, y0] = loc[i].map((v) => v * z), [x1, y1] = loc[i + 1].map((v) => v * z), pasos = Math.max(1, Math.ceil(Math.hypot(x1 - x0, y1 - y0) * 2));
          const gr = det ? Math.round((k.c.grosor[i] || 2) * z) : k.c.grosor[i] || 2, r = pase ? gr : gr + 2;
          c.fillStyle = pase ? ((i >= loc.length - 3 || i % 3 === 2) ? this.pal.H : this.pal.h) : this.pal.o;
          for (let st = 0; st <= pasos; st++) {
            const x = x0 + (x1 - x0) * st / pasos, y = y0 + (y1 - y0) * st / pasos;
            c.fillRect(Math.round(x - r / 2) * P, Math.round(y - r / 2) * P, r * P, r * P);
          }
        }
      }
    }

    _poseActual() {
      const e = this.estado, f = (n, fps) => Math.floor(this.tEstado * fps) % n;
      const PS = this.S.poses;
      const P = (nom) => { if (!PS[nom]) nom = this.S.alias[nom] || 'quieto'; return [nom, f(PS[nom].n, PS[nom].fps)]; };
      switch (e) {
        case 'agarrado': return P('colgando');
        case 'cayendo': return this.vy < -200 ? ['feliz', 0] : P('cayendo');
        case 'aterrizar': return [this.S.hd ? 'sentado' : 'quieto', 0];
        default: return P(e);
      }
    }

    _render(forzar) {
      const [nom, fr] = this._poseActual();
      const pestañeo = this.parpadeo < 0 && ['quieto', 'caminar', 'sentado'].includes(nom) ? 'parpadeo' : '';
      const rub = this.S.timida ? (this.verguenza > 0.7 ? 2 : this.verguenza > 0.3 ? 1 : 0) : 0;
      const cu = this.cursor, dy = this.S.hd && cu && ['quieto', 'sentado'].includes(nom) && Math.abs(cu.x - this.x - this.cw / 2) < 320 ? cu.y - this.y - this.ch * 0.45 : 0;
      const mira = dy < -70 ? -1 : dy > 70 ? 1 : 0; // sigue el cursor con los ojos
      const clave = nom + fr + pestañeo + this.p + '|' + rub + mira;
      const F = this._frame(nom, fr, pestañeo, rub, mira);
      this._tope = this.S.hd ? F.tope : undefined;
      const cadMueve = this.cad.length && (this._movCad > 0.05 || this._cadSucia);
      if (forzar || clave !== this._ultClave || cadMueve) {
        this._cadSucia = false;
        const c = this.ctx; c.imageSmoothingEnabled = false; c.clearRect(0, 0, this.canvas.width, this.canvas.height);
        this._dibujarCadenas(c);
        if (this.S.hd && this.o.estilo !== 'hd') c.drawImage(F.c, 0, 0, F.c.width * this._q(), F.c.height * this._q()); else c.drawImage(F.c, 0, 0, this.canvas.width, this.canvas.height);
      }
      if (forzar || clave !== this._ultClave) {
        this._ultClave = clave;
        // zona táctil ajustada al dibujo (espejada si mira a la izquierda)
        const u = this.u, minx = this.dir > 0 ? F.minx : this.S.W - 1 - F.maxx;
        Object.assign(this.toque.style, { left: (minx * u) + 'px', top: (F.miny * u) + 'px', width: ((F.maxx - F.minx + 1) * u) + 'px', height: ((F.maxy - F.miny + 1) * u) + 'px' });
      }
      const flip = this.dir < 0 ? -1 : 1;
      this.gato.style.transform = `translate3d(${this.x.toFixed(1)}px,${this.y.toFixed(1)}px,0)`;
      this.canvas.style.transform = flip < 0 ? 'scaleX(-1)' : '';
      this.cuerpoEl.style.transform = `rotate(${this.ang.toFixed(2)}deg) scale(${this.sx.toFixed(3)},${this.sy.toFixed(3)})`;
      if (this._dirToque !== this.dir) { this._dirToque = this.dir; this._ultClave = null; }
      // sombra
      const suelo = this.soporte ? this.soporte.getBoundingClientRect().top : this._suelo();
      const alt = Math.max(0, suelo - this._pieY());
      const a = lim(1 - alt / 300, 0.15, 1), w = this.cw * 0.62 * (0.5 + 0.5 * a);
      Object.assign(this.sombra.style, { width: w + 'px', left: (this.x + this.cw / 2 - w / 2) + 'px', top: (suelo - 4) + 'px', opacity: a });
      if (this.burbuja.classList.contains('rexm-ver')) this._posBurbuja();
    }
    /** Dónde va un gorro: { x, y } de 0 a 1 en el lienzo y ang en radianes; null = cabeza escondida; undefined = dibujo clásico (hay que medirlo). */
    corona() { const t = this._tope; return t ? { x: t.x / this.S.W, y: t.y / this.S.H, ang: t.ang } : t; }
    /** Filas vacías encima de la cabeza (las HD dejan aire para saltar). */
    _cima() { return this.S.hd ? this.S.caja[1] - 3 : 0; }
    /** El globo sale encima; si ahí taparía un botón, se corre al lado que esté libre. */
    _ladoBurbuja() {
      const b = this.burbuja, an = b.offsetWidth, al = b.offsetHeight, tapa = () => {
        const x = parseFloat(b.style.left) - an / 2, y = parseFloat(b.style.top) - al;
        for (const fx of [0.05, 0.35, 0.65, 0.95]) for (const fy of [0.1, 0.5, 0.95]) {
          const el = document.elementsFromPoint(x + an * fx, y + al * fy).find((e) => !this.capa.contains(e));
          if (el && el.closest(NO_TAPAR)) return true;
        }
        return false;
      };
      const lado = an / 2 + this.cw * 0.35;
      for (const dx of [0, lado, -lado, lado * 1.6, -lado * 1.6]) { this._dxB = dx; this._posBurbuja(); if (!tapa()) return; }
      this._dxB = 0; this._posBurbuja();
    }
    _posBurbuja() {
      const cx = this.x + this.cw / 2, bx = lim(cx + (this._dxB || 0), 120, global.innerWidth - 120), m = this.burbuja.offsetWidth / 2 - 14;
      this.burbuja.style.setProperty('--rexm-pico', lim(cx - bx, -m, m) + 'px');
      const by = Math.max(this.y + (2 + this._cima()) * this.u, 60);
      this.burbuja.style.left = bx + 'px'; this.burbuja.style.top = by + 'px';
    }

    // ── Bucle (rAF cuando se mueve, ~8 fps cuando está tranquilo, nada si está oculto) ──
    _bucle() {
      this._raf = 0; this._to = 0;
      if (!this.activo) return;
      const now = performance.now();
      const rapido = RAPIDOS.has(this.estado) || Math.abs(this.ang) > 0.05 || Math.abs(this.sx - 1) > 0.01 || this._movCad > 0.3;
      const dt = Math.min((now - this._ult) / 1000, rapido ? 0.05 : 0.25); this._ult = now;
      this._tick(dt); this._render(false); this._programar();
    }
    _programar() {
      if (this._raf || this._to || !this.activo) return;
      const rapido = RAPIDOS.has(this.estado) || Math.abs(this.ang) > 0.05 || Math.abs(this.sx - 1) > 0.01 || this._hover || this._movCad > 0.3;
      if (rapido) this._raf = requestAnimationFrame(this._bucle);
      else { const a = this.S.hd && this.S.poses[this._poseActual()[0]]; this._to = setTimeout(this._bucle, a && a.fps > 9 ? 1000 / a.fps : 120); }
    }
    _despertarBucle() {
      if (!this.activo) return;
      if (this._to && RAPIDOS.has(this.estado)) { clearTimeout(this._to); this._to = 0; this._programar(); }
    }
    _reanudar() {
      if (this.activo || !this.o.visible || this._pausaManual || document.hidden) return;
      this.activo = true; this._ult = performance.now(); this._render(true); this._programar();
    }
    _parar() {
      this.activo = false; cancelAnimationFrame(this._raf); clearTimeout(this._to); this._raf = 0; this._to = 0;
    }
  }

  RexMascota.PERSONAJES = Object.keys(Object.assign({}, PERSONAJES, HD));
  RexMascota.HD = HD;
  RexMascota.PELAJES = Object.keys(PELAJES).concat('tema');
  RexMascota.variantes = (personaje = 'gato') => Object.keys(ficha(personaje).variantes).concat('tema');
  /** Paleta HD de una mascota para dibujarla fuera de la ventana (casita): base = colores de fábrica que se pueden cambiar. */
  RexMascota.paleta = (id) => {
    const S = ficha(id, 'hd'), base = S.variantes[S.porDefecto], cs = getComputedStyle(document.documentElement);
    const ac = cs.getPropertyValue('--rex-mascota-bufanda').trim() || cs.getPropertyValue('--rex-acento').trim(), pal = Object.assign({}, S.fijos, base);
    if (ac) { pal.a = ac; pal.A = oscurecer(ac, 0.68); }
    return { base, variantes: S.variantes, pal: Object.assign(pal, global.RexPremios?.colores(id, base)) };
  };
  /** Muestra quieta de una mascota en 2D ('hd'), pixel art ('pixelhd') o pixel clásico ('pixel', solo las 6 primeras). */
  RexMascota.muestra = (id, estilo, lado) => {
    const S = ficha(id, estilo), base = S.variantes[S.porDefecto], pal = S.hd ? RexMascota.paleta(id).pal : Object.assign({}, S.fijos, base, global.RexPremios?.colores(id, base)), c0 = document.createElement('canvas'); let c = c0;
    if (S.hd && estilo === 'hd') { const e = lado * Math.min(2, global.devicePixelRatio || 1) / Math.max(S.W, S.H); c.width = S.W * e; c.height = S.H * e; const x = c.getContext('2d'); x.scale(e, e); VIVOS.dibujar(x, S, 'quieto', .1, pal); }
    else if (S.hd) c = VIVOS.pixelar(S.W, S.H, 1, (x) => VIVOS.dibujar(x, S, 'quieto', .1, pal));
    else {
      if (S.kIgualO) pal.k = pal.o; const g = S.pose('quieto', 0, undefined, { rubor: 0 }), x = c.getContext('2d'); c.width = S.W; c.height = S.H;
      for (let y = 0; y < S.H; y++) for (let i = 0; i < S.W; i++) if (g[y][i]) { x.fillStyle = pal[g[y][i]] || '#f0f'; x.fillRect(i, y, 1, 1); }
    }
    const e = lado / Math.max(c.width, c.height); c.style.cssText = `display:block;width:${c.width * e}px;height:${c.height * e}px` + (S.hd && estilo === 'hd' ? '' : ';image-rendering:pixelated'); return c;
  };
  /** Rellena los huecos <i data-rx-muestra="estilo"> con el dibujo de esa mascota. */
  RexMascota.muestras = (raiz, id) => raiz.querySelectorAll('[data-rx-muestra]').forEach((i) => { try { i.replaceChildren(RexMascota.muestra(id, i.dataset.rxMuestra, +i.dataset.lado || 44)); } catch (e) { console.warn('muestra', e); } });
  RexMascota._sprites = { pose, poseChad, posePanico, poseSandio, poseChibi, poseChica, particula, PERSONAJES, PELAJES, FIJOS };

  if (typeof module !== 'undefined' && module.exports) module.exports = RexMascota;
  else global.RexMascota = RexMascota;
})(typeof window !== 'undefined' ? window : globalThis);
