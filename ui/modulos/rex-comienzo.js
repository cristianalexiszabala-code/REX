// REX · Copyright (C) 2026 CAZU · Licencia GPL-3.0-or-later (ver LICENSE).
// Comienzo de 3 pasos para quien abre REX por primera vez: idioma y nombre, buscar juegos y qué quiere hacer.
// rex-perfiles.js llama a mostrar() cuando no hay ningún perfil; integracion.js llama a llevar() cuando REX ya abrió.
/* global JUEGOS, cargarBiblioteca, tapa, iniciales, elegirCarpeta, invoke, traducirJuego, cheatsJuego */
(function (root) {
  "use strict";
  const $ = s => document.querySelector(s);
  const TOQUE = "rex-ini-toque"; // "1": falta ofrecer «Dale tu toque a REX»
  let meta = null;

  const METAS = [
    ["traducir", "🌐", "Traducir un juego"], ["trucos", "💰", "Usar trucos"], ["pc", "⚡", "Que mi PC vaya mejor"],
    ["celular", "📱", "Jugar en el celular"], ["mirar", "👀", "Solo mirar (enséñame REX)"],
  ];

  document.head.append(Object.assign(document.createElement("style"), { textContent: `
.rx3p .rxp-btn.rx3p-grande{width:100%;padding:17px 22px;font-size:17px}
.rx3p-otros{display:flex;flex-wrap:wrap;gap:10px;margin-top:10px}.rx3p-otros>*{flex:1 1 200px}
.rx3p-estado{min-height:1.5em;margin:14px 0 0;font-size:14px}.rx3p-estado.mal{color:#ffb3b3}
.rx3p-tapas{display:grid;grid-template-columns:repeat(6,1fr);gap:8px;margin-top:10px}
.rx3p-tapas i{display:grid;place-items:center;font-style:normal;font-weight:700;font-size:20px;aspect-ratio:3/4;border-radius:10px;background-size:cover;background-position:center}
.rx3p-copias{display:flex;gap:12px;align-items:flex-start;margin-top:18px;cursor:pointer}
.rx3p-copias input{width:20px;height:20px;margin:2px 0 0;accent-color:#8b5cf6;flex:none}
.rx3p-copias small{display:block;opacity:.65;font-size:13px}
.rx3p-metas{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:10px}
.rx3p-metas .rxq-estilo{padding:16px 10px;text-align:center}.rx3p-metas i{font-style:normal;font-size:30px}
.rx3p .rxp-btn:disabled,.rx3p .rxp-btn2:disabled{opacity:.4;cursor:default}
.rx3p-pie{justify-content:space-between;flex-direction:row-reverse;margin-top:24px}` }));

  /** h, capa y cerrar son las piezas de rex-perfiles.js; `perfil` llega con el fondo puesto; el país lo pone rex-perfiles.js al terminar. */
  function mostrar({ h, capa, cerrar, perfil }) {
    return new Promise(resolve => {
      const c = capa(), card = h("div", { class: "rxp-vidrio rxp-card rxq rx3p", role: "dialog", "aria-modal": "true", "aria-label": "Comienzo de REX" });
      c.append(card);
      let paso = 0, copias = true, elegida = null, ocupado = false, nota = "", mal = false;
      const ir = n => { paso = n; nota = ""; mal = false; dibuja(); };
      const tecla = e => {
        if (!c.isConnected || e.key !== "Tab") return;
        const l = [...card.querySelectorAll("button:not(:disabled),input:not(:disabled)")]; if (!l.length) return;
        const i = l.indexOf(document.activeElement);
        if (i < 0 || (e.shiftKey ? i === 0 : i === l.length - 1)) { e.preventDefault(); l[e.shiftKey ? l.length - 1 : 0].focus(); }
      };
      addEventListener("keydown", tecla, true);

      async function terminar() {
        if (ocupado) return; ocupado = true; dibuja();
        const RI = root.RexIdioma, pend = root.RexPreguntas?.inicial();
        perfil.nombre = perfil.nombre.trim();
        if (pend) {
          if (RI && $(`#trDestino option[value="${RI.actual}"]`)) pend["tr.idioma"] = RI.actual;
          root.RexPreguntas.pendiente = pend; perfil.prefs.sonidos = !!pend["son.activos"];
        }
        RI?.poner(RI.actual, true); // ya lo vio en el paso 1: que no se vuelva a preguntar
        await root.RexCofre?.elegir(copias);
        meta = elegida; localStorage.setItem(TOQUE, "1");
        removeEventListener("keydown", tecla, true);
        await cerrar(c); resolve(perfil);
      }

      /* ---------- paso 1: idioma y nombre ---------- */
      function hola() {
        const RI = root.RexIdioma;
        const sig = h("button", { class: "rxp-btn", disabled: !perfil.nombre.trim(), onclick: () => ir(1) }, "Continuar");
        const inp = h("input", { class: "rxp-in", id: "rx3p-nom", maxlength: 24, autocomplete: "off", value: perfil.nombre });
        const ayuda = () => { inp.placeholder = RI ? RI.t("Tu nombre o apodo") : "Tu nombre o apodo"; };
        ayuda();
        inp.addEventListener("input", () => { perfil.nombre = inp.value; sig.disabled = !inp.value.trim(); });
        inp.addEventListener("keydown", e => { if (e.key === "Enter" && inp.value.trim()) { e.preventDefault(); ir(1); } }); // sin esto, el mismo Enter pulsa «Buscar en Steam…»
        const chips = (RI?.IDIOMAS || []).map(([id, n]) => h("button", { class: "rxp-chip", "data-l": id, "data-no-traducir": "", lang: id, "aria-pressed": String(id === RI.actual), onclick: () => {
          RI.poner(id, true); chips.forEach(x => x.setAttribute("aria-pressed", String(x.dataset.l === id))); setTimeout(ayuda, 50);
        } }, n));
        setTimeout(() => inp.focus(), 60);
        return [h("h1", null, "Hola, soy REX"), h("p", null, "Elige tu idioma y dime cómo te llamo."),
          h("div", { class: "rxp-chips", role: "group", "aria-label": "Idioma de REX" }, chips),
          h("label", { class: "rxp-lbl", for: "rx3p-nom" }, "Nombre"), inp, pie(sig)];
      }

      /* ---------- paso 2: juegos ---------- */
      async function buscar(fn) {
        if (ocupado) return;
        ocupado = true; nota = "Buscando…"; mal = false; dibuja();
        try { const r = await fn(); nota = r?.nota || ""; mal = !!r?.mal; await cargarBiblioteca(); }
        catch (e) { nota = String(e); mal = true; }
        ocupado = false; if (paso === 1) dibuja();
      }
      const tiendas = () => buscar(async () => {
        const r = await invoke("tiendas_importar");
        if (!(r.steam || r.gog || r.epic || r.rockstar)) return { nota: "No encontré juegos instalados. Prueba con una carpeta." };
        return r.agregados?.length ? null : { nota: "Ya los tenías todos." };
      });
      const carpeta = async (titulo, cmd) => {
        if (ocupado) return;
        let ruta = null;
        try { ruta = await elegirCarpeta(titulo); } catch (e) { nota = String(e); mal = true; return dibuja(); }
        if (!ruta) return;
        return buscar(async () => {
          const r = await invoke(cmd, { carpeta: ruta });
          return Array.isArray(r) && !r.length ? { nota: "No encontré juegos nuevos ahí." } : null;
        });
      };
      function juegos() {
        const n = JUEGOS.length;
        const sig = h("button", { class: "rxp-btn", disabled: ocupado, onclick: () => ir(2) }, n ? "Continuar" : "Ahora no");
        const boton = (clase, texto, f) => h("button", { class: clase, disabled: ocupado, onclick: f }, texto);
        const casilla = h("input", { type: "checkbox", checked: copias, onchange: e => { copias = e.target.checked; } });
        return [h("h1", null, "Busquemos tus juegos"), h("p", null, "Así los tienes todos a mano. Tus juegos no se tocan."),
          boton("rxp-btn rx3p-grande", "Buscar en Steam, GOG, Epic y Rockstar", tiendas),
          h("div", { class: "rx3p-otros" },
            boton("rxp-btn2", "Buscar en una carpeta", () => carpeta("Elige la carpeta donde guardas tus juegos", "biblioteca_escanear")),
            boton("rxp-btn2", "Agregar un solo juego", () => carpeta("Elige la carpeta del juego", "biblioteca_agregar"))),
          h("p", { class: "rx3p-estado" + (mal ? " mal" : ""), role: "status" }, nota),
          n ? h("div", null, h("span", null, "Juegos que tienes:"), " ", h("b", { "data-no-traducir": "" }, String(n))) : null,
          n ? h("div", { class: "rx3p-tapas", "aria-hidden": "true" }, JUEGOS.slice(0, 6).map(j => h("i", { style: tapa(j) + ";background-size:cover;background-position:center", title: j.nombre, "data-no-traducir": "" }, j.portada ? "" : iniciales(j.nombre)))) : null,
          h("label", { class: "rx3p-copias" }, casilla, h("span", null, h("span", null, "Guardar copias de mis partidas por si borro un juego sin querer"),
            h("small", null, "Se quedan en este PC. Se cambia en Ajustes."))),
          pie(sig, 0)];
      }

      /* ---------- paso 3: qué quiere hacer ---------- */
      function hacer() {
        const sig = h("button", { class: "rxp-btn", disabled: !elegida || ocupado, onclick: terminar }, "Empezar");
        return [h("h1", null, "¿Qué quieres hacer primero?"), h("p", null, "Te llevo directo. Lo demás sigue ahí cuando quieras."),
          h("div", { class: "rx3p-metas" }, METAS.map(([k, i, t]) => h("button", { class: "rxq-estilo", "data-meta": k, "aria-pressed": String(elegida === k), onclick: () => { elegida = k; dibuja(); } },
            h("i", { "aria-hidden": "true" }, i), h("b", null, t)))),
          pie(sig, 1)];
      }

      const pie = (sig, atras) => h("div", { class: "rxp-fila rx3p-pie" }, sig, atras != null ? h("button", { class: "rxp-btn2", disabled: ocupado, onclick: () => ir(atras) }, "Atrás") : h("span"));
      function dibuja() {
        const foco = card.contains(document.activeElement) ? document.activeElement.dataset.meta : null;
        card.replaceChildren(h("div", { class: "rxp-pasos", "aria-hidden": "true" }, [0, 1, 2].map(i => h("i", { class: i <= paso ? "on" : "" }))), ...[hola, juegos, hacer][paso]().filter(Boolean));
        if (foco) card.querySelector(`[data-meta="${foco}"]`)?.focus({ preventScroll: true });
        else if (paso && !card.contains(document.activeElement)) card.querySelector("button:not(:disabled)")?.focus({ preventScroll: true });
      }
      // Si ya había juegos en la biblioteca, el paso 2 los muestra desde el principio.
      Promise.resolve(root.REX_cargaBib).then(() => { if (paso === 1 && !ocupado) dibuja(); });
      dibuja();
    });
  }

  /* ---------- después: a donde pidió ir ---------- */
  function franja(texto, abrir) {
    $("#comFranja")?.remove();
    const pag = $("#pag-biblioteca"), d = document.createElement("div");
    d.id = "comFranja"; d.className = "tarjeta"; d.setAttribute("role", "status");
    d.innerHTML = `<b></b><button class="boton sec mini" aria-label="Quitar este aviso" title="Quitar este aviso">✕</button>`;
    d.firstChild.textContent = texto;
    $("#juegos").before(d);
    const quitar = () => { d.remove(); pag.removeEventListener("click", tocar, true); pag.removeEventListener("keydown", tocar, true); ojo.disconnect(); };
    // El ▶ de la tarjeta sigue jugando; tocar el resto abre lo que pidió.
    function tocar(e) {
      if (e.type === "keydown" && e.key !== "Enter" && e.key !== " ") return;
      const carta = e.target.closest?.(".juego"); if (!carta || e.target.closest("[data-jugar]")) return;
      const j = JUEGOS.find(x => x.id === carta.dataset.id); if (!j) return;
      e.preventDefault(); e.stopPropagation(); quitar(); abrir(j.carpeta);
    }
    const ojo = new MutationObserver(() => { if (!pag.classList.contains("visible")) quitar(); });
    d.lastChild.onclick = quitar;
    pag.addEventListener("click", tocar, true); pag.addEventListener("keydown", tocar, true);
    setTimeout(() => { if (d.isConnected) ojo.observe(pag, { attributes: true, attributeFilter: ["class"] }); }, 800);
  }
  function llevar() {
    const m = meta; meta = null; if (!m) return;
    if (m === "pc") return root.ir("monitor");
    if (m === "celular") return root.ir("celular");
    if (m === "mirar") return root.RexRecorrido?.abrir();
    const abrir = c => (m === "traducir" ? traducirJuego(c) : cheatsJuego(c));
    if (JUEGOS.length === 1) return abrir(JUEGOS[0].carpeta);
    root.ir("biblioteca");
    // ir() tiene transición: el menú y la franja se ponen cuando la pantalla ya cambió.
    setTimeout(() => {
      if (!JUEGOS.length) $("#bibMas").open = true;
      else franja(m === "traducir" ? "Toca el juego que quieres traducir" : "Toca el juego al que quieres poner trucos", abrir);
    }, 450);
  }

  /* ---------- Inicio: «Dale tu toque a REX» (una sola vez) ---------- */
  function toque() {
    const t = $("#iniToque"); if (!t) return;
    t.hidden = localStorage.getItem(TOQUE) !== "1";
    const fin = () => { localStorage.removeItem(TOQUE); t.hidden = true; };
    t.querySelector("[data-a=ver]").onclick = () => { fin(); root.RexPreguntas?.abrir(); };
    t.querySelector("[data-a=x]").onclick = fin;
  }
  toque();

  root.RexComienzo = { mostrar: o => mostrar(o).then(p => (toque(), p)), llevar };
})(window);
