// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Pantalla «Casita»: la calle con la casa de cada mascota, el cuarto que se decora arrastrando, cajas con ruleta,
// misiones, álbum, logros y pintura. Las reglas están en rex-premios.js y los dibujos en rex-casita-dibujos.js.
(function (root) {
  "use strict";
  const P = root.RexPremios, pag = document.getElementById("pag-casita"), caja = document.getElementById("casita"); if (!P || !caja) return;
  const $ = (s, r = caja) => r.querySelector(s), $$ = (s, r = caja) => [...r.querySelectorAll(s)];
  const esc = s => String(s ?? "").replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]);
  const tr = s => (root.RexIdioma?.t ? root.RexIdioma.t(s) : s), num = n => Math.floor(n).toLocaleString(root.RexIdioma?.actual || "es");
  const quieto = () => document.documentElement.dataset.rxMov === "no"; // lo elegido en REX; lo de Windows no apaga la casita
  const dpr = () => Math.min(2, root.devicePixelRatio || 1);
  const TODAS = "gato chica chibi chad panico sandio dogo popo banano capi moai pato tibu huesos alza dino rana pingu fantasma ajolote pulpo robot dragon kitsu".split(" ");
  const PROPIOS = { cama: "Su cama", juguete: "Su juguete", retrato: "Su retrato", tesoro: "Su tesoro" };
  let D = null, HD = null, ver = "casa", casa = null, parar = null; // casa = mascota cuya casa se mira

  /* ---------- carga: los dibujos solo se leen al entrar la primera vez ---------- */
  const guion = src => new Promise((ok, mal) => { const s = document.createElement("script"); s.src = src; s.onload = ok; s.onerror = mal; document.head.append(s); });
  let cargando = null;
  const cargar = () => (cargando = cargando || (async () => {
    if (!root.REX_MASCOTAS_HD) await guion("modulos/rex-mascota-hd.js");
    if (!root.REX_MASCOTAS_HD.FICHAS.rana) await guion("modulos/rex-mascota-premio.js");
    if (!root.RexMascota) await guion("modulos/rex-mascota.js");
    if (!root.RexCasitaDibujos) await guion("modulos/rex-casita-dibujos.js");
    D = root.RexCasitaDibujos; HD = root.REX_MASCOTAS_HD;
  })().catch(e => { cargando = null; throw e; }));

  /* ---------- piezas ---------- */
  const nombre = k => HD.FICHAS[k]?.nombre || root.RexMascota.HD[k]?.nombre || k, paleta = k => root.RexMascota.paleta(k).pal;
  // <i data-dib="…"> se cambia por su dibujo con vestir(): así el HTML queda limpio.
  const dib = (que, w, h = w, clase = "") => `<i class="cas-dib ${clase}" data-dib="${esc(que)}" style="width:${w}px;height:${h}px"></i>`;
  const encajar = (c, w, h) => { const k = Math.min(w / c.width, h / c.height); c.style.width = c.width * k + "px"; c.style.height = c.height * k + "px"; return c; };
  function dibujar(que, w, h) {
    const [t, a, b] = que.split("|"), e = Math.max(w, h) * dpr(), o = P.OBJETOS[a];
    if (t === "obj") {
      if (a.startsWith("m.")) return mascota(a.slice(2), "quieto", .1, e / 50);
      if (a.startsWith("g.")) { const g = root.RexCompanero.dibujoGorro(a.slice(2)); if (!g.suave) g.style.imageRendering = "pixelated"; return g; }
      if (/^[ps]\./.test(a)) return D.muestra(a, e / 48);
      const x = D.objeto(a, {}), k = e / (Math.max(x.w, x.h) + 12); return D.dibujo(a, o ? o.tipo : "piso", k, a.endsWith(".retrato") ? paleta(a.split(".")[0]) : null).c;
    }
    if (t === "masc") return mascota(a, b || "quieto", .1, e / 50);
    if (t === "casa") return D.lienzo(72, 76, e / 76, g => { g.translate(36, 72); D.fachada(a, { oro: P.nivelCarino(a) >= 5 }); });
    if (t === "caja" && b) return D.lienzo(96, 84, e / 96, g => { g.translate(48, 80); D.cajaPremio(a, +b); }); // abierta: la tapa necesita aire
    if (t === "caja") return D.lienzo(56, 52, e / 56, g => { g.translate(28, 48); D.cajaPremio(a); });
    if (t === "jefe") { const c = D.jefe(a, .25, 1.5); c.style.imageRendering = "pixelated"; return c; }
    if (t === "huevo") return D.lienzo(46, 50, e / 50, g => { g.translate(23, 45); D.huevo(+a); });
    if (t === "gorro") { const g = root.RexCompanero.dibujoGorro(a); if (g && !g.suave) g.style.imageRendering = "pixelated"; return g; }
  }
  function vestir(r = caja) { $$("[data-dib]", r).forEach(i => { try { const w = parseFloat(i.style.width), h = parseFloat(i.style.height), c = dibujar(i.dataset.dib, w, h); if (c) i.replaceChildren(encajar(c, w, h)); } catch (e) { console.warn("casita", i.dataset.dib, e); } i.removeAttribute("data-dib"); }); }
  const pixel = () => (root.RexAjustes?.v?.["masc.estilo"] || "hd") !== "hd";
  const cuadros = new Map(); // pixel art: cada cuadro se calcula una vez
  function enPixel(F, k, pose, t, pal) {
    const n = F.poses[pose].n, f = Math.floor((t % 1 + 1) % 1 * n), id = [k, pose, f, JSON.stringify(pal)].join("|");
    if (!cuadros.has(id)) { if (cuadros.size > 160) cuadros.clear(); cuadros.set(id, HD.pixelar(F.W, F.H, 1.5, g => HD.dibujar(g, F, pose, f / n, pal))); }
    return cuadros.get(id);
  }
  function mascota(k, pose, t, e, c = document.createElement("canvas"), gorro = false) {
    const px = pixel(); if (px) e = 1.5; c.style.imageRendering = px ? "pixelated" : "";
    const F = HD.FICHAS[k], W = Math.ceil(F.W * e), H = Math.ceil(F.H * e); if (c.width !== W || c.height !== H) { c.width = W; c.height = H; }
    const g = c.getContext("2d"); g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, W, H); g.scale(e, e);
    const ps = F.poses[pose] ? pose : "quieto", pal = c._pal || paleta(k); let tope;
    if (px) { const q = enPixel(F, k, ps, t, pal); g.imageSmoothingEnabled = false; g.drawImage(q, 0, 0, q.width / e, q.height / e); tope = q.dato; } else tope = HD.dibujar(g, F, ps, t, pal);
    if (gorro && tope) { const z = root.RexCompanero.dibujoGorro(gorro); if (z) { g.save(); g.translate(tope.x, tope.y); g.rotate(tope.ang || 0); const zw = z.gw || z.width, zh = z.gh || z.height; g.imageSmoothingEnabled = !!z.suave; g.scale(1.33, 1.33); g.drawImage(z, -zw / 2, (z.baja || 2) - zh, zw, zh); g.restore(); } }
    return c;
  }
  const HUELLA = `<svg class="cas-h" viewBox="0 0 24 24" aria-hidden="true"><ellipse cx="12" cy="16" rx="5.4" ry="4.6"/><ellipse cx="4.8" cy="11" rx="2" ry="2.6"/><ellipse cx="9.2" cy="6.6" rx="2.1" ry="2.8"/><ellipse cx="14.8" cy="6.6" rx="2.1" ry="2.8"/><ellipse cx="19.2" cy="11" rx="2" ry="2.6"/></svg>`;
  const barra = (n, de, txt) => `<div class="cas-b" role="progressbar" aria-valuenow="${Math.round(n / de * 100)}" aria-valuemin="0" aria-valuemax="100"><i style="width:${Math.min(100, n / de * 100)}%"></i></div>${txt ? `<small>${txt}</small>` : ""}`;
  const premio = x => [x.huellas && `${x.huellas} ${HUELLA}`, x.caja && dib("caja|" + x.caja, 24) + esc(tr(P.CAJAS[x.caja].nombre))].filter(Boolean).join(" ");
  const totalCajas = e => e.cajas.comun + e.cajas.rara + e.cajas.epica;

  /* ---------- armazón ---------- */
  const VISTAS = { casa: "Casa", cajas: "Cajas", misiones: "Misiones", album: "Álbum", logros: "Logros", pintar: "Pintar" };
  function cabecera() {
    const e = P.estado(), r = P.racha(), t = P.titulo(), av = { cajas: totalCajas(e), logros: P.porCobrar().length, misiones: e.huevo.min >= P.HUEVO ? 1 : 0 };
    $(".cas-top").innerHTML = `<div class="cas-quien"><b data-no-traducir>${esc(P.perfil().nombre)}</b>${t ? `<span>${esc(t)}</span>` : ""}</div>
      <span class="cas-pil" title="${esc(tr("Huellas: se ganan jugando y usando REX"))}">${HUELLA}<b>${num(e.h)}</b> ${esc(tr("huellas"))}</span>
      <span class="cas-pil" title="${esc(tr("Días seguidos jugando o traduciendo"))}">🔥 <b>${r.n}</b> ${esc(tr(r.n === 1 ? "día" : "días"))}</span>`;
    const px = pixel(); $(".cas-top").insertAdjacentHTML("beforeend", `<span class="cas-estilo" role="group" aria-label="${esc(tr("Estilo del dibujo"))}">${[["hd", "2D"], ["pixelhd", "Pixel art"]].map(([v, n]) => `<button data-e="${v}" aria-pressed="${px === (v !== "hd")}">${n}</button>`).join("")}</span>`);
    $(".cas-tabs").innerHTML = Object.entries(VISTAS).map(([k, n]) => `<button role="tab" aria-selected="${k === ver}" data-v="${k}">${esc(tr(n))}${av[k] ? `<em>${av[k]}</em>` : ""}</button>`).join("");
  }
  function contador() { const e = P.estado(), c = document.getElementById("casCont"); if (!e || !c) return; const n = totalCajas(e) + P.porCobrar().length + (e.huevo.min >= P.HUEVO ? 1 : 0); c.hidden = !n; c.textContent = n; }
  function pintar() {
    parar?.(); parar = null; D.pixel = pixel(); cabecera(); const c = $(".cas-cuerpo"); c.className = "cas-cuerpo v-" + ver;
    ({ casa: vCasa, cajas: vCajas, misiones: vMisiones, album: vAlbum, logros: vLogros, pintar: vPintar })[ver](c); vestir();
  }
  const ir = v => { ver = v; pintar(); };

  async function entrar() {
    if (!P.estado()) { caja.innerHTML = `<div class="tarjeta"><p class="ayuda">${esc(tr("Entra con tu perfil para ver la casita."))}</p></div>`; return; }
    if (!$(".cas-cuerpo")) {
      caja.innerHTML = `<div class="cas-top"></div><div class="cj-pest cas-tabs" role="tablist"></div><div class="cas-cuerpo"><div class="tarjeta"><div class="esqueleto" style="width:60%"></div><div class="esqueleto"></div></div></div>`;
      $(".cas-top").onclick = e => { const b = e.target.closest("[data-e]"); if (b && b.getAttribute("aria-pressed") !== "true") root.RexAjustar({ "masc.estilo": b.dataset.e }); };
      $(".cas-tabs").onclick = e => { const b = e.target.closest("[data-v]"); if (b) ir(b.dataset.v); };
    }
    try { await cargar(); } catch (e) { $(".cas-cuerpo").innerHTML = `<div class="tarjeta"><p class="ayuda">${esc(tr("No pude cargar los dibujos de la casita. Sal y vuelve a entrar."))}</p></div>`; return; }
    if (!casa || !P.tieneMascota(casa)) casa = P.personaje(); P.cromos();
    if (pag.classList.contains("visible")) pintar();
  }
  // Al entrar se monta; al salir se detiene todo lo que se mueve. La mascota flotante descansa mientras tanto: está en su casa.
  let dentro = false;
  new MutationObserver(() => {
    const si = pag.classList.contains("visible"); if (si === dentro) return; dentro = si;
    document.body.classList.toggle("en-casita", si); if (si) entrar(); else { parar?.(); parar = null; }
  }).observe(pag, { attributes: true, attributeFilter: ["class"] });
  let espera = 0; P.alCambiar(() => { contador(); inicio(); if (dentro && D && $(".cas-top b") && !espera) espera = requestAnimationFrame(() => { espera = 0; if (P.estado()) cabecera(); }); });

  /* ================= CASA ================= */
  // Un sitio de fábrica para lo propio; en cuanto se mueve algo, manda lo que quedó guardado.
  const SITIO = { cama: [46, 112], juguete: [92, 126], retrato: [120, 34], tesoro: [198, 108] };
  const propiosDe = k => P.PROPIOS.slice(0, P.nivelCarino(k));
  function cosasDe(k) {
    const g = P.estado().casa[k]; if (g) return g;
    return { papel: "", suelo: "", cosas: propiosDe(k).map(q => { const o = D.objeto(k + "." + q, {}), [x, y] = SITIO[q]; return { o: k + "." + q, x: q === "tesoro" && o.donde === "pared" ? 190 : x, y: q === "tesoro" && o.donde === "pared" ? 40 : y }; }) };
  }
  function guardarCasa(k, g) { P.estado().casa[k] = g; P.cambio(); }
  const dondeVa = id => D.objeto(id, {})?.donde || P.OBJETOS[id]?.tipo || "piso";
  let bandeja = "suyas";
  function vCasa(c) {
    const e = P.estado(), usa = P.personaje();
    c.innerHTML = `<div class="cas-calle" role="listbox" aria-label="${esc(tr("Casas"))}">${TODAS.map(k => { const si = P.tieneMascota(k); return `<button role="option" aria-selected="${k === casa}" class="${si ? "" : "falta"}" data-casa="${k}" ${si ? "" : "disabled"} title="${esc(si ? nombre(k) : tr("Sale en las cajas"))}">${dib("casa|" + k, 92, 88)}<b data-no-traducir>${si ? esc(nombre(k)) : "???"}</b>${k === usa ? `<em>${esc(tr("contigo"))}</em>` : ""}</button>`; }).join("")}</div>
      <div class="cas-fila"><div class="tarjeta cas-cuarto"><div class="cas-esc" tabindex="-1"></div><p class="ayuda">${esc(tr("Arrastra las cosas para moverlas. Con el teclado: flechas para mover, F para voltear y Supr para guardar."))}</p></div>
      <div class="tarjeta cas-ficha"></div></div><div class="tarjeta cas-band"></div>`;
    const abrirCasa = k => { casa = k; $$("[data-casa]").forEach(b => b.setAttribute("aria-selected", b.dataset.casa === k)); parar?.(); cuarto(); ficha(); band(); vestir(); };
    $(".cas-calle").onclick = ev => { const b = ev.target.closest("[data-casa]"); if (b && !b.disabled) abrirCasa(b.dataset.casa); };
    cuarto(); ficha(); band(); $(`[data-casa="${casa}"]`)?.scrollIntoView({ block: "nearest", inline: "center" });
  }
  function ficha() {
    const n = P.nivelCarino(casa), c = Math.floor(P.estado().carino[casa] || 0), a = P.CARINO[n - 1], s = P.CARINO[n], usa = P.personaje() === casa, pr = D.PROPIO[casa];
    const f = $(".cas-ficha");
    f.innerHTML = `<h2><span data-no-traducir>${esc(nombre(casa))}</span></h2><p class="ayuda">${esc(tr(pr.lugar))}</p>
      <div class="cas-cora" aria-label="${esc(tr("Cariño"))}: ${n} / 5">${[1, 2, 3, 4, 5].map(i => `<span class="${i <= n ? "si" : ""}">♥</span>`).join("")}</div>
      ${s ? barra(c - a, s - a, `${s - c} ${esc(tr("de cariño para lo siguiente"))}`) : `<small>${esc(tr("Su casa es dorada. ¡Mejores amigos!"))}</small>`}
      <div class="cas-prop">${P.PROPIOS.map((q, i) => `<div class="${i < n ? "" : "falta"}">${dib(`obj|${casa}.${q}`, 54)}<small>${esc(tr(i < n ? (q === "juguete" ? pr.j[0] : q === "tesoro" ? pr.t2[0] : PROPIOS[q]) : PROPIOS[q]))}</small></div>`).join("")}<div class="${n >= 5 ? "" : "falta"}"><i class="cas-oro">★</i><small>${esc(tr("Casa dorada"))}</small></div></div>
      ${usa ? `<p class="ayuda">${esc(tr("Está contigo en REX: gana cariño cuando juegas, traduces, cumples misiones o la acaricias."))}</p>` : `<button class="boton" data-usar>${esc(tr("Que me acompañe"))}</button><p class="ayuda">${esc(tr("El cariño lo gana la mascota que te acompaña."))}</p>`}`;
    const b = $("[data-usar]", f); if (b) b.onclick = async () => { await root.RexAjustar({ "masc.personaje": casa }); root.aviso(`${nombre(casa)} ${tr("ahora te acompaña")}`); pintar(); };
  }
  function band() {
    const e = P.estado(), g = cosasDe(casa), puestas = new Set(g.cosas.map(x => x.o)), mias = Object.values(P.OBJETOS).filter(o => e.tengo[o.id]);
    const GR = { suyas: ["Sus cosas", propiosDe(casa).map(q => ({ id: casa + "." + q, nombre: PROPIOS[q] }))], piso: ["Muebles", mias.filter(o => o.tipo === "piso")], alfombra: ["Alfombras", mias.filter(o => o.tipo === "alfombra")], pared: ["Pared", mias.filter(o => o.tipo === "pared")], papel: ["Papel", mias.filter(o => o.tipo === "papel")], suelo: ["Suelo", mias.filter(o => o.tipo === "suelo")] };
    const [, l] = GR[bandeja], unico = bandeja === "papel" || bandeja === "suelo";
    const c = $(".cas-band");
    c.innerHTML = `<div class="cas-chips">${Object.entries(GR).map(([k, [n, x]]) => `<button class="chip ${k === bandeja ? "on" : ""}" aria-pressed="${k === bandeja}" data-b="${k}">${esc(tr(n))} ${x.length}</button>`).join("")}<span></span><button class="boton sec mini2" data-orden>${esc(tr("Dejarla como al inicio"))}</button></div>
      <div class="cas-objs">${unico ? `<button data-o="" aria-pressed="${!g[bandeja]}"><i class="cas-dib" style="width:58px;height:58px">↺</i><small>${esc(tr("El de su casa"))}</small></button>` : ""}${l.map(o => `<button data-o="${o.id}" aria-pressed="${unico ? g[bandeja] === o.id : puestas.has(o.id)}">${dib("obj|" + o.id, 58)}<small>${esc(tr(o.nombre))}</small></button>`).join("")}${!l.length ? `<p class="ayuda">${esc(tr("Aquí todavía no hay nada. Sale en las cajas."))} <button class="boton mini2" data-cajas>${esc(tr("Ir a las cajas"))}</button></p>` : ""}</div>`;
    c.onclick = ev => {
      const b = ev.target.closest("button"); if (!b) return;
      if (b.dataset.b) { bandeja = b.dataset.b; band(); return vestir(c); }
      if ("cajas" in b.dataset) return ir("cajas");
      if ("orden" in b.dataset) { delete P.estado().casa[casa]; P.cambio(); parar?.(); cuarto(); band(); return vestir(); }
      if (!("o" in b.dataset)) return; const n = structuredClone(cosasDe(casa)), id = b.dataset.o;
      if (unico) n[bandeja] = id; else if (puestas.has(id)) n.cosas = n.cosas.filter(x => x.o !== id);
      else { if (n.cosas.length >= 40) return root.aviso(tr("La casa está llena: guarda algo primero.")); const p = dondeVa(id) === "pared"; n.cosas.push({ o: id, x: 60 + Math.random() * 120, y: p ? 38 : 104 + Math.random() * 22 }); }
      guardarCasa(casa, n); P.evento("decorar", 1); parar?.(); cuarto(); band(); vestir();
    };
  }
  function cuarto() {
    const s = $(".cas-esc"), g = structuredClone(cosasDe(casa)), k = casa, e = Math.max(1, s.clientWidth / D.W) * dpr();
    const fondo = D.lienzo(D.W, D.H, e, () => D.cuarto(k, g.papel, g.suelo)); fondo.className = "cas-fondo"; s.replaceChildren(fondo);
    const pon = (el, x, y, w, h, pie) => Object.assign(el.style, { left: (x - w / 2) / D.W * 100 + "%", top: (y - pie) / D.H * 100 + "%", width: w / D.W * 100 + "%", height: h / D.H * 100 + "%" });
    const guardar = () => { guardarCasa(k, { papel: g.papel, suelo: g.suelo, cosas: g.cosas.map(({ o, x, y, v }) => ({ o, x: Math.round(x * 10) / 10, y: Math.round(y * 10) / 10, ...(v && { v: 1 }) })) }); };
    const cambio = () => { guardar(); P.evento("decorar", 1); };
    for (const q of g.cosas) {
      const d = D.dibujo(q.o, P.OBJETOS[q.o]?.tipo || "piso", e, q.o.endsWith(".retrato") ? paleta(q.o.split(".")[0]) : null); if (!d) continue;
      const b = document.createElement("button"), donde = dondeVa(q.o), n = P.OBJETOS[q.o]?.nombre || PROPIOS[q.o.split(".")[1]]; b.className = "cas-cosa"; b.setAttribute("aria-label", tr(n)); b.title = tr(n); b.append(d.c); s.append(b);
      const lim = () => { const m = d.w / 2 - 8; q.x = Math.max(m * .6, Math.min(D.W - m * .6, q.x)); q.y = donde === "pared" ? Math.max(d.h / 2 - 5, Math.min(D.PISO - 6 - Math.max(0, d.h / 2 - 8), q.y)) : Math.max(D.PISO + (donde === "alfombra" ? 8 : 3), Math.min(D.H - (donde === "alfombra" ? 6 : 2), q.y)); };
      const coloca = () => { lim(); pon(b, q.x, q.y, d.w, d.h, d.pie); b.style.zIndex = donde === "pared" ? 1 : donde === "alfombra" ? 2 : Math.round(q.y); d.c.style.transform = q.v ? "scaleX(-1)" : ""; }; coloca();
      const quitar = () => { g.cosas = g.cosas.filter(x => x !== q); b.remove(); cambio(); band(); vestir(); }, voltear = () => { q.v = q.v ? 0 : 1; coloca(); cambio(); };
      b.onpointerdown = ev => {
        if (ev.button) return; ev.preventDefault(); b.focus(); b.setPointerCapture(ev.pointerId); const r = s.getBoundingClientRect(), x0 = ev.clientX, y0 = ev.clientY, a = q.x, z = q.y; let movio = false; b.classList.add("mueve");
        b.onpointermove = m => { q.x = a + (m.clientX - x0) / r.width * D.W; q.y = z + (m.clientY - y0) / r.height * D.H; movio = movio || Math.hypot(m.clientX - x0, m.clientY - y0) > 3; coloca(); };
        b.onpointerup = b.onpointercancel = () => { b.onpointermove = b.onpointerup = b.onpointercancel = null; b.classList.remove("mueve"); if (movio) cambio(); };
      };
      b.ondblclick = voltear; b.oncontextmenu = ev => { ev.preventDefault(); quitar(); };
      let tTecla = 0; b.onkeydown = ev => {
        const m = { ArrowLeft: [-3, 0], ArrowRight: [3, 0], ArrowUp: [0, -3], ArrowDown: [0, 3] }[ev.key];
        if (m) { ev.preventDefault(); q.x += m[0]; q.y += m[1]; coloca(); guardar(); clearTimeout(tTecla); tTecla = setTimeout(() => P.evento("decorar", 1), 600); } else if (ev.key.toLowerCase() === "f") voltear(); else if (ev.key === "Delete" || ev.key === "Backspace") { ev.preventDefault(); quitar(); s.focus(); }
      };
    }
    vive(s, k, g, e, pon);
  }
  /** La mascota pasea por su cuarto: camina, hace sus gracias, se sienta y de noche duerme en su cama. */
  function vive(s, k, g, e, pon) {
    const F = HD.FICHAS[k], c = document.createElement("canvas"), b = document.createElement("button"); c._pal = paleta(k); b.className = "cas-masc"; b.setAttribute("aria-label", `${tr("Acariciar a")} ${nombre(k)}`); b.append(c); s.append(b);
    const gorro = P.personaje() === k ? root.RexCompanero?.gorroActual() : "", cama = g.cosas.find(x => x.o === k + ".cama");
    let x = 128, y = 118, dir = 1, pose = "saludar", t0 = performance.now(), dura = 2200, meta = null, raf = 0, antes = 0, viva = true;
    const pinta = t => { const q = F.poses[pose] || F.poses.quieto; mascota(k, pose, (t - t0) / 1000 * q.fps / q.n % 1, e, c, gorro); pon(b, x, y, F.W, F.H, F.PIE); b.style.zIndex = Math.round(y); c.style.transform = dir < 0 ? "scaleX(-1)" : ""; };
    const nueva = (p, ms) => { pose = p; dura = ms; t0 = performance.now(); };
    function decide() {
      const h = new Date().getHours(), z = Math.random();
      if (meta?.cama) { meta = null; x = cama.x; y = Math.min(D.H - 1, cama.y + 1); return nueva("dormir", 14000); }
      meta = null;
      if (cama && z < (h >= 22 || h < 6 ? .6 : .12)) meta = { x: cama.x, y: Math.min(D.H - 2, cama.y + 3), cama: true }; else if (z < .5) meta = { x: 28 + Math.random() * 184, y: 102 + Math.random() * 30 };
      if (meta) { dir = meta.x < x ? -1 : 1; return nueva("caminar", 9000); }
      const extra = F.extras || ["bailar"]; if (z < .82) return nueva(extra[Math.floor(Math.random() * extra.length)], 3400); nueva(z < .92 ? "sentado" : "quieto", 3000);
    }
    b.onclick = ev => { ev.stopPropagation(); nueva(F.clic || "feliz", 1800); meta = null; P.evento("caricia", 1); root.RexSonidos?.abrir?.(); const o = document.createElement("span"); o.className = "cas-amor"; o.textContent = "♥"; o.style.left = x / D.W * 100 + "%"; o.style.top = (y - 46) / D.H * 100 + "%"; s.append(o); setTimeout(() => o.remove(), 1100); if (quieto()) { pose = "feliz"; pinta(performance.now()); } };
    pinta(t0); if (quieto()) return;
    raf = requestAnimationFrame(function paso(t) {
      if (!viva) return; raf = requestAnimationFrame(paso); const dt = t - antes; if (dt < 66 || document.hidden) return; antes = t; // 15 cuadros por segundo bastan
      if (meta) { const dx = meta.x - x, dy = meta.y - y, d = Math.hypot(dx, dy), v = Math.min(200, dt) * .024; if (d <= v) decide(); else { x += dx / d * v; y += dy / d * v; } } else if (t - t0 > dura) decide();
      pinta(t);
    });
    parar = () => { viva = false; cancelAnimationFrame(raf); };
  }

  /* ================= CAJAS ================= */
  const GRUPOS = [["mascota", "Mascotas"], ["piso", "Muebles"], ["alfombra", "Alfombras"], ["pared", "Para la pared"], ["papel", "Papel de pared"], ["suelo", "Suelos"], ["gorro", "Gorros"]];
  function vCajas(c) {
    const e = P.estado();
    c.innerHTML = `<div class="cas-cajas">${Object.entries(P.CAJAS).map(([k, x]) => `<div class="tarjeta r-${k}">${dib("caja|" + k, 132, 122, e.cajas[k] ? "bota" : "")}<h2>${esc(tr(x.nombre))}</h2><p class="cas-prob">${Object.entries(x.prob).filter(q => q[1]).map(([r, n]) => `<span class="q-${r}">${esc(tr(P.RAREZA[r]))} ${n} %</span>`).join("")}</p>
        <button class="boton" data-abrir="${k}" ${e.cajas[k] ? "" : "disabled"}>${esc(tr("Abrir"))} · ${e.cajas[k]}</button>${k === "comun" ? `<button class="boton sec" data-cambiar ${e.h >= P.PRECIO ? "" : "disabled"}>${esc(tr("Cambiar"))} ${P.PRECIO} ${HUELLA}</button>` : `<small>${esc(tr(k === "rara" ? "Jefe de la semana, racha y logros de oro" : "Reto del mes, racha de 30 días y logros de diamante"))}</small>`}</div>`).join("")}</div>
      <p class="ayuda cas-nota">${esc(tr("Las cajas se ganan usando REX, nunca con dinero. No sale nada repetido mientras te falte algo, y cada 10 cajas hay algo épico asegurado."))}</p>
      ${GRUPOS.map(([t, n]) => { const l = Object.values(P.OBJETOS).filter(o => o.tipo === t && (!o.lanzamiento || e.tengo[o.id])); return `<div class="tarjeta"><h2>${esc(tr(n))} <small>${l.filter(o => e.tengo[o.id]).length} / ${l.length}</small></h2><div class="cas-col">${l.map(o => { const si = e.tengo[o.id]; return `<div class="q-${o.rareza} ${si ? "" : "falta"}" title="${esc(tr(P.RAREZA[o.rareza]))}${o.jefe ? " · " + esc(tr("lo suelta un jefe")) : ""}${o.fiesta && !si ? " · " + esc(`${tr("se regala en")} ${tr(root.RexFiestas?.FIESTAS.find(x => x.id === o.fiesta)?.nombre || "")}`) : ""}">${dib("obj|" + o.id, 62)}<small>${si ? esc(tr(o.nombre)) : "???"}</small></div>`; }).join("")}</div></div>`; }).join("")}`;
    c.onclick = ev => { const b = ev.target.closest("button"); if (!b) return; if (b.dataset.abrir) ruleta(b.dataset.abrir); else if ("cambiar" in b.dataset && P.comprar()) { root.RexSonidos?.ok(); pintar(); } };
  }
  /** Ruleta: el premio ya está decidido al abrir (y guardado); la cinta solo lo cuenta con gracia. */
  function ruleta(tipo) {
    const r = P.abrir(tipo); if (!r) return; const o = r.objeto, antes = document.activeElement;
    const v = document.createElement("div"); v.className = "cas-velo"; v.setAttribute("role", "dialog"); v.setAttribute("aria-modal", "true"); v.setAttribute("aria-label", tr("Abrir caja")); document.body.append(v);
    let fin = false, tick = 0; const cerrar = () => { fin = true; cancelAnimationFrame(tick); removeEventListener("keydown", tecla, true); v.remove(); pintar(); antes?.isConnected && antes.focus(); };
    const tecla = e => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); fin ? cerrar() : revelar(); } else if (e.key === "Tab") { const l = [...v.querySelectorAll("button")]; if (!l.length) return; e.preventDefault(); l[(l.indexOf(document.activeElement) + (e.shiftKey ? l.length - 1 : 1)) % l.length].focus(); } };
    addEventListener("keydown", tecla, true);
    const HUE = { id: "", nombre: `60 ${tr("huellas")}`, rareza: "comun" }, gana = o || HUE;
    const carta = x => `<div class="cas-carta q-${x.rareza}">${x.id ? dib("obj|" + x.id, 84) : `<i class="cas-dib grande">${HUELLA}</i>`}<small>${esc(tr(x.nombre))}</small></div>`;
    function revelar() {
      if (fin) return; fin = true; cancelAnimationFrame(tick);
      const m = o?.tipo === "mascota", k = m && o.id.slice(2);
      v.innerHTML = `<div class="cas-gana q-${gana.rareza}"><div class="cas-rayos"></div>${o ? dib("obj|" + o.id, 210) : `<i class="cas-dib grande" style="width:160px;height:160px">${HUELLA}</i>`}<em>${esc(tr(P.RAREZA[gana.rareza]))}</em><h2>${esc(tr(gana.nombre))}</h2>
        <p>${esc(tr(m ? "¡Nueva mascota! Ya tiene su propia casa en la calle." : !o ? "Ya tienes todo lo de las cajas. Van huellas." : o.tipo === "gorro" ? "Un gorro nuevo para tu mascota." : "Ya está en tu baúl para decorar cualquier casa."))}</p>
        <div class="botones">${o ? `<button class="boton" data-usar>${esc(tr(m ? "Que me acompañe" : o.tipo === "gorro" ? "Ponérselo" : "Ponerlo en la casa"))}</button>` : ""}${P.estado().cajas[tipo] ? `<button class="boton sec" data-otra>${esc(tr("Abrir otra"))} · ${P.estado().cajas[tipo]}</button>` : ""}<button class="boton sec" data-ya>${esc(tr("Listo"))}</button></div></div>`;
      vestir(v); if (m && !quieto()) { const c = $(".cas-dib canvas", v), F = HD.FICHAS[k], t0 = performance.now(), e = c.width / F.W; c._pal = paleta(k); let a = 0; (function paso(t) { if (!c.isConnected) return; requestAnimationFrame(paso); if (t - a < 70) return; a = t; const s = (t - t0) / 1000, p = s < 2.4 ? "celebrar" : F.extras[Math.floor(s / 3) % F.extras.length], q = F.poses[p] || F.poses.quieto; mascota(k, p, s * q.fps / q.n % 1, e, c); })(performance.now()); }
      if (gana.rareza !== "comun") { root.RexVivos?.confeti(); root.RexSonidos?.logro(); } else root.RexSonidos?.ok(); contador();
      v.querySelector("button").focus();
      v.onclick = async ev => {
        const b = ev.target.closest("button"); if (!b) return; const d = b.dataset; if ("ya" in d) return cerrar(); if ("otra" in d) { cerrar(); return ruleta(tipo); }
        if (m) { await root.RexAjustar({ "masc.personaje": k }); casa = k; ver = "casa"; } else if (o.tipo === "gorro") root.RexCompanero.ponerGorro(o.id.slice(2));
        else { const g = structuredClone(cosasDe(casa)); if (o.tipo === "papel" || o.tipo === "suelo") g[o.tipo] = o.id; else g.cosas.push({ o: o.id, x: 120, y: o.tipo === "pared" ? 38 : 112 }); guardarCasa(casa, g); ver = "casa"; }
        cerrar();
      };
    }
    if (quieto()) return revelar();
    // 40 cartas al azar con las probabilidades de esta caja; la 35 es la ganada.
    const todos = Object.values(P.OBJETOS).filter(x => x.caja), prob = P.CAJAS[tipo].prob, azar = () => { let n = Math.random() * 100, q = "comun"; for (const x in prob) if ((n -= prob[x]) < 0) { q = x; break; } const l = todos.filter(x => x.rareza === q); return l[Math.floor(Math.random() * l.length)]; };
    const cartas = Array.from({ length: 40 }, (_, i) => (i === 34 ? gana : azar()));
    v.innerHTML = `<div class="cas-abre">${dib("caja|" + tipo, 200, 186, "tiembla")}</div><div class="cas-rul" hidden><div class="cas-cinta">${cartas.map(carta).join("")}</div><b class="cas-aguja"></b></div><button class="boton sec" data-saltar style="visibility:hidden">${esc(tr("Saltar"))}</button>`;
    vestir(v); const saltar = v.querySelector("[data-saltar]"); saltar.onclick = revelar; v.tabIndex = -1; v.focus(); root.RexSonidos?.abrir();
    setTimeout(() => {
      if (fin) return; const a = $(".cas-abre", v), z = $(".cas-rul", v), cinta = $(".cas-cinta", v); a.innerHTML = dib(`caja|${tipo}|1`, 343, 300, "abierta"); vestir(a); z.hidden = false; v.classList.add("gira"); saltar.style.visibility = ""; saltar.focus(); // sale aquí para que un doble clic en «Abrir» no se la salte
      const paso = cinta.children[1].offsetLeft - cinta.children[0].offsetLeft, final = cinta.children[34].offsetLeft + cinta.children[34].offsetWidth / 2 - z.clientWidth / 2 + (Math.random() - .5) * paso * .6, t0 = performance.now(), dura = 5200; let ult = -1;
      tick = requestAnimationFrame(function f(t) {
        const u = Math.min(1, (t - t0) / dura), x = final * (1 - Math.pow(1 - u, 4)); cinta.style.transform = `translateX(${-x}px)`; const n = Math.floor((x + z.clientWidth / 2) / paso); if (n !== ult) { ult = n; root.RexSonidos?.hover(); }
        if (u < 1) tick = requestAnimationFrame(f); else { cinta.children[34].classList.add("esa"); setTimeout(revelar, 650); }
      });
    }, 900);
  }

  /* ================= MISIONES ================= */
  function vMisiones(c) {
    const e = P.estado(), r = P.racha(), j = P.JEFES.find(x => x.id === e.jefe.id), listo = e.huevo.min >= P.HUEVO, rt = e.reto, hechas = e.dia.mis.filter(m => m.n >= P.mision(m.id)?.meta).length;
    const dias = Array.from({ length: 14 }, (_, i) => i + 1 + Math.floor(Math.max(0, r.n - 1) / 14) * 14);
    const faltan = (7 - (new Date().getDay() + 6) % 7);
    c.innerHTML = `<div class="tarjeta cas-hoy"><h2>${esc(tr("Misiones de hoy"))} <small>${hechas} / ${e.dia.mis.length}</small></h2>${e.dia.mis.map(m => { const x = P.mision(m.id); if (!x) return ""; const ok = m.n >= x.meta; return `<div class="cas-mis ${ok ? "ok" : ""}"><b>${ok ? "✓" : ""}</b><div><span>${esc(tr(x.t))}</span>${barra(m.n, x.meta, `${num(Math.min(m.n, x.meta))} / ${num(x.meta)}`)}</div><em>${ok ? esc(tr("Ganado")) : `15 ${HUELLA}`}</em></div>`; }).join("")}
        <p class="cas-extra">${dib("caja|comun", 30)} ${esc(tr(e.dia.todas ? "Cumpliste las tres: ganaste una caja común." : "Cumple las tres y gana una caja común. Mañana hay otras."))}</p></div>
      <div class="tarjeta cas-jefe"><h2>${esc(tr("Jefe de la semana"))}</h2><div class="cas-jf ${e.jefe.hp <= 0 ? "ko" : ""}">${dib("jefe|" + j.id, 150)}<div><b>${esc(tr(j.nombre))}</b><p>«${esc(tr(e.jefe.hp > 0 ? j.dice : "Me rindo… hasta la próxima."))}»</p>
        <div class="cas-vida"><i style="width:${e.jefe.hp / e.jefe.max * 100}%"></i></div><small>${num(Math.ceil(e.jefe.hp))} / ${num(e.jefe.max)} ${esc(tr("de vida"))}</small>
        <p class="ayuda">${e.jefe.hp > 0 ? `${esc(tr("Cada minuto que juegas y cada 10 textos que traduces le quitan 1 de vida."))} ${esc(tr("Quedan"))} ${faltan} ${esc(tr(faltan === 1 ? "día" : "días"))}.` : esc(tr("¡Vencido! El lunes llega otro."))}</p><span class="cas-pr">${dib("obj|" + j.gorro, 34, 30)} ${esc(tr(P.OBJETOS[j.gorro].nombre))} + ${dib("caja|rara", 26)}</span></div></div></div>
      <div class="tarjeta"><h2>${esc(tr("Racha"))} <small>${esc(tr("mejor"))}: ${r.mejor}</small></h2><div class="cas-dias">${dias.map(d => `<span class="${d <= r.n ? "si" : ""} ${P.HITOS[d] ? "hito" : ""}">${P.HITOS[d] ? dib("caja|" + P.HITOS[d], 24) : ""}<b>${d}</b></span>`).join("")}</div>
        <p class="ayuda">${esc(tr(r.hoy ? "Hoy ya cuenta." : r.n ? "Juega o traduce algo hoy para no perderla." : "Juega o traduce algo hoy para empezar."))} 🃏 ${esc(tr(r.comodin ? "Tienes un comodín: si faltas un día, la salva." : "Ya usaste el comodín de esta semana."))}</p></div>
      <div class="tarjeta cas-huevo"><h2>${esc(tr("Huevo de mascota"))}</h2><button data-huevo ${listo ? "" : "disabled"} class="${listo ? "listo" : ""}" aria-label="${esc(tr("Romper el huevo"))}">${dib("huevo|" + e.huevo.min / P.HUEVO, 130, 140)}</button>${barra(e.huevo.min, P.HUEVO, listo ? esc(tr("¡Se está moviendo! Tócalo.")) : `${(e.huevo.min / 60).toFixed(1)} / ${P.HUEVO / 60} ${esc(tr("horas de juego"))}`)}<p class="ayuda">${esc(tr("Trae un color especial para tu mascota."))} ${Object.keys(e.brillos).length} / ${Object.keys(P.BRILLOS).length}</p></div>
      <div class="tarjeta cas-reto"><h2>${esc(tr("Reto del mes"))}</h2>${rt ? `<p>${esc(tr("Rescatar"))} <b data-no-traducir>${esc(rt.nombre)}</b></p>${rt.listo ? `<p>🏆 ${esc(tr("¡Lo lograste! Ganaste una caja épica."))}</p>` : rt.fin ? `<p class="ayuda">${esc(tr("Meta: terminarlo. Márcalo como terminado en su página."))}</p>` : barra(rt.n, rt.meta, `${(rt.n / 60).toFixed(1)} / ${rt.meta / 60} h`)}${rt.listo ? "" : `<div class="botones"><button class="boton" data-jugar="${esc(rt.juego)}">▶ ${esc(tr("Jugar"))}</button><button class="boton sec" data-otro>${esc(tr("Cambiar de reto"))}</button></div>`}` : formReto()}</div>`;
    c.onclick = async ev => {
      const b = ev.target.closest("button"); if (!b) return; const d = b.dataset;
      if ("huevo" in d) return romper(b); if (d.jugar) return root.jugar(d.jugar); if ("otro" in d) { P.estado().reto = null; P.cambio(); return pintar(); }
      if ("reto" in d) { P.ponerReto($("#casRJ").value, +$("#casRM").value); pintar(); }
    };
  }
  function formReto() {
    const l = P.candidatos(); if (!l.length) return `<p class="ayuda">${esc(tr("Cuando dejes un juego a medias, aquí te propongo rescatarlo por una caja épica."))}</p>`;
    return `<p class="ayuda">${esc(tr("Rescata un juego que dejaste a medias y gana una caja épica."))}</p><div class="cas-form"><label>${esc(tr("Juego"))}<select class="entrada" id="casRJ" data-no-traducir>${l.map(j => `<option value="${esc(j.id)}">${esc(j.nombre)}</option>`).join("")}</select></label><label>${esc(tr("Meta"))}<select class="entrada" id="casRM"><option value="3">3 h</option><option value="5">5 h</option><option value="10">10 h</option><option value="0">${esc(tr("Terminarlo"))}</option></select></label><button class="boton" data-reto>${esc(tr("Aceptar el reto"))}</button></div>`;
  }
  function romper(b) {
    const r = P.romperHuevo(); if (!r) return; root.RexSonidos?.logro(); root.RexVivos?.confeti();
    if (r.brillo) { const x = P.BRILLOS[r.brillo]; root.aviso(`🥚 ${tr("¡Crac! Color especial")}: ${tr(x[0])}`); casa = P.personaje(); ver = "pintar"; } b.classList.add("crac"); setTimeout(pintar, quieto() ? 0 : 500);
  }

  /* ================= ÁLBUM ================= */
  function vAlbum(c) {
    const l = P.cromos();
    c.innerHTML = l.length ? `<p class="ayuda cas-guia">${esc(tr("Cada juego terminado es un cromo. El marco mejora con las horas y con lo que completes: plata, oro y arcoíris."))}</p><div class="cas-album">${l.map((x, i) => { const m = root.RexAvance?.de?.(x.id)?.medidas?.[0], p = m ? Math.floor(m.hechas / m.total * 100) : null, b = p >= 100 ? "arco" : p >= 75 || x.min >= 3000 ? "oro" : p >= 40 || x.min >= 900 ? "plata" : "base"; return `<article class="cas-cromo b-${b}" tabindex="0" data-no-traducir><div class="cas-tapa" style="${x.juego && typeof tapa === "function" ? esc(tapa(x.juego)) : "background:linear-gradient(150deg,#6a4bd1,#e85aa8)"}">${x.juego?.portada ? "" : `<b>${esc((x.nombre || "?").slice(0, 2).toUpperCase())}</b>`}</div><i class="cas-bri"></i><footer><b>${esc(x.nombre)}</b><small>${(x.min / 60).toFixed(1)} h${p == null ? "" : ` · ${p} %`}</small><em>N.º ${l.length - i}</em></footer></article>`; }).join("")}</div>` // eslint-disable-line no-undef
      : `<div class="tarjeta cas-vacio">${dib("caja|comun", 110)}<h2>${esc(tr("Tu álbum está esperando"))}</h2><p class="ayuda">${esc(tr("Marca un juego como terminado en su página y se vuelve un cromo con tus horas. Cada cromo nuevo da 40 huellas."))}</p><button class="boton" data-j>${esc(tr("Ver mis juegos"))}</button></div>`;
    const b = $("[data-j]", c); c.onclick = b ? e => e.target.closest("[data-j]") && root.ir("biblioteca") : null;
    if (!quieto()) $$(".cas-cromo", c).forEach(k => { k.onpointermove = e => { const r = k.getBoundingClientRect(), x = (e.clientX - r.left) / r.width, y = (e.clientY - r.top) / r.height; k.style.setProperty("--x", x * 100 + "%"); k.style.setProperty("--y", y * 100 + "%"); k.style.transform = `perspective(700px) rotateY(${(x - .5) * 18}deg) rotateX(${(.5 - y) * 18}deg)`; }; k.onpointerleave = () => { k.style.transform = ""; }; });
  }

  /* ================= LOGROS ================= */
  const COL = { bronce: ["#e2a06a", "#9a5a2c"], plata: ["#e6ebf5", "#8f9bb3"], oro: ["#ffe07a", "#d6920f"], diamante: ["#a5f3ff", "#5b7cf0"] };
  const ICONO = { jugar: "M8 5v14l11-7z", traducir: "M4 5h9M8 3v2m3 0c-1 5-4 8-7 9m2-5c1 2 3 4 6 5M13 20l4-9 4 9m-7-2h6", trucos: "M12 3l2.6 5.6 6 .8-4.4 4.2 1.1 6L12 16.7 6.7 19.6l1.1-6L3.4 9.4l6-.8z", constancia: "M12 3c1 4 5 5 5 10a5 5 0 0 1-10 0c0-2 1-3 2-4 0 2 1 3 2 3 1-3-1-5 1-9z", mascotas: "M12 20c-6-4-8-7-8-10a4 4 0 0 1 8-1 4 4 0 0 1 8 1c0 3-2 6-8 10z" };
  const medalla = l => { const [a, b] = COL[l.nivel]; return `<svg class="cas-med" viewBox="0 0 48 56" aria-hidden="true"><path d="M13 32l-5 20 9-4 5 7 4-18zM35 32l5 20-9-4-5 7-4-18z" fill="${b}"/><path d="M24 2l6 4 7 0 2 7 6 4-2 7 2 7-6 4-2 7-7 0-6 4-6-4-7 0-2-7-6-4 2-7-2-7 6-4 2-7 7 0z" transform="translate(4.8 1.6) scale(.8)" fill="${a}" stroke="${b}" stroke-width="2.4" stroke-linejoin="round"/><circle cx="24" cy="19.6" r="11" fill="${b}" opacity=".28"/><path d="${ICONO[l.clase]}" transform="translate(14.6 10.2) scale(.78)" fill="${l.clase === "traducir" ? "none" : "#fff"}" stroke="#fff" stroke-width="${l.clase === "traducir" ? 2.4 : .6}" stroke-linecap="round" stroke-linejoin="round"/><path d="M11 12c3-5 8-7 13-7" stroke="#fff" stroke-width="2" stroke-linecap="round" opacity=".6" fill="none"/></svg>`; };
  const CLASES = { jugar: "Jugar", traducir: "Traducir", trucos: "Trucos y partidas", constancia: "Constancia", mascotas: "Mascotas y casita" };
  function vLogros(c) {
    const p = P.perfil(), e = P.estado(), x = P.porCobrar(), hay = P.LOGROS.filter(l => p.logros[l.id]).length;
    c.innerHTML = `<div class="tarjeta cas-res"><div><h2>${hay} / ${P.LOGROS.length} ${esc(tr("logros"))}</h2>${barra(hay, P.LOGROS.length)}</div>${x.length ? `<button class="boton" data-todo>${esc(tr("Recoger premios"))} · ${x.length}</button>` : ""}</div>
      <div class="tarjeta"><h2>${esc(tr("Tu título"))}</h2><p class="ayuda">${esc(tr("Se ve junto a tu nombre. Los demás salen al conseguir logros."))}</p><div class="cas-chips"><button class="chip ${e.titulo ? "" : "on"}" data-t="">${esc(tr("Sin título"))}</button>${P.TITULOS.map(t => t.si(p) ? `<button class="chip ${e.titulo === t.id ? "on" : ""}" aria-pressed="${e.titulo === t.id}" data-t="${t.id}">${esc(tr(t.nombre))}</button>` : `<button class="chip falta" disabled title="${esc(tr(t.desc))}">🔒 ${esc(tr(t.nombre))}</button>`).join("")}</div></div>
      ${Object.entries(CLASES).map(([k, n]) => `<div class="tarjeta"><h2>${esc(tr(n))}</h2><div class="cas-log">${P.LOGROS.filter(l => l.clase === k).map(l => { const si = !!p.logros[l.id], v = Math.min(l.meta, l.lleva(p)), cobra = si && !e.cobrados[l.id], h = l.meta >= 600 && /Juega/.test(l.desc); return `<div class="n-${l.nivel} ${si ? "si" : ""} ${cobra ? "cobra" : ""}">${medalla(l)}<div><b>${esc(tr(l.nombre))}</b><span>${esc(tr(l.desc))}</span>${si ? (cobra ? `<button class="boton mini2" data-c="${l.id}">${esc(tr("Recoger"))} ${premio(P.NIVEL[l.nivel][1])}</button>` : `<small>✓ ${new Date(p.logros[l.id]).toLocaleDateString(root.RexIdioma?.actual || "es", { day: "numeric", month: "short", year: "numeric" })}</small>`) : barra(v, l.meta, `${h ? (v / 60).toFixed(1) : num(v)} / ${h ? l.meta / 60 + " h" : num(l.meta)}`)}</div></div>`; }).join("")}</div></div>`).join("")}`;
    c.onclick = ev => {
      const b = ev.target.closest("button"); if (!b) return; const d = b.dataset;
      if ("t" in d) { e.titulo = d.t; P.cambio(); return pintar(); }
      if (d.c) { P.cobrar(d.c); root.RexSonidos?.logro(); return pintar(); }
      if ("todo" in d) { // un solo aviso con la suma
        const s = { huellas: 0 }; for (const l of x) { const q = P.NIVEL[l.nivel][1]; e.cobrados[l.id] = Date.now(); if (q.caja) { e.cajas[q.caja]++; s[q.caja] = (s[q.caja] || 0) + 1; } if (q.huellas) { s.huellas += q.huellas; e.h += q.huellas; } }
        P.cambio(); root.RexSonidos?.logro(); root.RexVivos?.confeti(); root.aviso("🎁 " + [s.huellas && `+${s.huellas} ${tr("huellas")}`, ...Object.keys(P.CAJAS).map(q => s[q] && `+${s[q]} ${tr(P.CAJAS[q].nombre).toLowerCase()}`)].filter(Boolean).join(" · ")); pintar();
      }
    };
  }

  /* ================= PINTAR ================= */
  const PARTES = { f: "Cuerpo", s: "Detalles", l: "Zona clara", c: "Piel", h: "Pelo", H: "Mechones", e: "Ojos", B: "Barba y pelo", P: "Pantalón", T: "Ropa", g: "Adorno", w: "Alas", v: "Ropa", V: "Sombra de la ropa", S: "Sombra", F: "Pelo", U: "Camiseta", o: "Contorno", L: "Brillo", p: "Pantalón", z: "Zapatos" };
  const TINTAS = ["", "#241a33", "#ffffff", "#ff5c6c", "#ff9a4d", "#ffd23d", "#59d07a", "#28d3ff", "#5f7cff", "#a06bf5", "#ff8ac4", "#a5642f"];
  function vPintar(c) {
    const e = P.estado(), k = casa = P.tieneMascota(casa) ? casa : P.personaje(), pt = () => (e.pintura[k] = e.pintura[k] || { c: {} }), a = e.pintura[k], { base, variantes, pal } = root.RexMascota.paleta(k);
    // Solo las partes que su dibujo usa de verdad: se prueba cada color y se mira si cambia algo.
    const huellaDe = q => { const x = mascotaCon(k, q); return x.getContext("2d").getImageData(0, 0, x.width, x.height).data.join(); }, n0 = huellaDe(pal), partes = Object.keys(base).filter(q => q !== "k" && /^#[0-9a-f]{6}$/i.test(base[q]) && huellaDe({ ...pal, [q]: "#00ff01" }) !== n0);
    const gorros = [...Object.keys(root.RexCompanero.GORROS), "mio"].filter(root.RexCompanero.libre), puesto = root.RexCompanero.gorroActual(), mio = e.miGorro;
    c.innerHTML = `<div class="cas-fila"><div class="tarjeta cas-lien"><select class="entrada" data-quien aria-label="${esc(tr("Mascota"))}" data-no-traducir>${TODAS.filter(P.tieneMascota).map(x => `<option value="${x}" ${x === k ? "selected" : ""}>${esc(nombre(x))}</option>`).join("")}</select><div class="cas-prev"></div></div>
      <div class="tarjeta"><h2>${esc(tr("Colores"))}</h2><div class="cas-colores">${partes.map(q => `<label><input type="color" data-q="${q}" value="${pal[q]}"><span>${esc(tr(PARTES[q] || "Otro"))}</span></label>`).join("")}</div>
        <h3>${esc(tr("De fábrica"))}</h3><div class="cas-chips">${Object.entries(variantes).map(([v, x]) => `<button class="chip cas-var" data-var="${v}" style="--c:${x.f || x.h || x.c || x.s}"><i></i>${esc(tr(v[0].toUpperCase() + v.slice(1)))}</button>`).join("")}</div>
        <h3>${esc(tr("Especiales, salen de los huevos"))}</h3><div class="cas-chips">${Object.entries(P.BRILLOS).map(([b, x]) => `<button class="chip cas-var ${a?.brillo === b ? "on" : ""}" ${e.brillos[b] ? "" : "disabled"} data-bri="${b}" style="--c:linear-gradient(135deg,${x[1]},${x[2]},${x[3]})"><i></i>${e.brillos[b] ? "" : "🔒 "}${esc(tr(x[0]))}</button>`).join("")}</div>
        <button class="boton sec" data-limpio ${a ? "" : "disabled"}>${esc(tr("Volver a sus colores"))}</button></div></div>
      <div class="tarjeta"><h2>${esc(tr("Gorros"))}</h2><div class="cas-objs"><button data-g="" aria-pressed="${!puesto}"><i class="cas-dib" style="width:52px;height:44px">–</i><small>${esc(tr("Ninguno"))}</small></button>${gorros.map(g => `<button data-g="${g}" aria-pressed="${puesto === g}">${dib("gorro|" + g, 52, 44)}<small>${esc(tr(root.RexCompanero.gorro(g)[0]))}</small></button>`).join("")}</div></div>
      <div class="tarjeta"><h2>${esc(tr("Dibuja tu gorro"))}</h2><p class="ayuda">${esc(tr("Elige un color y pinta los cuadritos. La fila de abajo va sobre la cabeza."))}</p><div class="cas-taller"><div class="cas-tintas">${TINTAS.map((t, i) => `<button data-t="${i}" aria-pressed="${i === 3}" aria-label="${esc(t ? tr("Color") + " " + i : tr("Borrador"))}" style="--c:${t || "transparent"}">${t ? "" : "⌫"}</button>`).join("")}</div><canvas class="cas-px" width="264" height="216" tabindex="0" aria-label="${esc(tr("Cuadrícula del gorro"))}"></canvas><div class="botones"><button class="boton" data-pon>${esc(tr("Guardar y ponérselo"))}</button><button class="boton sec" data-borra>${esc(tr("Borrar todo"))}</button></div></div></div>`;
    // vista previa viva
    const cv = document.createElement("canvas"), F = HD.FICHAS[k], ez = 240 / F.W * dpr(), t0 = performance.now(); let raf = 0, ant = 0, gorro = P.personaje() === k ? puesto : ""; cv.style.width = "240px"; $(".cas-prev").append(cv);
    const poses = ["quieto", "saludar", ...(F.extras || [])], cuadro = t => { const s = (t - t0) / 1000, p = quieto() ? "quieto" : poses[Math.floor(s / 3.2) % poses.length], q = F.poses[p] || F.poses.quieto; cv._pal = null; mascota(k, p, quieto() ? .1 : s * q.fps / q.n % 1, ez, cv, gorro); };
    cuadro(t0); if (!quieto()) { raf = requestAnimationFrame(function paso(t) { raf = requestAnimationFrame(paso); if (t - ant > 80 && !document.hidden) { ant = t; cuadro(t); } }); parar = () => cancelAnimationFrame(raf); }
    // gorro en cuadritos: 11 x 9
    const px = $(".cas-px"), g = px.getContext("2d"), N = 11, M = 9, T = 24, celdas = Array.from({ length: M }, () => Array(N).fill(0)); let tinta = 3, cur = [5, 4];
    if (mio) { const f = mio.filas, dy = M - f.length; f.forEach((z, y) => [...z].forEach((l, x) => { const i = TINTAS.indexOf(mio.col[l]); if (i > 0 && y + dy >= 0 && x < N) celdas[y + dy][x] = i; })); }
    const pintaPx = () => { for (let y = 0; y < M; y++) for (let x = 0; x < N; x++) { g.fillStyle = celdas[y][x] ? TINTAS[celdas[y][x]] : (x + y) % 2 ? "#3a3252" : "#463d63"; g.fillRect(x * T, y * T, T, T); } if (document.activeElement === px) { g.strokeStyle = "#fff"; g.lineWidth = 2; g.strokeRect(cur[0] * T + 1, cur[1] * T + 1, T - 2, T - 2); } }; pintaPx();
    const toca = ev => { const r = px.getBoundingClientRect(), x = Math.floor((ev.clientX - r.left) / r.width * N), y = Math.floor((ev.clientY - r.top) / r.height * M); if (x >= 0 && y >= 0 && x < N && y < M) { celdas[y][x] = tinta; cur = [x, y]; pintaPx(); } };
    px.onpointerdown = ev => { px.setPointerCapture(ev.pointerId); toca(ev); }; px.onpointermove = ev => ev.buttons & 1 && toca(ev); px.onfocus = px.onblur = pintaPx;
    px.onkeydown = ev => { const m = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[ev.key]; if (m) { cur = [(cur[0] + m[0] + N) % N, (cur[1] + m[1] + M) % M]; } else if (ev.key === " " || ev.key === "Enter") celdas[cur[1]][cur[0]] = tinta; else return; ev.preventDefault(); pintaPx(); };
    c.onchange = ev => { if (ev.target.dataset.quien !== undefined) { casa = ev.target.value; pintar(); } else if (ev.target.type === "color") { P.pintar(k, pt()); pintar(); } };
    c.oninput = ev => { if (ev.target.type === "color") pt().c[ev.target.dataset.q] = ev.target.value; };
    c.onclick = ev => {
      const b = ev.target.closest("button"); if (!b) return; const d = b.dataset;
      if (d.var) { P.pintar(k, { c: { ...variantes[d.var] } }); pintar(); } else if (d.bri) { P.pintar(k, a?.brillo === d.bri ? null : { brillo: d.bri, c: {} }); pintar(); } else if ("limpio" in d) { P.pintar(k, null); pintar(); }
      else if ("g" in d) { root.RexCompanero.ponerGorro(d.g); pintar(); } else if (d.t) { tinta = +d.t; $$("[data-t]", c).forEach(x => x.setAttribute("aria-pressed", x === b)); }
      else if ("borra" in d) { celdas.forEach(f => f.fill(0)); pintaPx(); }
      else if ("pon" in d) {
        const filas = celdas.map(f => f.map(i => (i ? "abcdefghijk"[i - 1] : ".")).join("")); while (filas.length && !/[^.]/.test(filas[0])) filas.shift();
        if (!filas.length) return root.aviso(tr("Pinta al menos un cuadrito."), "var(--warn)");
        e.miGorro = { filas, col: Object.fromEntries(TINTAS.slice(1).map((t, i) => ["abcdefghijk"[i], t])) }; P.evento("pintar", 1); root.RexCompanero.ponerGorro("mio"); root.aviso("🎩 " + tr("Tu gorro quedó puesto")); pintar();
      }
    };
  }
  const mascotaCon = (k, pal) => { const c = document.createElement("canvas"); c._pal = pal; return mascota(k, "quieto", .1, 1, c); };

  /* ---------- tira en Inicio ---------- */
  let tira = null;
  function inicio() {
    const ini = document.getElementById("rexInicio"), e = P.estado(); if (!ini || !e) return;
    if (!tira) { tira = document.createElement("button"); tira.id = "casTira"; tira.className = "tarjeta"; tira.onclick = () => { const x = P.estado(); ver = totalCajas(x) ? "cajas" : P.porCobrar().length ? "logros" : "misiones"; root.ir("casita"); }; (document.getElementById("iniHaciendo") || ini).after(tira); }
    const r = P.racha(), n = e.dia.mis.filter(m => m.n >= P.mision(m.id)?.meta).length, x = totalCajas(e), l = P.porCobrar().length, sig = e.dia.mis.find(m => m.n < P.mision(m.id)?.meta);
    tira.innerHTML = `<b>${esc(tr("Hoy en la casita"))}</b><span>🎯 ${n} / ${e.dia.mis.length} ${esc(tr("misiones"))}</span><span>🔥 ${r.n} ${esc(tr(r.n === 1 ? "día" : "días"))}</span>${x ? `<span class="si">🎁 ${x} ${esc(tr(x === 1 ? "caja por abrir" : "cajas por abrir"))}</span>` : ""}${l ? `<span class="si">🏅 ${l} ${esc(tr(l === 1 ? "premio por recoger" : "premios por recoger"))}</span>` : ""}${sig ? `<small>${esc(tr("Siguiente"))}: ${esc(tr(P.mision(sig.id).t))}</small>` : ""}`;
  }
  if (typeof COMANDOS !== "undefined") COMANDOS.push(["Casita de las mascotas", () => root.ir("casita")], ["Abrir cajas", () => { ver = "cajas"; root.ir("casita"); if (dentro && D) pintar(); }], ["Misiones de hoy", () => { ver = "misiones"; root.ir("casita"); if (dentro && D) pintar(); }]); // eslint-disable-line no-undef
  let tTam = 0; addEventListener("resize", () => { clearTimeout(tTam); tTam = setTimeout(() => { if (dentro && D && ver === "casa" && $(".cas-esc")) { parar?.(); cuarto(); } }, 250); });
  root.RexCasita = { cargar, estilo: () => { if (dentro && D && P.estado() && $(".cas-top b") && D.pixel !== pixel()) pintar(); }, ir: v => { ver = VISTAS[v] ? v : "casa"; root.ir("casita"); if (dentro && D) pintar(); } };
})(window);
