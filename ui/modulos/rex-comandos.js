/*! REX Comandos v1.0 · paleta de comandos con Ctrl+K
 *  const paleta = RexComandos.crear({ comandos: [{ id, titulo, grupo, palabras, atajo, accion }] });
 *  paleta.abrir() · paleta.agregar(cmd) · paleta.quitar(id)
 */
(function (root) {
'use strict';
const CSS = `
.rxk-capa{position:fixed;inset:0;z-index:80;background:rgba(0,0,0,.35);display:flex;justify-content:center;align-items:flex-start;padding:12vh 16px 16px;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;color:#f5f1ff;animation:rxkF .15s ease}
.rxk{width:min(640px,100%);background:rgba(16,11,26,.9);backdrop-filter:blur(24px) saturate(1.3);border:1px solid rgba(255,255,255,.14);border-radius:20px;box-shadow:0 30px 80px rgba(0,0,0,.5);overflow:hidden;animation:rxkS .22s cubic-bezier(.2,.8,.2,1)}
.rxk input{width:100%;font:inherit;font-size:19px;color:inherit;background:transparent;border:0;border-bottom:1px solid rgba(255,255,255,.1);padding:18px 20px;outline:none}
.rxk ul{list-style:none;margin:0;padding:8px;max-height:min(420px,55vh);overflow:auto}
.rxk li.g{font-size:12px;opacity:.55;padding:10px 12px 4px}
.rxk li.c{display:flex;align-items:center;gap:12px;padding:11px 12px;border-radius:12px;cursor:pointer}
.rxk li.c[aria-selected=true]{background:rgba(255,255,255,.14)}
.rxk li.c span{flex:1}.rxk kbd{font:12px "Segoe UI",sans-serif;opacity:.7;border:1px solid rgba(255,255,255,.2);border-radius:6px;padding:2px 6px}
.rxk mark{background:none;color:#c9a6ff;font-weight:700}
.rxk .vacio{padding:20px;opacity:.6;text-align:center}
@keyframes rxkF{from{opacity:0}}@keyframes rxkS{from{opacity:0;transform:translateY(-10px) scale(.98)}}
@media(prefers-reduced-motion:reduce){.rxk-capa,.rxk{animation:none}}
`;
function puntuar(q, c) {
  if (!q) return 1;
  const t = (c.titulo + ' ' + (c.palabras || '') + ' ' + (c.grupo || '')).toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '');
  q = q.toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '');
  if (t.startsWith(q)) return 100; const i = t.indexOf(q); if (i >= 0) return 80 - i * .1;
  let j = 0, n = 0; for (const ch of t) { if (ch === q[j]) { j++; n++; if (j === q.length) return 30 + n; } } return 0;
}
function crear(op) {
  const o = Object.assign({ comandos: [], tecla: 'k', recientesMax: 5 }, op || {});
  if (!document.getElementById('rxk-css')) { const st = document.createElement('style'); st.id = 'rxk-css'; st.textContent = CSS; document.head.append(st); }
  let cmds = o.comandos.slice(), recientes = [], capa = null;
  function abrir() {
    if (capa) return; root.RexSonidos && RexSonidos.abrir();
    capa = document.createElement('div'); capa.className = 'rxk-capa';
    const box = document.createElement('div'); box.className = 'rxk'; box.setAttribute('role', 'dialog'); box.setAttribute('aria-label', 'Comandos');
    const inp = document.createElement('input'); inp.placeholder = 'Escribe un comando o el nombre de un juego…'; inp.setAttribute('aria-label', 'Buscar comando');
    const ul = document.createElement('ul'); ul.setAttribute('role', 'listbox');
    box.append(inp, ul); capa.append(box); document.body.append(capa);
    let vis = [], sel = 0;
    function pinta() {
      const q = inp.value.trim();
      vis = cmds.map(c => ({ c, p: puntuar(q, c) + (!q && recientes.includes(c.id) ? 50 - recientes.indexOf(c.id) : 0) })).filter(x => x.p > 0).sort((a, b) => b.p - a.p).map(x => x.c).slice(0, 40);
      sel = Math.min(sel, Math.max(0, vis.length - 1)); ul.replaceChildren();
      if (!vis.length) { const li = document.createElement('li'); li.className = 'vacio'; li.textContent = 'No encontré nada con eso'; ul.append(li); return; }
      let grupo = null;
      vis.forEach((c, i) => {
        const g = !q && recientes.includes(c.id) ? 'Recientes' : (c.grupo || 'General');
        if (g !== grupo) { grupo = g; const lg = document.createElement('li'); lg.className = 'g'; lg.textContent = g; ul.append(lg); }
        const li = document.createElement('li'); li.className = 'c'; li.setAttribute('role', 'option'); li.setAttribute('aria-selected', String(i === sel));
        const sp = document.createElement('span'); const t = c.titulo, k = q ? t.toLowerCase().indexOf(q.toLowerCase()) : -1;
        if (k >= 0) { const m = document.createElement('mark'); m.textContent = t.slice(k, k + q.length); sp.append(t.slice(0, k), m, t.slice(k + q.length)); } else sp.textContent = t;
        li.append(sp); if (c.atajo) { const kb = document.createElement('kbd'); kb.textContent = c.atajo; li.append(kb); }
        li.addEventListener('click', () => ejecutar(c)); li.addEventListener('mousemove', () => { if (sel !== i) { sel = i; marcar(); } });
        ul.append(li);
      });
    }
    function marcar() { ul.querySelectorAll('li.c').forEach((li, i) => li.setAttribute('aria-selected', String(i === sel))); ul.querySelectorAll('li.c')[sel]?.scrollIntoView({ block: 'nearest' }); }
    function ejecutar(c) { recientes = [c.id, ...recientes.filter(x => x !== c.id)].slice(0, o.recientesMax); cerrar(); try { c.accion && c.accion(); } catch (e) { console.error(e); } }
    inp.addEventListener('input', () => { sel = 0; pinta(); });
    inp.addEventListener('keydown', e => {
      if (e.key === 'ArrowDown') { e.preventDefault(); sel = Math.min(sel + 1, vis.length - 1); marcar(); }
      else if (e.key === 'ArrowUp') { e.preventDefault(); sel = Math.max(sel - 1, 0); marcar(); }
      else if (e.key === 'Enter') { e.preventDefault(); vis[sel] && ejecutar(vis[sel]); }
      else if (e.key === 'Escape') { e.preventDefault(); cerrar(); }
    });
    capa.addEventListener('pointerdown', e => { if (e.target === capa) cerrar(); });
    pinta(); inp.focus();
  }
  function cerrar() { if (!capa) return; capa.remove(); capa = null; root.RexSonidos && RexSonidos.cerrar(); }
  function tecla(e) { if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === o.tecla) { e.preventDefault(); capa ? cerrar() : abrir(); } }
  root.addEventListener('keydown', tecla);
  return {
    abrir, cerrar,
    agregar(c) { cmds = cmds.filter(x => x.id !== c.id).concat(c); },
    quitar(id) { cmds = cmds.filter(x => x.id !== id); },
    destruir() { cerrar(); root.removeEventListener('keydown', tecla); }
  };
}
root.RexComandos = { crear };
if (typeof module === 'object' && module.exports) module.exports = root.RexComandos;
})(typeof window !== 'undefined' ? window : this);
