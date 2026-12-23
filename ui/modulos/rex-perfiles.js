/*! REX Perfiles v1.5 · perfiles locales, intro con voz y centro de cuentas
 *  Requiere rex-fondos.js. Uso:
 *    const app = await RexPerfiles.iniciar({ version: '0.31.0', novedades: ['...'], fondos: fondoMontado });
 *    app.perfil  -> perfil activo     app.abrirCentro()  app.cambiarPerfil()  app.verIntro()
 */
(function (root) {
'use strict';
const VERSION_DATOS = 1;
const COLORES = ['#8b5cf6', '#ec4899', '#f59e0b', '#10b981', '#06b6d4', '#ef4444', '#6366f1', '#84cc16'];
const ACENTO = {
  ojo: ['#ff6a3d', '#ff2a2a'], agujero: ['#ffd9a0', '#ff8a3d'], neon: ['#b47cff', '#3de1ff'], pop: ['#ffe14d', '#ff4fa0'],
  suave: ['#ffd1e0', '#b9a7ff'], quasar: ['#c7b5ff', '#7aa2ff'], galaxia: ['#e8f0ff', '#8fb3ff'], aurora: ['#6cffb5', '#c07dff'],
  oceano: ['#7af7ff', '#3d9bff'], retro: ['#ffd36b', '#ff4fa8']
};
const SALUDOS = { m: 'Bienvenido', f: 'Bienvenida', n: 'Te damos la bienvenida' };

/* ---------- países: saludos, modismos y voz ---------- */
// s: saludos [antes del nombre, después del nombre]; p: primera vez; ok / logro / error: muletillas para los avisos con voz.
// d: cómo se pronuncia algo que la voz leería mal. loc: idiomas de voz preferidos. az: voz neuronal de Azure (opcional, en línea).
const PAISES = {
  CO: { n: 'Colombia', loc: ['es-CO', 'es-US', 'es-419', 'es-MX'], az: 'es-CO-GonzaloNeural',
    s: [['¡Quiubo,', '¿Qué más pues?'], ['¡Hola,', '¿Cómo va todo, parce?'], ['¡Bienvenido de nuevo,', 'Qué chimba verlo por acá.'], ['¡Ey,', '¿Listo pa\' jugar?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos pa\' lo que necesite, parce.'], ok: ['Listo, parce.', 'De una.', 'Hágale, quedó listo.'], logro: ['¡Uy, qué chimba!', '¡Qué nota!'], error: ['Uy, qué embarrada.', 'Ay, juemadre, algo falló.'] },
  MX: { n: 'México', loc: ['es-MX', 'es-US', 'es-419'], az: 'es-MX-JorgeNeural',
    s: [['¡Qué onda,', '¿Cómo andas?'], ['¡Quihubo,', '¿Listo para jugar?'], ['¡Bienvenido de nuevo,', 'Qué padre verte.']],
    p: ['¡Bienvenido a REX,', 'Aquí andamos para lo que ocupes.'], ok: ['¡Órale, listo!', 'Ya quedó.'], logro: ['¡Qué padre!', '¡Está bien chido!'], error: ['¡Híjole, algo falló!'] },
  AR: { n: 'Argentina', loc: ['es-AR', 'es-419', 'es-US', 'es-MX'], az: 'es-AR-TomasNeural',
    s: [['¡Hola,', '¿Todo bien?'], ['¡Buenas,', '¿Cómo andás, che?'], ['¡Qué tal,', '¿Arrancamos?']],
    p: ['¡Bienvenido a REX,', 'Acá estamos para lo que necesites.'], ok: ['¡Listo, che!', 'Ya está.'], logro: ['¡Qué genial!', '¡Bárbaro!'], error: ['Uh, algo salió mal, che.'] },
  CL: { n: 'Chile', loc: ['es-CL', 'es-419', 'es-US', 'es-MX'], az: 'es-CL-LorenzoNeural',
    s: [['¡Wena,', '¿Cómo estái?'], ['¡Hola,', '¿Todo bien, po?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos pa\' lo que necesites.'], ok: ['¡Listo, al tiro!'], logro: ['¡Qué bacán!', '¡La raja!'], error: ['Uy, algo falló, po.'] },
  PE: { n: 'Perú', loc: ['es-PE', 'es-419', 'es-US', 'es-MX'], az: 'es-PE-AlexNeural',
    s: [['¡Habla,', '¿Qué tal, causa?'], ['¡Hola,', '¿Todo bien?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesites, causa.'], ok: ['¡Listo, causa!'], logro: ['¡Qué chévere!', '¡Bacán!'], error: ['Uy, algo falló, pe.'] },
  VE: { n: 'Venezuela', loc: ['es-VE', 'es-419', 'es-US', 'es-MX'], az: 'es-VE-SebastianNeural',
    s: [['¡Épale,', '¿Qué más?'], ['¡Hola,', '¿Todo fino, chamo?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos pa\' lo que necesites, mi pana.'], ok: ['¡Listo, mi pana!', 'Fino.'], logro: ['¡Qué chévere, vale!', '¡Burda de bueno!'], error: ['Epa, algo falló.'] },
  EC: { n: 'Ecuador', loc: ['es-EC', 'es-419', 'es-US', 'es-MX'], az: 'es-EC-LuisNeural',
    s: [['¡Hola,', '¿Qué más, ñaño?'], ['¡Qué fue,', '¿Todo bien?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesites.'], ok: ['¡Listo, ñaño!'], logro: ['¡Qué bacán!', '¡Chévere!'], error: ['Uy, algo falló.'] },
  BO: { n: 'Bolivia', loc: ['es-BO', 'es-419', 'es-US', 'es-MX'], az: 'es-BO-MarceloNeural',
    s: [['¡Hola,', '¿Qué tal?'], ['¡Buenas,', '¿Todo bien?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesites.'], ok: ['¡Listo!'], logro: ['¡Qué genial!'], error: ['Uy, algo falló.'] },
  UY: { n: 'Uruguay', loc: ['es-UY', 'es-AR', 'es-419', 'es-US'], az: 'es-UY-MateoNeural',
    s: [['¡Hola,', '¿Todo bien, bo?'], ['¡Buenas,', '¿Arrancamos?']],
    p: ['¡Bienvenido a REX,', 'Acá estamos para lo que necesites.'], ok: ['¡Listo, ta!'], logro: ['¡Qué buenazo!'], error: ['Uh, algo salió mal.'] },
  PY: { n: 'Paraguay', loc: ['es-PY', 'es-AR', 'es-419', 'es-US'], az: 'es-PY-MarioNeural',
    s: [['¡Hola,', '¿Qué tal, che?'], ['¡Buenas,', '¿Todo bien?']],
    p: ['¡Bienvenido a REX,', 'Acá estamos para lo que necesites.'], ok: ['¡Listo, che!'], logro: ['¡Qué buena onda!'], error: ['Uh, algo falló.'] },
  CU: { n: 'Cuba', loc: ['es-CU', 'es-US', 'es-419', 'es-MX'], az: 'es-CU-ManuelNeural',
    s: [['¡Asere,', '¿Qué volá?'], ['¡Hola,', '¿Cómo andas, mi hermano?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos pa\' lo que necesites, asere.'], ok: ['¡Listo, asere!'], logro: ['¡Qué bárbaro!', '¡Está en talla!'], error: ['Ay, algo falló.'] },
  DO: { n: 'República Dominicana', loc: ['es-DO', 'es-US', 'es-419', 'es-MX'], az: 'es-DO-EmilioNeural',
    s: [['¡Qué lo que,', '¿Todo bien?'], ['¡Hola,', '¿Qué hay, mi loco?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos pa\' lo que necesites.'], ok: ['¡Listo, mi loco!', 'Tranquilo, ya está.'], logro: ['¡Qué chévere!', '¡Tá to\'!'], error: ['Diablo, algo falló.'] },
  PR: { n: 'Puerto Rico', loc: ['es-PR', 'es-US', 'es-419', 'es-MX'], az: 'es-PR-VictorNeural',
    s: [['¡Wepa,', '¿Qué es la que hay?'], ['¡Hola,', '¿Todo bien, pana?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos pa\' lo que necesites, pana.'], ok: ['¡Listo, pana!'], logro: ['¡Qué brutal!', '¡Está cabrón!'], error: ['Diantre, algo falló.'] },
  GT: { n: 'Guatemala', loc: ['es-GT', 'es-MX', 'es-419', 'es-US'], az: 'es-GT-AndresNeural',
    s: [['¡Qué onda,', '¿Qué tal, vos?'], ['¡Hola,', '¿Todo bien?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesités.'], ok: ['¡Listo, vos!'], logro: ['¡Qué chilero!', '¡Qué chivo!'], error: ['Uy, algo falló.'] },
  HN: { n: 'Honduras', loc: ['es-HN', 'es-MX', 'es-419', 'es-US'], az: 'es-HN-CarlosNeural',
    s: [['¡Qué onda,', '¿Qué tal, maje?'], ['¡Hola,', '¿Todo bien?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesités.'], ok: ['¡Listo, maje!'], logro: ['¡Qué macizo!', '¡Qué tuanis!'], error: ['Uy, algo falló.'] },
  SV: { n: 'El Salvador', loc: ['es-SV', 'es-MX', 'es-419', 'es-US'], az: 'es-SV-RodrigoNeural',
    s: [['¡Qué ondas,', '¿Todo bien?'], ['¡Hola,', '¿Qué tal, vos?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesités.'], ok: ['¡Listo, chero!'], logro: ['¡Qué chivo!', '¡Qué chivo, vaya!'], error: ['Ay, algo falló.'] },
  NI: { n: 'Nicaragua', loc: ['es-NI', 'es-MX', 'es-419', 'es-US'], az: 'es-NI-FedericoNeural',
    s: [['¡Qué onda,', '¿Qué tal, chele?'], ['¡Hola,', '¿Todo bien?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesités.'], ok: ['¡Listo, chele!'], logro: ['¡Qué tuanis!', '¡Qué chivo!'], error: ['Ideay, algo falló.'] },
  CR: { n: 'Costa Rica', loc: ['es-CR', 'es-MX', 'es-419', 'es-US'], az: 'es-CR-JuanNeural',
    s: [['¡Pura vida,', '¿Todo bien, mae?'], ['¡Hola,', '¿Qué hubo, mae?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que ocupe, mae.'], ok: ['¡Listo, mae!', 'Pura vida, ya está.'], logro: ['¡Qué tuanis!', '¡Qué chiva!'], error: ['Diay, algo falló.'] },
  PA: { n: 'Panamá', loc: ['es-PA', 'es-419', 'es-US', 'es-MX'], az: 'es-PA-RobertoNeural',
    s: [['¡Hola,', '¿Qué xopá?', '¿Qué sopá?'], ['¡Buenas,', '¿Todo bien, fren?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesites, fren.'], ok: ['¡Listo, fren!'], logro: ['¡Qué chévere!', '¡Qué pritty!'], error: ['Ey, algo falló.'] },
  ES: { n: 'España', loc: ['es-ES'], az: 'es-ES-AlvaroNeural',
    s: [['¡Hola,', '¿Qué tal?'], ['¡Buenas,', '¿Echamos una partida?']],
    p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesites.'], ok: ['¡Hecho!', 'Listo.'], logro: ['¡Qué guay!', '¡Genial!'], error: ['Vaya, algo ha fallado.'] },
  XX: { n: 'Otro país', loc: ['es-US', 'es-419', 'es-MX', 'es-ES'], az: 'es-US-AlonsoNeural',
    s: [['¡Hola,', '¿Todo bien?']], p: ['¡Bienvenido a REX,', 'Aquí estamos para lo que necesites.'], ok: ['Listo.'], logro: ['¡Genial!'], error: ['Algo falló.'] }
};
const azar = a => a[Math.floor(Math.random() * a.length)];
/* ajusta las frases al saludo elegido (Bienvenido / Bienvenida / neutro) */
function genero(frase, p) {
  return frase.map(t => p.saludo === 'f' ? t.replace(/Bienvenido/g, 'Bienvenida')
    : p.saludo === 'n' ? t.replace('¡Bienvenido a REX,', '¡Te damos la bienvenida a REX,').replace('¡Bienvenido de nuevo,', '¡Qué bueno verte,') : t);
}
function paisPorIdioma() {
  const l = (navigator.languages || [navigator.language || '']).find(x => /^es-/i.test(x));
  const c = l ? l.split('-')[1].toUpperCase() : ''; return PAISES[c] ? c : 'CO';
}

/* ---------- almacenamiento local (Tauri store o localStorage) ---------- */
async function crearAlmacen() {
  const T = root.__TAURI__;
  if (T && T.store && typeof T.store.load === 'function') {
    try {
      const st = await T.store.load('perfiles.json', { autoSave: false });
      return { tipo: 'tauri', leer: () => st.get('datos'), guardar: async d => { await st.set('datos', d); await st.save(); } };
    } catch (e) { console.warn('[RexPerfiles] store de Tauri no disponible, uso localStorage', e); }
  }
  return {
    tipo: 'local',
    leer: async () => { try { return JSON.parse(localStorage.getItem('rex.perfiles') || 'null'); } catch { return null; } },
    guardar: async d => { try { localStorage.setItem('rex.perfiles', JSON.stringify(d)); } catch {} }
  };
}
const vacio = () => ({ v: VERSION_DATOS, ultimo: null, perfiles: [] });
const nuevoId = () => 'p' + Date.now().toString(36) + Math.random().toString(36).slice(2, 7);
function perfilNuevo(nombre, extra) {
  return Object.assign({
    id: nuevoId(), nombre, color: COLORES[Math.floor(Math.random() * COLORES.length)], saludo: 'm',
    creado: Date.now(), ultimoAcceso: Date.now(), sesiones: 0, ultimaVersionVista: null,
    pais: null, pin: null, logros: {}, stats: { juegos: 0, traducciones: 0, textos: 0, cheats: 0, guardados: 0, minutos: 0 },
    prefs: { fondo: 'agujero', calidad: 'auto', fps: 60, intro: true, avisos: true, sonidos: true, fondoPorJuego: true, modismos: true,
      voz: { activa: true, motor: 'kokoro', kokoro: 'em_alex', piper: 'es_MX-ald-medium', nombre: '', velocidad: 1, tono: 1, volumen: 1 } }
  }, extra || {});
}
/* completa perfiles guardados por versiones anteriores */
function completar(p) {
  const base = perfilNuevo(p.nombre || '');
  const r = Object.assign({}, base, p);
  r.stats = Object.assign({}, base.stats, p.stats); r.logros = Object.assign({}, p.logros);
  r.prefs = Object.assign({}, base.prefs, p.prefs); r.prefs.voz = Object.assign({}, base.prefs.voz, p.prefs && p.prefs.voz);
  return r;
}
const PIPER = [['es_MX-claude-high', 'México 1 (alta)'], ['es_MX-ald-medium', 'México 2'], ['es_AR-daniela-high', 'Argentina (alta)'],
  ['es_ES-davefx-medium', 'España 1'], ['es_ES-sharvard-medium:0', 'España 2'], ['es_ES-sharvard-medium:1', 'España 3']];
const LOGROS = [
  ['primer_juego', 'Primer juego', 'Abriste tu primer juego en REX', p => p.stats.juegos >= 1],
  ['traductor', 'Traductor', 'Terminaste tu primera traducción', p => p.stats.traducciones >= 1],
  ['mil_textos', 'Mil palabras', 'Llevas 1.000 textos traducidos', p => p.stats.textos >= 1000],
  ['diez_mil', 'Biblioteca de Babel', 'Llevas 10.000 textos traducidos', p => p.stats.textos >= 10000],
  ['tramposo', 'Con ventaja', 'Activaste tu primer cheat', p => p.stats.cheats >= 1],
  ['editor', 'Mano maestra', 'Editaste 10 guardados', p => p.stats.guardados >= 10],
  ['coleccion', 'Coleccionista', 'Tienes 10 juegos en REX', p => p.stats.juegos >= 10],
  ['maraton', 'Maratón', '10 horas de juego con REX', p => p.stats.minutos >= 600],
  ['fiel', 'De la casa', 'Abriste REX 30 veces', p => p.sesiones >= 30]
];
async function hashPin(sal, pin) {
  const b = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(sal + ':' + pin));
  return [...new Uint8Array(b)].map(x => x.toString(16).padStart(2, '0')).join('');
}

/* ---------- voz ---------- */
const Voz = {
  disponible: () => 'speechSynthesis' in root,
  lista() {
    if (!this.disponible()) return Promise.resolve([]);
    return new Promise(res => {
      const s = speechSynthesis, v = s.getVoices();
      if (v.length) return res(v);
      const fin = () => res(s.getVoices());
      s.addEventListener('voiceschanged', fin, { once: true }); setTimeout(fin, 1500);
    });
  },
  async espanol(pais) {
    const loc = (PAISES[pais] || PAISES.CO).loc;
    const nota = v => (/natural|online|neural/i.test(v.name) ? 10 : 0) + (loc.includes(v.lang) ? 8 - loc.indexOf(v.lang) : /^es-ES/i.test(v.lang) ? 0 : 1);
    return (await this.lista()).filter(v => /^es/i.test(v.lang)).sort((a, b) => nota(b) - nota(a));
  },
  async decir(texto, cfg, motorExterno) {
    if (!cfg || !cfg.activa) return;
    root.RexVivos?.subtitulo(texto);
    if (motorExterno && cfg.motor !== 'windows') { try { return await motorExterno(texto, cfg); } catch (e) { console.warn('[RexPerfiles] motor de voz externo falló', e); } }
    if (!this.disponible()) return;
    speechSynthesis.cancel();
    const u = new SpeechSynthesisUtterance(texto);
    const vs = await this.espanol(cfg.pais);
    const v = vs.find(x => x.name === cfg.nombre) || vs[0];
    if (v) { u.voice = v; u.lang = v.lang; } else u.lang = 'es-ES';
    u.rate = cfg.velocidad || 1; u.pitch = cfg.tono || 1; u.volume = cfg.volumen ?? 1;
    return new Promise(r => { u.onend = r; u.onerror = r; speechSynthesis.speak(u); setTimeout(r, 9000); });
  },
  callar() { if (this.disponible()) speechSynthesis.cancel(); }
};

/* ---------- sonido de entrada (sintetizado, sin archivos) ---------- */
function acorde(vol) {
  try {
    const C = root.AudioContext || root.webkitAudioContext; if (!C) return;
    const ac = new C();
    if (ac.state === 'suspended') { ac.close(); return; }
    const t = ac.currentTime, out = ac.createGain(), f = ac.createBiquadFilter();
    f.type = 'lowpass'; f.frequency.setValueAtTime(300, t); f.frequency.exponentialRampToValueAtTime(3200, t + 1.2);
    out.gain.setValueAtTime(0, t); out.gain.linearRampToValueAtTime(.14 * vol, t + .25); out.gain.exponentialRampToValueAtTime(.0005, t + 3.2);
    f.connect(out); out.connect(ac.destination);
    [220, 277.18, 329.63, 440, 554.37].forEach((hz, i) => {
      const o = ac.createOscillator(); o.type = i % 2 ? 'sine' : 'triangle'; o.frequency.value = hz; o.detune.value = (i - 2) * 4;
      o.connect(f); o.start(t + i * .06); o.stop(t + 3.3);
    });
    setTimeout(() => ac.close(), 3600);
  } catch {}
}

/* ---------- utilidades DOM ---------- */
function h(tag, props, ...hijos) {
  const e = document.createElement(tag);
  for (const k in props || {}) {
    const v = props[k];
    if (k === 'class') e.className = v; else if (k === 'style') e.style.cssText = v;
    else if (k.startsWith('on')) e.addEventListener(k.slice(2), v); else if (v !== false && v != null) e.setAttribute(k, v === true ? '' : v);
  }
  for (const c of hijos.flat()) if (c != null && c !== false) e.append(c instanceof Node ? c : document.createTextNode(String(c)));
  return e;
}
const iniciales = n => n.trim().split(/\s+/).slice(0, 2).map(w => w[0] || '').join('').toUpperCase() || '?';
function avatar(p, size) {
  return h('span', { class: 'rxp-av', style: `--c:${p.color};width:${size}px;height:${size}px;font-size:${Math.round(size * .38)}px`, 'aria-hidden': 'true' }, iniciales(p.nombre));
}
function franja() { const hr = new Date().getHours(); return hr < 5 ? 'Buenas noches' : hr < 12 ? 'Buenos días' : hr < 19 ? 'Buenas tardes' : 'Buenas noches'; }
function haceCuanto(ts) {
  const d = (Date.now() - ts) / 1000;
  if (d < 90) return 'hace un momento'; if (d < 3600) return `hace ${Math.round(d / 60)} min`;
  if (d < 86400) return `hace ${Math.round(d / 3600)} h`; const dd = Math.round(d / 86400); return dd === 1 ? 'ayer' : `hace ${dd} días`;
}

const CSS = `
.rxp-capa{position:fixed;inset:0;z-index:60;display:grid;place-items:center;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;color:#f5f1ff;padding:16px}
.rxp-capa *{box-sizing:border-box;min-width:0}
.rxp-velo{position:absolute;inset:0;background:#000;transition:opacity 1.4s ease}
.rxp-vidrio{position:relative;background:rgba(16,11,26,.58);backdrop-filter:blur(22px) saturate(1.3);-webkit-backdrop-filter:blur(22px) saturate(1.3);border:1px solid rgba(255,255,255,.12);border-radius:24px;box-shadow:0 30px 80px rgba(0,0,0,.45)}
.rxp-card{width:min(560px,100%);padding:32px;animation:rxpSube .7s cubic-bezier(.2,.8,.2,1) both}
.rxp-card h1{margin:0 0 6px;font-size:clamp(28px,4vw,40px);line-height:1.08;font-weight:700}
.rxp-card p{margin:0 0 20px;opacity:.78}
.rxp-lbl{display:block;font-size:14px;opacity:.75;margin:18px 0 8px}
.rxp-in{width:100%;font:inherit;font-size:18px;color:inherit;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.18);border-radius:14px;padding:14px 16px;outline:none;transition:border-color .2s,background .2s}
.rxp-in:focus{border-color:rgba(255,255,255,.55);background:rgba(255,255,255,.11)}
.rxp-chips{display:flex;flex-wrap:wrap;gap:8px}
.rxp-chip{font:inherit;font-size:14px;color:inherit;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.15);border-radius:999px;padding:9px 14px;min-height:40px;cursor:pointer;display:inline-flex;align-items:center;gap:8px;transition:background .2s,transform .15s}
.rxp-chip:hover{background:rgba(255,255,255,.12)}.rxp-chip:active{transform:scale(.97)}
.rxp-chip[aria-pressed=true]{background:#f5f1ff;color:#140e20;font-weight:600}
.rxp-dot{width:12px;height:12px;border-radius:50%;background:linear-gradient(135deg,var(--a),var(--b))}
.rxp-fila{display:flex;gap:10px;align-items:center;flex-wrap:wrap}
.rxp-btn{font:inherit;font-weight:600;color:#140e20;background:#f5f1ff;border:0;border-radius:14px;padding:13px 22px;min-height:46px;cursor:pointer;transition:transform .15s,box-shadow .2s}
.rxp-btn:hover{box-shadow:0 8px 30px rgba(255,255,255,.18)}.rxp-btn:active{transform:scale(.97)}
.rxp-btn:disabled{opacity:.4;cursor:default;box-shadow:none}
.rxp-btn2{font:inherit;color:inherit;background:transparent;border:1px solid rgba(255,255,255,.22);border-radius:14px;padding:12px 18px;min-height:46px;cursor:pointer}
.rxp-btn2:hover{background:rgba(255,255,255,.08)}
.rxp-peligro{border-color:rgba(255,90,90,.5);color:#ffb3b3}
.rxp-capa button:focus-visible,.rxp-capa input:focus-visible,.rxp-capa select:focus-visible{outline:2px solid #fff;outline-offset:2px}
.rxp-sw{display:inline-flex;align-items:center;gap:10px;cursor:pointer;user-select:none}
.rxp-sw input{appearance:none;width:44px;height:26px;border-radius:99px;background:rgba(255,255,255,.18);position:relative;cursor:pointer;transition:background .2s;margin:0}
.rxp-sw input::after{content:"";position:absolute;top:3px;left:3px;width:20px;height:20px;border-radius:50%;background:#fff;transition:transform .2s}
.rxp-sw input:checked{background:#8b5cf6}.rxp-sw input:checked::after{transform:translateX(18px)}
.rxp-av{display:inline-grid;place-items:center;border-radius:50%;font-weight:700;color:#fff;background:radial-gradient(circle at 30% 25%,color-mix(in srgb,var(--c) 55%,#fff),var(--c) 55%,color-mix(in srgb,var(--c) 60%,#000));box-shadow:0 0 0 2px rgba(255,255,255,.15),0 10px 30px color-mix(in srgb,var(--c) 45%,transparent);flex:none}
.rxp-pasos{display:flex;gap:6px;margin-bottom:18px}.rxp-pasos i{height:4px;flex:1;border-radius:4px;background:rgba(255,255,255,.15)}.rxp-pasos i.on{background:#f5f1ff}
/* selector de perfiles */
.rxp-quien{text-align:center;animation:rxpSube .7s cubic-bezier(.2,.8,.2,1) both}
.rxp-quien h1{font-size:clamp(28px,4vw,44px);margin:0 0 28px}
.rxp-avs{display:flex;flex-wrap:wrap;justify-content:center;gap:26px}
.rxp-avbtn{font:inherit;color:inherit;background:none;border:0;cursor:pointer;display:grid;justify-items:center;gap:10px;padding:8px;border-radius:20px;transition:transform .25s}
.rxp-avbtn:hover{transform:translateY(-4px) scale(1.04)}
.rxp-avbtn .rxp-av{transition:box-shadow .25s}
.rxp-avbtn:hover .rxp-av,.rxp-avbtn.ult .rxp-av{box-shadow:0 0 0 3px #fff,0 14px 40px color-mix(in srgb,var(--c) 60%,transparent)}
.rxp-avbtn small{opacity:.6;font-size:13px}
/* intro */
.rxp-intro{text-align:center;pointer-events:none;width:100%}
.rxp-logo{letter-spacing:.6em;font-weight:700;font-size:15px;opacity:0;animation:rxpAparece 1s .3s ease forwards;margin-left:.6em}
.rxp-hola{font-size:clamp(18px,2.4vw,26px);opacity:0;margin-top:26px;animation:rxpSube .9s .9s cubic-bezier(.2,.8,.2,1) forwards;font-weight:300}
.rxp-nombre{font-size:clamp(48px,9vw,128px);font-weight:800;line-height:1.02;margin:6px 0 0;letter-spacing:-.02em;overflow-wrap:anywhere}
.rxp-nombre span{display:inline-block;opacity:0;background:linear-gradient(120deg,var(--a),#fff 45%,var(--b));background-size:220% 100%;-webkit-background-clip:text;background-clip:text;color:transparent;animation:rxpLetra .9s cubic-bezier(.2,.8,.2,1) forwards,rxpBrillo 3.2s 1.8s ease-in-out infinite;filter:drop-shadow(0 0 30px color-mix(in srgb,var(--b) 50%,transparent))}
.rxp-ver{display:inline-flex;gap:10px;align-items:center;margin-top:26px;padding:9px 18px;border-radius:999px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.15);backdrop-filter:blur(10px);opacity:0;animation:rxpSube .8s 2.1s cubic-bezier(.2,.8,.2,1) forwards;font-size:15px}
.rxp-ver b{color:var(--a)}
.rxp-linea{position:absolute;left:0;right:0;top:50%;height:1px;background:linear-gradient(90deg,transparent,var(--a),transparent);opacity:0;animation:rxpBarrido 1.6s .5s ease forwards}
.rxp-saltar{position:absolute;bottom:22px;left:0;right:0;text-align:center;font-size:13px;opacity:0;animation:rxpAparece 1s 1.5s forwards}
.rxp-sale{animation:rxpSale .8s ease forwards!important}
/* novedades */
.rxp-nov ul{margin:0 0 22px;padding-left:20px}.rxp-nov li{margin:6px 0}
/* centro de cuentas */
.rxp-centro{width:min(980px,100%);max-height:min(720px,calc(100vh - 32px));display:grid;grid-template-columns:minmax(0,300px) minmax(0,1fr);overflow:hidden;animation:rxpSube .5s cubic-bezier(.2,.8,.2,1) both}
.rxp-lista{border-right:1px solid rgba(255,255,255,.1);padding:22px;overflow:auto;display:flex;flex-direction:column;gap:6px}
.rxp-lista h2,.rxp-det h2{margin:0 0 12px;font-size:22px}
.rxp-item{font:inherit;color:inherit;text-align:left;display:flex;gap:12px;align-items:center;background:none;border:1px solid transparent;border-radius:14px;padding:10px;cursor:pointer}
.rxp-item:hover{background:rgba(255,255,255,.06)}.rxp-item[aria-current=true]{background:rgba(255,255,255,.1);border-color:rgba(255,255,255,.15)}
.rxp-item small{display:block;opacity:.6;font-size:13px}
.rxp-det{padding:26px;overflow:auto}
.rxp-cab{display:flex;gap:18px;align-items:center;margin-bottom:8px}
.rxp-stats{display:flex;gap:22px;flex-wrap:wrap;opacity:.75;font-size:14px;margin-bottom:6px}
.rxp-grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:4px 18px}
.rxp-sel{width:100%;font:inherit;color:inherit;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.18);border-radius:12px;padding:11px 12px;min-height:44px}
.rxp-sel option{color:#000}
.rxp-rng{width:100%;accent-color:#8b5cf6}
.rxp-pie{display:flex;gap:10px;flex-wrap:wrap;margin-top:24px;padding-top:18px;border-top:1px solid rgba(255,255,255,.1)}
.rxp-x{position:absolute;top:14px;right:14px;width:40px;height:40px;border-radius:12px;border:1px solid rgba(255,255,255,.15);background:rgba(255,255,255,.06);color:inherit;font-size:20px;cursor:pointer}
.rxp-aviso{font-size:13px;opacity:.65;margin-top:10px}
@media(max-width:720px){.rxp-centro{grid-template-columns:1fr}.rxp-lista{border-right:0;border-bottom:1px solid rgba(255,255,255,.1);max-height:220px}}
.rxp-toasts{position:fixed;right:18px;top:74px;z-index:90;display:flex;flex-direction:column;gap:10px;align-items:flex-end;pointer-events:none;font-family:"Segoe UI Variable","Segoe UI",system-ui,sans-serif;color:#f5f1ff}
body[data-avisos="arriba-der"] .rxp-toasts{top:auto;bottom:18px}
.rxp-toast{display:flex;gap:12px;align-items:center;max-width:380px;padding:12px 16px;border-radius:16px;background:rgba(16,11,26,.75);backdrop-filter:blur(18px);border:1px solid rgba(255,255,255,.14);box-shadow:0 14px 40px rgba(0,0,0,.4);animation:rxpToast .45s cubic-bezier(.2,.8,.2,1) both}
.rxp-toast i{width:10px;height:10px;border-radius:50%;flex:none;background:var(--t);box-shadow:0 0 12px var(--t)}
.rxp-toast.logro{border-color:rgba(255,215,120,.5);background:linear-gradient(110deg,rgba(40,28,8,.85),rgba(16,11,26,.85) 40%,rgba(60,40,10,.85) 50%,rgba(16,11,26,.85) 60%);background-size:300% 100%;animation:rxpToast .45s cubic-bezier(.2,.8,.2,1) both,rxpBrillo 2.4s .4s ease-in-out 2}
.rxp-toast b{display:block}.rxp-toast small{opacity:.75}
.rxp-toast.sale{animation:rxpSale .4s ease forwards}
.rxp-pin{display:flex;gap:10px;justify-content:center;margin:18px 0}
.rxp-pin input{width:52px;height:60px;text-align:center;font:inherit;font-size:26px;color:inherit;background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.2);border-radius:14px;outline:none}
.rxp-pin input:focus{border-color:#fff}
.rxp-err{color:#ffb3b3;min-height:1.4em;text-align:center}
.rxp-tiembla{animation:rxpTiembla .35s}
.rxp-logros{display:flex;flex-wrap:wrap;gap:8px}
.rxp-logro{font-size:13px;padding:7px 12px;border-radius:999px;border:1px solid rgba(255,255,255,.15);opacity:.45}
.rxp-logro.si{opacity:1;border-color:rgba(255,215,120,.6);background:rgba(255,200,90,.12)}
.rxp-num{display:grid;grid-template-columns:repeat(auto-fit,minmax(110px,1fr));gap:10px;margin-top:6px}
.rxp-num div{background:rgba(255,255,255,.05);border-radius:14px;padding:10px 12px}.rxp-num b{display:block;font-size:22px}.rxp-num small{opacity:.65}
@keyframes rxpToast{from{opacity:0;transform:translateX(30px) scale(.96)}}
@keyframes rxpTiembla{20%,60%{transform:translateX(-8px)}40%,80%{transform:translateX(8px)}}
@keyframes rxpSube{from{opacity:0;transform:translateY(22px);filter:blur(6px)}to{opacity:1;transform:none;filter:none}}
@keyframes rxpAparece{to{opacity:.85}}
@keyframes rxpLetra{from{opacity:0;transform:translateY(.45em) scale(.9);filter:blur(12px)}to{opacity:1;transform:none;filter:blur(0)}}
@keyframes rxpBrillo{0%,100%{background-position:100% 0}50%{background-position:0 0}}
@keyframes rxpBarrido{0%{opacity:0;transform:scaleX(0)}40%{opacity:.9}100%{opacity:0;transform:scaleX(1)}}
@keyframes rxpSale{to{opacity:0;transform:scale(1.04);filter:blur(10px)}}
@media(prefers-reduced-motion:reduce){.rxp-capa *{animation-duration:.01s!important;animation-delay:0s!important}}
`;

async function iniciar(op) {
  const o = Object.assign({ version: '0.0.0', novedades: [], fondos: null, fondoInicial: 'agujero', motorVoz: null, sonido: true, alCambiar: null }, op || {});
  if (!document.getElementById('rxp-css')) document.head.append(h('style', { id: 'rxp-css' }, CSS));
  const alm = await crearAlmacen();
  let datos = (await alm.leer()) || vacio();
  if (!Array.isArray(datos.perfiles)) datos = vacio();
  datos.perfiles = datos.perfiles.map(completar);
  const guardar = () => alm.guardar(datos);
  const lista = () => (root.RexFondos ? RexFondos.lista : [{ id: 'agujero', nombre: 'Agujero negro' }]);
  const F = o.fondos;
  const ponerFondo = p => { if (F && p) { F.cambiar(p.prefs.fondo); F.calidad(p.prefs.calidad); F.fps(p.prefs.fps); } };
  let activo = null;

  function capa() { const c = h('div', { class: 'rxp-capa' }); document.body.append(c); return c; }
  function cerrar(c) { return new Promise(r => { c.firstElementChild && c.lastElementChild.classList.add('rxp-sale'); setTimeout(() => { c.remove(); r(); }, 700); }); }

  const vozDe = p => Object.assign({}, p.prefs.voz, { pais: p.pais || 'XX', azure: (PAISES[p.pais] || PAISES.XX).az });
  const habla = p => p.prefs.modismos && PAISES[p.pais] ? PAISES[p.pais] : null;
  /* --- avisos (toasts) --- */
  let toasts = null;
  function toast(titulo, sub, color, clase) {
    if (!toasts) { toasts = h('div', { class: 'rxp-toasts', 'aria-live': 'polite' }); document.body.append(toasts); }
    const t = h('div', { class: 'rxp-toast ' + (clase || ''), style: `--t:${color}` }, h('i'), h('div', null, h('b', null, titulo), sub ? h('small', null, sub) : null));
    toasts.append(t);
    setTimeout(() => { t.classList.add('sale'); setTimeout(() => t.remove(), 420); }, clase === 'logro' ? 5200 : 3800);
  }
  const COL = { ok: '#34d399', error: '#f87171', info: '#a78bfa', aviso: '#fbbf24' };
  function avisar(texto, op) {
    const x = Object.assign({ tipo: 'info', detalle: '', voz: true }, op || {});
    toast(texto, x.detalle, COL[x.tipo] || COL.info);
    if (root.RexSonidos && activo?.prefs.sonidos) (x.tipo === 'error' ? RexSonidos.error : RexSonidos.ok)();
    if (x.voz && activo && activo.prefs.avisos) {
      const P = habla(activo), mul = P && (x.tipo === 'error' ? P.error : x.tipo === 'ok' ? P.ok : null);
      Voz.decir((mul ? azar(mul) + ' ' : '') + (x.dicho || texto), vozDe(activo), o.motorVoz);
    }
  }
  const listaLogros = () => root.RexPremios?.logros || LOGROS;
  async function revisarLogros(p, callado) {
    for (const [id, titulo, desc, cumple] of listaLogros()) if (!p.logros[id] && cumple(p)) {
      p.logros[id] = Date.now();
      if (!callado && p.id === activo?.id) {
        toast('Logro: ' + titulo, desc, '#fbbf24', 'logro'); root.dispatchEvent(new Event('rex:logro'));
        if (root.RexSonidos && p.prefs.sonidos) RexSonidos.logro();
        const P = habla(p); if (p.prefs.avisos) Voz.decir((P ? azar(P.logro) + ' ' : '') + 'Logro desbloqueado: ' + titulo, vozDe(p), o.motorVoz);
      }
    }
  }
  async function registrar(evento, n) {
    if (!activo) return; const k = { juego: 'juegos', traduccion: 'traducciones', textos: 'textos', cheat: 'cheats', guardado: 'guardados', minutos: 'minutos' }[evento] || evento;
    if (!(k in activo.stats)) return;
    activo.stats[k] += n == null ? 1 : n; root.RexPremios?.registro(k, n == null ? 1 : n); await revisarLogros(activo); await guardar();
  }

  /* --- PIN opcional --- */
  const intentos = {};
  function dialogoPin(titulo, sub) {
    return new Promise(resolve => {
      const c = capa();
      const casillas = [0, 1, 2, 3].map(i => h('input', { inputmode: 'numeric', maxlength: 1, 'aria-label': 'Dígito ' + (i + 1), autocomplete: 'off', type: 'password' }));
      const err = h('div', { class: 'rxp-err', role: 'alert' });
      const card = h('div', { class: 'rxp-vidrio rxp-card', role: 'dialog', 'aria-modal': 'true', 'aria-label': titulo, style: 'width:min(420px,100%);text-align:center' },
        h('h1', { style: 'font-size:28px' }, titulo), h('p', null, sub), h('div', { class: 'rxp-pin' }, casillas), err,
        h('button', { class: 'rxp-btn2', onclick: () => { c.remove(); resolve(null); } }, 'Cancelar'));
      c.append(card);
      const api = { c, card, err, limpiar() { casillas.forEach(x => x.value = ''); casillas[0].focus(); }, fin(v) { c.remove(); resolve(v); } };
      casillas.forEach((x, i) => {
        x.addEventListener('input', () => { x.value = x.value.replace(/\D/g, ''); if (x.value && i < 3) casillas[i + 1].focus(); if (casillas.every(y => y.value)) api.enviar && api.enviar(casillas.map(y => y.value).join(''), api); });
        x.addEventListener('keydown', e => { if (e.key === 'Backspace' && !x.value && i) casillas[i - 1].focus(); if (e.key === 'Escape') api.fin(null); });
      });
      setTimeout(() => casillas[0].focus(), 60);
      dialogoPin.ultimo = api;
    });
  }
  async function pedirPin(p) {
    if (!p.pin) return true;
    const pr = dialogoPin('Hola, ' + p.nombre, 'Escribe tu PIN de 4 números.');
    const api = dialogoPin.ultimo;
    api.enviar = async (pin, a) => {
      const it = intentos[p.id] || (intentos[p.id] = { n: 0, hasta: 0 });
      if (Date.now() < it.hasta) { a.err.textContent = `Demasiados intentos. Espera ${Math.ceil((it.hasta - Date.now()) / 1000)} s.`; a.limpiar(); return; }
      if (await hashPin(p.pin.sal, pin) === p.pin.hash) { it.n = 0; a.fin(true); return; }
      it.n++; if (it.n >= 5) { it.hasta = Date.now() + 30000; it.n = 0; }
      a.err.textContent = 'PIN incorrecto'; a.card.classList.remove('rxp-tiembla'); void a.card.offsetWidth; a.card.classList.add('rxp-tiembla');
      root.RexSonidos && RexSonidos.error(); a.limpiar();
    };
    return !!(await pr);
  }
  async function ponerPin(p) {
    const pr = dialogoPin('Nuevo PIN', 'Elige 4 números para ' + p.nombre + '. Es un candado simple para que nadie entre a tu perfil por error; no cifra tus partidas ni tus datos.');
    const api = dialogoPin.ultimo; let primero = null;
    api.enviar = async (pin, a) => {
      if (!primero) { primero = pin; a.card.querySelector('p').textContent = 'Escríbelo otra vez para confirmar.'; a.err.textContent = ''; a.limpiar(); return; }
      if (pin !== primero) { primero = null; a.card.querySelector('p').textContent = 'No coincidían. Elige 4 números otra vez.'; a.limpiar(); return; }
      const sal = crypto.getRandomValues(new Uint32Array(4)).join('-');
      p.pin = { sal, hash: await hashPin(sal, pin) }; await guardar(); a.fin(true);
    };
    return !!(await pr);
  }

  /* --- primera vez: pedir nombre --- */
  function bienvenidaNueva(permitirCancelar) {
    return new Promise(resolve => {
      const c = capa();
      let paso = 0;
      const PREG = root.RexPreguntas?.PASOS || [], elegido = root.RexPreguntas?.inicial(); // mascota, 2D o pixel art y gustos: rex-preguntas.js
      const p = perfilNuevo('');
      p.prefs.fondo = o.fondoInicial;
      const card = h('div', { class: 'rxp-vidrio rxp-card', role: 'dialog', 'aria-modal': 'true', 'aria-label': 'Crear perfil' });
      c.append(card);
      function dibuja() {
        card.replaceChildren();
        card.append(h('div', { class: 'rxp-pasos' }, Array.from({ length: 4 + PREG.length }, (_, i) => i).map(i => h('i', { class: i <= paso ? 'on' : '' }))));
        if (paso === 0) {
          const inp = h('input', { class: 'rxp-in', id: 'rxp-nom', maxlength: 24, autocomplete: 'off', placeholder: 'Tu nombre o apodo', value: p.nombre });
          const sig = h('button', { class: 'rxp-btn', disabled: !p.nombre.trim() }, 'Continuar');
          inp.addEventListener('input', () => { p.nombre = inp.value; sig.disabled = !inp.value.trim(); });
          inp.addEventListener('keydown', e => { if (e.key === 'Enter' && inp.value.trim()) { paso = 1; dibuja(); } });
          sig.addEventListener('click', () => { paso = 1; dibuja(); });
          card.append(h('h1', null, datos.perfiles.length ? 'Nuevo perfil' : 'Hola, soy REX'),
            h('p', null, '¿Cómo te llamo? Lo uso para saludarte cada vez que abras la app.'),
            h('label', { class: 'rxp-lbl', for: 'rxp-nom' }, 'Nombre'), inp,
            h('label', { class: 'rxp-lbl' }, '¿Cómo te saludo?'),
            h('div', { class: 'rxp-chips' }, Object.entries(SALUDOS).map(([k, v]) => h('button', { class: 'rxp-chip', 'aria-pressed': String(p.saludo === k), onclick: () => { p.saludo = k; dibuja(); } }, v))),
            h('div', { class: 'rxp-fila', style: 'margin-top:26px' }, sig, permitirCancelar ? h('button', { class: 'rxp-btn2', onclick: () => cerrar(c).then(() => resolve(null)) }, 'Cancelar') : null));
          setTimeout(() => inp.focus(), 60);
        } else if (paso === 1) {
          if (!p.pais) p.pais = paisPorIdioma();
          card.append(h('h1', null, '¿De dónde eres?'), h('p', null, 'Así te saludo con palabras de tu tierra y elijo una voz con tu acento.'),
            h('div', { class: 'rxp-chips' }, Object.entries(PAISES).map(([k, v]) => h('button', { class: 'rxp-chip', 'aria-pressed': String(p.pais === k), onclick: () => { p.pais = k; dibuja(); } }, v.n))),
            h('label', { class: 'rxp-sw', style: 'margin-top:18px' }, h('input', { type: 'checkbox', checked: p.prefs.modismos, onchange: e => { p.prefs.modismos = e.target.checked; } }), 'Hablarme como en mi país'),
            h('div', { class: 'rxp-fila', style: 'margin-top:26px' }, h('button', { class: 'rxp-btn', onclick: () => { paso = 2; dibuja(); } }, 'Continuar'), h('button', { class: 'rxp-btn2', onclick: () => { paso = 0; dibuja(); } }, 'Atrás')));
        } else if (paso === 2) {
          card.append(h('h1', null, 'Elige tu fondo'), h('p', null, 'Se ve detrás de la app y en tu intro. Puedes cambiarlo cuando quieras.'),
            h('div', { class: 'rxp-chips' }, lista().map(f => h('button', {
              class: 'rxp-chip', 'aria-pressed': String(p.prefs.fondo === f.id),
              onclick: () => { p.prefs.fondo = f.id; if (F) F.cambiar(f.id); dibuja(); }
            }, h('span', { class: 'rxp-dot', style: `--a:${(ACENTO[f.id] || ACENTO.agujero)[0]};--b:${(ACENTO[f.id] || ACENTO.agujero)[1]}` }), f.nombre))),
            h('div', { class: 'rxp-fila', style: 'margin-top:26px' }, h('button', { class: 'rxp-btn', onclick: () => { paso = 3; dibuja(); } }, 'Continuar'), h('button', { class: 'rxp-btn2', onclick: () => { paso = 1; dibuja(); } }, 'Atrás')));
        } else if (paso < 3 + PREG.length) {
          root.RexPreguntas.pintarPaso(card, PREG[paso - 3], elegido, dibuja, [h('button', { class: 'rxp-btn', onclick: () => { paso++; dibuja(); } }, 'Continuar'), h('button', { class: 'rxp-btn2', onclick: () => { paso--; dibuja(); } }, 'Atrás')], [...card.childNodes]);
        } else {
          const sw = h('input', { type: 'checkbox', checked: p.prefs.voz.activa, onchange: e => { p.prefs.voz.activa = e.target.checked; } });
          card.append(h('h1', null, 'Voz de bienvenida'), h('p', null, 'REX puede decir tu nombre en voz alta al abrir. Usa las voces en español de Windows, sin internet.'),
            h('label', { class: 'rxp-sw' }, sw, 'Saludarme con voz'),
            h('div', { class: 'rxp-fila', style: 'margin-top:14px' }, h('button', { class: 'rxp-btn2', onclick: () => { const P = habla(p); Voz.decir(P ? `${P.p[0]} ${p.nombre.trim()}. ${P.p[2] || P.p[1]}` : `${SALUDOS[p.saludo]}, ${p.nombre.trim()}.`, Object.assign(vozDe(p), { activa: true }), o.motorVoz); } }, 'Probar la voz')),
            h('div', { class: 'rxp-fila', style: 'margin-top:26px' },
              h('button', { class: 'rxp-btn', onclick: async () => { p.nombre = p.nombre.trim(); if (elegido) { root.RexPreguntas.pendiente = elegido; p.prefs.sonidos = !!elegido['son.activos']; } datos.perfiles.push(p); datos.ultimo = p.id; await guardar(); await cerrar(c); resolve(p); } }, 'Empezar'),
              h('button', { class: 'rxp-btn2', onclick: () => { paso = 2 + PREG.length; dibuja(); } }, 'Atrás')));
        }
      }
      dibuja();
    });
  }

  /* --- ¿quién eres? (si hay varios perfiles) --- */
  function quienEres() {
    return new Promise(resolve => {
      const c = capa();
      // v0.36: al cambiar de perfil con la app abierta no había fondo y el selector se mezclaba con Inicio; Esc vuelve al perfil actual.
      if (activo) {
        c.style.cssText += ';background:rgba(8,6,14,.78);backdrop-filter:blur(10px);-webkit-backdrop-filter:blur(10px)';
        const esc = e => { if (!c.isConnected) return document.removeEventListener('keydown', esc); if (e.key === 'Escape') { document.removeEventListener('keydown', esc); cerrar(c).then(() => resolve('quedarse')); } };
        document.addEventListener('keydown', esc);
      }
      const caja = h('div', { class: 'rxp-quien', role: 'dialog', 'aria-label': 'Elegir perfil' });
      const ord = [...datos.perfiles].sort((a, b) => b.ultimoAcceso - a.ultimoAcceso);
      caja.append(h('h1', null, '¿Quién va a jugar?'), h('div', { class: 'rxp-avs' },
        ord.map(p => h('button', { class: 'rxp-avbtn' + (p.id === datos.ultimo ? ' ult' : ''), onclick: () => cerrar(c).then(() => resolve(p)), onmouseenter: () => ponerFondo(p) },
          avatar(p, 108), h('span', null, p.nombre), h('small', null, haceCuanto(p.ultimoAcceso)))),
        h('button', { class: 'rxp-avbtn', onclick: () => cerrar(c).then(() => resolve('nuevo')) },
          h('span', { class: 'rxp-av', style: '--c:#3a3150;width:108px;height:108px;font-size:44px' }, '+'), h('span', null, 'Nuevo perfil'), h('small', null, ' '))));
      c.append(caja);
      const ult = ord.find(p => p.id === datos.ultimo) || ord[0]; ponerFondo(ult);
      setTimeout(() => caja.querySelector('.ult, .rxp-avbtn')?.focus(), 80);
    });
  }

  /* --- intro --- */
  function intro(p, primeraVez) {
    // v1.4: si está rex-bienvenida.js, el saludo va en pantalla negra y luego se hunde/disuelve en el inicio.
    const BV = root.RexBienvenida;
    if (BV && o.bienvenida !== false) {
      if (BV.config.mostrar === false && !primeraVez) { ponerFondo(p); return Promise.resolve(); }
      ponerFondo(p);
      const [a, b] = ACENTO[p.prefs.fondo] || ACENTO.agujero;
      const P = habla(p), frase = P ? genero(primeraVez ? P.p : azar(P.s), p) : null;
      const saludo = frase ? frase[0] : primeraVez ? SALUDOS[p.saludo] + ' a REX,' : franja() + ', ' + (p.saludo === 'n' ? 'qué bueno verte' : SALUDOS[p.saludo].toLowerCase() + ' de nuevo') + ',';
      const texto = frase ? `${frase[0]} ${p.nombre}. ${frase[2] || frase[1]} ${primeraVez ? '' : 'Estás en la versión ' + o.version + '.'}`
        : primeraVez ? `${SALUDOS[p.saludo]} a REX, ${p.nombre}.` : `${franja()}, ${p.nombre}. ${p.saludo === 'n' ? 'Qué bueno verte.' : SALUDOS[p.saludo] + ' de nuevo.'} Estás en la versión ${o.version}.`;
      const decir = () => {
        const r = Voz.decir(texto, vozDe(p), o.motorVoz);
        // Si el navegador bloqueó el audio sin interacción, se habla en el primer clic o tecla.
        setTimeout(() => {
          if ((o.motorVoz && p.prefs.voz.motor !== 'windows') || !p.prefs.voz.activa || !Voz.disponible() || speechSynthesis.speaking) return;
          const ya = () => { removeEventListener('pointerdown', ya, true); removeEventListener('keydown', ya, true); Voz.decir(texto, vozDe(p)); };
          addEventListener('pointerdown', ya, true); addEventListener('keydown', ya, true);
          setTimeout(() => { removeEventListener('pointerdown', ya, true); removeEventListener('keydown', ya, true); }, 15000);
        }, 900);
        return r;
      };
      return BV.mostrar({
        nombre: p.nombre, saludo, linea2: frase ? frase[1] : '', version: o.version, colores: [a, b],
        decir: p.prefs.voz && p.prefs.voz.activa ? decir : null,
        sonido: o.sonido ? () => acorde(p.prefs.voz.volumen ?? 1) : null,
        objetivo: o.objetivoBienvenida || null, fondo: o.fondos || null, volumen: p.prefs.voz.volumen ?? 1
      }).then(() => {});   // se cumple al EMPEZAR a irse: el inicio se monta y se ve aparecer
    }
    return new Promise(resolve => {
      ponerFondo(p);
      const [a, b] = ACENTO[p.prefs.fondo] || ACENTO.agujero;
      const c = capa(); c.style.cssText += `--a:${a};--b:${b};cursor:pointer`;
      const velo = h('div', { class: 'rxp-velo' });
      const nombre = h('div', { class: 'rxp-nombre', 'aria-label': p.nombre });
      [...p.nombre].forEach((ch, i) => nombre.append(h('span', { style: `animation-delay:${1.25 + i * .055}s,${1.9 + i * .055}s`, 'aria-hidden': 'true' }, ch === ' ' ? ' ' : ch)));
      const P = habla(p), frase = P ? genero(primeraVez ? P.p : azar(P.s), p) : null;
      const saludo = frase ? frase[0] : primeraVez ? SALUDOS[p.saludo] + ' a REX,' : franja() + ', ' + (p.saludo === 'n' ? 'qué bueno verte' : SALUDOS[p.saludo].toLowerCase() + ' de nuevo') + ',';
      const caja = h('div', { class: 'rxp-intro' }, h('div', { class: 'rxp-logo' }, 'REX'), h('div', { class: 'rxp-hola' }, saludo), nombre,
        frase ? h('div', { class: 'rxp-hola', style: 'animation-delay:1.7s;margin-top:10px' }, frase[1]) : null,
        h('div', { class: 'rxp-ver' }, 'Estás en la actualización ', h('b', null, o.version)));
      c.append(velo, h('div', { class: 'rxp-linea' }), caja, h('div', { class: 'rxp-saltar' }, 'Clic, Espacio o Esc para continuar'));
      requestAnimationFrame(() => requestAnimationFrame(() => { velo.style.opacity = '0'; }));
      if (o.sonido) setTimeout(() => acorde(p.prefs.voz.volumen ?? 1), 250);
      const texto = frase ? `${frase[0]} ${p.nombre}. ${frase[2] || frase[1]} ${primeraVez ? '' : 'Estás en la versión ' + o.version + '.'}`
        : primeraVez ? `${SALUDOS[p.saludo]} a REX, ${p.nombre}.` : `${franja()}, ${p.nombre}. ${p.saludo === 'n' ? 'Qué bueno verte.' : SALUDOS[p.saludo] + ' de nuevo.'} Estás en la versión ${o.version}.`;
      setTimeout(() => {
        Voz.decir(texto, vozDe(p), o.motorVoz);
        // Si el navegador bloqueó el audio sin interacción, se habla en el primer clic o tecla.
        setTimeout(() => {
          if ((o.motorVoz && p.prefs.voz.motor !== 'windows') || !p.prefs.voz.activa || !Voz.disponible() || speechSynthesis.speaking) return;
          const ya = () => { removeEventListener('pointerdown', ya, true); removeEventListener('keydown', ya, true); Voz.decir(texto, vozDe(p)); };
          addEventListener('pointerdown', ya, true); addEventListener('keydown', ya, true);
        }, 900);
      }, 1100);
      let hecho = false;
      const fin = () => { if (hecho) return; hecho = true; removeEventListener('keydown', tecla); c.querySelectorAll('.rxp-intro,.rxp-saltar').forEach(x => x.classList.add('rxp-sale')); setTimeout(() => { c.remove(); resolve(); }, 750); };
      const tecla = e => { if (e.key === ' ' || e.key === 'Escape' || e.key === 'Enter') { e.preventDefault(); fin(); } };
      addEventListener('keydown', tecla); c.addEventListener('click', fin);
      setTimeout(fin, 5600 + p.nombre.length * 55);
    });
  }

  function novedades(p) {
    if (!o.novedades.length || p.ultimaVersionVista === o.version) return Promise.resolve();
    return new Promise(resolve => {
      const c = capa();
      const card = h('div', { class: 'rxp-vidrio rxp-card rxp-nov', role: 'dialog', 'aria-label': 'Novedades' },
        h('h1', null, 'Novedades de la ' + o.version), h('p', null, 'Esto cambió desde la última vez que abriste REX.'),
        h('ul', null, o.novedades.map(n => h('li', null, n))),
        h('button', { class: 'rxp-btn', onclick: () => cerrar(c).then(resolve) }, 'Entendido'));
      c.append(card);
    }).then(() => { p.ultimaVersionVista = o.version; return guardar(); });
  }

  function preguntarPais(p) {
    return new Promise(resolve => {
      const c = capa(); let k = paisPorIdioma();
      const card = h('div', { class: 'rxp-vidrio rxp-card', role: 'dialog', 'aria-label': 'País' });
      const dib = () => card.replaceChildren(h('h1', null, p.nombre + ', ¿de dónde eres?'), h('p', null, 'Así te saludo con palabras de tu tierra y elijo una voz con tu acento.'),
        h('div', { class: 'rxp-chips' }, Object.entries(PAISES).map(([id, v]) => h('button', { class: 'rxp-chip', 'aria-pressed': String(k === id), onclick: () => { k = id; dib(); } }, v.n))),
        h('div', { class: 'rxp-fila', style: 'margin-top:26px' }, h('button', { class: 'rxp-btn', onclick: async () => { p.pais = k; await guardar(); await cerrar(c); resolve(); } }, 'Listo'),
          h('button', { class: 'rxp-btn2', onclick: async () => { p.pais = 'XX'; p.prefs.modismos = false; await guardar(); await cerrar(c); resolve(); } }, 'Prefiero no decirlo')));
      dib(); c.append(card);
    });
  }
  async function entrar(p, primeraVez) {
    if (!p.pais) await preguntarPais(p);
    p.sesiones++; p.ultimoAcceso = Date.now(); datos.ultimo = p.id; activo = p;
    if (root.RexSonidos) RexSonidos.activo = !!p.prefs.sonidos;
    await revisarLogros(p, true); await guardar();
    if ((p.prefs.intro && !o.sinIntro) || primeraVez) await intro(p, primeraVez); else ponerFondo(p);
    if (root.RexBienvenida) root.RexBienvenida.quitarCortina();   // por si no hubo saludo: que no quede la pantalla negra
    o.sinIntro = true;
    if (!primeraVez) await novedades(p); else { p.ultimaVersionVista = o.version; await guardar(); }
    o.alCambiar && o.alCambiar(p);
    return p;
  }

  async function flujo(forzarSelector) {
    if (!datos.perfiles.length) return entrar(await bienvenidaNueva(false), true);
    // Si la pantalla solo se recargó (misma sesión de la app), seguir con el mismo perfil sin saludar otra vez.
    const yaEstaba = o.sinIntro && !forzarSelector && datos.perfiles.find(x => x.id === datos.ultimo);
    if (yaEstaba) return entrar(yaEstaba, false);
    if (datos.perfiles.length > 1 || forzarSelector) {
      const r = await quienEres();
      if (r === 'quedarse') { ponerFondo(activo); return activo; }
      if (r === 'nuevo') { const n = await bienvenidaNueva(true); return n ? entrar(n, true) : flujo(true); }
      if (!(await pedirPin(r))) return flujo(true);
      return entrar(r, false);
    }
    if (!(await pedirPin(datos.perfiles[0]))) return flujo(true);
    return entrar(datos.perfiles[0], false);
  }

  /* --- centro de cuentas --- */
  function abrirCentro() {
    return new Promise(resolve => {
      const c = capa(); c.style.background = 'rgba(0,0,0,.35)';
      const panel = h('div', { class: 'rxp-vidrio rxp-centro', role: 'dialog', 'aria-modal': 'true', 'aria-label': 'Centro de cuentas' });
      c.append(panel);
      let sel = activo ? activo.id : datos.perfiles[0]?.id;
      let confirmar = false; const abiertos = new Set();
      const salir = () => { removeEventListener('keydown', esc); Voz.callar(); if (activo) ponerFondo(activo); cerrar(c).then(() => resolve(activo)); };
      const esc = e => { if (e.key === 'Escape') salir(); };
      addEventListener('keydown', esc);
      c.addEventListener('click', e => { if (e.target === c) salir(); });
      async function dibuja() {
        const p = datos.perfiles.find(x => x.id === sel);
        const izq = h('div', { class: 'rxp-lista' }, h('h2', null, 'Perfiles'),
          datos.perfiles.map(x => h('button', { class: 'rxp-item', 'aria-current': String(x.id === sel), onclick: async () => { if (x.pin && x.id !== activo?.id && !abiertos.has(x.id)) { if (!(await pedirPin(x))) return; abiertos.add(x.id); } sel = x.id; confirmar = false; dibuja(); } },
            avatar(x, 42), h('span', null, x.nombre, h('small', null, x.id === activo?.id ? 'En uso ahora' : haceCuanto(x.ultimoAcceso))))),
          h('button', { class: 'rxp-item', onclick: async () => { const n = await bienvenidaNueva(true); if (n) { sel = n.id; } dibuja(); } },
            h('span', { class: 'rxp-av', style: '--c:#3a3150;width:42px;height:42px;font-size:20px' }, '+'), h('span', null, 'Nuevo perfil')));
        const der = h('div', { class: 'rxp-det' });
        if (p) {
          const set = (fn) => async e => { fn(e); await guardar(); if (p.id === activo?.id && o.alCambiar) o.alCambiar(p); };
          const voces = await Voz.espanol(p.pais);
          const nom = h('input', { class: 'rxp-in', id: 'rxp-cn', maxlength: 24, value: p.nombre });
          nom.addEventListener('change', set(() => { if (nom.value.trim()) p.nombre = nom.value.trim(); dibuja(); }));
          der.append(
            h('div', { class: 'rxp-cab' }, avatar(p, 72), h('div', null, h('h2', { style: 'margin:0' }, p.nombre), root.RexPremios?.titulo(p) ? h('small', { style: 'opacity:.8' }, root.RexPremios.titulo(p)) : null,
              h('div', { class: 'rxp-stats' }, h('span', null, `${p.sesiones} sesiones`), h('span', null, 'Creado el ' + new Date(p.creado).toLocaleDateString('es-CO')), h('span', null, 'Último acceso ' + haceCuanto(p.ultimoAcceso))))),
            h('div', { class: 'rxp-num' }, [['juegos', 'Juegos'], ['traducciones', 'Traducciones'], ['textos', 'Textos traducidos'], ['cheats', 'Cheats usados'], ['guardados', 'Guardados editados'], ['minutos', 'Horas jugadas']]
              .map(([k, t]) => h('div', null, h('b', null, k === 'minutos' ? (p.stats.minutos / 60).toFixed(1) : p.stats[k].toLocaleString('es-CO')), h('small', null, t)))),
            h('label', { class: 'rxp-lbl' }, `Logros (${listaLogros().filter(l => p.logros[l[0]]).length} de ${listaLogros().length})`),
            h('div', { class: 'rxp-logros' }, listaLogros().map(([id, t, d]) => h('span', { class: 'rxp-logro' + (p.logros[id] ? ' si' : ''), title: d }, t))),
            h('div', { class: 'rxp-grid' },
              h('div', null, h('label', { class: 'rxp-lbl', for: 'rxp-cn' }, 'Nombre'), nom),
              h('div', null, h('label', { class: 'rxp-lbl' }, 'País'), h('select', { class: 'rxp-sel', onchange: set(e => { p.pais = e.target.value; dibuja(); }) },
                Object.entries(PAISES).map(([k, v]) => h('option', { value: k, selected: (p.pais || 'XX') === k }, v.n)))),
              h('div', null, h('label', { class: 'rxp-lbl' }, 'Saludo'), h('select', { class: 'rxp-sel', onchange: set(e => p.saludo = e.target.value) },
                Object.entries(SALUDOS).map(([k, v]) => h('option', { value: k, selected: p.saludo === k }, v))))),
            h('label', { class: 'rxp-lbl' }, 'Color del avatar'),
            h('div', { class: 'rxp-chips' }, COLORES.map(col => h('button', { class: 'rxp-chip', 'aria-label': 'Color ' + col, 'aria-pressed': String(p.color === col), style: 'padding:6px', onclick: set(() => { p.color = col; dibuja(); }) }, h('span', { class: 'rxp-dot', style: `--a:${col};--b:${col};width:22px;height:22px` })))),
            h('label', { class: 'rxp-lbl' }, 'Fondo'),
            h('div', { class: 'rxp-chips' }, lista().map(f => h('button', { class: 'rxp-chip', 'aria-pressed': String(p.prefs.fondo === f.id), onclick: set(() => { p.prefs.fondo = f.id; if (F) F.cambiar(f.id); dibuja(); }) },
              h('span', { class: 'rxp-dot', style: `--a:${(ACENTO[f.id] || ACENTO.agujero)[0]};--b:${(ACENTO[f.id] || ACENTO.agujero)[1]}` }), f.nombre))),
            h('div', { class: 'rxp-grid' },
              h('div', null, h('label', { class: 'rxp-lbl' }, 'Calidad del fondo'), h('select', { class: 'rxp-sel', onchange: set(e => { p.prefs.calidad = e.target.value; F && F.calidad(p.prefs.calidad); }) },
                [['auto', 'Automática'], ['baja', 'Baja'], ['media', 'Media'], ['alta', 'Alta'], ['ultra', 'Ultra (4K nativo)']].map(([v, t]) => h('option', { value: v, selected: p.prefs.calidad === v }, t)))),
              h('div', null, h('label', { class: 'rxp-lbl' }, 'Límite de FPS'), h('select', { class: 'rxp-sel', onchange: set(e => { p.prefs.fps = +e.target.value; F && F.fps(p.prefs.fps); }) },
                [30, 60, 120].map(v => h('option', { value: v, selected: p.prefs.fps === v }, v + ' FPS'))))),
            h('div', { class: 'rxp-fila', style: 'margin-top:20px;gap:26px' },
              h('label', { class: 'rxp-sw' }, h('input', { type: 'checkbox', checked: p.prefs.intro, onchange: set(e => p.prefs.intro = e.target.checked) }), 'Intro al abrir'),
              h('label', { class: 'rxp-sw' }, h('input', { type: 'checkbox', checked: p.prefs.voz.activa, onchange: set(e => p.prefs.voz.activa = e.target.checked) }), 'Saludo con voz'),
              h('label', { class: 'rxp-sw' }, h('input', { type: 'checkbox', checked: p.prefs.modismos, onchange: set(e => p.prefs.modismos = e.target.checked) }), 'Hablar como en mi país'),
              h('label', { class: 'rxp-sw' }, h('input', { type: 'checkbox', checked: p.prefs.avisos, onchange: set(e => p.prefs.avisos = e.target.checked) }), 'Avisos con voz'),
              h('label', { class: 'rxp-sw' }, h('input', { type: 'checkbox', checked: p.prefs.sonidos, onchange: set(e => { p.prefs.sonidos = e.target.checked; if (root.RexSonidos && p.id === activo?.id) RexSonidos.activo = p.prefs.sonidos; }) }), 'Sonidos de interfaz'),
              h('label', { class: 'rxp-sw' }, h('input', { type: 'checkbox', checked: p.prefs.fondoPorJuego, onchange: set(e => p.prefs.fondoPorJuego = e.target.checked) }), 'Fondo según el juego')),
            h('div', { class: 'rxp-grid' },
              h('div', null, h('label', { class: 'rxp-lbl' }, 'Motor de voz'), h('select', { class: 'rxp-sel', onchange: set(e => { p.prefs.voz.motor = e.target.value; dibuja(); }) },
                h('option', { value: 'kokoro', selected: p.prefs.voz.motor === 'kokoro' }, o.motorVoz ? 'Voz de REX: Alex (Kokoro)' : 'Voz de REX: Alex (cuando esté en REX)'),
                h('option', { value: 'windows', selected: p.prefs.voz.motor === 'windows' }, 'Voces de Windows'),
                h('option', { value: 'piper', selected: p.prefs.voz.motor === 'piper' }, o.motorVoz ? 'Piper (voz natural)' : 'Piper (cuando esté en REX)'),
                h('option', { value: 'azure', selected: p.prefs.voz.motor === 'azure' }, 'Acento de ' + (PAISES[p.pais] || PAISES.XX).n + ' (Azure, con internet)'))),
              p.prefs.voz.motor === 'piper'
              ? h('div', null, h('label', { class: 'rxp-lbl' }, 'Voz Piper'), h('select', { class: 'rxp-sel', onchange: set(e => p.prefs.voz.piper = e.target.value) },
                  PIPER.map(([v, t]) => h('option', { value: v, selected: p.prefs.voz.piper === v }, t))))
              : h('div', null, h('label', { class: 'rxp-lbl' }, 'Voz'), h('select', { class: 'rxp-sel', onchange: set(e => p.prefs.voz.nombre = e.target.value) },
                h('option', { value: '' }, voces.length ? 'Automática (la mejor en español)' : 'No hay voces en español instaladas'),
                voces.map(v => h('option', { value: v.name, selected: p.prefs.voz.nombre === v.name }, `${v.name} (${v.lang})`)))),
              h('div', null, h('label', { class: 'rxp-lbl' }, `Velocidad ${p.prefs.voz.velocidad.toFixed(1)}×`), h('input', { type: 'range', class: 'rxp-rng', min: .6, max: 1.6, step: .1, value: p.prefs.voz.velocidad, onchange: set(e => { p.prefs.voz.velocidad = +e.target.value; dibuja(); }) })),
              h('div', null, h('label', { class: 'rxp-lbl' }, `Tono ${p.prefs.voz.tono.toFixed(1)}`), h('input', { type: 'range', class: 'rxp-rng', min: .5, max: 1.5, step: .1, value: p.prefs.voz.tono, onchange: set(e => { p.prefs.voz.tono = +e.target.value; dibuja(); }) })),
              h('div', null, h('label', { class: 'rxp-lbl' }, `Volumen ${Math.round(p.prefs.voz.volumen * 100)} %`), h('input', { type: 'range', class: 'rxp-rng', min: 0, max: 1, step: .05, value: p.prefs.voz.volumen, onchange: set(e => { p.prefs.voz.volumen = +e.target.value; dibuja(); }) }))),
            h('div', { class: 'rxp-fila', style: 'margin-top:14px' }, h('button', { class: 'rxp-btn2', onclick: () => { const P = habla(p), f = P && azar(P.s); Voz.decir(f ? `${f[0]} ${p.nombre}. ${f[2] || f[1]}` : `${franja()}, ${p.nombre}.`, Object.assign(vozDe(p), { activa: true }), o.motorVoz); } }, 'Probar la voz')),
            h('div', { class: 'rxp-pie' },
              p.id !== activo?.id ? h('button', { class: 'rxp-btn', onclick: async () => { removeEventListener('keydown', esc); c.remove(); resolve(await entrar(p, false)); } }, 'Usar este perfil') : null,
              h('button', { class: 'rxp-btn2', onclick: () => { removeEventListener('keydown', esc); c.remove(); intro(p, false).then(() => resolve(activo)); } }, 'Ver mi intro'),
              h('button', { class: 'rxp-btn2', onclick: async () => { if (p.pin) { if (await pedirPin(p)) { p.pin = null; await guardar(); avisar('PIN quitado', { tipo: 'ok', voz: false }); } } else if (await ponerPin(p)) avisar('PIN guardado', { tipo: 'ok', voz: false, detalle: 'Se pedirá al entrar con ' + p.nombre }); dibuja(); } }, p.pin ? 'Quitar PIN' : 'Poner PIN'),
              h('button', { class: 'rxp-btn2', onclick: exportar }, 'Exportar copia'),
              h('button', { class: 'rxp-btn2', onclick: importar }, 'Importar copia'),
              confirmar
                ? h('button', { class: 'rxp-btn2 rxp-peligro', onclick: async () => { datos.perfiles = datos.perfiles.filter(x => x.id !== p.id); if (activo?.id === p.id) activo = datos.perfiles[0] || null; if (datos.ultimo === p.id) datos.ultimo = activo?.id || null; await guardar(); sel = datos.perfiles[0]?.id; confirmar = false; if (!datos.perfiles.length) { removeEventListener('keydown', esc); c.remove(); resolve(await flujo()); return; } dibuja(); } }, `Sí, borrar a ${p.nombre}`)
                : h('button', { class: 'rxp-btn2 rxp-peligro', onclick: () => { confirmar = true; dibuja(); } }, 'Borrar perfil')),
            h('div', { class: 'rxp-aviso' }, alm.tipo === 'tauri' ? 'Todo se guarda solo en este PC (perfiles.json en la carpeta de datos de REX).' : 'Todo se guarda solo en este equipo.'));
        }
        panel.replaceChildren(izq, der, h('button', { class: 'rxp-x', 'aria-label': 'Cerrar', onclick: salir }, '×'));
      }
      dibuja();
    });
  }

  function exportar() {
    const blob = new Blob([JSON.stringify(datos, null, 2)], { type: 'application/json' });
    const a = h('a', { href: URL.createObjectURL(blob), download: 'rex-perfiles-copia.json' }); document.body.append(a); a.click(); a.remove();
  }
  function importar() {
    const inp = h('input', { type: 'file', accept: '.json,application/json' });
    inp.addEventListener('change', async () => {
      try {
        const d = JSON.parse(await inp.files[0].text());
        if (!Array.isArray(d.perfiles)) throw 0;
        const ids = new Set(datos.perfiles.map(p => p.id));
        d.perfiles.forEach(p => { if (p && p.id && typeof p.nombre === 'string' && !ids.has(p.id)) datos.perfiles.push(completar(Object.assign({}, p, { nombre: String(p.nombre).slice(0, 24), pin: null }))); });
        await guardar(); document.querySelector('.rxp-centro') && document.querySelector('.rxp-item')?.click();
      } catch { console.warn('[RexPerfiles] archivo de copia no válido'); }
    });
    inp.click();
  }

  await flujo();
  return {
    get perfil() { return activo; },
    get perfiles() { return datos.perfiles.slice(); },
    abrirCentro,
    cambiarPerfil: () => flujo(true),
    verIntro: () => activo && intro(activo, false),
    decir: t => activo && Voz.decir(t, activo.prefs.voz, o.motorVoz),
    avisar,          // avisar('Traducción terminada', { tipo: 'ok', detalle: '1.240 textos' })
    registrar,       // registrar('textos', 1240) · registrar('cheat') · registrar('juego') · registrar('minutos', 35)
    get logros() { return listaLogros().map(([id, titulo, desc]) => ({ id, titulo, desc, cuando: activo?.logros[id] || null })); },
    guardar, revisarLogros: () => activo && revisarLogros(activo).then(guardar),
    async borrarTodo() { datos = vacio(); await guardar(); }
  };
}

/* lee el último perfil sin mostrar nada (para la pantalla de carga) */
async function ultimoPerfil() {
  const d = await (await crearAlmacen()).leer();
  if (!d || !Array.isArray(d.perfiles) || !d.perfiles.length) return null;
  const p = d.perfiles.find(x => x.id === d.ultimo) || d.perfiles[0];
  return { nombre: p.nombre, fondo: p.prefs && p.prefs.fondo, calidad: p.prefs && p.prefs.calidad, color: p.color };
}
const api = { iniciar, ultimoPerfil, ACENTO, Voz, PAISES, version: '1.3.0' };
if (typeof module === 'object' && module.exports) module.exports = api;
root.RexPerfiles = api;
})(typeof window !== 'undefined' ? window : this);
