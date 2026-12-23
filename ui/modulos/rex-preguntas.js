/*! REX · Preguntas del inicio (v0.40): qué mascota, si se dibuja en 2D o en pixel art, y los gustos básicos.
 *  Salen al crear un perfil (rex-perfiles.js) y se repiten desde Ajustes con «Hacer las preguntas». Todo son ajustes normales.
 *  RexPreguntas.PASOS = [{ titulo, texto, cuerpo(e, redibuja) }]   e = lo elegido, con las mismas claves de rex-ajustes.js */
(function (root) {
  "use strict";
  const n = (tag, attr = {}, ...hijos) => {
    const x = document.createElement(tag);
    for (const [k, v] of Object.entries(attr)) k.startsWith("on") ? (x[k] = v) : v != null && v !== false && x.setAttribute(k, v === true ? "" : v);
    x.append(...hijos.flat().filter(q => q != null)); return x;
  };
  const LIBRES = "gato chica chibi chad panico sandio dogo popo banano capi moai pato tibu huesos alza dino".split(" ");
  const CLASICAS = LIBRES.slice(0, 6); // las que también tienen el dibujo pixel de siempre
  const NOMBRES = () => Object.fromEntries(root.RexAjustes?.catalogo?.find(a => a.k === "masc.personaje")?.ops || []);
  const nombre = k => (NOMBRES()[k] || k).replace(/ \(.*\)/, "");

  /* ---------- dibujos de muestra: los mismos de la mascota ---------- */
  const guion = src => new Promise((ok, mal) => { const s = document.createElement("script"); s.src = src; s.onload = ok; s.onerror = mal; document.head.append(s); });
  let cargando = null;
  const cargar = () => (cargando = cargando || (async () => {
    for (let i = 0; i < 25 && !root.RexMascota; i++) await new Promise(ok => setTimeout(ok, 60)); // casi siempre ya la está cargando integracion.js
    if (!root.REX_MASCOTAS_HD) await guion("modulos/rex-mascota-hd.js");
    if (!root.RexMascota) await guion("modulos/rex-mascota.js");
  })().catch(e => { cargando = null; throw e; }));
  function muestra(k, estilo, lado) {
    const caja = n("i", { class: "rxq-dib", style: `width:${lado}px;height:${lado}px`, "aria-hidden": "true" });
    cargar().then(() => {
      const HD = root.REX_MASCOTAS_HD, F = HD.FICHAS[k], pal = root.RexMascota.paleta(k).pal, d = Math.min(2, root.devicePixelRatio || 1);
      const pinta = g => HD.dibujar(g, F, "quieto", .1, pal); let c;
      if (estilo === "hd") { const e = lado * d / Math.max(F.W, F.H); c = n("canvas"); c.width = F.W * e; c.height = F.H * e; const g = c.getContext("2d"); g.scale(e, e); pinta(g); }
      else c = estilo === "pixel" && root.RexMascota.clasico?.(k) || HD.pixelar(F.W, F.H, 1, pinta);
      if (estilo !== "hd") c.style.imageRendering = "pixelated";
      const e = lado / Math.max(c.width, c.height); c.style.width = c.width * e + "px"; c.style.height = c.height * e + "px"; caja.replaceChildren(c);
    }).catch(() => { caja.textContent = "🐾"; });
    return caja;
  }

  /* ---------- piezas ---------- */
  const opcion = (e, k, v, redibuja, clase, ...dentro) => n("button", { type: "button", class: clase, "data-k": k, "data-v": String(v), "aria-pressed": String(String(e[k]) === String(v)), onclick: () => { e[k] = v; redibuja(); } }, ...dentro);
  const fila = (e, k, titulo, ops, redibuja) => [n("span", { class: "rxp-lbl" }, titulo), n("div", { class: "rxp-chips" }, ops.map(([v, t]) => opcion(e, k, v, redibuja, "rxp-chip", t)))];
  const interruptor = (e, k, t) => n("label", { class: "rxp-sw" }, Object.assign(n("input", { type: "checkbox" }), { checked: !!e[k], onchange: ev => { e[k] = ev.target.checked; } }), t);

  const PASOS = [
    {
      titulo: "Elige tu mascota", texto: "Te acompaña en REX y tiene su propia casita. Escoge también cómo se dibuja.",
      cuerpo(e, redibuja) {
        const k = LIBRES.includes(e["masc.personaje"]) ? e["masc.personaje"] : LIBRES[0];
        if (e["masc.estilo"] === "pixel" && !CLASICAS.includes(k)) e["masc.estilo"] = "pixelhd";
        const estilos = [["hd", "2D"], ["pixelhd", "Pixel art"], ...(CLASICAS.includes(k) ? [["pixel", "Pixel clásico"]] : [])];
        return [
          n("div", { class: "rxq-estilos" }, estilos.map(([v, t]) => opcion(e, "masc.estilo", v, redibuja, "rxq-estilo", muestra(k, v, 104), n("b", {}, t)))),
          n("div", { class: "rxq-quien" }, LIBRES.map(q => { const b = opcion(e, "masc.personaje", q, redibuja, "rxq-uno", muestra(q, e["masc.estilo"] === "hd" ? "hd" : "pixelhd", 44)); b.setAttribute("aria-label", nombre(q)); b.title = nombre(q); return b; })),
          n("div", { style: "margin-top:14px" }, interruptor(e, "masc.activa", "Mostrar la mascota")),
        ];
      },
    },
    {
      titulo: "REX a tu gusto", texto: "Solo lo básico. Todo se puede cambiar después en Ajustes.",
      cuerpo: (e, redibuja) => [
        ...fila(e, "ui.modo", "¿Cómo es tu computador?", [["bonito", "Potente: con todos los efectos"], ["equilibrado", "Normal"], ["liviano", "Lento: que vaya liviano"]], redibuja),
        ...fila(e, "_tema", "Diseño", [["neon", "Neón"], ["pop", "Pop"], ["suave", "Suave"]], redibuja),
        ...fila(e, "tr.idioma", "Traducir mis juegos al", [["es", "Español"], ["en", "Inglés"], ["pt", "Portugués"]], redibuja),
        n("div", { class: "rxq-sws" }, interruptor(e, "son.activos", "Sonidos de REX"), interruptor(e, "av.inicioWindows", "Abrir REX al encender el PC")),
      ],
    },
  ];

  /** Punto de partida: lo que el perfil tiene hoy, o lo de fábrica. */
  function inicial(v) {
    const D = root.RexAjustes?.DEF || {}, e = {};
    for (const k of ["masc.personaje", "masc.estilo", "masc.activa", "ui.modo", "tr.idioma", "son.activos", "av.inicioWindows"]) e[k] = v?.[k] ?? D[k];
    e["ui.modo"] = (v && root.RexAjustes?.modoDe(v)) || (v ? "" : "equilibrado"); // "" = lo tiene a su manera
    e._tema = document.body.dataset.theme || "neon"; return e;
  }
  /** Guarda lo elegido. El modo va primero, porque también mueve la mascota. */
  async function aplicar(e, antes) {
    const { _tema, "ui.modo": modo, ...resto } = e;
    if (modo && modo !== antes?.["ui.modo"]) await root.RexModo?.(modo);
    if (_tema && _tema !== document.body.dataset.theme) root.tema?.(_tema);
    if (antes) for (const k of Object.keys(resto)) if (k !== "masc.activa" && resto[k] === antes[k]) delete resto[k];
    await root.RexAjustar?.(resto);
  }

  /* ---------- las mismas preguntas, después ---------- */
  function abrir() {
    if (document.querySelector(".rxq-capa")) return;
    const antes = inicial(root.RexAjustes?.v), e = { ...antes }, foco = document.activeElement; let paso = 0;
    const card = n("div", { class: "rxp-vidrio rxp-card rxq", role: "dialog", "aria-modal": "true", "aria-label": "Preguntas del inicio" }), capa = n("div", { class: "rxp-capa rxq-capa" }, card);
    const cerrar = () => { removeEventListener("keydown", tecla, true); capa.remove(); foco?.focus?.(); };
    const tecla = ev => {
      if (ev.key === "Escape") { ev.preventDefault(); ev.stopPropagation(); return cerrar(); }
      if (ev.key !== "Tab") return; const l = [...card.querySelectorAll("button,input")], i = l.indexOf(document.activeElement);
      if (ev.shiftKey ? i <= 0 : i === l.length - 1) { ev.preventDefault(); l[ev.shiftKey ? l.length - 1 : 0].focus(); }
    };
    const dibuja = () => {
      const p = PASOS[paso], ult = paso === PASOS.length - 1;
      pintarPaso(card, p, e, dibuja, [
        n("button", { class: "rxp-btn", onclick: async () => { if (!ult) { paso++; return dibuja(); } cerrar(); await aplicar(e, antes); root.aviso?.("Listo, REX quedó a tu gusto"); } }, ult ? "Guardar" : "Continuar"),
        n("button", { class: "rxp-btn2", onclick: () => { if (!paso) return cerrar(); paso--; dibuja(); } }, paso ? "Atrás" : "Cancelar"),
      ]);
    };
    addEventListener("keydown", tecla, true); document.body.append(capa); dibuja(); card.querySelector("button")?.focus();
  }
  /** Dibuja un paso dentro de la tarjeta sin perder el foco al elegir. */
  function pintarPaso(card, p, e, redibuja, botones, antes = []) {
    const f = card.contains(document.activeElement) ? document.activeElement.dataset : {}, { k, v } = f;
    card.classList.add("rxq"); card.replaceChildren(...antes, n("h1", {}, p.titulo), n("p", {}, p.texto), ...p.cuerpo(e, redibuja), n("div", { class: "rxp-fila", style: "margin-top:22px" }, botones));
    if (k) card.querySelector(`[data-k="${k}"][data-v="${v}"]`)?.focus({ preventScroll: true });
  }

  document.head.append(n("style", {}, `
.rxp-card.rxq{width:min(640px,100%);max-height:calc(100vh - 32px);overflow:auto}
.rxq-capa{background:rgba(8,6,14,.78);backdrop-filter:blur(10px)}
.rxq-dib{display:grid;place-items:center;font-style:normal;pointer-events:none}.rxq-dib canvas{display:block}
.rxq-estilos{display:grid;grid-template-columns:repeat(auto-fit,minmax(130px,1fr));gap:10px}
.rxq-estilo,.rxq-uno{font:inherit;color:inherit;cursor:pointer;display:grid;justify-items:center;gap:6px;background:rgba(255,255,255,.06);border:2px solid transparent;border-radius:16px;transition:background .2s}
.rxq-estilo{padding:12px 8px}.rxq-uno{padding:5px;border-radius:12px}
.rxq-estilo:hover,.rxq-uno:hover{background:rgba(255,255,255,.12)}
.rxq [aria-pressed=true]:is(.rxq-estilo,.rxq-uno){border-color:#f5f1ff;background:rgba(255,255,255,.16)}
.rxq :is(button,input):focus-visible{outline:2px solid #fff;outline-offset:2px}
.rxq-quien{display:grid;grid-template-columns:repeat(8,1fr);gap:7px;margin-top:12px}
.rxq-sws{display:flex;flex-wrap:wrap;gap:12px 26px;margin-top:20px}
@media(max-width:560px){.rxq-quien{grid-template-columns:repeat(4,1fr)}}`));

  root.RexPreguntas = {
    PASOS, inicial, aplicar, abrir, pintarPaso, pendiente: null,
    /** Lo contestado al crear el perfil: se guarda cuando REX ya terminó de abrir. */
    async aplicarPendiente() { const e = this.pendiente; if (!e) return; this.pendiente = null; await aplicar(e); },
  };
  addEventListener("load", () => { if (typeof COMANDOS !== "undefined") COMANDOS.push(["Preguntas del inicio", abrir]); });
})(window);
