/*! REX «¿Qué me falta?» v1.0 · Firmado: CAZU
 *  Panel que muestra los cofres, regalos y objetos escondidos que te faltan en el mapa donde estás.
 *  Uso:
 *    RexQueFalta.abrir({ invoke, carpeta, archivo })   // abre el panel para una partida
 *    RexQueFalta.conectar({ invoke })                  // pone el botón en Cheats y el comando en Ctrl+K
 *  Rust: comando `que_falta(carpeta, archivo, mapa?, revelar?)` (src-tauri/src/que_falta).
 *  Solo lee: no cambia el juego ni la partida.
 */
(function (root) {
'use strict';
const CSS = `
.rqf-capa{position:fixed;inset:0;z-index:85;background:rgba(4,2,10,.45);display:flex;justify-content:center;align-items:center;padding:24px;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;color:#f5f1ff;animation:rqfF .18s ease}
.rqf{width:min(760px,100%);max-height:min(88vh,860px);display:flex;flex-direction:column;background:rgba(16,11,26,.88);backdrop-filter:blur(26px) saturate(1.35);border:1px solid rgba(255,255,255,.14);border-radius:22px;box-shadow:0 30px 90px rgba(0,0,0,.55);overflow:hidden;animation:rqfS .26s cubic-bezier(.2,.8,.2,1)}
.rqf-cab{display:flex;align-items:center;gap:14px;padding:18px 20px 12px}
.rqf-cab h2{margin:0;font-size:20px;font-weight:700;flex:1}.rqf-cab h2 small{display:block;font-size:13px;font-weight:500;opacity:.6;margin-top:2px}
.rqf-x{font:inherit;font-size:18px;color:inherit;background:rgba(255,255,255,.08);border:0;border-radius:10px;width:34px;height:34px;cursor:pointer}.rqf-x:hover{background:rgba(255,255,255,.16)}
.rqf-barra{margin:0 20px 14px;height:8px;border-radius:9px;background:rgba(255,255,255,.08);overflow:hidden}
.rqf-barra i{display:block;height:100%;width:0;border-radius:9px;background:linear-gradient(90deg,#8b5cf6,#f0abfc);transition:width .8s cubic-bezier(.2,.8,.2,1)}
.rqf-cuerpo{display:grid;grid-template-columns:240px 1fr;gap:16px;padding:0 20px 18px;overflow:auto;min-height:0}
@media(max-width:640px){.rqf-cuerpo{grid-template-columns:1fr}}
.rqf-radar{position:relative;aspect-ratio:1;border-radius:16px;background:radial-gradient(circle at 50% 50%,rgba(139,92,246,.18),rgba(255,255,255,.03) 70%);border:1px solid rgba(255,255,255,.1);overflow:hidden}
.rqf-radar canvas{width:100%;height:100%;display:block}
.rqf-ley{display:flex;flex-wrap:wrap;gap:6px 12px;font-size:12px;opacity:.7;margin-top:8px}.rqf-ley b{display:inline-block;width:9px;height:9px;border-radius:50%;margin-right:5px;vertical-align:-1px}
.rqf-lista{list-style:none;margin:0;padding:0;display:flex;flex-direction:column;gap:8px}
.rqf-t{display:flex;gap:12px;align-items:flex-start;padding:11px 13px;border-radius:14px;background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.07);animation:rqfS .3s both cubic-bezier(.2,.8,.2,1);cursor:default}
.rqf-t:hover{background:rgba(255,255,255,.09)}.rqf-t.sel{border-color:#f0abfc;background:rgba(240,171,252,.1)}
.rqf-t .ic{font-size:22px;line-height:1}.rqf-t .tx{flex:1;min-width:0}.rqf-t .tx b{display:block;font-size:15px}
.rqf-t .tx small{display:block;opacity:.65;font-size:13px;margin-top:2px}
.rqf-t.tomado{opacity:.45}.rqf-t.despues{opacity:.7}
.rqf-pill{display:inline-block;font-size:12px;padding:2px 8px;border-radius:99px;background:rgba(201,166,255,.18);color:#e9d5ff;margin:4px 4px 0 0}
.rqf-ver{font:inherit;font-size:12px;color:#c9a6ff;background:none;border:0;padding:0;cursor:pointer;text-decoration:underline dotted}
.rqf-pie{display:flex;flex-wrap:wrap;align-items:center;gap:10px;padding:12px 20px 16px;border-top:1px solid rgba(255,255,255,.08)}
.rqf-pie label{font-size:13px;opacity:.8;display:flex;gap:6px;align-items:center;cursor:pointer}
.rqf-mapas{display:flex;flex-wrap:wrap;gap:6px;margin-top:14px}
.rqf-mapas h3{width:100%;margin:0 0 2px;font-size:13px;font-weight:600;opacity:.6}
.rqf-m{font:inherit;font-size:13px;color:inherit;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.1);border-radius:99px;padding:5px 11px;cursor:pointer}
.rqf-m:hover{background:rgba(255,255,255,.12)}.rqf-m.act{background:rgba(139,92,246,.35);border-color:#a78bfa}.rqf-m.ok{opacity:.5}
.rqf-vacio{padding:26px 10px;text-align:center;opacity:.7}
.rqf-esq{height:58px;border-radius:14px;background:linear-gradient(90deg,rgba(255,255,255,.05),rgba(255,255,255,.1),rgba(255,255,255,.05));background-size:200% 100%;animation:rqfE 1.2s linear infinite}
.rqf-aviso{font-size:12px;color:#fcd34d;margin-top:8px}
@keyframes rqfF{from{opacity:0}}@keyframes rqfS{from{opacity:0;transform:translateY(8px) scale(.985)}}@keyframes rqfE{to{background-position:-200% 0}}
@media(prefers-reduced-motion:reduce){.rqf-capa,.rqf,.rqf-t{animation:none}.rqf-barra i{transition:none}}
`;
const COLOR = { falta: '#fbbf24', despues: '#94a3b8', tomado: '#4b5563', jugador: '#f0abfc' };
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const reducido = () => root.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;

/** "3 pasos al noreste" desde el jugador (en RPG Maker, y crece hacia abajo = sur). */
function donde(t, inf) {
  if (t.pasos == null) return `casilla ${t.x}, ${t.y}`;
  if (t.pasos === 0) return 'justo donde estás';
  const dx = t.x - inf.jugador[0], dy = t.y - inf.jugador[1];
  const ns = Math.abs(dy) > Math.abs(dx) / 2 ? (dy < 0 ? 'norte' : 'sur') : '';
  const eo = Math.abs(dx) > Math.abs(dy) / 2 ? (dx < 0 ? 'oeste' : 'este') : '';
  const dir = ns && eo ? ns + (eo === 'este' ? 'este' : 'oeste') : (ns || eo);
  return `${t.pasos} ${t.pasos === 1 ? 'paso' : 'pasos'} al ${dir}`;
}
function titulo(t) {
  if (t.estado === 'despues') return 'Se abre más adelante';
  if (t.escondido) return t.estado === 'tomado' ? 'Algo escondido (encontrado)' : 'Algo escondido';
  const n = (t.nombre || '').trim();
  return n && !/^EV\d+$/i.test(n) ? n : (t.disparo === 0 ? 'Cofre o regalo' : 'Objeto en el suelo');
}
function icono(t) { return t.estado === 'tomado' ? '✔️' : t.estado === 'despues' ? '🔒' : t.escondido ? '✨' : '🎁'; }

function crearPanel(op) {
  if (!document.getElementById('rqf-css')) { const st = document.createElement('style'); st.id = 'rqf-css'; st.textContent = CSS; document.head.append(st); }
  const estado = { mapa: null, revelar: false, verTomados: false, inf: null, sel: -1, anim: 0 };
  const capa = document.createElement('div'); capa.className = 'rqf-capa';
  capa.innerHTML = `<div class="rqf" role="dialog" aria-modal="true" aria-labelledby="rqf-t">
    <div class="rqf-cab"><div style="font-size:28px">🧭</div><h2 id="rqf-t">¿Qué me falta?<small>Buscando…</small></h2><button class="rqf-x" aria-label="Cerrar">✕</button></div>
    <div class="rqf-barra" title="Tesoros recogidos en todo el juego"><i></i></div>
    <div class="rqf-cuerpo"><div><div class="rqf-radar"><canvas width="480" height="480" aria-label="Radar del mapa"></canvas></div>
      <div class="rqf-ley"><span><b style="background:${COLOR.jugador}"></b>Tú</span><span><b style="background:${COLOR.falta}"></b>Falta</span><span><b style="background:${COLOR.despues}"></b>Más adelante</span><span><b style="background:${COLOR.tomado}"></b>Recogido</span></div>
      <div class="rqf-mapas"></div></div>
      <div><ul class="rqf-lista"><li class="rqf-esq"></li><li class="rqf-esq" style="opacity:.6"></li><li class="rqf-esq" style="opacity:.3"></li></ul><div class="rqf-avisos"></div></div></div>
    <div class="rqf-pie"><label><input type="checkbox" data-o="verTomados"> Mostrar lo ya recogido</label>
      <label title="Muestra qué dan los tesoros que aún no puedes abrir"><input type="checkbox" data-o="revelar"> Mostrar lo de más adelante (spoilers)</label>
      <span style="flex:1"></span><small style="opacity:.5">Solo lee tu partida · no cambia nada</small></div></div>`;
  document.body.append(capa);
  const $ = s => capa.querySelector(s);
  const cv = $('canvas'), ctx = cv.getContext('2d');
  function cerrar() { cancelAnimationFrame(estado.anim); capa.remove(); document.removeEventListener('keydown', tecla); op.alCerrar && op.alCerrar(); }
  function tecla(e) { if (e.key === 'Escape') cerrar(); }
  document.addEventListener('keydown', tecla);
  $('.rqf-x').onclick = cerrar;
  capa.onclick = e => { if (e.target === capa) cerrar(); };
  capa.querySelectorAll('[data-o]').forEach(c => c.onchange = () => { estado[c.dataset.o] = c.checked; c.dataset.o === 'revelar' ? cargar() : pintar(); });
  $('.rqf-x').focus();

  async function cargar() {
    try {
      estado.inf = await op.invoke('que_falta', { carpeta: op.carpeta, archivo: op.archivo, mapa: estado.mapa, revelar: estado.revelar });
      estado.sel = -1; pintar();
    } catch (e) {
      $('.rqf-lista').innerHTML = `<li class="rqf-vacio" style="color:#fca5a5">${esc(e)}</li>`;
      $('.rqf-cab small').textContent = 'No se pudo leer';
    }
  }
  function visibles() { return estado.inf.tesoros.filter(t => estado.verTomados || t.estado !== 'tomado'); }
  function pintar() {
    const inf = estado.inf; if (!inf) return;
    const nombreVisto = (inf.mapas.find(m => m.id === inf.mapa_visto) || {}).nombre || inf.mapa_actual_nombre || `Mapa ${inf.mapa_visto}`;
    const enActual = inf.mapa_visto === inf.mapa_actual;
    const falta = inf.tesoros.filter(t => t.estado === 'falta').length;
    $('.rqf-cab small').textContent = `${enActual ? 'Estás en' : 'Viendo'} ${nombreVisto} · ${falta ? `te faltan ${falta} aquí` : 'aquí no te falta nada'} · ${inf.tomados} de ${inf.total} en todo el juego`;
    requestAnimationFrame(() => { $('.rqf-barra i').style.width = (inf.total ? inf.tomados / inf.total * 100 : 0) + '%'; });
    const lista = visibles();
    $('.rqf-lista').innerHTML = lista.length ? lista.map((t, i) => {
      const premio = t.recompensas.length
        ? (t.escondido && t.estado === 'falta' && !t._ver ? `<button class="rqf-ver" data-ver="${i}">ver qué es</button>` : t.recompensas.map(r => `<span class="rqf-pill">${esc(r)}</span>`).join(''))
        : (t.estado === 'despues' ? '<small>Sigue con la historia para abrirlo.</small>' : '');
      return `<li class="rqf-t ${t.estado}${i === estado.sel ? ' sel' : ''}" data-i="${i}" style="animation-delay:${reducido() ? 0 : i * .035}s">
        <span class="ic" aria-hidden="true">${icono(t)}</span><span class="tx"><b>${esc(titulo(t))}</b><small>${esc(donde(t, inf))}</small>${premio}</span></li>`;
    }).join('') : `<li class="rqf-vacio">${inf.tesoros.length ? '🎉 ¡Nada pendiente en este mapa!' : 'Este mapa no tiene cofres ni regalos.'}</li>`;
    $('.rqf-lista').querySelectorAll('.rqf-t').forEach(li => { li.onmouseenter = () => { estado.sel = +li.dataset.i; marcarSel(); }; li.onmouseleave = () => { estado.sel = -1; marcarSel(); }; });
    $('.rqf-lista').querySelectorAll('[data-ver]').forEach(b => b.onclick = () => { lista[+b.dataset.ver]._ver = true; pintar(); });
    const conAlgo = inf.mapas.filter(m => m.id === inf.mapa_actual || m.id === inf.mapa_visto || m.faltan > 0).slice(0, 30);
    $('.rqf-mapas').innerHTML = inf.mapas.length ? `<h3>Mapas con tesoros (${inf.mapas.length})</h3>` + conAlgo.map(m =>
      `<button class="rqf-m${m.id === inf.mapa_visto ? ' act' : ''}${m.faltan ? '' : ' ok'}" data-m="${m.id}" title="${m.tomados} de ${m.total} recogidos">${m.id === inf.mapa_actual ? '📍 ' : ''}${esc(m.nombre || 'Mapa ' + m.id)} · ${m.faltan ? 'faltan ' + m.faltan : '✔'}</button>`).join('') : '';
    $('.rqf-mapas').querySelectorAll('[data-m]').forEach(b => b.onclick = () => { estado.mapa = +b.dataset.m === inf.mapa_actual ? null : +b.dataset.m; cargar(); });
    $('.rqf-avisos').innerHTML = inf.avisos.map(a => `<p class="rqf-aviso">⚠ ${esc(a)}</p>`).join('');
    radar();
  }
  function marcarSel() { capa.querySelectorAll('.rqf-t').forEach(li => li.classList.toggle('sel', +li.dataset.i === estado.sel)); }
  function radar() {
    cancelAnimationFrame(estado.anim);
    const inf = estado.inf, W = cv.width, H = cv.height;
    const aw = Math.max(inf.ancho, 1), ah = Math.max(inf.alto, 1), esc2 = Math.min(W / aw, H / ah) * .9;
    const ox = (W - aw * esc2) / 2, oy = (H - ah * esc2) / 2;
    const P = (x, y) => [ox + (x + .5) * esc2, oy + (y + .5) * esc2];
    const enActual = inf.mapa_visto === inf.mapa_actual, t0 = performance.now();
    const dibujar = ahora => {
      const f = reducido() ? 0 : (ahora - t0) / 1000;
      ctx.clearRect(0, 0, W, H);
      ctx.strokeStyle = 'rgba(255,255,255,.06)'; ctx.lineWidth = 1;
      ctx.strokeRect(ox, oy, aw * esc2, ah * esc2);
      if (enActual && !reducido()) { // barrido de radar
        const [px, py] = P(...inf.jugador), r = Math.max(W, H);
        const g = ctx.createConicGradient ? ctx.createConicGradient(f * 1.6, px, py) : null;
        if (g) { g.addColorStop(0, 'rgba(240,171,252,.16)'); g.addColorStop(.12, 'rgba(240,171,252,0)'); g.addColorStop(1, 'rgba(240,171,252,0)'); ctx.fillStyle = g; ctx.beginPath(); ctx.arc(px, py, r, 0, 7); ctx.fill(); }
      }
      const vis = visibles();
      inf.tesoros.forEach(t => {
        if (t.estado === 'tomado' && !estado.verTomados) return;
        const [x, y] = P(t.x, t.y), sel = vis[estado.sel] === t;
        const r = Math.max(6, Math.min(11, esc2 * .5)) * (sel ? 1.6 : 1);
        if (t.estado === 'falta') { ctx.shadowColor = COLOR.falta; ctx.shadowBlur = 10 + 6 * Math.sin(f * 3 + t.evento_id); }
        ctx.fillStyle = COLOR[t.estado]; ctx.beginPath(); ctx.arc(x, y, r, 0, 7); ctx.fill(); ctx.shadowBlur = 0;
        if (sel) { ctx.strokeStyle = '#fff'; ctx.lineWidth = 2; ctx.stroke(); }
      });
      if (enActual) {
        const [x, y] = P(...inf.jugador), r = Math.max(6, Math.min(12, esc2 * .55));
        ctx.fillStyle = 'rgba(240,171,252,.25)'; ctx.beginPath(); ctx.arc(x, y, r * (1.6 + .5 * Math.sin(f * 4)), 0, 7); ctx.fill();
        ctx.fillStyle = COLOR.jugador; ctx.beginPath(); ctx.arc(x, y, r, 0, 7); ctx.fill();
      }
      if (!reducido() && capa.isConnected) estado.anim = requestAnimationFrame(dibujar);
    };
    estado.anim = requestAnimationFrame(dibujar);
  }
  cargar();
  return { cerrar, recargar: cargar };
}

let abierto = null;
function abrir(op) {
  if (!op || !op.invoke) throw new Error('RexQueFalta.abrir necesita { invoke, carpeta, archivo }');
  if (abierto) abierto.cerrar();
  root.RexSonidos && root.RexSonidos.abrir && root.RexSonidos.abrir();
  abierto = crearPanel(Object.assign({}, op, { alCerrar: () => { abierto = null; } }));
  return abierto;
}

/** Pone el botón «🧭 ¿Qué me falta?» junto a «Deshacer último» en Cheats y un comando en Ctrl+K.
 *  op.actual() debe devolver { carpeta, archivo, paquete } (las variables chCarpeta, chArchivo y chPaquete de app.js).
 *  op.comandos: la lista COMANDOS de la paleta Ctrl+K (opcional). op.aviso: función de avisos (opcional). */
function conectar(op) {
  const invoke = op && op.invoke; if (!invoke || !op.actual) return;
  const avisar = op.aviso || (m => alert(m));
  const ir = () => {
    const a = op.actual() || {};
    if (!a.carpeta || !a.archivo) return avisar('Primero elige un juego y una partida en Cheats.');
    if (a.paquete && a.paquete !== 'rpgmaker') return avisar('«¿Qué me falta?» por ahora funciona con RPG Maker MV y MZ.');
    abrir({ invoke, carpeta: a.carpeta, archivo: a.archivo });
  };
  const des = document.getElementById('chDeshacer');
  if (des && !document.getElementById('chQueFalta')) {
    const b = document.createElement('button'); b.className = 'boton sec'; b.id = 'chQueFalta'; b.textContent = '🧭 ¿Qué me falta?';
    b.title = 'Cofres, regalos y objetos escondidos que te faltan en este mapa'; b.onclick = ir; des.before(b);
  }
  const cmds = op.comandos;
  if (Array.isArray(cmds) && !cmds.some(c => c[0] === '¿Qué me falta? (cofres y objetos)')) cmds.push(['¿Qué me falta? (cofres y objetos)', ir]);
  return ir;
}

root.RexQueFalta = { abrir, conectar, version: '1.0' };
})(typeof window !== 'undefined' ? window : globalThis);
