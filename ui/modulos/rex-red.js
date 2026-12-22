/*! REX Red neuronal v1.0 · el progreso de la traducción visto como una red que "piensa"
 *  Se coloca sola encima de la tarjeta «3 · Progreso» (página Traducir). Escucha los mismos eventos
 *  que app.js (traduccion-progreso y traduccion-consola), no cambia nada de la lógica.
 *  - Cada frase traducida es un impulso que viaja: textos del juego → memoria / IA → tu idioma.
 *    Las que salen de la memoria toman el atajo (más rápido, otro color). Fallidas: chispa roja.
 *    Reintentos: el impulso da una vuelta. La capa de salida se va encendiendo con el %.
 *  - Interactiva: pasa el ratón por una neurona para ver qué es y sus números; arrástrala
 *    (vuelve con resorte); clic en la salida muestra una frase traducida; clic en el vacío lanza
 *    una chispa. Doble clic: pantalla completa de la red.
 *  - Ligera: canvas 2D, máximo 30 fps, se para si no se ve (otra página, ventana minimizada o
 *    juego abierto) y respeta "reducir movimiento". Se puede esconder con el botón 🧠.
 *  API: RexRed.montar(el)  RexRed.progreso(p)  RexRed.linea(texto)  RexRed.demo()  RexRed.config
 *  Firmado: CAZU
 */
