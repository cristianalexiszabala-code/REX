/*! REX Carga v1.2 · pantalla de carga animada con progreso real
 *  await RexCarga.mostrar({
 *    version: '0.31.0', fondos: fondoMontado, fondo: 'aurora',
 *    tareas: [ { texto: 'Leyendo tu biblioteca', peso: 2, fn: async (avance) => { ...; avance(0.5); ... } }, ... ]
 *  });
 *  Cada tarea puede informar su avance interno con avance(0..1). Si una tarea falla y no es "critica", se sigue.
 */
(function (root) {
'use strict';
const ACENTO_DEF = ['#c9b6ff', '#7aa2ff'];
const CSS = `
.rxc{position:fixed;inset:0;z-index:70;display:grid;place-items:center;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;color:#f5f1ff;background:radial-gradient(ellipse at 50% 45%,rgba(0,0,0,.25),rgba(0,0,0,.78) 75%);transition:opacity .7s ease,filter .7s ease}
.rxc{backdrop-filter:blur(16px) brightness(.6);-webkit-backdrop-filter:blur(16px) brightness(.6)}
.rxc.fin{opacity:0;filter:blur(8px);pointer-events:none}
.rxc *{box-sizing:border-box}
.rxc-c{width:min(460px,86vw);display:grid;justify-items:center;gap:22px}
.rxc svg{width:min(300px,60vw);height:auto;overflow:visible;filter:drop-shadow(0 0 18px color-mix(in srgb,var(--b) 55%,transparent))}
.rxc svg path{fill:none;stroke:url(#rxcG);stroke-width:7;stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:var(--l);stroke-dashoffset:var(--l);animation:rxcTraza 1.6s cubic-bezier(.65,0,.35,1) forwards}
.rxc svg path:nth-child(2){animation-delay:.25s}.rxc svg path:nth-child(3){animation-delay:.5s}
.rxc svg .rel{fill:url(#rxcG);opacity:0;animation:rxcRelleno .9s 1.5s ease forwards}
.rxc-anillo{position:absolute;width:min(520px,95vw);aspect-ratio:1;border-radius:50%;border:1px solid color-mix(in srgb,var(--a) 30%,transparent);animation:rxcGira 14s linear infinite;mask:conic-gradient(#000 0 25%,transparent 45% 100%);-webkit-mask:conic-gradient(#000 0 25%,transparent 45% 100%);pointer-events:none}
.rxc-anillo.b{width:min(420px,80vw);animation-duration:9s;animation-direction:reverse;border-color:color-mix(in srgb,var(--b) 35%,transparent)}
.rxc-barra{width:100%;height:6px;border-radius:6px;background:rgba(255,255,255,.1);overflow:hidden;position:relative}
.rxc-zona{position:relative;width:100%}.rxc-chispas{position:absolute;left:-20px;top:-40px;width:calc(100% + 40px);height:86px;pointer-events:none}
.rxc-barra i{position:absolute;inset:0 auto 0 0;width:0;border-radius:6px;background:linear-gradient(90deg,var(--a),var(--b));box-shadow:0 0 16px var(--b)}
.rxc-barra i::after{content:"";position:absolute;inset:0;background:linear-gradient(90deg,transparent,rgba(255,255,255,.55),transparent);background-size:40% 100%;background-repeat:no-repeat;animation:rxcBrillo 1.4s linear infinite}
.rxc-fila{width:100%;display:flex;justify-content:space-between;gap:12px;font-size:14px;opacity:.85;min-height:1.5em}
.rxc-fila b{font-variant-numeric:tabular-nums;font-weight:600}
.rxc-tip{font-size:14px;opacity:.6;text-align:center;min-height:2.8em;max-width:420px;transition:opacity .5s}
.rxc-ver{position:absolute;bottom:20px;font-size:13px;opacity:.5}
.rxc-error{color:#ffb3b3}
.rxc-logo{width:88px;height:88px;border-radius:22px;filter:drop-shadow(0 0 22px color-mix(in srgb,var(--b) 60%,transparent));animation:rxcLogo .9s cubic-bezier(.2,1.4,.4,1) both}
@keyframes rxcLogo{from{opacity:0;transform:scale(.6) rotate(-8deg)}}
.rxc-btn{font:inherit;font-weight:600;color:#140e20;background:#f5f1ff;border:0;border-radius:12px;padding:11px 20px;min-height:44px;cursor:pointer}
@keyframes rxcTraza{to{stroke-dashoffset:0}}
@keyframes rxcRelleno{to{opacity:.16}}
@keyframes rxcGira{to{transform:rotate(360deg)}}
@keyframes rxcBrillo{from{background-position:-40% 0}to{background-position:140% 0}}
/* v1.2: intro según el fondo. Se ve el fondo (sin desenfoque) y un anillo de progreso como en el video */
.rxc.rxc-gar,.rxc.rxc-ojo{backdrop-filter:none;-webkit-backdrop-filter:none;background:radial-gradient(ellipse at 50% 50%,transparent 35%,rgba(0,0,0,.5) 100%)}
.rxc.rxc-fondo{backdrop-filter:blur(4px) brightness(.8);-webkit-backdrop-filter:blur(4px) brightness(.8);background:radial-gradient(ellipse at 50% 45%,transparent,rgba(0,0,0,.55) 80%)}
.rxc-aro{position:fixed;inset:0;width:100%;height:100%;pointer-events:none}
.rxc-gar .rxc-anillo,.rxc-ojo .rxc-anillo,.rxc-gar .rxc-zona,.rxc-ojo .rxc-zona,.rxc-gar .rxc-tip,.rxc-ojo .rxc-tip,.rxc-gar svg,.rxc-ojo svg{display:none}
.rxc-gar .rxc-c,.rxc-ojo .rxc-c{gap:10px;width:auto}
.rxc-gar .rxc-fila,.rxc-ojo .rxc-fila{flex-direction:column-reverse;align-items:center;gap:6px;opacity:1}
.rxc-gar .rxc-pct,.rxc-ojo .rxc-pct{font-size:clamp(34px,5vw,54px);font-weight:600;color:#fff;text-shadow:0 0 22px var(--a)}
.rxc-gar .rxc-txt,.rxc-ojo .rxc-txt{font-size:14px;letter-spacing:.08em;color:color-mix(in srgb,var(--a) 40%,#fff);opacity:.85}
.rxc-gar .rxc-logo{width:72px;height:72px}
.rxc-ojo .rxc-c{position:absolute;bottom:8vh}.rxc-ojo .rxc-logo{width:56px;height:56px}
@media(prefers-reduced-motion:reduce){.rxc *{animation-duration:.01s!important;animation-iteration-count:1!important}}
`;
const TIPS = [
  'Ctrl+K abre la paleta de comandos desde cualquier pantalla.',
  'En el centro de cuentas puedes cambiar tu fondo, tu voz y tu país.',
  'Mientras juegas, el fondo de REX se pausa para dejarle la GPU al juego.',
  'Los cheats van por motor: si REX reconoce el motor, ya sabe qué se puede hacer.',
  'Haz clic en el fondo: cada uno reacciona a su manera.',
  'Antes de editar un guardado, REX siempre hace una copia .bak.',
  'Puedes poner un PIN a tu perfil para que nadie toque tus partidas.'
];
// "REX" dibujado con trazos (viewBox 0 0 300 110)
const LETRAS = [
  'M20 95 V15 H62 C84 15 92 30 92 41 C92 55 80 66 62 66 H20 M58 66 L92 95',
  'M178 15 H118 V95 H178 M118 55 H166',
  'M205 15 L280 95 M280 15 L205 95'
];
function mostrar(op) {
  const o = Object.assign({ version: '', tareas: [], fondos: null, fondo: null, minimo: 1400, tips: TIPS, acento: null }, op || {});
  if (!document.getElementById('rxc-css')) { const st = document.createElement('style'); st.id = 'rxc-css'; st.textContent = CSS; document.head.append(st); }
  const F = o.fondos, BV = root.RexBienvenida;
  let calidadAntes = null, visto = 0;
  if (F && o.fondo) F.cambiar(o.fondo);
  // v1.2: la intro sigue al fondo (Gargantúa morado que se carga, ojo cerrado que se abre al final…); fondo propio = intro al azar
  const intro = F && BV && BV.cargaFondo && o.intro !== false && BV.config.mostrar !== false ? BV.cargaFondo(F, () => visto) : null;
  const modo = intro === 'agujero' ? 'gar' : intro === 'ojo' ? 'ojo' : intro ? 'fondo' : '';
  const ac = o.acento || (BV && BV.ARO && BV.ARO[intro]) || (root.RexPerfiles && RexPerfiles.ACENTO && RexPerfiles.ACENTO[intro || o.fondo]) || ACENTO_DEF;
  if (F && modo !== 'gar' && modo !== 'ojo') { calidadAntes = F.info().modo; F.calidad('baja'); }   // en Gargantúa y el ojo el fondo es la estrella
  if (intro && BV.verFondo) BV.verFondo();
  const el = document.createElement('div');
  el.className = 'rxc' + (modo ? ' rxc-' + modo : ''); el.setAttribute('role', 'progressbar'); el.setAttribute('aria-label', 'Cargando REX'); el.setAttribute('aria-valuemin', '0'); el.setAttribute('aria-valuemax', '100');
  el.style.cssText = `--a:${ac[0]};--b:${ac[1]}`;
  el.innerHTML = `<div class="rxc-anillo"></div><div class="rxc-anillo b"></div><div class="rxc-c">
    <img class="rxc-logo" src="logo/icono_128.png" alt="">
    <svg viewBox="0 0 300 110" aria-hidden="true"><defs><linearGradient id="rxcG" x1="0" x2="1"><stop offset="0" stop-color="${ac[0]}"/><stop offset=".5" stop-color="#fff"/><stop offset="1" stop-color="${ac[1]}"/></linearGradient></defs>
    ${LETRAS.map(d => `<path d="${d}"/>`).join('')}</svg>
    <div class="rxc-zona"><div class="rxc-barra"><i></i></div><canvas class="rxc-chispas"></canvas></div><div class="rxc-fila"><span class="rxc-txt">Preparando…</span><b class="rxc-pct">0 %</b></div>
    <div class="rxc-tip"></div></div><div class="rxc-ver"></div>${modo === 'gar' || modo === 'ojo' ? '<canvas class="rxc-aro"></canvas>' : ''}`;
  document.body.append(el);
  { const lg = el.querySelector('.rxc-logo'); if (lg) lg.addEventListener('error', () => lg.remove()); }
  el.querySelectorAll('path').forEach(p => p.style.setProperty('--l', Math.ceil(p.getTotalLength ? p.getTotalLength() : 400)));
  el.querySelector('.rxc-ver').textContent = o.version ? 'REX ' + o.version : '';
  const barra = el.querySelector('.rxc-barra i'), txt = el.querySelector('.rxc-txt'), pct = el.querySelector('.rxc-pct'), tip = el.querySelector('.rxc-tip');
  // consejos que rotan
  let ti = Math.floor(Math.random() * o.tips.length);
  const ponTip = () => { tip.style.opacity = 0; setTimeout(() => { tip.textContent = o.tips[ti++ % o.tips.length]; tip.style.opacity = .6; }, 400); };
  ponTip(); const tipT = setInterval(ponTip, 4200);
  // progreso suavizado (nunca retrocede)
  // chispas en la punta de la barra (partículas con gravedad)
  const cv = el.querySelector('.rxc-chispas'), cx = cv.getContext('2d'), dpr = Math.min(2, root.devicePixelRatio || 1);
  const reduce = root.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
  let parts = [];
  const tam = () => { cv.width = cv.clientWidth * dpr; cv.height = cv.clientHeight * dpr; };
  tam(); const roC = new ResizeObserver(tam); roC.observe(cv);
  function chispas(x, vel) {
    if (reduce || (BV && BV.config.chispas === false)) return;
    const n = Math.min(4, vel * 400 + .3);
    for (let i = 0; i < n; i++) if (Math.random() < n - i) parts.push({ x, y: 40, vx: -Math.random() * 1.6 - .2, vy: (Math.random() - .7) * 1.8, v: 1, r: Math.random() * 1.6 + .6 });
    cx.setTransform(dpr, 0, 0, dpr, 0, 0); cx.clearRect(0, 0, cv.width, cv.height); cx.globalCompositeOperation = 'lighter';
    parts = parts.filter(p => (p.v -= .022) > 0);
    for (const p of parts) { p.x += p.vx; p.y += p.vy; p.vy += .06; p.vx *= .985;
      cx.fillStyle = `rgba(255,${200 + 55 * p.v | 0},${230 * p.v | 0},${p.v})`; cx.beginPath(); cx.arc(p.x, p.y, p.r * (.5 + p.v * .5), 0, 6.283); cx.fill(); }
  }
  // anillo de progreso alrededor del centro (como el final del video): pista, arco con brillo, punta blanca y chispas que orbitan
  const aro = el.querySelector('.rxc-aro'), ga = aro && aro.getContext('2d');
  function pintarAro(p, t) {
    const W = aro.clientWidth, H = aro.clientHeight; if (aro.width !== Math.round(W * dpr)) { aro.width = Math.round(W * dpr); aro.height = Math.round(H * dpr); }
    ga.setTransform(dpr, 0, 0, dpr, 0, 0); ga.clearRect(0, 0, W, H);
    const cx = W / 2, cy = H / 2, r = Math.min(W, H) * .34, lw = Math.max(3, r * .022), a0 = -Math.PI / 2, a1 = a0 + p * 6.283;
    ga.lineCap = 'round'; ga.globalCompositeOperation = 'lighter';
    ga.lineWidth = lw * .8; ga.strokeStyle = 'rgba(255,255,255,.08)'; ga.beginPath(); ga.arc(cx, cy, r, 0, 6.283); ga.stroke();
    const gr = ga.createLinearGradient(cx - r, cy - r, cx + r, cy + r); gr.addColorStop(0, ac[0]); gr.addColorStop(1, ac[1]);
    ga.strokeStyle = gr; ga.shadowColor = ac[1]; ga.shadowBlur = r * .1; ga.lineWidth = lw; ga.beginPath(); ga.arc(cx, cy, r, a0, a1); ga.stroke(); ga.shadowBlur = 0;
    ga.fillStyle = '#fff'; ga.beginPath(); ga.arc(cx + Math.cos(a1) * r, cy + Math.sin(a1) * r, lw * 1.2, 0, 6.283); ga.fill();
    if (!reduce) for (let i = 0; i < 40; i++) { const an = i / 40 * 6.283 + t * (.6 + (i % 5) * .15), rr = r * (1.05 + .08 * Math.sin(i * 3.3 + t * 2));
      ga.globalAlpha = .3 + .3 * Math.sin(i + t * 3); ga.fillStyle = i % 2 ? ac[0] : ac[1]; ga.beginPath(); ga.arc(cx + Math.cos(an) * rr, cy + Math.sin(an) * rr, lw * .45, 0, 6.283); ga.fill(); }
    ga.globalAlpha = 1; ga.globalCompositeOperation = 'source-over';
  }
  let objetivo = 0, raf = 0;
  (function anima(now) { const antes = visto; visto += (objetivo - visto) * .12; if (objetivo - visto < .001) visto = objetivo;
    if (ga) pintarAro(visto, (now || 0) / 1000); else chispas(20 + visto * (cv.clientWidth - 40), visto - antes);
    barra.style.width = (visto * 100).toFixed(2) + '%'; const n = Math.round(visto * 100); pct.textContent = n + ' %'; el.setAttribute('aria-valuenow', n);
    raf = requestAnimationFrame(anima); })();
  const total = o.tareas.reduce((s, t) => s + (t.peso || 1), 0) || 1;
  const t0 = performance.now();
  const avisos = [], tiempos = [];
  // Las tareas corren a la vez (no dependen entre sí): la carga dura lo que la más lenta, no la suma.
  // Para el orden antiguo, una por una: RexCarga.mostrar({ enSerie: true, ... }).
  const correr = () => (o.enSerie ? enSerie() : aLaVez());
  const aLaVez = async () => {
    const parcial = o.tareas.map(() => 0), tCorre = performance.now(), pend = o.tareas.map(t => t.texto), fallos = [];
    const sube = () => { objetivo = Math.max(objetivo, o.tareas.reduce((s, t, i) => s + parcial[i] * (t.peso || 1), 0) / total); };
    const muestra = () => { txt.textContent = pend.length ? pend[0] + (pend.length > 1 ? ' (+' + (pend.length - 1) + ')' : '') + '…' : 'Listo'; };
    txt.classList.remove('rxc-error'); muestra();
    // «Entrar igual»: si la carga pasa de 2,5 s, se puede entrar ya; lo que falte termina por detrás.
    let entrarYa, boton = null;
    const entrar = new Promise(r => (entrarYa = r));
    const tBoton = setTimeout(() => { boton = document.createElement('button'); boton.className = 'rxc-btn'; boton.textContent = 'Entrar igual'; boton.onclick = entrarYa; el.querySelector('.rxc-c').append(boton); }, 2500);
    await Promise.all(o.tareas.map(async (t, i) => {
      // Ninguna tarea puede dejar la carga colgada: a los 4 s se sigue.
      let reloj = 0;
      const limite = new Promise(r => (reloj = setTimeout(() => r('tarde'), t.max || 4000)));
      const trabajo = (async () => t.fn(f => { parcial[i] = Math.min(1, Math.max(0, f)); sube(); }))();
      let tarde = false;
      try { tarde = !!(await Promise.race([trabajo, limite, entrar.then(() => 'tarde')])); }
      catch (e) { console.warn('[RexCarga] ' + t.texto, e); avisos.push({ tarea: t.texto, error: e }); if (t.critica) fallos.push(t); }
      clearTimeout(reloj);
      if (tarde) { avisos.push({ tarea: t.texto, tarde: true }); trabajo.catch(e => console.warn('[RexCarga] ' + t.texto, e)); }
      tiempos.push({ tarea: t.texto, ms: Math.round(performance.now() - tCorre), tarde });
      parcial[i] = 1; pend.splice(pend.indexOf(t.texto), 1); sube(); muestra();
    }));
    clearTimeout(tBoton); boton?.remove();
    if (fallos.length) {
      txt.textContent = 'No se pudo: ' + fallos[0].texto.toLowerCase(); txt.classList.add('rxc-error');
      await new Promise(r => { const b = document.createElement('button'); b.className = 'rxc-btn'; b.textContent = 'Reintentar'; b.onclick = () => { b.remove(); r(); }; el.querySelector('.rxc-c').append(b); });
      return aLaVez();
    }
  };
  const enSerie = async () => {
    let hecho = 0;
    for (const t of o.tareas) {
      const peso = t.peso || 1;
      txt.textContent = t.texto + '…'; txt.classList.remove('rxc-error');
      const avance = f => { objetivo = Math.max(objetivo, (hecho + Math.min(1, Math.max(0, f)) * peso) / total); };
      // Ninguna tarea puede dejar la carga colgada: a los 6 s se sigue (lo que falte termina por detrás).
      try { await Promise.race([t.fn(avance), new Promise(r => setTimeout(r, t.max || 6000))]); }
      catch (e) {
        console.warn('[RexCarga] ' + t.texto, e); avisos.push({ tarea: t.texto, error: e });
        if (t.critica) {
          txt.textContent = 'No se pudo: ' + t.texto.toLowerCase(); txt.classList.add('rxc-error');
          await new Promise(r => { const b = document.createElement('button'); b.className = 'rxc-btn'; b.textContent = 'Reintentar'; b.onclick = () => { b.remove(); r(); }; el.querySelector('.rxc-c').append(b); });
          return enSerie();
        }
      }
      hecho += peso; objetivo = hecho / total;
    }
  };
  return correr().then(async () => {
    txt.textContent = 'Listo'; objetivo = 1;
    const resta = o.minimo - (performance.now() - t0); if (resta > 0) await new Promise(r => setTimeout(r, resta));
    await new Promise(r => setTimeout(r, 250));
    if (F && calidadAntes) F.calidad(calidadAntes);
    el.classList.add('fin'); clearInterval(tipT);
    // la carga se desvanece por detrás mientras ya empieza la intro (antes quedaba ~1 s de pantalla vacía)
    setTimeout(() => { cancelAnimationFrame(raf); roC.disconnect(); el.remove(); }, 700);
    await new Promise(r => setTimeout(r, 200));
    // si nadie muestra el saludo en unos segundos (p. ej. primera vez: pide el nombre), el fondo vuelve a la normalidad
    if (intro && BV.restaurarIntro) setTimeout(() => { if (!BV.activa() && BV.introActual && BV.introActual()) BV.restaurarIntro(); }, 3000);
    return { avisos, tiempos, ms: Math.round(performance.now() - t0) };
  });
}
root.RexCarga = { mostrar, TIPS };
if (typeof module === 'object' && module.exports) module.exports = root.RexCarga;
})(typeof window !== 'undefined' ? window : this);
