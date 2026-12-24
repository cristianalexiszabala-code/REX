/*!
 * REX · Mascotas en alta definición
 * Dibujos vectoriales originales hechos por código (sin imágenes ni fotos). Se cargan junto a rex-mascota.js.
 * Cada mascota = una ficha. La postura (brazos, piernas, cara) sale de postura() y es común a todas;
 * cada ficha solo dibuja su cuerpo y su cabeza, así todas tienen todas las animaciones.
 */
(function (global) {
  'use strict';
  const W = 48, H = 52, PIE = 50, CX = 24, AIRE = 7, TAU = Math.PI * 2, LW = 0.75;
  const { sin, cos, abs, max, min, PI } = Math;
  // AIRE = filas libres arriba para saltar sin cortarse; los dibujos no las cuentan
  let c, pal; // lienzo y paleta del cuadro que se está dibujando

  // ───────────── 1. PINCELES ─────────────
  const ruta = (fn) => { const p = new Path2D(); fn(p); return p; };
  const el = (x, y, rx, ry = rx, rot = 0) => ruta((p) => p.ellipse(x, y, rx, ry, rot, 0, TAU));
  const rr = (x, y, w, h, r) => ruta((p) => { r = min(r, w / 2, h / 2); p.moveTo(x + r, y); p.arcTo(x + w, y, x + w, y + h, r); p.arcTo(x + w, y + h, x, y + h, r); p.arcTo(x, y + h, x, y, r); p.arcTo(x, y, x + w, y, r); p.closePath(); });
  const poli = (...q) => ruta((p) => { q.forEach((a, i) => (i ? p.lineTo(a[0], a[1]) : p.moveTo(a[0], a[1]))); p.closePath(); });
  const blob = (...q) => ruta((p) => { // curva cerrada y suave guiada por los puntos
    const n = q.length, m = (a, b) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], i0 = m(q[n - 1], q[0]);
    p.moveTo(i0[0], i0[1]);
    for (let i = 0; i < n; i++) { const f = m(q[i], q[(i + 1) % n]); p.quadraticCurveTo(q[i][0], q[i][1], f[0], f[1]); }
    p.closePath();
  });
  // relleno con borde, sombra suave abajo a la derecha y brillo arriba a la izquierda
  function pinta(ps, color, o = {}) {
    ps = [].concat(ps);
    if (o.borde !== 0) { c.strokeStyle = o.bc || pal.o; c.lineWidth = LW * 2; c.lineJoin = 'round'; ps.forEach((p) => c.stroke(p)); }
    c.fillStyle = color; ps.forEach((p) => c.fill(p));
    const luna = (p, d, tono) => { c.save(); c.clip(p); const q = new Path2D(); q.rect(-90, -90, 180, 180); q.addPath(p, new DOMMatrix([1, 0, 0, 1, d, d])); c.fillStyle = tono; c.fill(q, 'evenodd'); c.restore(); };
    const s = o.s == null ? 1.3 : o.s, b = o.b == null ? 0.6 : o.b;
    if (s) ps.forEach((p) => luna(p, -s, 'rgba(45,10,70,.2)'));
    if (b) ps.forEach((p) => luna(p, b, 'rgba(255,255,255,.3)'));
  }
  const dentro = (p, fn) => { c.save(); c.clip(p); fn(); c.restore(); };
  function trazo(q, color, w = 0.8, curva = true) {
    c.strokeStyle = color; c.lineWidth = w; c.lineCap = 'round'; c.lineJoin = 'round'; c.beginPath();
    c.moveTo(q[0][0], q[0][1]);
    if (curva && q.length === 3) c.quadraticCurveTo(q[1][0], q[1][1], q[2][0], q[2][1]);
    else for (let i = 1; i < q.length; i++) c.lineTo(q[i][0], q[i][1]);
    c.stroke();
  }
  function tubo(q, w, color, curva = true) {
    trazo(q, pal.o, w + LW * 2, curva); trazo(q, color, w, curva);
    c.save(); c.translate(-w * 0.17, -w * 0.12); trazo(q, 'rgba(255,255,255,.2)', w * 0.3, curva); c.restore();
  }
  const lunar = (x, y, r, color, ry) => { c.fillStyle = color; c.fill(el(x, y, r, ry || r)); };
  const con = (x, y, rot, fn, sx = 1, sy = 1) => { c.save(); c.translate(x, y); c.rotate(rot); c.scale(sx, sy); fn(); c.restore(); };
  const texto = (t, x, y, tam, color) => { c.font = `900 ${tam}px system-ui,"Segoe UI",sans-serif`; c.textAlign = 'center'; c.lineJoin = 'round'; c.lineWidth = tam < 6 ? 1.2 : 1.6; c.strokeStyle = pal.o; c.strokeText(t, x, y); c.fillStyle = color; c.fillText(t, x, y); };

  // apunta dónde va un gorro (coronilla e inclinación), lo lea quien lo lea con corona()
  let base = 1, alto = null;
  const tope = (x, y) => { const m = c.getTransform(); alto = { x: (m.a * x + m.c * y + m.e) / base, y: (m.b * x + m.d * y + m.f) / base, ang: Math.atan2(m.b, m.a) }; };

  // ───────────── 2. CARA ─────────────
  function ojos(P, x, y, o = {}) {
    const r = o.r || 2, ry = o.ry || r * 1.25, tinta = o.tinta || pal.o, tipo = P.ojos;
    for (const l of [-1, 1]) con((o.cx || 0) + l * x, y, 0, () => {
      const arco = (k) => trazo([[-r, k * 0.4], [0, -k], [r, k * 0.4]], tinta, 1);
      if (tipo === 'parpadeo') return trazo([[-r, 0], [r, 0]], tinta, 1);
      if (tipo === 'felices') return arco(r * 1.3);
      if (tipo === 'dormidos') return arco(-r * 0.9);
      if (tipo === 'apretados') return trazo([[-l * r, -r], [l * r * 0.8, 0], [-l * r, r]].map((a) => [-a[0], a[1]]), tinta, 1, false);
      if (tipo === 'mareados') { c.strokeStyle = tinta; c.lineWidth = 0.7; c.beginPath(); for (let a = 0; a < 15; a += 0.4) { const k = a / 15 * r * 1.35, g = a + P.t * TAU * l; c.lineTo(cos(g) * k, sin(g) * k); } return c.stroke(); }
      const susto = tipo === 'sorpresa', mx = 0.35 + (P.mx || 0), my = (P.mv || 0) * 0.55;
      if (susto || o.blanco) {
        const g = susto ? 1.25 : 1; pinta(el(0, 0, r * g, ry * g), '#fff', { s: 0.5, b: 0, bc: tinta });
        dentro(el(0, 0, r * g, ry * g), () => {
          const k = susto ? 0.42 : 0.72;
          lunar(mx, my + 0.2, r * k, o.iris || tinta, ry * k); if (o.iris) lunar(mx, my + 0.1, r * k * 0.5, tinta, ry * k * 0.6);
          if (o.iris && !susto) lunar(mx, my + ry * 0.5, r * 0.4, 'rgba(255,255,255,.4)', ry * 0.18);
          lunar(mx - r * 0.3, my - ry * 0.28, r * 0.26, '#fff'); if (!susto) lunar(mx + r * 0.35, my + ry * 0.25, r * 0.13, '#fff');
        });
        if (o.pestana && !susto) { trazo([[-r - 0.2, -ry * 0.55], [0, -ry * 1.3], [r + 0.2, -ry * 0.55]], tinta, 1.1); trazo([[l * r, -ry * 0.6], [l * (r + 1), -ry * 1.05]], tinta, 0.7); }
      } else {
        lunar(mx * 0.5, my, r, tinta, ry); if (o.iris) lunar(mx * 0.5, my + ry * 0.35, r * 0.72, o.iris, ry * 0.5);
        lunar(mx * 0.5 - r * 0.3, my - ry * 0.4, r * 0.36, '#fff'); lunar(mx * 0.5 + r * 0.35, my + ry * 0.35, r * 0.16, '#fff');
      }
      if (tipo === 'enojados') { if (o.parpado) dentro(el(0, 0, r * 1.1, ry * 1.1), () => { c.fillStyle = o.parpado; c.fillRect(-r * 2, -ry * 2, r * 4, ry * 1.6); }); trazo([[-l * (r + 0.3), -ry * 0.7], [l * (r + 0.3), -ry * 1.5]], tinta, 1.2); }
      if (tipo === 'tristes') { trazo([[-l * r, -ry * 1.75], [l * r, -ry * 1.2]], tinta, 0.9); lunar(0, ry * 0.65, r * 0.6, 'rgba(160,215,255,.85)', ry * 0.25); }
      if (tipo === 'serios') { c.fillStyle = o.parpado || pal.f; c.fillRect(-r - 0.6, -ry - 0.8, r * 2 + 1.2, ry * 0.95); trazo([[-r - 0.2, -ry * 0.1], [r + 0.2, -ry * 0.1]], tinta, 1); }
    });
    if (P.rub || o.rubor) { const k = P.rub || 0; for (const l of [-1, 1]) lunar((o.cx || 0) + l * (x + r * 0.9), y + ry * 1.25, 1.7 + k * 0.3, `rgba(255,95,130,${0.32 + k * 0.2})`, 1); }
  }
  function boca(P, x, y, w = 3, tinta = pal.o) {
    const t = P.boca;
    con(x, y, 0, () => {
      if (t === 'normal') return trazo([[-w * 0.6, -0.2], [0, w * 0.55], [w * 0.6, -0.2]], tinta, 0.9);
      if (t === 'gato') { trazo([[-w * 0.8, 0], [-w * 0.4, w * 0.6], [0, 0]], tinta, 0.8); return trazo([[0, 0], [w * 0.4, w * 0.6], [w * 0.8, 0]], tinta, 0.8); }
      if (t === 'plana') return trazo([[-w * 0.55, 0], [w * 0.55, 0]], tinta, 0.9);
      if (t === 'triste') return trazo([[-w * 0.6, 0.8], [0, -w * 0.45], [w * 0.6, 0.8]], tinta, 0.9);
      if (t === 'onda') return trazo([[-w * 0.8, 0.3], [-w * 0.4, -0.5], [0, 0.4], [w * 0.4, -0.5], [w * 0.8, 0.3]], tinta, 0.9, false);
      const g = t === 'grito' ? 1 : t === 'o' ? 0.55 : 0.8;
      const p = t === 'feliz' ? ruta((q) => { q.moveTo(-w * 0.75, -0.4); q.quadraticCurveTo(0, 0.4, w * 0.75, -0.4); q.quadraticCurveTo(w * 0.6, w, 0, w); q.quadraticCurveTo(-w * 0.6, w, -w * 0.75, -0.4); q.closePath(); }) : el(0, w * 0.25, w * 0.62 * g, w * 0.85 * g);
      pinta(p, '#6b1f35', { s: 0, b: 0, bc: tinta }); dentro(p, () => lunar(0, w * (t === 'feliz' ? 1 : 0.85 * g + 0.1), w * 0.45, '#ff7d95', w * 0.4));
    });
  }

  // ───────────── 3. POSTURAS (comunes a todas las mascotas) ─────────────
  // brazos: [hombro, codo] en radianes; 0 = colgando, PI/2 = al lado, PI = arriba
  const ANIM = {
    quieto: { n: 16, fps: 8 }, caminar: { n: 12, fps: 14 }, sentado: { n: 16, fps: 8 }, dormir: { n: 20, fps: 8 }, estirarse: { n: 13, fps: 8 },
    feliz: { n: 6, fps: 12 }, cayendo: { n: 6, fps: 14 }, colgando: { n: 10, fps: 12 }, mareado: { n: 12, fps: 12 }, enojado: { n: 8, fps: 12 },
    sorpresa: { n: 8, fps: 12 }, ronronear: { n: 12, fps: 8 }, consejo: { n: 12, fps: 10 }, saludar: { n: 12, fps: 12 }, bailar: { n: 16, fps: 14 },
    celebrar: { n: 12, fps: 14 }, preocupado: { n: 12, fps: 10 }, trabajar: { n: 8, fps: 12 },
  };
  function postura(n, t) {
    const s = sin(t * TAU), k = cos(t * TAU), s2 = sin(t * TAU * 2);
    const P = { n, t, s, k, s2, by: 0, hx: 0, hy: 0, inc: 0, ic: 0, sx: 1, sy: 1, bi: [0.3, 0.15], bd: [0.3, 0.15], pi: [0, 0], pd: [0, 0], sent: 0, ojos: 'abiertos', boca: 'normal', rub: 0 };
    const pon = (o) => Object.assign(P, o);
    switch (n) {
      case 'caminar': return pon({ by: -abs(s) * 1.4, pi: [3.2 * s, -max(0, k) * 2.4], pd: [-3.2 * s, -max(0, -k) * 2.4], bi: [0.3 + 0.45 * s, 0.35], bd: [0.3 - 0.45 * s, 0.35], inc: 0.05 * s, ic: -0.05 * s });
      case 'sentado': return pon({ sent: 1, hy: 0.3 * s, sy: 1 + 0.012 * s, ic: 0.03 * s });
      case 'dormir': return pon({ sent: 1, hy: 1.4 + 0.5 * s, sy: 1 + 0.03 * s, ic: 0.16, ojos: 'dormidos', boca: 'o' });
      case 'estirarse': { const e = sin(t * PI); return pon({ sy: 1 + 0.08 * e, sx: 1 - 0.04 * e, bi: [0.3 + 2.6 * e, 0.15], bd: [0.3 + 2.6 * e, 0.15], ojos: 'apretados', boca: 'feliz' }); }
      case 'feliz': return pon({ bi: [2.5 + 0.25 * s, 0.2], bd: [2.5 - 0.25 * s, 0.2], pi: [-1.5, -1.5 + s], pd: [1.5, -1.5 - s], ojos: 'felices', boca: 'feliz' });
      case 'cayendo': return pon({ bi: [2.1 + 0.6 * s, 0.4], bd: [2.1 - 0.6 * s, 0.4], pi: [-2 * s, -2], pd: [2 * s, -1], ojos: 'sorpresa', boca: 'grito', hy: -0.6 });
      case 'colgando': return pon({ bi: [2.7, 0.2 + 0.1 * s], bd: [2.7, 0.2 - 0.1 * s], pi: [1.4 * s, 0.6], pd: [1.4 * s, 0.2], sy: 1.05, sx: 0.97, ojos: 'sorpresa', boca: 'onda' });
      case 'mareado': return pon({ inc: 0.09 * s, hx: 1.3 * k, ic: 0.12 * k, bi: [0.8 + 0.3 * s, 0.3], bd: [0.8 - 0.3 * s, 0.3], ojos: 'mareados', boca: 'onda' });
      case 'enojado': return pon({ hx: 0.5 * s2, by: -abs(s2) * 0.5, bi: [0.9, -1.7], bd: [0.9, -1.7], pd: [0, -max(0, s2) * 2], ojos: 'enojados', boca: 'triste', rub: 1 });
      case 'sorpresa': { const e = max(0, 1 - t * 2); return pon({ by: -5 * sin(min(1, t * 2) * PI), sy: 1 + 0.08 * e, bi: [1.5, 0.9], bd: [1.5, 0.9], ojos: 'sorpresa', boca: 'o' }); }
      case 'ronronear': return pon({ ic: 0.1 * s, bi: [0.7, 2.1], bd: [0.7, 2.1], ojos: 'felices', rub: 2, by: -0.4 * abs(s) });
      case 'consejo': return pon({ bd: [2.3 + 0.12 * s2, 0.5], bi: [0.8, -1.6], ic: 0.05 * s, boca: t % 0.33 < 0.17 ? 'feliz' : 'normal' });
      case 'saludar': return pon({ bd: [2.3, 0.35 + 0.55 * s2], ic: 0.08, boca: 'feliz', ojos: t > 0.5 ? 'felices' : 'abiertos' });
      case 'bailar': return pon({ inc: 0.13 * s, ic: -0.2 * s, by: -abs(s2) * 2, hx: 1.2 * s, bi: [1.6 + 1.1 * s, 0.9 * s + 0.5], bd: [1.6 - 1.1 * s, 0.5 - 0.9 * s], pi: [-1, -max(0, s) * 3], pd: [1, -max(0, -s) * 3], ojos: 'felices', boca: 'feliz' });
      case 'celebrar': return pon({ by: -abs(s) * 5, sy: 1 + 0.05 * abs(s), bi: [2.5 + 0.3 * s2, 0.25], bd: [2.5 - 0.3 * s2, 0.25], pi: [-1, 0], pd: [1, 0], ojos: 'felices', boca: 'feliz', rub: 1 });
      case 'preocupado': return pon({ hx: 0.25 * s2, hy: 0.6, bi: [0.75, 2.2 + 0.1 * s2], bd: [0.75, 2.2 - 0.1 * s2], ojos: 'tristes', boca: 'onda' });
      case 'trabajar': return pon({ sent: 1, hy: 0.6 + 0.2 * s, bi: [0.55, -1.0 + 0.2 * s2], bd: [0.55, -1.0 - 0.2 * s2], my: 1, mv: 1, boca: 'plana' });
      default: return pon({ sy: 1 + 0.014 * s, hy: 0.35 * s, bi: [0.3 + 0.05 * s, 0.15], bd: [0.3 + 0.05 * s, 0.15] });
    }
  }
  // adornos que van con ciertas posturas
  function adornos(P) {
    if (P.n === 'celebrar') { const col = ['#ff5c8a', '#ffd166', '#4cc9f0', '#7ee787', '#b98bff']; for (let i = 0; i < 12; i++) { const y = (i * 0.37 + P.t) % 1; con(3 + (i * 17) % 42 + sin(P.t * TAU + i) * 1.5, y * 46, i + P.t * TAU, () => { c.globalAlpha = 1 - y * 0.7; c.fillStyle = col[i % 5]; c.fillRect(-0.9, -0.5, 1.8, 1); }); } }
    if (P.n === 'preocupado') { const y = P.t * 5; c.globalAlpha = 1 - P.t * 0.6; pinta(ruta((p) => { p.moveTo(40, 9 + y); p.quadraticCurveTo(42.6, 13 + y, 40, 13.6 + y); p.quadraticCurveTo(37.4, 13 + y, 40, 9 + y); }), '#8fd6ff', { s: 0.5 }); c.globalAlpha = 1; }
    if (P.n === 'trabajar') { pinta(rr(CX - 8, PIE - 9.5, 16, 9, 1.2), '#8d92a8'); pinta(el(CX, PIE - 5, 1.3), pal.a || '#8b5cf6', { borde: 0 }); c.globalAlpha = 0.5 + 0.3 * P.s; lunar(CX, PIE - 10.4, 6, 'rgba(150,215,255,.5)', 0.8); c.globalAlpha = 1; }
  }

  const nota = (x, y, col, doble) => { const q = doble ? [-2, 2.4] : [0]; for (const w of [LW * 2, 0]) { const t = w ? pal.o : col; if (doble) trazo([[x - 0.6, y - 5.6], [x + 3.8, y - 6.4]], t, 1.7 + w); for (const d of q) { trazo([[x + d + 1.4, y], [x + d + 1.4, y - 5.4]], t, 1 + w); lunar(x + d, y, 1.7 + w / 2, t, 1.4 + w / 2); } if (!doble) trazo([[x + 1.4, y - 5.4], [x + 3.4, y - 3.6]], t, 1.2 + w); } };
  const notas = (P, x = 38, y = 16) => { for (const i of [0, 0.5]) { const f = (P.t + i) % 1; c.globalAlpha = sin(f * PI); nota(x + sin(f * 6 + i) * 2 + i * 3, y - f * 12, i ? '#ff9ecb' : '#c9b3ff', i); } c.globalAlpha = 1; };
  const charco = (P, y = PIE - 3) => { pinta(el(CX, y + 1, 21, 3.6), '#5cc4ee', { s: 0, b: 0 }); for (const i of [0, 0.5]) { const f = (P.t + i) % 1; c.globalAlpha = 1 - f; c.strokeStyle = '#d9f5ff'; c.lineWidth = 0.6; c.beginPath(); c.ellipse(CX, y + 1, 9 + f * 10, 1.4 + f * 1.8, 0, 0, TAU); c.stroke(); } c.globalAlpha = 1; };

  // ───────────── 4. ESQUELETOS ─────────────
  function brazo(x, y, l, a, F) {
    const x1 = x + l * sin(a[0]) * F.L1, y1 = y + cos(a[0]) * F.L1, g = a[0] + a[1], L2 = F.L2 * (a[2] || 1), x2 = x1 + l * sin(g) * L2, y2 = y1 + cos(g) * L2;
    const q = [[x, y], [x1, y1], [x2 - l * sin(g) * 0.8, y2 - cos(g) * 0.8]], igual = F.cManga === F.cMano;
    if (igual) trazo(q, pal.o, F.gb + LW * 2, false); // misma piel: un solo contorno para brazo y mano
    pinta(el(x2 + (igual ? 0 : l * sin(g) * 0.9), y2 + (igual ? 0 : cos(g) * 0.9), F.mano || F.gb * 0.56), F.cMano, { s: 0.6, b: 0 });
    if (igual) { trazo(q, F.cManga, F.gb, false); c.save(); c.translate(-F.gb * 0.17, -0.3); trazo(q.slice(0, 2), 'rgba(255,255,255,.2)', F.gb * 0.3); c.restore(); } else tubo(q, F.gb, F.cManga, false);
    if (F.enMano) F.enMano(x2, y2, l, g);
  }
  function bipedo(P, F) {
    const lp = F.pier, sep = F.sep, sent = P.sent, y0 = PIE - (sent ? 2.2 : lp) + P.by;
    F.detras && con(CX, y0, P.inc, () => F.detras(P));
    const pierna = (l, d) => {
      const x = CX + l * sep;
      if (sent) return; // sentado: los pies van delante, después del cuerpo
      const px = x + d[0] * 0.7, py = PIE + d[1] + P.by * (P.n === 'celebrar' ? 1 : 0.15);
      if (F.gp) tubo([[x, y0 - 1.5], [px, py - 1.8]], F.gp, F.cPier);
      if (F.pie) F.pie(px, py, l, P); else pinta(blob([px - 2.3, py - 3], [px + 1.4, py - 3.4], [px + 3.7, py - 1.6], [px + 3.4, py + 0.1], [px - 2.6, py + 0.1]), F.cPie, { s: 0.7, b: 0.4 });
    };
    pierna(-1, P.pi); pierna(1, P.pd);
    const [hy, hx] = F.hom;
    con(CX, y0, P.inc, () => {
      F.brazosDetras && F.L1 && [-1, 1].forEach((l) => brazo(l * hx, hy, l, l < 0 ? P.bi : P.bd, F));
      F.cuerpo(P);
      const cab = () => F.cabeza && con(P.hx, F.cuello + P.hy, P.ic, () => F.cabeza(P));
      const br = () => F.L1 && !F.brazosDetras && [-1, 1].forEach((l) => brazo(l * hx, hy, l, l < 0 ? P.bi : P.bd, F));
      if (F.brazosBajoCabeza && /^(quieto|caminar|sentado|dormir|enojado|mareado|trabajar|jugar|corazon|aura)$/.test(P.n)) { br(); cab(); } else { cab(); br(); }
      F.delante && F.delante(P);
    }, P.sx, P.sy);
    if (sent) for (const l of [-1, 1]) { const x = CX + l * (sep + 2.2); if (F.pieSent) F.pieSent(x, PIE, l); else { if (F.gp) tubo([[CX + l * sep, PIE - 3], [x, PIE - 2.2]], F.gp, F.cPier); pinta(el(x + l * 0.8, PIE - 2.3, 2, 2.4), F.cPie, { s: 0.7, b: 0.4 }); } }
  }
  // cuatro patas, mirando a la derecha
  function cuadrupedo(P, F) {
    const alza = { saludar: [0, 2.2 + 0.4 * P.s2], consejo: [0, 2.0 + 0.15 * P.s2], celebrar: [2.2, 2.4], feliz: [1.2, 1.5], bailar: [max(0, P.s) * 1.6, max(0, -P.s) * 1.6], lamer: [0, 2.5 + 0.15 * P.s2], colgando: [0.3, 0.5], cayendo: [1, 1.4], preocupado: [0, 2.3], amasar: [0.35 + max(0, P.s2) * 0.6, 0.35 + max(0, -P.s2) * 0.6], bonk: [0, 2.2 - 0.9 * (P.golpe || 0)] }[P.n] || [0, 0];
    const parado = P.sent || ['saludar', 'consejo', 'lamer', 'celebrar', 'bailar', 'preocupado', 'ronronear', 'amasar', 'bonk'].includes(P.n);
    const g = F.gp, by = P.by, cola = F.cola;
    if (P.n === 'dormir') { // hecho bolita
      const r = P.s * 0.4; cola && cola(9, PIE - 5, P, 1);
      pinta(blob([4, PIE + 0.6], [3, PIE - 13 - r], [16, PIE - 16 - r], [34, PIE - 13], [38, PIE + 0.6]), F.c); F.lomo && F.lomo(P, 16, PIE - 12 - r);
      pinta(el(30, PIE - 1.7, 3.6, 1.9), F.cPata, { s: 0.5 }); return con(31, PIE - 6.5 + r, 0.1, () => F.cabeza(P));
    }
    if (parado) { // sentado sobre las patas de atrás
      const y = PIE + by; cola && cola(12, y - 3, P, 1);
      con(CX, y, P.inc * 0.6, () => {
        const pata = (x, a) => { const x2 = x + sin(a) * 8, y2 = -12 + cos(a) * 10.4; tubo([[x, -13], [x2, y2]], g, F.c); pinta(el(x2 + 0.6, y2 + 0.2, g * 0.62, g * 0.5), F.cPata, { s: 0.4, b: 0 }); };
        pata(6.5, alza[0]);
        const cu = blob([-12, 0.8], [-13, -9], [-5, -19 * P.sy], [5, -20 * P.sy], [9, -10], [7, 0.8]); pinta(cu, F.c);
        F.panza && dentro(cu, () => lunar(6, -8, 4.4, F.panza, 8)); F.lomo && F.lomo(P, -5, -12);
        pinta(el(-5, -4.8, 6, 5.2), F.c, { b: 0 }); pinta(el(-1, -1.3, 4, 1.8), F.cPata, { s: 0.4 });
        pata(3.5, alza[1]);
        con(5 + P.hx, -20 + P.hy, P.ic, () => F.cabeza(P));
      }); return;
    }
    const y = PIE - F.alto + by, col = P.n === 'colgando' || P.n === 'cayendo' ? 1 : 0, est = P.n === 'estirarse' ? sin(P.t * PI) : 0;
    cola && cola(8.5, y - 5, P, 0);
    const pata = (x, d, lejos) => { const x2 = x + d[0] + (col ? (x > CX ? 3 : -3) + d[0] : 0) + (est && x > CX ? est * 5 : 0); const y2 = PIE + d[1] - (col ? 1 : 0); tubo([[x, y - 1], [x2, y2 - 1.6]], g, F.c); if (lejos) trazo([[x, y - 1], [x2, y2 - 1.6]], 'rgba(45,10,70,.2)', g, false); pinta(el(x2 + 0.6, y2 - 1.2, g * 0.68, 1.6), F.cPata, { s: 0.4, b: 0 }); };
    pata(15, P.pd, 1); pata(32, P.pi, 1);
    con(CX, y, P.inc * 0.4 + est * 0.16, () => {
      const cu = blob([-19, -1], [-18, -12.5 * P.sy], [-4, -12.6 * P.sy], [10, -13 * P.sy], [14, -4], [9, 2.6], [-14, 2.8]); pinta(cu, F.c);
      F.panza && dentro(cu, () => lunar(-1, 3.4, 11, F.panza, 3)); F.lomo && F.lomo(P, -5, -9.4);
    });
    pata(11, P.pi); pata(28, P.pd);
    con(33 + P.hx + est * 2, y - F.cuello + P.hy + est * 7, P.ic + P.inc, () => F.cabeza(P));
  }

  // ───────────── 5. LAS MASCOTAS ─────────────
  const FICHAS = {};
  const def = (id, ficha) => { FICHAS[id] = Object.assign({ W, H: H + AIRE, PIE: PIE + AIRE, vars: {}, alias: {}, cadenas: [], caja: [9, 12, 39, 50], hd: true }, ficha, { poses: Object.assign({}, ANIM, ficha.poses) }); const k = FICHAS[id].caja; FICHAS[id].caja = [k[0], k[1] + AIRE, k[2], k[3] + AIRE]; };
  const orejaGato = (x, l, col, d = '#ff9db0') => { pinta(blob([x - 4.2, -13], [x + l * 1.6, -26], [x + 4.4, -13]), col, { s: 0.7 }); lunar(x + l * 0.5, -16, 1.4, d, 2.3); };
  const bigotes = (y, x) => { for (const l of [-1, 1]) for (const d of [-0.7, 0.8]) trazo([[l * x, y + d * 0.6], [l * (x + 4.6), y + d * 1.7]], 'rgba(255,255,255,.75)', 0.35); };

  // punto de la cabeza donde nacen los mechones con física (los mueve rex-mascota.js)
  const ancla = (id, lx, ly, y0) => (n, f) => {
    const F = FICHAS[id], P = postura(n, f / (F.poses[n] || F.poses.quieto).n); F.pos && F.pos[n] && F.pos[n](P);
    return [CX + P.hx + lx - 1, PIE + AIRE - (P.sent ? 2.2 : y0[0]) + P.by + y0[1] * P.sy + P.hy + ly - 0.5];
  };

  // Mochi: gato atigrado con bufanda
  const fMochi = () => ({
    alto: 9, cuello: 10.5, gp: 4.2, c: pal.f, cPata: pal.l, panza: pal.l,
    cola: (x, y, P, s) => { const k = P.k * 3, q = [[x, y], [x - 9, y - 1 + (s ? 3 : 0)], [x - 5 + k * 0.7, y - 15 + P.s]]; tubo(q, 4, pal.f); trazo([[q[2][0] - 0.8, q[2][1] + 3.4], q[2]], pal.s, 3.4); },
    lomo: (P, x, y) => { for (const i of [-1, 0, 1]) trazo([[x + i * 4, y - 2.6], [x + i * 4 + 0.7, y + 0.6 - abs(i)]], pal.s, 1.7); },
    cabeza: (P) => { tope(0, -19.5);
      const bf = P.k * 0.6; tubo([[-6, -0.6], [-11, 1.5 + bf], [-13, 5 + bf]], 2.6, pal.A);
      orejaGato(-6.5, -1, pal.f); orejaGato(6.5, 1, pal.f);
      const h = blob([-12.5, -2], [-12, -17], [0, -19.5], [12, -17], [12.5, -2], [0, 1.6]);
      tubo([[-7, -0.3], [0, 2.6], [7, -0.3]], 3.2, pal.a); pinta(h, pal.f);
      dentro(h, () => { for (const x of [-2.6, 0, 2.6]) trazo([[x, -18], [x * 0.8, -14.2 + abs(x) * 0.3]], pal.s, 1.2); for (const l of [-1, 1]) for (const y of [-7.4, -5]) trazo([[l * 11.5, y], [l * 8.8, y + 0.4]], pal.s, 1); lunar(0, -2.2, 5.6, pal.l, 3.9); });
      ojos(P, 5.2, -8.6, { r: 2.2, ry: 2.8, iris: pal.e, rubor: 1 }); bigotes(-3.6, 6.4);
      pinta(blob([-1.5, -5.2], [1.5, -5.2], [0, -2.9]), '#ff8fab', { s: 0, borde: 0 }); boca(P.boca === 'normal' ? { boca: 'gato' } : P, 0, -3, 2.6);
      if (P.n === 'lamer' && P.t % 0.5 < 0.3) lunar(1.4, -1.2, 1.1, '#ff7d95', 1.6);
      pinta(el(0, 2.6, 1.6), '#ffd166', { s: 0.6 }); trazo([[-0.7, 3.1], [0.7, 3.1]], pal.o, 0.4);
    },
  });
  def('gato', { nombre: 'Mochi', dibuja: (P) => cuadrupedo(P, fMochi()), extras: ['lamer', 'amasar', 'acechar', 'bailar'], poses: { lamer: { n: 16, fps: 12 }, amasar: { n: 12, fps: 10 }, acechar: { n: 16, fps: 12 } }, pos: { amasar: (P) => { P.ojos = 'felices'; P.rub = 1; P.hy = 0.5 * abs(P.s2); }, acechar: (P) => { P.by = 3.4; P.pi = [-2, 0]; P.pd = [2, 0]; P.hy = 3; P.inc = 0.05 * P.s2; P.mx = 0.4; P.boca = 'plana'; }, enojado: (P) => { P.sy = 1.3; P.hy = 2; },  lamer: (P) => { P.ojos = 'felices'; P.ic = 0.12 + 0.06 * P.s2; } }, caja: [6, 14, 42, 50] });

  const labios = (P, y) => boca(P, 0.3, y, 2.4, '#8d3a52');
  // Rexi: chica con hoodie de REX, falda y botas
  const fRexi = () => ({
    pier: 12, sep: 2.6, gp: 3, cPier: '#3a3358', cPie: '#7a4a36', hom: [-11, 4.2], L1: 5, L2: 4.6, gb: 3.1, cManga: pal.a, cMano: pal.c, mano: 1.6, cuello: -12.4, brazosBajoCabeza: 1,
    detras: (P) => { const m = P.k * 0.9; pinta(blob([-10, -26], [10, -26], [12, -12], [11.5 + m, -1], [5, -3], [-5, -3], [-11.5 + m, -1], [-12, -12]), pal.H, { b: 0 }); },
    cuerpo: () => {
      const f = blob([-4.6, -5], [4.6, -5], [8.6, 3.4], [0, 2.8], [-8.6, 3.4]); pinta(f, '#2b2545'); for (const x of [-3.5, 0, 3.5]) trazo([[x * 0.7, -2], [x * 1.3, 2.3]], 'rgba(255,255,255,.14)', 0.6);
      const t = blob([-5, -13.6], [5, -13.6], [6.2, -2.4], [0, -1.6], [-6.2, -2.4]); pinta(t, pal.a); dentro(t, () => { c.fillStyle = pal.A; c.fillRect(-8, -3.8, 16, 3); });
      trazo([[0, -12], [0, -4]], pal.A, 0.6); trazo([[2.4, -9.6], [1, -7.2], [2.6, -7.4], [1.2, -5]], '#fff', 0.7, false); trazo([[-1.4, -11.5], [-1.6, -8.6]], '#fff', 0.5); trazo([[1.4, -11.5], [1.6, -9.9]], '#fff', 0.5);
    },
    cabeza: (P) => { tope(0, -20.4);
      pinta(blob([-9.4, -9], [-8.6, -16], [8.6, -16], [9.4, -9], [6.4, -0.6], [0, 1.4], [-6.4, -0.6]), pal.c);
      ojos(P, 4.2, -5.6, { r: 2.1, ry: 2.9, iris: pal.e, blanco: 1, pestana: 1, rubor: 1 }); labios(P, -1.6);
      const fl = ruta((p) => { p.moveTo(-10.6, -3); p.bezierCurveTo(-13, -24, 13, -24, 10.6, -3); p.quadraticCurveTo(9.4, -6, 8.6, -9.6); p.quadraticCurveTo(6.4, -8.4, 5.4, -11.6); p.quadraticCurveTo(3, -8, 0.6, -11.8); p.quadraticCurveTo(-2.4, -7.6, -4.6, -11.6); p.quadraticCurveTo(-6.4, -8, -8.6, -9.4); p.quadraticCurveTo(-9.6, -6, -10.6, -3); p.closePath(); });
      pinta(fl, pal.h); trazo([[-5.6, -15.6], [0, -17.6], [5, -15.8]], 'rgba(255,255,255,.55)', 1.1); trazo([[1, -18.6], [3.6, -22.4], [5.6, -20.4]], pal.o, 1.1);
      con(-8, -13, -0.3 + 0.05 * P.s, () => { const e = []; for (let i = 0; i < 10; i++) { const a = i * PI / 5 - PI / 2, r = i % 2 ? 1.2 : 2.7; e.push([cos(a) * r, sin(a) * r]); } pinta(poli(...e), '#ffd166', { s: 0.4, b: 0 }); });
    },
    delante: (P) => { if (P.n === 'corazon') con(0, -8, 0, () => pinta(ruta((p) => { p.moveTo(0, 3); p.bezierCurveTo(-6, -1, -3, -5, 0, -2); p.bezierCurveTo(3, -5, 6, -1, 0, 3); }), '#ff5c8a', { s: 0.6 }), 1 + 0.15 * P.s2, 1 + 0.15 * P.s2); },
  });
  def('chica', { encima: (P) => { if (P.n === 'cantar') { con(15.4 + P.hx, 24.6 + P.by, 0.5, () => { trazo([[0, 0], [0, 6]], pal.o, 2.8); trazo([[0, 0], [0, 6]], '#6b6880', 1.4); pinta(el(0, -1.6, 2.2), '#c9cbd6', { s: 0.6 }); }); notas(P, 39, 18); } }, nombre: 'Rexi', cadenas: [{ ancla: ancla('chica', -7, -18, [12, -12.4]), n: 9, largo: 1.9, grosor: [3, 4.4, 5, 5, 4.6, 4, 3.4, 2.6, 1.6], reposo: [-0.75, 1] }], dibuja: (P) => bipedo(P, fRexi()), extras: ['bailar', 'corazon', 'cantar'], poses: { corazon: { n: 12, fps: 12 }, cantar: { n: 16, fps: 12 } }, pos: {
    cantar: (P) => { P.bi = [0.7, 1.95]; P.bd = [2.1 + 0.4 * P.s, 0.3]; P.ojos = P.t < 0.5 ? 'felices' : 'abiertos'; P.boca = P.s2 > 0 ? 'feliz' : 'o'; P.ic = 0.1 * P.s; P.hx = P.s * 0.6; },
    bailar: (P) => { const a = P.s > 0; P.bi = a ? [2.75, 0.1] : [0.9, -1.7]; P.bd = a ? [0.9, -1.7] : [2.75, 0.1]; P.pi = [a ? -2 : 0, 0]; P.pd = [a ? 0 : 2, 0]; P.inc = 0.08 * P.s; P.ic = -0.12 * P.s; },
    caminar: (P) => { P.by = -abs(P.s) * 2; P.ic = 0.07 * P.s; }, corazon: (P) => { P.bi = P.bd = [0.8, -2]; P.ojos = 'felices'; P.boca = 'feliz'; P.rub = 1; P.ic = 0.1 * P.s; } } });

  // Nubi: tímida, pelo blanco, audífonos y hoodie enorme
  const fNubi = () => ({
    pier: 7.5, sep: 3, gp: 3.2, cPier: '#3b3049', cPie: '#5a4a66', hom: [-10.6, 5], L1: 4.8, L2: 4.6, gb: 4.4, cManga: pal.v, cMano: pal.v, mano: 2.4, cuello: -11, brazosBajoCabeza: 1,
    detras: () => pinta(blob([-11, -28], [11, -28], [13.6, -13], [10, -6], [-10, -6], [-13.6, -13]), pal.H, { b: 0 }),
    cuerpo: () => {
      const t = blob([-5.6, -13], [5.6, -13], [9.6, 1.4], [0, 2.4], [-9.6, 1.4]); pinta(t, pal.v); dentro(t, () => { c.fillStyle = pal.V; c.fillRect(-12, -0.4, 24, 4); });
      trazo([[-4, -1.8], [-3, -5], [3, -5], [4, -1.8]], pal.V, 0.8, false); trazo([[-1.6, -10], [-1.8, -6.8]], '#fff', 0.55); trazo([[1.6, -10], [1.8, -7.8]], '#fff', 0.55);
    },
    cabeza: (P) => { tope(0, -20.8);
      pinta(blob([-10.4, -9], [-9.6, -17], [9.6, -17], [10.4, -9], [7, -0.6], [0, 1.2], [-7, -0.6]), pal.c);
      ojos(P, 4.6, -5.6, { r: 2.3, ry: 3, iris: pal.e, blanco: 1, pestana: 1, rubor: 1 }); labios(P, -1.4);
      if (P.rub > 1) for (const l of [-1, 1]) for (const i of [0, 1.1]) trazo([[l * 7 + i, -2.4], [l * 7 + i - 0.6, -1.2]], '#ff5a7a', 0.4);
      const fl = ruta((p) => { p.moveTo(-12, -4); p.bezierCurveTo(-18, -27, 18, -27, 12, -4); p.quadraticCurveTo(10.6, -7, 9.4, -10.4); p.quadraticCurveTo(7.6, -7.4, 6, -11.4); p.quadraticCurveTo(4.6, -7, 1.6, -10.8); p.quadraticCurveTo(0, -6.2, -2.8, -11); p.quadraticCurveTo(-4.6, -7, -6.6, -11); p.quadraticCurveTo(-8, -7.6, -9.6, -10); p.quadraticCurveTo(-10.6, -7, -12, -4); p.closePath(); });
      pinta(fl, pal.h); trazo([[-6.6, -15.8], [0, -18.4], [6, -16]], '#fff', 1.2);
      c.strokeStyle = pal.o; c.lineWidth = 3.4; c.beginPath(); c.ellipse(0, -9, 11.9, 12.2, 0, PI * 1.03, PI * 1.97); c.stroke(); c.strokeStyle = '#4b4460'; c.lineWidth = 1.9; c.stroke();
      for (const l of [-1, 1]) { pinta(rr(l * 12.4 - 2.4, -11.6, 4.8, 8, 2.2), '#3a344c'); pinta(rr(l * 13.4 - 1.4, -10, 2.8, 4.8, 1.3), '#ff8a3d', { s: 0.6 }); }
      if (P.n === 'quieto' || P.n === 'bailar') { c.globalAlpha = 0.5 + 0.5 * P.s; lunar(13.4, -7.6, 0.7, '#fff3c4'); c.globalAlpha = 1; }
    },
    delante: (P) => { if (P.n === 'jugar') { pinta(rr(-5.4, -8.4, 10.8, 5.6, 1.6), '#3a344c'); c.fillStyle = P.t < 0.5 ? '#7be0ff' : '#a5f0c5'; c.fillRect(-2.8, -7.4, 5.6, 3.6); lunar(-4, -5.6, 0.6, '#fff'); lunar(4, -5.6, 0.6, '#ff5c8a'); } },
  });
  def('chibi', { nombre: 'Nubi', timida: true,
    cadenas: [[-1, 11], [1, 11]].map(([l, x]) => ({ ancla: ancla('chibi', l * x, -6, [7.5, -11]), n: 8, largo: 1.6, grosor: [4, 4.4, 4, 3.8, 3.2, 2.8, 2, 1.2], reposo: [l * 0.12, 1], rigidez: 0.05 }))
      .concat({ ancla: ancla('chibi', 0, -20.5, [7.5, -11]), n: 4, largo: 1.6, grosor: [1.8, 1.6, 1.2, 0.8], reposo: [0.7, -1], rigidez: 0.3, gravedad: 0.15, amort: 0.86 }), dibuja: (P) => bipedo(P, fNubi()), encima: (P) => P.n === 'musica' && notas(P, 40, 14), extras: ['jugar', 'musica', 'bailar'], poses: { musica: { n: 12, fps: 14 }, timida: { n: 10, fps: 12 }, jugar: { n: 10, fps: 10 } }, caja: [8, 8, 40, 50],
    pos: { quieto: (P) => { P.boca = 'normal'; P.ic += 0.03 * P.s; },
      musica: (P) => { P.bi = P.bd = [1.75, 1.35]; P.ojos = 'felices'; P.hy = abs(P.s) * 1.8; P.ic = 0.1 * P.s; P.by = -abs(P.k) * 0.8; },
      caminar: (P) => { P.pi = [P.pi[0] * 0.55, P.pi[1] * 0.6]; P.pd = [P.pd[0] * 0.55, P.pd[1] * 0.6]; P.bi = P.bd = [0.55, -1.5]; P.mv = 1; P.hy = 0.6; P.rub = 1; },
      bailar: (P) => { P.bi = [0.6 + 0.25 * P.s, 0.3]; P.bd = [0.6 - 0.25 * P.s, 0.3]; P.inc = 0.08 * P.s; P.ic = 0.1 * P.s; P.by = -abs(P.s); P.pi = P.pd = [0, 0]; P.rub = 2; P.ojos = 'dormidos'; P.boca = 'normal'; },
      saludar: (P) => { P.bd = [1.3, 1.4 + 0.3 * P.s2]; P.rub = 2; P.boca = 'normal'; }, timida: (P) => { P.bi = P.bd = [0.9, 2.35]; P.ojos = 'apretados'; P.boca = 'onda'; P.rub = 3; P.hx = 0.4 * P.s2; P.hy = 1; }, jugar: (P) => { P.sent = 1; P.bi = [0.5, -1.2 + 0.1 * P.s2]; P.bd = [0.5, -1.2 - 0.1 * P.s2]; P.mv = 1; P.hy = 0.6; P.boca = 'o'; } } });

  // Chad: en blanco y negro, mandíbula cuadrada y cero prisa
  const fChad = () => ({
    pier: 13, sep: 3.6, gp: 5.4, cPier: pal.P || '#33343c', cPie: '#17181d', hom: [-15.4, 9.2], L1: 6.6, L2: 6.4, gb: 5, cManga: pal.c, cMano: pal.c, mano: 2.6, cuello: -18, brazosBajoCabeza: 1,
    enMano: pal._pesa ? (x, y) => { trazo([[x - 4, y + 0.4], [x + 4, y + 0.4]], pal.o, 1.6); for (const l of [-1, 1]) pinta(rr(x + l * 4.6 - 1.2, y - 2.4, 2.4, 5.6, 0.8), '#4a4c57'); } : null,
    cuerpo: (P) => {
      pinta(rr(-6.4, -3, 12.8, 5, 1.6), pal.P || '#33343c');
      const t = blob([-10.6, -18.6], [0, -19.6], [10.6, -18.6], [12, -12], [6.4, -4], [6.2, -1], [-6.2, -1], [-6.4, -4], [-12, -12]); pinta(t, pal.c, { s: 1.8 });
      const g = pal.s; dentro(t, () => { trazo([[-8.6, -11.6], [-4, -9], [0, -11.2]], g, 1); trazo([[0, -11.2], [4, -9], [8.6, -11.6]], g, 1); trazo([[0, -16.6], [0, -2]], g, 0.8); for (const y of [-7.6, -5.2, -2.9]) for (const l of [-1, 1]) trazo([[l * 0.9, y], [l * 4, y - 0.3]], g, 0.7); lunar(-4.6, -13.8, 2.8, 'rgba(255,255,255,.28)', 1.6); lunar(4.4, -13.8, 2.6, 'rgba(255,255,255,.18)', 1.5); });
      trazo([[-5.6, -1.6], [5.6, -1.6]], '#0e0f13', 1.4); lunar(0, -1.6, 0.9, '#d8d8de'); pinta(rr(-3.2, -21, 6.4, 5, 1.4), pal.c, { b: 0 });
    },
    cabeza: (P) => { tope(0.5, -15.4);
      const h = ruta((p) => { p.moveTo(-6.2, -12); p.lineTo(-6.4, -4); p.lineTo(-4.6, 0.6); p.lineTo(-1.8, 2.6); p.lineTo(3.4, 2.6); p.lineTo(6.2, 0.2); p.lineTo(6.8, -5); p.lineTo(6.4, -12); p.closePath(); });
      pinta(el(-6.6, -5, 1.3, 1.9), pal.c, { b: 0 }); pinta(h, pal.c);
      dentro(h, () => { c.fillStyle = pal.B; c.beginPath(); c.moveTo(-7, -7); c.lineTo(-5, -6); c.lineTo(-4, -2.4); c.lineTo(-1.6, -2.2); c.quadraticCurveTo(1, -3, 3.6, -2.2); c.lineTo(5, -3); c.lineTo(7, -6); c.lineTo(7, 4); c.lineTo(-7, 4); c.fill(); trazo([[-4.4, -4], [-3, -2.9]], pal.s, 0.6); });
      const risa = P.boca === 'feliz' || P.boca === 'normal'; if (/grito|^o$/.test(P.boca)) boca(P, 1, -0.6, 2.2); else if (risa) { pinta(ruta((p) => { p.moveTo(-1.4, -0.9); p.quadraticCurveTo(1.4, 0.3, 4.2, -1.5); p.quadraticCurveTo(3, 1.5, 0.6, 1.1); p.closePath(); }), '#fff', { s: 0, b: 0 }); } else trazo([[-0.8, 0], [3.4, -0.2]], pal.o, 0.9);
      trazo([[1, -6.2], [2.2, -3.6], [0.7, -3.3]], pal.s, 0.8, false);
      ojos(P, 2.7, -6.4, { cx: 0.8, r: 1.1, ry: 0.8, parpado: pal.c }); if (!/sorpresa|enojados|tristes/.test(P.ojos)) for (const l of [-1, 1]) trazo([[0.8 + l * 1.1, -8], [0.8 + l * 4.4, -8.8 - (P.ceja && l > 0 ? 1.4 : 0)]], pal.B, 1.3);
      pinta(ruta((p) => { p.moveTo(-6.9, -6.4); p.bezierCurveTo(-9.6, -18, 2, -18.6, 7.4, -15.4); p.quadraticCurveTo(8.6, -11.6, 6.9, -8.6); p.quadraticCurveTo(6.6, -11.4, 4.4, -11.2); p.quadraticCurveTo(-1, -10.6, -4.6, -11.4); p.quadraticCurveTo(-6, -9.6, -6.9, -6.4); p.closePath(); }), pal.B, { s: 0.8 });
      for (const i of [0, 1, 2]) trazo([[-5 + i * 3, -12.6], [-2 + i * 3, -15.6], [2 + i * 2.4, -14.8]], 'rgba(255,255,255,.22)', 0.5);
      if (P.n === 'aura') { pinta(rr(-4.6, -8, 5, 3, 1), '#111', { s: 0 }); pinta(rr(1.6, -8, 5, 3, 1), '#111', { s: 0 }); trazo([[-3.6 + P.t * 9, -7.4], [-4.4 + P.t * 9, -5.6]], '#fff', 0.6); }
    },
  });
  def('chad', { nombre: 'Chad', variantes: { byn: { c: '#c9c9cd', s: '#85858c', B: '#26262b', P: '#3a3b44' }, color: { c: '#e2ad86', s: '#a9704d', B: '#2f1f17', P: '#2d3a55' }, bronce: { c: '#bd8459', s: '#815236', B: '#171213', P: '#3b3b40' } }, clic: 'flex', extras: ['aura', 'pesas', 'lagartijas'], aura: ['aura', 'dormir', 'flex'], sinEnojo: true, caja: [10, 8, 38, 50],
    poses: { flex: { n: 14, fps: 12 }, aura: { n: 20, fps: 10 }, pesas: { n: 12, fps: 10 }, lagartijas: { n: 12, fps: 10 } },
    dibuja: (P) => {
      if (P.n !== 'lagartijas') { pal._pesa = P.n === 'pesas'; return bipedo(P, fChad()); }
      const F = fChad(), k = (1 - P.k) * 2.6, y = PIE - 12 + k; // de lado
      c.translate(-3, 0); tubo([[8, PIE - 3], [22, y + 3]], 5.4, F.cPier); pinta(el(7, PIE - 2.6, 2.2, 2.8), F.cPie); tubo([[31, y + 0.5], [33 - k, y + 5], [32, PIE - 1.6]], 4.6, F.cManga, false);
      pinta(blob([19, y + 6], [18, y - 1], [30, y - 5], [36, y - 1], [34, y + 5]), F.cManga, { s: 1.6 }); pinta(el(33, PIE - 1.4, 2.8, 1.7), F.cManga, { s: 0.4 }); con(37.5, y - 1, 0.25, () => F.cabeza(P), 0.92, 0.92);
    },
    pos: { caminar: (P) => { P.bi = [0.75 + 0.2 * P.s, -0.35]; P.bd = [0.75 - 0.2 * P.s, -0.35]; P.inc = 0.07 * P.s; P.by = -abs(P.s) * 0.8; P.ojos = 'serios'; },
      bailar: (P) => { P.bi = P.bd = [0.55, -0.2]; P.sx = 1 + 0.05 * P.s2; P.sy = 1 - 0.03 * P.s2; P.inc = 0; P.hx = 0; P.by = 0; P.ic = 0.05 * P.s; P.pi = P.pd = [0, 0]; P.ojos = 'abiertos'; P.ceja = P.s2 > 0; },
      dormir: (P) => { P.sent = 0; P.hy = 1 + 0.4 * P.s; P.boca = 'plana'; P.bi = [0.3, -1.75, 1.5]; P.bd = [0.12, -1.75, 1.5]; },
      celebrar: (P) => { P.by = 0; P.bd = [2.85, 0.1 * P.s2]; P.bi = [0.9, -1.7]; P.ojos = 'abiertos'; P.ceja = 1; P.rub = 0; P.pi = P.pd = [0, 0]; },
      saludar: (P) => { P.bd = [1.9, 1.9]; P.bi = [0.9, -1.7]; P.ojos = 'abiertos'; P.ceja = P.t > 0.5; P.ic = 0.08 * P.s; },
      quieto: (P) => { P.bi = [0.3, -1.75, 1.5]; P.bd = [0.12, -1.75, 1.5]; }, sentado: (P) => { P.bi = [0.3, -1.75, 1.5]; P.bd = [0.12, -1.75, 1.5]; }, flex: (P) => { const e = 0.12 * P.s2; P.bi = P.bd = [1.62, 1.75 + e]; P.sx = 1 + 0.03 * P.s2; P.ceja = 1; }, aura: (P) => { P.bi = [0.3, -1.75, 1.5]; P.bd = [0.12, -1.75, 1.5]; P.by = -1.5 - P.s; P.hy = 0; }, pesas: (P) => { P.bi = [0.2, 0.2 + (1 + P.s) * 1.15]; P.bd = [0.2, 0.2 + (1 - P.s) * 1.15]; P.boca = 'plana'; }, consejo: (P) => { P.ceja = 1; }, sorpresa: (P) => { P.ceja = 1; P.ojos = 'abiertos'; }, ronronear: (P) => { P.rub = 0; P.bi = P.bd = [1.62, 1.8]; } } });

  // frijolitos: Pánico y Sandío
  const fFrijol = (sandia) => ({
    pier: 5, sep: 4, gp: 3.6, cPier: pal.F, cPie: '#4a3a2a', hom: [-9, 9], L1: 4.6, L2: 5, gb: 3.4, cManga: pal.f, cMano: pal.f, mano: 2.1,
    cuerpo: (P) => { tope(sandia ? 0 : 0, sandia ? -33 : -31.4);
      const b = blob([-12.6, -4], [-13, -25], [0, -34], [13, -25], [12.6, -4], [0, 4.4]); pinta(b, pal.f, { s: 2, b: 0.9 });
      dentro(b, () => { const r = blob([-16, -7.6], [0, -5.6], [16, -7.6], [16, 6], [-16, 6]); c.fillStyle = pal.T; c.fill(r); c.fillStyle = 'rgba(45,10,70,.14)'; c.fill(blob([4, -7], [16, -9], [16, 6], [2, 6])); trazo([[-12, -7.2], [0, -5], [12, -7.2]], pal.U, 0.8); c.fillStyle = pal.F; c.fillRect(-16, 0.6, 32, 5); });
      con(P.hx, P.hy, P.ic * 0.5, () => {
        if (sandia) {
          boca(P, 0, -10.4, 4.4, pal.S); lunar(0, -13.4, 1.5, pal.s, 1); for (const l of [-1, 1]) lunar(l * 8, -11.6, 1.9, 'rgba(255,95,130,.38)', 1.2);
          const h = ruta((p) => { p.moveTo(-14.6, -15); p.bezierCurveTo(-15, -40, 15, -40, 14.6, -15); p.quadraticCurveTo(0, -11.4, -14.6, -15); p.closePath(); }); pinta(h, pal.g, { s: 2 });
          dentro(h, () => { for (const x of [-11, -5.6, 0, 5.6, 11]) { const q = []; for (let i = 0; i <= 8; i++) { const y = -36 + i * 2.8, a = 0.35 + 0.65 * sin(min(1, i / 6) * PI / 2); q.push([x * a + (i % 2 ? 0.8 : -0.8), y]); } trazo(q, pal.G, 2, false); } trazo([[-15, -17], [0, -13.4], [15, -17]], pal.l, 2.4); trazo([[-15, -15.2], [0, -11.8], [15, -15.2]], pal.r, 1.8); lunar(-6.4, -27, 2.4, 'rgba(255,255,255,.35)', 3.4); });
          tubo([[0, -33.6], [1, -36.4], [3.4, -36.6 + 0.4 * P.s]], 1.2, '#6b8f3a');
        } else {
          const susto = /sorpresa|abiertos/.test(P.ojos); ojos(P, 5, -20.6, { r: susto ? 3.3 : 2.8, ry: susto ? 4 : 3, blanco: 1 });
          if (susto) for (const l of [-1, 1]) trazo([[l * 3, -27.6], [l * 6, -28.8], [l * 8.6, -26.6]], pal.S, 1.1);
          boca(P.boca === 'normal' ? { boca: 'onda' } : P, 0, -12.6, P.n === 'shock' ? 5.6 : 4);
          for (const x of [-7, -9.4]) trazo([[x, -29 + abs(x + 7) * 0.8], [x, -25.6]], pal.S, 0.6); trazo([[0, -29.6], [-1.5, -33.4], [1.4, -35]], pal.o, 0.9);
        }
      });
    },
  });
  def('panico', { nombre: 'Pánico', clic: 'shock', extras: ['correr', 'bolsa', 'bailar'], encima: (P) => { if (P.n !== 'bolsa') return; const g = 1 + 0.35 * P.s; con(CX, PIE - 17, 0, () => { pinta(blob([-3.4, -1], [3.4, -1], [6 * g, 5], [4.4 * g, 11 * g], [-4.4 * g, 11 * g], [-6 * g, 5]), '#c99a62'); trazo([[-1, 2], [-1.6, 8]], '#9a6d3b', 0.6); trazo([[2, 2], [2.6, 7]], '#9a6d3b', 0.6); }); },
    poses: { bolsa: { n: 14, fps: 9 }, shock: { n: 10, fps: 14 }, correr: { n: 8, fps: 14 } }, dibuja: (P) => bipedo(P, fFrijol(0)), caja: [9, 12, 39, 50],
    pos: { shock: (P) => { P.bi = P.bd = [1.9, 1.35]; P.ojos = 'sorpresa'; P.boca = 'grito'; P.hx = 0.7 * P.s2; P.sy = 1.05 + 0.03 * P.s2; }, quieto: (P) => { P.hx = 0.2 * P.s2; }, bolsa: (P) => { P.bi = P.bd = [0.7, -1.5]; P.ojos = 'sorpresa'; P.boca = 'o'; P.sy = 1 - 0.03 * P.s; P.sx = 1 + 0.02 * P.s; }, caminar: (P) => { P.bi = P.bd = [0.8, 2 + 0.2 * P.s2]; P.boca = 'onda'; P.mx = P.s * 0.8; }, bailar: (P) => { P.inc = 0; P.ic = 0; P.hx = 0.5 * P.s2; P.bi = [2 + 0.7 * P.s, 0.6]; P.bd = [2 - 0.7 * P.s, 0.6]; P.ojos = 'abiertos'; P.boca = 'onda'; }, correr: (P) => { Object.assign(P, postura('caminar', P.t)); P.n = 'correr'; P.bi = [2.5 + 0.4 * P.s2, 0.3]; P.bd = [2.5 - 0.4 * P.s2, 0.3]; P.ojos = 'sorpresa'; P.boca = 'grito'; } } });
  def('sandio', { nombre: 'Sandío', clic: 'zoom', extras: ['comer', 'rodar', 'bailar'], poses: { rodar: { n: 18, fps: 14 }, zoom: { n: 8, fps: 8 }, comer: { n: 12, fps: 10 } }, caja: [9, 12, 39, 50],
    dibuja: (P) => { if (P.n === 'rodar') con(CX, PIE - 15, P.t * TAU, () => { c.translate(-CX, 15 - PIE); bipedo(P, fFrijol(1)); }, 0.86, 0.86); else bipedo(P, fFrijol(1)); if (P.n === 'comer') con(CX + 1, PIE - 13 + P.s2, 0.1 * P.s, () => { const r = ruta((p) => { p.moveTo(-6, 0); p.arc(0, 0, 6, PI, 0, true); p.closePath(); }); pinta(r, '#ff5a6e'); trazo([[-5.4, 0.6], [-3.6, 4.6], [0, 5.4]], '#3fae4a', 1.2); trazo([[0, 5.4], [3.6, 4.6], [5.4, 0.6]], '#3fae4a', 1.2); for (const x of [-2.6, 0, 2.6]) lunar(x, 2, 0.45, pal.o, 0.8); }); },
    pos: { comer: (P) => { P.bi = P.bd = [0.7, -1.7]; P.boca = P.s2 > 0 ? 'o' : 'normal'; }, rodar: (P) => { P.bi = P.bd = [0.4, -0.6]; P.boca = 'feliz'; }, bailar: (P) => { P.bi = P.bd = [0.5, -1.6]; P.inc = 0.14 * P.s; P.ic = 0.2 * P.s; P.by = 0; P.boca = 'normal'; P.pi = P.pd = [0, 0]; }, caminar: (P) => { P.bi = P.bd = [0.35, 0.1]; P.inc = 0.09 * P.s; }, zoom: (P) => { P.boca = 'normal'; }, ronronear: (P) => { P.boca = 'normal'; } } });

  // ── nuevas: memes ──
  // Dogo: shiba normal que al tocarlo se pone musculoso
  const caraDogo = (P) => { tope(0, -19.6);
    for (const l of [-1, 1]) { pinta(blob([l * 4, -15], [l * 9.6, -27], [l * 12, -12]), pal.f, { s: 0.7 }); lunar(l * 8.8, -17.6, 1.3, '#f3b7a5', 2.4); }
    const h = blob([-13.4, -3], [-11.6, -18], [0, -20], [11.6, -18], [13.4, -3], [0, 2.6]); pinta(h, pal.f);
    dentro(h, () => { c.fillStyle = pal.l; c.fill(blob([-15, -8], [-7, -8.6], [-3, -7], [0, -9.4], [3, -7], [7, -8.6], [15, -8], [12, 6], [-12, 6])); lunar(-4.6, -13.6, 1.7, pal.l, 1); lunar(4.6, -13.6, 1.7, pal.l, 1); });
    ojos(P, 4.9, -9.4, { r: 1.7, ry: 1.9, rubor: 1 }); pinta(blob([-2.6, -7], [2.6, -7], [0, -3]), '#2a1b2e', { s: 0, b: 0.4 }); boca(P.boca === 'normal' ? { boca: 'gato' } : P, 0, -3.4, 3);
  };
  def('dogo', { nombre: 'Dogo', clic: 'musculoso', extras: ['wow', 'bonk', 'bailar'], poses: { bonk: { n: 14, fps: 14 }, musculoso: { n: 14, fps: 12 }, wow: { n: 16, fps: 10 } }, caja: [6, 12, 42, 50],
    variantes: { shiba: { f: '#e9a85b', s: '#bd7836', l: '#fff3e0' }, negro: { f: '#4a4350', s: '#2f2a35', l: '#f3d9b8' }, crema: { f: '#f2dcb6', s: '#cfa97a', l: '#fffaf0' } },
    frases: { clic: ['MUCHO MÚSCULO', 'Dogo fuerte.', 'Wow.', 'Muy guau.'], caricia: ['Muy cariño. Wow.', 'Tal mimo.'], enojo: ['Muy enojo.'], mareo: ['Mucha vuelta…', 'Wow… no.'], despertar: ['Muy sueño.', '¿Qué? ¿Croquetas?'], agarrar: ['Muy alto. Mucho miedo.', 'Wow, vuelo.'] },
    consejos: ['Mucho guardado. Tal copia. Wow.', 'Muy agua. Toma.', 'Tanto juego, poco sueño.'],
    dibuja: (P) => {
      if (P.n === 'bonk') c.translate(-4, 0);
      if (P.n === 'musculoso') return bipedo(P, { pier: 9, sep: 4.4, gp: 5, cPier: pal.f, cPie: pal.l, hom: [-14, 10], L1: 6, L2: 6.4, gb: 5.8, cManga: pal.f, cMano: pal.l, mano: 3, cuello: -16.4, brazosBajoCabeza: 1, cabeza: (Q) => con(0, 0, 0, () => caraDogo(Q), 0.72, 0.72),
        cuerpo: () => { const t = blob([-12, -18], [12, -18], [13.4, -11], [6.4, -3], [6, 2], [-6, 2], [-6.4, -3], [-13.4, -11]); pinta(t, pal.f, { s: 1.8 }); dentro(t, () => { lunar(0, -5, 6, pal.l, 9); }); trazo([[-9, -10.6], [-4.4, -7.6], [0, -10.4]], pal.s, 1); trazo([[0, -10.4], [4.4, -7.6], [9, -10.6]], pal.s, 1); trazo([[0, -15], [0, 0]], pal.s, 0.7); for (const y of [-5, -2.4]) trazo([[-3.4, y], [3.4, y]], pal.s, 0.6); } });
      cuadrupedo(P, { alto: 9, cuello: 10, gp: 4.6, c: pal.f, cPata: pal.l, panza: pal.l, cola: (x, y, Q, s) => { x -= s ? 1 : 0; const k = Q.k * 1.2; pinta(el(x - 1.5 + k, y - (s ? 7 : 8), 5, 5), pal.f); trazo([[x + 1 + k, y - (s ? 5 : 6)], [x - 3 + k, y - (s ? 4 : 5)], [x - 3 + k, y - (s ? 8 : 9)]], pal.l, 1.8); }, cabeza: caraDogo });
      if (P.n === 'bonk') { const g = P.golpe; con(35 - g * 0.5, 31 + g * 7, -0.35 + g * 1.75, () => { pinta(blob([-1.1, 4], [1.1, 4], [1.2, -4], [2.6, -14], [0, -18], [-2.6, -14], [-1.2, -4]), '#d79a55', { s: 0.8 }); trazo([[-1, 2.4], [1, 1.6]], '#7a4a25', 0.7); }, 0.85, 0.85); if (g > 0.8) texto('BONK', 34, 5, 7.4, '#ffd166'); }
      if (P.n === 'wow') [['WOW', 9, 12, '#ff5c8a'], ['MUY REX', 33, 1, '#4cc9f0'], ['TAL', 9, 20, '#7ee787']].forEach((q, i) => { c.globalAlpha = max(0, sin(((P.t + i / 3) % 1) * PI)); texto(q[0], q[1], q[2], 6, q[3]); c.globalAlpha = 1; });
    },
    pos: { bonk: (P) => { P.golpe = P.t < 0.35 ? 0 : P.t < 0.5 ? (P.t - 0.35) / 0.15 : P.t < 0.8 ? 1 : (1 - P.t) / 0.2; P.ojos = 'serios'; P.boca = 'plana'; P.hy = P.golpe; P.ic = 0.08 * P.golpe; }, dormir: (P) => { P.ojos = 'dormidos'; }, musculoso: (P) => { P.bi = P.bd = [1.6, 1.7 + 0.12 * P.s2]; P.sx = 1 + 0.03 * P.s2; P.ojos = 'serios'; P.boca = 'plana'; }, wow: (P) => { P.n = 'wow'; P.ic = 0.1 * P.s; } } });

  // Popo: el gato que abre la bocota
  def('popo', { nombre: 'Popo', clic: 'pop', extras: ['bongos', 'pop', 'bailar'], poses: { pop: { n: 4, fps: 10 }, bongos: { n: 8, fps: 14 } }, caja: [8, 10, 40, 50],
    pos: { bongos: (P) => { P.sent = 1; P.bi = [1.1 + 0.5 * P.s, -0.9]; P.bd = [1.1 - 0.5 * P.s, -0.9]; P.ic = 0.05 * P.s; P.boca = P.s > 0.3 ? 'o' : 'normal'; }, bailar: (P) => { P.boca = P.s2 > 0 ? 'grito' : 'normal'; P.ojos = 'abiertos'; }, celebrar: (P) => { P.boca = P.s2 > 0 ? 'grito' : 'feliz'; }, dormir: (P) => { P.boca = P.s > 0.4 ? 'grito' : 'normal'; } },
    encima: (P) => { if (P.n !== 'bongos') return; for (const l of [-1, 1]) { const x = CX + l * 7, h = l * P.s > 0.3 ? 0.7 : 0; pinta(blob([x - 7, PIE - 9 + h], [x + 7, PIE - 9 + h], [x + 5, PIE + 0.6], [x - 5, PIE + 0.6]), '#c0482f'); pinta(el(x, PIE - 7.6 + h, 6, 2), '#f6ead2', { s: 0.5 }); pinta(el(x + l * 0.6, PIE - (l * P.s > 0 ? 8 : 12.5), 2.4, 1.9), pal.s, { s: 0.5 }); } notas(P, 40, 20); },
    variantes: { siames: { f: '#efe6da', s: '#7a6a62', l: '#fffaf2' }, gris: { f: '#aab2c0', s: '#5e6675', l: '#eef2f8' }, naranja: { f: '#f4a259', s: '#b9612a', l: '#fff1dc' } },
    frases: { clic: ['POP', 'POP POP', 'P O P', '¡Pop!'], caricia: ['pop… ♥', 'Prrr-pop'], enojo: ['¡¡POP!!'], mareo: ['p…o…p'], despertar: ['¿pop?', '*bosteza* pop'], agarrar: ['¡POOOP!', '¡Pop! ¡Bájame!'] },
    consejos: ['Pop: guarda la partida.', 'Pop pop: descansa los ojos.', 'Pop: toma agua.'],
    dibuja: (P) => bipedo(P, { pier: 4.5, sep: 4, gp: 4, cPier: pal.f, cPie: pal.s, hom: [-8, 5.4], L1: 3.6, L2: 3.6, gb: 3.4, cManga: pal.f, cMano: pal.s, mano: 2, cuello: -8.6, brazosBajoCabeza: 1,
      detras: (Q) => tubo([[5, -2], [15, -1], [14 + Q.k * 2, -12]], 3.2, pal.s), cuerpo: () => { const b = blob([-6, -11], [6, -11], [8.6, 2], [0, 3.4], [-8.6, 2]); pinta(b, pal.f); dentro(b, () => lunar(0, -2, 4.4, pal.l, 5)); },
      cabeza: (Q) => { tope(0, -20.8);
        orejaGato(-8, -1, pal.s); orejaGato(8, 1, pal.s); const h = blob([-14.6, -2], [-14, -19], [0, -21.5], [14, -19], [14.6, -2], [0, 3]); pinta(h, pal.f);
        dentro(h, () => { c.globalAlpha = 0.3; lunar(0, -5, 8.4, pal.s, 7.4); c.globalAlpha = 1; }); const g = Q.n === 'pop' && Q.t < 0.5 || Q.boca === 'grito';
        ojos(Q, 7, -11.4, { r: 2.1, ry: 2.3, iris: '#6cc7ff', rubor: 1 }); bigotes(-6, 7.4); pinta(blob([-1.6, -8.8], [1.6, -8.8], [0, -6.4]), '#e88a9b', { s: 0, borde: 0 });
        if (g) { const m = el(0, -1.8, 5.4, 5.2); pinta(m, '#4a1226', { s: 0 }); dentro(m, () => { lunar(0, 2.2, 3.8, '#ff7d95', 2.8); lunar(0, -5.6, 3, 'rgba(0,0,0,.35)', 3); }); pinta(poli([-3.6, -6], [-2.2, -6.5], [-2.7, -4.4]), '#fff', { borde: 0, s: 0 }); pinta(poli([3.6, -6], [2.2, -6.5], [2.7, -4.4]), '#fff', { borde: 0, s: 0 }); }
        else boca(Q.boca === 'normal' ? { boca: 'gato' } : Q, 0, -6, 3);
      } }) });

  // Bananín: gato disfrazado de banana que llora
  def('banano', { nombre: 'Bananín', clic: 'llorar', extras: ['bailar', 'llorar', 'resbalar'], poses: { llorar: { n: 12, fps: 12 }, resbalar: { n: 20, fps: 12 } }, caja: [11, 6, 37, 50],
    variantes: { madura: { f: '#ffd93b', s: '#d9a514', l: '#fff3a8', g: '#f0ede8' }, verde: { f: '#b6d94c', s: '#7fa32a', l: '#e6f5ae', g: '#f4a259' }, pasada: { f: '#d9a441', s: '#7a4f1e', l: '#f0d08a', g: '#6f7a8f' } },
    frases: { clic: ['¡BUAAA!', '*llora en banana*', 'Snif…', '¿Por qué soy fruta?'], caricia: ['Snif… gracias', 'Ya no lloro… tanto'], enojo: ['¡BUAAAA!'], mareo: ['Me hice batido…'], despertar: ['¿Ya maduré?', 'Snif… buenos días'], agarrar: ['¡No me peles!', '¡BUAAA!'] },
    consejos: ['Snif… haz copia del guardado…', 'Come fruta. Pero a mí no.', 'Si algo falla, llora un poquito y reintenta.'],
    dibuja: (P) => { const e = P.caida || 0; c.translate(17 * e, PIE * 0.2 * e); c.scale(1 - 0.2 * e, 1 - 0.2 * e); bipedo(P, { pier: 4.5, sep: 3.6, gp: 3.6, cPier: pal.g, cPie: pal.g, hom: [-11, 9], L1: 3.8, L2: 3.6, gb: 3.2, cManga: pal.g, cMano: pal.g, mano: 1.9,
      cuerpo: (Q) => { tope(3, -39.5);
        const o = Q.s * 0.5; pinta(blob([-1, -38], [3 + o, -44], [6 + o, -42], [5, -36]), pal.s); const b = blob([-10, 3.4], [-13, -14], [-8, -32], [2, -41], [7, -36], [10.4, -24], [12.6, -10], [8, 3.4]); pinta(b, pal.f, { s: 2, b: 0.9 });
        dentro(b, () => { trazo([[-7, 2], [-9, -18], [0, -36]], pal.s, 0.7); trazo([[8.6, 2], [10.4, -18], [3.6, -36]], pal.s, 0.7); for (const q of [[-5, -3, 0.9], [6, -5, 0.7], [3, -31, 0.7], [-3, 0, 0.5]]) lunar(q[0], q[1], q[2], pal.s, q[2] * 1.5); });
        con(Q.hx * 0.5, Q.hy * 0.5, 0, () => {
          const h = el(0.4, -18, 8.8, 8.4); pinta(h, pal.g, { s: 1 }); const ll = Q.n === 'llorar'; dentro(h, () => { lunar(0.4, -13, 5, '#fff', 3.6); });
          ojos(Q, 4, -19.4, { cx: 0.4, r: 1.9, ry: 2.3, iris: '#7ba7c9', rubor: 1 }); pinta(blob([-1, -17.2], [1.8, -17.2], [0.4, -15.2]), '#ff8fab', { s: 0, borde: 0 }); boca(Q.boca === 'normal' ? { boca: 'triste' } : Q, 0.4, -14, ll ? 3.4 : 2.4);
          if (ll) for (const l of [-1, 1]) { trazo([[0.4 + l * 4.4, -17.4], [0.4 + l * 5.6, -14], [0.4 + l * 5.8, -10]], '#7fd0ff', 1.9); for (const i of [0, 0.5]) { const f = (Q.t * 2 + i) % 1; lunar(0.4 + l * (6 + f * 6), -14 + f * f * 13, 0.9, '#7fd0ff', 1.2); } }
        });
      } }); },
    encima: (P) => { if (P.n === 'resbalar' && P.t > 0.15) con(39, PIE, 0, () => { pinta(blob([-1, -4], [1, -4], [6, 0.4], [1, -0.8], [0, 0.6], [-1, -0.8], [-6, 0.4]), '#ffd93b', { s: 0.6 }); }); },
    pos: { resbalar: (P) => { const e = P.t < 0.25 ? P.t * 4 : P.t < 0.8 ? 1 : (1 - P.t) * 5; P.caida = e; P.inc = -1.35 * e; P.by = -6.5 * e - 7 * sin(min(1, P.t * 4) * PI); P.bi = P.bd = [2.2, 0.3]; P.pi = P.pd = [9 * e, -6 * e]; P.ojos = P.t < 0.25 ? 'sorpresa' : 'mareados'; P.boca = P.t < 0.25 ? 'grito' : 'onda'; },
      bailar: (P) => { P.inc = 0.18 * P.s; P.bi = [1.5, 1.5 * P.s2]; P.bd = [1.5, -1.5 * P.s2]; P.ojos = 'tristes'; P.boca = 'triste'; }, quieto: (P) => { P.ojos = 'tristes'; }, caminar: (P) => { P.ojos = 'tristes'; P.hy = 1; P.bi = P.bd = [0.15, 0.1]; }, llorar: (P) => { P.ojos = 'apretados'; P.boca = 'grito'; P.hy = 0.5 * P.s2; P.bi = P.bd = [0.7, 0.9 + 0.3 * P.s2]; } } });

  // Capi: capibara zen con mandarina en la cabeza
  const caraCapi = (P) => { tope(-2, -24.4);
    for (const x of [-7.5, 3]) pinta(el(x, -15.4, 2.4, 2.6), pal.s, { s: 0.4 });
    const h = blob([-11, -1], [-12, -16], [0, -17.6], [9, -15], [13.4, -11], [13.6, 0], [4, 2.8]); pinta(h, pal.f); dentro(h, () => { c.globalAlpha = 0.75; c.fillStyle = pal.s; c.fill(blob([5, -11.6], [15, -13], [16, 2], [7, 1], [4.4, -5])); c.globalAlpha = 1; });
    for (const x of [8.4, 11.4]) lunar(x, -8.4, 0.7, pal.o, 1); const Q = Object.assign({}, P, { ojos: P.ojos === 'abiertos' ? 'serios' : P.ojos });
    ojos(Q, 4.6, -9.6, { cx: -1.6, r: 1.6, ry: 1.7, parpado: pal.f, rubor: 1 }); boca(P.boca === 'normal' ? { boca: 'plana' } : P, 9, -3, 2.8);
    if (P.n === 'relax') { for (const x of [-9.4, -0.6]) pinta(rr(x, -11.8, 6.8, 4, 1.4), '#15131c', { s: 0 }); trazo([[-3, -11], [0, -11]], pal.o, 1.2); const b = P.t * 7; trazo([[-8.6 + b * 0.6, -11], [-9.2 + b * 0.6, -8.8]], '#fff', 0.7); }
    con(-2 + P.s * 0.3, -21, -P.ic * 1.5, () => { pinta(el(0, 0, 4.4, 4), '#ff9a2e'); for (const q of [[-1.6, 1], [1.2, 1.7], [0.4, -0.6]]) lunar(q[0], q[1], 0.3, '#d9730f'); pinta(blob([0, -3.6], [2.4, -7], [5, -5], [2, -3.2]), '#5fb84a', { s: 0.4 }); });
  };
  def('capi', { nombre: 'Capi', clic: 'relax', extras: ['bano', 'relax', 'mascar'], sinEnojo: true,
    encima: (P) => { if (P.n === 'mascar') con(44.4, 30.6 + P.hy, 0.3 + 0.15 * P.s2, () => { for (const a of [-0.3, 0.1, 0.5]) trazo([[0, 0], [2, 1 + a * 4], [3.6, 3 + a * 6]], a > 0.4 ? '#3f8a35' : '#6cc257', 1.1); }); },
    poses: { mascar: { n: 10, fps: 9 }, relax: { n: 14, fps: 10 }, bano: { n: 20, fps: 8 } }, caja: [5, 14, 44, 50],
    variantes: { cafe: { f: '#b98352', s: '#86572f', l: '#d9ac7c' }, oscura: { f: '#8a6248', s: '#5c3d2a', l: '#b58a6c' }, dorada: { f: '#d9a860', s: '#a67433', l: '#f3d49b' } },
    frases: { clic: ['Todo bien.', 'Ok, llego.', 'Tranqui.', 'Paz.'], caricia: ['Paz total.', 'Mmm… sí.'], enojo: ['No me altero.'], mareo: ['Gira… y está bien.'], despertar: ['Sigo zen.', 'Dormí 14 horas. Poquito.'], agarrar: ['Ok.', 'Volando voy.'] },
    consejos: ['Respira. Guarda. Sigue.', 'Un baño caliente lo arregla todo.', 'Sin afán: haz copia primero.'],
    dibuja: (P) => {
      if (P.n === 'bano') { con(CX - 2, PIE - 13 + P.s * 0.6, 0, () => caraCapi(P)); const t = blob([2, PIE - 15], [46, PIE - 15], [42, PIE + 0.6], [6, PIE + 0.6]); pinta(el(CX, PIE - 12.6, 19, 3), '#8fdcf5', { s: 0, b: 0 }); con(CX - 2, PIE - 13 + P.s * 0.6, 0, () => dentro(rr(-20, -40, 40, 40, 1), () => caraCapi(P))); pinta(rr(4.6, PIE - 12, 38.8, 12, 3), '#a56b3c'); dentro(t, () => { for (let x = 9; x < 44; x += 5.6) trazo([[x, PIE - 12], [x, PIE]], '#7a4a25', 0.7); }); trazo([[5, PIE - 4], [43, PIE - 4]], '#d8b26a', 1.4); for (let i = 0; i < 3; i++) { const f = (P.t + i / 3) % 1; c.globalAlpha = 0.6 * sin(f * PI); trazo([[8 + i * 15, PIE - 17 - f * 10], [10 + i * 15 + P.s, PIE - 20 - f * 10], [8 + i * 15, PIE - 23 - f * 10]], '#fff', 1.2); } c.globalAlpha = 1; return; }
      cuadrupedo(P, { alto: 7, cuello: 8, gp: 4.6, c: pal.f, cPata: pal.s, panza: pal.l, cabeza: caraCapi, lomo: (Q, x, y) => { for (const i of [-1, 0, 1]) trazo([[x + i * 4.4, y], [x + i * 4.4 + 1.6, y + 0.7]], pal.s, 0.7); } });
    },
    pos: { mascar: (P) => { P.boca = P.s > 0 ? 'o' : 'normal'; P.hy = 0.5 * P.s; }, bailar: (P) => { P.by = 0; P.inc = 0; P.hx = 0; P.ic = 0.12 * P.s; P.hy = abs(P.s); P.ojos = 'dormidos'; P.boca = 'normal'; }, celebrar: (P) => { P.by = 0; P.ojos = 'felices'; P.boca = 'normal'; }, bano: (P) => { P.ojos = 'dormidos'; }, relax: (P) => { P.boca = 'normal'; P.ic = 0.04 * P.s2; }, cayendo: (P) => { P.ojos = 'abiertos'; P.boca = 'normal'; }, colgando: (P) => { P.ojos = 'abiertos'; P.boca = 'normal'; }, sorpresa: (P) => { P.ojos = 'abiertos'; P.boca = 'normal'; } } });

  // Moái: la piedra que juzga
  def('moai', { nombre: 'Moái', clic: 'sospecha', extras: ['girar', 'hundirse', 'bailar'], sinEnojo: true, poses: { hundirse: { n: 24, fps: 10 }, sospecha: { n: 14, fps: 14 }, girar: { n: 14, fps: 14 } }, caja: [12, 9, 36, 50],
    variantes: { piedra: { f: '#9a9fa8', s: '#6b707c', l: '#c5c9d1' }, musgo: { f: '#8c9a80', s: '#5f6e57', l: '#b9c6ab' }, oro: { f: '#e8bf4a', s: '#a97f1c', l: '#fff0ad' } },
    frases: { clic: ['🗿', '…', 'Hmm.', 'Interesante.', '*boom*'], caricia: ['…🗿', 'Tibio.'], enojo: ['🗿🗿🗿'], mareo: ['La piedra rueda.'], despertar: ['Siempre estuve despierto.', '🗿'], agarrar: ['Peso 14 toneladas.', '…'] },
    consejos: ['Las piedras guardan. Tú también.', '🗿 Haz copia.', 'Llevo mil años aquí. Tú descansa.'],
    dibuja: (P) => {
      const gi = P.n === 'girar' ? cos(P.t * TAU) : 1, cara = P.n !== 'girar' || gi > 0;
      const brincos = P.n === 'caminar' ? P.s * 0.1 : P.inc;
      con(CX, PIE + P.by, brincos + P.ic * 0.3, () => { tope(0, -40);
        const h = ruta((p) => { p.moveTo(-9, 0); p.lineTo(-9.6, -9); p.lineTo(-11, -20); p.lineTo(-10, -36); p.quadraticCurveTo(-8.6, -40, 0, -40); p.quadraticCurveTo(8.6, -40, 10, -36); p.lineTo(11.4, -20); p.lineTo(10.4, -9); p.lineTo(9.6, 0); p.closePath(); });
        for (const l of [-1, 1]) pinta(rr(l * 11 - 1.6, -28, 3.2, 13, 1.4), pal.s, { s: 0.6 }); pinta(h, pal.f, { s: 2.6, b: 1.1 });
        dentro(h, () => {
          for (const q of [[-7, -36, 0.8], [6, -34, 0.6], [7.6, -6, 0.9], [-7.4, -10, 0.6], [-2, -3, 0.7], [4, -38, 0.5]]) lunar(q[0], q[1], q[2], pal.s, q[2] * 0.7); if (!cara) return;
          const c2 = P.hx * 0.8; c.fillStyle = pal.s; c.fill(blob([-10 + c2, -31], [0, -33], [10 + c2, -31], [9 + c2, -24.6], [2.6, -25], [-2.6, -25], [-9 + c2, -24.6]));
          const sus = P.n === 'sospecha' ? min(1, P.t * 4) : 0; tubo([[-9 + c2, -30.6 + sus], [0, -31.4], [-0.6 + c2, -30]].slice(0, 2), 2.4, pal.f); tubo([[0.6, -31.4], [9 + c2, -30.6 - sus * 3.6]], 2.4, pal.f);
          if (/felices|dormidos|parpadeo|apretados|mareados|sorpresa|tristes/.test(P.ojos)) ojos(P, 5, -26.6, { r: 1.7, ry: 1.7 }); else for (const l of [-1, 1]) { lunar(l * 5 + c2, -26.6, 2.6, '#23212b', 1.5); lunar(l * 5 + c2 + 0.7, -26.6 + (P.mv || 0) * 0.4, 0.7, '#fff'); }
          pinta(blob([-1.8, -31], [1.8, -31], [2.6, -20], [4.6, -14], [0, -12.4], [-4.6, -14], [-2.6, -20]), pal.f, { s: 1.2, b: 0.8 }); lunar(-2, -14.4, 0.8, pal.o, 0.5); lunar(2, -14.4, 0.8, pal.o, 0.5);
          if (/feliz|grito|^o$/.test(P.boca)) boca(P, 0, -8.6, 4); else { tubo([[-5, -8.6], [0, -9.8], [5, -8.6]], 1.6, pal.f); tubo([[-4.4, -6.4], [0, -5.6], [4.4, -6.4]], 1.8, pal.f); }
        });
      }, P.sx * (abs(gi) < 0.12 ? 0.12 : abs(gi)), P.sy);
      if (P.n === 'sospecha' && P.t < 0.5) { c.globalAlpha = 1 - P.t * 2; c.strokeStyle = '#fff'; c.lineWidth = 0.8; for (const r of [14, 19]) { c.beginPath(); c.arc(CX, 26, r + P.t * 12, 0, TAU); c.stroke(); } c.globalAlpha = 1; }
    },
    pos: { hundirse: (P) => { const e = P.t < 0.3 ? P.t / 0.3 : P.t < 0.6 ? 1 : P.t < 0.75 ? 0.62 : (1 - P.t) * 2.48; P.by = 46 * e; P.hx = P.t > 0.6 && P.t < 0.75 ? 1.6 * P.s2 : 0; P.ceja = 1; }, bailar: (P) => { P.by = -abs(P.s2) * 3; P.inc = 0.16 * P.s; P.ic = 0; P.ojos = 'abiertos'; P.boca = 'normal'; }, celebrar: (P) => { P.ojos = 'abiertos'; P.boca = 'normal'; }, sospecha: (P) => { const e = max(0, 1 - P.t * 3); P.sx = P.sy = 1 + 0.1 * e; P.hx = 0.4 * sin(P.t * 60) * e; }, caminar: (P) => { P.by = -abs(P.s) * 2; }, sentado: (P) => { P.sy = 1; } } });

  // Cuac: pato adorable con cuchillo (de mantequilla)
  def('pato', { nombre: 'Cuac', clic: 'cuchillo', extras: ['nadar', 'bailar', 'graznar', 'cuchillo'], agua: 'nadar', encima: (P) => { if (P.n === 'nadar') { charco(P, PIE - 5); for (const i of [-1, 1]) trazo([[CX + i * 9 - 3, PIE - 6.4], [CX + i * 9, PIE - 7.6], [CX + i * 9 + 3, PIE - 6.4]], '#d9f5ff', 0.7); } }, poses: { nadar: { n: 16, fps: 9 }, cuchillo: { n: 12, fps: 12 }, graznar: { n: 8, fps: 10 } }, caja: [8, 14, 42, 50],
    variantes: { blanco: { f: '#fbfaf5', s: '#cfcabd', l: '#ffffff' }, amarillo: { f: '#ffdf4f', s: '#d9ab1f', l: '#fff3ae' }, negro: { f: '#4b4a5c', s: '#2f2e3b', l: '#7a7990' } },
    frases: { clic: ['CUAC.', 'Dame pan.', '¿Tienes uvas?', 'Tengo un cuchillo.'], caricia: ['cuac ♥', 'Te perdono la vida.'], enojo: ['¡CUAC CUAC CUAC!'], mareo: ['cu…ac…'], despertar: ['¿Quién fue?', '¡CUAC!'], agarrar: ['¡SUELTA O CUAC!', '¡CUAAAC!'] },
    consejos: ['Haz copia del guardado. O cuac.', 'Paz. Pero ten la mantequilla lista.', 'Estírate como un pato: así.'],
    dibuja: (P) => bipedo(P, { pier: 6, sep: 3.4, gp: 1.8, cPier: '#ff9a2e', hom: [-9, 9.4],
      pie: (x, y) => pinta(blob([x - 1.6, y - 2], [x + 1, y - 2.4], [x + 5.4, y - 0.4], [x + 4, y + 0.4], [x - 2.4, y + 0.3]), '#ff9a2e', { s: 0.5 }), pieSent: (x, y) => pinta(el(x, y - 1.2, 3, 1.6), '#ff9a2e', { s: 0.5 }), cuello: -13,
      cuerpo: (Q) => {
        pinta(blob([-10, -9], [-17, -15 + Q.k], [-14, -5], [-8, -2]), pal.f, { s: 0.7 }); const b = blob([-13, -3], [-11, -13], [2, -16], [11, -13], [12, 0], [0, 3.6]); pinta(b, pal.f, { s: 1.8 });
        const al = min(1.9, max(0, Q.bi[0] - 0.3)); con(-3, -9, al * 0.75, () => { pinta(blob([-1, -4], [4, -3], [3, 3.6], [-9, 4], [-10, -0.6]), pal.f, { s: 0.9 }); trazo([[-7, 1.4], [-3, 2.2]], pal.s, 0.7); });
      },
      cabeza: (Q) => con(4, 0, 0, () => { tope(0, -17.6);
        const h = blob([-9.6, 1], [-10, -15], [0, -19], [10, -15], [9.6, 1], [0, 4]); pinta(h, pal.f); trazo([[-1, -16.6], [-3, -20.6], [-0.6, -21 + Q.s * 0.5]], pal.o, 1.2);
        ojos(Q, 4.4, -8.6, { cx: 1, r: 1.6, ry: 2, rubor: 1 }); const ab = /feliz|grito|^o$/.test(Q.boca) || Q.n === 'graznar' && Q.s > 0; if (ab) pinta(blob([-1, -4], [9, -4.4], [8, 0.6], [0, 0.4]), '#d9601a', { s: 0 }); pinta(blob([-3, -4.6], [2, -8], [13, -4.8], [8, -2.4], [0, -2]), '#ff9a2e', { s: 0.7 }); lunar(3, -5.2, 0.4, '#b4560e'); lunar(5, -5.2, 0.4, '#b4560e');
      }),
      delante: (Q) => { if (Q.n !== 'cuchillo') return; con(14.5, -7, 0.35 + 0.18 * Q.s2, () => { pinta(blob([-1.6, 3], [1.6, 3], [1.4, -1], [-1.4, -1]), '#7a4a25', { s: 0.4 }); pinta(ruta((p) => { p.moveTo(-1.5, -1); p.lineTo(-1.5, -12); p.quadraticCurveTo(2.4, -9.6, 1.7, -1); p.closePath(); }), '#dfe6ee', { s: 0.8 }); const f = Q.t % 0.5 * 2; lunar(-0.4, -2.6 - f * 7, 0.7 * sin(f * PI), '#fff', 1.6); }); con(10.4, -4.6, -0.5 + 0.1 * Q.s2, () => pinta(blob([-3, -2.6], [3, -2.4], [6, 1], [0, 3], [-4, 1.6]), pal.f, { s: 0.7 })); } }),
    pos: { nadar: (P) => { P.sent = 1; P.by = 0.8 * P.s; P.inc = 0.04 * P.k; P.ojos = P.t < 0.5 ? 'felices' : 'abiertos'; }, caminar: (P) => { P.inc = 0.16 * P.s; P.ic = -0.12 * P.s; P.bi = [0.3, 0]; }, bailar: (P) => { P.bi = [1.3 + P.s2, 0]; P.inc = 0.15 * P.s; P.hx = 2 * P.s2; }, enojado: (P) => { P.bi = [1.8 + 0.4 * P.s2, 0]; P.boca = 'grito'; }, cuchillo: (P) => { P.ojos = 'serios'; P.bi = [1.1, 0]; P.boca = 'plana'; }, graznar: (P) => { P.bi = [1.6 + P.s * 0.5, 0]; P.ojos = 'apretados'; P.hy = -abs(P.s); } } });

  // Tibu: tiburón con tenis
  const tenis = (x, y, l = 1, rot = 0) => con(x, y, rot, () => { pinta(blob([-3, -4], [0.6, -4.6], [2.6, -2.8], [5, -1.8], [4.8, 0], [-3.2, 0]), pal.a, { s: 0.5 }); pinta(rr(-3.2, -1.1, 8.2, 1.4, 0.7), '#fff', { s: 0.4 }); trazo([[0.4, -3.2], [1.8, -2.6]], '#fff', 0.5); trazo([[1.4, -3.8], [2.7, -2.9]], '#fff', 0.5); });
  def('tibu', { nombre: 'Tibu', clic: 'correr', extras: ['aleta', 'bailar', 'correr'], agua: 'aleta', encima: (P) => P.n === 'aleta' && charco(P, PIE - 4), poses: { aleta: { n: 28, fps: 11 }, correr: { n: 8, fps: 16 } }, caja: [6, 10, 42, 50],
    variantes: { azul: { f: '#6d9fd1', s: '#46709c', l: '#f2f7fb' }, gris: { f: '#8c97a6', s: '#5f6a79', l: '#eef1f5' }, rosa: { f: '#f29bc0', s: '#bd6189', l: '#fff0f6' } },
    frases: { clic: ['¡Tenis nuevos!', '¡A correr!', 'Chomp chomp.', 'No nado: troto.'], caricia: ['Soy un pez bueno.', 'Chomp… ♥'], enojo: ['¡No me pises los tenis!'], mareo: ['Agua… necesito agua…'], despertar: ['¿Marea alta?', 'Soñé con atún.'], agarrar: ['¡Mis tenis!', '¡Al agua no!'] },
    consejos: ['Amárrate los tenis y haz copia.', 'Corre un rato: tus piernas lo piden.', 'Hidrátate como pez.'],
    dibuja: (P) => bipedo(P, { pier: 9, sep: 4.4, gp: 3, cPier: pal.f, hom: [-12, 11], pie: (x, y, l, Q) => tenis(x, y, l, Q.n === 'correr' ? 0.15 : 0), pieSent: (x, y) => tenis(x, y),
      detras: (Q) => { const k = Q.k * 2; tubo([[-9, -8], [-14, -9], [-16, -13]], 4, pal.f); pinta(blob([-13, -12], [-22 - k * 0.3, -24 + k], [-17, -14], [-21, -5 + k], [-14, -8]), pal.f); pinta(blob([-7, -28], [-9, -42], [5, -30]), pal.f); },
      cuerpo: (Q) => { tope(2, -31);
        const b = blob([-13, 1], [-14, -18], [-5, -33], [7, -33], [20, -21], [15, -9], [12, 2], [0, 5]); pinta(b, pal.f, { s: 1.9 }); dentro(b, () => { c.fillStyle = pal.l; c.fill(blob([-8, 6], [-6, -9], [6, -14], [22, -19], [18, 6])); });
        for (const i of [0, 1, 2]) trazo([[-6 + i * 2, -18], [-7.4 + i * 2, -15], [-6 + i * 2, -12.4]], pal.s, 0.8);
        const an = min(2, Q.bi[0]); con(-4, -9, 0.4 - an * 0.9, () => pinta(blob([-1, -2], [2.6, -1], [-2, 9], [-7, 10]), pal.f, { s: 0.8 })); con(10, -8, -0.4 + min(2, Q.bd[0]) * -0.5, () => pinta(blob([-2, -2], [2, -2], [6, 8], [2, 8]), pal.f, { s: 0.8 }));
        con(Q.hx * 0.6, Q.hy * 0.6, 0, () => { ojos(Q, 3.8, -23, { cx: 7, r: 1.7, ry: 2.1, rubor: 0 }); trazo([[15, -23.6], [15.8, -23]], pal.s, 0.8);
          const ab = /feliz|grito|^o$/.test(Q.boca), m = ab ? blob([-0.6, -16.4], [8, -17.6], [16.6, -18.6], [12, -8.4], [4, -9]) : blob([-0.6, -16], [8, -15.6], [16, -18.4], [11, -12], [4, -12.4]); pinta(m, '#6b1f35', { s: 0, b: 0 }); dentro(m, () => { if (ab) lunar(8, -9.6, 4, '#ff7d95', 2); for (let i = 0; i < 6; i++) { const x = 0.6 + i * 2.5; pinta(poli([x, -17.6 - i * 0.12], [x + 2.5, -17.8 - i * 0.12], [x + 1.2, ab ? -13.2 : -13.6]), '#fff', { borde: 0, s: 0, b: 0 }); } }); });
      } }),
    pos: { aleta: (P) => { const sal = P.t > 0.72 ? sin((P.t - 0.72) / 0.28 * PI) : 0; P.sent = 1; P.by = 25 - 21 * sal; P.hx = 0; P.inc = 0.08 * sin(P.t * TAU * 3) * (1 - sal); P.boca = sal > 0.3 ? 'grito' : 'normal'; }, bailar: (P) => { P.pi = [3 * P.s2, -max(0, P.s2) * 3]; P.pd = [-3 * P.s2, -max(0, -P.s2) * 3]; P.inc = 0.1 * P.s; }, correr: (P) => { Object.assign(P, postura('caminar', P.t)); P.n = 'correr'; P.pi = P.pi.map((v) => v * 1.7); P.pd = P.pd.map((v) => v * 1.7); P.inc = 0.12; P.boca = 'feliz'; } } });

  // Huesos: esqueleto bailarín
  def('huesos', { nombre: 'Huesos', clic: 'desarmar', extras: ['bailar', 'trompeta', 'xilofono'], encima: (P) => (P.n === 'trompeta' || P.n === 'xilofono') && notas(P, P.n === 'trompeta' ? 40 : 10, 16), poses: { xilofono: { n: 12, fps: 14 }, bailar: { n: 16, fps: 16 }, desarmar: { n: 16, fps: 12 }, trompeta: { n: 12, fps: 12 } }, caja: [12, 8, 36, 50],
    variantes: { hueso: { f: '#f6f1e4', s: '#c9bfa6', l: '#fff' }, fantasma: { f: '#b9f5dc', s: '#6fc4a4', l: '#eafff6' }, oro: { f: '#ffdf7a', s: '#c4972c', l: '#fff5cf' } },
    frases: { clic: ['¡Doot doot!', 'Se me cayó algo.', 'Estoy en los huesos.', '¡Clac clac!'], caricia: ['Me llega al hueso ♥', 'Clac… ♥'], enojo: ['¡Tengo un hueso contigo!'], mareo: ['Se me mueve todo…'], despertar: ['¡Resucité!', '¿Ya es Halloween?'], agarrar: ['¡Que me desarmo!', '¡Cuidado, soy frágil!'] },
    consejos: ['Toma leche, por el calcio.', 'Yo no hice copia y mírame.', 'Endereza esa espalda.'],
    dibuja: (P) => {
      bipedo(P, { pier: 12, sep: 2.8, gp: 1.9, cPier: pal.f, cPie: pal.f, hom: [-12.6, 5.6], L1: 5.4, L2: 5.4, gb: 1.8, cManga: pal.f, cMano: pal.f, mano: 1.8, enMano: P.n === 'xilofono' ? (x, y, l) => { if (l > 0) { trazo([[x, y], [x - 5, y - 3 - P.s2 * 2]], '#d79a55', 1); pinta(el(x - 5, y - 3 - P.s2 * 2, 1.3), '#ff5c8a', { s: 0.3, b: 0 }); } } : null, cuello: -14.6, brazosBajoCabeza: 1,
        cuerpo: () => { trazo([[0, -15], [0, 0]], pal.o, 3.4); trazo([[0, -15], [0, 0]], pal.f, 1.9); pinta(blob([-5, -1.6], [0, -3], [5, -1.6], [3, 2.6], [0, 0.8], [-3, 2.6]), pal.f, { s: 0.6 }); for (const q of [[-12.4, 5.6], [-9.7, 5.2], [-7, 4.2]]) { trazo([[-q[1], q[0]], [0, q[0] + 2.4], [q[1], q[0]]], pal.o, 3); } for (const q of [[-12.4, 5.6], [-9.7, 5.2], [-7, 4.2]]) trazo([[-q[1], q[0]], [0, q[0] + 2.4], [q[1], q[0]]], pal.f, 1.6); },
        cabeza: (Q) => {
          const sal = Q.n === 'desarmar' ? sin(Q.t * PI) : 0; 
          con(sal * 3, -sal * 6 - 8, Q.n === 'desarmar' ? Q.t * TAU : 0, () => con(0, 8, 0, () => { tope(0, -22.4);
            const ab = /feliz|grito|^o$/.test(Q.boca) ? 2 : 0.4; pinta(rr(-5, -3.6 + ab, 10, 4.4, 1.8), pal.f, { s: 0.8 }); const k = blob([-11, -8], [-10, -21], [0, -23], [10, -21], [11, -8], [6, -1.6], [-6, -1.6]); pinta(k, pal.f, { s: 1.7 });
            if (/felices|parpadeo|dormidos|apretados|mareados/.test(Q.ojos)) ojos(Q, 4.6, -9.6, { r: 2.2 }); else for (const l of [-1, 1]) { const g = Q.ojos === 'sorpresa' ? 1.25 : 1; lunar(l * 4.6, -9.6, 3 * g, '#1a1424', 3.3 * g); lunar(l * 4.6 + 0.6, -9.4 + (Q.mv || 0) * 0.7, 0.95, '#8ff7ff'); }
            pinta(poli([0, -6.6], [1.3, -4.2], [-1.3, -4.2]), '#1a1424', { borde: 0, s: 0, b: 0 }); for (const x of [-3, -1, 1, 3]) trazo([[x, -2.8], [x, -1.3]], pal.o, 0.5); trazo([[-4.4, -2.1], [4.4, -2.1]], pal.o, 0.4); trazo([[5, -17.6], [7, -15.6], [6.2, -13.8]], pal.s, 0.5, false);
          }));
        },
        delante: (Q) => { if (Q.n === 'trompeta') con(1, -16 + 0.4 * Q.s2, -0.12 + 0.08 * Q.s, () => { tubo([[0, 0], [12, 0]], 1.5, '#ffc93c'); pinta(blob([11, -1], [17.5, -5], [17.5, 5], [11, 1]), '#ffc93c', { s: 0.8 }); pinta(rr(4, -0.6, 6, 4, 1.6), 'rgba(0,0,0,0)', { s: 0, b: 0, bc: '#d99a12' }); for (const x of [5, 7, 9]) trazo([[x, -0.6], [x, -2.6]], '#d99a12', 0.9); }); } });
    },
    pos: { xilofono: (P) => { P.bi = [0.9, -1.7]; P.bd = [0.7, -1.1 + 0.25 * P.s2]; P.ojos = 'felices'; P.ic = 0.1 * P.s; P.boca = 'feliz'; }, bailar: (P) => { const a = P.s > 0 ? 1 : -1; P.bi = a > 0 ? [1.6, 1.55] : [1.6, -1.55]; P.bd = a > 0 ? [1.6, -1.55] : [1.6, 1.55]; P.pi = [a > 0 ? -3 : 0, a > 0 ? -2.4 : 0]; P.pd = [a > 0 ? 0 : 3, a > 0 ? 0 : -2.4]; P.inc = 0; P.hx = a * 1.4; P.ic = a * 0.14; P.ojos = 'abiertos'; }, trompeta: (P) => { P.bi = [1.1, -2.6 + 0.1 * P.s2]; P.bd = [1.2, 1.2]; P.inc = -0.06 + 0.05 * P.s; P.boca = 'o'; P.ojos = 'felices'; }, desarmar: (P) => { P.bi = P.bd = [2.2 + 0.3 * P.s2, 0.5]; P.boca = 'feliz'; }, sorpresa: (P) => { P.boca = 'feliz'; } } });

  // Don Alza: maniquí inversionista
  def('alza', { nombre: 'Don Alza', clic: 'subir', extras: ['subir', 'bajar', 'dinero'], encima: (P) => { if (P.n === 'dinero') for (let i = 0; i < 8; i++) { const f = (P.t + i * 0.29) % 1; con(4 + (i * 13) % 41 + sin(f * TAU + i) * 2, -3 + f * 52, sin(f * TAU * 1.5 + i) * 0.7, () => { pinta(rr(-3, -1.6, 6, 3.2, 0.5), '#6fce7a', { s: 0.4, b: 0 }); lunar(0, 0, 0.9, '#2f7a42'); }); } }, poses: { dinero: { n: 20, fps: 12 }, subir: { n: 16, fps: 12 }, bajar: { n: 16, fps: 12 } }, caja: [12, 8, 36, 50],
    variantes: { clasico: { f: '#e9d3c0', s: '#b7967d', T: '#33406b' }, gris: { f: '#d5d9e0', s: '#9198a6', T: '#2c2f3a' }, dorado: { f: '#ffd97a', s: '#c4952b', T: '#4a2f5e' } },
    frases: { clic: ['¡A la luna!', 'Compra caro, vende barato.', 'Negocio redondo.', 'Es una inversión.'], caricia: ['Sube la confianza.', 'Mis acciones te quieren.'], enojo: ['¡Vendo todo!'], mareo: ['El mercado está volátil…'], despertar: ['¿Abrió la bolsa?', '¿Cuánto perdí?'], agarrar: ['¡Vamos en alza!', '¡Al alza! Literal.'] },
    consejos: ['Invierte en copias de seguridad.', 'Diversifica: guarda en dos ranuras.', 'Descansar también es rentable.'],
    dibuja: (P) => {
      if (/subir|bajar/.test(P.n)) { const up = P.n === 'subir', p = min(1, P.t * 1.6), col = up ? '#35d07f' : '#ff4d5e'; const q = [[3, 34], [12, 25], [18, 29], [30, 13], [35, 17], [45, 4]].map((a) => (up ? a : [a[0], 38 - a[1]])); c.globalAlpha = 0.25; for (const y of [8, 17, 26, 35]) trazo([[2, y], [46, y]], '#fff', 0.4); c.globalAlpha = 1; const n = p * 5, r = [q[0]]; for (let i = 1; i <= 5; i++) { if (n >= i) r.push(q[i]); else { const f = n - i + 1; r.push([q[i - 1][0] + (q[i][0] - q[i - 1][0]) * f, q[i - 1][1] + (q[i][1] - q[i - 1][1]) * f]); break; } } trazo(r, pal.o, 4, false); trazo(r, col, 2.5, false); const a = r[r.length - 1], b = r[r.length - 2], g = Math.atan2(a[1] - b[1], a[0] - b[0]); con(a[0], a[1], g, () => pinta(poli([2.6, 0], [-3, -3.6], [-3, 3.6]), col, { s: 0 })); }
      bipedo(P, { pier: 11, sep: 3, gp: 4, cPier: pal.T, cPie: '#1d1a24', hom: [-13, 7.4], L1: 5.4, L2: 5.4, gb: 4, cManga: pal.T, cMano: pal.f, mano: 2.1, cuello: -14, brazosBajoCabeza: 1,
        cuerpo: () => { const t = blob([-8, -16.6], [8, -16.6], [8.6, -6], [7.4, 2], [-7.4, 2], [-8.6, -6]); pinta(t, pal.T, { s: 1.5 }); pinta(poli([-3.4, -15], [3.4, -15], [0, -5.4]), '#fff', { borde: 0, s: 0.4, b: 0 }); pinta(poli([-1.1, -14], [1.1, -14], [0.7, -12.4], [1.6, -7.4], [0, -5.2], [-1.6, -7.4], [-0.7, -12.4]), '#e0474c', { s: 0.4, borde: 0 }); trazo([[-4, -15], [-0.4, -4.8]], 'rgba(0,0,0,.4)', 0.7); trazo([[4, -15], [0.4, -4.8]], 'rgba(0,0,0,.4)', 0.7); lunar(0, -2.6, 0.6, '#ffd166'); trazo([[3.8, -9.4], [6, -9.8]], '#fff', 0.8); },
        cabeza: (Q) => { tope(0, -22);
          pinta(rr(-2.4, -2.4, 4.8, 4, 1), pal.f, { b: 0 }); const h = blob([-8.6, -9], [-7.6, -21], [0, -23], [7.6, -21], [8.8, -9], [5, 0.6], [-4.4, 0.6]); pinta(h, pal.f, { s: 2, b: 1.2 });
          dentro(h, () => { lunar(-3.2, -17.4, 2.2, 'rgba(255,255,255,.45)', 1.5); for (const l of [-1, 1]) lunar(1 + l * 3.4, -10, 2.2, 'rgba(70,30,30,.2)', 1.6); }); pinta(blob([0.2, -12], [2, -12], [3.4, -6], [-0.4, -6]), pal.f, { s: 0.6, borde: 0 }); trazo([[2.4, -10], [3.2, -6.4], [0.8, -5.8]], pal.s, 0.7);
          if (Q.ojos !== 'abiertos') ojos(Q, 3.4, -10, { cx: 1, r: 1.3, ry: 1.4 }); if (Q.boca === 'normal') trazo([[-0.6, -3.2], [1.4, -2.9], [3.4, -3.5]], pal.s, 0.9); else boca(Q, 1.4, -3.4, 2.4);
        } });
    },
    pos: { dinero: (P) => { P.bi = [2.1 + 0.2 * P.s2, 0.4]; P.bd = [2.1 - 0.2 * P.s2, 0.4]; P.boca = 'feliz'; }, caminar: (P) => { P.bi = [0.15 + 0.5 * max(0, P.s), 0]; P.bd = [0.15 + 0.5 * max(0, -P.s), 0]; P.by = 0; P.inc = 0.06 * P.s; P.ic = 0; }, bailar: (P) => { const a = P.s > 0; P.bi = a ? [1.6, 1.55] : [1.6, -1.55]; P.bd = a ? [1.6, 1.55] : [1.6, -1.55]; P.by = 0; P.inc = 0; P.hx = 0; P.ic = a ? 0.12 : -0.12; P.ojos = 'abiertos'; P.boca = 'normal'; P.pi = P.pd = [0, 0]; }, quieto: (P) => { P.bi = [0.3, -1.75, 1.5]; P.bd = [0.12, -1.75, 1.5]; }, subir: (P) => { P.bi = [0.3, -1.75, 1.5]; P.bd = [0.12, -1.75, 1.5]; P.by = -abs(P.s); }, bajar: (P) => { P.bi = P.bd = [1.2, 1.75]; P.ojos = 'tristes'; P.boca = 'triste'; P.hy = 0.6; } } });

  // Rexito: el dinosaurio de la casa
  def('dino', { nombre: 'Rexito', clic: 'rugir', extras: ['pisar', 'bailar', 'alcanzar'], encima: (P) => { if (P.n !== 'pisar') return; const f = P.t % 0.5 * 2, x = P.t < 0.5 ? 15 : 34; if (f > 0.45) { const g = (f - 0.45) / 0.55; c.globalAlpha = 1 - g; for (const l of [-1, 1]) for (const q of [0, 3]) lunar(x + l * (5 + g * 6 + q * 0.6), PIE - 1.6 - g * 2 - q * 0.6, 2.1 - q * 0.3, '#d9cdb8'); c.globalAlpha = 1; if (f < 0.8) texto('¡BUM!', x < CX ? 11 : 37, 3, 6, '#ffd166'); } }, poses: { pisar: { n: 16, fps: 12 }, rugir: { n: 14, fps: 14 }, alcanzar: { n: 14, fps: 10 } }, caja: [5, 8, 42, 50],
    variantes: { verde: { f: '#6fce7a', s: '#3f9152', l: '#e6f8c9' }, violeta: { f: '#a583f5', s: '#6d4bc4', l: '#efe6ff' }, naranja: { f: '#ff9f5a', s: '#c9652a', l: '#ffeccf' } },
    frases: { clic: ['¡RAWR!', '¡Soy el REX de REX!', '¡Grrr! …¿asusté?', 'Rawr significa hola.'], caricia: ['Rawr… ♥', 'Rasca ahí, yo no llego.'], enojo: ['¡¡RAAAWR!!'], mareo: ['Veo meteoritos…'], despertar: ['¿Ya pasó el meteorito?', '*bosteza* rawr'], agarrar: ['¡No alcanzo a agarrarme!', '¡Rawr! ¡Bájame!'] },
    consejos: ['No te extingas: haz copia.', 'Aplaudiría, pero… mis brazos.', 'Toma agua. Rawr.'],
    dibuja: (P) => bipedo(P, { pier: 6, sep: 4.2, gp: 5, cPier: pal.f, hom: [-11, 5.6], L1: 2.6, L2: 2.8, gb: 2.3, cManga: pal.f, cMano: pal.f, mano: 1.5, cuello: -15,
      pie: (x, y) => { pinta(blob([x - 3, y - 4], [x + 2, y - 4], [x + 5, y - 1.4], [x + 4, y + 0.2], [x - 3.2, y + 0.2]), pal.f, { s: 0.7 }); for (const i of [1.2, 2.8, 4.2]) lunar(x + i, y - 0.6, 0.6, '#fff'); }, pieSent: (x, y) => { pinta(el(x + 0.6, y - 2.6, 3, 2.8), pal.f, { s: 0.7 }); for (const i of [-1.2, 0.4, 2]) lunar(x + i, y - 0.8, 0.6, '#fff'); },
      detras: (Q) => { const k = Q.k * 1.8; pinta(blob([-3, -13], [-13, -5], [-23, -9 + k], [-19, 0 + k * 0.5], [-7, 4], [3, 3]), pal.f); for (const q of [[-9, -8.4, 2], [-13.6, -6.8, 1.7]]) pinta(poli([q[0] - q[2], q[1] + 1.4], [q[0] - 0.6, q[1] - q[2] * 1.5], [q[0] + q[2], q[1]]), pal.s, { s: 0 }); },
      cuerpo: () => { const b = blob([-9, -17], [6, -18], [10.6, -6], [8, 4], [-8, 4.4], [-11.6, -5]); pinta(b, pal.f, { s: 1.6 }); dentro(b, () => { lunar(4, -4, 6.6, pal.l, 9); for (const y of [-8, -4.6, -1.2]) trazo([[-1.4, y], [4, y + 1], [9.6, y]], pal.s + '66', 0.6); }); },
      cabeza: (Q) => { tope(-1, -19.6);
        for (const q of [[-9.6, -8, -1.2], [-8.6, -14.6, -0.8], [-3.6, -19.4, -0.2]]) con(q[0], q[1], q[2], () => pinta(poli([-2.6, 1], [0, -4], [2.6, 1]), pal.s, { s: 0.4 }));
        const ab = Q.n === 'rugir' ? 4.6 : Q.boca === 'grito' ? 3.6 : Q.boca === 'feliz' ? 2.4 : 0;
        pinta(blob([-6, -5], [6, -5 + ab * 0.3], [15, -4.6 + ab], [12, 1 + ab], [0, 2.4 + ab * 0.6], [-7, 1]), pal.f, { s: 0.9 }); if (ab) { const m = poli([0, -5], [14, -5.6], [12.6, -3.4 + ab], [1, -3 + ab * 0.6]); pinta(m, '#6b1f35', { s: 0, b: 0 }); dentro(m, () => lunar(7, -1.6 + ab, 4.6, '#ff7d95', 1.9)); }
        const h = blob([-10.6, -2], [-11, -17], [-1, -20.6], [8, -18.6], [11, -13], [17, -11], [16.4, -4.4], [5, -4]); pinta(h, pal.f, { s: 1.4 });
        for (const x of [5, 8, 11, 13.6]) pinta(poli([x - 1, -5], [x + 1, -5.1], [x, -3]), '#fff', { borde: ab ? 0 : 0, s: 0, b: 0 }); lunar(13.6, -9.6, 0.6, pal.s, 0.8);
        ojos(Q, 4, -12.4, { cx: 2.6, r: 2, ry: 2.6, rubor: 1 });
      },
    }),
    pos: { pisar: (P) => { const f = P.t % 0.5 * 2, a = f < 0.45 ? -7 * sin(f / 0.45 * PI) : 0, i = P.t < 0.5, z = f >= 0.45 && f < 0.65 ? 1 : 0; P.pi = [0, i ? a : 0]; P.pd = [0, i ? 0 : a]; P.inc = (i ? 0.1 : -0.1) * (a / -7); P.by = z * 0.9; P.ojos = 'enojados'; P.boca = z ? 'grito' : 'plana'; }, caminar: (P) => { P.bi = P.bd = [0.7, -0.6 + 0.3 * P.s2]; P.ic = 0.08 * P.s; }, bailar: (P) => { P.bi = [1.2 + 0.9 * P.s2, 0.5]; P.bd = [1.2 - 0.9 * P.s2, 0.5]; P.inc = 0.12 * P.s; }, rugir: (P) => { P.ojos = 'apretados'; P.boca = 'grito'; P.ic = -0.18; P.hx = 0.5 * P.s2; P.bi = P.bd = [1.5 + 0.3 * P.s2, 0.6]; }, alcanzar: (P) => { P.inc = 0.12; P.bi = P.bd = [1.6 + 0.5 * P.s2, 0.8]; P.ojos = P.t < 0.6 ? 'apretados' : 'tristes'; P.boca = 'onda'; }, enojado: (P) => { P.bi = P.bd = [1.2, 0.8]; } } });

  // ───────────── 6. PARTÍCULAS SUAVES ─────────────
  const PART = {
    corazon: () => pinta(ruta((p) => { p.moveTo(5, 8.6); p.bezierCurveTo(-1.4, 4, 2, 0.6, 5, 3.4); p.bezierCurveTo(8, 0.6, 11.4, 4, 5, 8.6); }), '#ff5c8a', { s: 0.7 }),
    estrella: () => { const e = []; for (let i = 0; i < 10; i++) { const a = i * PI / 5 - PI / 2, r = i % 2 ? 1.8 : 4; e.push([5 + cos(a) * r, 5 + sin(a) * r]); } pinta(poli(...e), '#ffd166', { s: 0.6 }); },
    zeta: () => texto('Z', 5, 8, 7.6, '#cfe6ff'), exclamacion: () => texto('!', 5, 8.6, 9.4, '#ffd166'), nota: () => nota(4, 8, '#c9b3ff'),
    sudor: () => pinta(ruta((p) => { p.moveTo(5, 1.4); p.quadraticCurveTo(8.8, 7.6, 5, 8.6); p.quadraticCurveTo(1.2, 7.6, 5, 1.4); }), '#8fd6ff', { s: 0.6 }),
    vapor: () => { for (const q of [[3.6, 6, 2], [6.2, 5.2, 2.2], [5, 3.4, 1.6]]) lunar(q[0], q[1], q[2], 'rgba(255,255,255,.75)'); },
    brillo: () => pinta(ruta((p) => { p.moveTo(5, 0.8); p.quadraticCurveTo(5.4, 4.6, 9.2, 5); p.quadraticCurveTo(5.4, 5.4, 5, 9.2); p.quadraticCurveTo(4.6, 5.4, 0.8, 5); p.quadraticCurveTo(4.6, 4.6, 5, 0.8); }), '#fff7d1', { borde: 0, s: 0 }),
    aura: () => { const g = c.createRadialGradient(5, 5, 0, 5, 5, 4.6); g.addColorStop(0, 'rgba(255,255,255,.7)'); g.addColorStop(1, 'rgba(180,160,255,0)'); c.fillStyle = g; c.fillRect(0, 0, 10, 10); },
  };

  // ───────────── 7. ENTRADA ─────────────
  global.REX_MASCOTAS_HD = {
    FICHAS,
    // los mismos pinceles, para las mascotas de premio y los objetos de la casita
    pinceles: { get c() { return c; }, get pal() { return pal; }, W, H, PIE, CX, AIRE, LW, ruta, el, rr, poli, blob, pinta, dentro, trazo, tubo, lunar, con, texto, tope, ojos, boca, nota, notas, charco, bipedo, cuadrupedo, def,
      lienzo(ctx, paleta, fn) { const a = c, b = pal; c = ctx; pal = Object.assign({ o: '#241a33', a: '#8b5cf6', A: '#5b3aa8' }, paleta); c.save(); try { fn(); } finally { c.restore(); c = a; pal = b; } } },
    // dibuja un cuadro; t = 0..1 dentro de la animación
    dibujar(ctx, ficha, nombre, t, paleta, o = {}) {
      c = ctx; pal = paleta; alto = null; base = ctx.getTransform().a; const P = postura(nombre, t);
      if (ficha.pos && ficha.pos[nombre]) ficha.pos[nombre](P);
      if (o.ojos) P.ojos = o.ojos; if (o.mira) P.mv = o.mira; if (o.rubor) P.rub = max(P.rub, o.rubor);
      c.save(); c.translate(0, AIRE); c.save(); if (ficha.agua === nombre) { c.beginPath(); c.rect(-9, -20, 66, PIE + 17); c.clip(); } ficha.dibuja(P); c.restore(); if (ficha.encima) { c.save(); ficha.encima(P); c.restore(); } adornos(P); c.restore();
      return alto && alto.y < PIE + AIRE - 5 ? alto : null; // null = la cabeza no se ve (bajo el agua o el piso)
    },
    // Pixel art detallado: se dibuja 4 veces más grande y cada pixel se queda con el color que más pesa en su
    // cuadrito (el contorno pesa más). Así salen bordes limpios y colores planos, sin difuminados.
    pixelar(ancho, alto, k, dibujo) {
      const M = 4, w = Math.ceil(ancho * k), h = Math.ceil(alto * k), g = document.createElement('canvas'); g.width = w * M; g.height = h * M;
      const x = g.getContext('2d', { willReadFrequently: true }); x.scale(k * M, k * M); const dato = dibujo(x);
      const a = x.getImageData(0, 0, w * M, h * M).data, s = document.createElement('canvas'); s.width = w; s.height = h; const sx = s.getContext('2d'), o = sx.createImageData(w, h), q = o.data;
      const clave = new Int32Array(16), peso = new Float32Array(16), pos = new Int32Array(16);
      for (let py = 0; py < h; py++) for (let px = 0; px < w; px++) {
        let n = 0, vacio = 0;
        for (let j = 0; j < M; j++) for (let i = 0; i < M; i++) {
          const p = ((py * M + j) * w * M + px * M + i) * 4, al = a[p + 3]; if (al < 120) { vacio++; continue; }
          const id = (a[p] >> 4) << 8 | (a[p + 1] >> 4) << 4 | a[p + 2] >> 4, osc = a[p] + a[p + 1] + a[p + 2] < 170 ? 1.5 : 1; let z = 0; while (z < n && clave[z] !== id) z++;
          if (z === n) { clave[n] = id; peso[n] = 0; pos[n++] = p; } peso[z] += osc;
        }
        if (vacio > 8 || !n) continue; let b = 0; for (let z = 1; z < n; z++) if (peso[z] > peso[b]) b = z;
        const t = (py * w + px) * 4; q[t] = a[pos[b]]; q[t + 1] = a[pos[b] + 1]; q[t + 2] = a[pos[b] + 2]; q[t + 3] = 255;
      }
      sx.putImageData(o, 0, 0); s.dato = dato; return s;
    },
    particula(ctx, nombre, paleta) { if (!PART[nombre]) return false; c = ctx; pal = paleta; c.save(); PART[nombre](); c.restore(); return true; },
  };
})(typeof window !== 'undefined' ? window : globalThis);