(function (root) {
"use strict";
if (root.RexRed) return;
const config = Object.assign({ activa: true, fps: 30, alto: 210 }, (() => { try { return JSON.parse(localStorage.getItem("rex.red") || "{}"); } catch (e) { return {}; } })());
const guardar = () => { try { localStorage.setItem("rex.red", JSON.stringify(config)); } catch (e) {} };
const reduce = () => root.matchMedia && matchMedia("(prefers-reduced-motion: reduce)").matches;

/* ---------- capas de la red ---------- */
// Cada capa: nombre, cuántas neuronas, qué cuenta (para el globo de info).
const CAPAS = [
  { id: "entrada", n: 6, nombre: "Textos del juego", info: s => `${num(s.total)} frases por traducir` },
  { id: "memoria", n: 3, nombre: "Memoria de REX", info: s => `${num(s.desde_memoria)} frases ya sabidas (no gastan IA)` },
  { id: "ia1", n: 7, nombre: "Traductor · comprender", info: s => `${s.fps ? s.fps.toFixed(1).replace(".", ",") + " frases/s" : "esperando"} · reintentos ${num(s.reintentos)}` },
  { id: "ia2", n: 7, nombre: "Traductor · escribir", info: s => `${num(s.hechas - s.desde_memoria)} frases nuevas traducidas` },
  { id: "salida", n: 10, nombre: "Tu idioma", info: s => `${Math.floor(s.pct * 100)} % listo · ${num(s.hechas)} traducidas${s.fallidas ? ` · ${num(s.fallidas)} fallidas` : ""}` }
];
const num = n => (n || 0).toLocaleString("es");

const CSS = `
.rx-red{position:relative;height:var(--rx-red-alto,210px);margin:-4px 0 16px;border-radius:var(--radius-sm,14px);overflow:hidden;
  background:radial-gradient(120% 90% at 50% 40%,color-mix(in srgb,var(--accent,#9b6dff) 10%,transparent),transparent 70%),color-mix(in srgb,var(--bg,#0b0714) 55%,transparent);
  border:1px solid var(--line,rgba(255,255,255,.1));cursor:crosshair;contain:strict}
.rx-red canvas{position:absolute;inset:0;width:100%;height:100%;display:block}
.rx-red-tit{position:absolute;left:12px;bottom:7px;font-size:11px;letter-spacing:.08em;text-transform:uppercase;opacity:.55;pointer-events:none}
.rx-red-est{position:absolute;right:12px;bottom:6px;font-size:12px;opacity:.75;pointer-events:none;font-variant-numeric:tabular-nums}
.rx-red-btn{position:absolute;right:8px;top:6px;width:30px;height:26px;border-radius:8px;border:1px solid var(--line,rgba(255,255,255,.14));background:rgba(0,0,0,.25);color:inherit;cursor:pointer;font-size:14px;line-height:1}
.rx-red-globo{position:absolute;pointer-events:none;max-width:260px;padding:8px 11px;border-radius:10px;font-size:12.5px;line-height:1.35;background:rgba(10,7,18,.92);border:1px solid var(--line,rgba(255,255,255,.14));
  box-shadow:0 8px 24px rgba(0,0,0,.4);opacity:0;transform:translateY(4px);transition:opacity .15s,transform .15s;z-index:2}
.rx-red-globo.ver{opacity:1;transform:none}.rx-red-globo b{display:block;margin-bottom:2px;color:var(--accent,#c9b6ff)}
.rx-red-globo i{display:block;font-style:normal;opacity:.7;margin-top:4px}
.rx-red.oculta{height:30px;cursor:default}.rx-red.oculta canvas,.rx-red.oculta .rx-red-est{display:none}
.rx-red.grande{position:fixed;inset:6vh 6vw;height:auto;z-index:80;box-shadow:0 30px 80px rgba(0,0,0,.6);background:color-mix(in srgb,var(--bg,#0b0714) 92%,transparent)}
`;

function montar(el) {
  if (!el || el.querySelector(".rx-red")) return;
  if (!document.getElementById("rex-red-css")) { const s = document.createElement("style"); s.id = "rex-red-css"; s.textContent = CSS; document.head.append(s); }
  const caja = document.createElement("div"); caja.className = "rx-red" + (config.activa ? "" : " oculta"); caja.setAttribute("data-no-traducir", "");
  caja.style.setProperty("--rx-red-alto", config.alto + "px");
  caja.innerHTML = `<canvas aria-label="Red neuronal: progreso de la traducción" role="img"></canvas><span class="rx-red-tit">Red de REX</span><span class="rx-red-est">en reposo</span>
    <button class="rx-red-btn" title="Mostrar u ocultar la red">🧠</button><div class="rx-red-globo"></div>`;
  el.prepend(caja);
  red = crear(caja);
  caja.querySelector(".rx-red-btn").onclick = e => { e.stopPropagation(); config.activa = !config.activa; guardar(); caja.classList.toggle("oculta", !config.activa); red.despertar(); };
  return red;
}

let red = null, ultimo = null;
function crear(caja) {
  const cv = caja.querySelector("canvas"), g = cv.getContext("2d"), globo = caja.querySelector(".rx-red-globo"), estEl = caja.querySelector(".rx-red-est");
  let W = 0, H = 0, dpr = 1, nodos = [], enlaces = [], impulsos = [], chispas = [], raf = 0, tAnt = 0, visible = true, encima = null, arrastre = null;
  const s = { total: 0, hechas: 0, desde_memoria: 0, fallidas: 0, reintentos: 0, fps: 0, pct: 0, terminado: false, corriendo: false, muestras: [] };
  let colA = "#9b6dff", colB = "#ff5fd2", colM = "#59d99d", colF = "#ff6b81";
  const leerColores = () => { const cs = getComputedStyle(caja); colA = cs.getPropertyValue("--accent").trim() || colA; colB = cs.getPropertyValue("--accent2").trim() || colB;
    colM = cs.getPropertyValue("--ok").trim() || colM; colF = cs.getPropertyValue("--bad").trim() || colF; };

  function medir() {
    const r = cv.getBoundingClientRect(); dpr = Math.min(2, root.devicePixelRatio || 1);
    if (!r.width) return; W = r.width; H = r.height; cv.width = Math.round(W * dpr); cv.height = Math.round(H * dpr); g.setTransform(dpr, 0, 0, dpr, 0, 0);
    // posiciones: 5 columnas; la memoria va abajo como atajo entre entrada y salida
    const prev = new Map(nodos.map(n => [n.k, n])); nodos = [];
    const xs = [.08, .3, .42, .66, .88], top = 34, bajo = H - 30;
    CAPAS.forEach((c, ci) => {
      for (let i = 0; i < c.n; i++) {
        let x = W * xs[ci], y;
        if (c.id === "memoria") { x = W * (.3 + i * .18); y = bajo - 10; }
        else { const alto = (c.id === "salida" ? bajo - top : (bajo - top) * .78); const y0 = top + (c.id === "salida" ? 0 : (bajo - top) * .04); y = y0 + (c.n === 1 ? alto / 2 : alto * i / (c.n - 1)); }
        if (c.id === "ia1" || c.id === "ia2") x += (i % 2 ? 1 : -1) * W * .02;
        const k = c.id + i, p = prev.get(k);
        nodos.push({ k, capa: ci, c, i, bx: x, by: y, x: p ? p.x : x, y: p ? p.y : y, vx: 0, vy: 0, luz: p ? p.luz : 0, r: c.id === "salida" ? 5.5 : 4.5,
          // realismo: profundidad (tamaño y brillo) y dendritas cortas
          z: p ? p.z : (c.id === "ia1" || c.id === "ia2" ? .72 + Math.random() * .45 : .95 + Math.random() * .15),
          den: p ? p.den : Array.from({ length: 4 + (Math.random() * 3 | 0) }, () => [Math.random() * 6.283, 5 + Math.random() * 7, (Math.random() - .5) * .9]) });
      }
    });
    enlaces = [];
    const de = id => nodos.filter(n => n.c.id === id);
    const unir = (a, b, prob) => de(a).forEach(x => de(b).forEach(y => { if (Math.random() < prob) enlaces.push({ a: x, b: y, luz: 0, cu: (Math.random() - .5) * .45 }); }));
    unir("entrada", "ia1", .7); unir("ia1", "ia2", .55); unir("ia2", "salida", .55); unir("entrada", "memoria", .5); unir("memoria", "salida", .45);
  }

  // punto de control de la curva (axón) de un enlace
  function ctrl(e) {
    if (e.a.c.id === "memoria" || e.b.c.id === "memoria") return [(e.a.x + e.b.x) / 2, Math.max(e.a.y, e.b.y) + 8];
    const dx = e.b.x - e.a.x, dy = e.b.y - e.a.y; return [(e.a.x + e.b.x) / 2 - dy * e.cu, (e.a.y + e.b.y) / 2 + dx * e.cu];
  }
  const enCurva = (e, t) => { const [cx, cy] = ctrl(e), u = 1 - t; return [u * u * e.a.x + 2 * u * t * cx + t * t * e.b.x, u * u * e.a.y + 2 * u * t * cy + t * t * e.b.y]; };
  const buscaEnlace = (a, b) => enlaces.find(e => e.a === a && e.b === b) || enlaces.find(e => e.a === b && e.b === a);
  // polvo que flota al fondo y destellos de sinapsis
  const polvo = Array.from({ length: 36 }, () => ({ x: Math.random(), y: Math.random(), v: .004 + Math.random() * .012, f: Math.random() * 6.28, r: .5 + Math.random() * 1.1 }));
  const sinapsis = [];

  /* ---------- impulsos ---------- */
  const elegir = l => l[Math.floor(Math.random() * l.length)];
  const salidas = (n, capaId) => enlaces.filter(e => e.a === n && (!capaId || e.b.c.id === capaId));
  function lanzar(tipo) {
    if (!nodos.length) return;
    const ent = elegir(nodos.filter(n => n.c.id === "entrada"));
    const ruta = [ent];
    if (tipo === "memoria") { const e1 = elegir(salidas(ent, "memoria")) || null; if (e1) { ruta.push(e1.b); const e2 = elegir(salidas(e1.b, "salida")); if (e2) ruta.push(e2.b); } }
    else { let n = ent; for (const capa of ["ia1", "ia2", "salida"]) { const e = elegir(salidas(n, capa)); if (!e) break; n = e.b; ruta.push(n); if (tipo === "fallo" && capa === "ia2") break; } }
    if (ruta.length < 2) return;
    impulsos.push({ ruta, tramo: 0, t: 0, vel: tipo === "memoria" ? 2.6 : 1.5 + Math.random() * .6, tipo, vuelta: tipo === "reintento" });
    if (impulsos.length > 160) impulsos.splice(0, impulsos.length - 160);
  }
  let cola = 0, colaMem = 0, colaFallo = 0, colaRe = 0;
  function progreso(p) {
    const antes = Object.assign({}, s);
    s.total = p.total || 0; s.hechas = p.hechas || 0; s.desde_memoria = p.desde_memoria || 0; s.fallidas = p.fallidas || 0; s.reintentos = p.reintentos || 0;
    s.fps = p.frases_por_segundo || 0; s.pct = s.total ? (s.hechas + s.fallidas) / s.total : 0; s.terminado = !!p.terminado; s.corriendo = !p.terminado;
    if (p.muestras && p.muestras.length) { s.muestras = p.muestras.concat(s.muestras).slice(0, 30); }
    const dMem = Math.max(0, s.desde_memoria - antes.desde_memoria), dNue = Math.max(0, (s.hechas - s.desde_memoria) - (antes.hechas - antes.desde_memoria));
    // demasiadas frases de golpe (p. ej. 2000 de memoria): se dibujan como mucho ~40 por actualización
    colaMem += Math.min(40, dMem); cola += Math.min(40, dNue);
    colaFallo += Math.max(0, s.fallidas - antes.fallidas); colaRe += Math.max(0, s.reintentos - antes.reintentos);
    if (s.terminado && !antes.terminado) celebrar();
    estEl.textContent = s.total ? `${Math.floor(s.pct * 100)} % · ${num(s.hechas)}/${num(s.total)}` : "en reposo";
    despertar();
  }
  function celebrar() { nodos.filter(n => n.c.id === "salida").forEach((n, i) => setTimeout(() => { n.luz = 1.6; for (let k = 0; k < 6; k++) chispa(n.x, n.y, colB); }, i * 60)); }
  function chispa(x, y, col) { const a = Math.random() * 6.28, v = 40 + Math.random() * 90; chispas.push({ x, y, vx: Math.cos(a) * v, vy: Math.sin(a) * v, vida: 1, col }); if (chispas.length > 200) chispas.shift(); }
  function linea(t) {
    t = String(t || "");
    if (t.startsWith("✗")) colaFallo++; else if (t.startsWith("↻")) colaRe++; else if (t.startsWith("→") || t.startsWith("✓")) cola += 2;
    despertar();
  }

  /* ---------- dibujo ---------- */
  function frame(now) {
    raf = 0;
    if (!visible || !config.activa || document.hidden) return;
    const dt = Math.min(.05, (now - (tAnt || now)) / 1000);
    if (now - tAnt < 1000 / config.fps - 2) { raf = requestAnimationFrame(frame); return; }
    tAnt = now; const t = now / 1000, quieto = reduce();
    // soltar impulsos en cola, unos pocos por cuadro
    for (let i = 0; i < 2 && cola > 0; i++, cola--) lanzar("ia");
    for (let i = 0; i < 3 && colaMem > 0; i++, colaMem--) lanzar("memoria");
    if (colaFallo > 0) { colaFallo--; lanzar("fallo"); } if (colaRe > 0) { colaRe--; lanzar("reintento"); }
    // en reposo, la red "respira" con algún impulso suelto
    if (!s.corriendo && Math.random() < .04) lanzar(Math.random() < .3 ? "memoria" : "ia");

    // física de las neuronas (resorte hacia su sitio + leve flote)
    for (const n of nodos) {
      if (arrastre && arrastre.n === n) continue;
      const fx = n.bx + (quieto ? 0 : Math.sin(t * .8 + n.i * 1.7 + n.capa) * 2.2), fy = n.by + (quieto ? 0 : Math.cos(t * .7 + n.i * 1.3) * 2.2);
      n.vx = (n.vx + (fx - n.x) * 60 * dt) * .86; n.vy = (n.vy + (fy - n.y) * 60 * dt) * .86; n.x += n.vx * dt * 10; n.y += n.vy * dt * 10;
      n.luz *= .94;
    }
    // la salida se va encendiendo con el % (sin contar destellos)
    const encendidas = Math.round(s.pct * CAPAS[4].n);

    g.clearRect(0, 0, W, H);
    // polvo de fondo (muy tenue)
    if (!quieto) for (const d of polvo) { d.y -= d.v * dt; d.f += dt; if (d.y < -.02) { d.y = 1.02; d.x = Math.random(); }
      g.fillStyle = mezcla(colA, .08 + .06 * Math.sin(d.f)); g.beginPath(); g.arc(d.x * W + Math.sin(d.f * .6) * 6, d.y * H, d.r, 0, 6.283); g.fill(); }
    // enlaces
    g.lineWidth = 1;
    for (const e of enlaces) {
      e.luz *= .9;
      const mem = e.a.c.id === "memoria" || e.b.c.id === "memoria";
      const zz = ((e.a.z || 1) + (e.b.z || 1)) / 2, [cx, cy] = ctrl(e);
      g.lineWidth = (.6 + e.luz * 1.2) * zz;
      g.strokeStyle = mezcla(mem ? colM : colA, (.06 + e.luz * .55) * zz);
      g.beginPath(); g.moveTo(e.a.x, e.a.y); g.quadraticCurveTo(cx, cy, e.b.x, e.b.y); g.stroke();
    }
    // impulsos
    g.globalCompositeOperation = "lighter";
    for (let i = impulsos.length - 1; i >= 0; i--) {
      const p = impulsos[i], a = p.ruta[p.tramo], b = p.ruta[p.tramo + 1];
      p.t += dt * p.vel * (quieto ? 3 : 1);
      if (p.t >= 1) {
        const en = enlaces.find(e => e.a === a && e.b === b); if (en) en.luz = 1;
        sinapsis.push({ x: b.x, y: b.y, vida: 1, col: p.tipo === "memoria" ? colM : p.tipo === "fallo" ? colF : colB }); if (sinapsis.length > 60) sinapsis.shift();
        b.luz = Math.min(1.6, b.luz + .7); p.t = 0; p.tramo++;
        if (p.tramo >= p.ruta.length - 1) {
          impulsos.splice(i, 1);
          if (p.tipo === "fallo") for (let k = 0; k < 8; k++) chispa(b.x, b.y, colF);
          else if (p.vuelta && !p.dio) { p.dio = true; p.tramo = 0; p.ruta = p.ruta.slice().reverse(); p.tipo = "ia"; impulsos.push(p); }
          continue;
        }
        continue;
      }
      const col = p.tipo === "memoria" ? colM : p.tipo === "fallo" ? colF : p.tipo === "reintento" ? "#ffc15e" : colB;
      const ee = buscaEnlace(a, b), rev = ee && ee.a !== a;
      const pos = t2 => ee ? enCurva(ee, rev ? 1 - t2 : t2) : [a.x + (b.x - a.x) * t2, a.y + (b.y - a.y) * t2];
      const [x, y] = pos(p.t);
      // estela: unos puntos detrás del impulso, cada vez más tenues
      for (let k = 1; k <= 5; k++) { const tk = p.t - k * .045; if (tk < 0) break; const [sx, sy] = pos(tk); g.fillStyle = mezcla(col, .38 * (1 - k / 6)); g.beginPath(); g.arc(sx, sy, 2.4 - k * .3, 0, 6.283); g.fill(); }
      const gr = g.createRadialGradient(x, y, 0, x, y, 9); gr.addColorStop(0, mezcla(col, .95)); gr.addColorStop(1, mezcla(col, 0));
      g.fillStyle = gr; g.fillRect(x - 9, y - 9, 18, 18);
      g.fillStyle = "#fff"; g.fillRect(x - 1, y - 1, 2, 2);
    }
    // destellos de sinapsis (anillo que se abre al llegar)
    for (let i = sinapsis.length - 1; i >= 0; i--) { const q = sinapsis[i]; q.vida -= dt * 2.4; if (q.vida <= 0) { sinapsis.splice(i, 1); continue; }
      g.strokeStyle = mezcla(q.col, .5 * q.vida); g.lineWidth = 1; g.beginPath(); g.arc(q.x, q.y, 6 + (1 - q.vida) * 12, 0, 6.283); g.stroke(); }
    // chispas
    for (let i = chispas.length - 1; i >= 0; i--) {
      const c = chispas[i]; c.vida -= dt * 1.6; if (c.vida <= 0) { chispas.splice(i, 1); continue; }
      c.x += c.vx * dt; c.y += c.vy * dt; c.vx *= .96; c.vy = c.vy * .96 + 30 * dt;
      g.fillStyle = mezcla(c.col, c.vida); g.fillRect(c.x - 1.2, c.y - 1.2, 2.4, 2.4);
    }
    // neuronas
    for (const n of nodos) {
      const base = n.c.id === "salida" ? (n.i < encendidas ? .85 : .12) : n.c.id === "entrada" ? (s.total ? .5 + .3 * (1 - s.pct) : .25) : .22;
      const l = Math.min(1.6, base + n.luz), col = n.c.id === "memoria" ? colM : n.c.id === "salida" ? colB : colA, r = (n.r + (encima === n ? 2.5 : 0) + n.luz * 1.6) * (n.z || 1), za = Math.min(1, .55 + (n.z || 1) * .45);
      if (l > .3) { const gr = g.createRadialGradient(n.x, n.y, 0, n.x, n.y, r * 4); gr.addColorStop(0, mezcla(col, .45 * Math.min(1, l))); gr.addColorStop(1, mezcla(col, 0)); g.fillStyle = gr; g.fillRect(n.x - r * 4, n.y - r * 4, r * 8, r * 8); }
      g.globalCompositeOperation = "source-over";
      // dendritas: ramitas cortas y curvas que salen del cuerpo
      if (n.den) { g.lineWidth = .9 * (n.z || 1); g.strokeStyle = mezcla(col, (.18 + .4 * Math.min(1, l)) * za); g.beginPath();
        for (const [an, lg, cv2] of n.den) { const a2 = an + Math.sin(t * .5 + an) * .12, ex = n.x + Math.cos(a2) * (r + lg), ey = n.y + Math.sin(a2) * (r + lg);
          g.moveTo(n.x + Math.cos(a2) * r * .8, n.y + Math.sin(a2) * r * .8); g.quadraticCurveTo(n.x + Math.cos(a2 + cv2) * (r + lg * .6), n.y + Math.sin(a2 + cv2) * (r + lg * .6), ex, ey); }
        g.stroke(); }
      // cuerpo (soma) con núcleo brillante
      const so = g.createRadialGradient(n.x - r * .3, n.y - r * .3, r * .1, n.x, n.y, r);
      so.addColorStop(0, mezcla("#ffffff", (.35 + .55 * Math.min(1, l)) * za)); so.addColorStop(.35, mezcla(col, (.35 + .65 * Math.min(1, l)) * za)); so.addColorStop(1, mezcla(col, (.15 + .4 * Math.min(1, l)) * za));
      g.beginPath(); g.arc(n.x, n.y, r, 0, 6.283); g.fillStyle = so; g.fill();
      g.lineWidth = 1; g.strokeStyle = mezcla("#ffffff", (.12 + .45 * Math.min(1, l)) * za); g.stroke();
      g.globalCompositeOperation = "lighter";
    }
    g.globalCompositeOperation = "source-over";
    // etiquetas de las capas
    g.font = "10.5px system-ui,sans-serif"; g.fillStyle = document.body.dataset.theme === "suave" ? "rgba(65,54,74,.75)" : "rgba(255,255,255,.6)"; g.textAlign = "center";
    [["Juego", 0], ["IA", 2], ["", 3], ["Tu idioma", 4]].forEach(([txt, ci]) => { if (!txt) return; const xs = nodos.filter(n => n.capa === ci); if (!xs.length) return;
      const x = ci === 2 ? (xs[0].bx + nodos.find(n => n.capa === 3).bx) / 2 : xs[0].bx; g.fillText(txt, x, 18); });
    const m = nodos.find(n => n.c.id === "memoria"); if (m) { g.fillText("Memoria (atajo)", W * .48, m.by + 18); }

    const ocupado = impulsos.length || chispas.length || sinapsis.length || s.corriendo || nodos.some(n => n.luz > .02) || arrastre;
    if (ocupado || !s.terminado) raf = requestAnimationFrame(frame);
  }
  // color con alfa a partir de #hex o rgb()
  const cache = new Map();
  function mezcla(c, a) {
    let rgb = cache.get(c);
    if (!rgb) { const x = document.createElement("canvas").getContext("2d"); x.fillStyle = c; const v = x.fillStyle; rgb = v[0] === "#" ? [1, 3, 5].map(i => parseInt(v.slice(i, i + 2), 16)) : (v.match(/\d+/g) || [255, 255, 255]).slice(0, 3); cache.set(c, rgb); }
    return `rgba(${rgb[0]},${rgb[1]},${rgb[2]},${Math.max(0, Math.min(1, a)).toFixed(3)})`;
  }
  function despertar() { if (!raf && visible && config.activa && !document.hidden) { tAnt = 0; raf = requestAnimationFrame(frame); } }

  /* ---------- interacción ---------- */
  const punto = e => { const r = cv.getBoundingClientRect(); return [e.clientX - r.left, e.clientY - r.top]; };
  const cerca = (x, y) => { let mejor = null, d = 16; for (const n of nodos) { const k = Math.hypot(n.x - x, n.y - y); if (k < d) { d = k; mejor = n; } } return mejor; };
  function info(n, x, y) {
    if (!n) { globo.classList.remove("ver"); cv.style.cursor = "crosshair"; return; }
    cv.style.cursor = "grab";
    let extra = "";
    if (n.c.id === "salida" && s.muestras.length) extra = "<i>Clic: ver una frase traducida</i>";
    if (n.c.id === "memoria") extra = "<i>Lo que ya se tradujo antes vuelve sin gastar IA</i>";
    globo.innerHTML = `<b>${n.c.nombre}</b>${n.c.info(s)}${extra}`;
    globo.style.left = Math.min(W - 270, Math.max(6, x + 12)) + "px"; globo.style.top = Math.max(6, Math.min(H - 70, y - 10)) + "px"; globo.classList.add("ver");
  }
  cv.addEventListener("pointermove", e => {
    const [x, y] = punto(e);
    if (arrastre) { arrastre.n.x = x; arrastre.n.y = y; arrastre.movio = true; return; }
    const n = cerca(x, y); encima = n; info(n, x, y); despertar();
  });
  cv.addEventListener("pointerleave", () => { encima = null; info(null); });
  cv.addEventListener("pointerdown", e => {
    const [x, y] = punto(e), n = cerca(x, y);
    if (n) { arrastre = { n, movio: false }; cv.setPointerCapture(e.pointerId); cv.style.cursor = "grabbing"; }
    despertar();
  });
  cv.addEventListener("pointerup", e => {
    const [x, y] = punto(e);
    if (arrastre) {
      const n = arrastre.n; if (!arrastre.movio) {
        n.luz = 1.5;
        if (n.c.id === "salida" && s.muestras.length) { const [o, tr] = s.muestras[n.i % s.muestras.length]; globo.innerHTML = `<b>Frase traducida</b>${limpiar(o)}<i>→ ${limpiar(tr)}</i>`; globo.classList.add("ver"); }
        else salidas(n).forEach(e2 => { e2.luz = 1; e2.b.luz += .5; });
      }
      arrastre = null; cv.style.cursor = "grab";
    } else { for (let k = 0; k < 10; k++) chispa(x, y, colA); lanzar("ia"); }
    despertar();
  });
  cv.addEventListener("dblclick", () => { caja.classList.toggle("grande"); setTimeout(medir, 30); });
  addEventListener("keydown", e => { if (e.key === "Escape" && caja.classList.contains("grande")) { caja.classList.remove("grande"); setTimeout(medir, 30); } });
  const limpiar = t => String(t).replace(/\\[A-Za-z]+\[[^\]]*\]|\\[A-Za-z{}|.!<>^$]/g, "").replace(/[&<>]/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[c])).slice(0, 140);

  // solo se dibuja si se ve
  new ResizeObserver(() => { medir(); despertar(); }).observe(cv);
  new IntersectionObserver(es => { visible = es[0].isIntersecting; if (visible) { leerColores(); despertar(); } }).observe(caja);
  document.addEventListener("visibilitychange", despertar);
  new MutationObserver(() => { leerColores(); despertar(); }).observe(document.body, { attributes: true, attributeFilter: ["data-theme", "class"] });
  leerColores(); medir(); despertar();
  return { progreso, linea, despertar, estado: () => Object.assign({}, s) };
}

