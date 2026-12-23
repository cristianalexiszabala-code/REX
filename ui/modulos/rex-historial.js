/*! REX Historial v1.0 · «Lo que REX cambió», con Deshacer · Firmado: CAZU
 *  Muestra todo lo que REX cambió (partidas, traducciones, ajustes de Windows, mod menu, OptiScaler)
 *  y deja deshacer cada cosa. Deshacer siempre guarda antes cómo está ahora: también se puede rehacer.
 *  Uso:
 *    RexHistorial.abrir({ invoke, listen, juegos, carpeta })   // carpeta: solo ese juego (opcional)
 *    RexHistorial.conectar({ invoke, listen, juegos, comandos, aviso, menu: true })
 *  Rust: comandos `historial_listar(limite?, carpeta?)` y `historial_deshacer(id)`; evento "historial-nuevo".
 */
(function (root) {
'use strict';
const CSS = `
.rhi-capa{position:fixed;inset:0;z-index:85;background:rgba(4,2,10,.45);display:flex;justify-content:center;align-items:center;padding:24px;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;color:#f5f1ff;animation:rhiF .18s ease}
.rhi{width:min(780px,100%);max-height:min(88vh,880px);display:flex;flex-direction:column;background:rgba(16,11,26,.88);backdrop-filter:blur(26px) saturate(1.35);border:1px solid rgba(255,255,255,.14);border-radius:22px;box-shadow:0 30px 90px rgba(0,0,0,.55);overflow:hidden;animation:rhiS .26s cubic-bezier(.2,.8,.2,1)}
.rhi-cab{display:flex;align-items:center;gap:14px;padding:18px 20px 8px}
.rhi-cab h2{margin:0;font-size:20px;font-weight:700;flex:1}.rhi-cab h2 small{display:block;font-size:13px;font-weight:500;opacity:.6;margin-top:2px}
.rhi-x{font:inherit;font-size:18px;color:inherit;background:rgba(255,255,255,.08);border:0;border-radius:10px;width:34px;height:34px;cursor:pointer}.rhi-x:hover{background:rgba(255,255,255,.16)}
.rhi-filtros{display:flex;flex-wrap:wrap;gap:6px;padding:6px 20px 12px;border-bottom:1px solid rgba(255,255,255,.08)}
.rhi-f{font:inherit;font-size:13px;color:inherit;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.1);border-radius:99px;padding:5px 12px;cursor:pointer}
.rhi-f:hover{background:rgba(255,255,255,.12)}.rhi-f[aria-pressed=true]{background:rgba(139,92,246,.35);border-color:#a78bfa}
.rhi-f span{opacity:.6;margin-left:4px}
.rhi-lista{overflow:auto;padding:6px 20px 20px;min-height:120px}
.rhi-dia{position:sticky;top:0;z-index:1;font-size:12px;font-weight:700;letter-spacing:.06em;text-transform:uppercase;opacity:.55;padding:14px 0 8px;background:rgb(18,13,29);margin:0 -4px;padding-left:4px}
.rhi-e{position:relative;display:grid;grid-template-columns:38px 1fr auto;gap:12px;align-items:start;padding:12px 13px;margin-bottom:8px;border-radius:14px;background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.07);animation:rhiS .3s both cubic-bezier(.2,.8,.2,1)}
.rhi-e:hover{background:rgba(255,255,255,.08)}
.rhi-e .ic{width:38px;height:38px;border-radius:12px;display:grid;place-items:center;font-size:19px;background:rgba(255,255,255,.08)}
.rhi-e[data-t=cheat] .ic{background:rgba(251,191,36,.16)}.rhi-e[data-t=traduccion] .ic{background:rgba(56,189,248,.16)}
.rhi-e[data-t=pc] .ic{background:rgba(52,211,153,.16)}.rhi-e[data-t=modmenu] .ic,.rhi-e[data-t=mods] .ic,.rhi-e[data-t=optiscaler] .ic{background:rgba(244,114,182,.16)}
.rhi-e b{display:block;font-size:15px;line-height:1.3}.rhi-e small{display:block;font-size:13px;opacity:.62;margin-top:2px}
.rhi-e.deshecha b{text-decoration:line-through;text-decoration-color:rgba(255,255,255,.35)}.rhi-e.deshecha{opacity:.62}
.rhi-pill{display:inline-block;font-size:11.5px;padding:1px 8px;border-radius:99px;margin:5px 4px 0 0;background:rgba(255,255,255,.1)}
.rhi-pill.ok{background:rgba(52,211,153,.18);color:#a7f3d0}.rhi-pill.re{background:rgba(201,166,255,.2);color:#e9d5ff}
.rhi-det{margin:6px 0 0;padding-left:16px;font-size:13px;opacity:.75}.rhi-det li{margin:2px 0}
.rhi-mas{font:inherit;font-size:12px;color:#c9a6ff;background:none;border:0;padding:0;margin-top:4px;cursor:pointer}
.rhi-b{font:inherit;font-size:13px;font-weight:600;color:#fff;background:rgba(139,92,246,.4);border:1px solid rgba(167,139,250,.6);border-radius:10px;padding:7px 12px;cursor:pointer;white-space:nowrap}
.rhi-b:hover{background:rgba(139,92,246,.6)}.rhi-b:disabled{opacity:.35;cursor:not-allowed;background:rgba(255,255,255,.06);border-color:rgba(255,255,255,.12)}
.rhi-b.sec{background:rgba(255,255,255,.08);border-color:rgba(255,255,255,.15)}
.rhi-conf{grid-column:2/4;display:flex;flex-wrap:wrap;gap:8px;align-items:center;padding:10px 12px;border-radius:12px;background:rgba(139,92,246,.14);border:1px solid rgba(167,139,250,.35);font-size:13px;animation:rhiS .2s both}
.rhi-conf p{margin:0;flex:1 1 260px}.rhi-conf .ojo{color:#fcd34d}
.rhi-e.trabajando::after{content:"";position:absolute;inset:0;border-radius:14px;background:linear-gradient(90deg,transparent,rgba(255,255,255,.08),transparent);background-size:200% 100%;animation:rhiE 1s linear infinite}
.rhi-vacio{padding:40px 10px;text-align:center;opacity:.75}.rhi-vacio div{font-size:42px;margin-bottom:8px}
.rhi-pie{padding:10px 20px 14px;border-top:1px solid rgba(255,255,255,.08);font-size:12px;opacity:.55}
.rhi-nuevo{animation:rhiN 1.4s ease}
@keyframes rhiF{from{opacity:0}}@keyframes rhiS{from{opacity:0;transform:translateY(8px) scale(.985)}}@keyframes rhiE{to{background-position:-200% 0}}
@keyframes rhiN{0%{box-shadow:0 0 0 2px #f0abfc}100%{box-shadow:0 0 0 2px transparent}}
@media(prefers-reduced-motion:reduce){.rhi-capa,.rhi,.rhi-e,.rhi-conf,.rhi-nuevo{animation:none}.rhi-e.trabajando::after{animation:none}}
`;
const ICONOS = { cheat: '🎮', traduccion: '🌐', pc: '⚙️', modmenu: '🧩', optiscaler: '✨', mods: '🧱', otro: '📝' };
const FILTROS = [['todo', 'Todo'], ['cheat', 'Partidas'], ['traduccion', 'Traducciones'], ['pc', 'Mi PC'], ['mods', 'Mods']];
const esc = s => String(s ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
const tr = s => (root.RexIdioma && root.RexIdioma.t) ? root.RexIdioma.t(s) : s;
const reducido = () => root.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches;
const hora = s => new Date(s * 1000).toLocaleTimeString('es-CO', { hour: 'numeric', minute: '2-digit' });
function dia(s) {
  const d = new Date(s * 1000), hoy = new Date(); hoy.setHours(0, 0, 0, 0);
  const dd = new Date(d); dd.setHours(0, 0, 0, 0);
  const dif = Math.round((hoy - dd) / 864e5);
  if (dif === 0) return tr('Hoy'); if (dif === 1) return tr('Ayer');
  return d.toLocaleDateString('es-CO', { weekday: 'long', day: 'numeric', month: 'short' });
}
const encaja = (f, t) => f === 'todo' || f === t || (f === 'mods' && (t === 'modmenu' || t === 'mods' || t === 'optiscaler'));
// Las líneas "idiomas:" y "acciones:" son internas (para poder rehacer).
const visibles = d => (d || []).filter(x => !/^(idiomas|acciones):/.test(x));

function crearPanel(op) {
  if (!document.getElementById('rhi-css')) { const st = document.createElement('style'); st.id = 'rhi-css'; st.textContent = CSS; document.head.append(st); }
  const est = { filtro: 'todo', lineas: [], abierta: null, conf: null, ocupado: false, nuevos: new Set(), quitar: null };
  const capa = document.createElement('div'); capa.className = 'rhi-capa';
  capa.innerHTML = `<div class="rhi" role="dialog" aria-modal="true" aria-labelledby="rhi-t">
    <div class="rhi-cab"><div style="font-size:28px">🕘</div><h2 id="rhi-t">${tr('Lo que REX cambió')}<small></small></h2><button class="rhi-x" aria-label="${tr('Cerrar')}">✕</button></div>
    <div class="rhi-filtros" role="toolbar"></div>
    <div class="rhi-lista" aria-live="polite"></div>
    <div class="rhi-pie">${tr('REX guarda una copia antes de cada cambio. «Deshacer» también guarda cómo está ahora, así nada se pierde.')}</div></div>`;
  if (op.en) capa.classList.add('en-pagina');
  (op.en || document.body).append(capa);
  const $ = s => capa.querySelector(s);
  const nombreJuego = e => {
    const j = (op.juegos && op.juegos() || []).find(j => j.carpeta && e.carpeta && (e.carpeta === j.carpeta || e.carpeta.startsWith(j.carpeta + '\\') || e.carpeta.startsWith(j.carpeta + '/')));
    return j ? j.nombre : (e.juego || '');
  };
  function cerrar() { capa.remove(); document.removeEventListener('keydown', tecla); est.quitar && est.quitar(); op.alCerrar && op.alCerrar(); }
  function tecla(e) { if (e.key === 'Escape') { if (est.conf) { est.conf = null; pintar(); } else if (!op.en) cerrar(); } }
  document.addEventListener('keydown', tecla);
  $('.rhi-x').onclick = cerrar;
  capa.onclick = e => { if (e.target === capa && !op.en) cerrar(); };

  async function cargar() {
    try {
      est.lineas = await op.invoke('historial_listar', { limite: 300, carpeta: op.carpeta || null });
      pintar();
    } catch (e) { $('.rhi-lista').innerHTML = `<div class="rhi-vacio" style="color:#fca5a5">${esc(e)}</div>`; }
  }
  function pintar() {
    const ls = est.lineas;
    const activos = ls.filter(l => !l.deshecha && !l.deshace).length;
    $('.rhi-cab small').textContent = ls.length
      ? `${ls.length} ${ls.length === 1 ? tr('cambio') : tr('cambios')}${op.carpeta ? ' ' + tr('en este juego') : ''} · ${activos} ${tr('siguen puestos')}`
      : tr('Aún no hay cambios');
    $('.rhi-filtros').innerHTML = FILTROS.map(([k, n]) => {
      const c = ls.filter(l => encaja(k, l.tipo)).length;
      return (k === 'todo' || c) ? `<button class="rhi-f" data-f="${k}" aria-pressed="${est.filtro === k}">${tr(n)}<span>${c}</span></button>` : '';
    }).join('');
    capa.querySelectorAll('[data-f]').forEach(b => b.onclick = () => { est.filtro = b.dataset.f; est.conf = null; pintar(); });
    const vis = ls.filter(l => encaja(est.filtro, l.tipo));
    if (!vis.length) {
      $('.rhi-lista').innerHTML = `<div class="rhi-vacio"><div>🛡️</div>${ls.length ? tr('Nada en este filtro.') : tr('Todavía no hay cambios. Todo lo que REX cambie en tus juegos o en tu PC aparecerá aquí, con su botón «Deshacer».')}</div>`;
      return;
    }
    let html = '', ultimoDia = '';
    vis.forEach((l, i) => {
      const d = dia(l.fecha); if (d !== ultimoDia) { html += `<div class="rhi-dia">${esc(d)}</div>`; ultimoDia = d; }
      const det = visibles(l.detalles), abierta = est.abierta === l.id;
      const rehacer = !!l.deshace;
      const juego = nombreJuego(l);
      const estado = l.deshecha ? `<span class="rhi-pill">${tr('Deshecho')} ${esc(hora(l.deshecha))}</span>` : rehacer ? `<span class="rhi-pill re">${tr('Vuelta atrás')}</span>` : `<span class="rhi-pill ok">${tr('Puesto')}</span>`;
      html += `<div class="rhi-e${l.deshecha ? ' deshecha' : ''}${est.nuevos.has(l.id) ? ' rhi-nuevo' : ''}${est.ocupado === l.id ? ' trabajando' : ''}" data-t="${esc(l.tipo)}" data-id="${esc(l.id)}" style="animation-delay:${reducido() ? 0 : Math.min(i, 12) * .03}s">
        <div class="ic" aria-hidden="true">${ICONOS[l.tipo] || ICONOS.otro}</div>
        <div><b>${esc(l.resumen)}</b><small>${esc(hora(l.fecha))}${juego ? ' · ' + esc(juego) : ''}</small>${estado}
          ${det.length ? (abierta ? `<ul class="rhi-det">${det.slice(0, 40).map(x => `<li>${esc(x)}</li>`).join('')}${det.length > 40 ? `<li>… ${det.length - 40} ${tr('más')}</li>` : ''}</ul><button class="rhi-mas" data-det="${esc(l.id)}">${tr('Ocultar detalles')}</button>`
            : `<button class="rhi-mas" data-det="${esc(l.id)}">${tr('Ver detalles')} (${det.length})</button>`) : ''}</div>
        <button class="rhi-b${rehacer ? ' sec' : ''}" data-d="${esc(l.id)}" ${l.puede && !est.ocupado ? '' : 'disabled'} title="${esc(l.puede ? '' : (l.motivo || ''))}">${rehacer ? '↻ ' + tr('Rehacer') : '↺ ' + tr('Deshacer')}</button>
        ${est.conf === l.id ? `<div class="rhi-conf" role="alertdialog"><p>${rehacer ? tr('¿Volver a ponerlo?') : tr('¿Deshacer este cambio?')} ${tr('REX guarda antes cómo está ahora.')}${l.hay_nuevos ? `<br><span class="ojo">⚠ ${tr('Hay cambios más nuevos en esta misma partida; también se irán (quedan guardados en el historial).')}</span>` : ''}</p>
          <button class="rhi-b" data-si="${esc(l.id)}">${rehacer ? tr('Sí, rehacer') : tr('Sí, deshacer')}</button><button class="rhi-b sec" data-no>${tr('Cancelar')}</button></div>` : ''}
      </div>`;
    });
    $('.rhi-lista').innerHTML = html;
    est.nuevos.clear();
    capa.querySelectorAll('[data-det]').forEach(b => b.onclick = () => { est.abierta = est.abierta === b.dataset.det ? null : b.dataset.det; pintar(); });
    capa.querySelectorAll('[data-d]').forEach(b => b.onclick = () => { est.conf = b.dataset.d; pintar(); const s = capa.querySelector('[data-si]'); s && s.focus(); });
    capa.querySelectorAll('[data-no]').forEach(b => b.onclick = () => { est.conf = null; pintar(); });
    capa.querySelectorAll('[data-si]').forEach(b => b.onclick = () => deshacer(b.dataset.si));
  }
  async function deshacer(id) {
    est.conf = null; est.ocupado = id; pintar();
    try {
      const m = await op.invoke('historial_deshacer', { id });
      (op.aviso || console.log)(m);
      op.alDeshacer && op.alDeshacer(est.lineas.find(l => l.id === id));
    } catch (e) { (op.aviso || alert)(String(e), 'var(--bad)'); }
    est.ocupado = false; await cargar();
  }
  // En vivo: si REX cambia algo con el panel abierto, aparece arriba.
  if (op.listen) {
    Promise.resolve(op.listen('historial-nuevo', ev => { if (ev && ev.payload && ev.payload.id) est.nuevos.add(ev.payload.id); if (!est.ocupado) cargar(); }))
      .then(f => { est.quitar = f; }).catch(() => {});
  }
  if (!op.en) $('.rhi-x').focus();
  $('.rhi-lista').innerHTML = '<div class="rhi-vacio">…</div>';
  cargar();
  return { cerrar, recargar: cargar };
}

let abierto = null;
function abrir(op) {
  if (!op || !op.invoke) throw new Error('RexHistorial.abrir necesita { invoke }');
  if (op.en) return crearPanel(op);
  if (abierto) abierto.cerrar();
  root.RexSonidos && root.RexSonidos.abrir && root.RexSonidos.abrir();
  abierto = crearPanel(Object.assign({}, op, { alCerrar: () => { abierto = null; } }));
  return abierto;
}

/** Comando en Ctrl+K y (con menu: true) un botón «Historial» en el menú lateral, antes de Ajustes. */
function conectar(op) {
  if (!op || !op.invoke) return;
  root.RexHistorial.op = op;
  const ir = carpeta => abrir(Object.assign({}, op, { carpeta }));
  const cmds = op.comandos;
  if (Array.isArray(cmds) && !cmds.some(c => c[0] === 'Lo que REX cambió (historial)')) cmds.push(['Lo que REX cambió (historial)', () => ir()]);
  const aj = document.querySelector('#menu .nav-item[data-pag="ajustes"]');
  if (op.menu && aj && !document.getElementById('navHistorial')) {
    const b = document.createElement('button'); b.className = 'nav-item'; b.id = 'navHistorial'; b.type = 'button';
    b.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5M12 7v5l3 2"/></svg>' + tr('Historial');
    b.title = tr('Lo que REX cambió, con Deshacer');
    b.addEventListener('click', e => { e.stopPropagation(); ir(); });
    aj.before(b);
  }
  return ir;
}

root.RexHistorial = { abrir, conectar, version: '1.0' };
})(typeof window !== 'undefined' ? window : globalThis);
