/* REX móvil · ajustes v1.0 (ideas 12, 22 y 25)
 *  - Tamaño de letra, vibración, idioma, ahorro de batería y tamaño de los botones del juego.
 *  - Mascota pequeña (la misma del PC en pixel art), que se esconde al jugar.
 *  - «Igual que en el PC»: copia idioma, color, fondo y mascota al conectarse.
 * Se carga después de rex-movil-diseno.js. Guarda en localStorage 'rex.movil.ajustes'. Firmado: CAZU
 */
(function () {
  "use strict";
  const R = window.REX, $ = s => document.querySelector(s), TELE = matchMedia("(pointer: none)").matches || /\bTV\b|AFT|BRAVIA|GoogleTV/i.test(navigator.userAgent);
  const base = (document.currentScript && document.currentScript.src.replace(/[^/]*$/, "")) || "";
  const POCA_RAM = (navigator.deviceMemory || 4) <= 2;
  const IDIOMAS = [["es", "Español"], ["en", "English"], ["pt", "Português"], ["fr", "Français"], ["de", "Deutsch"], ["it", "Italiano"], ["ja", "日本語"], ["ko", "한국어"], ["zh", "中文"]];
  // Las que tienen dibujo en pixel art dentro de rex-mascota.js.
  const PERSONAJES = [["gato", "Mochi"], ["chica", "Rexi"], ["chibi", "Nubi"], ["chad", "Chad"], ["panico", "Pánico"], ["sandio", "Sandío"]];
  const CONSEJOS = ["Arrástrame y suéltame lejos. ¡Me gusta volar!", "Toca el nombre de tu PC, arriba, para revisar la conexión.", "En «Partidas con el PC» sigues donde ibas.", "Si el juego calienta el teléfono, prueba el ahorro de batería en Ajustes."];
  let cfg = { letra: 100, vibrar: true, sonido: true, idioma: localStorage.getItem("rex-idioma") || "es", ahorro: false, mascota: !POCA_RAM && !TELE, personaje: "gato", comoPC: false, acento: "", navidad: true, pais: "auto", borroso: false };
  try { Object.assign(cfg, JSON.parse(localStorage.getItem("rex.movil.ajustes") || "{}")); } catch (e) {}
  const guardar = () => { try { localStorage.setItem("rex.movil.ajustes", JSON.stringify(cfg)); } catch (e) {} };
  const t = x => window.RexIdioma?.t(x) ?? x;
  const cargar = src => new Promise((ok, mal) => { const s = document.createElement("script"); s.src = base + src; s.onload = ok; s.onerror = mal; document.head.append(s); });

  /* ---------- vibración: un solo interruptor para toda la app ---------- */
  const VIBRA = !!navigator.vibrate;
  if (VIBRA) { const de = navigator.vibrate.bind(navigator); try { Object.defineProperty(navigator, "vibrate", { configurable: true, value: ms => (cfg.vibrar ? de(ms) : false) }); } catch (e) {} }

  /* ---------- botones del juego (los guarda rex-mando.js; aquí solo dos valores) ---------- */
  const mando = () => { try { return JSON.parse(localStorage.getItem("rex.mando") || "null") || {}; } catch (e) { return {}; } };
  function ponerMando(x) { try { localStorage.setItem("rex.mando", JSON.stringify(Object.assign(mando(), x, { sello: Date.now() }))); } catch (e) {} }

  /* ---------- idioma ---------- */
  const NOMBRES = "#tlJuego,#gJuego,#ahoraNombre,#trJuego,#pcNombre,#pcUnido";
  let motor = null;
  async function idioma(l) {
    if (l === "es" && !window.RexIdioma) return;
    if (!motor) motor = (async () => {
      // Nombres de juegos y textos de partidas no se traducen; lo demás que falte lo traduce el PC.
      window.RexIdiomaOpciones = { soloDiccionario: NOMBRES, saltar: ".juego b,.local b,#gEditor,#tMuestras,#tlMuestras,#procesos,#resultados,#listaTrucos,[data-fijo]",
        traducir: (textos, destino) => (R.hayPC() ? R.invoke("ui_traducir", { textos, destino }, { tiempo: 60000 }) : Promise.reject("sin PC")) };
      await cargar("rex-movil-idiomas.js"); await cargar("rex-idioma.js");
    })();
    try { await motor; window.RexIdioma.poner(cfg.idioma); } catch (e) { motor = null; console.warn("idioma", e); }
  }

  /* ---------- mascota ---------- */
  let m = null, cargandoM = null;
  const jugando = () => document.body.classList.contains("jugando");
  async function mascota() {
    const si = cfg.mascota && !cfg.ahorro;
    if (!si) { m?.ocultar(); return; }
    if (!m) {
      cargandoM = cargandoM || cargar("rex-mascota.js");
      try { await cargandoM; } catch (e) { cargandoM = null; return; }
      if (m || !cfg.mascota || cfg.ahorro) return;
      m = new window.RexMascota({ personaje: cfg.personaje, estilo: "pixel", escala: 2, guardar: false, zIndex: 40, consejos: CONSEJOS, cadaConsejo: 600, margenInferior: suelo() });
      if (jugando()) m.ocultar();
      return;
    }
    if (m.personaje !== cfg.personaje) m.setPersonaje(cfg.personaje);
    m.configurar({ margenInferior: suelo() });
    if (!jugando()) m.mostrar();
  }
  // Camina encima de la barra de secciones; si la barra va al lado (horizontal), por el borde de abajo.
  function suelo() { const r = $("#pestanas")?.getBoundingClientRect(); return r && r.height && r.width > r.height ? Math.max(0, innerHeight - r.top) : 0; }
  addEventListener("resize", () => m?.configurar({ margenInferior: suelo() }));
  let antes = jugando();
  new MutationObserver(() => { const j = jugando(); if (j === antes) return; antes = j; if (j) m?.ocultar(); else { mascota(); setTimeout(() => m?.reaccionar("hola"), 600); } }).observe(document.body, { attributes: true, attributeFilter: ["class"] });
  const app = $("#app"); if (app) new MutationObserver(() => m?.configurar({ margenInferior: suelo() })).observe(app, { attributes: true, attributeFilter: ["hidden"] });

  /* ---------- aplicar ---------- */
  function aplicar() {
    const st = document.documentElement.style;
    st.setProperty("--rxa-letra", cfg.letra / 100);
    document.body.classList.toggle("fcBorroso", !!cfg.borroso);
    if (cfg.comoPC && cfg.acento) { document.body.style.setProperty("--accent", cfg.acento); } else document.body.style.removeProperty("--accent");
    window.RexNavidad?.aplicar({ "fie.modo": cfg.navidad ? "auto" : "no", "fie.pais": cfg.pais, "nav.ahorro": cfg.ahorro, "col.acento": cfg.comoPC ? cfg.acento : "" });
    mascota();
  }
  // El ahorro guarda cómo estaba el fondo y lo devuelve al quitarlo.
  function ahorro(si) {
    const D = window.RexMovilDiseno, c = D?.config();
    if (D && si) { cfg.antes = { modo: c.modo, movimiento: c.movimiento, cristal: c.cristal }; D.poner({ modo: "simple", movimiento: false, cristal: false }); }
    else if (D && cfg.antes) { D.poner(cfg.antes); delete cfg.antes; }
    cfg.ahorro = si; localStorage.setItem("rex.ahorro", si ? "1" : "");
  }

  /* ---------- igual que en el PC ---------- */
  async function copiarPC(avisar) {
    if (!cfg.comoPC) return;
    if (!R.hayPC()) { if (avisar) R.aviso(t("Se copiará cuando te conectes al PC")); return; }
    let a; try { a = await R.invoke("aspecto_pc"); } catch (e) { if (avisar) R.aviso(String(e), true); return; }
    if (!a || !cfg.comoPC) return;
    if (IDIOMAS.some(x => x[0] === a.idioma) && a.idioma !== cfg.idioma) { cfg.idioma = a.idioma; await idioma(a.idioma); }
    if (/^#[0-9a-f]{6}$/i.test(a.acento || "")) cfg.acento = a.acento;
    if (PERSONAJES.some(x => x[0] === a.mascota)) cfg.personaje = a.mascota;
    const D = window.RexMovilDiseno;
    if (D && D.FONDOS.some(x => x[0] === a.fondo) && D.config().fondo !== a.fondo) D.poner({ fondo: a.fondo });
    guardar(); aplicar(); pintaHoja?.();
    if (avisar) R.aviso(t("Listo: el teléfono se ve como tu PC"));
  }

  /* ---------- opinar: página de la web de REX, con la versión de la app y el sistema ya puestos ---------- */
  async function opinar() {
    let v = "";
    try { if (R.TAURI) v = await R.TAURI.core.invoke("plugin:app|version"); } catch (e) {}
    const so = R.EN_IOS ? "ios" : /Android/i.test(navigator.userAgent) ? "android" : "";
    R.abrirWeb("https://cristianalexiszabala-code.github.io/REX/opinar.html?tipo=opinion" + (v ? "&v=" + encodeURIComponent(v) : "") + (so ? "&so=" + so : ""));
  }

  /* ---------- hoja ---------- */
  let pintaHoja = null;
  const inter = (k, nombre, ayuda) => `<label class="rxm-sw"><span>${nombre}${ayuda ? `<span class="ayuda" style="display:block">${ayuda}</span>` : ""}</span> <input type="checkbox" data-k="${k}"></label>`;
  const rango = (k, nombre, min, max, paso) => `<label class="rxa-r"><span>${nombre}</span><output data-o="${k}" data-fijo></output><input type="range" data-k="${k}" min="${min}" max="${max}" step="${paso}"></label>`;
  const lista = (k, nombre, l) => `<label class="rxm-sw"><span>${nombre}</span> <select data-k="${k}" data-fijo>${l.map(([v, n]) => `<option value="${v}">${n}</option>`).join("")}</select></label>`;
  function abrir() {
    const d = document.createElement("dialog"); d.className = "hoja rxm-hoja";
    d.innerHTML = `<div class="tarjeta">
      <small data-fijo>REX</small><h2>Ajustes de REX</h2>
      ${lista("idioma", "Idioma", IDIOMAS)}
      ${rango("letra", "Tamaño de letra", 85, 140, 5)}
      ${rango("mando", "Tamaño de los botones al jugar", 60, 160, 5)}
      ${VIBRA ? inter("vibrar", "Vibrar al tocar") : ""}
      ${inter("sonido", "Sonido al pasar archivos")}
      ${inter("ahorro", "Ahorro de batería", "Fondo quieto, sin efectos ni mascota, y los juegos empiezan en modo Ahorro.")}
      ${inter("borroso", "Fondo borroso en la ficha", "Difumina la imagen de arriba al abrir un juego. Apagado se ve nítida.")}
      ${inter("navidad", "Decorar en las fiestas", "Luces y adornos en las fiestas mundiales y las de tu país.")}
      ${lista("pais", "País de las fiestas", [["auto", "Automático"], ["mundo", "Solo mundiales"], ["CO", "Colombia"], ["US", "Estados Unidos"], ["VE", "Venezuela"], ["PE", "Perú"], ["AR", "Argentina"]])}
      ${inter("mascota", "Mascota", "Pequeña, abajo. Se esconde mientras juegas.")}
      ${lista("personaje", "Personaje", PERSONAJES)}
      ${inter("comoPC", "Igual que en el PC", "Copia el idioma, el color, el fondo y la mascota de tu PC al conectarse.")}
      <button class="b ancho" data-a="estilo">🎨 Fondo y estilo</button>
      <button class="b ancho" data-a="opinar">💬 Cuéntanos qué tal</button>
      <p class="ayuda">Errores, ideas y opiniones. En la página todo es público.</p>
      <button class="b primario ancho" data-a="ok">Listo</button></div>`;
    document.body.append(d);
    const val = k => (k === "mando" ? Math.round((mando().escala || 1) * 100) : cfg[k]);
    pintaHoja = () => {
      d.querySelectorAll("[data-k]").forEach(e => { if (e.type === "checkbox") e.checked = !!val(e.dataset.k); else e.value = val(e.dataset.k); });
      d.querySelectorAll("[data-o]").forEach(o => (o.textContent = val(o.dataset.o) + " %"));
      const p = d.querySelector('[data-k="personaje"]').closest("label"); p.hidden = !cfg.mascota || cfg.ahorro;
    };
    d.addEventListener("input", e => {
      const k = e.target.dataset.k; if (!k || e.target.type !== "range") return;
      if (k === "mando") ponerMando({ escala: e.target.value / 100 }); else { cfg[k] = +e.target.value; guardar(); }
      d.querySelector(`[data-o="${k}"]`).textContent = e.target.value + " %";
    });
    d.addEventListener("change", async e => {
      const k = e.target.dataset.k; if (!k) return;
      if (e.target.type === "range") return aplicar(); // la letra cambia al soltar: si no, la hoja se mueve bajo el dedo
      const v = e.target.type === "checkbox" ? e.target.checked : e.target.value;
      // Elegir algo a mano manda sobre lo que diga el PC.
      if (k === "idioma" || k === "personaje") cfg.comoPC = false;
      if (k === "ahorro") ahorro(v); else cfg[k] = v;
      if (k === "vibrar") { ponerMando({ vibrar: v }); if (v) navigator.vibrate(20); }
      guardar(); aplicar(); pintaHoja();
      if (k === "idioma") await idioma(v);
      if (k === "comoPC" && v) copiarPC(true);
    });
    d.addEventListener("click", e => {
      const a = e.target.closest("[data-a]")?.dataset.a;
      if (a === "ok" || e.target === d) d.close();
      if (a === "estilo") { d.close(); window.RexMovilDiseno?.abrir(); }
      if (a === "opinar") opinar();
    });
    d.addEventListener("close", () => { d.remove(); pintaHoja = null; });
    pintaHoja(); d.showModal();
  }
  const barra = $("#barra");
  if (barra) {
    const b = document.createElement("button"); b.id = "rxaAjustes"; b.setAttribute("aria-label", "Ajustes");
    b.innerHTML = '<svg viewBox="0 0 24 24"><path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/></svg>';
    b.onclick = abrir; barra.append(b);
  }

  // app.js avisa cuando la conexión con el PC queda en vivo.
  window.REX_AL_CONECTAR = () => copiarPC(false);
  window.RexMovilAjustes = { abrir, valor: k => cfg[k], reaccionar: (q, x) => m?.reaccionar(q, x) };
  idioma(cfg.idioma); aplicar(); if (R.hayPC()) copiarPC(false);
})();