/* ---------- enganche con REX ---------- */
function enganchar() {
  const cab = document.querySelector("#pag-traducir .progreso-cab");
  if (cab) montar(cab.parentElement);
  const T = root.__TAURI__;
  if (T && T.event) {
    T.event.listen("traduccion-progreso", e => { ultimo = e.payload; red && red.progreso(e.payload); });
    T.event.listen("traduccion-consola", e => red && red.linea(e.payload && e.payload.texto));
  }
}
if (document.readyState === "loading") addEventListener("DOMContentLoaded", enganchar, { once: true }); else enganchar();

/* demostración sin juego: simula una traducción de 1.200 frases */
function demo() {
  let p = { total: 1200, hechas: 0, desde_memoria: 0, fallidas: 0, reintentos: 0, frases_por_segundo: 0, muestras: [], terminado: false };
  const M = [["Hello, traveler!", "¡Hola, viajero!"], ["The door is locked.", "La puerta está cerrada con llave."], ["You obtained a Potion!", "¡Conseguiste una poción!"], ["Shall we rest here?", "¿Descansamos aquí?"]];
  const iv = setInterval(() => {
    const mem = p.hechas < 300 ? 60 : 0, nue = 6 + Math.floor(Math.random() * 10);
    p = Object.assign({}, p, { hechas: Math.min(p.total, p.hechas + mem + nue), desde_memoria: p.desde_memoria + mem, frases_por_segundo: 9 + Math.random() * 4,
      fallidas: p.fallidas + (Math.random() < .08 ? 1 : 0), reintentos: p.reintentos + (Math.random() < .1 ? 1 : 0), muestras: [M[Math.floor(Math.random() * M.length)]] });
    if (p.hechas + p.fallidas >= p.total) { p.terminado = true; clearInterval(iv); }
    red && red.progreso(p);
  }, 400);
  return () => clearInterval(iv);
}

root.RexRed = { montar: el => (red = montar(el) || red), progreso: p => red && red.progreso(p), linea: t => red && red.linea(t), demo, config, version: "1.1.0" };
})(window);
