/*! REX Pantallas v1.2 · inicio con "seguir jugando", transiciones y estados vacíos
 *  RexInicio.montar(el, datos)   RexTransicion.cambiar(fn, {direccion})   RexVacio.crear({tipo, accion})
 */
(function (root) {
'use strict';
const CSS = `
.rxi{display:grid;gap:22px;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;color:#f5f1ff}
.rxi *{box-sizing:border-box;min-width:0}
.rxi-cab{display:flex;align-items:center;gap:16px;flex-wrap:wrap}
.rxi-av{width:64px;height:64px;border-radius:50%;display:grid;place-items:center;font-weight:700;font-size:24px;color:#fff;flex:none;background:radial-gradient(circle at 30% 25%,color-mix(in srgb,var(--c) 55%,#fff),var(--c) 55%,color-mix(in srgb,var(--c) 60%,#000));box-shadow:0 0 0 2px rgba(255,255,255,.15),0 10px 30px color-mix(in srgb,var(--c) 45%,transparent)}
.rxi-cab h1{margin:0;font-size:clamp(28px,3.6vw,42px);line-height:1.05}
.rxi-cab p{margin:4px 0 0;opacity:.7}
.rxi-gl{background:var(--rx-panel,rgba(16,11,26,.55));backdrop-filter:blur(var(--rx-blur,18px)) saturate(1.2);-webkit-backdrop-filter:blur(var(--rx-blur,18px)) saturate(1.2);border:1px solid rgba(255,255,255,.11);border-radius:calc(22px * var(--rx-radio,1))}
.rxi{font-family:var(--rx-fuente,"Segoe UI Variable","Segoe UI",system-ui,sans-serif);font-size:calc(16px * var(--rx-texto,1))}
[data-rx-densidad=compacta] .rxi{gap:14px}[data-rx-densidad=amplia] .rxi{gap:32px}
.rxp-txt[hidden]{display:none!important}
[data-rx-avatar=cuadrado] .rxi-av{border-radius:22%}[data-rx-avatar=hexagono] .rxi-av{border-radius:0;clip-path:polygon(25% 4%,75% 4%,100% 50%,75% 96%,25% 96%,0 50%)}
.rxi-gl{box-shadow:0 calc(20px * var(--rx-sombra,1)) calc(60px * var(--rx-sombra,1)) rgba(0,0,0,calc(.3 * var(--rx-sombra,1)));border-color:rgba(255,255,255,calc(.11 * var(--rx-borde,1)))}
[data-rx-hover=brillar] .rxi-mini:hover i{transform:none;box-shadow:0 0 0 2px var(--rx-acento,#fff),0 0 30px var(--rx-acento,#fff)}
[data-rx-hover=crecer] .rxi-mini:hover i{transform:scale(1.06)}[data-rx-hover=nada] .rxi-mini:hover i{transform:none;box-shadow:none}
.rxw-reloj{display:none;font-weight:600;opacity:.8;font-variant-numeric:tabular-nums;margin-right:6px}[data-rx-reloj=si] .rxw-reloj{display:block}
.rxi-banner{position:absolute;inset:0;z-index:0;background-size:cover;background-position:center;opacity:.32;-webkit-mask:linear-gradient(90deg,transparent,#000 55%);mask:linear-gradient(90deg,transparent,#000 55%);pointer-events:none}
.rxi-seguir>*{position:relative;z-index:1}.rxi-seguir>.rxi-banner{position:absolute;z-index:0}
.rxi-seguir{display:grid;grid-template-columns:minmax(0,1fr) auto;gap:24px;padding:24px;align-items:center;position:relative;overflow:hidden}
.rxi-seguir::before{content:"";position:absolute;inset:-40%;background:radial-gradient(circle at 80% 40%,color-mix(in srgb,var(--j1) 35%,transparent),transparent 45%);pointer-events:none}
.rxi-et{font-size:13px;opacity:.65;margin:0 0 6px}
.rxi-seguir h2{margin:0;font-size:clamp(26px,3vw,36px);line-height:1.05}
.rxi-meta{display:flex;flex-wrap:wrap;gap:8px;margin:12px 0 18px}
.rxi-chip{font-size:13px;padding:5px 11px;border-radius:999px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.12)}
.rxi-bts{display:flex;flex-wrap:wrap;gap:10px}
.rxi-b{font:inherit;font-weight:600;border-radius:14px;padding:12px 20px;min-height:46px;cursor:pointer;border:1px solid rgba(255,255,255,.18);background:rgba(255,255,255,.06);color:inherit;transition:transform .15s,background .2s,box-shadow .2s}
.rxi-b:hover{background:rgba(255,255,255,.12)}.rxi-b:active{transform:scale(.97)}
.rxi-b.p{background:linear-gradient(135deg,var(--j1),var(--j2));border:0;color:#fff;text-shadow:0 1px 3px rgba(0,0,0,.6);box-shadow:0 10px 30px color-mix(in srgb,var(--j2) 40%,transparent)}
.rxi-b:focus-visible{outline:2px solid #fff;outline-offset:2px}
.rxi-port{width:150px;aspect-ratio:3/4;border-radius:18px;background:linear-gradient(160deg,var(--j1),var(--j2));display:flex;align-items:flex-end;padding:14px;font-weight:700;font-size:18px;rotate:4deg;box-shadow:0 20px 50px rgba(0,0,0,.45);background-size:cover;background-position:center;position:relative}
.rxi-anillo{position:absolute;top:-14px;left:-14px;width:62px;height:62px}
.rxi-anillo circle{fill:none;stroke-width:6}
.rxi-anillo text{fill:#fff;font:700 15px "Segoe UI",sans-serif;text-anchor:middle;dominant-baseline:central}
.rxi-rec h3{margin:0 0 12px;font-size:18px}
.rxi-fila{display:flex;align-items:flex-start;gap:14px;overflow-x:auto;scroll-snap-type:x mandatory;padding-bottom:6px}
.rxi-mini{flex:none;width:130px;scroll-snap-align:start;font:inherit;color:inherit;text-align:left;background:none;border:0;padding:0;cursor:pointer}
.rxi-mini i{display:flex;align-items:flex-end;aspect-ratio:3/4;border-radius:14px;padding:10px;font-style:normal;font-weight:700;background:linear-gradient(160deg,var(--j1),var(--j2));background-size:cover;transition:transform .2s,box-shadow .2s}
.rxi-mini:hover i{transform:translateY(-4px);box-shadow:0 14px 30px rgba(0,0,0,.4)}
.rxi-mini span{display:block;margin-top:8px;font-size:14px}.rxi-mini small{opacity:.6;font-size:12px}
@media(max-width:640px){.rxi-seguir{grid-template-columns:1fr}.rxi-port{display:none}}
/* vacíos */
.rxv{display:grid;justify-items:center;text-align:center;gap:10px;padding:40px 20px;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;color:#f5f1ff}
.rxv svg{width:180px;height:140px;overflow:visible}
.rxv .fl{animation:rxvFlota 4s ease-in-out infinite}.rxv .fl2{animation:rxvFlota 5s .6s ease-in-out infinite}
.rxv .bl{animation:rxvBrilla 2.4s ease-in-out infinite}
.rxv h3{margin:8px 0 0;font-size:22px}.rxv p{margin:0;opacity:.7;max-width:380px}
.rxv .rxi-b{margin-top:10px}
@keyframes rxvFlota{50%{transform:translateY(-8px)}}
@keyframes rxvBrilla{50%{opacity:.35}}
@media(prefers-reduced-motion:reduce){.rxv *{animation:none!important}}
`;
function css() { if (!document.getElementById('rxi-css')) { const s = document.createElement('style'); s.id = 'rxi-css'; s.textContent = CSS; document.head.append(s); } }
const esc = t => String(t ?? '').replace(/[&<>"']/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[c]));
function colores(nombre) {
  let h = 0; for (const ch of String(nombre)) h = (h * 31 + ch.charCodeAt(0)) >>> 0;
  const a = h % 360; return [`hsl(${a} 75% 58%)`, `hsl(${(a + 50) % 360} 80% 52%)`];
}
/* textos por idioma (sigue <html lang>, que pone RexAjustes). Para añadir uno: RexPantallas.textos.xx = {...} */
const TX = {
  es: { noche: 'Buenas noches', dia: 'Buenos días', tarde: 'Buenas tardes', min: 'hace {n} min', h: 'hace {n} h', ayer: 'ayer', dias: 'hace {n} días', seguir: 'Seguir jugando', jugado: 'Jugado {t}', traducido: 'Traducido al español', traduccion: 'Traducción al {n} %', cheats: '{n} cheats listos', jugar: 'Jugar', seguirTrad: 'Seguir traduciendo', cheatsB: 'Cheats', recientes: 'Recientes', sub: 'Abre la carpeta de un juego y REX te dice qué se puede hacer con él.', abrir: 'Abrir un juego',
    v: { biblioteca: ['Tu biblioteca está vacía', 'Abre la carpeta de un juego y REX detecta el motor, qué se puede traducir y qué cheats hay.'], cheats: ['Aún no hay cheats', 'Cuando abras un juego, REX carga el paquete de cheats de su motor.'], traducciones: ['Nada traducido todavía', 'Elige un juego y REX lo pasa al español con la IA local o el traductor que prefieras.'], busqueda: ['No encontré nada', 'Prueba con otra palabra o revisa cómo está escrito.'], error: ['Algo salió mal', 'No pasa nada con tus archivos: REX no cambió nada. Puedes intentarlo otra vez.'] } },
  en: { noche: 'Good evening', dia: 'Good morning', tarde: 'Good afternoon', min: '{n} min ago', h: '{n} h ago', ayer: 'yesterday', dias: '{n} days ago', seguir: 'Continue playing', jugado: 'Played {t}', traducido: 'Fully translated', traduccion: '{n}% translated', cheats: '{n} cheats ready', jugar: 'Play', seguirTrad: 'Keep translating', cheatsB: 'Cheats', recientes: 'Recent', sub: 'Open a game folder and REX tells you what it can do with it.', abrir: 'Open a game',
    v: { biblioteca: ['Your library is empty', 'Open a game folder and REX detects the engine, what can be translated and which cheats exist.'], cheats: ['No cheats yet', "When you open a game, REX loads its engine's cheat pack."], traducciones: ['Nothing translated yet', 'Pick a game and REX translates it with the local AI or the translator you prefer.'], busqueda: ['Nothing found', 'Try another word or check the spelling.'], error: ['Something went wrong', "Your files are fine: REX didn't change anything. You can try again."] } }
};
const tx = () => { const l = (document.documentElement.lang || 'es').slice(0, 2); const ext = root.RexPantallasIdiomas || {}; return TX[l] || ext[l] || TX.en; };
const f_ = (s, o) => s.replace(/\{(\w+)\}/g, (m, k) => o[k]);
function haceCuanto(ts) {
  if (!ts) return ''; const d = (Date.now() - ts) / 1000;
  const T = tx(); if (d < 3600) return f_(T.min, { n: Math.max(1, Math.round(d / 60)) }); if (d < 86400) return f_(T.h, { n: Math.round(d / 3600) });
  const dd = Math.round(d / 86400); return dd === 1 ? T.ayer : f_(T.dias, { n: dd });
}
function franja() { const h = new Date().getHours(); const T = tx(); return h < 5 ? T.noche : h < 12 ? T.dia : h < 19 ? T.tarde : T.noche; }
const portadaCss = j => j.portada ? `;background-image:linear-gradient(180deg,transparent 50%,rgba(0,0,0,.7)),url('${encodeURI(j.portada)}')` : '';

/* ---------- 1 · INICIO ---------- */
const RexInicio = {
  /* lo cambia la pantalla de Ajustes */
  config: { saludo: true, seguir: true, recientes: 8, banner: true },
  montar(el, datos) {
    css(); RexBotones.activar(); let d = datos || {};
    const acc = a => (d.acciones && d.acciones[a]) || (() => {});
    function pinta() {
      const p = d.perfil || { nombre: 'jugador', color: '#8b5cf6' };
      const cf = RexInicio.config; const j = cf.seguir ? d.ultimoJuego : null; const rec = (d.recientes || []).filter(x => !d.ultimoJuego || !cf.seguir || x.id !== d.ultimoJuego.id).slice(0, cf.recientes);
      const ini = p.nombre.trim().split(/\s+/).slice(0, 2).map(w => w[0]).join('').toUpperCase();
      let seguir;
      if (j) {
        const [c1, c2] = colores(j.nombre); const t = j.traduccion || null; const pct = t && t.total ? Math.round(t.hechos / t.total * 100) : null;
        const R = 25, C = 2 * Math.PI * R;
        seguir = `<section class="rxi-seguir rxi-gl" style="--j1:${c1};--j2:${c2}" aria-label="${tx().seguir}">
          <div><p class="rxi-et">${tx().seguir}</p><h2>${esc(j.nombre)}</h2>
          <div class="rxi-meta">${j.motor ? `<span class="rxi-chip">${esc(j.motor)}</span>` : ''}${j.ultimaVez ? `<span class="rxi-chip">${f_(tx().jugado, { t: haceCuanto(j.ultimaVez) })}</span>` : ''}${pct != null ? `<span class="rxi-chip">${pct === 100 ? tx().traducido : f_(tx().traduccion, { n: pct })}</span>` : ''}${j.cheats ? `<span class="rxi-chip">${f_(tx().cheats, { n: j.cheats })}</span>` : ''}</div>
          <div class="rxi-bts">${d.sigue ? `<button class="rxi-b p" data-a="sigue" data-juego="${esc(d.sigue.juego)}"${d.sigue.id === 'jugando' ? ' disabled' : ''}>${esc(d.sigue.t)}</button>` : ''}${d.sigue?.id === 'jugando' ? '' : `<button class="rxi-b${d.sigue ? '' : ' p'}" data-a="seguir">${tx().jugar}</button>`}${pct != null && pct < 100 ? `<button class="rxi-b" data-a="traducir">${tx().seguirTrad}</button>` : ''}<button class="rxi-b" data-a="cheats">${tx().cheatsB}</button></div></div>
          <div class="rxi-port" style="--j1:${c1};--j2:${c2}${portadaCss(j)}">${j.portada ? '' : `<span class="rxp-txt">${esc(j.nombre)}</span>`}
          ${pct != null ? `<svg class="rxi-anillo" viewBox="0 0 62 62" aria-hidden="true"><circle cx="31" cy="31" r="${R}" stroke="rgba(0,0,0,.45)" fill="rgba(10,8,16,.8)"/><circle cx="31" cy="31" r="${R}" stroke="#fff" stroke-linecap="round" stroke-dasharray="${C}" stroke-dashoffset="${C * (1 - pct / 100)}" transform="rotate(-90 31 31)"/><text x="31" y="31">${pct}%</text></svg>` : ''}</div></section>`;
      } else seguir = cf.seguir || !d.ultimoJuego ? `<div class="rxi-gl" data-vacio="biblioteca"></div>` : '';
      el.innerHTML = `<div class="rxi" data-no-traducir><header class="rxi-cab"><span class="rxi-av" style="--c:${esc(p.color)}" aria-hidden="true">${esc(ini)}</span>
        <div><h1>${cf.saludo ? franja() + ', ' : ''}${esc(p.nombre)}</h1><p>${esc(d.subtitulo || tx().sub)}</p></div></header>
        ${seguir}
        ${rec.length ? `<section class="rxi-rec"><h3>${tx().recientes}</h3><div class="rxi-fila">${rec.map(r => { const [a, b] = colores(r.nombre); return `<button class="rxi-mini" data-id="${esc(r.id)}"><i style="--j1:${a};--j2:${b}${portadaCss(r)}" data-id="${esc(r.id)}">${r.portada ? '' : `<span class="rxp-txt">${esc(r.nombre)}</span>`}</i><span>${esc(r.nombre)}</span><small>${esc(r.motor || '')}</small></button>`; }).join('')}</div></section>` : ''}</div>`;
      el.querySelectorAll('[data-a]').forEach(b => b.onclick = () => acc(b.dataset.a)(j));
      el.querySelectorAll('.rxi-mini').forEach(b => b.onclick = () => acc('abrir')((d.recientes || []).find(x => String(x.id) === b.dataset.id)));
      // portadas: imagen propia del jugador > automática > generada con el logo (si está RexPortadas)
      const P = root.RexPortadas;
      if (P) {
        const re = () => pinta();
        const port = el.querySelector('.rxi-port'); if (port && j) P.aplicar(port, j, { editable: true, alGuardar: re });
        el.querySelectorAll('.rxi-mini i').forEach(i => { const r = (d.recientes || []).find(x => String(x.id) === i.dataset.id); if (r) P.aplicar(i, r, { editable: true, alGuardar: re }); });
        const sec = el.querySelector('.rxi-seguir'); if (sec && j && cf.banner) { const b = document.createElement('div'); b.className = 'rxi-banner'; sec.prepend(b); P.aplicar(b, j, { tipo: 'banner', sombra: false }).then(c => { if (c.tipo === 'generada') b.remove(); }); }
      }
      root.RexArte?.seguir(el.querySelector('.rxi-seguir'), j); // fondo del juego
      // animaciones: entrada escalonada, tarjetas 3D, botón magnético, anillo y contador
      RexEfectos.entrada(el.querySelectorAll('.rxi-cab, .rxi-seguir, .rxi-rec h3, .rxi-mini'));
      el.querySelectorAll('.rxi-port').forEach(x => RexEfectos.inclinar(x, 12));
      el.querySelectorAll('.rxi-mini i').forEach(x => RexEfectos.inclinar(x, 14));
      el.querySelectorAll('.rxi-b.p').forEach(x => RexEfectos.magnetico(x));
      const ring = el.querySelector('.rxi-anillo circle:last-of-type');
      if (ring) { const C = +ring.getAttribute('stroke-dasharray'), fin = +ring.getAttribute('stroke-dashoffset'), tx = el.querySelector('.rxi-anillo text');
        const pct = Math.round((1 - fin / C) * 100); ring.style.strokeDashoffset = C;
        const R = RexEfectos.resorte(v => { ring.style.strokeDashoffset = C * (1 - v / 100); tx.textContent = Math.round(Math.max(0, v)) + '%'; }, { rigidez: 40, amortiguacion: 12 });
        setTimeout(() => R.a(pct), 450); }
      const v = el.querySelector('[data-vacio]'); if (v) v.replaceWith(Object.assign(RexVacio.crear({ tipo: 'biblioteca', accion: { texto: tx().abrir, fn: acc('abrir') } }), { className: 'rxv rxi-gl' }));
    }
    pinta();
    return { actualizar(nuevo) { d = Object.assign({}, d, nuevo); RexTransicion.cambiar(pinta); }, cargando() { RexEfectos.esqueleto(el); } };
  }
};

/* ---------- 2 · TRANSICIONES (200 ms) ---------- */
const RexTransicion = {
  duracion: 200,
  /* Cambia la interfaz con fundido + desplazamiento corto. Usa View Transitions si el WebView las tiene. */
  async cambiar(fn, op) {
    const o = Object.assign({ direccion: 'adelante', el: null }, op || {});
    const modo = document.documentElement.dataset.rxTransicion || 'deslizar';
    if (reduceMov() || modo === 'ninguna') return fn();
    document.documentElement.dataset.rxDir = o.direccion;
    if (document.startViewTransition && !o.el) {
      if (!document.getElementById('rxt-css')) {
        const s = document.createElement('style'); s.id = 'rxt-css';
        s.textContent = `::view-transition-old(rex-pag){animation:rxtSale ${this.duracion}ms cubic-bezier(.4,0,1,1) both}::view-transition-new(rex-pag){animation:rxtEntra ${this.duracion}ms cubic-bezier(0,0,.2,1) both}
          [data-rx-dir=atras]::view-transition-old(rex-pag){animation-name:rxtSaleB}[data-rx-dir=atras]::view-transition-new(rex-pag){animation-name:rxtEntraB}
          @keyframes rxtSale{to{opacity:0;transform:translateX(-14px)}}@keyframes rxtEntra{from{opacity:0;transform:translateX(14px)}}
          @keyframes rxtSaleB{to{opacity:0;transform:translateX(14px)}}@keyframes rxtEntraB{from{opacity:0;transform:translateX(-14px)}}
          [data-rx-transicion=fundido]::view-transition-old(rex-pag){animation:rxtF ${this.duracion}ms ease both}[data-rx-transicion=fundido]::view-transition-new(rex-pag){animation:rxtF ${this.duracion}ms ease reverse both}
          [data-rx-transicion=zoom]::view-transition-old(rex-pag){animation:rxtZs ${this.duracion}ms ease-in both}[data-rx-transicion=zoom]::view-transition-new(rex-pag){animation:rxtZe ${this.duracion * 1.4}ms cubic-bezier(.16,1,.3,1) both}
          @keyframes rxtF{to{opacity:0}}@keyframes rxtZs{to{opacity:0;transform:scale(.97)}}@keyframes rxtZe{from{opacity:0;transform:scale(1.03)}}
          /* Solo se anima el contenido: el menú, el fondo WebGL y la mascota siguen vivos y no se fotografían */
          :root{view-transition-name:none}.contenido{view-transition-name:rex-pag}`;
        document.head.append(s);
      }
      const vt = document.startViewTransition(fn); vt.ready.catch(() => {}); return vt.finished.catch(() => {});
    }
    const el = o.el || document.body, dx = o.direccion === 'atras' ? -14 : 14;
    if (el.animate) await el.animate([{ opacity: 1, transform: 'none' }, { opacity: 0, transform: `translateX(${-dx}px)` }], { duration: this.duracion / 2, easing: 'ease-in', fill: 'forwards' }).finished;
    await fn();
    if (el.animate) await el.animate([{ opacity: 0, transform: `translateX(${dx}px)` }, { opacity: 1, transform: 'none' }], { duration: this.duracion / 2, easing: 'ease-out' }).finished;
  },
  /* Muestra una pantalla (por id) y oculta las demás del mismo contenedor: data-pantalla="biblioteca" */
  ir(id, op) {
    return this.cambiar(() => document.querySelectorAll('[data-pantalla]').forEach(p => { p.hidden = p.dataset.pantalla !== id; }), op);
  }
};

/* ---------- 3 · ESTADOS VACÍOS ILUSTRADOS ---------- */
const DIBUJOS = {
  biblioteca: { t: 'Tu biblioteca está vacía', p: 'Abre la carpeta de un juego y REX detecta el motor, qué se puede traducir y qué cheats hay.',
    s: `<g class="fl"><rect x="40" y="40" width="44" height="62" rx="8" fill="url(#g1)" transform="rotate(-10 62 71)"/><rect x="72" y="30" width="44" height="62" rx="8" fill="url(#g2)"/><rect x="104" y="40" width="44" height="62" rx="8" fill="url(#g1)" opacity=".7" transform="rotate(10 126 71)"/></g><g class="bl"><circle cx="150" cy="26" r="3" fill="#fff"/><circle cx="30" cy="34" r="2" fill="#fff"/></g><ellipse cx="94" cy="126" rx="60" ry="6" fill="#000" opacity=".35"/>` },
  cheats: { t: 'Aún no hay cheats', p: 'Cuando abras un juego, REX carga el paquete de cheats de su motor.',
    s: `<g class="fl"><rect x="56" y="34" width="72" height="56" rx="14" fill="url(#g1)"/><circle cx="76" cy="62" r="7" fill="#fff" opacity=".9"/><path d="M98 56h18M107 47v18" stroke="#fff" stroke-width="5" stroke-linecap="round"/></g><g class="bl"><path d="M140 30l4 8 8 4-8 4-4 8-4-8-8-4 8-4z" fill="#fff"/></g><ellipse cx="92" cy="122" rx="48" ry="6" fill="#000" opacity=".35"/>` },
  traducciones: { t: 'Nada traducido todavía', p: 'Elige un juego y REX lo pasa al español con la IA local o el traductor que prefieras.',
    s: `<g class="fl"><rect x="36" y="36" width="64" height="48" rx="12" fill="url(#g1)"/><text x="68" y="66" font-size="20" font-weight="700" fill="#fff" text-anchor="middle">あ</text></g><g class="fl2"><rect x="86" y="56" width="64" height="48" rx="12" fill="url(#g2)"/><text x="118" y="86" font-size="20" font-weight="700" fill="#fff" text-anchor="middle">Ñ</text></g><ellipse cx="94" cy="126" rx="58" ry="6" fill="#000" opacity=".35"/>` },
  busqueda: { t: 'No encontré nada', p: 'Prueba con otra palabra o revisa cómo está escrito.',
    s: `<g class="fl"><circle cx="84" cy="64" r="30" fill="none" stroke="url(#g1)" stroke-width="10"/><path d="M106 86l24 24" stroke="url(#g2)" stroke-width="12" stroke-linecap="round"/></g><ellipse cx="94" cy="128" rx="48" ry="6" fill="#000" opacity=".35"/>` },
  error: { t: 'Algo salió mal', p: 'No pasa nada con tus archivos: REX no cambió nada. Puedes intentarlo otra vez.',
    s: `<g class="fl"><path d="M92 24l52 90H40z" fill="url(#g1)" stroke-linejoin="round"/><rect x="88" y="52" width="8" height="34" rx="4" fill="#fff"/><circle cx="92" cy="98" r="5" fill="#fff"/></g><ellipse cx="92" cy="126" rx="56" ry="6" fill="#000" opacity=".35"/>` }
};
const RexVacio = {
  crear(op) {
    css(); const o = Object.assign({ tipo: 'biblioteca', colores: ['#b47cff', '#3de1ff'] }, op || {});
    if (!Array.isArray(o.colores)) o.colores = ['#b47cff', '#3de1ff'];
    const D = DIBUJOS[o.tipo] || DIBUJOS.biblioteca;
    const el = document.createElement('div'); el.className = 'rxv'; el.setAttribute('data-no-traducir', ''); const u = 'v' + (++RexVacio._n);
    el.innerHTML = `<svg viewBox="0 0 184 140" aria-hidden="true"><defs><linearGradient id="${u}a" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="${o.colores[0]}"/><stop offset="1" stop-color="${o.colores[1]}"/></linearGradient><linearGradient id="${u}b" x1="1" y1="0" x2="0" y2="1"><stop offset="0" stop-color="${o.colores[1]}"/><stop offset="1" stop-color="#ff5fa2"/></linearGradient></defs>${D.s.replace(/#g1/g, '#' + u + 'a').replace(/#g2/g, '#' + u + 'b')}</svg><h3></h3><p></p>`;
    const VT = tx().v[o.tipo] || [D.t, D.p]; el.querySelector('h3').textContent = o.titulo || VT[0]; el.querySelector('p').textContent = o.texto || VT[1];
    if (o.accion) { const b = document.createElement('button'); b.className = 'rxi-b p'; b.style.cssText = `--j1:${o.colores[0]};--j2:${o.colores[1]}`; b.textContent = o.accion.texto; b.onclick = () => o.accion.fn(); el.append(b); }
    requestAnimationFrame(() => RexEfectos.entrada(el.children));
    return el;
  },
  _n: 0, tipos: Object.keys(DIBUJOS)
};


/* ---------- 4 · EFECTOS con física (resortes) ---------- */
const reduceMov = () => { const c = RexEfectos.config; if (!c.activo) return true; if (c.ignorarSistema) return false; return !!(root.matchMedia && matchMedia('(prefers-reduced-motion: reduce)').matches); };
const CSS_FX = `
.rxfx-in{opacity:0;transform:translateY(18px) scale(.985);filter:blur(4px);animation:rxfxIn .7s cubic-bezier(.16,1,.3,1) forwards;animation-delay:calc(var(--i,0) * 70ms)}
@keyframes rxfxIn{to{opacity:1;transform:none;filter:none}}
.rxfx-tilt{transform-style:preserve-3d;will-change:transform}
.rxfx-glare{position:absolute;inset:0;border-radius:inherit;pointer-events:none;background:radial-gradient(circle at var(--gx,50%) var(--gy,50%),rgba(255,255,255,.35),transparent 55%);opacity:0;transition:opacity .3s;mix-blend-mode:overlay}
.rxfx-tilt:hover .rxfx-glare{opacity:1}[data-rx-reflejo=no] .rxfx-glare{display:none}
.rxfx-in{animation-duration:calc(.7s * var(--rx-vel,1))}
.rxfx-rip{position:absolute;border-radius:50%;pointer-events:none;background:rgba(255,255,255,.45);transform:scale(0);animation:rxfxRip .6s cubic-bezier(.2,.8,.2,1) forwards}
@keyframes rxfxRip{to{transform:scale(1);opacity:0}}
.rxfx-sk{position:relative;overflow:hidden;background:rgba(255,255,255,.07);border-radius:12px}
.rxfx-sk::after{content:"";position:absolute;inset:0;transform:translateX(-100%);background:linear-gradient(90deg,transparent,rgba(255,255,255,.12),transparent);animation:rxfxSk 1.3s ease-in-out infinite}
@keyframes rxfxSk{to{transform:translateX(100%)}}
.rxfx-tip{position:fixed;left:0;top:0;z-index:95;pointer-events:none;padding:7px 11px;border-radius:10px;font:13px/1.3 "Segoe UI",system-ui,sans-serif;color:#f5f1ff;background:rgba(16,11,26,.92);border:1px solid rgba(255,255,255,.14);box-shadow:0 8px 24px rgba(0,0,0,.4);opacity:0;transform:translateY(4px) scale(.97);transition:opacity .15s,transform .15s;max-width:260px}
.rxfx-tip.on{opacity:1;transform:none}
@media(prefers-reduced-motion:reduce){.rxfx-in{animation:none;opacity:1;transform:none;filter:none}.rxfx-sk::after{animation:none}}
`;
function cssFx() { if (!document.getElementById('rxfx-css')) { const s = document.createElement('style'); s.id = 'rxfx-css'; s.textContent = CSS_FX; document.head.append(s); } }
/* resorte crítico: sigue un objetivo con masa (más real que una transición CSS) */
function resorte(fn, { rigidez = 170, amortiguacion = 18 } = {}) {
  const cf = RexEfectos.config, vel = cf.velocidad || 1; rigidez *= cf.fisica * vel * vel; amortiguacion *= vel / Math.sqrt(cf.fisica);
  let x = 0, v = 0, obj = 0, raf = 0, last = 0;
  const paso = t => { const dt = Math.min(.032, (t - (last || t)) / 1000) || .016; last = t;
    const f = -rigidez * (x - obj) - amortiguacion * v; v += f * dt; x += v * dt; fn(x);
    if (Math.abs(v) > .0005 || Math.abs(x - obj) > .0005) raf = requestAnimationFrame(paso); else { x = obj; fn(x); raf = 0; last = 0; } };
  return { a(o) { obj = o; if (!raf) raf = requestAnimationFrame(paso); }, get v() { return x; } };
}
const RexEfectos = {
  resorte,
  /* lo cambia la pantalla de Ajustes (RexAjustes) */
  config: { tipDelay: 350, activo: true, ignorarSistema: false, fisica: 1, inclinacion: 1, magnetico: 1, onda: true, entrada: true, velocidad: 1 },
  /* entrada escalonada de los hijos */
  entrada(els) { cssFx(); if (!RexEfectos.config.entrada || reduceMov()) return; [...els].forEach((e, i) => { e.style.setProperty('--i', i); e.classList.remove('rxfx-in'); void e.offsetWidth; e.classList.add('rxfx-in'); }); },
  /* inclinación 3D con resorte y brillo que sigue al cursor */
  inclinar(el, grados = 10) {
    grados *= RexEfectos.config.inclinacion; if (reduceMov() || !grados) return; cssFx(); el.classList.add('rxfx-tilt');
    if (getComputedStyle(el).position === 'static') el.style.position = 'relative';
    const g = document.createElement('span'); g.className = 'rxfx-glare'; el.append(g);
    const base = el.style.transform || '';
    let rx = 0, ry = 0, s = 1;
    const pon = () => { el.style.transform = `${base} perspective(800px) rotateX(${rx}deg) rotateY(${ry}deg) scale(${s})`; };
    const RX = resorte(v => { rx = v; pon(); }), RY = resorte(v => { ry = v; pon(); }), S = resorte(v => { s = 1 + v; pon(); }, { rigidez: 220, amortiguacion: 20 });
    el.addEventListener('pointermove', e => { const r = el.getBoundingClientRect(), x = (e.clientX - r.left) / r.width, y = (e.clientY - r.top) / r.height;
      RY.a((x - .5) * grados * 2); RX.a(-(y - .5) * grados * 2); S.a(.03); g.style.setProperty('--gx', x * 100 + '%'); g.style.setProperty('--gy', y * 100 + '%'); });
    el.addEventListener('pointerleave', () => { RX.a(0); RY.a(0); S.a(0); });
  },
  /* onda al pulsar */
  onda(raiz) {
    cssFx();
    (raiz || document).addEventListener('pointerdown', e => {
      const b = e.target.closest('.rxi-b,.rxp-btn,.rxp-btn2,.rxp-chip,[data-onda]'); if (!b || reduceMov() || !RexEfectos.config.onda) return;
      if (getComputedStyle(b).position === 'static') b.style.position = 'relative'; b.style.overflow = 'hidden';
      const r = b.getBoundingClientRect(), d = Math.max(r.width, r.height) * 2.2, s = document.createElement('span');
      s.className = 'rxfx-rip'; s.style.cssText = `width:${d}px;height:${d}px;left:${e.clientX - r.left - d / 2}px;top:${e.clientY - r.top - d / 2}px`;
      b.append(s); setTimeout(() => s.remove(), 650);
    });
  },
  /* botón magnético: se acerca un poco al cursor */
  magnetico(el, fuerza = .25) {
    if (reduceMov()) return; const f0 = fuerza;
    let tx = 0, ty = 0; const pon = () => { el.style.translate = `${tx}px ${ty}px`; };
    const X = resorte(v => { tx = v; pon(); }, { rigidez: 260, amortiguacion: 16 }), Y = resorte(v => { ty = v; pon(); }, { rigidez: 260, amortiguacion: 16 });
    el.addEventListener('pointermove', e => { const r = el.getBoundingClientRect(); fuerza = f0 * RexEfectos.config.magnetico; X.a((e.clientX - r.left - r.width / 2) * fuerza); Y.a((e.clientY - r.top - r.height / 2) * fuerza); });
    el.addEventListener('pointerleave', () => { X.a(0); Y.a(0); });
  },
  /* contador que sube con resorte */
  contar(el, hasta, { sufijo = '', formato = n => Math.round(n).toLocaleString('es-CO') } = {}) {
    if (reduceMov()) { el.textContent = formato(hasta) + sufijo; return; }
    const R = resorte(v => { el.textContent = formato(Math.max(0, v)) + sufijo; }, { rigidez: 60, amortiguacion: 15 }); R.a(hasta);
  },
  /* tooltips: cualquier elemento con data-rx-tip="texto" */
  tooltips(raiz) {
    cssFx(); const t = document.createElement('div'); t.className = 'rxfx-tip'; t.setAttribute('role', 'tooltip'); document.body.append(t);
    let tm = 0;
    const mostrar = el => { clearTimeout(tm); tm = setTimeout(() => { t.textContent = el.dataset.rxTip; const r = el.getBoundingClientRect();
      t.style.left = Math.min(innerWidth - t.offsetWidth - 8, Math.max(8, r.left + r.width / 2 - t.offsetWidth / 2)) + 'px';
      t.style.top = (r.top - t.offsetHeight - 10 < 8 ? r.bottom + 10 : r.top - t.offsetHeight - 10) + 'px'; t.classList.add('on'); }, RexEfectos.config.tipDelay); };
    const ocultar = () => { clearTimeout(tm); t.classList.remove('on'); };
    const r0 = raiz || document;
    r0.addEventListener('pointerover', e => { const el = e.target.closest('[data-rx-tip]'); el ? mostrar(el) : ocultar(); });
    r0.addEventListener('focusin', e => { const el = e.target.closest('[data-rx-tip]'); if (el) mostrar(el); });
    r0.addEventListener('focusout', ocultar); r0.addEventListener('pointerdown', ocultar);
  },
  /* esqueleto de carga: bloques que brillan mientras llegan los datos */
  esqueleto(el, filas = [['64px', '64px', '50%'], ['100%', '220px'], ['130px', '173px', 'x5']]) {
    cssFx();
    el.innerHTML = `<div class="rxi" aria-busy="true" aria-label="Cargando">
      <div class="rxi-cab"><span class="rxfx-sk" style="width:64px;height:64px;border-radius:50%"></span><div style="flex:1;display:grid;gap:10px"><span class="rxfx-sk" style="height:34px;width:min(420px,70%)"></span><span class="rxfx-sk" style="height:16px;width:min(520px,85%)"></span></div></div>
      <span class="rxfx-sk" style="height:230px;border-radius:22px"></span>
      <div style="display:flex;gap:14px;overflow:hidden">${'<span class="rxfx-sk" style="flex:none;width:130px;height:173px;border-radius:14px"></span>'.repeat(6)}</div></div>`;
  }
};

/* ---------- 5 · BARRA DE TÍTULO propia (ventana sin marco de Tauri) ---------- */
const CSS_VT = `
.rxw{position:fixed;top:0;left:0;right:0;height:38px;z-index:100;display:flex;align-items:center;gap:10px;padding-left:14px;font:600 13px "Segoe UI Variable","Segoe UI",system-ui,sans-serif;color:#f5f1ff;background:linear-gradient(180deg,rgba(10,7,16,.65),rgba(10,7,16,0));user-select:none}
.rxw b{letter-spacing:.3em;font-size:12px;opacity:.9}.rxw span{opacity:.55;font-weight:400}
.rxw .esp{flex:1;align-self:stretch}
.rxw button{width:46px;height:38px;border:0;background:none;color:inherit;display:grid;place-items:center;cursor:default;transition:background .15s}
.rxw button:hover{background:rgba(255,255,255,.1)}.rxw button.x:hover{background:#e81123}
.rxw svg{width:10px;height:10px;stroke:currentColor;fill:none;stroke-width:1.2}
`;
const RexVentana = {
  montar(op) {
    const o = Object.assign({ titulo: 'REX', subtitulo: '' }, op || {});
    const T = root.__TAURI__ && root.__TAURI__.window; if (!T && !o.siempre) return null;
    if (!document.getElementById('rxw-css')) { const s = document.createElement('style'); s.id = 'rxw-css'; s.textContent = CSS_VT; document.head.append(s); }
    const w = T ? T.getCurrentWindow() : null;
    const bar = document.createElement('div'); bar.className = 'rxw'; bar.setAttribute('data-tauri-drag-region', '');
    bar.innerHTML = `<b data-tauri-drag-region></b><span data-tauri-drag-region></span><div class="esp" data-tauri-drag-region></div><span class="rxw-reloj" data-tauri-drag-region></span>
      <button aria-label="Minimizar" data-rx-tip="Minimizar"><svg viewBox="0 0 10 10"><path d="M0 5h10"/></svg></button>
      <button aria-label="Maximizar" data-rx-tip="Maximizar"><svg viewBox="0 0 10 10"><rect x=".5" y=".5" width="9" height="9"/></svg></button>
      <button class="x" aria-label="Cerrar" data-rx-tip="Cerrar"><svg viewBox="0 0 10 10"><path d="M0 0l10 10M10 0L0 10"/></svg></button>`;
    bar.querySelector('b').textContent = o.titulo; bar.querySelector('span').textContent = o.subtitulo;
    const [mi, ma, ce] = bar.querySelectorAll('button');
    mi.onclick = () => w && w.minimize(); ma.onclick = () => w && w.toggleMaximize(); ce.onclick = () => w && w.close();
    bar.addEventListener('dblclick', e => { if (e.target.closest('[data-tauri-drag-region]') && w) w.toggleMaximize(); });
    const rl = bar.querySelector('.rxw-reloj'); const hora = () => { rl.textContent = new Date().toLocaleTimeString(document.documentElement.lang || 'es', { hour: 'numeric', minute: '2-digit', hour12: document.documentElement.dataset.rxHora !== '24' }); };
    hora(); setInterval(hora, 15000); new MutationObserver(hora).observe(document.documentElement, { attributes: true, attributeFilter: ['data-rx-hora', 'lang'] });
    document.body.append(bar); document.documentElement.style.setProperty('--rx-barra', '38px');
    return { titulo(t, s) { bar.querySelector('b').textContent = t; if (s != null) bar.querySelector('span').textContent = s; }, el: bar };
  }
};


/* ---------- 6 · BOTONES llamativos (brillo, cristal, neón, plano) ---------- */
// Estilo global con <html data-rx-botones="brillo|cristal|neon|plano"> (lo pone RexAjustes). Se aplica a .rxi-b y .rxb.
const CSS_BT = `
@property --rxb-ang{syntax:'<angle>';inherits:false;initial-value:0deg}
:root{--rxb-r:14px}
[data-rx-forma=recta]{--rxb-r:6px}[data-rx-forma=pastilla]{--rxb-r:999px}
.rxi-b,.rxb{position:relative;isolation:isolate;overflow:hidden;border-radius:var(--rxb-r);--mx:50%;--my:50%;
  transition:transform .45s cubic-bezier(.34,1.56,.64,1),background .25s,box-shadow .3s,border-color .25s,color .2s;will-change:transform}
.rxi-b::after,.rxb::after{content:"";position:absolute;inset:0;z-index:-1;border-radius:inherit;pointer-events:none;opacity:0;transition:opacity .25s;
  background:radial-gradient(140px circle at var(--mx) var(--my),rgba(255,255,255,.26),transparent 62%)}
.rxi-b:hover::after,.rxb:hover::after{opacity:1}
.rxi-b:hover,.rxb:hover{transform:translateY(-2px)}
.rxi-b:active,.rxb:active{transform:translateY(0) scale(.95);transition-duration:.08s}
.rxi-b:disabled,.rxb:disabled{opacity:.5;cursor:not-allowed;transform:none}
/* destello que cruza el botón principal */
.rxi-b.p::before,.rxb.p::before{content:"";position:absolute;inset:0;z-index:-1;border-radius:inherit;pointer-events:none;
  background:linear-gradient(105deg,transparent 35%,rgba(255,255,255,.45) 50%,transparent 65%);background-size:250% 100%;background-position:150% 0}
[data-rx-destello=si] .rxi-b.p:hover::before,[data-rx-destello=si] .rxb.p:hover::before{animation:rxbBrillo calc(.9s * var(--rx-vel,1)) ease}
@keyframes rxbBrillo{to{background-position:-60% 0}}
/* BRILLO (por defecto): degradado vivo + borde de luz que gira + resplandor */
.rxi-b.p,.rxb.p{border:1.5px solid transparent!important;color:#fff;
  background:linear-gradient(135deg,var(--j1,var(--rx-acento,#ff7a3d)),var(--j2,#ff2d78)) padding-box,
    conic-gradient(from var(--rxb-ang),rgba(255,255,255,.15),rgba(255,255,255,.95) 12%,rgba(255,255,255,.15) 25%,rgba(255,255,255,.15) 60%,rgba(255,255,255,.7) 72%,rgba(255,255,255,.15) 85%) border-box;
  box-shadow:0 10px calc(30px * var(--rx-resplandor,1)) color-mix(in srgb,var(--j2,#ff2d78) calc(40% * var(--rx-resplandor,1)),transparent),inset 0 1px 0 rgba(255,255,255,.35)}
[data-rx-borde=si] .rxi-b.p,[data-rx-borde=si] .rxb.p{animation:rxbGira calc(4s * var(--rx-vel,1)) linear infinite}
:root:not([data-rx-borde]) .rxi-b.p,:root:not([data-rx-borde]) .rxb.p{animation:rxbGira 4s linear infinite}
.rxi-b.p:hover,.rxb.p:hover{box-shadow:0 14px calc(40px * var(--rx-resplandor,1)) color-mix(in srgb,var(--j2,#ff2d78) calc(55% * var(--rx-resplandor,1)),transparent),inset 0 1px 0 rgba(255,255,255,.4)}
@keyframes rxbGira{to{--rxb-ang:360deg}}
/* CRISTAL líquido: desenfoque, reflejo arriba y borde interior */
[data-rx-botones=cristal] .rxi-b,[data-rx-botones=cristal] .rxb{background:rgba(255,255,255,.09);backdrop-filter:blur(14px) saturate(1.8);-webkit-backdrop-filter:blur(14px) saturate(1.8);
  border:1px solid rgba(255,255,255,.22);box-shadow:inset 0 1px 0 rgba(255,255,255,.45),inset 0 -1px 0 rgba(0,0,0,.25),0 8px 24px rgba(0,0,0,.25)}
[data-rx-botones=cristal] .rxi-b.p,[data-rx-botones=cristal] .rxb.p{background:linear-gradient(180deg,rgba(255,255,255,.28),rgba(255,255,255,.04) 55%),color-mix(in srgb,var(--j1,var(--rx-acento,#ff7a3d)) 55%,transparent);border:1px solid rgba(255,255,255,.35)!important;animation:none}
/* NEÓN: contorno que brilla y late */
[data-rx-botones=neon] .rxi-b,[data-rx-botones=neon] .rxb{background:rgba(0,0,0,.35);border:1.5px solid color-mix(in srgb,var(--rx-acento,#28d3ff) 70%,#fff);color:#fff;
  text-shadow:0 0 8px var(--rx-acento,#28d3ff);box-shadow:0 0 calc(12px * var(--rx-resplandor,1)) color-mix(in srgb,var(--rx-acento,#28d3ff) 50%,transparent),inset 0 0 12px color-mix(in srgb,var(--rx-acento,#28d3ff) 25%,transparent)}
[data-rx-botones=neon] .rxi-b.p,[data-rx-botones=neon] .rxb.p{background:color-mix(in srgb,var(--rx-acento,#28d3ff) 18%,rgba(0,0,0,.4));border:1.5px solid var(--rx-acento,#28d3ff)!important;animation:rxbLate calc(2.4s * var(--rx-vel,1)) ease-in-out infinite}
@keyframes rxbLate{50%{box-shadow:0 0 calc(26px * var(--rx-resplandor,1)) var(--rx-acento,#28d3ff),inset 0 0 18px color-mix(in srgb,var(--rx-acento,#28d3ff) 40%,transparent)}}
/* PLANO: sin efectos */
[data-rx-botones=plano] .rxi-b,[data-rx-botones=plano] .rxb{box-shadow:none!important;animation:none!important;backdrop-filter:none}
[data-rx-botones=plano] .rxi-b.p,[data-rx-botones=plano] .rxb.p{background:var(--j1,var(--rx-acento,#ff7a3d));border:0!important}
[data-rx-botones=plano] .rxi-b::after,[data-rx-botones=plano] .rxb::after,[data-rx-botones=plano] .rxi-b::before,[data-rx-botones=plano] .rxb::before{display:none}
/* estados: cargando y listo */
.rxb-giro{display:inline-block;width:16px;height:16px;border-radius:50%;border:2.5px solid currentColor;border-right-color:transparent;animation:rxbG .7s linear infinite;vertical-align:-3px}
@keyframes rxbG{to{transform:rotate(1turn)}}
.rxb-ok svg{width:18px;height:18px;vertical-align:-4px;fill:none;stroke:currentColor;stroke-width:3;stroke-linecap:round;stroke-linejoin:round;stroke-dasharray:24;stroke-dashoffset:24;animation:rxbOk .45s .05s ease forwards}
@keyframes rxbOk{to{stroke-dashoffset:0}}
.rxi-b[aria-busy=true],.rxb[aria-busy=true]{pointer-events:none}
.rxb-mal{animation:rxbMal .4s}@keyframes rxbMal{20%,60%{translate:-5px 0}40%,80%{translate:5px 0}}
@media(prefers-reduced-motion:reduce){.rxi-b.p,.rxb.p{animation:none!important}}
`;
const RexBotones = {
  /* activa el reflejo que sigue al cursor dentro de los botones */
  activar(raiz) {
    if (!document.getElementById('rxb-css')) { const s = document.createElement('style'); s.id = 'rxb-css'; s.textContent = CSS_BT; document.head.append(s); }
    if (RexBotones._on) return; RexBotones._on = 1;
    document.addEventListener('pointermove', e => { const b = e.target.closest && e.target.closest('.rxi-b,.rxb'); if (!b) return; const r = b.getBoundingClientRect(); b.style.setProperty('--mx', (e.clientX - r.left) + 'px'); b.style.setProperty('--my', (e.clientY - r.top) + 'px'); }, { passive: true });
  },
  /* muestra un giro mientras la promesa trabaja y luego un ✓ (o tiembla si falla) */
  async cargando(btn, promesa, { ok = 'Listo', mal = 'No se pudo' } = {}) {
    const antes = btn.innerHTML, w = btn.offsetWidth; btn.style.minWidth = w + 'px'; btn.setAttribute('aria-busy', 'true');
    btn.innerHTML = '<span class="rxb-giro" aria-hidden="true"></span>';
    try { const r = await promesa; btn.innerHTML = `<span class="rxb-ok"><svg viewBox="0 0 24 24"><path d="M5 12l5 5L20 7"/></svg> ${ok}</span>`; return r; }
    catch (e) { btn.textContent = mal; btn.classList.add('rxb-mal'); throw e; }
    finally { btn.removeAttribute('aria-busy'); setTimeout(() => { btn.innerHTML = antes; btn.classList.remove('rxb-mal'); btn.style.minWidth = ''; }, 1500); }
  }
};

root.RexPantallas = { textos: TX, version: '1.2.0' }; root.RexBotones = RexBotones; root.RexInicio = RexInicio; root.RexEfectos = RexEfectos; root.RexVentana = RexVentana; root.RexTransicion = RexTransicion; root.RexVacio = RexVacio;
if (typeof module === 'object' && module.exports) module.exports = { RexBotones, RexInicio, RexTransicion, RexVacio, RexEfectos, RexVentana };
})(typeof window !== 'undefined' ? window : this);
