/*! REX Portadas v1.0 · portada automática con el logo del juego + imagen propia del jugador
 *  await RexPortadas.iniciar()                       // carga las imágenes propias guardadas
 *  RexPortadas.aplicar(el, juego, { tipo:'portada' }) // pone la mejor imagen en un elemento
 *  RexPortadas.editor(juego, { alGuardar })           // ventana para elegir, mover y hacer zoom
 *  Orden: imagen propia > juego.portada (la que da la app) > Steam (si hay steamId e internet) > portada generada con el logo
 */
(function (root) {
'use strict';
const TAM = { portada: [600, 900], banner: [1920, 620] };
let propias = {}; let listo = null; const oyentes = new Set();

async function store() { try { const S = root.__TAURI__ && root.__TAURI__.store; return S ? await S.load('portadas.json', { autoSave: true }) : null; } catch (e) { return null; } }
async function iniciar() {
  if (listo) return listo;
  listo = (async () => {
    const s = await store();
    if (s) propias = (await s.get('propias')) || {};
    else try { propias = JSON.parse(localStorage.getItem('rex.portadas') || '{}'); } catch (e) { propias = {}; }
  })();
  return listo;
}
async function persistir() {
  const s = await store(); if (s) { await s.set('propias', propias); return; }
  try { localStorage.setItem('rex.portadas', JSON.stringify(propias)); } catch (e) { console.warn('[RexPortadas] No cabe en localStorage; en la app se guarda con Tauri Store.'); }
}
const clave = (j, tipo) => String(j.id ?? j.nombre) + ':' + (tipo || 'portada');

/* colores estables según el nombre */
function colores(nombre) { let h = 0; for (const ch of String(nombre)) h = (h * 31 + ch.charCodeAt(0)) >>> 0; const a = h % 360; return [`hsl(${a} 75% 58%)`, `hsl(${(a + 50) % 360} 80% 45%)`, h]; }
const esc = t => String(t ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));

/* portada generada: degradado, dibujo según el motor y el logo del juego si la app lo tiene */
function generar(j, tipo) {
  const [c1, c2, h] = colores(j.nombre || '?'); const [W, H] = tipo === 'banner' ? [1920, 620] : [600, 900];
  const ini = String(j.nombre || '?').trim().split(/\s+/).slice(0, 2).map(w => w[0]).join('').toUpperCase();
  const pat = h % 3 === 0 ? `<pattern id="p" width="40" height="40" patternUnits="userSpaceOnUse"><circle cx="20" cy="20" r="2" fill="#fff" opacity=".18"/></pattern>`
    : h % 3 === 1 ? `<pattern id="p" width="46" height="46" patternUnits="userSpaceOnUse" patternTransform="rotate(30)"><path d="M0 0h46" stroke="#fff" stroke-width="2" opacity=".12"/></pattern>`
      : `<pattern id="p" width="60" height="52" patternUnits="userSpaceOnUse"><path d="M30 0l30 17v18L30 52 0 35V17z" fill="none" stroke="#fff" stroke-width="1.5" opacity=".13"/></pattern>`;
  const logo = j.logo ? `<image href="${esc(j.logo)}" x="${W / 2 - W * .22}" y="${H * .3 - W * .22}" width="${W * .44}" height="${W * .44}" preserveAspectRatio="xMidYMid meet" filter="url(#s)"/>`
    : `<text x="${W / 2}" y="${H * .42}" text-anchor="middle" dominant-baseline="central" font-family="Segoe UI,system-ui,sans-serif" font-weight="800" font-size="${W * .3}" fill="#fff" opacity=".92" filter="url(#s)">${esc(ini)}</text>`;
  const nombre = esc(j.nombre || ''); const fs = Math.max(W * .06, Math.min(W * .1, W * 1.5 / Math.max(6, nombre.length)));
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" width="${W}" height="${H}"><defs>
    <linearGradient id="g" x1="0" y1="0" x2=".6" y2="1"><stop offset="0" stop-color="${c1}"/><stop offset="1" stop-color="${c2}"/></linearGradient>
    <radialGradient id="l" cx=".75" cy=".15" r=".8"><stop offset="0" stop-color="#fff" stop-opacity=".45"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/></radialGradient>
    <linearGradient id="o" x1="0" y1="0" x2="0" y2="1"><stop offset=".5" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".65"/></linearGradient>
    <filter id="s" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="${W * .015}" stdDeviation="${W * .02}" flood-opacity=".45"/></filter>${pat}</defs>
    <rect width="100%" height="100%" fill="url(#g)"/><rect width="100%" height="100%" fill="url(#p)"/><rect width="100%" height="100%" fill="url(#l)"/><rect width="100%" height="100%" fill="url(#o)"/>
    ${logo}<text x="${W * .07}" y="${H - W * .1}" font-family="Segoe UI,system-ui,sans-serif" font-weight="700" font-size="${fs}" fill="#fff">${nombre}</text>
    ${j.motor ? `<text x="${W * .07}" y="${H - W * .1 - fs * 1.1}" font-family="Segoe UI,system-ui,sans-serif" font-weight="600" font-size="${W * .045}" fill="#fff" opacity=".75" letter-spacing="2">${esc(String(j.motor).toUpperCase())}</text>` : ''}</svg>`;
  return 'data:image/svg+xml;charset=utf-8,' + encodeURIComponent(svg);
}
function steam(id, tipo) {
  if (!id) return [];
  const b = `https://cdn.cloudflare.steamstatic.com/steam/apps/${encodeURIComponent(id)}/`;
  return tipo === 'banner' ? [b + 'library_hero.jpg', b + 'header.jpg'] : [b + 'library_600x900_2x.jpg', b + 'library_600x900.jpg'];
}
/* candidatos en orden; la primera que cargue gana */
function candidatos(j, tipo, op) {
  const t = tipo || 'portada', p = propias[clave(j, t)], auto = !(op && op.auto === false);
  const l = []; if (p) l.push({ url: p.url, tipo: 'propia', pos: p.pos });
  if (auto) { const a = t === 'banner' ? (j.banner || j.portada) : j.portada; if (a) l.push({ url: a, tipo: 'auto' }); steam(j.steamId, t).forEach(u => l.push({ url: u, tipo: 'steam' })); }
  l.push({ url: generar(j, t), tipo: 'generada' }); return l;
}
const cache = new Map();
function probar(url) { if (cache.has(url)) return cache.get(url); const pr = new Promise((ok, mal) => { const i = new Image(); i.onload = () => ok(url); i.onerror = mal; i.src = url; }); cache.set(url, pr); pr.catch(() => {}); return pr; }
async function mejor(j, tipo, op) { await iniciar(); for (const c of candidatos(j, tipo, op)) { try { await probar(c.url); return c; } catch (e) {} } return { url: generar(j, tipo), tipo: 'generada' }; }

/* pone la imagen en un elemento como background, con fundido */
async function aplicar(el, j, op) {
  const o = Object.assign({ tipo: 'portada', sombra: true, editable: false, alGuardar: null }, op || {});
  el.dataset.rxpJuego = clave(j, o.tipo);
  const c = await mejor(j, o.tipo, o);
  if (el.dataset.rxpJuego !== clave(j, o.tipo)) return c;
  const pos = c.pos ? `${c.pos.x}% ${c.pos.y}%` : c.tipo === 'generada' ? 'center bottom' : 'center', tam = c.pos && c.pos.z > 1 ? `${c.pos.z * 100}%` : 'cover';
  const somb = o.sombra && c.tipo !== 'generada';
  el.style.backgroundImage = (somb ? 'linear-gradient(180deg,transparent 50%,rgba(0,0,0,.7)),' : '') + `url("${c.url.replace(/"/g, '%22')}")`;
  el.style.backgroundSize = somb ? `cover, ${tam}` : tam;
  el.style.backgroundPosition = somb ? `center, ${pos}` : pos; el.dataset.rxpTipo = c.tipo;
  el.classList.add('rxp-puesta');
  el.querySelectorAll('.rxp-txt').forEach(t => t.hidden = true);
  if (o.editable && !el.querySelector('.rxp-lapiz')) {
    css(); const b = document.createElement('button'); b.className = 'rxp-lapiz'; b.setAttribute('aria-label', 'Cambiar imagen'); b.dataset.rxTip = 'Cambiar imagen';
    b.innerHTML = '<svg viewBox="0 0 24 24"><path d="M4 20h4L19 9l-4-4L4 16z M14 6l4 4"/></svg>';
    b.onclick = e => { e.stopPropagation(); editor(j, { tipo: o.tipo, alGuardar: () => { aplicar(el, j, o); o.alGuardar && o.alGuardar(); } }); };
    el.append(b);
    el.addEventListener('contextmenu', e => { e.preventDefault(); b.click(); });
  }
  return c;
}

/* redimensiona y recorta a la medida (webp ~ 100 KB) */
async function preparar(fuente, tipo) {
  const bmp = fuente instanceof Blob ? await createImageBitmap(fuente) : fuente;
  const [W, H] = TAM[tipo] || TAM.portada;
  const esc2 = Math.min(1, Math.max(W, H) * 1.6 / Math.max(bmp.width, bmp.height));
  const c = document.createElement('canvas'); c.width = Math.round(bmp.width * esc2); c.height = Math.round(bmp.height * esc2);
  const g = c.getContext('2d'); g.imageSmoothingQuality = 'high'; g.drawImage(bmp, 0, 0, c.width, c.height);
  return c.toDataURL('image/webp', .86) || c.toDataURL('image/jpeg', .88);
}
async function poner(j, fuente, op) {
  const o = Object.assign({ tipo: 'portada', pos: null }, op || {}); await iniciar();
  propias[clave(j, o.tipo)] = { url: await preparar(fuente, o.tipo), pos: o.pos || { x: 50, y: 50, z: 1 }, fecha: Date.now() };
  await persistir(); oyentes.forEach(f => f(j, o.tipo));
}
async function quitar(j, tipo) { await iniciar(); delete propias[clave(j, tipo)]; await persistir(); oyentes.forEach(f => f(j, tipo)); }
function tiene(j, tipo) { return !!propias[clave(j, tipo)]; }

/* ---------- editor ---------- */
const CSS = `
.rxp-lapiz{position:absolute;top:8px;right:8px;width:34px;height:34px;border-radius:50%;border:1px solid rgba(255,255,255,.3);background:rgba(10,8,16,.6);backdrop-filter:blur(8px);color:#fff;cursor:pointer;display:grid;place-items:center;opacity:0;scale:.7;transition:opacity .2s,scale .35s cubic-bezier(.34,1.56,.64,1);z-index:3}
.rxp-lapiz svg{width:16px;height:16px;fill:none;stroke:currentColor;stroke-width:2;stroke-linejoin:round}
:hover>.rxp-lapiz,.rxp-lapiz:focus-visible{opacity:1;scale:1}
.rxp-puesta{animation:rxpAp .5s ease}@keyframes rxpAp{from{filter:brightness(1.6) blur(6px)}}
.rxp-ed{position:fixed;inset:0;z-index:110;display:grid;place-items:center;background:rgba(4,3,8,.6);backdrop-filter:blur(8px);font-family:var(--rx-fuente,"Segoe UI Variable","Segoe UI",system-ui,sans-serif);color:#f5f1ff;animation:rxpF .25s ease}
@keyframes rxpF{from{opacity:0}}
.rxp-caja{width:min(860px,94vw);max-height:92vh;overflow:auto;display:grid;grid-template-columns:auto minmax(0,1fr);gap:26px;padding:26px;border-radius:24px;background:rgba(18,12,30,.92);border:1px solid rgba(255,255,255,.12);box-shadow:0 30px 80px rgba(0,0,0,.6);animation:rxpC .45s cubic-bezier(.34,1.56,.64,1)}
@keyframes rxpC{from{scale:.92;opacity:0}}
.rxp-vis{position:relative;width:260px;aspect-ratio:2/3;border-radius:18px;overflow:hidden;background:#111 center/cover no-repeat;cursor:grab;touch-action:none;box-shadow:0 20px 50px rgba(0,0,0,.5);outline:2px dashed transparent;outline-offset:6px;transition:outline-color .2s}
.rxp-vis.banner{width:min(520px,60vw);aspect-ratio:1920/620}
.rxp-vis.arr{outline-color:var(--rx-acento,#ff7a3d)}.rxp-vis:active{cursor:grabbing}
.rxp-vis span{position:absolute;left:0;right:0;top:0;padding:10px;font-size:12px;text-align:center;background:linear-gradient(rgba(0,0,0,.7),transparent);opacity:.85;pointer-events:none}
.rxp-caja h3{margin:0 0 4px;font-size:22px}.rxp-caja p{margin:0 0 16px;opacity:.7}
.rxp-tabs{display:inline-flex;gap:4px;padding:4px;border-radius:12px;background:rgba(0,0,0,.3);margin-bottom:16px}
.rxp-tabs button{border:0;background:none;color:inherit;font:inherit;padding:7px 14px;border-radius:9px;cursor:pointer;opacity:.7}
.rxp-tabs button[aria-pressed=true]{opacity:1;background:var(--rx-acento,#ff7a3d);font-weight:600}
.rxp-acc{display:flex;flex-wrap:wrap;gap:10px;margin:6px 0 18px}
.rxp-acc button,.rxp-caja .rxp-pie button{font:inherit;font-weight:600;color:inherit;padding:10px 16px;border-radius:12px;border:1px solid rgba(255,255,255,.18);background:rgba(255,255,255,.07);cursor:pointer}
.rxp-zoom{display:flex;align-items:center;gap:12px;margin-bottom:8px}.rxp-zoom input{flex:1;accent-color:var(--rx-acento,#ff7a3d)}
.rxp-caja .rxp-pie{display:flex;justify-content:flex-end;gap:10px;margin-top:20px}
.rxp-caja .rxp-pie .p{background:linear-gradient(135deg,var(--rx-acento,#ff7a3d),#ff2d78);border:0;color:#fff}
.rxp-src{font-size:13px;opacity:.6;margin-top:6px}
@media(max-width:640px){.rxp-caja{grid-template-columns:1fr}.rxp-vis{width:200px;margin:auto}}
`;
function css() { if (!document.getElementById('rxport-css')) { const s = document.createElement('style'); s.id = 'rxport-css'; s.textContent = CSS; document.head.append(s); } }
const NOMBRE_TIPO = { propia: 'Imagen tuya', auto: 'Automática (del juego)', steam: 'Automática (Steam)', generada: 'Generada por REX' };

async function editor(j, op) {
  css(); await iniciar();
  const o = Object.assign({ tipo: 'portada', alGuardar: null }, op || {});
  let tipo = o.tipo, nueva = null, pos = { x: 50, y: 50, z: 1 };
  const ed = document.createElement('div'); ed.className = 'rxp-ed'; ed.setAttribute('data-no-traducir', ''); ed.setAttribute('role', 'dialog'); ed.setAttribute('aria-label', 'Cambiar imagen del juego');
  ed.innerHTML = `<div class="rxp-caja"><div><div class="rxp-vis"><span>Arrastra para mover · rueda para zoom</span></div><div class="rxp-src"></div></div>
    <div><h3></h3><p>Pon la imagen que quieras para este juego. Si la quitas, vuelve la automática.</p>
    <div class="rxp-tabs"><button data-t="portada">Portada</button><button data-t="banner">Banner del inicio</button></div>
    <div class="rxp-acc"><button data-a="elegir">Elegir imagen…</button><button data-a="pegar">Pegar (Ctrl+V)</button><button data-a="quitar">Usar la automática</button></div>
    <div class="rxp-zoom"><span>Zoom</span><input type="range" min="1" max="3" step=".01" value="1" aria-label="Zoom"><b>100 %</b></div>
    <p style="font-size:13px">También puedes soltar una imagen encima de la vista previa.</p>
    <div class="rxp-pie"><button data-a="cancelar">Cancelar</button><button class="p rxb" data-a="guardar">Guardar</button></div></div></div>`;
  ed.querySelector('h3').textContent = j.nombre || 'Juego';
  document.body.append(ed);
  const vis = ed.querySelector('.rxp-vis'), zoom = ed.querySelector('.rxp-zoom input'), zb = ed.querySelector('.rxp-zoom b'), src = ed.querySelector('.rxp-src');
  async function mostrar() {
    ed.querySelectorAll('[data-t]').forEach(b => b.setAttribute('aria-pressed', b.dataset.t === tipo)); vis.classList.toggle('banner', tipo === 'banner');
    let url, t;
    if (nueva) { url = nueva; t = 'nueva'; } else { const c = await mejor(j, tipo); url = c.url; t = c.tipo; pos = c.pos ? Object.assign({}, c.pos) : { x: 50, y: 50, z: 1 }; }
    vis.style.backgroundImage = `url("${url.replace(/"/g, '%22')}")`; pintarPos(); src.textContent = t === 'nueva' ? 'Imagen nueva (sin guardar)' : NOMBRE_TIPO[t];
  }
  function pintarPos() { vis.style.backgroundSize = pos.z <= 1 ? 'cover' : `${pos.z * 100}%`; vis.style.backgroundPosition = `${pos.x}% ${pos.y}%`; zoom.value = pos.z; zb.textContent = Math.round(pos.z * 100) + ' %'; }
  async function cargarArchivo(f) { if (!f || !/^image\//.test(f.type)) return; nueva = await preparar(f, tipo); pos = { x: 50, y: 50, z: 1 }; mostrar(); }
  let arr = null;
  vis.addEventListener('pointerdown', e => { arr = { x: e.clientX, y: e.clientY, px: pos.x, py: pos.y }; vis.setPointerCapture(e.pointerId); });
  vis.addEventListener('pointermove', e => { if (!arr) return; const r = vis.getBoundingClientRect(); pos.x = Math.max(0, Math.min(100, arr.px - (e.clientX - arr.x) / r.width * 100 / pos.z)); pos.y = Math.max(0, Math.min(100, arr.py - (e.clientY - arr.y) / r.height * 100 / pos.z)); pintarPos(); });
  vis.addEventListener('pointerup', () => arr = null);
  vis.addEventListener('wheel', e => { e.preventDefault(); pos.z = Math.max(1, Math.min(3, pos.z - e.deltaY * .0015)); pintarPos(); }, { passive: false });
  zoom.addEventListener('input', () => { pos.z = +zoom.value; pintarPos(); });
  ['dragenter', 'dragover'].forEach(n => vis.addEventListener(n, e => { e.preventDefault(); vis.classList.add('arr'); }));
  ['dragleave', 'drop'].forEach(n => vis.addEventListener(n, e => { e.preventDefault(); vis.classList.remove('arr'); }));
  vis.addEventListener('drop', e => cargarArchivo(e.dataTransfer.files[0]));
  const pegar = e => { const it = [...(e.clipboardData || {}).items || []].find(i => i.type.startsWith('image/')); if (it) cargarArchivo(it.getAsFile()); };
  addEventListener('paste', pegar);
  const salir = () => { removeEventListener('paste', pegar); removeEventListener('keydown', tecla); ed.style.transition = 'opacity .2s'; ed.style.opacity = 0; setTimeout(() => ed.remove(), 200); };
  const tecla = e => { if (e.key === 'Escape') salir(); }; addEventListener('keydown', tecla);
  ed.addEventListener('click', async e => {
    if (e.target === ed) return salir();
    const t = e.target.closest('[data-t]'); if (t) { tipo = t.dataset.t; nueva = null; return mostrar(); }
    const a = e.target.closest('[data-a]'); if (!a) return;
    if (a.dataset.a === 'elegir') { const i = document.createElement('input'); i.type = 'file'; i.accept = 'image/*'; i.onchange = () => cargarArchivo(i.files[0]); i.click(); }
    if (a.dataset.a === 'pegar') { try { const items = await navigator.clipboard.read(); for (const it of items) { const ty = it.types.find(x => x.startsWith('image/')); if (ty) { const b = await it.getType(ty); return cargarArchivo(new File([b], 'pegada', { type: ty })); } } } catch (err) {} }
    if (a.dataset.a === 'quitar') { await quitar(j, tipo); nueva = null; mostrar(); o.alGuardar && o.alGuardar(); }
    if (a.dataset.a === 'cancelar') salir();
    if (a.dataset.a === 'guardar') {
      if (nueva) { propias[clave(j, tipo)] = { url: nueva, pos, fecha: Date.now() }; }
      else if (propias[clave(j, tipo)]) propias[clave(j, tipo)].pos = pos;
      await persistir(); oyentes.forEach(f => f(j, tipo)); o.alGuardar && o.alGuardar(); salir();
    }
  });
  mostrar();
}

/* achica una portada ya guardada (data:...) a la medida de las tarjetas */
async function mini(url) {
  const img = new Image(); img.src = url; await img.decode();
  const e = Math.min(1, 640 / Math.max(img.width, img.height));
  const c = document.createElement('canvas'); c.width = Math.round(img.width * e); c.height = Math.round(img.height * e);
  const g = c.getContext('2d'); g.imageSmoothingQuality = 'high'; g.drawImage(img, 0, 0, c.width, c.height);
  return c.toDataURL('image/webp', .85) || c.toDataURL('image/jpeg', .85);
}

const api = { mini, iniciar, aplicar, mejor, candidatos, generar, steam, poner, quitar, tiene, editor, alCambiar(f) { oyentes.add(f); return () => oyentes.delete(f); }, version: '1.0.0' };
root.RexPortadas = api;
if (typeof module === 'object' && module.exports) module.exports = api;
})(typeof window !== 'undefined' ? window : this);
