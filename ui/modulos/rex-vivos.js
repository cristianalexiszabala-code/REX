// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Ajustes que se aplican en vivo (v0.39): fondo por juego, pantalla u hora; confeti, estela del cursor,
// subtítulos de la voz, «No molestar», avisos de Windows, sonidos al pasar el cursor y opciones del núcleo.
// integracion.js llama a RexVivos.iniciar({...}) al cargar y a .cambio(k, v) en cada cambio.
(function (root) {
  "use strict";
  const T = root.__TAURI__, $ = s => document.querySelector(s);
  const aj = (k, d) => { const v = root.RexAjustes?.v; return v && k in v ? v[k] : d; };
  const quieto = () => matchMedia("(prefers-reduced-motion: reduce)").matches && aj("anim.reducir") !== "no";
  const sinAnim = () => quieto() || aj("anim.activas", true) === false || aj("anim.reducir") === "si";
  let o = null; // { fondo, base, app, jugando, juegos }

  const css = document.createElement("style");
  css.textContent = `
body[data-avisos="abajo-centro"] #avisos{right:auto;left:50%;translate:-50% 0}
body[data-avisos="abajo-izq"] .rxp-toasts{right:auto;left:18px;align-items:flex-start}
body[data-avisos="arriba-der"] .rxp-toasts{bottom:auto;top:18px}
body[data-avisos="abajo-centro"] .rxv-sub{bottom:120px}
body[data-avisos="abajo-centro"] .rxp-toasts{right:auto;left:50%;translate:-50% 0;align-items:center}
html[data-rx-portada=horizontal] :is(.juego .tapa,.rxi-mini i){aspect-ratio:16/9}
html[data-rx-portada=cuadrada] :is(.juego .tapa,.rxi-mini i){aspect-ratio:1}
.rxv-lienzo{position:fixed;inset:0;width:100%;height:100%;pointer-events:none;z-index:95}
.rxv-sub{position:fixed;left:50%;bottom:34px;translate:-50% 0;max-width:min(720px,80vw);z-index:94;pointer-events:none;padding:8px 16px;border-radius:10px;background:rgba(0,0,0,.78);color:#fff;font:600 calc(17px * var(--rx-texto,1))/1.4 var(--rx-fuente,system-ui);text-align:center;opacity:0;transition:opacity .2s}
.rxv-sub.ver{opacity:1}`;
  document.head.append(css);

  function lienzo() {
    const c = document.createElement("canvas"), d = Math.min(2, devicePixelRatio || 1);
    c.className = "rxv-lienzo"; c.width = innerWidth * d; c.height = innerHeight * d;
    const g = c.getContext("2d"); g.scale(d, d); document.body.append(c);
    return [c, g];
  }

  /* ---------- confeti ---------- */
  function confeti() {
    if (!aj("anim.confeti", true) || (document.querySelector("#pag-sala.visible, #pag-casita.visible") ? document.documentElement.dataset.rxMov === "no" : sinAnim()) || document.hidden || o?.jugando()) return;
    const [c, g] = lienzo(), W = innerWidth, H = innerHeight;
    const col = [getComputedStyle(document.documentElement).getPropertyValue("--rx-acento").trim() || "#ff7a3d", "#ffd23d", "#28d3ff", "#3ddc97", "#ff4fb8"];
    const p = Array.from({ length: 90 }, (_, i) => { const izq = i % 2; return { x: izq ? 0 : W, y: H * .75, vx: (izq ? 1 : -1) * (250 + Math.random() * 650), vy: -500 - Math.random() * 650, r: Math.random() * 6, vr: (Math.random() - .5) * 14, w: 6 + Math.random() * 6, c: col[i % col.length] }; });
    let antes = performance.now(); const t0 = antes;
    requestAnimationFrame(function paso(t) {
      const dt = Math.min(.04, Math.max(0, (t - antes) / 1000)), vida = (t - t0) / 2400; antes = t;
      if (vida >= 1) return c.remove();
      g.clearRect(0, 0, W, H); g.globalAlpha = Math.min(1, (1 - vida) * 3);
      for (const q of p) { q.vy += 1300 * dt; q.vx *= 1 - 1.1 * dt; q.x += q.vx * dt; q.y += q.vy * dt; q.r += q.vr * dt;
        g.save(); g.translate(q.x, q.y); g.rotate(q.r); g.fillStyle = q.c; g.fillRect(-q.w / 2, -q.w / 4, q.w, q.w / 2); g.restore(); }
      requestAnimationFrame(paso);
    });
  }

  /* ---------- estela del cursor ---------- */
  // El lienzo solo existe mientras el cursor se mueve; quieto no gasta nada.
  let puntos = [], tela = null;
  function mover(e) {
    if (sinAnim() || o?.jugando()) return;
    puntos.push({ x: e.clientX, y: e.clientY, t: performance.now() });
    if (tela) return;
    tela = lienzo(); const color = getComputedStyle(document.documentElement).getPropertyValue("--rx-acento").trim() || "#ff7a3d";
    requestAnimationFrame(function paso() {
      const ya = performance.now(), [c, g] = tela; puntos = puntos.filter(p => ya - p.t < 320);
      g.clearRect(0, 0, innerWidth, innerHeight);
      if (!puntos.length) { c.remove(); tela = null; return; }
      g.strokeStyle = color; g.lineCap = "round";
      for (let i = 1; i < puntos.length; i++) { const v = 1 - (ya - puntos[i].t) / 320; g.globalAlpha = v * .7; g.lineWidth = 1 + v * 5; g.beginPath(); g.moveTo(puntos[i - 1].x, puntos[i - 1].y); g.lineTo(puntos[i].x, puntos[i].y); g.stroke(); }
      requestAnimationFrame(paso);
    });
  }

  /* ---------- sonido al pasar el cursor ---------- */
  let ultimoHover = null;
  addEventListener("pointerover", e => {
    if (!aj("son.hover", false)) return;
    const b = e.target.closest?.("button,[role=button],a,.juego"); if (b && b !== ultimoHover) root.RexSonidos?.hover();
    ultimoHover = b;
  }, { passive: true });

  /* ---------- subtítulos cuando REX habla ---------- */
  let sub = null, tSub = 0;
  function subtitulo(texto) {
    if (!aj("acc.subtitulos", true) || root.RexBienvenida?.activa?.()) return; // el saludo ya sale escrito
    if (!sub) { sub = document.createElement("div"); sub.className = "rxv-sub"; sub.setAttribute("aria-hidden", "true"); document.body.append(sub); }
    sub.textContent = texto; sub.classList.add("ver"); clearTimeout(tSub);
    tSub = setTimeout(() => sub.classList.remove("ver"), Math.max(2500, texto.length * 75));
  }

  /* ---------- no molestar y avisos de Windows ---------- */
  // Jugando y con REX detrás: los avisos esperan y salen al cerrar el juego.
  const cola = [];
  const silencio = () => aj("not.noMolestar", true) && !!o?.jugando() && !document.hasFocus();
  /** true = el aviso se guardó para después. */
  function guardarAviso(mostrar) { if (!silencio()) return false; cola.push(mostrar); if (cola.length > 6) cola.shift(); return true; }
  function soltarAvisos() { cola.splice(0).forEach((f, i) => setTimeout(f, 600 + i * 500)); }
  async function avisoWindows(texto) {
    if (!T?.notification || !document.hidden || o?.jugando() || !aj("not.windows", true)) return;
    try { if (await T.notification.isPermissionGranted()) T.notification.sendNotification({ title: "REX", body: String(texto) }); } catch (e) {}
  }

  /* ---------- fondo por juego, por pantalla o por hora ---------- */
  const POR_PANTALLA = { biblioteca: "galaxia", motores: "quasar", traducir: "aurora", guardados: "neon", emuladores: "retro", monitor: "oceano", celular: "pop", sala: "jupiter", actividad: "agujero" };
  const DE_JUEGO = ["juego", "traducir", "guardados", "rendimiento", "herramientas"]; // cambiar de pestaña no suelta el fondo del juego
  let pantalla = "inicio", juego = null;
  /** Fondo que manda ahora, o null si es el que eligió el usuario. */
  function fondoAuto() {
    const id = o?.base(); if (!id || id === "propio" || id === "imagen") return null;
    if (juego && aj("fondo.porJuego", false)) return root.RexFondos.sugerir({ nombre: juego.nombre, motor: juego.motor });
    if (aj("fondo.porPantalla", false) && POR_PANTALLA[pantalla]) return POR_PANTALLA[pantalla];
    if (aj("fondo.horario", false)) { const h = new Date().getHours(); return h >= 7 && h < 18 ? "oceano" : "galaxia"; }
    return null;
  }
  function pintarFondo() {
    const base = o?.base(); if (!o?.fondo || !base || base === "propio" || base === "imagen") return;
    const id = fondoAuto() || base; if (o.fondo.info().fondo !== id) { o.fondo.cambiar(id); root.pintarPildora?.(); }
  }
  function enPantalla(pag) { pantalla = pag; if (!DE_JUEGO.includes(pag)) juego = null; pintarFondo(); }
  function enJuego(j) { juego = j || null; pintarFondo(); }

  /* ---------- opciones que viven en el núcleo ---------- */
  function nucleo() {
    if (T) (root.rexInvoke || T.core.invoke)("ajustes_nucleo", { avisosWindows: aj("not.windows", true) !== false, monitorMs: Math.round((+aj("mon.intervalo", 1) || 1) * 1000) }).catch(() => {});
  }

  function estatico() {
    document.documentElement.dataset.rxPortada = aj("jg.forma", "vertical");
    removeEventListener("pointermove", mover); if (aj("anim.cursorEstela", false)) addEventListener("pointermove", mover, { passive: true });
  }
  function cambio(k, val) {
    const todo = k[0] === "_"; // sección restablecida o ajustes importados
    if (todo || k.startsWith("fondo.")) pintarFondo();
    if (todo || k === "jg.forma" || k === "anim.cursorEstela") estatico();
    if (todo || k === "not.windows" || k === "mon.intervalo") nucleo();
    if (k === "anim.confeti" && val) confeti();
    if (k === "acc.subtitulos" && val) subtitulo("Así se ven los subtítulos.");
  }
  function iniciar(op) {
    o = op; estatico(); nucleo(); pintarFondo();
    setInterval(() => { if (aj("fondo.horario", false)) pintarFondo(); }, 60000);
    addEventListener("rex:logro", confeti);
    const det = $("#detalle"); if (det) new MutationObserver(() => { if (det.hidden && juego) enJuego(null); }).observe(det, { attributes: true, attributeFilter: ["hidden"] });
    // Los juegos recién agregados entran con el perfil Máximo si así lo pide Ajustes › Juegos.
    const inv = root.rexInvoke;
    if (inv) root.rexInvoke = async (cmd, args, ...r) => {
      const antes = cmd === "biblioteca_agregar" ? new Set(o.juegos().map(j => j.id)) : null, j = await inv(cmd, args, ...r);
      if (antes && j?.id && !antes.has(j.id) && aj("jg.acelerador", false)) try { return await inv("biblioteca_editar", { id: j.id, acelerador: "maximo" }); } catch (e) { console.warn("acelerador", e); }
      return j;
    };
  }

  root.RexVivos = { iniciar, jugando: () => !!o?.jugando(), cambio, confeti, subtitulo, guardarAviso, soltarAvisos, avisoWindows, fondoAuto, enPantalla, enJuego, silencio };
})(window);
