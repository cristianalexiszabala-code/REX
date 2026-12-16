/*! REX Bienvenida v1.0 · saludo en pantalla negra que se hunde o se disuelve en el inicio
 *  Uso:
 *    const r = await RexBienvenida.mostrar({
 *      nombre: 'Chris', saludo: 'Buenas noches, bienvenido de nuevo,', linea2: '¿Qué más pues?',
 *      version: '0.31.0', textoVersion: 'Estás en la actualización', colores: ['#ffd9a0', '#ff8a3d'],
 *      decir: () => Voz.decir(...),   // opcional: la voz (si devuelve una promesa, espera a que termine)
 *      sonido: () => acorde(),        // opcional: sonido al empezar
 *      duracion: 'completa' | 'corta', salida: 'hundir' | 'disolver' | 'portal',
 *      objetivo: document.querySelector('main')   // lo que aparece detrás (se acerca al revelarse)
 *    });
 *    // La promesa se cumple cuando EMPIEZA la salida: monta el inicio en ese momento y se verá
 *    // aparecer a través de la pantalla negra. r.terminado se cumple cuando ya no queda nada encima.
 *  Clic, Espacio, Enter o Esc lo saltan. Respeta "reducir movimiento" del sistema.
 */
(function (root) {
'use strict';
const SALIDAS = ['hundir', 'disolver', 'portal'];
const config = { salida: 'hundir', duracion: 'completa', particulas: true, mostrar: true };
// Lo que eligió el jugador en Ajustes (rex-ajustes.js lo guarda aquí para la próxima vez que se abra REX).
try { Object.assign(config, JSON.parse(localStorage.getItem('rex.bienvenida') || '{}')); } catch (e) {}

const CSS = `
.rxb{position:fixed;inset:0;z-index:2147483000;color:#f5f1ff;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;overflow:hidden;cursor:pointer;user-select:none;-webkit-user-select:none}
.rxb canvas{position:absolute;inset:0;width:100%;height:100%;display:block}.rxb .rxb-negro{inset:-12px;width:calc(100% + 24px);height:calc(100% + 24px)}
.rxb-cont{position:absolute;inset:0;display:grid;place-items:center;text-align:center;pointer-events:none;perspective:900px}
.rxb-caja{display:grid;justify-items:center;padding:0 6vw;transform-origin:50% 55%;will-change:transform,filter,opacity}
.rxb-logo{width:clamp(54px,6vw,78px);height:auto;overflow:visible;margin-bottom:18px}
.rxb-logo .r{fill:none;stroke:url(#rxbG);stroke-width:26;stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:520;stroke-dashoffset:520;animation:rxbTrazo 1.1s var(--d0) cubic-bezier(.65,0,.35,1) forwards;filter:drop-shadow(0 0 10px var(--b))}
.rxb-logo .b{fill:var(--a);opacity:0;transform-origin:160px 185px;animation:rxbRayo .55s calc(var(--d0) + .85s) cubic-bezier(.2,1.6,.4,1) forwards;filter:drop-shadow(0 0 14px var(--b))}
.rxb-marca{letter-spacing:.85em;margin-left:.85em;font-weight:700;font-size:13px;opacity:0;animation:rxbAbre 1.4s calc(var(--d0) + .6s) cubic-bezier(.2,.8,.2,1) forwards}
.rxb-hola{font-weight:300;font-size:clamp(18px,2.3vw,27px);margin-top:30px;min-height:1.3em}
.rxb-hola i,.rxb-l2 i{font-style:normal;display:inline-block;opacity:0;filter:blur(10px);transform:translateY(14px);animation:rxbPalabra .9s cubic-bezier(.2,.8,.2,1) forwards;white-space:pre}
.rxb-nombre{position:relative;font-size:clamp(52px,9.5vw,136px);font-weight:800;line-height:1.04;letter-spacing:-.02em;margin:4px 0 0;overflow-wrap:anywhere}
.rxb-nombre span{display:inline-block;opacity:0;background:linear-gradient(110deg,var(--a) 0%,#fff 40%,var(--b) 60%,var(--a) 100%);background-size:250% 100%;background-position:100% 0;-webkit-background-clip:text;background-clip:text;color:transparent;animation:rxbLetra .9s cubic-bezier(.2,.8,.2,1) forwards,rxbBrillo 3.4s ease-in-out infinite;filter:drop-shadow(0 0 28px color-mix(in srgb,var(--b) 55%,transparent))}
.rxb-l2{font-weight:300;font-size:clamp(16px,1.8vw,21px);opacity:.85;margin-top:12px;min-height:1.3em}
.rxb-ver{position:relative;display:inline-flex;gap:8px;align-items:center;margin-top:30px;padding:10px 20px;border-radius:999px;font-size:15px;opacity:0;transform:translateY(12px) scale(.96);animation:rxbSube .8s var(--dv) cubic-bezier(.2,.8,.2,1) forwards;background:rgba(255,255,255,.05);backdrop-filter:blur(8px)}
.rxb-ver::before{content:"";position:absolute;inset:0;border-radius:inherit;padding:1px;background:conic-gradient(from var(--rxb-ang,0deg),transparent 0 55%,var(--a) 75%,var(--b) 88%,transparent);-webkit-mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);mask:linear-gradient(#000 0 0) content-box exclude,linear-gradient(#000 0 0);animation:rxbGiro 3s linear infinite}
.rxb-ver b{color:var(--a);font-weight:700}
.rxb-saltar{position:absolute;left:0;right:0;bottom:24px;text-align:center;font-size:12.5px;letter-spacing:.04em;opacity:0;animation:rxbAparece 1s 1.8s forwards;color:rgba(255,255,255,.42);pointer-events:none}
.rxb.sale .rxb-saltar{animation:none;opacity:0;transition:opacity .3s}
@property --rxb-ang{syntax:'<angle>';inherits:false;initial-value:0deg}
@keyframes rxbGiro{to{--rxb-ang:360deg}}
@keyframes rxbTrazo{to{stroke-dashoffset:0}}
@keyframes rxbRayo{0%{opacity:0;transform:scale(.3) rotate(-25deg)}60%{opacity:1}100%{opacity:1;transform:none}}
@keyframes rxbAbre{0%{opacity:0;letter-spacing:.1em;filter:blur(8px)}100%{opacity:.75;letter-spacing:.85em;filter:none}}
@keyframes rxbPalabra{to{opacity:1;filter:none;transform:none}}
@keyframes rxbLetra{0%{opacity:0;transform:translateY(.32em) scale(.9);filter:blur(14px) drop-shadow(0 0 0 transparent)}100%{opacity:1;transform:none}}
@keyframes rxbBrillo{0%,100%{background-position:100% 0}50%{background-position:0 0}}
@keyframes rxbSube{to{opacity:1;transform:none}}
@keyframes rxbAparece{to{opacity:1}}
@media (prefers-reduced-motion:reduce){.rxb *{animation-duration:.01s!important;animation-delay:0s!important}}
`;
let cssListo = false;
function css() { if (cssListo) return; cssListo = true; const s = document.createElement('style'); s.id = 'rex-bienvenida-css'; s.textContent = CSS; document.head.append(s); }

const esc = t => String(t ?? '').replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const hex = c => { c = String(c).replace('#', ''); if (c.length === 3) c = [...c].map(x => x + x).join(''); const n = parseInt(c, 16) || 0; return [n >> 16 & 255, n >> 8 & 255, n & 255]; };
const suave = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const easeOut = t => 1 - Math.pow(1 - Math.min(1, Math.max(0, t)), 3);
const easeIn = t => { t = Math.min(1, Math.max(0, t)); return t * t * t; };
const reduceMov = () => root.matchMedia && root.matchMedia('(prefers-reduced-motion: reduce)').matches;

/* ruido de valor 2D, para la disolución con bordes de luz */
function mapaRuido(w, h, sem) {
  let s = sem || 1337; const rnd = () => (s = (s * 16807) % 2147483647) / 2147483647;
  const out = new Float32Array(w * h);
  for (const [esc_, peso] of [[6, .3], [14, .4], [34, .3]]) {
    const gw = Math.ceil(w / esc_) + 2, gh = Math.ceil(h / esc_) + 2, g = new Float32Array(gw * gh).map(rnd);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) {
      const fx = x / esc_, fy = y / esc_, x0 = fx | 0, y0 = fy | 0, tx = fx - x0, ty = fy - y0;
      const sx = tx * tx * (3 - 2 * tx), sy = ty * ty * (3 - 2 * ty);
      const a = g[y0 * gw + x0], b = g[y0 * gw + x0 + 1], c = g[(y0 + 1) * gw + x0], d = g[(y0 + 1) * gw + x0 + 1];
      out[y * w + x] += peso * ((a + (b - a) * sx) + ((c + (d - c) * sx) - (a + (b - a) * sx)) * sy);
    }
  }
  return out;
}

let activa = null;
function mostrar(op) {
  if (activa) activa.salir();
  css();
  const o = Object.assign({ nombre: '', saludo: 'Bienvenido,', linea2: '', version: '', textoVersion: 'Estás en la actualización',
    colores: ['#c9b6ff', '#ff6ad5'], duracion: config.duracion, salida: config.salida, textoSaltar: 'Clic, Espacio o Esc para continuar',
    objetivo: null, decir: null, sonido: null, alSalir: null, particulas: config.particulas }, op || {});
  if (!SALIDAS.includes(o.salida)) o.salida = 'hundir';
  const corta = o.duracion === 'corta', quieto = reduceMov();
  const [a, b] = o.colores, A = hex(a), B = hex(b);
  const d0 = corta ? .15 : .35;                       // logo
  const dHola = d0 + (corta ? .5 : 1.15);             // saludo
  const dNombre = dHola + (corta ? .35 : .55);        // nombre (partículas antes)
  const dL2 = dNombre + .45 + o.nombre.length * .05;
  const dVer = dL2 + (o.linea2 ? .45 : .1);
  const minimo = (dVer + (corta ? 1.2 : 2.6)) * 1000;

  /* --- DOM --- */
  const c = document.createElement('div'); c.className = 'rxb'; c.setAttribute('role', 'dialog'); c.setAttribute('aria-label', `${o.saludo} ${o.nombre}`);
  c.style.cssText = `--a:${a};--b:${b};--d0:${d0}s;--dv:${dVer}s`;
  const palabras = (txt, d) => esc(txt).split(/(\s+)/).map((w, i) => w.trim() ? `<i style="animation-delay:${(d + i * .045).toFixed(3)}s">${w}</i>` : w).join('');
  const letras = [...o.nombre].map((ch, i) => `<span style="animation-delay:${(dNombre + .55 + i * .05).toFixed(3)}s,${(dNombre + 1.6 + i * .05).toFixed(3)}s">${ch === ' ' ? '&nbsp;' : esc(ch)}</span>`).join('');
  c.innerHTML = `<canvas class="rxb-negro"></canvas><canvas class="rxb-fx"></canvas>
    <div class="rxb-cont"><div class="rxb-caja">
      <svg class="rxb-logo" viewBox="60 40 170 200" aria-hidden="true"><defs><linearGradient id="rxbG" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#fff"/><stop offset=".5" stop-color="${a}"/><stop offset="1" stop-color="${b}"/></linearGradient></defs>
        <path class="r" pathLength="520" d="M84 200 V60 H142 A43 43 0 0 1 142 146 H84"/><path class="b" d="M116 150 L178 150 L157 175 L212 220 L122 186 L146 167 Z"/></svg>
      <div class="rxb-marca">REX</div>
      <div class="rxb-hola">${palabras(o.saludo, dHola)}</div>
      <div class="rxb-nombre" aria-hidden="true">${letras}</div>
      ${o.linea2 ? `<div class="rxb-l2">${palabras(o.linea2, dL2)}</div>` : ''}
      ${o.version ? `<div class="rxb-ver">${esc(o.textoVersion)} <b>${esc(o.version)}</b></div>` : ''}
    </div></div>
    <div class="rxb-saltar">${esc(o.textoSaltar)}</div>`;
  document.body.append(c);
  const negro = c.querySelector('.rxb-negro'), fx = c.querySelector('.rxb-fx'), caja = c.querySelector('.rxb-caja'), nomEl = c.querySelector('.rxb-nombre');
  const gN = negro.getContext('2d'), g = fx.getContext('2d');
  const dpr = Math.min(1.5, root.devicePixelRatio || 1);
  let W = 0, H = 0;
  function medir() { W = innerWidth; H = innerHeight; for (const cv of [negro, fx]) { cv.width = Math.round(W * dpr); cv.height = Math.round(H * dpr); } g.setTransform(dpr, 0, 0, dpr, 0, 0); }
  medir(); addEventListener('resize', medir);

  /* --- ruido para la salida --- */
  const NW = 192, NH = 108, ruido = mapaRuido(NW, NH, 7 + (o.nombre.length * 131));
  const img = new ImageData(NW, NH), tmp = document.createElement('canvas'); tmp.width = NW; tmp.height = NH; const gT = tmp.getContext('2d');

  /* --- polvo de estrellas que cae hacia el centro --- */
  const polvo = Array.from({ length: quieto ? 0 : 140 }, () => ({ a: Math.random() * Math.PI * 2, r: Math.random(), v: .02 + Math.random() * .05, s: .4 + Math.random() * 1.2, k: Math.random() }));

  /* --- partículas que forman el nombre --- */
  let parts = [], partsListas = false;
  function prepararParticulas() {
    if (!o.particulas || quieto || !o.nombre) return;
    const r = nomEl.getBoundingClientRect(), cs = getComputedStyle(nomEl);
    const off = document.createElement('canvas'), w = Math.ceil(r.width), h = Math.ceil(r.height); if (!w || !h) return;
    off.width = w; off.height = h; const go = off.getContext('2d');
    go.font = `${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`; go.textAlign = 'center'; go.textBaseline = 'middle'; go.fillStyle = '#fff';
    // por si hay salto de línea en nombres largos, dibujar cada letra en su sitio real
    const spans = nomEl.querySelectorAll('span');
    spans.forEach(s => { const q = s.getBoundingClientRect(); go.fillText(s.textContent, q.left - r.left + q.width / 2, q.top - r.top + q.height / 2); });
    const dat = go.getImageData(0, 0, w, h).data, paso = Math.max(3, Math.round(Math.sqrt(w * h / 1700)));
    const R = Math.hypot(W, H) * .6;
    for (let y = 0; y < h; y += paso) for (let x = 0; x < w; x += paso) {
      if (dat[(y * w + x) * 4 + 3] < 140) continue;
      const ang = Math.random() * Math.PI * 2, rr = R * (.7 + Math.random() * .5), mix = x / w;
      parts.push({ tx: r.left + x, ty: r.top + y, x: W / 2 + Math.cos(ang) * rr, y: H / 2 + Math.sin(ang) * rr, vx: -Math.sin(ang) * 6, vy: Math.cos(ang) * 6,
        col: [A[0] + (B[0] - A[0]) * mix, A[1] + (B[1] - A[1]) * mix, A[2] + (B[2] - A[2]) * mix], s: .8 + Math.random() * 1.4, f: Math.random() * 6.28, ret: Math.random() * .35 });
    }
    partsListas = true;
  }

  /* --- voz --- */
  let hablando = false, resolverVoz; const vozFin = new Promise(r => (resolverVoz = r));
  setTimeout(() => { try { o.sonido && o.sonido(); } catch (e) {} }, d0 * 1000 + 250);
  if (!o.decir) resolverVoz();
  else setTimeout(() => {
    let r = null; try { r = o.decir(); } catch (e) { return resolverVoz(); }
    hablando = true; const listo = () => { hablando = false; resolverVoz(); };
    if (r && typeof r.then === 'function') { r.then(listo, listo); return; }
    // sin promesa: seguir mientras la voz de Windows esté hablando
    const ss = root.speechSynthesis, ini = performance.now();
    const mira = () => { const t = performance.now() - ini; if ((ss && ss.speaking) || t < 700) { if (t < 12000) return setTimeout(mira, 200); } listo(); };
    setTimeout(mira, 200);
  }, (dHola + .1) * 1000);
  const hablaAhora = () => hablando || (root.speechSynthesis && speechSynthesis.speaking);

  /* --- bucle de dibujo --- */
  const t0 = performance.now(); let saliendo = 0, tSal = 0, raf = 0, nivelVoz = 0, sacudida = 0;
  const salDur = quieto ? 450 : (corta ? 1300 : 1900);
  function frame(now) {
    const t = (now - t0) / 1000, ts = saliendo ? Math.min(1, (now - tSal) / salDur) : 0;
    // pantalla negra (con su salida)
    gN.setTransform(1, 0, 0, 1, 0, 0); gN.clearRect(0, 0, negro.width, negro.height);
    if (!saliendo) { gN.fillStyle = '#000'; gN.fillRect(0, 0, negro.width, negro.height); }
    else if (o.salida === 'portal') {
      const cx = negro.width / 2, cy = negro.height * .52, R = Math.hypot(cx, cy) * 1.15 * easeIn(ts * 1.05) + 1, borde = Math.max(30, R * .25);
      gN.fillStyle = '#000'; gN.fillRect(0, 0, negro.width, negro.height);
      gN.globalCompositeOperation = 'destination-out';
      const gr = gN.createRadialGradient(cx, cy, Math.max(0, R - borde), cx, cy, R); gr.addColorStop(0, 'rgba(0,0,0,1)'); gr.addColorStop(1, 'rgba(0,0,0,0)');
      gN.fillStyle = gr; gN.beginPath(); gN.arc(cx, cy, R, 0, 7); gN.fill(); gN.globalCompositeOperation = 'source-over';
      // anillo de luz en el borde del portal
      gN.strokeStyle = `rgba(${A},${(1 - ts) * .9})`; gN.lineWidth = 3 * dpr; gN.shadowColor = b; gN.shadowBlur = 30 * dpr;
      gN.beginPath(); gN.arc(cx, cy, Math.max(0, R - borde * .5), 0, 7); gN.stroke(); gN.shadowBlur = 0;
    } else {
      // disolver / hundir: ruido con borde de luz; al hundirse, la oscuridad se va hacia abajo
      const umbral = -.12 + easeIn(ts) * .25 + ts * 1.1, banda = .06, px = img.data;
      for (let y = 0, i = 0; y < NH; y++) {
        const sesgo = o.salida === 'hundir' ? (y / NH) * .55 - .2 : 0;   // arriba se aclara primero: la oscuridad se hunde
        for (let x = 0; x < NW; x++, i++) {
          const n = ruido[i] * (o.salida === 'hundir' ? .55 : 1) + sesgo + (o.salida === 'hundir' ? .2 : 0);
          const k = i * 4, d = n - umbral;           // d<0: ya se ve el inicio
          if (d < -banda) { px[k + 3] = 0; continue; }
          const brillo = Math.abs(d) < banda * .5 ? Math.pow(1 - Math.abs(d) / (banda * .5), 2) * (1 - ts * .5) : 0, al = d < 0 ? suave(-banda, 0, d) : 1;
          px[k] = A[0] * brillo; px[k + 1] = A[1] * brillo; px[k + 2] = A[2] * brillo; px[k + 3] = 255 * Math.min(1, al + brillo * .45);
        }
      }
      gT.putImageData(img, 0, 0); gN.imageSmoothingEnabled = true; gN.imageSmoothingQuality = 'high';
      gN.drawImage(tmp, 0, 0, negro.width, negro.height);
    }

    // efectos
    g.clearRect(0, 0, W, H);
    const cx = W / 2, cy = H / 2, aEnt = suave(0, .8, t) * (1 - ts);
    // destello horizontal al principio
    if (!quieto && t < d0 + 1.6) {
      const k = suave(d0, d0 + .7, t), f = 1 - suave(d0 + .7, d0 + 1.6, t), ly = cy - Math.min(H * .22, 150);
      const gr = g.createLinearGradient(cx - W * .5 * k, 0, cx + W * .5 * k, 0);
      gr.addColorStop(0, 'rgba(0,0,0,0)'); gr.addColorStop(.5, `rgba(${A},${.85 * f})`); gr.addColorStop(1, 'rgba(0,0,0,0)');
      g.fillStyle = gr; g.fillRect(cx - W * .5 * k, ly, W * k, 1.2);
      const halo = g.createRadialGradient(cx, ly, 0, cx, ly, 260 * k + 1); halo.addColorStop(0, `rgba(${B},${.25 * f})`); halo.addColorStop(1, 'rgba(0,0,0,0)');
      g.fillStyle = halo; g.fillRect(cx - 300, ly - 300, 600, 600);
    }
    // resplandor de fondo que respira
    if (aEnt > 0) {
      const res = g.createRadialGradient(cx, cy * 1.05, 0, cx, cy * 1.05, Math.max(W, H) * .55);
      const resp = .1 + Math.sin(t * 1.3) * .025 + nivelVoz * .08;
      res.addColorStop(0, `rgba(${B},${resp * aEnt})`); res.addColorStop(.5, `rgba(${A},${resp * .3 * aEnt})`); res.addColorStop(1, 'rgba(0,0,0,0)');
      g.fillStyle = res; g.fillRect(0, 0, W, H);
    }
    // polvo
    const Rmax = Math.hypot(W, H) * .55;
    for (const p of polvo) {
      p.r -= p.v * .016 * (saliendo ? -6 * ts - 1 : 1); if (p.r < .02) { p.r = 1; p.a = Math.random() * 6.28; } if (p.r > 1.2) p.r = 1.2;
      const x = cx + Math.cos(p.a + t * .05) * p.r * Rmax, y = cy + Math.sin(p.a + t * .05) * p.r * Rmax * .8;
      g.fillStyle = `rgba(${p.k > .5 ? A : B},${(.15 + .45 * (1 - p.r)) * aEnt})`; g.fillRect(x, y, p.s, p.s);
    }
    // partículas del nombre
    if (!partsListas && t > dNombre - .25) prepararParticulas();
    if (parts.length) {
      const tn = t - dNombre, llegar = suave(-.2, .9, tn), apaga = suave(.5, 1.6, tn);
      g.globalCompositeOperation = 'lighter';
      for (const p of parts) {
        if (!saliendo) {
          const k = .012 + .05 * llegar; p.vx += (p.tx - p.x) * k; p.vy += (p.ty - p.y) * k; p.vx *= .84; p.vy *= .84;
        } else {
          // al salir: se hunden (gravedad) o estallan hacia fuera
          if (o.salida === 'hundir') { p.vy += .35 + p.ret; p.vx *= .99; }
          else { const dx = p.x - cx, dy = p.y - cy, d = Math.hypot(dx, dy) || 1; p.vx += dx / d * (.6 + p.ret); p.vy += dy / d * (.6 + p.ret); }
        }
        p.x += p.vx; p.y += p.vy;
        const al = saliendo ? (1 - ts) * (.25 + p.ret) : (1 - apaga * .82) * suave(-.1, .3, tn) + Math.max(0, Math.sin(t * 3 + p.f)) * .12 * apaga;
        if (al <= .01) continue;
        g.fillStyle = `rgba(${p.col[0] | 0},${p.col[1] | 0},${p.col[2] | 0},${al})`;
        g.fillRect(p.x - p.s / 2, p.y - p.s / 2, p.s, p.s);
      }
      g.globalCompositeOperation = 'source-over';
    }
    // ondas de la voz bajo la versión
    nivelVoz += ((hablaAhora() && !saliendo ? 1 : 0) - nivelVoz) * .08;
    if (nivelVoz > .01) {
      const vr = (c.querySelector('.rxb-ver') || nomEl).getBoundingClientRect(), by = vr.bottom + 26, n = 36, ancho = 4, sep = 3.5, x0 = cx - (n * (ancho + sep)) / 2;
      for (let i = 0; i < n; i++) {
        const env = Math.sin(Math.PI * (i + .5) / n), amp = (Math.sin(t * 9 + i * .7) * .5 + .5) * (Math.sin(t * 5.3 - i * 1.3) * .5 + .5);
        const hh = 2 + 18 * env * amp * nivelVoz, mix = i / n;
        g.fillStyle = `rgba(${A[0] + (B[0] - A[0]) * mix | 0},${A[1] + (B[1] - A[1]) * mix | 0},${A[2] + (B[2] - A[2]) * mix | 0},${.75 * nivelVoz})`;
        g.beginPath(); g.roundRect ? g.roundRect(x0 + i * (ancho + sep), by - hh / 2, ancho, hh, 2) : g.rect(x0 + i * (ancho + sep), by - hh / 2, ancho, hh); g.fill();
      }
    }
    // texto: un leve balanceo 3D mientras está; al salir se hunde o se difumina
    if (!quieto) {
      if (!saliendo) { sacudida = Math.sin(t * .7) * 1.2; caja.style.transform = `rotateX(${sacudida}deg) rotateY(${Math.cos(t * .5) * 1.5}deg)`; }
      else {
        const e = easeIn(Math.min(1, ts * 1.25));
        if (o.salida === 'hundir') caja.style.transform = `translateY(${e * 18}vh) translateZ(${-e * 420}px) rotateX(${e * 26}deg)`;
        else if (o.salida === 'portal') caja.style.transform = `translateZ(${e * 520}px)`;
        else caja.style.transform = `scale(${1 + e * .06})`;
        caja.style.filter = `blur(${e * 14}px)`; caja.style.opacity = String(1 - easeOut(ts * 1.3));
      }
    } else if (saliendo) caja.style.opacity = String(1 - ts);
    // lo de atrás se acerca un poco mientras se revela
    if (saliendo && objetivo) { const e = easeOut(ts); objetivo.style.transform = `scale(${1.045 - .045 * e})`; objetivo.style.filter = e < 1 ? `blur(${(1 - e) * 6}px)` : ''; }
    if (saliendo && ts >= 1) return terminar();
    raf = requestAnimationFrame(frame);
  }

  let objetivo = null, resolverInicio, resolverFin;
  const terminado = new Promise(r => (resolverFin = r));
  const empieza = new Promise(r => (resolverInicio = r));
  function salir() {
    if (saliendo) return; saliendo = 1; tSal = performance.now(); c.classList.add('sale'); c.style.cursor = 'default';
    removeEventListener('keydown', tecla); c.removeEventListener('click', salir);
    objetivo = o.objetivo || document.querySelector('[data-rx-app]') || document.querySelector('body > .app') || null;
    if (o.salida !== 'portal' && !quieto) negro.style.filter = 'blur(5px)';
    if (objetivo) { objetivo.style.transformOrigin = '50% 50%'; objetivo.style.transform = 'scale(1.045)'; objetivo.style.filter = 'blur(6px)'; }
    resolverInicio({ terminado });
  }
  function terminar() {
    cancelAnimationFrame(raf); removeEventListener('resize', medir); c.remove();
    if (objetivo) { objetivo.style.transform = ''; objetivo.style.filter = ''; objetivo.style.transformOrigin = ''; }
    try { o.alSalir && o.alSalir(); } catch (e) {}
    resolverFin();
  }
  const tecla = e => { if ([' ', 'Escape', 'Enter'].includes(e.key)) { e.preventDefault(); salir(); } };
  addEventListener('keydown', tecla); c.addEventListener('click', salir);
  activa = { salir }; terminado.then(() => { if (activa && activa.salir === salir) activa = null; });
  // termina sola: cuando pasó el mínimo y la voz acabó (máximo 11 s)
  Promise.all([new Promise(r => setTimeout(r, minimo)), Promise.race([vozFin.then(() => new Promise(r => setTimeout(r, 300))), new Promise(r => setTimeout(r, 11000))])]).then(salir);
  raf = requestAnimationFrame(frame);
  empieza.terminado = terminado;
  return empieza;
}

root.RexBienvenida = { mostrar, saltar: () => activa && activa.salir(), activa: () => !!activa, config, SALIDAS, version: '1.0.0' };
if (typeof module === 'object' && module.exports) module.exports = root.RexBienvenida;
})(typeof window !== 'undefined' ? window : this);
