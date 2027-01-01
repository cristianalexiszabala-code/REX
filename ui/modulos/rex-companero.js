// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// La mascota como compañera: menú con clic derecho, consejos sobre tus juegos con un botón
// para hacerlo, y amistad (niveles y gorros) que sale de lo que ya cuenta tu perfil.
// integracion.js llama a RexCompanero.iniciar({ mochi, stats, ajustar }) cuando existe la mascota.
(function (root) {
  "use strict";
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const juegos = () => (typeof JUEGOS !== "undefined" ? JUEGOS : []); // eslint-disable-line no-undef
  let o = null, m = null, gorroEl = null;

  const st = document.createElement("style"); st.textContent = `
.rcm{position:fixed;z-index:88;width:264px;max-height:calc(100vh - 16px);overflow:auto;padding:8px;border-radius:var(--radius,16px);background:var(--panel-solid,#231735);border:1px solid var(--line,rgba(255,255,255,.14));box-shadow:0 18px 50px rgba(0,0,0,.45);animation:rcmE var(--rx-t1,.15s) ease-out}
.rcm button{font:inherit;color:inherit;border:0;background:none;cursor:pointer}
.rcm>button{display:block;width:100%;text-align:left;padding:9px 10px;border-radius:10px;font-size:14px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.rcm>button:is(:hover,:focus-visible),.rcm-f button:is(:hover,:focus-visible){background:color-mix(in srgb,var(--accent,#9b6dff) 22%,transparent);outline:none}
.rcm hr{border:0;border-top:1px solid var(--line,rgba(255,255,255,.12));margin:6px 4px}
.rcm h4{margin:8px 10px 4px;font-size:12px;font-weight:600;color:var(--muted,#a99cc4)}
.rcm-f{display:flex;flex-wrap:wrap;gap:6px;padding:2px 8px 6px}
.rcm-f button{padding:5px 10px;border-radius:99px;font-size:12.5px;border:1px solid var(--line,rgba(255,255,255,.16))}
.rcm-f button[aria-checked=true]{background:var(--accent,#9b6dff);color:var(--on-accent,#fff);border-color:transparent}
.rcm-f button:disabled{opacity:.45;cursor:default;background:none}
.rcm-a{padding:8px 10px}.rcm-a b{display:block;font-size:14px}.rcm-a small{color:var(--muted,#a99cc4)}
.rcm-a i{display:block;height:6px;margin:6px 0 4px;border-radius:9px;background:rgba(127,127,127,.25);overflow:hidden}
.rcm-a i::after{content:"";display:block;height:100%;width:var(--p,0%);border-radius:9px;background:var(--accent,#9b6dff)}
.rexm-burbuja .rcm-b{display:block;margin:7px auto 0;padding:4px 12px;border-radius:99px;border:0;font:inherit;cursor:pointer;pointer-events:auto;background:var(--accent,#9b6dff);color:var(--on-accent,#fff)}
.rcm-g{position:absolute;pointer-events:none;image-rendering:pixelated;transform:translateX(-50%)}
@keyframes rcmE{from{opacity:0;transform:scale(.95)}}@media (prefers-reduced-motion:reduce){.rcm{animation:none}}`;
  document.head.append(st);

  /* ---------- amistad ---------- */
  // Sale de los totales del perfil: no hay que guardar nada aparte y nunca baja.
  const NIVELES = [0, 30, 90, 200, 400, 700, 1100, 1700];
  const puntos = () => { const s = o?.stats?.() || {}; return Math.round((s.minutos || 0) / 10 + (s.juegos || 0) * 3 + (s.traducciones || 0) * 20 + (s.cheats || 0) * 2); };
  const nivel = p => NIVELES.filter(x => p >= x).length;
  // Gorros en pixeles: cada letra es un color, «.» es transparente. [nombre, nivel, filas, colores]
  // Sin nivel = se gana en las cajas o venciendo al jefe de la semana (rex-premios.js, objeto «g.nombre»).
  const GORROS = {
    papa: ["Papá Noel", 0, [".....rrrww.", "...rrrrrrww", "..rrrrrr...", "..rrrrrrr..", ".rrrrrrrr..", "wwwwwwwwww.", "wwwwwwwwww."], { r: "#e02f36", w: "#ffffff" }], // siempre libre
    fiesta: ["Fiesta", 2, ["....y....", "....y....", "...ppp...", "...pcp...", "..ppppp..", "..cppcp..", ".ppppppp.", ".wwwwwww."], { y: "#ffd23d", p: "#ff4fa0", c: "#28d3ff", w: "#ffffff" }],
    flor: ["Flor", 3, ["..p.p..", ".ppppp.", "..pyp..", ".ppppp.", "..pgp..", "...g..."], { p: "#ff8ac4", y: "#ffd23d", g: "#3ddc97" }],
    gorra: ["Gorra", 4, ["...rrrrr...", "..rrwwrrr..", ".rrrwwrrrr.", ".rrrrrrrrr.", ".ddddddddddd"], { r: "#ff3b30", w: "#ffffff", d: "#b3241c" }],
    mago: ["Mago", 5, ["......v...", ".....vv...", "....vvv...", "....vyv...", "...vvvvv..", "...vvvyv..", "..vyvvvvv.", "ddddddddddd"], { v: "#6a4dff", y: "#ffd23d", d: "#3f2bb0" }],
    corona: ["Corona", 7, ["y...y...y", "yy.yyy.yy", "yyyyyyyyy", "yryybyyry", "ooooooooo"], { y: "#ffd23d", o: "#e09b1c", r: "#ff3b30", b: "#28d3ff" }],
    chef: ["Chef", 0, ["..www.www..", ".wwwwwwwww.", ".wwwwwwwww.", "..wwwwwww..", "..wgwgwgw..", "..wgwgwgw..", "..ggggggg.."], { w: "#ffffff", g: "#d3d8e6" }],
    vaquero: ["Vaquero", 0, ["....c.c....", "...ccccc...", "...ccccc...", "...rrrrr...", "c..ccccc..c", "ccccccccccc", ".ddddddddd."], { c: "#a5642f", r: "#ffcf5a", d: "#7a4426" }],
    conejo: ["Orejas de conejo", 0, [".ww...ww.", "wwww.wwww", "wpw...wpw", "wpw...wpw", "wpw...wpw", "wpw...wpw", ".ww...ww.", "..wwwww.."], { w: "#fdf7ff", p: "#ff9ecb" }],
    vikingo: ["Vikingo", 0, ["w.........w", "ww.......ww", "ww..ggg..ww", ".wwgggggww.", "...ggggg...", "..ggggggg..", "..yyyyyyy.."], { w: "#fff3d6", g: "#9aa2b5", y: "#ffcf5a" }],
    pirata: ["Pirata", 0, ["....kkk....", "..kkkkkkk..", ".kkkwkwkkk.", "kkkkkwkkkkk", "kkkkwwwkkkk", "yyyyyyyyyyy"], { k: "#2b2636", w: "#ffffff", y: "#ffcf5a" }],
    aureola: ["Aureola", 0, ["..yyyyy..", ".y.....y.", "..yyyyy..", ".........", "........."], { y: "#ffe27a" }],
    limo: ["Baba real", 0, ["..y.y.y..", "..yyyyy..", ".ggggggg.", "gghgggggg", "ggggggggg", "g.gg.gg.g", "g..g..g.."], { y: "#ffd23d", g: "#59d07a", h: "#c9ffd6" }],
    bug: ["Antenas", 0, ["p.......p", ".k.....k.", ".k.....k.", "..k...k..", "..vvvvv..", ".vvyvyvv."], { p: "#ff5c8a", k: "#4a3080", v: "#8a5cf0", y: "#ffd23d" }],
    lag: ["Caracola", 0, ["...ooo...", "..obbbo..", ".oboooo..", ".obobboo.", ".obooobo.", "..obbbo..", ".ccccccc."], { o: "#ff7a4d", b: "#a8361c", c: "#f0c27a" }],
    mimico: ["Tapa de cofre", 0, ["..bbbbbbb..", ".bybbbbbyb.", "bbybwbwbybb", "bbybbbbbybb", "yyyyyyyyyyy", "w.w.w.w.w.w"], { b: "#bd7a3d", y: "#ffcf5a", w: "#ffffff" }],
    calabaza: ["Calabaza", 0, ["....gg...", "....g....", "..ooooo..", ".ooyoyoo.", "ooooooooo", "ooyyyyyoo", ".ooooooo."], { g: "#4f9447", o: "#ff8a2e", y: "#fff0a0" }],
    ojo: ["Tercer ojo", 0, ["...vvv...", ".vvvvvvv.", "vvwwwwwvv", "vwwrkrwwv", "vvwwwwwvv", ".vvvvvvv."], { v: "#a05cb5", w: "#fbf4ff", r: "#ff5c3d", k: "#241a33" }],
  };
  GORROS.casco = ["Casco espacial", 0, [], {}]; // regalo de lanzamiento: no va en pixeles, lo dibuja dibujoCasco()
  Object.assign(GORROS, root.RexFiestas?.GORROS); // los de las fiestas (se regalan)
  // «mio» es el gorro que dibuja el usuario en la casita.
  const gorro = k => { const e = root.RexPremios?.estado(); return k === "mio" ? (e?.miGorro ? ["Tu gorro", 0, e.miGorro.filas, e.miGorro.col] : null) : GORROS[k]; };
  const libre = k => { const g = gorro(k); return !!g && (k === "mio" || k === "papa" || (g[1] ? nivel(puntos()) >= g[1] : !!root.RexPremios?.tiene("g." + k))); };
  const CLAVE = "rex.gorro";
  // Cada perfil guarda el suyo (perfil.premios.gorro); localStorage solo queda para cuando no hay perfil.
  const puesto = () => { const e = root.RexPremios?.estado(); if (e) return e.gorro; try { return localStorage.getItem(CLAVE) || ""; } catch (x) { return ""; } };
  // En una fiesta, quitarse el gorro a mano se recuerda («ninguno-<fiesta>»): si no, volvería el de la fiesta.
  function ponerGorro(k) { const f = root.RexFiestas?.activa(); if (!k && f) k = "ninguno-" + f.id; const e = root.RexPremios?.estado(); if (e) { e.gorro = k; root.RexPremios.cambio(); } else try { localStorage.setItem(CLAVE, k); } catch (x) {} pintarGorro(); }
  const gorroActual = () => {
    const k = puesto(), f = root.RexFiestas?.activa();
    // Sin gorro elegido, la mascota lleva el de la fiesta aunque no lo tenga. El «ninguno» de antes era de Navidad.
    if (f && (!k || k.startsWith("ninguno"))) return k === "ninguno-" + f.id || (k === "ninguno" && f.id === "navidad") ? "" : f.gorro;
    return k && libre(k) ? k : "";
  };
  // El casco envuelve la cabeza. Todo gorro se mide en pixeles de gorro (gw x gh) y «baja» es lo que cuelga por debajo de la coronilla.
  function dibujoCasco() {
    const HD = root.REX_MASCOTAS_HD, B = HD?.pinceles; if (!B) return null;
    const W = 40, H = 42, x = 20, y = 24, r = 15.5, pixel = (root.RexAjustes?.v?.["masc.estilo"] || "hd") !== "hd"; // en unidades de mascota; 1,33 = un pixel de gorro
    const pintar = g => B.lienzo(g, {}, () => {
      const { c, pinta, el, trazo, lunar } = B, aro = (q, col, w, a = 0, b = 7) => { c.strokeStyle = col; c.lineWidth = w; c.beginPath(); c.arc(x, y, q, a, b); c.stroke(); };
      for (const l of [-1, 1]) pinta(el(x + l * (r + .2), y + 1, 2.3, 3.6), "#ff7a3d", { s: .8 });
      c.fillStyle = "rgba(120,205,255,.17)"; c.beginPath(); c.arc(x, y, r, 0, 7); c.fill(); aro(r, "#241a33", 3.1); aro(r, "#f4f1ff", 1.8);
      c.save(); c.lineCap = "round"; aro(r - 3, "rgba(255,255,255,.85)", 1.5, 3.5, 4.25); aro(r - 3, "rgba(255,255,255,.85)", 1.5, 4.45, 4.55); c.restore();
      trazo([[x + r * .62, y - r * .78], [x + r * .8, y - r - 4]], "#241a33", 1.4); lunar(x + r * .8, y - r - 4.6, 1.9, "#241a33"); lunar(x + r * .8, y - r - 4.6, 1.3, "#ffd166"); });
    let c; if (pixel) c = HD.pixelar(W, H, 1.33, pintar); else { c = document.createElement("canvas"); c.width = W * 6; c.height = H * 6; const g = c.getContext("2d"); g.scale(6, 6); pintar(g); c.suave = true; }
    return Object.assign(c, { gw: W / 1.33, gh: H / 1.33, baja: (H - y + 11) / 1.33 });
  }
  function dibujoGorro(k) {
    if (k === "casco") return dibujoCasco();
    const g = gorro(k); if (!g) return null; const filas = g[2], c = document.createElement("canvas"); c.width = Math.max(...filas.map(f => f.length)); c.height = filas.length;
    const x2 = c.getContext("2d"); filas.forEach((f, y) => [...f].forEach((l, x) => { if (g[3][l]) { x2.fillStyle = g[3][l]; x2.fillRect(x, y, 1, 1); } })); return c;
  }

  function pintarGorro() {
    gorroEl?.remove(); gorroEl = null;
    if (!m || !(gorroEl = dibujoGorro(gorroActual()))) return;
    gorroEl.className = "rcm-g"; if (gorroEl.suave) gorroEl.style.imageRendering = "auto";
    m.cuerpoEl.append(gorroEl); medidas.clear(); colocarGorro();
  }
  // La cabeza está donde el dibujo es más alto: se mide una vez por pose y por tamaño.
  const medidas = new Map();
  function cabeza() {
    const hd = m.corona?.(); if (hd !== undefined) return hd; // las HD ya saben dónde tienen la cabeza
    const k = m._ultClave + "|" + m.personaje + "|" + m.canvas.width;
    if (medidas.has(k)) return medidas.get(k);
    const p = m.p, W = Math.round(m.canvas.width / p), H = Math.round(m.canvas.height / p), t = document.createElement("canvas");
    t.width = W; t.height = H; const c = t.getContext("2d", { willReadFrequently: true });
    c.imageSmoothingEnabled = false; c.drawImage(m.canvas, 0, 0, W, H);
    const d = c.getImageData(0, 0, W, H).data, col = []; let y0 = -1, a = W, b = 0;
    for (let y = 0; y < H && (y0 < 0 || y < y0 + 5); y++) for (let x = 0; x < W; x++) if (d[(y * W + x) * 4 + 3] > 128) { if (y0 < 0) y0 = y; col[x] = 1; }
    // Una cola levantada puede estar tan alta como las orejas: vale el grupo más ancho (entre oreja y oreja hay menos de 10).
    for (let x = 0, i = -1, u = -1; x <= W + 10; x++) { if (col[x]) { if (i < 0) i = x; u = x; } else if (i >= 0 && x - u > 9) { if (b < a || u - i > b - a) { a = i; b = u; } i = -1; } }
    const r = y0 < 0 ? null : { x: (a + b + 1) / 2 / W, y: y0 / H };
    if (medidas.size > 200) medidas.clear();
    if (m._ultClave) medidas.set(k, r);
    return r;
  }
  function colocarGorro() {
    if (!gorroEl) return;
    if (gorroEl.gw && !!gorroEl.suave !== ((root.RexAjustes?.v?.["masc.estilo"] || "hd") === "hd")) return pintarGorro(); // cambió entre 2D y pixel art
    const r = cabeza(), u = m.u; gorroEl.hidden = !r; if (!r) return;
    const x = m.dir < 0 ? 1 - r.x : r.x;
    const k = gorroEl.gw && r.ang == null ? .72 : 1, gw = (gorroEl.gw || gorroEl.width) * k, gh = (gorroEl.gh || gorroEl.height) * k, baja = (gorroEl.baja || 2) * k + (r.ang == null ? 2 : 0); // las de pixel clásico tienen la cabeza más chica
    Object.assign(gorroEl.style, { width: gw * u + "px", height: gh * u + "px", left: x * m.cw + "px", top: r.y * m.ch - (gh - baja) * u + "px", transformOrigin: `0 calc(100% - ${(gorroEl.baja || 2) * u}px)`, rotate: (r.ang || 0) * (m.dir < 0 ? -1 : 1) + "rad" });
  }

  /* ---------- consejos sobre lo tuyo ---------- */
  let turno = 0;
  function consejo() {
    const l = root.RexParaTi?.ideas?.() || [];
    if (!l.length) return false;
    const x = l[turno++ % l.length];
    hablar(`${x.j.nombre}: ${x.texto.charAt(0).toLowerCase() + x.texto.slice(1)}`, x.boton, x.hacer);
    return true;
  }
  function hablar(texto, boton, hacer) {
    m._original.darConsejo(texto);
    const b = document.createElement("button"); b.className = "rcm-b"; b.textContent = boton;
    b.onclick = e => { e.stopPropagation(); m.burbuja.classList.remove("rexm-ver"); hacer(); };
    m.burbuja.append(b); m._posBurbuja();
    clearTimeout(m._tb); m._tb = setTimeout(() => m.burbuja.classList.remove("rexm-ver"), 10000); // da tiempo de pulsarlo
  }

  /* ---------- menú con clic derecho ---------- */
  let menu = null, antes = null;
  function cerrar() { if (!menu) return; menu.remove(); menu = null; removeEventListener("pointerdown", fuera, true); removeEventListener("keydown", tecla, true); antes?.focus?.(); }
  const fuera = e => { if (!menu.contains(e.target)) cerrar(); };
  function tecla(e) {
    if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); return cerrar(); }
    if (e.key !== "ArrowDown" && e.key !== "ArrowUp") return;
    e.preventDefault(); const l = [...menu.querySelectorAll("button:not(:disabled)")], i = l.indexOf(document.activeElement);
    l[(i + (e.key === "ArrowDown" ? 1 : l.length - 1)) % l.length].focus();
  }
  const ESTILOS = [["hd", "2D"], ["pixelhd", "Pixel art"], ["pixel", "Pixel clásico"]];
  function abrir(x, y) {
    cerrar(); antes = document.activeElement;
    const u = juegos().filter(j => j.ultima_vez).sort((a, b) => b.ultima_vez - a.ultima_vez)[0];
    const p = puntos(), n = nivel(p), a = NIVELES[n - 1], s = NIVELES[n], g = gorroActual();
    const pers = root.RexAjustes?.catalogo.find(c => c.k === "masc.personaje")?.ops || [];
    const dormida = m.estado === "dormir";
    menu = document.createElement("div"); menu.className = "rcm"; menu.setAttribute("role", "menu"); menu.setAttribute("aria-label", "Menú de la mascota");
    menu.innerHTML = `<div class="rcm-a" style="--p:${s ? Math.round((p - a) / (s - a) * 100) : 100}%"><b>Amistad: nivel ${n}</b><i></i><small>${s ? "Sube cuando juegas o traduces." : "Nivel máximo. ¡Gracias!"}</small></div><hr>
      ${u ? `<button role="menuitem" data-a="jugar">▶ Jugar <span data-no-traducir>${esc(u.nombre)}</span></button>` : ""}
      <button role="menuitem" data-a="traducir">Traducir un juego</button>
      <button role="menuitem" data-a="casita">Ir a su casita</button>
      <button role="menuitem" data-a="consejo">Dame un consejo</button>
      ${n >= 3 ? `<button role="menuitem" data-a="truco">Haz un truco</button>` : ""}
      <button role="menuitem" data-a="dormir">${dormida ? "Despierta" : "Duerme un rato"}</button><hr>
      <h4>Personaje</h4><div class="rcm-f">${pers.map(([v, t]) => `<button role="menuitemradio" aria-checked="${v === m.personaje}" data-p="${esc(v)}" data-no-traducir>${esc(t)}</button>`).join("")}</div>
      <h4>Dibujo</h4><div class="rcm-f">${ESTILOS.map(([v, t]) => `<button role="menuitemradio" aria-checked="${v === (root.RexAjustes?.v?.["masc.estilo"] || "hd")}" data-e="${v}">${t}</button>`).join("")}</div>
      <h4>Gorro</h4><div class="rcm-f"><button role="menuitemradio" aria-checked="${!g}" data-g="">Ninguno</button>${[...Object.keys(GORROS), "mio"].map(k => [k, gorro(k)]).map(([k, x]) => libre(k) ? `<button role="menuitemradio" aria-checked="${g === k}" data-g="${k}">${x[0]}</button>` : x?.[1] ? `<button disabled>🔒 Nivel ${x[1]}</button>` : "").join("")}</div><hr>
      <button role="menuitem" data-a="esconder">Esconder la mascota</button>`;
    document.body.append(menu);
    const r = menu.getBoundingClientRect();
    menu.style.left = Math.max(8, Math.min(x, innerWidth - r.width - 8)) + "px"; menu.style.top = Math.max(8, Math.min(y - r.height, innerHeight - r.height - 8)) + "px";
    menu.querySelector("button:not(:disabled)")?.focus({ preventScroll: true });
    menu.onclick = e => {
      const b = e.target.closest("button"); if (!b) return;
      const d = b.dataset; cerrar();
      if ("g" in d) ponerGorro(d.g);
      else if (d.a === "casita") root.ir("casita");
      else if (d.e) o.ajustar({ "masc.estilo": d.e });
      else if (d.p) o.ajustar({ "masc.personaje": d.p });
      else if (d.a === "jugar") root.jugar(u.id);
      else if (d.a === "traducir") root.ir("traducir");
      else if (d.a === "consejo") consejo() || m._original.darConsejo();
      else if (d.a === "truco") m.animar ? m.animar("bailar", 4) : m.reaccionar("bien", "¡Tarán!");
      else if (d.a === "dormir") dormida ? m.despertar() : m.dormir();
      else if (d.a === "esconder") { o.ajustar({ "masc.activa": false }); root.aviso("La escondí. Vuelve desde Ajustes, en Mascota."); }
    };
    addEventListener("pointerdown", fuera, true); addEventListener("keydown", tecla, true);
  }

  // Tras sumar algo al perfil: ¿subió de nivel?
  let ultimo = 0;
  function revisarNivel() {
    const n = nivel(puntos()), antesN = ultimo; ultimo = n;
    if (!antesN || n <= antesN || !m?.visible) return;
    const g = Object.entries(GORROS).find(([, x]) => x[1] > antesN && x[1] <= n);
    setTimeout(() => {
      root.RexVivos?.confeti();
      if (g) hablar(`¡Amistad nivel ${n}! Gané un gorro: ${g[1][0]}.`, "Ponérselo", () => ponerGorro(g[0]));
      else m._original.darConsejo(`¡Amistad nivel ${n}! Me gusta jugar contigo.`);
    }, 4500); // después de la reacción normal
  }

  function iniciar(op) {
    if (o || !op.mochi) return;
    o = op; m = op.mochi;
    m._original = { darConsejo: m.darConsejo.bind(m) };
    // Dos de cada tres consejos sueltos hablan de tus juegos; el resto son los de siempre.
    m.darConsejo = t => { if (t || Math.random() > .67 || !consejo()) m._original.darConsejo(t); };
    const render = m._render.bind(m); m._render = f => { render(f); colocarGorro(); };
    m.toque.addEventListener("contextmenu", e => { e.preventDefault(); e.stopPropagation(); abrir(e.clientX, e.clientY); });
    m.addEventListener("caricia", () => root.RexPremios?.evento("caricia", 1));
    perfil();
  }
  // Al entrar o cambiar de perfil: su nivel y su gorro, sin celebrar nada.
  function perfil() { if (!o) return; ultimo = o.stats?.() ? nivel(puntos()) : 0; pintarGorro(); }
  root.RexCompanero = { iniciar, perfil, abrir, consejo, revisarNivel, nivel: () => nivel(puntos()), GORROS, gorro, libre, gorroActual, ponerGorro, dibujoGorro, pintarGorro };
})(window);
